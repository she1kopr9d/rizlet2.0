use super::user_decks::delete_cards_and_tags;
use crate::models::content::{DeckCommandKind, DeckUndo};
use serde::{Deserialize, Serialize};
use sqlx::{MySql, MySqlPool, Transaction, types::Json};
use uuid::Uuid;

#[derive(Serialize, Deserialize, PartialEq, sqlx::FromRow)]
pub(super) struct Metadata {
    pub title: String,
    pub source_code: String,
    pub target_code: String,
    pub is_public: bool,
}

// Снимок хранится в той же транзакции, что и последняя команда словаря.
#[derive(Serialize, Deserialize)]
struct Snapshot {
    action: DeckUndo,
    owner: u64,
    after: Metadata,
    inverse: Inverse,
}

#[derive(Serialize, Deserialize)]
enum Inverse {
    Delete {
        card_count: i64,
        last_card: Option<u64>,
        tags: Vec<String>,
    },
    Restore(Metadata),
}

type Tx<'a> = Transaction<'a, MySql>;

async fn metadata(tx: &mut Tx<'_>, id: u64, owner: u64) -> sqlx::Result<Metadata> {
    sqlx::query_as(
        "SELECT title,source_code,target_code,is_public FROM decks
         WHERE deck_id=? AND owner_id=? FOR UPDATE",
    )
    .bind(id)
    .bind(owner)
    .fetch_one(&mut **tx)
    .await
}

async fn apply(
    tx: &mut Tx<'_>,
    id: u64,
    values: &Metadata,
    undo: Option<&Snapshot>,
) -> sqlx::Result<()> {
    sqlx::query(
        "UPDATE decks SET title=?,source_code=?,target_code=?,is_public=?,undo_command=?
         WHERE deck_id=?",
    )
    .bind(&values.title)
    .bind(&values.source_code)
    .bind(&values.target_code)
    .bind(values.is_public)
    .bind(undo.map(Json))
    .bind(id)
    .execute(&mut **tx)
    .await?;
    Ok(())
}

pub(super) async fn update(
    db: &MySqlPool,
    id: u64,
    owner: u64,
    after: Metadata,
) -> sqlx::Result<()> {
    let mut tx = db.begin().await?;
    let before = metadata(&mut tx, id, owner).await?;
    if before != after {
        let snapshot = Snapshot {
            action: DeckUndo {
                id: Uuid::new_v4().to_string(),
                kind: DeckCommandKind::Update,
            },
            owner,
            after,
            inverse: Inverse::Restore(before),
        };
        apply(&mut tx, id, &snapshot.after, Some(&snapshot)).await?;
    }
    tx.commit().await
}

async fn tags(tx: &mut Tx<'_>, id: u64) -> sqlx::Result<Vec<String>> {
    sqlx::query_scalar("SELECT slug FROM deck_tags WHERE deck_id=? ORDER BY slug")
        .bind(id)
        .fetch_all(&mut **tx)
        .await
}

async fn cards(tx: &mut Tx<'_>, id: u64) -> sqlx::Result<(i64, Option<u64>)> {
    sqlx::query_as("SELECT COUNT(*),MAX(card_id) FROM cards WHERE deck_id=?")
        .bind(id)
        .fetch_one(&mut **tx)
        .await
}

pub(super) async fn remember_creation(tx: &mut Tx<'_>, id: u64, owner: u64) -> sqlx::Result<()> {
    let (card_count, last_card) = cards(tx, id).await?;
    let snapshot = Snapshot {
        action: DeckUndo {
            id: Uuid::new_v4().to_string(),
            kind: DeckCommandKind::Create,
        },
        owner,
        after: metadata(tx, id, owner).await?,
        inverse: Inverse::Delete {
            card_count,
            last_card,
            tags: tags(tx, id).await?,
        },
    };
    sqlx::query("UPDATE decks SET undo_command=? WHERE deck_id=?")
        .bind(Json(snapshot))
        .bind(id)
        .execute(&mut **tx)
        .await?;
    Ok(())
}

async fn can_delete(tx: &mut Tx<'_>, id: u64) -> sqlx::Result<bool> {
    let used: bool = sqlx::query_scalar(
        "SELECT EXISTS(SELECT 1 FROM module_decks WHERE deck_id=?)
             OR EXISTS(SELECT 1 FROM deck_subscriptions WHERE deck_id=?)
             OR EXISTS(SELECT 1 FROM decks WHERE parent_deck_id=?)
             OR EXISTS(SELECT 1 FROM cards c JOIN blocks b USING(card_id)
                       JOIN block_progress p USING(block_id) WHERE c.deck_id=?)",
    )
    .bind(id)
    .bind(id)
    .bind(id)
    .bind(id)
    .fetch_one(&mut **tx)
    .await?;
    Ok(!used)
}

async fn snapshot(tx: &mut Tx<'_>, id: u64, owner: u64) -> sqlx::Result<Option<Snapshot>> {
    let record: Option<Json<Snapshot>> =
        sqlx::query_scalar("SELECT undo_command FROM decks WHERE deck_id=? AND owner_id=?")
            .bind(id)
            .bind(owner)
            .fetch_one(&mut **tx)
            .await?;
    let Some(Json(saved)) = record else {
        return Ok(None);
    };
    if saved.owner != owner {
        return Ok(None);
    }
    if let Inverse::Delete {
        card_count,
        last_card,
        tags: original,
    } = &saved.inverse
    {
        if !can_delete(tx, id).await?
            || cards(tx, id).await? != (*card_count, *last_card)
            || tags(tx, id).await? != *original
        {
            return Ok(None);
        }
    }
    Ok(Some(saved))
}

pub(super) async fn available(
    tx: &mut Tx<'_>,
    id: u64,
    owner: u64,
) -> sqlx::Result<Option<DeckUndo>> {
    Ok(snapshot(tx, id, owner).await?.map(|saved| saved.action))
}

pub async fn undo(db: &MySqlPool, id: u64, owner: u64, expected: DeckUndo) -> sqlx::Result<bool> {
    let mut tx = db.begin().await?;
    // Сначала блокируем словарь, чтобы повторный запрос не смог применить отмену дважды.
    let current = metadata(&mut tx, id, owner).await?;
    let Some(saved) = snapshot(&mut tx, id, owner).await? else {
        return Ok(false);
    };
    if saved.action != expected || saved.after != current {
        return Ok(false);
    }
    match saved.inverse {
        Inverse::Restore(before) => apply(&mut tx, id, &before, None).await?,
        Inverse::Delete { .. } => {
            // При отмене не затрагиваем историю обучения и подписки.
            delete_cards_and_tags(&mut tx, id).await?;
            sqlx::query("DELETE FROM decks WHERE deck_id=? AND owner_id=?")
                .bind(id)
                .bind(owner)
                .execute(&mut *tx)
                .await?;
        }
    }
    tx.commit().await?;
    Ok(true)
}
