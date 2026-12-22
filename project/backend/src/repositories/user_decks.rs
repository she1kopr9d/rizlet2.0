use super::deck_undo;
use crate::{
    common::pagination::{Page, Pagination},
    models::content::{DeckBlockCopy, UserDeckDetails, UserDeckSummary},
    models::inputs::{CatalogFilter, UserDeckInput},
};
use sqlx::{MySql, MySqlPool, Transaction};

const SUMMARY: &str = "
    SELECT d.deck_id, d.title, d.creator_id, d.owner_id, d.parent_deck_id,
        d.source_code, d.target_code, d.is_public,
        (SELECT COUNT(*) FROM cards c WHERE c.deck_id = d.deck_id) card_count,
        EXISTS (
            SELECT 1 FROM module_decks md JOIN modules m USING(module_id)
            WHERE md.deck_id = d.deck_id AND m.user_id = ?
        ) used_in_learning,
        EXISTS (
            SELECT 1 FROM deck_subscriptions s
            WHERE s.deck_id = d.deck_id AND s.user_id = ?
        ) subscribed,
        u.display_name creator_name,
        COALESCE((
            SELECT GROUP_CONCAT(t.name ORDER BY t.name SEPARATOR ', ')
            FROM deck_tags dt JOIN tags t USING(slug)
            WHERE dt.deck_id = d.deck_id
        ), '') tags
    FROM decks d JOIN users u ON u.user_id = d.creator_id";

pub async fn my_decks(
    db: &MySqlPool,
    user: u64,
    page: Pagination,
    available: bool,
) -> sqlx::Result<Page<UserDeckSummary>> {
    let filter = "WHERE (d.owner_id=?
        OR EXISTS(SELECT 1
        FROM deck_subscriptions s
        WHERE s.deck_id=d.deck_id
            AND s.user_id=?)) AND (?=0 OR NOT EXISTS(
        SELECT 1 FROM module_decks md JOIN modules m USING(module_id)
        WHERE md.deck_id=d.deck_id AND m.user_id=?))";
    let mut tx = db.begin().await?;
    let count: i64 = sqlx::query_scalar(&format!("SELECT COUNT(*) FROM decks d {filter}"))
        .bind(user)
        .bind(user)
        .bind(available)
        .bind(user)
        .fetch_one(&mut *tx)
        .await?;
    let sql =
        format!("{SUMMARY} {filter} ORDER BY d.created_at DESC,d.deck_id DESC LIMIT ? OFFSET ?");
    let items = sqlx::query_as(&sql)
        .bind(user)
        .bind(user)
        .bind(user)
        .bind(user)
        .bind(available)
        .bind(user)
        .bind(page.limit())
        .bind(page.offset())
        .fetch_all(&mut *tx)
        .await?;
    tx.commit().await?;
    Ok(page.finish(items, count as u64))
}

