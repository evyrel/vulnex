use crate::{history, Result};
use quality::Report;
use rusqlite::Connection;
use serde_json::{json, Value};
use std::collections::BTreeMap;

fn summarize(time: i64, report: Report, id: i64) -> Value {
    let mut categories = BTreeMap::new();
    let mut severities = BTreeMap::new();
    let mut counts = BTreeMap::new();
    for finding in report.findings {
        *counts.entry(finding.file).or_insert(0usize) += 1;
        if let Some(meta) = finding.evidence {
            *categories.entry(meta.category).or_insert(0usize) += 1;
            *severities.entry(meta.severity).or_insert(0usize) += 1;
        }
    }
    let mut files = counts.into_iter().collect::<Vec<_>>();
    files.sort_by_key(|(_, n)| std::cmp::Reverse(*n));
    files.truncate(5);
    json!({"id":id,"stamp":time,"project":report.project,"status":report.status,
      "categories":categories,"severities":severities,"files":files,
      "parsed":report.parsed,"total":report.files,
      "matches":report.cargo.map(|c|c.matches.len()).filter(|_|report.profile.dependencies)})
}

pub(super) fn summaries(db: &Connection) -> Result<Vec<Value>> {
    let mut before = None;
    let mut out = vec![];
    while out.len() < 20 {
        let page = history::page(db, false, before)?;
        if page.is_empty() {
            break;
        }
        before = page.last().map(|r| r.2);
        out.extend(
            page.into_iter()
                .map(|(time, report, id)| summarize(time, report, id)),
        );
    }
    Ok(out)
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn separate_saved_projects() {
        let mut db = Connection::open_in_memory().unwrap();
        history::migrate(&db).unwrap();
        assert!(summaries(&db).unwrap().is_empty());
        for i in 0..7 {
            history::save(
                &mut db,
                &Report {
                    project: i.to_string(),
                    ..Default::default()
                },
            )
            .unwrap();
        }
        let data = summaries(&db).unwrap();
        assert_eq!(data.len(), 7);
        assert_eq!(data[0]["project"], "6");
        assert!(data[0]["matches"].is_null());
    }
}
