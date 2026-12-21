use crate::{Profile, Report};
use serde::Serialize;
use std::collections::BTreeMap;

/// Compact source evidence retained while walking history from newest to oldest.
pub struct Baseline {
    project: String,
    revision: String,
    scope: String,
    profile: Profile,
    threshold: usize,
    complete: bool,
    counts: BTreeMap<String, usize>,
}

#[derive(Serialize, Debug, PartialEq, Eq)]
#[serde(tag = "state", rename_all = "snake_case")]
pub enum Comparison {
    Incompatible {
        reason: Reason,
        unverified: usize,
    },
    Compared {
        added: usize,
        unchanged: usize,
        resolved: usize,
    },
}

#[derive(Serialize, Debug, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Reason {
    Project,
    Revision,
    Profile,
    Incomplete,
    Scope,
}

impl From<&Report> for Baseline {
    fn from(report: &Report) -> Self {
        let mut counts = BTreeMap::new();
        for finding in &report.findings {
            *counts.entry(finding.fingerprint.clone()).or_default() += 1;
        }
        Self {
            project: report.project.clone(),
            revision: report.revision.clone(),
            scope: report.scope_id.clone(),
            profile: report.profile,
            threshold: report.threshold,
            complete: report.status == "completed"
                && report.files == report.parsed
                && !report.limited
                && report.skipped == 0
                && report.invalid == 0
                && report.reasons.is_empty(),
            counts,
        }
    }
}

impl Baseline {
    fn mismatch(&self, previous: &Self) -> Option<Reason> {
        if self.project.is_empty() || self.project != previous.project {
            return Some(Reason::Project);
        }
        if self.revision.is_empty() || self.revision != previous.revision {
            return Some(Reason::Revision);
        }
        if self.profile != previous.profile || self.threshold != previous.threshold {
            return Some(Reason::Profile);
        }
        if !self.complete || !previous.complete {
            return Some(Reason::Incomplete);
        }
        if self.scope.is_empty() || self.scope != previous.scope {
            return Some(Reason::Scope);
        }
        None
    }

    /// Counts occurrences as a multiset, independently of changes to their offsets.
    pub fn compare(&self, previous: &Self) -> Comparison {
        let total = previous.counts.values().sum::<usize>();
        if let Some(reason) = self.mismatch(previous) {
            return Comparison::Incompatible {
                reason,
                unverified: total,
            };
        }
        let unchanged = self
            .counts
            .iter()
            .map(|(key, n)| previous.counts.get(key).map_or(0, |old| *old.min(n)))
            .sum::<usize>();
        Comparison::Compared {
            added: self.counts.values().sum::<usize>() - unchanged,
            unchanged,
            resolved: total - unchanged,
        }
    }
}