pub async fn browse(
    db: &MySqlPool,
    user: u64,
    page: Pagination,
    filter: &CatalogFilter,
) -> sqlx::Result<Page<UserDeckSummary>> {
    let q = filter.q.as_deref().unwrap_or("").trim();
    let tag = filter.tag.as_deref().unwrap_or("").trim();
    let source = filter.source.as_deref().unwrap_or("").trim();
    let target = filter.target.as_deref().unwrap_or("").trim();
    let where_sql = "WHERE d.is_public=1
        AND (?=''
            OR LOCATE(LOWER(?), LOWER(d.title))>0
            OR EXISTS(SELECT 1
            FROM deck_tags dt
            JOIN tags t USING(slug)
            WHERE dt.deck_id=d.deck_id
                AND (LOCATE(LOWER(?), LOWER(t.name))>0
                    OR LOCATE(LOWER(?), LOWER(t.slug))>0))
            OR EXISTS(SELECT 1
            FROM cards c
            JOIN blocks b USING(card_id)
            JOIN assets a USING(asset_id)
            WHERE c.deck_id=d.deck_id
                AND LOCATE(LOWER(?), LOWER(a.body))>0))
        AND (?=''
            OR d.source_code=?)
        AND (?=''
            OR d.target_code=?)
        AND (?=''
            OR EXISTS(SELECT 1
            FROM deck_tags dt
            WHERE dt.deck_id=d.deck_id
                AND dt.slug=?))";
    let mut tx = db.begin().await?;
    let count: i64 = sqlx::query_scalar(&format!("SELECT COUNT(*) FROM decks d {where_sql}"))
        .bind(q)
        .bind(q)
        .bind(q)
        .bind(q)
        .bind(q)
        .bind(source)
        .bind(source)
        .bind(target)
        .bind(target)
        .bind(tag)
        .bind(tag)
        .fetch_one(&mut *tx)
        .await?;
    let order = if filter.sort.as_deref() == Some("popular") {
        "(SELECT COUNT(*) FROM deck_subscriptions s WHERE s.deck_id=d.deck_id) DESC,d.created_at DESC,d.deck_id DESC"
    } else {
        "d.created_at DESC,d.deck_id DESC"
    };
    let sql = format!("{SUMMARY} {where_sql} ORDER BY {order} LIMIT ? OFFSET ?");
    let items = sqlx::query_as(&sql)
        .bind(user)
        .bind(user)
        .bind(q)
        .bind(q)
        .bind(q)
        .bind(q)
        .bind(q)
        .bind(source)
        .bind(source)
        .bind(target)
        .bind(target)
        .bind(tag)
        .bind(tag)
        .bind(page.limit())
        .bind(page.offset())
        .fetch_all(&mut *tx)
        .await?;
    tx.commit().await?;
    Ok(page.finish(items, count as u64))
}

async fn tags(
    tx: &mut Transaction<'_, MySql>,
    id: u64,
    values: &[(String, String)],
) -> sqlx::Result<()> {
    for (slug, name) in values {
        sqlx::query(
            "INSERT INTO tags(slug,name) VALUES (?,?) ON DUPLICATE KEY UPDATE slug=VALUES(slug)",
        )
        .bind(slug)
        .bind(name)
        .execute(&mut **tx)
        .await?;
        sqlx::query("INSERT IGNORE INTO deck_tags(slug,deck_id) VALUES (?,?)")
            .bind(slug)
            .bind(id)
            .execute(&mut **tx)
            .await?;
    }
    Ok(())
}

async fn insert_text_card(
    tx: &mut Transaction<'_, MySql>,
    user: u64,
    id: u64,
    position: u32,
    term: String,
    translation: String,
) -> sqlx::Result<()> {
    let card = sqlx::query("INSERT INTO cards(deck_id,position) VALUES (?,?)")
        .bind(id)
        .bind(position)
        .execute(&mut **tx)
        .await?
        .last_insert_id();
    for (block_position, body) in [(1, term), (2, translation)] {
        let asset = sqlx::query("INSERT INTO assets(uploader_id,kind,body) VALUES (?,'TEXT',?)")
            .bind(user)
            .bind(body)
            .execute(&mut **tx)
            .await?
            .last_insert_id();
        sqlx::query(
            "INSERT INTO blocks(card_id,asset_id,position,mode,base_weight) VALUES (?,?,?,'TEXT',1)",
        )
            .bind(card)
            .bind(asset)
            .bind(block_position)
            .execute(&mut **tx)
            .await?;
    }
    Ok(())
}

