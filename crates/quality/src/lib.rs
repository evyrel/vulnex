mod cargo;
mod policy;
use cap_std::fs::Dir;
pub use cargo::CargoReport;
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
    pub file: String,
    pub first: usize,
    pub last: usize,
    pub start: usize,
    pub end: usize,
    pub measured: usize,
    pub limit: usize,
    pub fingerprint: String,
}
#[derive(Default, Serialize, Deserialize, Debug)]
pub struct Report {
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
#[derive(Clone, Copy, Debug, Deserialize, Serialize)]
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
pub struct Snapshot {
    manifests: Vec<(String, bool, String)>,
    report: Report,
    sources: Vec<(String, String)>,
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
        let mut s = Self {
            report: Report {
                project: id(root),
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
        for entry in entries {
            if self.entries >= 20000
                || started.elapsed().as_secs() >= 30
                || cancel.load(Ordering::Relaxed)
            {
                self.report.limited = true;
                break;
            }
            self.entries += 1;
            let Ok(e) = entry else {
                self.report.skipped += 1;
                continue;
            };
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
            } else if path.extension().is_some_and(|x| x == "rs")
                || matches!(name.to_str(), Some("Cargo.toml" | "Cargo.lock"))
            {
                if self.sources.len() + self.manifests.len() >= 2048 || self.bytes >= TOTAL {
                    self.report.limited = true;
                    return;
                }
                let mut text = String::new();
                let result = dir
                    .open(&name)
                    .and_then(|f| f.take(FILE + 1).read_to_string(&mut text));
                if result.is_err()
                    || text.contains('\0')
                    || text.len() as u64 > FILE
                    || self.bytes + text.len() as u64 > TOTAL
                {
                    self.report.skipped += 1;
                    continue;
                }
                self.bytes += text.len() as u64;
                if path.extension().is_some_and(|x| x == "rs") {
                    self.sources.push((format!("{}.rs", id(&path)), text));
                } else {
                    self.manifests.push((id(&path), name == "Cargo.lock", text));
                }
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
        let rust = profile.quality || profile.architecture || profile.security;
        let cargo = profile.architecture || profile.dependencies;
        let sources = if rust { self.sources.as_slice() } else { &[] };
        let manifests = if cargo {
            self.manifests.as_slice()
        } else {
            &[]
        };
        if sources.is_empty() && manifests.is_empty() {
            return Err("scope");
        }
        let mut parser = Parser::new();
        parser
            .set_language(&tree_sitter_rust::LANGUAGE.into())
            .map_err(|_| "parser")?;
        let mut r = Report {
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
            for (i, (_, lock, text)) in manifests.iter().enumerate() {
                if cancel.load(Ordering::Relaxed) || start.elapsed().as_secs() >= 60 {
                    r.limited = true;
                    break;
                }
                let before = c.invalid;
                let total = c.manifests + c.locks;
                c.ingest(*lock, text, profile.architecture, profile.dependencies);
                r.parsed += c.manifests + c.locks - total;
                r.invalid += c.invalid - before;
                progress(i + 1);
            }
            r.limited |= c.truncated;
            r.cargo = Some(c);
        }
        for (index, (file, text)) in sources.iter().enumerate() {
            if cancel.load(Ordering::Relaxed) {
                r.status = "cancelled".into();
                return Ok(r);
            }
            if start.elapsed().as_secs() >= 60 || r.findings.len() >= 500 {
                r.limited = true;
                break;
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
                let mut cursor = tree.walk();
                'walk: loop {
                    let n = cursor.node();
                    let first = n.start_position().row + 1;
                    let last = n.end_position().row + 1;
                    let rule = match n.kind() {
                        "function_item" if profile.quality && last - first + 1 > threshold => {
                            Some(("RS-LENGTH@1", last - first + 1, threshold))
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
                            .update(&bytes[n.byte_range()]);
                        if n.kind() == "parameters" {
                            if let Some(parent) = n.parent().filter(|p| p.kind() == "function_item")
                            {
                                hash.update(&bytes[parent.byte_range()]);
                            }
                        }
                        let fingerprint = hash.finalize().to_hex().to_string();
                        r.findings.push(Finding {
                            rule: rule.into(),
                            file: file.clone(),
                            first,
                            last,
                            start: n.start_byte(),
                            end: n.end_byte(),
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
        r.status = if cancel.load(Ordering::Relaxed) {
            "cancelled"
        } else if r.invalid + r.skipped > 0
            || r.limited
            || profile.dependencies
            || r.cargo
                .as_ref()
                .is_some_and(|c| c.unresolved > 0 || (c.manifests > 0 && c.locks == 0))
        {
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
    fn partial_and_snapshot() {
        let d = tempfile::tempdir().unwrap();
        let root = d.path();
        let c = AtomicBool::new(false);
        fs::write(root.join("other.go"), "").unwrap();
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
