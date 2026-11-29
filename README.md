# PBN Network

Local-first desktop app for PBN campaign tracking: campaigns → lots → tiered articles → links, plus an encrypted accounts vault.

## Stack

- Tauri 2 + React + TypeScript
- SQLite (rusqlite, bundled)
- Master-password vault (Argon2id + AES-256-GCM) for `passwordEncrypted`

## Prerequisites

- Node.js 20+
- Rust stable (`rustup`)
- Tauri Linux deps: see https://tauri.app/start/prerequisites/

## Run

```bash
npm install
npm run tauri dev
```

Frontend-only typecheck/build (no native shell):

```bash
npm run build
cd src-tauri && cargo check
```

## Excel import

1. Unlock the vault
2. Open **Excel import**
3. Choose an `.xlsx` (sanitized demo: `fixtures/Campania_1_demo.xlsx`)
4. Select sheet **Power Cleaning** (reference layout)
5. Import creates Campaign / Lots / Articles / Accounts / Links

## Checks

```bash
npm run build
cd src-tauri && cargo check   # needs GTK/WebKit lib packages on Linux
```

Full native `npm run tauri build` needs complete Tauri OS prerequisites.

## Out of scope (v1)

Auto-posting, scraping, SEO monitoring, cloud sync.
