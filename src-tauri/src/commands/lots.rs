use crate::error::{AppError, AppResult};
use crate::models::{Lot, NewLot};
use crate::state::AppState;
use rusqlite::params;
use std::sync::Arc;
use tauri::State;

fn map_lot(row: &rusqlite::Row<'_>) -> rusqlite::Result<Lot> {
    Ok(Lot {
        id: row.get(0)?,
        campaign_id: row.get(1)?,
        name: row.get(2)?,
        sort_order: row.get(3)?,
    })
}

#[tauri::command]
pub fn list_lots(state: State<'_, Arc<AppState>>, campaign_id: i64) -> AppResult<Vec<Lot>> {
    let conn = state.conn.lock();
    let mut stmt = conn.prepare(
        "SELECT id, campaign_id, name, sort_order FROM lot
         WHERE campaign_id = ?1 ORDER BY sort_order, name",
    )?;
    let rows = stmt.query_map(params![campaign_id], map_lot)?;
    Ok(rows.collect::<Result<Vec<_>, _>>()?)
}

#[tauri::command]
pub fn create_lot(state: State<'_, Arc<AppState>>, input: NewLot) -> AppResult<Lot> {
    let conn = state.conn.lock();
    let order = input.sort_order.unwrap_or_else(|| {
        conn.query_row(
            "SELECT COALESCE(MAX(sort_order), 0) + 1 FROM lot WHERE campaign_id = ?1",
            params![input.campaign_id],
            |r| r.get::<_, i64>(0),
        )
        .unwrap_or(1)
    });
    conn.execute(
        "INSERT INTO lot(campaign_id, name, sort_order) VALUES (?1, ?2, ?3)",
        params![input.campaign_id, input.name.trim(), order],
    )?;
    let id = conn.last_insert_rowid();
    conn.query_row(
        "SELECT id, campaign_id, name, sort_order FROM lot WHERE id = ?1",
        params![id],
        map_lot,
    )
    .map_err(AppError::from)
}

#[tauri::command]
pub fn update_lot(
    state: State<'_, Arc<AppState>>,
    id: i64,
    name: String,
    sort_order: i64,
) -> AppResult<Lot> {
    let conn = state.conn.lock();
    let n = conn.execute(
        "UPDATE lot SET name = ?1, sort_order = ?2 WHERE id = ?3",
        params![name.trim(), sort_order, id],
    )?;
    if n == 0 {
        return Err(AppError::NotFound(format!("lot {id}")));
    }
    conn.query_row(
        "SELECT id, campaign_id, name, sort_order FROM lot WHERE id = ?1",
        params![id],
        map_lot,
    )
    .map_err(AppError::from)
}

#[tauri::command]
pub fn delete_lot(state: State<'_, Arc<AppState>>, id: i64) -> AppResult<()> {
    let conn = state.conn.lock();
    let n = conn.execute("DELETE FROM lot WHERE id = ?1", params![id])?;
    if n == 0 {
        return Err(AppError::NotFound(format!("lot {id}")));
    }
    Ok(())
}