pub async fn create(
    db: &MySqlPool,
    user: u64,
    input: UserDeckInput,
    tag_values: Vec<(String, String)>,
    cards: Vec<(String, String)>,
) -> sqlx::Result<u64> {
    let mut tx = db.begin().await?;
    let id=sqlx::query(
        "INSERT INTO decks(creator_id,owner_id,source_code,target_code,title,is_public) VALUES (?,?,?,?,?,?)",
    )
 .bind(user)
 .bind(user)
 .bind(input.source_code)
 .bind(input.target_code)
 .bind(input.title)
 .bind(input.is_public)
 .execute(&mut *tx)
 .await?
 .last_insert_id();
    tags(&mut tx, id, &tag_values).await?;
    for (index, (term, translation)) in cards.into_iter().enumerate() {
        insert_text_card(&mut tx, user, id, index as u32 + 1, term, translation).await?;
    }
    deck_undo::remember_creation(&mut tx, id, user).await?;
    tx.commit().await?;
    Ok(id)
}

pub async fn fork(db: &MySqlPool, user: u64, id: u64) -> sqlx::Result<u64> {
    let mut tx = db.begin().await?;
    let source:Option<(u64,String,String,String)>=sqlx::query_as(
        "SELECT creator_id,title,source_code,target_code FROM decks WHERE deck_id=? AND is_public=1",
    )
        .bind(id)
        .fetch_optional(&mut *tx)
        .await?;
    let Some((creator, title, source_code, target_code)) = source else {
        return Err(sqlx::Error::RowNotFound);
    };
    let suffix = " (копия)";
    let title = format!(
        "{}{suffix}",
        title
            .chars()
            .take(255 - suffix.chars().count())
            .collect::<String>()
    );
    let new=sqlx::query(
        "INSERT INTO decks(creator_id, owner_id, source_code, target_code, parent_deck_id, title, is_public)
        VALUES (?, ?, ?, ?, ?, ?, 0)",
    )
 .bind(creator)
 .bind(user)
 .bind(source_code)
 .bind(target_code)
 .bind(id)
 .bind(title)
 .execute(&mut *tx)
 .await?
 .last_insert_id();
    sqlx::query(
        "INSERT INTO cards(deck_id,position) SELECT ?,position FROM cards WHERE deck_id=? ORDER BY position",
    )
        .bind(new)
        .bind(id)
        .execute(&mut *tx)
        .await?;
    sqlx::query("INSERT INTO deck_tags(slug,deck_id) SELECT slug,? FROM deck_tags WHERE deck_id=?")
        .bind(new)
        .bind(id)
        .execute(&mut *tx)
        .await?;

    let rows = sqlx::query_as::<_, DeckBlockCopy>(
        "SELECT c.position AS card_position, b.position AS block_position,
            a.kind, a.body, a.file_uri, a.mime_type, a.file_data, b.mode, b.base_weight
        FROM cards c
        JOIN blocks b USING(card_id)
        JOIN assets a USING(asset_id)
        WHERE c.deck_id=?
        ORDER BY c.position, b.position",
    )
    .bind(id)
    .fetch_all(&mut *tx)
    .await?;
    for DeckBlockCopy {
        card_position,
        block_position,
        kind,
        body,
        file_uri,
        mime_type,
        file_data,
        mode,
        base_weight,
    } in rows
    {
        let card: u64 =
            sqlx::query_scalar("SELECT card_id FROM cards WHERE deck_id=? AND position=?")
                .bind(new)
                .bind(card_position)
                .fetch_one(&mut *tx)
                .await?;
        let asset=sqlx::query(
            "INSERT INTO assets(uploader_id,kind,body,file_uri,mime_type,file_data) VALUES (?,?,?,?,?,?)",
        )
            .bind(user)
            .bind(kind)
            .bind(body)
            .bind(file_uri)
            .bind(mime_type)
            .bind(file_data)
            .execute(&mut *tx)
            .await?
            .last_insert_id();
        sqlx::query(
            "INSERT INTO blocks(card_id,asset_id,position,mode,base_weight) VALUES (?,?,?,?,?)",
        )
        .bind(card)
        .bind(asset)
        .bind(block_position)
        .bind(mode)
        .bind(base_weight)
        .execute(&mut *tx)
        .await?;
    }
    tx.commit().await?;
    Ok(new)
}

