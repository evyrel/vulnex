use super::{Report, Result};
use rusqlite::Connection;
use tauri::{AppHandle, Manager};

const MAX_REPORT_BYTES: usize = 1024 * 1024;
const PAGE: usize = 5;
pub(super) fn db(app: &AppHandle) -> Result<Connection> {
    let dir = app.path().app_local_data_dir().map_err(|_| "storage")?;
    std::fs::create_dir_all(&dir).map_err(|_| "storage")?;
    let db = Connection::open(dir.join("reports.sqlite")).map_err(|_| "storage")?;
    migrate(&db)?;
    Ok(db)
}
pub(super) fn migrate(db: &Connection) -> Result<()> {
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
pub(super) fn save(db: &mut Connection, r: &Report) -> Result<()> {
    let body = serde_json::to_string(r).map_err(|_| "storage")?;
    if body.len() > MAX_REPORT_BYTES {
        return Err("oversized");
    }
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
pub(super) fn page(
    db: &Connection,
    clear: bool,
    before: Option<i64>,
) -> Result<Vec<(i64, Report, i64)>> {
    if clear {
        db.execute("DELETE FROM reports", [])
            .map_err(|_| "storage")?;
    }
    let mut q = db
        .prepare(
            "SELECT stamp,CASE WHEN length(CAST(body AS BLOB))<=?1 THEN body END,id FROM reports WHERE (?2 IS NULL OR id<?2) ORDER BY id DESC LIMIT ?3",
        )
        .map_err(|_| "storage")?;
    let mut rows = q
        .query(rusqlite::params![MAX_REPORT_BYTES, before, PAGE])
        .map_err(|_| "storage")?;
    let mut out = vec![];
    while let Some(row) = rows.next().map_err(|_| "storage")? {
        let json = row
            .get::<_, Option<String>>(1)
            .map_err(|_| "storage")?
            .ok_or("oversized")?;
        out.push((
            row.get(0).map_err(|_| "storage")?,
            serde_json::from_str::<Report>(&json).map_err(|_| "corrupt")?,
            row.get(2).map_err(|_| "storage")?,
        ));
    }
    Ok(out)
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
        let mut rows = page(&db, false, None).unwrap();
        assert_eq!(rows.len(), PAGE);
        loop {
            let next = page(&db, false, rows.last().map(|r| r.2)).unwrap();
            if next.is_empty() {
                break;
            }
            rows.extend(next);
        }
        assert_eq!(rows.len(), 20);
        assert_eq!(rows[0].1.files, 21);
        assert!(page(&db, true, None).unwrap().is_empty());
        db.execute_batch("PRAGMA user_version=2;").unwrap();
        assert!(migrate(&db).is_err());
    }

    #[test]
    fn large_legacy_rows_remain_visible_and_writes_are_bounded() {
        let mut db = Connection::open_in_memory().unwrap();
        migrate(&db).unwrap();
        let mut report = Report {
            files: 3,
            ..Default::default()
        };
        let mut legacy = serde_json::to_string(&report).unwrap();
        legacy.push_str(&" ".repeat(230000));
        db.execute("INSERT INTO reports(body) VALUES (?)", [legacy])
            .unwrap();
        assert_eq!(page(&db, false, None).unwrap()[0].1.files, 3);
        report.project = "a".repeat(MAX_REPORT_BYTES);
        assert_eq!(save(&mut db, &report), Err("oversized"));
        assert_eq!(page(&db, false, None).unwrap().len(), 1);
        db.execute("UPDATE reports SET body='{'", []).unwrap();
        assert_eq!(page(&db, false, None).unwrap_err(), "corrupt");
    }
}
