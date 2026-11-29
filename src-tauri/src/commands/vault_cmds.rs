use crate::error::AppResult;
use crate::models::VaultStatus;
use crate::state::AppState;
use crate::vault;
use std::sync::Arc;
use tauri::State;

#[tauri::command]
pub fn vault_status(state: State<'_, Arc<AppState>>) -> AppResult<VaultStatus> {
    let conn = state.conn.lock();
    Ok(VaultStatus {
        initialized: vault::is_initialized(&conn)?,
        unlocked: state.is_unlocked(),
    })
}

#[tauri::command]
pub fn vault_initialize(state: State<'_, Arc<AppState>>, password: String) -> AppResult<()> {
    let conn = state.conn.lock();
    let key = vault::initialize(&conn, &password)?;
    drop(conn);
    state.set_vault(Some(key));
    Ok(())
}

#[tauri::command]
pub fn vault_unlock(state: State<'_, Arc<AppState>>, password: String) -> AppResult<()> {
    let conn = state.conn.lock();
    let key = vault::unlock(&conn, &password)?;
    drop(conn);
    state.set_vault(Some(key));
    Ok(())
}

#[tauri::command]
pub fn vault_lock(state: State<'_, Arc<AppState>>) -> AppResult<()> {
    state.set_vault(None);
    Ok(())
}