pub async fn detail(
    db: &MySqlPool,
    user: u64,
    id: u64,
    page: crate::common::pagination::Pagination,
) -> sqlx::Result<UserDeckDetails> {
    let mut tx = db.begin().await?;
    let sql = format!(
        "{SUMMARY}
        WHERE d.deck_id=?
            AND (d.is_public=1
                OR d.owner_id=?
                OR EXISTS(SELECT 1
                FROM deck_subscriptions s
                WHERE s.deck_id=d.deck_id
                    AND s.user_id=?))"
    );
    let deck: UserDeckSummary = sqlx::query_as(&sql)
        .bind(user)
        .bind(user)
        .bind(id)
        .bind(user)
        .bind(user)
        .fetch_one(&mut *tx)
        .await?;
    let cards = sqlx::query_as(
        "SELECT c.card_id, c.position, MAX(CASE WHEN b.position=1 THEN a.body END) term, MAX(CASE WHEN b.position=2 THEN a.body END) translation
        FROM cards c
        LEFT JOIN blocks b USING(card_id)
        LEFT JOIN assets a USING(asset_id)
        WHERE c.deck_id=?
        GROUP BY c.card_id, c.position
        ORDER BY c.position,c.card_id LIMIT ? OFFSET ?",
    )
    .bind(id)
    .bind(page.limit())
    .bind(page.offset())
    .fetch_all(&mut *tx)
    .await?;
    let editable = deck.owner_id == user;
    let undo = if editable {
        deck_undo::available(&mut tx, id, user).await?
    } else {
        None
    };
    tx.commit().await?;
    Ok(UserDeckDetails {
        undo,
        cards_meta: page.meta(deck.card_count as u64),
        deck,
        cards,
        editable,
    })
}

pub async fn subscribe(db: &MySqlPool, user: u64, id: u64) -> sqlx::Result<()> {
    sqlx::query(
        "INSERT INTO deck_subscriptions(user_id, deck_id) SELECT ?, deck_id
        FROM decks
        WHERE deck_id=?
            AND is_public=1
        ON DUPLICATE KEY UPDATE subscribed_at=deck_subscriptions.subscribed_at",
    )
    .bind(user)
    .bind(id)
    .execute(db)
    .await?;
    Ok(())
}

pub async fn unsubscribe(db: &MySqlPool, user: u64, id: u64) -> sqlx::Result<()> {
    sqlx::query("DELETE FROM deck_subscriptions WHERE user_id=? AND deck_id=?")
        .bind(user)
        .bind(id)
        .execute(db)
        .await?;
    Ok(())
}

pub async fn append_card(
    db: &MySqlPool,
    user: u64,
    id: u64,
    term: String,
    translation: String,
) -> sqlx::Result<()> {
    let mut tx = db.begin().await?;
    sqlx::query_scalar::<_, u64>(
        "SELECT deck_id FROM decks WHERE deck_id=? AND owner_id=? FOR UPDATE",
    )
    .bind(id)
    .bind(user)
    .fetch_one(&mut *tx)
    .await?;
    let next_position: i64 =
        sqlx::query_scalar("SELECT COALESCE(MAX(position),0)+1 FROM cards WHERE deck_id=?")
            .bind(id)
            .fetch_one(&mut *tx)
            .await?;
    let position = u32::try_from(next_position)
        .map_err(|_| sqlx::Error::Protocol("Card position exceeds the supported range".into()))?;
    insert_text_card(&mut tx, user, id, position, term, translation).await?;
    tx.commit().await
}

