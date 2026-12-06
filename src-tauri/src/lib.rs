mod commands;
mod db;
mod error;
mod keychain;
mod models;
mod state;
mod vault;

use state::AppState;
use tauri::Manager;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_dialog::init())
        .setup(|app| {
            let app_dir = app
                .path()
                .app_data_dir()
                .expect("app data dir");
            let db_path = app_dir.join("pbn.sqlite3");
            let conn = db::open_db(&db_path)?;
            let state = AppState::new(db_path, conn);
            // Auto-unlock when the user opted into OS keychain remember.
            try_auto_unlock(&state);
            app.manage(state);
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            commands::vault_status,
            commands::vault_initialize,
            commands::vault_unlock,
            commands::vault_unlock_remembered,
            commands::vault_forget_remembered,
            commands::vault_lock,
            commands::list_campaigns,
            commands::get_campaign,
            commands::create_campaign,
            commands::update_campaign,
            commands::delete_campaign,
            commands::list_lots,
            commands::create_lot,
            commands::update_lot,
            commands::delete_lot,
            commands::list_platforms,
            commands::create_platform,
            commands::update_platform,
            commands::delete_platform,
            commands::list_accounts,
            commands::create_account,
            commands::update_account,
            commands::delete_account,
            commands::reveal_account_password,
            commands::list_articles,
            commands::get_article,
            commands::create_article,
            commands::update_article,
            commands::delete_article,
            commands::list_links,
            commands::create_link,
            commands::update_link_status,
            commands::delete_link,
            commands::publish_and_link,
            commands::get_campaign_graph,
            commands::import_excel_sheet,
            commands::list_excel_sheets,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}

fn try_auto_unlock(state: &std::sync::Arc<AppState>) {
    use zeroize::Zeroize;

    let mut password = match keychain::load_master_password() {
        Ok(Some(p)) => p,
        _ => return,
    };
    {
        let conn = state.conn.lock();
        if vault::is_initialized(&conn).unwrap_or(false) {
            match vault::unlock(&conn, &password) {
                Ok(key) => {
                    drop(conn);
                    state.set_vault(Some(key));
                }
                Err(_) => {
                    let _ = keychain::forget_master_password();
                }
            }
        }
    }
    password.zeroize();
}
