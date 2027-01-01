use std::path::PathBuf;

use shared::config::ViewerConfig;
use shared::event::TauriEvent;
use shared::payload::FilePayload;
use tauri::{AppHandle, Emitter, Manager};

use crate::config::ConfigManager;
use crate::path::PathRepository;

fn send_file(app: &AppHandle, path: PathBuf) -> Result<(), String> {
    app.emit(
        TauriEvent::ReceiveFile.as_ref(),
        FilePayload {
            path: path.to_string_lossy().into_owned(),
        },
    )
    .map_err(|error| error.to_string())
}

fn send_config(app: &AppHandle, config: &ViewerConfig) -> Result<(), String> {
    app.emit(TauriEvent::ReceiveConfig.as_ref(), config)
        .map_err(|error| error.to_string())
}

fn handle_update_path_result(
    app: &AppHandle,
    repo: &Box<dyn PathRepository>,
    event: TauriEvent,
    result: Result<(), String>,
) {
    if let Err(error) = result {
        log_event_error(&event, error);
        return;
    }

    if let Err(error) = repo.file().and_then(|path| send_file(app, path)) {
        log_event_error(&event, error);
    }
}

fn handle_update_config_result(
    app: &AppHandle,
    cm: &ConfigManager,
    event: TauriEvent,
    result: Result<(), String>,
) {
    if let Err(error) = result {
        log_event_error(&event, error);
        return;
    }

    let result = cm.get_config().and_then(|config| send_config(app, &config));
    if let Err(error) = result {
        log_event_error(&event, error);
    }
}

fn log_event_error(event: &TauriEvent, error: String) {
    println!("[ERROR] Event '{}' failed: {}", event.as_ref(), error);
}

pub fn request_file(app: &AppHandle) {
    let repo = app.state::<Box<dyn PathRepository>>();
    let result = Ok(());
    handle_update_path_result(app, &repo, TauriEvent::RequestFile, result);
}
pub fn next_file(app: &AppHandle) {
    let repo = app.state::<Box<dyn PathRepository>>();
    let result = repo.next();
    handle_update_path_result(app, &repo, TauriEvent::NextFile, result);
}
pub fn prev_file(app: &AppHandle) {
    let repo = app.state::<Box<dyn PathRepository>>();
    let result = repo.prev();
    handle_update_path_result(app, &repo, TauriEvent::PrevFile, result);
}
pub fn next_directory(app: &AppHandle) {
    let repo = app.state::<Box<dyn PathRepository>>();
    let result = repo.next_directory();
    handle_update_path_result(app, &repo, TauriEvent::NextDirectory, result);
}
pub fn prev_directory(app: &AppHandle) {
    let repo = app.state::<Box<dyn PathRepository>>();
    let result = repo.prev_directory();
    handle_update_path_result(app, &repo, TauriEvent::PrevDirectory, result);
}

pub fn request_config(app: &AppHandle) {
    let cm = app.state::<ConfigManager>();
    let result = Ok(());
    handle_update_config_result(app, &cm, TauriEvent::RequestConfig, result);
}
