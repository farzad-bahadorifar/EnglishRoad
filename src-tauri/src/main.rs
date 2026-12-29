#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
mod cards;
mod db;
mod practice;
mod recorder;
mod subtitles;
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

fn portable_data(exe: &std::path::Path) -> std::io::Result<std::path::PathBuf> {
    let parent = exe
        .parent()
        .ok_or_else(|| std::io::Error::other("Missing application folder"))?;
    practice::check_local(parent).map_err(std::io::Error::other)?;
    let dir = parent.join("Data");
    std::fs::create_dir_all(&dir)?;
    for folder in [&dir, &dir.join("logs"), &dir.join("WebView2")] {
        std::fs::create_dir_all(folder)?;
        practice::check_local(folder).map_err(std::io::Error::other)?;
    }
    let file = dir.join("practice.sqlite3");
    if file.try_exists()? {
        practice::check_local(&file).map_err(std::io::Error::other)?;
    }
    Ok(dir)
}

fn portable_startup_failed() -> ! {
    #[cfg(windows)]
    {
        use windows::core::w;
        use windows::Win32::UI::WindowsAndMessaging::{MessageBoxW, MB_ICONERROR, MB_OK};
        // The webview may not exist yet. Both strings are static, null-terminated UTF-16.
        unsafe {
            let _ = MessageBoxW(
                None,
                w!("EnglishRoad Portable could not start. Extract the entire ZIP to a writable local folder. Keep your existing Data folder and back it up before moving it. If this continues, check WebView2 Runtime."),
                w!("EnglishRoad Portable"),
                MB_OK | MB_ICONERROR,
            );
        }
    }
    std::process::exit(1)
}

fn main() {
    let portable = if cfg!(feature = "portable") {
        match std::env::current_exe().and_then(|exe| portable_data(&exe)) {
            Ok(data) => Some(data),
            Err(_) => portable_startup_failed(),
        }
    } else {
        None
    };
    let target = match &portable {
        Some(dir) => TargetKind::Folder {
            path: dir.join("logs"),
            file_name: Some("practice".into()),
        },
        None => TargetKind::LogDir {
            file_name: Some("practice".into()),
        },
    };
    let logger = tauri_plugin_log::Builder::new()
        .targets([Target::new(target)])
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
        .manage(recorder::Recorder::default())
        .manage(practice::Cache::default())
        .on_window_event(|window, event| {
            if matches!(
                event,
                tauri::WindowEvent::Focused(false) | tauri::WindowEvent::CloseRequested { .. }
            ) {
                window.state::<recorder::Recorder>().cancel_active();
            }
        })
        .plugin(logger)
        .setup(move |app| {
            let path = match &portable {
                Some(dir) => dir.clone(),
                None => app.path().app_local_data_dir()?,
            };
            std::fs::create_dir_all(&path)?;
            let mut c = Connection::open(path.join("practice.sqlite3"))?;
            db::migrate(&mut c)?;
            app.manage(Mutex::new(c));
            let mut window =
                tauri::WebviewWindowBuilder::from_config(app, &app.config().app.windows[0])?;
            if portable.is_some() {
                window = window
                    .title("EnglishRoad Portable")
                    .data_directory(path.join("WebView2"));
            }
            window.build()?;
            log::info!("storage_ready");
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            cards::checkpoint,
            cards::save_card,
            cards::card_audio,
            cards::mark_imported,
            cards::export_cards,
            recorder::record_take,
            recorder::end_take,
            recorder::my_audio,
            recorder::delete_take,
            practice::pick_episode,
            practice::sentence_audio,
            get_app_state,
            update_app_state,
            get_db_health
        ])
        .run(tauri::generate_context!());
    if result.is_err() {
        log::error!("startup_failed");
        if cfg!(feature = "portable") {
            portable_startup_failed();
        }
        std::process::exit(1)
    }
}

#[cfg(test)]
mod profile_tests {
    #[test]
    fn blocked_data_path_preserves_existing_file() {
        let root = std::env::temp_dir().join(format!("er-blocked-{}", std::process::id()));
        std::fs::create_dir(&root).unwrap();
        let path = root.join("Data");
        std::fs::write(&path, b"preserve").unwrap();
        assert!(super::portable_data(&root.join("EnglishRoad.exe")).is_err());
        assert_eq!(std::fs::read(&path).unwrap(), b"preserve");
        std::fs::remove_file(path).unwrap();
        std::fs::remove_dir(root).unwrap();
    }

    #[test]
    fn portable_data_is_relative_to_the_executable() {
        let root = std::env::temp_dir().join(format!(
            "er-portable-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        std::fs::create_dir(&root).unwrap();
        let data = super::portable_data(&root.join("EnglishRoad.exe")).unwrap();
        assert_eq!(data, root.join("Data"));
        assert!(data.join("logs").is_dir() && data.join("WebView2").is_dir());
        std::fs::remove_dir(data.join("WebView2")).unwrap();
        std::fs::remove_dir(data.join("logs")).unwrap();
        std::fs::remove_dir(data).unwrap();
        std::fs::remove_dir(root).unwrap();
    }
}
