use crate::error::{AppError, AppResult};
use aes_gcm::aead::{Aead, KeyInit};
use aes_gcm::{Aes256Gcm, Nonce};
use argon2::{
    password_hash::{PasswordHash, PasswordHasher, PasswordVerifier, SaltString},
    Argon2,
};
use base64::{engine::general_purpose::STANDARD as B64, Engine};
use rand::rngs::OsRng;
use rand::RngCore;
use rusqlite::{params, Connection};
use zeroize::Zeroize;

const NONCE_LEN: usize = 12;

#[derive(Clone)]
pub struct VaultKey {
    key: [u8; 32],
}

impl VaultKey {
    pub fn from_bytes(bytes: [u8; 32]) -> Self {
        Self { key: bytes }
    }

    pub fn encrypt(&self, plaintext: &str) -> AppResult<Vec<u8>> {
        let cipher = Aes256Gcm::new_from_slice(&self.key)
            .map_err(|e| AppError::Crypto(e.to_string()))?;
        let mut nonce_bytes = [0u8; NONCE_LEN];
        OsRng.fill_bytes(&mut nonce_bytes);
        let nonce = Nonce::from_slice(&nonce_bytes);
        let mut ciphertext = cipher
            .encrypt(nonce, plaintext.as_bytes())
            .map_err(|e| AppError::Crypto(e.to_string()))?;
        let mut out = Vec::with_capacity(NONCE_LEN + ciphertext.len());
        out.extend_from_slice(&nonce_bytes);
        out.append(&mut ciphertext);
        Ok(out)
    }

    pub fn decrypt(&self, blob: &[u8]) -> AppResult<String> {
        if blob.len() < NONCE_LEN + 1 {
            return Err(AppError::Crypto("ciphertext too short".into()));
        }
        let (nonce_bytes, ciphertext) = blob.split_at(NONCE_LEN);
        let cipher = Aes256Gcm::new_from_slice(&self.key)
            .map_err(|e| AppError::Crypto(e.to_string()))?;
        let nonce = Nonce::from_slice(nonce_bytes);
        let plaintext = cipher
            .decrypt(nonce, ciphertext)
            .map_err(|_| AppError::Crypto("decrypt failed".into()))?;
        String::from_utf8(plaintext).map_err(|e| AppError::Crypto(e.to_string()))
    }
}

impl Drop for VaultKey {
    fn drop(&mut self) {
        self.key.zeroize();
    }
}

pub fn is_initialized(conn: &Connection) -> AppResult<bool> {
    let count: i64 = conn.query_row("SELECT COUNT(*) FROM vault_meta WHERE id = 1", [], |r| {
        r.get(0)
    })?;
    Ok(count > 0)
}

pub fn initialize(conn: &Connection, master_password: &str) -> AppResult<VaultKey> {
    if is_initialized(conn)? {
        return Err(AppError::Message("vault already initialized".into()));
    }
    if master_password.len() < 8 {
        return Err(AppError::Message(
            "master password must be at least 8 characters".into(),
        ));
    }

    let password_salt = SaltString::generate(&mut OsRng);
    let argon2 = Argon2::default();
    let password_hash = argon2
        .hash_password(master_password.as_bytes(), &password_salt)
        .map_err(|e| AppError::Crypto(e.to_string()))?
        .to_string();

    let mut key_salt = [0u8; 16];
    OsRng.fill_bytes(&mut key_salt);
    let key = derive_key(master_password, &key_salt)?;

    conn.execute(
        "INSERT INTO vault_meta(id, password_salt, password_hash, key_salt)
         VALUES (1, ?1, ?2, ?3)",
        params![
            password_salt.as_str().as_bytes(),
            password_hash.as_bytes(),
            &key_salt[..]
        ],
    )?;

    Ok(key)
}

pub fn unlock(conn: &Connection, master_password: &str) -> AppResult<VaultKey> {
    let (password_hash_bytes, key_salt): (Vec<u8>, Vec<u8>) = conn
        .query_row(
            "SELECT password_hash, key_salt FROM vault_meta WHERE id = 1",
            [],
            |row| Ok((row.get(0)?, row.get(1)?)),
        )
        .map_err(|_| AppError::VaultNotInitialized)?;

    let hash_str = String::from_utf8(password_hash_bytes)
        .map_err(|e| AppError::Crypto(e.to_string()))?;
    let parsed = PasswordHash::new(&hash_str).map_err(|e| AppError::Crypto(e.to_string()))?;
    Argon2::default()
        .verify_password(master_password.as_bytes(), &parsed)
        .map_err(|_| AppError::InvalidMasterPassword)?;

    let mut salt = [0u8; 16];
    if key_salt.len() != 16 {
        return Err(AppError::Crypto("invalid key salt".into()));
    }
    salt.copy_from_slice(&key_salt);
    derive_key(master_password, &salt)
}

fn derive_key(password: &str, salt: &[u8; 16]) -> AppResult<VaultKey> {
    let mut key = [0u8; 32];
    Argon2::default()
        .hash_password_into(password.as_bytes(), salt, &mut key)
        .map_err(|e| AppError::Crypto(e.to_string()))?;
    Ok(VaultKey::from_bytes(key))
}

/// Encode encrypted blob as base64 for debugging / optional export helpers.
#[allow(dead_code)]
pub fn blob_to_b64(blob: &[u8]) -> String {
    B64.encode(blob)
}
