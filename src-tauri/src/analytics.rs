use crate::{history, Result};
use quality::{comparison::Baseline, Report};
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
    let mut out: Vec<Value> = vec![];
    let mut newer = BTreeMap::<String, (usize, Baseline)>::new();
    while out.len() < 20 {
        let page = history::page(db, false, before)?;
        if page.is_empty() {
            break;
        }
        before = page.last().map(|r| r.2);
        for (time, report, id) in page {
            let baseline = Baseline::from(&report);
            if let Some((index, current)) = newer.remove(&report.project) {
                out[index]["comparison"] =
                    serde_json::to_value(current.compare(&baseline)).map_err(|_| "storage")?;
            }
            newer.insert(report.project.clone(), (out.len(), baseline));
            out.push(summarize(time, report, id));
        }
    }
    Ok(out)
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn never_skip_an_incompatible_predecessor() {
        let mut db = Connection::open_in_memory().unwrap();
        history::migrate(&db).unwrap();
        for (project, status) in [
            ("a", "completed"),
            ("a", "partial"),
            ("b", "completed"),
            ("a", "completed"),
        ] {
            history::save(
                &mut db,
                &Report {
                    project: project.into(),
                    revision: "current".into(),
                    scope_id: "scope".into(),
                    status: status.into(),
                    ..Default::default()
                },
            )
            .unwrap();
        }
        let data = summaries(&db).unwrap();
        assert_eq!(data[0]["comparison"]["reason"], "incomplete");
        assert!(data[1].get("comparison").is_none());
        assert!(data[3].get("comparison").is_none());
    }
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
