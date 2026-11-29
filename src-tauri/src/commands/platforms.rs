use crate::error::{AppError, AppResult};
use crate::models::{NewPlatform, Platform};
use crate::state::AppState;
use rusqlite::params;
use std::sync::Arc;
use tauri::State;

fn map_platform(row: &rusqlite::Row<'_>) -> rusqlite::Result<Platform> {
    Ok(Platform {
        id: row.get(0)?,
        name: row.get(1)?,
        base_url: row.get(2)?,
        login_url: row.get(3)?,
        notes: row.get(4)?,
    })
}

#[tauri::command]
pub fn list_platforms(state: State<'_, Arc<AppState>>) -> AppResult<Vec<Platform>> {
    let conn = state.conn.lock();
    let mut stmt = conn.prepare(
        "SELECT id, name, base_url, login_url, notes FROM platform
         ORDER BY name COLLATE NOCASE",
    )?;
    let rows = stmt.query_map([], map_platform)?;
    Ok(rows.collect::<Result<Vec<_>, _>>()?)
}

#[tauri::command]
pub fn create_platform(
    state: State<'_, Arc<AppState>>,
    input: NewPlatform,
) -> AppResult<Platform> {
    let conn = state.conn.lock();
    conn.execute(
        "INSERT INTO platform(name, base_url, login_url, notes)
         VALUES (?1, ?2, ?3, ?4)",
        params![
            input.name.trim(),
            input.base_url,
            input.login_url,
            input.notes
        ],
    )?;
    let id = conn.last_insert_rowid();
    conn.query_row(
        "SELECT id, name, base_url, login_url, notes FROM platform WHERE id = ?1",
        params![id],
        map_platform,
    )
    .map_err(AppError::from)
}

#[tauri::command]
pub fn update_platform(
    state: State<'_, Arc<AppState>>,
    id: i64,
    input: NewPlatform,
) -> AppResult<Platform> {
    let conn = state.conn.lock();
    let n = conn.execute(
        "UPDATE platform SET name = ?1, base_url = ?2, login_url = ?3, notes = ?4
         WHERE id = ?5",
        params![
            input.name.trim(),
            input.base_url,
            input.login_url,
            input.notes,
            id
        ],
    )?;
    if n == 0 {
        return Err(AppError::NotFound(format!("platform {id}")));
    }
    conn.query_row(
        "SELECT id, name, base_url, login_url, notes FROM platform WHERE id = ?1",
        params![id],
        map_platform,
    )
    .map_err(AppError::from)
}

#[tauri::command]
pub fn delete_platform(state: State<'_, Arc<AppState>>, id: i64) -> AppResult<()> {
    let conn = state.conn.lock();
    let n = conn.execute("DELETE FROM platform WHERE id = ?1", params![id])?;
    if n == 0 {
        return Err(AppError::NotFound(format!("platform {id}")));
    }
    Ok(())
}
