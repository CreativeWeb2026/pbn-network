//! Optional master-password persistence via the OS credential store
//! (Windows Credential Manager / macOS Keychain / Linux Secret Service).
//! Never writes the password to SQLite or the frontend localStorage.

use crate::error::{AppError, AppResult};
use keyring::Entry;

const SERVICE: &str = "pbn-network.vault";
const ACCOUNT: &str = "master-password";

fn entry() -> AppResult<Entry> {
    Entry::new(SERVICE, ACCOUNT).map_err(|e| AppError::Message(format!("keychain: {e}")))
}

pub fn is_remembered() -> bool {
    match entry() {
        Ok(e) => e.get_password().is_ok(),
        Err(_) => false,
    }
}

pub fn save_master_password(password: &str) -> AppResult<()> {
    entry()?
        .set_password(password)
        .map_err(|e| AppError::Message(format!("keychain save failed: {e}")))
}

/// Returns the saved master password when present.
/// Caller must zeroize the String when done.
pub fn load_master_password() -> AppResult<Option<String>> {
    match entry()?.get_password() {
        Ok(password) => Ok(Some(password)),
        Err(keyring::Error::NoEntry) => Ok(None),
        Err(e) => Err(AppError::Message(format!("keychain read failed: {e}"))),
    }
}

pub fn forget_master_password() -> AppResult<()> {
    match entry()?.delete_credential() {
        Ok(()) => Ok(()),
        Err(keyring::Error::NoEntry) => Ok(()),
        Err(e) => Err(AppError::Message(format!("keychain delete failed: {e}"))),
    }
}
