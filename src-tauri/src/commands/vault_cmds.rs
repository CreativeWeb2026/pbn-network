use crate::error::AppResult;
use crate::keychain;
use crate::models::VaultStatus;
use crate::state::AppState;
use crate::vault;
use std::sync::Arc;
use tauri::State;
use zeroize::Zeroize;

#[tauri::command]
pub fn vault_status(state: State<'_, Arc<AppState>>) -> AppResult<VaultStatus> {
    let conn = state.conn.lock();
    Ok(VaultStatus {
        initialized: vault::is_initialized(&conn)?,
        unlocked: state.is_unlocked(),
        remembered: keychain::is_remembered(),
    })
}

#[tauri::command]
pub fn vault_initialize(
    state: State<'_, Arc<AppState>>,
    mut password: String,
    remember: Option<bool>,
) -> AppResult<()> {
    let result = (|| {
        let conn = state.conn.lock();
        let key = vault::initialize(&conn, &password)?;
        drop(conn);
        state.set_vault(Some(key));
        if remember.unwrap_or(false) {
            keychain::save_master_password(&password)?;
        }
        Ok(())
    })();
    password.zeroize();
    result
}

#[tauri::command]
pub fn vault_unlock(
    state: State<'_, Arc<AppState>>,
    mut password: String,
    remember: Option<bool>,
) -> AppResult<()> {
    let result = (|| {
        let conn = state.conn.lock();
        let key = vault::unlock(&conn, &password)?;
        drop(conn);
        state.set_vault(Some(key));
        if remember.unwrap_or(false) {
            keychain::save_master_password(&password)?;
        }
        Ok(())
    })();
    password.zeroize();
    result
}

/// Unlock using the OS-keychain credential if one was saved. Returns true when unlocked.
#[tauri::command]
pub fn vault_unlock_remembered(state: State<'_, Arc<AppState>>) -> AppResult<bool> {
    let mut password = match keychain::load_master_password()? {
        Some(p) => p,
        None => return Ok(false),
    };

    let result = (|| {
        let conn = state.conn.lock();
        match vault::unlock(&conn, &password) {
            Ok(key) => {
                drop(conn);
                state.set_vault(Some(key));
                Ok(true)
            }
            Err(e) => {
                // Stale / wrong saved secret — clear it so the user can re-enter.
                let _ = keychain::forget_master_password();
                Err(e)
            }
        }
    })();
    password.zeroize();
    result
}

#[tauri::command]
pub fn vault_forget_remembered() -> AppResult<()> {
    keychain::forget_master_password()
}

#[tauri::command]
pub fn vault_lock(state: State<'_, Arc<AppState>>) -> AppResult<()> {
    state.set_vault(None);
    Ok(())
}
