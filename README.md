# PBN Network

Local-first Windows desktop app for PBN campaign tracking: Campaign → Lot → tiered Articles → Links, plus an encrypted accounts vault.

This is a Tauri desktop application, not a web application. It is not intended to be deployed with GitHub Pages. Campaign data, the SQLite database, and encrypted vault data remain on the local computer.

## Stack

- Tauri 2 + React + TypeScript
- SQLite (`rusqlite`, bundled)
- Master-password vault using Argon2id + AES-256-GCM for `passwordEncrypted`

## Download and install on Windows

1. Open [GitHub Releases](https://github.com/CreativeWeb2026/pbn-network/releases/latest).
2. Download one of the Windows installers:
   - `PBN.Network_<version>_x64-setup.exe` — recommended NSIS installer for most users.
   - `PBN.Network_<version>_x64_en-US.msi` — Windows Installer package, useful for managed deployment.
3. Run the downloaded file and follow the installer prompts.
4. Start **PBN Network** from the Start menu.

The release is currently unsigned. Windows SmartScreen may show an "Unknown publisher" warning. Verify that the installer was downloaded from this repository's Releases page before choosing **More info → Run anyway**.

## Prerequisites for development

- Windows 10 or Windows 11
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
npm run tauri dev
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
npm run tauri build
```

The generated installers are written under:

- `src-tauri/target/release/bundle/nsis/`
- `src-tauri/target/release/bundle/msi/`

## Publishing a release

The workflow at `.github/workflows/release-windows.yml` runs on `windows-latest` for every `v*` tag. It verifies the frontend and Rust backend, builds the NSIS `.exe` and WiX `.msi`, creates or updates the matching GitHub Release, and uploads both installers.

The workflow accepts stable `vMAJOR.MINOR.PATCH` tags. The tag must match the version in `package.json`, `src-tauri/tauri.conf.json`, and `src-tauri/Cargo.toml`.

```bash
git tag v0.1.0
git push origin v0.1.0
```

The workflow can also be restarted manually for an existing tag from **Actions → Release Windows installers → Run workflow** with a matching tag such as `v0.1.0`. Manual runs check out that exact tag before building, so installers can never be attached to a release from a different commit.

## Excel import

1. Unlock the vault.
2. Open **Excel import**.
3. Choose an `.xlsx` file. A sanitized example is available at `fixtures/Campania_1_demo.xlsx`.
4. Select sheet **Power Cleaning** for the reference layout.
5. Import creates Campaigns, Lots, Articles, Accounts, and Links.

Never commit campaign workbooks containing real usernames, passwords, or other credentials. Keep production campaign files outside the repository.

## Out of scope for v1

Auto-posting, scraping, SEO monitoring, and cloud sync.
