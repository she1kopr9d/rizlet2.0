use crate::{
    common::pagination::{Page, Pagination},
    models::content::{Catalog, Deck, DeckDetails},
    models::inputs::{CardInput, DeckInput, TagInput},
};
use sqlx::MySqlPool;

pub async fn catalog(db: &MySqlPool) -> sqlx::Result<Catalog> {
    Ok(Catalog {
        languages: sqlx::query_as("SELECT * FROM languages ORDER BY code")
            .fetch_all(db)
            .await?,
        tags: sqlx::query_as("SELECT * FROM tags ORDER BY slug")
            .fetch_all(db)
            .await?,
    })
}

pub async fn save_tag(db: &MySqlPool, input: TagInput) -> sqlx::Result<()> {
    sqlx::query(
        "INSERT INTO tags(slug,name) VALUES (?,?) AS incoming ON DUPLICATE KEY UPDATE name=incoming.name",
    )
        .bind(input.slug)
        .bind(input.name)
        .execute(db)
        .await?;
    Ok(())
}

pub async fn decks(db: &MySqlPool, page: Pagination) -> sqlx::Result<Page<Deck>> {
    let mut tx = db.begin().await?;
    let count: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM decks")
        .fetch_one(&mut *tx)
        .await?;
    let items = sqlx::query_as("SELECT * FROM decks ORDER BY deck_id DESC LIMIT ? OFFSET ?")
        .bind(page.limit())
        .bind(page.offset())
        .fetch_all(&mut *tx)
        .await?;
    tx.commit().await?;
    Ok(page.finish(items, count as u64))
}

pub async fn deck(db: &MySqlPool, id: u64, page: Pagination) -> sqlx::Result<Option<DeckDetails>> {
    let mut tx = db.begin().await?;
    let Some(deck) = sqlx::query_as("SELECT * FROM decks WHERE deck_id=?")
        .bind(id)
        .fetch_optional(&mut *tx)
        .await?
    else {
        return Ok(None);
    };
    let cards=sqlx::query_as(
        "SELECT c.card_id,c.position,a.body AS term,z.body AS translation FROM cards c
        LEFT JOIN blocks b ON b.card_id=c.card_id AND b.position=1 LEFT JOIN assets a ON a.asset_id=b.asset_id
        LEFT JOIN blocks t ON t.card_id=c.card_id AND t.position=2 LEFT JOIN assets z ON z.asset_id=t.asset_id
        WHERE c.deck_id=? ORDER BY c.position LIMIT ? OFFSET ?",
    )
        .bind(id)
        .bind(page.limit())
        .bind(page.offset())
        .fetch_all(&mut *tx)
        .await?;
    let tags = sqlx::query_as(
        "SELECT t.* FROM tags t JOIN deck_tags dt USING(slug) WHERE dt.deck_id=? ORDER BY t.slug",
    )
    .bind(id)
    .fetch_all(&mut *tx)
    .await?;
    let total: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM cards WHERE deck_id=?")
        .bind(id)
        .fetch_one(&mut *tx)
        .await?;
    let subscriber_count =
        sqlx::query_scalar("SELECT COUNT(*) FROM deck_subscriptions WHERE deck_id=?")
            .bind(id)
            .fetch_one(&mut *tx)
            .await?;
    tx.commit().await?;
    Ok(Some(DeckDetails {
        cards_meta: page.meta(total as u64),
        deck,
        cards,
        tags,
        subscriber_count,
    }))
}

pub async fn create_deck(db: &MySqlPool, input: DeckInput) -> sqlx::Result<u64> {
    Ok(sqlx::query(
        "INSERT INTO decks(creator_id,owner_id,source_code,target_code,title,is_public) VALUES (?,?,?,?,?,?)",
    )
        .bind(input.creator_id)
        .bind(input.creator_id)
        .bind(input.source_code)
        .bind(input.target_code)
        .bind(input.title)
        .bind(input.is_public)
        .execute(db)
        .await?
        .last_insert_id())
}

pub async fn append_card(
    db: &MySqlPool,
    id: u64,
    actor: u64,
    input: CardInput,
) -> sqlx::Result<()> {
    let mut tx = db.begin().await?;
    sqlx::query_scalar::<_, u64>("SELECT deck_id FROM decks WHERE deck_id=? FOR UPDATE")
        .bind(id)
        .fetch_one(&mut *tx)
        .await?;
    let card=sqlx::query(
        "INSERT INTO cards(deck_id,position) SELECT ?,COALESCE(MAX(position),0)+1 FROM cards WHERE deck_id=?",
    )
        .bind(id)
        .bind(id)
        .execute(&mut *tx)
        .await?
        .last_insert_id();
    for (position, body) in [(1, input.term), (2, input.translation)] {
        let asset = sqlx::query("INSERT INTO assets(uploader_id,kind,body) VALUES (?,'TEXT',?)")
            .bind(actor)
            .bind(body)
            .execute(&mut *tx)
            .await?
            .last_insert_id();
        sqlx::query(
            "INSERT INTO blocks(card_id,asset_id,position,mode,base_weight) VALUES (?,?,?,'TEXT',1)",
        )
            .bind(card)
            .bind(asset)
            .bind(position)
            .execute(&mut *tx)
            .await?;
    }
    tx.commit().await
}

pub async fn attach_tag(db: &MySqlPool, id: u64, slug: &str) -> sqlx::Result<()> {
    sqlx::query(
        "INSERT INTO deck_tags(deck_id,slug) VALUES (?,?) ON DUPLICATE KEY UPDATE deck_id=deck_tags.deck_id",
    )
        .bind(id)
        .bind(slug)
        .execute(db)
        .await?;
    Ok(())
}
