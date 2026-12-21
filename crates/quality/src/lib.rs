mod bindings;
mod cargo;
pub mod comparison;
mod flow;
mod language;
mod policy;
use cap_std::fs::Dir;
pub use cargo::CargoReport;
use language::Language;
use serde::{Deserialize, Serialize};
use std::{
    io::Read,
    path::{Path, PathBuf},
    sync::atomic::{AtomicBool, Ordering},
    time::Instant,
};
use tree_sitter::Parser;

const FILE: u64 = 512 * 1024;
const TOTAL: u64 = 16 * 1024 * 1024;

#[derive(Serialize, Deserialize, Debug, PartialEq, Eq)]
pub struct Finding {
    pub rule: String,
    #[serde(default)]
    pub evidence: Option<policy::Evidence>,
    pub file: String,
    pub first: usize,
    pub last: usize,
    pub start: usize,
    pub end: usize,
    pub measured: usize,
    pub limit: usize,
    pub fingerprint: String,
    #[serde(default)]
    pub occurrence_id: String,
}
#[derive(Default, Serialize, Deserialize, Debug)]
pub struct Report {
    #[serde(default)]
    pub snapshot_id: String,
    #[serde(default)]
    pub scope_id: String,
    #[serde(default)]
    pub started: u64,
    #[serde(default)]
    pub finished: u64,
    #[serde(default)]
    pub revision: String,
    #[serde(default)]
    pub ignored_files: usize,
    #[serde(default)]
    pub parsed_languages: std::collections::BTreeMap<String, usize>,
    #[serde(default)]
    pub inventory: std::collections::BTreeMap<String, usize>,
    #[serde(default)]
    pub reasons: std::collections::BTreeSet<String>,
    #[serde(default)]
    pub profile: Profile,
    #[serde(default)]
    pub cargo: Option<CargoReport>,
    pub project: String,
    pub status: String,
    pub files: usize,
    pub parsed: usize,
    pub skipped: usize,
    pub invalid: usize,
    pub limited: bool,
    pub threshold: usize,
    pub findings: Vec<Finding>,
}
#[derive(Clone, Copy, Debug, Deserialize, Serialize, PartialEq, Eq)]
pub struct Profile {
    pub security: bool,
    pub architecture: bool,
    pub quality: bool,
    pub dependencies: bool,
}
impl Default for Profile {
    fn default() -> Self {
        Self {
            quality: true,
            security: false,
            architecture: false,
            dependencies: false,
        }
    }
}
fn now() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs()
}
pub struct Snapshot {
    root: Dir,
    manifests: Vec<(String, bool, String)>,
    report: Report,
    sources: Vec<(String, Language, String)>,
    bytes: u64,
    entries: usize,
}
fn id(path: &Path) -> String {
    blake3::hash(path.as_os_str().as_encoded_bytes()).to_hex()[..16].to_owned()
}
impl Snapshot {
    pub fn cargo_files(&self) -> usize {
        self.manifests.len()
    }
    pub fn summary(&self) -> &Report {
        &self.report
    }
    pub fn load(root: &Path, cancel: &AtomicBool) -> Result<Self, &'static str> {
        if !root.is_absolute() || root.is_symlink() {
            return Err("folder");
        }
        let dir =
            Dir::open_ambient_dir(root, cap_std::ambient_authority()).map_err(|_| "folder")?;
        let root = root.canonicalize().map_err(|_| "folder")?;
        let mut identity = blake3::Hasher::new();
        identity.update(root.as_os_str().as_encoded_bytes());
        #[cfg(unix)]
        {
            use cap_std::fs::MetadataExt;
            let meta = dir.dir_metadata().map_err(|_| "folder")?;
            identity
                .update(&meta.dev().to_le_bytes())
                .update(&meta.ino().to_le_bytes());
        }
        Self::read(dir, identity.finalize().to_hex()[..32].to_owned(), cancel)
    }
    pub fn refresh(&self, cancel: &AtomicBool) -> Result<Self, &'static str> {
        Self::read(
            self.root.try_clone().map_err(|_| "folder")?,
            self.report.project.clone(),
            cancel,
        )
    }
    fn read(dir: Dir, project: String, cancel: &AtomicBool) -> Result<Self, &'static str> {
        let mut s = Self {
            root: dir.try_clone().map_err(|_| "folder")?,
            report: Report {
                project,
                status: "ready".into(),
                ..Default::default()
            },
            sources: vec![],
            manifests: vec![],
            bytes: 0,
            entries: 0,
        };
        s.collect(dir, PathBuf::new(), 0, cancel, Instant::now());
        if cancel.load(Ordering::Relaxed) {
            return Err("cancelled");
        }
        if s.sources.is_empty() && s.manifests.is_empty() {
            return Err(if s.report.skipped > 0 || s.report.limited {
                "unreadable"
            } else {
                "empty"
            });
        }
        s.sources.sort_by(|a, b| a.0.cmp(&b.0));
        s.manifests.sort_by(|a, b| a.0.cmp(&b.0));
        s.report.files = s.sources.len() + s.manifests.len();
        let mut digest = blake3::Hasher::new();
        digest.update(s.report.project.as_bytes());
        for (file, _, body) in &s.sources {
            digest
                .update(file.as_bytes())
                .update(blake3::hash(body.as_bytes()).as_bytes());
        }
        for (file, _, body) in &s.manifests {
            digest
                .update(file.as_bytes())
                .update(blake3::hash(body.as_bytes()).as_bytes());
        }
        s.report.snapshot_id = digest.finalize().to_hex().to_string();
        Ok(s)
    }
    fn collect(
        &mut self,
        dir: Dir,
        base: PathBuf,
        depth: usize,
        cancel: &AtomicBool,
        started: Instant,
    ) {
        let Ok(entries) = dir.entries() else {
            self.report.skipped += 1;
            return;
        };
        let remaining = 20000usize.saturating_sub(self.entries);
        let mut ordered = Vec::new();
        for item in entries.take(remaining + 1) {
            if cancel.load(Ordering::Relaxed) || started.elapsed().as_secs() >= 30 {
                self.report.limited = true;
                return;
            }
            match item {
                Ok(e) => ordered.push(e),
                Err(_) => self.report.skipped += 1,
            }
        }
        if ordered.len() > remaining {
            self.report.limited = true;
            self.report.reasons.insert("entries".into());
            return;
        }
        ordered.sort_by_key(|e| e.file_name());
        for e in ordered {
            if self.entries >= 20000
                || started.elapsed().as_secs() >= 30
                || cancel.load(Ordering::Relaxed)
            {
                self.report.limited = true;
                break;
            }
            self.entries += 1;
            let name = e.file_name();
            let path = base.join(&name);
            let Ok(kind) = e.file_type() else {
                self.report.skipped += 1;
                continue;
            };
            if kind.is_dir() {
                if matches!(
                    name.to_str(),
                    Some(
                        ".git"
                            | "target"
                            | "vendor"
                            | "node_modules"
                            | "dist"
                            | "generated"
                            | "build"
                    )
                ) {
                    continue;
                }
                if depth >= 24 {
                    self.report.skipped += 1;
                    continue;
                }
                match dir.open_dir(&name) {
                    Ok(sub) => self.collect(sub, path, depth + 1, cancel, started),
                    Err(_) => self.report.skipped += 1,
                }
            } else if !kind.is_file() {
                self.report.skipped += 1
            } else if Language::detect(&path).is_some()
                || matches!(name.to_str(), Some("Cargo.toml" | "Cargo.lock"))
            {
                if self.sources.len() + self.manifests.len() >= 2048 || self.bytes >= TOTAL {
                    self.report.limited = true;
                    return;
                }
                let mut text = String::new();
                let result = dir.open(&name).and_then(|mut file| {
                    let before = file.metadata()?;
                    if !before.is_file() || before.len() > FILE {
                        return Err(std::io::ErrorKind::InvalidData.into());
                    }
                    #[cfg(unix)]
                    {
                        use cap_std::fs::MetadataExt;
                        if before.nlink() != 1 || before.dev() != self.root.dir_metadata()?.dev() {
                            return Err(std::io::ErrorKind::PermissionDenied.into());
                        }
                    }
                    file.by_ref().take(FILE + 1).read_to_string(&mut text)?;
                    let after = file.metadata()?;
                    if before.len() != after.len()
                        || before.modified()? != after.modified()?
                        || after.len() != text.len() as u64
                    {
                        self.report.reasons.insert("changed".into());
                        return Err(std::io::ErrorKind::Interrupted.into());
                    }
                    Ok(())
                });
                if result.is_err()
                    || text.contains('\0')
                    || text.len() as u64 > FILE
                    || self.bytes + text.len() as u64 > TOTAL
                {
                    self.report.skipped += 1;
                    continue;
                }
                self.bytes += text.len() as u64;
                let handle = id(&Path::new(&self.report.project).join(&path));
                if let Some(language) = Language::detect(&path) {
                    *self
                        .report
                        .inventory
                        .entry(language.name().into())
                        .or_default() += 1;
                    let suffix = path
                        .extension()
                        .and_then(|x| x.to_str())
                        .unwrap_or_default();
                    self.sources
                        .push((format!("{handle}.{suffix}"), language, text));
                } else {
                    self.manifests.push((handle, name == "Cargo.lock", text));
                }
            } else {
                self.report.ignored_files += 1;
            }
        }
    }
    pub fn run(
        &self,
        threshold: usize,
        cancel: &AtomicBool,
        progress: impl FnMut(usize),
    ) -> Result<Report, &'static str> {
        self.review(threshold, Profile::default(), cancel, progress)
    }
    pub fn review(
        &self,
        threshold: usize,
        profile: Profile,
        cancel: &AtomicBool,
        mut progress: impl FnMut(usize),
    ) -> Result<Report, &'static str> {
        if !(10..=500).contains(&threshold) {
            return Err("limit");
        }
        let source_profile = profile.quality || profile.architecture || profile.security;
        let cargo = profile.architecture || profile.dependencies;
        let sources = if source_profile {
            self.sources.as_slice()
        } else {
            &[]
        };
        let manifests = if cargo {
            self.manifests.as_slice()
        } else {
            &[]
        };
        if sources.is_empty() && manifests.is_empty() {
            return Err("scope");
        }
        let mut scope = blake3::Hasher::new();
        for (file, _, _) in sources {
            scope.update(file.as_bytes()).update(&[0]);
        }
        for (file, is_lock, _) in manifests {
            scope
                .update(file.as_bytes())
                .update(&[1, u8::from(*is_lock)]);
        }
        let mut parser = Parser::new();
        let mut active = None;
        let mut r = Report {
            started: now(),
            revision: "2.0-b2".into(),
            scope_id: scope.finalize().to_hex().to_string(),
            ignored_files: self.report.ignored_files,
            snapshot_id: self.report.snapshot_id.clone(),
            reasons: self.report.reasons.clone(),
            inventory: self.report.inventory.clone(),
            project: self.report.project.clone(),
            profile,
            files: sources.len() + manifests.len(),
            skipped: self.report.skipped,
            limited: self.report.limited,
            threshold,
            ..Default::default()
        };
        let start = Instant::now();
        if cargo {
            let mut c = CargoReport::default();
            for (i, (file, lock, text)) in manifests.iter().enumerate() {
                if cancel.load(Ordering::Relaxed) || start.elapsed().as_secs() >= 60 {
                    r.limited = true;
                    break;
                }
                let before = c.invalid;
                let total = c.manifests + c.locks;
                c.ingest(
                    file,
                    *lock,
                    text,
                    profile.architecture,
                    profile.dependencies,
                );
                r.parsed += c.manifests + c.locks - total;
                r.invalid += c.invalid - before;
                progress(i + 1);
            }
            r.limited |= c.truncated;
            r.cargo = Some(c);
        }
        for (index, (file, language, text)) in sources.iter().enumerate() {
            if cancel.load(Ordering::Relaxed) {
                break;
            }
            if start.elapsed().as_secs() >= 60 || r.findings.len() >= 500 {
                r.limited = true;
                break;
            }
            if active != Some(*language) {
                parser
                    .set_language(&language.grammar())
                    .map_err(|_| "parser")?;
                active = Some(*language);
            }
            if *language != Language::Rust && (profile.security || profile.architecture) {
                r.reasons.insert("unsupported_profile".into());
            }
            let mut stop = |_: &tree_sitter::ParseState| {
                cancel.load(Ordering::Relaxed) || start.elapsed().as_secs() >= 60
            };
            let bytes = text.as_bytes();
            let options = tree_sitter::ParseOptions::new().progress_callback(&mut stop);
            let tree = parser.parse_with_options(
                &mut |offset, _| bytes.get(offset..).unwrap_or_default(),
                None,
                Some(options),
            );
            let Some(tree) = tree else {
                r.limited = true;
                break;
            };
            if tree.root_node().has_error() {
                r.invalid += 1
            } else {
                r.parsed += 1;
                *r.parsed_languages
                    .entry(language.name().into())
                    .or_default() += 1;
                let mut cursor = tree.walk();
                'walk: loop {
                    if cancel.load(Ordering::Relaxed) || start.elapsed().as_secs() >= 60 {
                        r.limited = true;
                        break;
                    }
                    let n = cursor.node();
                    let first = n.start_position().row + 1;
                    let mut end = n;
                    let last = n.end_position().row + 1;
                    let rule = match n.kind() {
                        kind if profile.quality
                            && language.function(kind)
                            && last - first + 1 > threshold =>
                        {
                            Some((
                                if *language == Language::Rust {
                                    "RS-LENGTH@1"
                                } else {
                                    "FN-LENGTH@1"
                                },
                                last - first + 1,
                                threshold,
                            ))
                        }
                        _ if profile.quality && flow::after_exit(n, *language) => {
                            Some(("FLOW-AFTER-RETURN@1", 1, 0))
                        }
                        _ if *language != Language::Rust => None,
                        "let_declaration" if profile.quality => {
                            if let Some(next) = bindings::overwritten(n, bytes) {
                                end = next;
                                Some(("RS-INITIAL-OVERWRITE@1", 1, 0))
                            } else {
                                policy::review(n, bytes, profile)
                            }
                        }
                        "parameters"
                            if profile.quality
                                && n.parent().is_some_and(|p| p.kind() == "function_item")
                                && n.named_child_count() > 6 =>
                        {
                            let mut c = n.walk();
                            let count = n
                                .named_children(&mut c)
                                .filter(|p| p.kind() == "parameter")
                                .count();
                            (count > 6).then_some(("RS-PARAMS@1", count, 6))
                        }
                        _ => policy::review(n, bytes, profile),
                    };
                    if let Some((rule, measured, limit)) = rule {
                        if r.findings.len() >= 500 {
                            r.limited = true;
                            break;
                        }
                        let mut hash = blake3::Hasher::new();
                        hash.update(file.as_bytes())
                            .update(rule.as_bytes())
                            .update(&bytes[n.start_byte()..end.end_byte()]);
                        if rule == "FLOW-AFTER-RETURN@1" {
                            if let Some(prev) = n.prev_named_sibling() {
                                hash.update(&bytes[prev.byte_range()]);
                            }
                        }
                        if n.kind() == "parameters" {
                            if let Some(parent) = n.parent().filter(|p| p.kind() == "function_item")
                            {
                                hash.update(&bytes[parent.byte_range()]);
                            }
                        }
                        let fingerprint = hash.finalize().to_hex().to_string();
                        r.findings.push(Finding {
                            occurrence_id: blake3::hash(
                                format!("{fingerprint}:{}", n.start_byte()).as_bytes(),
                            )
                            .to_hex()[..32]
                                .to_owned(),
                            rule: rule.into(),
                            evidence: Some(policy::evidence(rule)),
                            file: file.clone(),
                            first,
                            last: end.end_position().row + 1,
                            start: n.start_byte(),
                            end: end.end_byte(),
                            measured,
                            limit,
                            fingerprint,
                        });
                    }
                    if cursor.goto_first_child() {
                        continue;
                    }
                    while !cursor.goto_next_sibling() {
                        if !cursor.goto_parent() {
                            break 'walk;
                        }
                    }
                }
            }
            progress(manifests.len() + index + 1);
        }
        if r.skipped > 0 {
            r.reasons.insert("skipped".into());
        }
        if r.invalid > 0 {
            r.reasons.insert("syntax".into());
        }
        if r.limited {
            r.reasons.insert(
                if self.report.limited {
                    "index_limit"
                } else if r.findings.len() >= 500 {
                    "finding_limit"
                } else if start.elapsed().as_secs() >= 60 {
                    "deadline"
                } else {
                    "analysis_limit"
                }
                .into(),
            );
        }
        if let Some(c) = &r.cargo {
            if c.unresolved > 0 {
                r.reasons.insert("unresolved".into());
            }
            if c.locks == 0 && (profile.dependencies || c.manifests > 0) {
                r.reasons.insert("missing_lock".into());
            }
            if profile.dependencies && c.locks > 0 {
                match &c.catalog {
                    None => {
                        r.reasons.insert("catalog_error".into());
                    }
                    Some(db) if !db.complete => {
                        r.reasons.insert("catalog_subset".into());
                    }
                    _ => {}
                }
                if c.unsupported > 0 {
                    r.reasons.insert("unsupported_packages".into());
                }
            }
        }
        r.finished = now();
        r.status = if cancel.load(Ordering::Relaxed) {
            "cancelled"
        } else if !r.reasons.is_empty() {
            "partial"
        } else {
            "completed"
        }
        .into();
        Ok(r)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    const SAMPLE: &str = include_str!("../../../tests/fixtures/positive/lib.rs");
    const CLEAN: &str = include_str!("../../../tests/fixtures/negative/lib.rs");
    fn audit(root: &Path) -> Report {
        let cancel = AtomicBool::new(false);
        Snapshot::load(root, &cancel)
            .unwrap()
            .run(10, &cancel, |_| {})
            .unwrap()
    }
    #[test]
    fn metrics_and_redaction() {
        let d = tempfile::tempdir().unwrap();
        let file = d.path().join("имя-MASK_TEST.rs");
        fs::write(&file, CLEAN).unwrap();
        assert!(audit(d.path()).findings.is_empty());
        fs::write(&file, SAMPLE).unwrap();
        let r = audit(d.path());
        assert_eq!(r.findings.len(), 2);
        assert_eq!(r.findings[0].measured, 11);
        assert_eq!(r.findings[1].measured, 7);
        assert!(!serde_json::to_string(&r).unwrap().contains("MASK_TEST"));
        fs::write(file, format!("\n{SAMPLE}")).unwrap();
        assert_eq!(
            r.findings[0].fingerprint,
            audit(d.path()).findings[0].fingerprint
        );
    }

    #[test]
    fn fresh_content_and_distinct_identities() {
        let a = tempfile::tempdir().unwrap();
        let b = tempfile::tempdir().unwrap();
        let cancel = AtomicBool::new(false);
        let path = a.path().join("lib.rs");
        fs::write(&path, CLEAN).unwrap();
        let old = Snapshot::load(a.path(), &cancel).unwrap();
        fs::write(&path, SAMPLE.repeat(2)).unwrap();
        fs::write(b.path().join("lib.rs"), SAMPLE).unwrap();
        let new = old.refresh(&cancel).unwrap();
        let result = new.run(10, &cancel, |_| {}).unwrap();
        assert_eq!(old.summary().project, result.project);
        assert_ne!(old.summary().snapshot_id, result.snapshot_id);
        assert_ne!(audit(b.path()).findings[0].file, result.findings[0].file);
        assert_eq!(
            result.findings[0].fingerprint,
            result.findings[2].fingerprint
        );
        assert_ne!(
            result.findings[0].occurrence_id,
            result.findings[2].occurrence_id
        );
        fs::remove_file(path).unwrap();
        assert_eq!(new.refresh(&cancel).err(), Some("empty"));
    }
    #[cfg(unix)]
    #[test]
    fn rejects_shared_inodes() {
        let a = tempfile::tempdir().unwrap();
        let b = tempfile::tempdir().unwrap();
        let path = a.path().join("lib.rs");
        fs::write(&path, SAMPLE).unwrap();
        fs::hard_link(path, b.path().join("shared.rs")).unwrap();
        assert_eq!(
            Snapshot::load(b.path(), &AtomicBool::new(false)).err(),
            Some("unreadable")
        );
    }
    #[test]
    fn partial_and_snapshot() {
        let d = tempfile::tempdir().unwrap();
        let root = d.path();
        let c = AtomicBool::new(false);
        fs::write(root.join("other.txt"), "").unwrap();
        assert!(Snapshot::load(root, &c).is_err());
        fs::create_dir(root.join("vendor")).unwrap();
        fs::write(root.join("vendor/lib.rs"), SAMPLE).unwrap();
        fs::write(root.join("bad.rs"), "fn (").unwrap();
        fs::write(root.join("binary.rs"), [0]).unwrap();
        fs::write(root.join("large.rs"), vec![32; FILE as usize + 1]).unwrap();
        let s = Snapshot::load(root, &c).unwrap();
        fs::write(root.join("bad.rs"), CLEAN).unwrap();
        let r = s.run(10, &c, |_| {}).unwrap();
        assert_eq!((r.invalid, r.skipped, r.files), (1, 2, 1));
        assert_eq!(r.status, "partial");
        assert_eq!(
            s.run(10, &AtomicBool::new(true), |_| {}).unwrap().status,
            "cancelled"
        );
    }
    #[cfg(unix)]
    #[test]
    fn skips_links() {
        let d = tempfile::tempdir().unwrap();
        let sub = d.path().join("sub");
        fs::create_dir(&sub).unwrap();
        fs::write(d.path().join("outside.rs"), SAMPLE).unwrap();
        std::os::unix::fs::symlink(d.path().join("outside.rs"), sub.join("link.rs")).unwrap();
        fs::write(sub.join("lib.rs"), CLEAN).unwrap();
        let r = audit(&sub);
        assert_eq!(r.skipped, 1);
        assert!(r.findings.is_empty());
    }
}

#[cfg(test)]
mod benchmark {
    use super::*;
    #[test]
    #[ignore = "synthetic throughput measurement"]
    fn synthetic() {
        let d = tempfile::tempdir().unwrap();
        let source = "fn simple(n: usize) -> usize { n + 1 }\n".repeat(100);
        for i in 0..200 {
            std::fs::write(d.path().join(format!("module{i}.rs")), &source).unwrap();
        }
        let stop = AtomicBool::new(false);
        let start = Instant::now();
        let result = Snapshot::load(d.path(), &stop)
            .unwrap()
            .run(80, &stop, |_| {})
            .unwrap();
        assert_eq!(result.parsed, 200);
        assert_eq!(result.status, "completed");
        println!("200 files, 20000 lines, {:?}", start.elapsed());
    }
}
