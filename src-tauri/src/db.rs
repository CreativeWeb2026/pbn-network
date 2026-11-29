use crate::error::{AppError, AppResult};
use rusqlite::{params, Connection};
use std::path::Path;

pub const SCHEMA_VERSION: i64 = 1;

const MIGRATION_V1: &str = r#"
CREATE TABLE IF NOT EXISTS meta (
  key TEXT PRIMARY KEY NOT NULL,
  value TEXT NOT NULL
);

CREATE TABLE IF NOT EXISTS vault_meta (
  id INTEGER PRIMARY KEY CHECK (id = 1),
  password_salt BLOB NOT NULL,
  password_hash BLOB NOT NULL,
  key_salt BLOB NOT NULL,
  created_at TEXT NOT NULL DEFAULT (datetime('now'))
);

CREATE TABLE IF NOT EXISTS campaign (
  id INTEGER PRIMARY KEY AUTOINCREMENT,
  name TEXT NOT NULL UNIQUE,
  money_site_url TEXT,
  niche TEXT,
  notes TEXT,
  created_at TEXT NOT NULL DEFAULT (datetime('now'))
);

CREATE TABLE IF NOT EXISTS lot (
  id INTEGER PRIMARY KEY AUTOINCREMENT,
  campaign_id INTEGER NOT NULL REFERENCES campaign(id) ON DELETE CASCADE,
  name TEXT NOT NULL,
  sort_order INTEGER NOT NULL DEFAULT 0,
  UNIQUE(campaign_id, name)
);

CREATE TABLE IF NOT EXISTS platform (
  id INTEGER PRIMARY KEY AUTOINCREMENT,
  name TEXT NOT NULL UNIQUE,
  base_url TEXT,
  login_url TEXT,
  notes TEXT
);

CREATE TABLE IF NOT EXISTS account (
  id INTEGER PRIMARY KEY AUTOINCREMENT,
  platform_id INTEGER NOT NULL REFERENCES platform(id) ON DELETE CASCADE,
  username TEXT NOT NULL,
  email TEXT,
  password_encrypted BLOB,
  notes TEXT,
  UNIQUE(platform_id, username)
);

CREATE TABLE IF NOT EXISTS article (
  id INTEGER PRIMARY KEY AUTOINCREMENT,
  campaign_id INTEGER NOT NULL REFERENCES campaign(id) ON DELETE CASCADE,
  lot_id INTEGER REFERENCES lot(id) ON DELETE SET NULL,
  account_id INTEGER REFERENCES account(id) ON DELETE SET NULL,
  url TEXT,
  title TEXT,
  seo_keyword TEXT,
  tier INTEGER NOT NULL DEFAULT 1,
  status TEXT NOT NULL DEFAULT 'draft',
  created_at TEXT NOT NULL DEFAULT (datetime('now')),
  updated_at TEXT NOT NULL DEFAULT (datetime('now'))
);

CREATE TABLE IF NOT EXISTS link (
  id INTEGER PRIMARY KEY AUTOINCREMENT,
  from_article_id INTEGER NOT NULL REFERENCES article(id) ON DELETE CASCADE,
  to_article_id INTEGER NOT NULL REFERENCES article(id) ON DELETE CASCADE,
  anchor_text TEXT,
  status TEXT NOT NULL DEFAULT 'planned',
  created_at TEXT NOT NULL DEFAULT (datetime('now')),
  UNIQUE(from_article_id, to_article_id),
  CHECK (from_article_id != to_article_id)
);

CREATE INDEX IF NOT EXISTS idx_lot_campaign ON lot(campaign_id);
CREATE INDEX IF NOT EXISTS idx_account_platform ON account(platform_id);
CREATE INDEX IF NOT EXISTS idx_article_campaign ON article(campaign_id);
CREATE INDEX IF NOT EXISTS idx_article_lot ON article(lot_id);
CREATE INDEX IF NOT EXISTS idx_article_tier ON article(campaign_id, tier);
CREATE INDEX IF NOT EXISTS idx_link_from ON link(from_article_id);
CREATE INDEX IF NOT EXISTS idx_link_to ON link(to_article_id);
"#;

pub fn open_db(path: &Path) -> AppResult<Connection> {
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent).map_err(|e| AppError::Message(e.to_string()))?;
    }
    let conn = Connection::open(path)?;
    conn.execute_batch(
        "PRAGMA foreign_keys = ON;
         PRAGMA journal_mode = WAL;",
    )?;
    migrate(&conn)?;
    Ok(conn)
}

fn migrate(conn: &Connection) -> AppResult<()> {
    conn.execute_batch(MIGRATION_V1)?;
    let version: i64 = conn
        .query_row(
            "SELECT value FROM meta WHERE key = 'schema_version'",
            [],
            |row| {
                let v: String = row.get(0)?;
                Ok(v.parse::<i64>().unwrap_or(0))
            },
        )
        .unwrap_or(0);

    if version < SCHEMA_VERSION {
        conn.execute(
            "INSERT INTO meta(key, value) VALUES('schema_version', ?1)
             ON CONFLICT(key) DO UPDATE SET value = excluded.value",
            params![SCHEMA_VERSION.to_string()],
        )?;
    }
    Ok(())
}

