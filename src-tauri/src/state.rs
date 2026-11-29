use crate::error::{AppError, AppResult};
use crate::vault::VaultKey;
use parking_lot::Mutex;
use rusqlite::Connection;
use std::path::PathBuf;
use std::sync::Arc;

#[allow(dead_code)]
pub struct AppState {
    pub db_path: PathBuf,
    pub conn: Mutex<Connection>,
    pub vault_key: Mutex<Option<VaultKey>>,
}

impl AppState {
    pub fn new(db_path: PathBuf, conn: Connection) -> Arc<Self> {
        Arc::new(Self {
            db_path,
            conn: Mutex::new(conn),
            vault_key: Mutex::new(None),
        })
    }

    pub fn require_vault(&self) -> AppResult<VaultKey> {
        self.vault_key
            .lock()
            .clone()
            .ok_or(AppError::VaultLocked)
    }

    pub fn set_vault(&self, key: Option<VaultKey>) {
        *self.vault_key.lock() = key;
    }

    pub fn is_unlocked(&self) -> bool {
        self.vault_key.lock().is_some()
    }
}