pub async fn append_cards(
    db: &MySqlPool,
    user: u64,
    id: u64,
    cards: Vec<(String, String)>,
) -> sqlx::Result<usize> {
    let mut tx = db.begin().await?;
    sqlx::query_scalar::<_, u64>(
        "SELECT deck_id FROM decks WHERE deck_id=? AND owner_id=? FOR UPDATE",
    )
    .bind(id)
    .bind(user)
    .fetch_one(&mut *tx)
    .await?;
    let mut position: i64 =
        sqlx::query_scalar("SELECT COALESCE(MAX(position),0)+1 FROM cards WHERE deck_id=?")
            .bind(id)
            .fetch_one(&mut *tx)
            .await?;
    let count = cards.len();
    for (term, translation) in cards {
        let card_position = u32::try_from(position).map_err(|_| {
            sqlx::Error::Protocol("Card position exceeds the supported range".into())
        })?;
        insert_text_card(&mut tx, user, id, card_position, term, translation).await?;
        position = position.checked_add(1).ok_or_else(|| {
            sqlx::Error::Protocol("Card position exceeds the supported range".into())
        })?;
    }
    tx.commit().await?;
    Ok(count)
}

pub async fn delete_card(db: &MySqlPool, user: u64, id: u64, card: u64) -> sqlx::Result<()> {
    let mut tx = db.begin().await?;
    sqlx::query_scalar::<_, u64>(
        "SELECT deck_id FROM decks WHERE deck_id=? AND owner_id=? FOR UPDATE",
    )
    .bind(id)
    .bind(user)
    .fetch_one(&mut *tx)
    .await?;
    sqlx::query(
        "DELETE FROM blocks WHERE card_id=? AND EXISTS(SELECT 1 FROM cards WHERE card_id=? AND deck_id=?)",
    )
        .bind(card)
        .bind(card)
        .bind(id)
        .execute(&mut *tx)
        .await?;
    sqlx::query("DELETE FROM cards WHERE card_id=? AND deck_id=?")
        .bind(card)
        .bind(id)
        .execute(&mut *tx)
        .await?;
    tx.commit().await?;
    Ok(())
}

pub async fn delete_owned_deck(db: &MySqlPool, user: u64, id: u64) -> sqlx::Result<()> {
    let mut tx = db.begin().await?;
    sqlx::query_scalar::<_, u64>(
        "SELECT deck_id FROM decks WHERE deck_id=? AND owner_id=? FOR UPDATE",
    )
    .bind(id)
    .bind(user)
    .fetch_one(&mut *tx)
    .await?;
    delete_deck_contents(&mut tx, id).await?;
    tx.commit().await
}

pub async fn delete_deck_as_admin(db: &MySqlPool, id: u64) -> sqlx::Result<()> {
    let mut tx = db.begin().await?;
    sqlx::query_scalar::<_, u64>("SELECT deck_id FROM decks WHERE deck_id=? FOR UPDATE")
        .bind(id)
        .fetch_one(&mut *tx)
        .await?;
    delete_deck_contents(&mut tx, id).await?;
    tx.commit().await
}

