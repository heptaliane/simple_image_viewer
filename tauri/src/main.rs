// Prevents additional console window on Windows in release, DO NOT REMOVE!!
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use std::path::{Path, PathBuf};

use shared::event::TauriEvent;
use tauri::{AppHandle, Listener, Manager};
use tauri_plugin_cli::CliExt;

mod command;
mod config;
mod path;

fn main() {
    tauri::Builder::default()
        .plugin(tauri_plugin_shell::init())
        .plugin(tauri_plugin_cli::init())
        .setup(|app| {
            let args = app.cli().matches()?.args;
            let filename = args
                .get("filename")
                .and_then(|v| v.value.as_str())
                .ok_or_else(|| {
                    std::io::Error::new(
                        std::io::ErrorKind::InvalidInput,
                        "A filename or directory argument is required",
                    )
                })?;
            let config_path = args
                .get("config")
                .and_then(|v| v.value.as_str())
                .unwrap_or("config.json");

            // Setup Config
            let config = config::ConfigManager::new(config_path.to_string());
            app.manage(config);

            // Setup Repository
            let sort = |p: &PathBuf| p.clone();
            let directory = path::FileDirectoryRepository::new(Path::new(filename), sort);
            let repo = path::FilePathRepository::new(directory, sort);
            let boxed: Box<dyn path::PathRepository> = Box::new(repo);
            app.manage(boxed);

            let listeners: [(TauriEvent, fn(&AppHandle)); 6] = [
                (TauriEvent::RequestFile, command::request_file),
                (TauriEvent::NextFile, command::next_file),
                (TauriEvent::PrevFile, command::prev_file),
                (TauriEvent::NextDirectory, command::next_directory),
                (TauriEvent::PrevDirectory, command::prev_directory),
                (TauriEvent::RequestConfig, command::request_config),
            ];
            for (event, handler) in listeners {
                let handle = app.handle().clone();
                app.listen(event.as_ref(), move |_| handler(&handle));
            }

            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
