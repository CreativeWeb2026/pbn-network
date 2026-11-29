use crate::error::{AppError, AppResult};
use crate::models::{Article, NewArticle};
use crate::state::AppState;
use rusqlite::params;
use std::sync::Arc;
use tauri::State;

fn map_article(row: &rusqlite::Row<'_>) -> rusqlite::Result<Article> {
    Ok(Article {
        id: row.get(0)?,
        campaign_id: row.get(1)?,
        lot_id: row.get(2)?,
        account_id: row.get(3)?,
        url: row.get(4)?,
        title: row.get(5)?,
        seo_keyword: row.get(6)?,
        tier: row.get(7)?,
        status: row.get(8)?,
        inbound_count: row.get(9)?,
        outbound_count: row.get(10)?,
        account_username: row.get(11)?,
        lot_name: row.get(12)?,
    })
}

const ARTICLE_SELECT: &str = "
SELECT a.id, a.campaign_id, a.lot_id, a.account_id, a.url, a.title, a.seo_keyword,
       a.tier, a.status,
       (SELECT COUNT(*) FROM link l WHERE l.to_article_id = a.id) AS inbound_count,
       (SELECT COUNT(*) FROM link l WHERE l.from_article_id = a.id) AS outbound_count,
       acc.username, lot.name
FROM article a
LEFT JOIN account acc ON acc.id = a.account_id
LEFT JOIN lot ON lot.id = a.lot_id
";

#[tauri::command]
pub fn list_articles(
    state: State<'_, Arc<AppState>>,
    campaign_id: i64,
    lot_id: Option<i64>,
) -> AppResult<Vec<Article>> {
    let conn = state.conn.lock();
    if let Some(lid) = lot_id {
        let mut stmt = conn.prepare(&format!(
            "{ARTICLE_SELECT} WHERE a.campaign_id = ?1 AND a.lot_id = ?2
             ORDER BY a.tier, a.id"
        ))?;
        let rows = stmt.query_map(params![campaign_id, lid], map_article)?;
        Ok(rows.collect::<Result<Vec<_>, _>>()?)
    } else {
        let mut stmt = conn.prepare(&format!(
            "{ARTICLE_SELECT} WHERE a.campaign_id = ?1
             ORDER BY COALESCE(lot.sort_order, 9999), a.tier, a.id"
        ))?;
        let rows = stmt.query_map(params![campaign_id], map_article)?;
        Ok(rows.collect::<Result<Vec<_>, _>>()?)
    }
}

#[tauri::command]
pub fn get_article(state: State<'_, Arc<AppState>>, id: i64) -> AppResult<Article> {
    let conn = state.conn.lock();
    conn.query_row(
        &format!("{ARTICLE_SELECT} WHERE a.id = ?1"),
        params![id],
        map_article,
    )
    .map_err(|_| AppError::NotFound(format!("article {id}")))
}

#[tauri::command]
pub fn create_article(
    state: State<'_, Arc<AppState>>,
    input: NewArticle,
) -> AppResult<Article> {
    let status = input
        .status
        .unwrap_or_else(|| {
            if input.url.as_ref().map(|u| !u.trim().is_empty()).unwrap_or(false) {
                "published".into()
            } else {
                "draft".into()
            }
        });
    let conn = state.conn.lock();
    conn.execute(
        "INSERT INTO article(campaign_id, lot_id, account_id, url, title, seo_keyword, tier, status)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)",
        params![
            input.campaign_id,
            input.lot_id,
            input.account_id,
            input.url,
            input.title,
            input.seo_keyword,
            input.tier,
            status
        ],
    )?;
    let id = conn.last_insert_rowid();
    conn.query_row(
        &format!("{ARTICLE_SELECT} WHERE a.id = ?1"),
        params![id],
        map_article,
    )
    .map_err(AppError::from)
}

#[tauri::command]
pub fn update_article(
    state: State<'_, Arc<AppState>>,
    id: i64,
    input: NewArticle,
) -> AppResult<Article> {
    let status = input.status.unwrap_or_else(|| "draft".into());
    let conn = state.conn.lock();
    let n = conn.execute(
        "UPDATE article SET campaign_id = ?1, lot_id = ?2, account_id = ?3, url = ?4,
         title = ?5, seo_keyword = ?6, tier = ?7, status = ?8,
         updated_at = datetime('now')
         WHERE id = ?9",
        params![
            input.campaign_id,
            input.lot_id,
            input.account_id,
            input.url,
            input.title,
            input.seo_keyword,
            input.tier,
            status,
            id
        ],
    )?;
    if n == 0 {
        return Err(AppError::NotFound(format!("article {id}")));
    }
    conn.query_row(
        &format!("{ARTICLE_SELECT} WHERE a.id = ?1"),
        params![id],
        map_article,
    )
    .map_err(AppError::from)
}

#[tauri::command]
pub fn delete_article(state: State<'_, Arc<AppState>>, id: i64) -> AppResult<()> {
    let conn = state.conn.lock();
    let n = conn.execute("DELETE FROM article WHERE id = ?1", params![id])?;
    if n == 0 {
        return Err(AppError::NotFound(format!("article {id}")));
    }
    Ok(())
}