async fn delete_deck_contents(tx: &mut Transaction<'_, MySql>, id: u64) -> sqlx::Result<()> {
    let module_ids: Vec<u64> =
        sqlx::query_scalar("SELECT module_id FROM module_decks WHERE deck_id=?")
            .bind(id)
            .fetch_all(&mut **tx)
            .await?;
    sqlx::query("UPDATE decks SET parent_deck_id=NULL WHERE parent_deck_id=?")
        .bind(id)
        .execute(&mut **tx)
        .await?;
    sqlx::query("DELETE a FROM answers a JOIN study_sessions ss USING(session_id) JOIN lessons l ON l.lesson_id=ss.lesson_id JOIN module_decks md ON md.module_id=l.module_id WHERE md.deck_id=?")
        .bind(id).execute(&mut **tx).await?;
    sqlx::query("DELETE a FROM answers a JOIN study_sessions ss USING(session_id) JOIN exams e ON e.module_id=ss.exam_module_id JOIN module_decks md ON md.module_id=e.module_id WHERE md.deck_id=?")
        .bind(id).execute(&mut **tx).await?;
    sqlx::query("DELETE ss FROM study_sessions ss JOIN lessons l ON l.lesson_id=ss.lesson_id JOIN module_decks md ON md.module_id=l.module_id WHERE md.deck_id=?")
        .bind(id).execute(&mut **tx).await?;
    sqlx::query("DELETE ss FROM study_sessions ss JOIN exams e ON e.module_id=ss.exam_module_id JOIN module_decks md ON md.module_id=e.module_id WHERE md.deck_id=?")
        .bind(id).execute(&mut **tx).await?;
    sqlx::query("DELETE lc FROM lesson_completions lc JOIN lessons l USING(lesson_id) JOIN module_decks md ON md.module_id=l.module_id WHERE md.deck_id=?")
        .bind(id).execute(&mut **tx).await?;
    sqlx::query("DELETE lt FROM lesson_tasks lt JOIN lessons l USING(lesson_id) JOIN module_decks md ON md.module_id=l.module_id WHERE md.deck_id=?")
        .bind(id).execute(&mut **tx).await?;
    sqlx::query("DELETE l FROM lessons l JOIN module_decks md ON md.module_id=l.module_id WHERE md.deck_id=?")
        .bind(id).execute(&mut **tx).await?;
    sqlx::query(
        "DELETE e FROM exams e JOIN module_decks md ON md.module_id=e.module_id WHERE md.deck_id=?",
    )
    .bind(id)
    .execute(&mut **tx)
    .await?;
    for module_id in module_ids {
        sqlx::query("DELETE FROM module_decks WHERE module_id=?")
            .bind(module_id)
            .execute(&mut **tx)
            .await?;
        sqlx::query("DELETE FROM modules WHERE module_id=?")
            .bind(module_id)
            .execute(&mut **tx)
            .await?;
    }
    sqlx::query("DELETE a FROM answers a JOIN blocks b USING(block_id) JOIN cards c USING(card_id) WHERE c.deck_id=?")
        .bind(id).execute(&mut **tx).await?;
    sqlx::query("DELETE p FROM block_progress p JOIN blocks b USING(block_id) JOIN cards c USING(card_id) WHERE c.deck_id=?")
        .bind(id).execute(&mut **tx).await?;
    delete_cards_and_tags(tx, id).await?;
    sqlx::query("DELETE FROM deck_subscriptions WHERE deck_id=?")
        .bind(id)
        .execute(&mut **tx)
        .await?;
    sqlx::query("DELETE FROM decks WHERE deck_id=?")
        .bind(id)
        .execute(&mut **tx)
        .await?;
    Ok(())
}

pub async fn add_tag(
    db: &MySqlPool,
    user: u64,
    id: u64,
    tag: (String, String),
) -> sqlx::Result<()> {
    let mut tx = db.begin().await?;
    sqlx::query_scalar::<_, u64>(
        "SELECT deck_id FROM decks WHERE deck_id=? AND owner_id=? FOR UPDATE",
    )
    .bind(id)
    .bind(user)
    .fetch_one(&mut *tx)
    .await?;
    tags(&mut tx, id, &[tag]).await?;
    tx.commit().await
}

pub async fn remove_tag(db: &MySqlPool, user: u64, id: u64, slug: &str) -> sqlx::Result<()> {
    let mut tx = db.begin().await?;
    sqlx::query_scalar::<_, u64>(
        "SELECT deck_id FROM decks WHERE deck_id=? AND owner_id=? FOR UPDATE",
    )
    .bind(id)
    .bind(user)
    .fetch_one(&mut *tx)
    .await?;
    sqlx::query("DELETE FROM deck_tags WHERE deck_id=? AND slug=?")
        .bind(id)
        .bind(slug)
        .execute(&mut *tx)
        .await?;
    tx.commit().await
}

