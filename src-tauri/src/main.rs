#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
use quality::{Profile, Report, Snapshot};
use rusqlite::Connection;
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
}
type Result<T> = std::result::Result<T, &'static str>;
fn db(app: &AppHandle) -> Result<Connection> {
    let dir = app.path().app_local_data_dir().map_err(|_| "storage")?;
    std::fs::create_dir_all(&dir).map_err(|_| "storage")?;
    let db = Connection::open(dir.join("reports.sqlite")).map_err(|_| "storage")?;
    migrate(&db)?;
    Ok(db)
}
fn migrate(db: &Connection) -> Result<()> {
    let v: i64 = db
        .query_row("PRAGMA user_version", [], |r| r.get(0))
        .map_err(|_| "storage")?;
    const INITIAL: &str = "BEGIN IMMEDIATE;
        CREATE TABLE IF NOT EXISTS reports(
            id INTEGER PRIMARY KEY, stamp INTEGER DEFAULT (unixepoch()), body TEXT NOT NULL
        );
        PRAGMA user_version=1;
        COMMIT;";
    match v {
        0 => db.execute_batch(INITIAL).map_err(|_| "storage"),
        1 => Ok(()),
        _ => Err("storage"),
    }
}
fn save(db: &mut Connection, r: &Report) -> Result<()> {
    let body = serde_json::to_string(r).map_err(|_| "storage")?;
    let tx = db.transaction().map_err(|_| "storage")?;
    tx.execute("INSERT INTO reports(body) VALUES (?)", [body])
        .map_err(|_| "storage")?;
    tx.execute(
        "DELETE FROM reports WHERE id NOT IN (SELECT id FROM reports ORDER BY id DESC LIMIT 20)",
        [],
    )
    .map_err(|_| "storage")?;
    tx.commit().map_err(|_| "storage")
}
#[tauri::command]
async fn history(app: AppHandle, clear: bool) -> Result<Vec<(i64, Report, i64)>> {
    tauri::async_runtime::spawn_blocking(move || read_history(&db(&app)?, clear))
        .await
        .map_err(|_| "storage")?
}
fn read_history(db: &Connection, clear: bool) -> Result<Vec<(i64, Report, i64)>> {
    if clear {
        db.execute("DELETE FROM reports", [])
            .map_err(|_| "storage")?;
    }
    let mut q = db
        .prepare(
            "SELECT stamp,body,id FROM reports WHERE length(body)<220000 ORDER BY id DESC LIMIT 20",
        )
        .map_err(|_| "storage")?;
    let mut rows = q.query([]).map_err(|_| "storage")?;
    let mut out = vec![];
    while let Some(row) = rows.next().map_err(|_| "storage")? {
        let json: String = row.get(1).map_err(|_| "storage")?;
        out.push((
            row.get(0).map_err(|_| "storage")?,
            serde_json::from_str::<Report>(&json).map_err(|_| "storage")?,
            row.get(2).map_err(|_| "storage")?,
        ));
    }
    Ok(out)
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
        match action.as_str() {
            "remove" => {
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
                let r = slot.as_ref().ok_or("folder")?.review(
                    threshold,
                    profile,
                    &worker.cancel,
                    |n| {
                        let _ = progress.send(n);
                    },
                )?;
                save(&mut db(&app)?, &r)?;
                serde_json::to_value(r).map_err(|_| "storage")
            }
            _ => Err("action"),
        }
    })
    .await;
    work.active.store(false, Ordering::Release);
    result.map_err(|_| "failed")?
}
fn main() {
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .manage(Arc::new(Work::default()))
        .invoke_handler(tauri::generate_handler![job, cancel, history])
        .on_window_event(|win, event| {
            if matches!(event, tauri::WindowEvent::Destroyed) {
                win.state::<Arc<Work>>()
                    .cancel
                    .store(true, Ordering::Relaxed);
            }
        })
        .run(tauri::generate_context!())
        .expect("desktop startup");
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn history_retention_and_migration() {
        let mut db = Connection::open_in_memory().unwrap();
        migrate(&db).unwrap();
        for files in 1..=21 {
            save(
                &mut db,
                &Report {
                    files,
                    ..Report::default()
                },
            )
            .unwrap();
        }
        let rows = read_history(&db, false).unwrap();
        assert_eq!(rows.len(), 20);
        assert_eq!(rows[0].1.files, 21);
        assert!(read_history(&db, true).unwrap().is_empty());
        db.execute_batch("PRAGMA user_version=2;").unwrap();
        assert!(migrate(&db).is_err());
    }
}
