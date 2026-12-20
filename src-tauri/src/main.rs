#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
mod db;
use rusqlite::Connection;
use serde_json::{json, Value};
use std::sync::Mutex;
use tauri::{Manager, State};
use tauri_plugin_log::{Target, TargetKind};

type Store = Mutex<Connection>;
fn access<T>(
    store: State<'_, Store>,
    op: impl FnOnce(&Connection) -> rusqlite::Result<T>,
) -> Result<T, &'static str> {
    let db = store.lock().map_err(|_| "Storage unavailable")?;
    op(&db).map_err(|_| {
        log::error!("storage_failed");
        "Could not access saved practice"
    })
}
#[tauri::command]
fn get_app_state(store: State<'_, Store>) -> Result<Value, &'static str> {
    access(store, db::state)
}
#[tauri::command]
fn update_app_state(store: State<'_, Store>, patch: db::Patch) -> Result<(), &'static str> {
    access(store, |c| db::update(c, patch))
}
#[tauri::command]
fn get_db_health(store: State<'_, Store>) -> Result<Value, &'static str> {
    access(store, |c| {
        c.query_row(
            "SELECT max(version), (SELECT foreign_keys FROM pragma_foreign_keys)
             FROM schema_migrations",
            [],
            |row| {
                let version: i64 = row.get(0)?;
                let enabled: bool = row.get(1)?;
                Ok(json!({"version": version, "foreignKeys": enabled}))
            },
        )
    })
}

fn main() {
    let logger = tauri_plugin_log::Builder::new()
        .targets([Target::new(TargetKind::LogDir {
            file_name: Some("practice".into()),
        })])
        .level(log::LevelFilter::Info)
        .filter(|m| m.target().starts_with("englishroad") || m.target().starts_with("webview"))
        .format(|out, message, record| {
            let timestamp = std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap_or_default()
                .as_secs();
            let entry = json!({
                "time": timestamp,
                "level": record.level().as_str(),
                "event": message.to_string()
            });
            out.finish(format_args!("{entry}"))
        })
        .build();
    let result = tauri::Builder::default()
        .plugin(logger)
        .setup(|app| {
            let path = app.path().app_local_data_dir()?;
            std::fs::create_dir_all(&path)?;
            let mut c = Connection::open(path.join("practice.sqlite3"))?;
            db::migrate(&mut c)?;
            app.manage(Mutex::new(c));
            log::info!("storage_ready");
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            get_app_state,
            update_app_state,
            get_db_health
        ])
        .run(tauri::generate_context!());
    if result.is_err() {
        log::error!("startup_failed");
        std::process::exit(1)
    }
}
