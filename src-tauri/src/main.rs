#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
use quality::{Profile, Report, Snapshot};

use std::sync::{
    atomic::{AtomicBool, Ordering},
    Arc, Mutex,
};
use tauri::{ipc::Channel, AppHandle, Manager};
use tauri_plugin_dialog::DialogExt;

#[derive(Default)]
struct Work {
    active: AtomicBool,
    cancel: AtomicBool,
    snapshot: Mutex<Option<Snapshot>>,
    pending: Mutex<Option<Report>>,
    storage: Mutex<()>,
}
type Result<T> = std::result::Result<T, &'static str>;
mod analytics;
mod history;
#[tauri::command]
async fn analytics(app: AppHandle) -> Result<Vec<serde_json::Value>> {
    let state = app.state::<Arc<Work>>().inner().clone();
    tauri::async_runtime::spawn_blocking(move || {
        let _lock = state.storage.lock().map_err(|_| "storage")?;
        analytics::summaries(&db(&app)?)
    })
    .await
    .map_err(|_| "storage")?
}
use history::{db, save};

#[tauri::command]
async fn history(
    app: AppHandle,
    clear: bool,
    before: Option<i64>,
) -> Result<Vec<(i64, Report, i64)>> {
    let state = app.state::<Arc<Work>>().inner().clone();
    tauri::async_runtime::spawn_blocking(move || {
        let _lock = state.storage.lock().map_err(|_| "storage")?;
        history::page(&db(&app)?, clear, before)
    })
    .await
    .map_err(|_| "storage")?
}
#[tauri::command]
fn cancel(work: tauri::State<'_, Arc<Work>>) {
    work.cancel.store(true, Ordering::Relaxed);
}
#[tauri::command]
async fn job(
    app: AppHandle,
    action: String,
    threshold: usize,
    profile: Profile,
    progress: Channel<usize>,
) -> Result<serde_json::Value> {
    let work = app.state::<Arc<Work>>().inner().clone();
    if work.active.swap(true, Ordering::AcqRel) {
        return Err("busy");
    }
    work.cancel.store(false, Ordering::Relaxed);
    let worker = work.clone();
    let result = tauri::async_runtime::spawn_blocking(move || {
        let mut slot = worker.snapshot.lock().map_err(|_| "busy")?;
        let mut pending = worker.pending.lock().map_err(|_| "busy")?;
        if action == "retry" {
            let _lock = worker.storage.lock().map_err(|_| "storage")?;
            save(&mut db(&app)?, pending.as_ref().ok_or("missing")?)?;
            *pending = None;
            return Ok(serde_json::Value::Null);
        }
        if pending.is_some() && action != "remove" {
            return Err("unsaved");
        }
        match action.as_str() {
            "remove" => {
                *pending = None;
                *slot = None;
                Ok(serde_json::Value::Null)
            }
            "pick" => {
                let path = app
                    .dialog()
                    .file()
                    .blocking_pick_folder()
                    .ok_or("dismissed")?
                    .into_path()
                    .map_err(|_| "folder")?;
                let s = Snapshot::load(&path, &worker.cancel)?;
                let mut summary = serde_json::to_value(s.summary()).map_err(|_| "folder")?;
                summary["cargoFiles"] = s.cargo_files().into();
                *slot = Some(s);
                Ok(summary)
            }
            "run" => {
                let fresh = slot.as_ref().ok_or("folder")?.refresh(&worker.cancel)?;
                let r = fresh.review(threshold, profile, &worker.cancel, |n| {
                    let _ = progress.send(n);
                })?;
                let mut response = serde_json::to_value(&r).map_err(|_| "storage")?;
                response["cargoFiles"] = fresh.cargo_files().into();
                response["totalFiles"] = fresh.summary().files.into();
                *slot = Some(fresh);
                let _lock = worker.storage.lock().map_err(|_| "storage")?;
                if let Err(reason) = db(&app).and_then(|mut connection| save(&mut connection, &r)) {
                    response["saveError"] = reason.into();
                    *pending = Some(r);
                }
                Ok(response)
            }
            _ => Err("action"),
        }
    })
    .await;
    work.active.store(false, Ordering::Release);
    result.map_err(|_| "failed")?
}
fn main() -> tauri::Result<()> {
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .manage(Arc::new(Work::default()))
        .invoke_handler(tauri::generate_handler![job, cancel, history, analytics])
        .on_window_event(|win, event| {
            if matches!(event, tauri::WindowEvent::Destroyed) {
                win.state::<Arc<Work>>()
                    .cancel
                    .store(true, Ordering::Relaxed);
            }
        })
        .run(tauri::generate_context!())
}
