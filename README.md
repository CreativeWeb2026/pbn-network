# PBN Network

Local-first Windows desktop app for PBN campaign tracking: Campaign → Lot → tiered Articles → Links, plus an encrypted accounts vault.

This is a Tauri desktop application, not a web application. It is not intended to be deployed with GitHub Pages. Campaign data, the SQLite database, and encrypted vault data remain on the local computer.

## Stack

- Tauri 2 + React + TypeScript
- SQLite (`rusqlite`, bundled)
- Master-password vault using Argon2id + AES-256-GCM for `passwordEncrypted`

## Download and install on Windows

No Node.js or Rust is required for day-to-day use. Install from a GitHub Release.

1. Open [GitHub Releases](https://github.com/CreativeWeb2026/pbn-network/releases/latest).
2. Download one of the Windows installers:
   - `PBN.Network_<version>_x64-setup.exe` — recommended NSIS installer for most users.
   - `PBN.Network_<version>_x64_en-US.msi` — Windows Installer package, useful for managed deployment.
3. Run the downloaded file and follow the installer prompts.
4. Start **PBN Network** from the Start menu.

The release is currently unsigned. Windows SmartScreen may show an "Unknown publisher" warning. Verify that the installer was downloaded from this repository's Releases page before choosing **More info → Run anyway**.

Current packaged release: [v0.1.3](https://github.com/CreativeWeb2026/pbn-network/releases/tag/v0.1.3).

## First run

1. Launch **PBN Network**.
2. On first launch the app asks you to **create a master password** (minimum 8 characters, with confirmation). Remember it — it unlocks the vault on every later start and is never stored in SQLite or the UI in plain text.
3. Optionally check **Remember on this device** to store the master password in the **OS keychain** (Windows Credential Manager). This is off by default. Later launches then auto-unlock when a saved credential exists. Use **Forget saved password** on the unlock screen to clear it from the keychain.
4. After unlock, use the sidebar:
   - **Campaigns** — list and open campaigns / lots / articles
   - **Accounts vault** — platforms and accounts; copy username/password after unlock
   - **Excel import** — bring in a campaign workbook
   - **Postează + leagă** — record a publish on site A, then a link from site B → A
5. Use **Lock vault** in the sidebar when you leave the desk. Locking clears the in-memory key only; a remembered OS keychain credential (if any) remains until you forget it.

Later launches show **Unlock vault** instead of create (or auto-unlock when remember is enabled). Wrong password fails closed; the SQLite file stays on this machine only.

## Import Excel

1. Unlock the vault.
2. Open **Excel import**.
3. Choose an `.xlsx` file. A sanitized example is available at `fixtures/Campania_1_demo.xlsx`.
4. Select sheet **Power Cleaning** for the reference layout (or another sheet if your workbook uses a different name).
5. Import creates Campaigns, Lots, Articles, Accounts, and Links.

Never commit campaign workbooks containing real usernames, passwords, or other credentials. Keep production campaign files outside the repository.

## Postează + leagă

1. Unlock the vault (and import a campaign if you do not have articles yet).
2. Open **Postează + leagă**.
3. Choose the campaign and lot, the account used to publish on site A, and the published URL / title / keyword / tier.
4. Choose how site B links to A: an **existing** article, or a **new** linker URL/account/tier.
5. Submit. The app records the published article, the outbound link, and can mark the link as done so the campaign graph stays up to date.

This flow tracks the work; it does not auto-post to platforms.

## Prerequisites for development

- Windows 10 or Windows 11 (recommended for packaging)
- [Node.js 20+](https://nodejs.org/)
- [Rust stable](https://rustup.rs/) installed with `rustup`
- Microsoft C++ Build Tools and Windows SDK required by Tauri on Windows
- Microsoft Edge WebView2 Runtime (included with current Windows versions)

See the official [Tauri prerequisites](https://v2.tauri.app/start/prerequisites/) for current platform requirements.

## Run from source

```bash
git clone https://github.com/CreativeWeb2026/pbn-network.git
cd pbn-network
npm install
npm run tauri:dev
```

The development command starts Vite and opens the native Tauri window.

## Build and checks

Frontend typecheck and production build:

```bash
npm run build
```

Rust backend check:

```bash
cd src-tauri
cargo check --locked
```

Build both Windows installers locally from the repository root:

```bash
npm run tauri:build
```

The generated installers are written under:

- `src-tauri/target/release/bundle/nsis/`
- `src-tauri/target/release/bundle/msi/`

`src-tauri/tauri.conf.json` sets `bundle.targets` to `["msi", "nsis"]`.

## Publishing a release

The workflow at `.github/workflows/release-windows.yml` runs on `windows-latest` for every `v*` tag and can also be started with **workflow_dispatch**. It verifies the frontend and Rust backend, builds the NSIS `.exe` and WiX `.msi`, creates or updates the matching GitHub Release, and uploads both installers.

The workflow accepts stable `vMAJOR.MINOR.PATCH` tags. The tag must match the version in `package.json`, `src-tauri/tauri.conf.json`, and `src-tauri/Cargo.toml`.

### First (or next) release tag

`v0.1.0` already exists and published installers. For a newer build after merging to `main`:

1. Bump `version` in `package.json`, `src-tauri/tauri.conf.json`, and `src-tauri/Cargo.toml` to the same value (for example `0.1.1`).
2. Merge the version bump to `main`.
3. Tag and push:

```bash
git checkout main
git pull
git tag v0.1.1
git push origin v0.1.1
```

4. Watch **Actions → Release Windows installers**. When it finishes, confirm both assets on the [Releases](https://github.com/CreativeWeb2026/pbn-network/releases) page.

To rebuild installers for an **existing** tag (same commit), use **Actions → Release Windows installers → Run workflow** and pass that tag (for example `v0.1.0`). Manual runs check out that exact tag before building.

## Out of scope for v1

Auto-posting, scraping, SEO monitoring, and cloud sync.