pub async fn update_metadata(
    db: &MySqlPool,
    user: u64,
    id: u64,
    title: String,
    source: String,
    target: String,
    is_public: bool,
) -> sqlx::Result<()> {
    let after = deck_undo::Metadata {
        title,
        source_code: source,
        target_code: target,
        is_public,
    };
    deck_undo::update(db, id, user, after).await
}

pub async fn words(
    db: &MySqlPool,
    user: u64,
    page: Pagination,
    filter: &CatalogFilter,
) -> sqlx::Result<Page<crate::models::content::WordRow>> {
    let source = filter.source.as_deref().unwrap_or_default();
    let target = filter.target.as_deref().unwrap_or_default();
    let search = filter.q.as_deref().unwrap_or_default().trim();
    let from = "FROM decks d JOIN cards c USING(deck_id)
        LEFT JOIN blocks b ON b.card_id=c.card_id AND b.position=1
        LEFT JOIN assets a ON a.asset_id=b.asset_id
        LEFT JOIN blocks t ON t.card_id=c.card_id AND t.position=2
        LEFT JOIN assets z ON z.asset_id=t.asset_id
        WHERE (d.owner_id=? OR EXISTS(SELECT 1 FROM deck_subscriptions s WHERE s.deck_id=d.deck_id AND s.user_id=?))
        AND (?='' OR d.source_code=?) AND (?='' OR d.target_code=?)
        AND (?='' OR LOCATE(LOWER(?),LOWER(CONCAT_WS(' ',a.body,z.body,d.title)))>0)";
    let mut tx = db.begin().await?;
    let total: i64 = sqlx::query_scalar(&format!("SELECT COUNT(*) {from}"))
        .bind(user)
        .bind(user)
        .bind(source)
        .bind(source)
        .bind(target)
        .bind(target)
        .bind(search)
        .bind(search)
        .fetch_one(&mut *tx)
        .await?;
    let items = sqlx::query_as(&format!(
        "SELECT c.card_id,c.position,a.body term,z.body translation,d.deck_id,d.title,d.source_code,d.target_code {from}
        ORDER BY d.created_at DESC,d.deck_id DESC,c.position,c.card_id LIMIT ? OFFSET ?"
    ))
    .bind(user)
    .bind(user)
    .bind(source)
    .bind(source)
    .bind(target)
    .bind(target)
    .bind(search)
    .bind(search)
    .bind(page.limit())
    .bind(page.offset())
    .fetch_all(&mut *tx)
    .await?;
    tx.commit().await?;
    Ok(page.finish(items, total as u64))
}

pub(super) async fn delete_cards_and_tags(
    tx: &mut Transaction<'_, MySql>,
    id: u64,
) -> sqlx::Result<()> {
    let asset_ids: Vec<u64> = sqlx::query_scalar(
        "SELECT DISTINCT b.asset_id FROM blocks b JOIN cards c USING(card_id) WHERE c.deck_id=?",
    )
    .bind(id)
    .fetch_all(&mut **tx)
    .await?;
    sqlx::query("DELETE b FROM blocks b JOIN cards c USING(card_id) WHERE c.deck_id=?")
        .bind(id)
        .execute(&mut **tx)
        .await?;
    sqlx::query("DELETE FROM cards WHERE deck_id=?")
        .bind(id)
        .execute(&mut **tx)
        .await?;
    for asset_id in asset_ids {
        sqlx::query("DELETE a FROM assets a WHERE a.asset_id=? AND NOT EXISTS (SELECT 1 FROM blocks b WHERE b.asset_id=a.asset_id) AND NOT EXISTS (SELECT 1 FROM users u WHERE u.avatar_asset_id=a.asset_id)")
            .bind(asset_id).execute(&mut **tx).await?;
    }
    sqlx::query("DELETE FROM deck_tags WHERE deck_id=?")
        .bind(id)
        .execute(&mut **tx)
        .await?;
    Ok(())
}
