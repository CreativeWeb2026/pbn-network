use crate::error::{AppError, AppResult};
use crate::models::{Account, NewAccount};
use crate::state::AppState;
use rusqlite::params;
use std::sync::Arc;
use tauri::State;

fn map_account(row: &rusqlite::Row<'_>) -> rusqlite::Result<Account> {
    let password_encrypted: Option<Vec<u8>> = row.get(4)?;
    Ok(Account {
        id: row.get(0)?,
        platform_id: row.get(1)?,
        username: row.get(2)?,
        email: row.get(3)?,
        notes: row.get(5)?,
        has_password: password_encrypted.as_ref().map(|b| !b.is_empty()).unwrap_or(false),
        platform_name: row.get(6)?,
    })
}

const ACCOUNT_SELECT: &str = "
SELECT a.id, a.platform_id, a.username, a.email, a.password_encrypted, a.notes, p.name
FROM account a
JOIN platform p ON p.id = a.platform_id
";

#[tauri::command]
pub fn list_accounts(
    state: State<'_, Arc<AppState>>,
    search: Option<String>,
) -> AppResult<Vec<Account>> {
    let conn = state.conn.lock();
    let q = search.unwrap_or_default().trim().to_lowercase();
    let mut stmt = if q.is_empty() {
        conn.prepare(&format!(
            "{ACCOUNT_SELECT} ORDER BY p.name COLLATE NOCASE, a.username COLLATE NOCASE"
        ))?
    } else {
        conn.prepare(&format!(
            "{ACCOUNT_SELECT}
             WHERE lower(a.username) LIKE ?1
                OR lower(COALESCE(a.email, '')) LIKE ?1
                OR lower(p.name) LIKE ?1
                OR lower(COALESCE(a.notes, '')) LIKE ?1
             ORDER BY p.name COLLATE NOCASE, a.username COLLATE NOCASE"
        ))?
    };

    let rows = if q.is_empty() {
        stmt.query_map([], map_account)?
            .collect::<Result<Vec<_>, _>>()?
    } else {
        let like = format!("%{q}%");
        stmt.query_map(params![like], map_account)?
            .collect::<Result<Vec<_>, _>>()?
    };
    Ok(rows)
}

#[tauri::command]
pub fn create_account(
    state: State<'_, Arc<AppState>>,
    input: NewAccount,
) -> AppResult<Account> {
    let encrypted = if let Some(pw) = input.password.as_ref().filter(|s| !s.is_empty()) {
        let key = state.require_vault()?;
        Some(key.encrypt(pw)?)
    } else {
        None
    };

    let conn = state.conn.lock();
    conn.execute(
        "INSERT INTO account(platform_id, username, email, password_encrypted, notes)
         VALUES (?1, ?2, ?3, ?4, ?5)",
        params![
            input.platform_id,
            input.username.trim(),
            input.email,
            encrypted,
            input.notes
        ],
    )?;
    let id = conn.last_insert_rowid();
    conn.query_row(
        &format!("{ACCOUNT_SELECT} WHERE a.id = ?1"),
        params![id],
        map_account,
    )
    .map_err(AppError::from)
}

#[tauri::command]
pub fn update_account(
    state: State<'_, Arc<AppState>>,
    id: i64,
    input: NewAccount,
) -> AppResult<Account> {
    let encrypted_update = if let Some(pw) = input.password.as_ref() {
        if pw.is_empty() {
            None
        } else {
            let key = state.require_vault()?;
            Some(Some(key.encrypt(pw)?))
        }
    } else {
        None
    };

    let conn = state.conn.lock();
    let n = if let Some(blob) = encrypted_update {
        conn.execute(
            "UPDATE account SET platform_id = ?1, username = ?2, email = ?3,
             password_encrypted = ?4, notes = ?5 WHERE id = ?6",
            params![
                input.platform_id,
                input.username.trim(),
                input.email,
                blob,
                input.notes,
                id
            ],
        )?
    } else {
        conn.execute(
            "UPDATE account SET platform_id = ?1, username = ?2, email = ?3, notes = ?4
             WHERE id = ?5",
            params![
                input.platform_id,
                input.username.trim(),
                input.email,
                input.notes,
                id
            ],
        )?
    };
    if n == 0 {
        return Err(AppError::NotFound(format!("account {id}")));
    }
    conn.query_row(
        &format!("{ACCOUNT_SELECT} WHERE a.id = ?1"),
        params![id],
        map_account,
    )
    .map_err(AppError::from)
}

#[tauri::command]
pub fn delete_account(state: State<'_, Arc<AppState>>, id: i64) -> AppResult<()> {
    let conn = state.conn.lock();
    let n = conn.execute("DELETE FROM account WHERE id = ?1", params![id])?;
    if n == 0 {
        return Err(AppError::NotFound(format!("account {id}")));
    }
    Ok(())
}

#[tauri::command]
pub fn reveal_account_password(
    state: State<'_, Arc<AppState>>,
    id: i64,
) -> AppResult<String> {
    let key = state.require_vault()?;
    let conn = state.conn.lock();
    let blob: Option<Vec<u8>> = conn
        .query_row(
            "SELECT password_encrypted FROM account WHERE id = ?1",
            params![id],
            |r| r.get(0),
        )
        .map_err(|_| AppError::NotFound(format!("account {id}")))?;
    match blob {
        Some(b) if !b.is_empty() => key.decrypt(&b),
        _ => Err(AppError::Message("no password stored".into())),
    }
}
