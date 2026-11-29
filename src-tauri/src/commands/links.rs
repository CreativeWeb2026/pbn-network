use crate::error::{AppError, AppResult};
use crate::models::{Link, NewLink};
use crate::state::AppState;
use rusqlite::params;
use std::sync::Arc;
use tauri::State;

fn map_link(row: &rusqlite::Row<'_>) -> rusqlite::Result<Link> {
    Ok(Link {
        id: row.get(0)?,
        from_article_id: row.get(1)?,
        to_article_id: row.get(2)?,
        anchor_text: row.get(3)?,
        status: row.get(4)?,
        from_url: row.get(5)?,
        to_url: row.get(6)?,
        from_tier: row.get(7)?,
        to_tier: row.get(8)?,
    })
}

const LINK_SELECT: &str = "
SELECT l.id, l.from_article_id, l.to_article_id, l.anchor_text, l.status,
       fa.url, ta.url, fa.tier, ta.tier
FROM link l
JOIN article fa ON fa.id = l.from_article_id
JOIN article ta ON ta.id = l.to_article_id
";

#[tauri::command]
pub fn list_links(
    state: State<'_, Arc<AppState>>,
    campaign_id: i64,
) -> AppResult<Vec<Link>> {
    let conn = state.conn.lock();
    let mut stmt = conn.prepare(&format!(
        "{LINK_SELECT}
         WHERE fa.campaign_id = ?1 OR ta.campaign_id = ?1
         ORDER BY l.id DESC"
    ))?;
    let rows = stmt.query_map(params![campaign_id], map_link)?;
    Ok(rows.collect::<Result<Vec<_>, _>>()?)
}

#[tauri::command]
pub fn create_link(state: State<'_, Arc<AppState>>, input: NewLink) -> AppResult<Link> {
    let status = input.status.unwrap_or_else(|| "planned".into());
    let conn = state.conn.lock();
    conn.execute(
        "INSERT INTO link(from_article_id, to_article_id, anchor_text, status)
         VALUES (?1, ?2, ?3, ?4)",
        params![
            input.from_article_id,
            input.to_article_id,
            input.anchor_text,
            status
        ],
    )?;
    let id = conn.last_insert_rowid();

    // Promote target article to linked when it gains an inbound link.
    conn.execute(
        "UPDATE article SET status = 'linked', updated_at = datetime('now')
         WHERE id = ?1 AND status IN ('published', 'draft')",
        params![input.to_article_id],
    )?;

    conn.query_row(
        &format!("{LINK_SELECT} WHERE l.id = ?1"),
        params![id],
        map_link,
    )
    .map_err(AppError::from)
}

#[tauri::command]
pub fn update_link_status(
    state: State<'_, Arc<AppState>>,
    id: i64,
    status: String,
) -> AppResult<Link> {
    let conn = state.conn.lock();
    let n = conn.execute(
        "UPDATE link SET status = ?1 WHERE id = ?2",
        params![status, id],
    )?;
    if n == 0 {
        return Err(AppError::NotFound(format!("link {id}")));
    }
    conn.query_row(
        &format!("{LINK_SELECT} WHERE l.id = ?1"),
        params![id],
        map_link,
    )
    .map_err(AppError::from)
}

#[tauri::command]
pub fn delete_link(state: State<'_, Arc<AppState>>, id: i64) -> AppResult<()> {
    let conn = state.conn.lock();
    let n = conn.execute("DELETE FROM link WHERE id = ?1", params![id])?;
    if n == 0 {
        return Err(AppError::NotFound(format!("link {id}")));
    }
    Ok(())
}
