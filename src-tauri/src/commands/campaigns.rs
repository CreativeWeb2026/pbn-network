use crate::error::{AppError, AppResult};
use crate::models::{Campaign, NewCampaign};
use crate::state::AppState;
use rusqlite::params;
use std::sync::Arc;
use tauri::State;

fn map_campaign(row: &rusqlite::Row<'_>) -> rusqlite::Result<Campaign> {
    Ok(Campaign {
        id: row.get(0)?,
        name: row.get(1)?,
        money_site_url: row.get(2)?,
        niche: row.get(3)?,
        notes: row.get(4)?,
        created_at: row.get(5)?,
    })
}

#[tauri::command]
pub fn list_campaigns(state: State<'_, Arc<AppState>>) -> AppResult<Vec<Campaign>> {
    let conn = state.conn.lock();
    let mut stmt = conn.prepare(
        "SELECT id, name, money_site_url, niche, notes, created_at
         FROM campaign ORDER BY name COLLATE NOCASE",
    )?;
    let rows = stmt.query_map([], map_campaign)?;
    Ok(rows.collect::<Result<Vec<_>, _>>()?)
}

#[tauri::command]
pub fn get_campaign(state: State<'_, Arc<AppState>>, id: i64) -> AppResult<Campaign> {
    let conn = state.conn.lock();
    conn.query_row(
        "SELECT id, name, money_site_url, niche, notes, created_at
         FROM campaign WHERE id = ?1",
        params![id],
        map_campaign,
    )
    .map_err(|_| AppError::NotFound(format!("campaign {id}")))
}

#[tauri::command]
pub fn create_campaign(
    state: State<'_, Arc<AppState>>,
    input: NewCampaign,
) -> AppResult<Campaign> {
    let conn = state.conn.lock();
    conn.execute(
        "INSERT INTO campaign(name, money_site_url, niche, notes)
         VALUES (?1, ?2, ?3, ?4)",
        params![
            input.name.trim(),
            input.money_site_url,
            input.niche,
            input.notes
        ],
    )?;
    let id = conn.last_insert_rowid();
    conn.query_row(
        "SELECT id, name, money_site_url, niche, notes, created_at
         FROM campaign WHERE id = ?1",
        params![id],
        map_campaign,
    )
    .map_err(AppError::from)
}

#[tauri::command]
pub fn update_campaign(
    state: State<'_, Arc<AppState>>,
    id: i64,
    input: NewCampaign,
) -> AppResult<Campaign> {
    let conn = state.conn.lock();
    let n = conn.execute(
        "UPDATE campaign SET name = ?1, money_site_url = ?2, niche = ?3, notes = ?4
         WHERE id = ?5",
        params![
            input.name.trim(),
            input.money_site_url,
            input.niche,
            input.notes,
            id
        ],
    )?;
    if n == 0 {
        return Err(AppError::NotFound(format!("campaign {id}")));
    }
    conn.query_row(
        "SELECT id, name, money_site_url, niche, notes, created_at
         FROM campaign WHERE id = ?1",
        params![id],
        map_campaign,
    )
    .map_err(AppError::from)
}

#[tauri::command]
pub fn delete_campaign(state: State<'_, Arc<AppState>>, id: i64) -> AppResult<()> {
    let conn = state.conn.lock();
    let n = conn.execute("DELETE FROM campaign WHERE id = ?1", params![id])?;
    if n == 0 {
        return Err(AppError::NotFound(format!("campaign {id}")));
    }
    Ok(())
}
