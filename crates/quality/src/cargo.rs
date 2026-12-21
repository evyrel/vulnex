use semver::Version;
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};

const REGISTRY: &str = "registry+https://github.com/rust-lang/crates.io-index";
const MAX_PACKAGES: usize = 2048;
const MAX_EDGES: usize = 8192;
#[derive(Debug, Default, Serialize, Deserialize)]
pub struct CargoReport {
    #[serde(default)]
    pub catalog: Option<CatalogInfo>,
    pub manifests: usize,
    pub declarations: usize,
    pub locks: usize,
    pub packages: usize,
    pub edges: usize,
    pub unresolved: usize,
    pub max_fanout: usize,
    pub cycles: usize,
    pub invalid: usize,
    pub checked: usize,
    pub unsupported: usize,
    pub matches: Vec<Notice>,
    pub truncated: bool,
}
#[derive(Serialize, Deserialize, Debug)]
pub struct CatalogInfo {
    pub as_of: String,
    pub complete: bool,
    pub count: usize,
}
#[derive(Deserialize)]
struct Catalog {
    as_of: String,
    complete: bool,
    records: Vec<Advisory>,
}
fn catalog() -> Option<&'static Catalog> {
    static DB: std::sync::OnceLock<Option<Catalog>> = std::sync::OnceLock::new();
    DB.get_or_init(|| {
        let data: Catalog = serde_json::from_str(include_str!("../data/rustsec.json")).ok()?;
        let mut ids = BTreeSet::new();
        if data.records.is_empty()
            || data.records.iter().any(|a| {
                a.ranges.is_empty()
                    || !ids.insert(&a.id)
                    || a.ranges
                        .iter()
                        .any(|(lo, hi)| lo.cmp_precedence(hi).is_ge())
            })
        {
            return None;
        }
        Some(data)
    })
    .as_ref()
}
#[derive(Deserialize)]
struct Advisory {
    id: String,
    package: String,
    modified: String,
    ranges: Vec<(Version, Version)>,
}
#[derive(Serialize, Deserialize, Debug, PartialEq, Eq)]
pub struct Notice {
    #[serde(default)]
    occurrence_id: String,
    #[serde(default)]
    lock_id: String,
    id: String,
    package: String,
    modified: String,
    version: String,
    fixed: String,
}
#[derive(Deserialize)]
struct Lock {
    version: u32,
    package: Vec<Package>,
}
#[derive(Deserialize)]
struct Package {
    name: String,
    version: String,
    source: Option<String>,
    #[serde(default)]
    dependencies: Vec<String>,
}
fn manifest(text: &str) -> Option<usize> {
    let m: toml::Table = toml::from_str(text).ok()?;
    if let Some(p) = m.get("package") {
        if p.get("name")?.as_str()?.trim().is_empty() {
            return None;
        }
    } else {
        m.get("workspace")?.as_table()?;
    }
    let mut sections = vec![&m];
    if let Some(t) = m.get("target") {
        for platform in t.as_table()?.values() {
            sections.push(platform.as_table()?);
        }
    }
    if let Some(w) = m.get("workspace") {
        sections.push(w.as_table()?);
    }
    let mut count = 0;
    for section in sections {
        for kind in ["dependencies", "dev-dependencies", "build-dependencies"] {
            if let Some(deps) = section.get(kind) {
                for dep in deps.as_table()?.values() {
                    if !dep.is_str() && !dep.is_table() {
                        return None;
                    }
                    count += 1;
                }
            }
        }
    }
    Some(count)
}
fn cycle_count(graph: &[BTreeSet<usize>]) -> usize {
    // Iterative Kosaraju keeps adversarial graph depth off the call stack.
    let mut reverse = vec![Vec::new(); graph.len()];
    let mut visited = vec![false; graph.len()];
    let mut order = Vec::new();
    for (i, edges) in graph.iter().enumerate() {
        for &to in edges {
            reverse[to].push(i);
        }
        let mut stack = vec![(i, false)];
        while let Some((v, exit)) = stack.pop() {
            if exit {
                order.push(v);
            } else if !visited[v] {
                visited[v] = true;
                stack.push((v, true));
                stack.extend(graph[v].iter().map(|&n| (n, false)));
            }
        }
    }
    let mut cycles = 0;
    for seed in order.into_iter().rev() {
        if !visited[seed] {
            continue;
        }
        let mut stack = vec![seed];
        let mut size = 0;
        while let Some(v) = stack.pop() {
            if std::mem::replace(&mut visited[v], false) {
                size += 1;
                stack.extend(reverse[v].iter().copied());
            }
        }
        if size > 1 || graph[seed].contains(&seed) {
            cycles += 1;
        }
    }
    cycles
}
impl CargoReport {
    pub fn ingest(
        &mut self,
        file: &str,
        lock: bool,
        text: &str,
        architecture: bool,
        dependencies: bool,
    ) {
        if !lock {
            if let Some(count) = manifest(text) {
                self.manifests += 1;
                self.declarations += count;
            } else {
                self.invalid += 1
            }
            return;
        }
        let Ok(lock) = toml::from_str::<Lock>(text) else {
            self.invalid += 1;
            return;
        };
        if !(2..=4).contains(&lock.version) || lock.package.is_empty() {
            self.invalid += 1;
            return;
        }
        if lock.package.len() > MAX_PACKAGES
            || lock
                .package
                .iter()
                .map(|p| p.dependencies.len())
                .sum::<usize>()
                > MAX_EDGES
        {
            self.truncated = true;
            return;
        }
        let mut keys = BTreeMap::new();
        let mut exact = BTreeSet::new();
        for (i, p) in lock.package.iter().enumerate() {
            if p.name.is_empty()
                || p.name.contains(char::is_whitespace)
                || Version::parse(&p.version).is_err()
                || !exact.insert((&p.name, &p.version, &p.source))
            {
                self.invalid += 1;
                return;
            }
            let mut labels = vec![p.name.clone(), format!("{} {}", p.name, p.version)];
            if let Some(source) = &p.source {
                labels.push(format!("{} {} ({source})", p.name, p.version));
            }
            for label in labels {
                keys.entry(label)
                    .and_modify(|v| *v = None)
                    .or_insert(Some(i));
            }
        }
        self.locks += 1;
        self.packages += lock.package.len();
        if architecture {
            let mut graph = vec![BTreeSet::new(); lock.package.len()];
            for (i, p) in lock.package.iter().enumerate() {
                for dep in &p.dependencies {
                    if let Some(Some(j)) = keys.get(dep) {
                        graph[i].insert(*j);
                    } else {
                        self.unresolved += 1;
                    }
                }
                self.edges += graph[i].len();
                self.max_fanout = self.max_fanout.max(graph[i].len());
            }
            self.cycles += cycle_count(&graph);
        }
        if dependencies {
            let Some(db) = catalog() else {
                self.unsupported += lock.package.len();
                return;
            };
            self.catalog = Some(CatalogInfo {
                count: db.records.len(),
                as_of: db.as_of.clone(),
                complete: db.complete,
            });
            for p in &lock.package {
                if p.source.as_deref() != Some(REGISTRY) {
                    self.unsupported += 1;
                    continue;
                }
                let Ok(version) = Version::parse(&p.version) else {
                    self.unsupported += 1;
                    continue;
                };
                if !version.pre.is_empty() || !version.build.is_empty() {
                    self.unsupported += 1;
                    continue;
                }
                let mut known = false;
                for a in db.records.iter().filter(|a| a.package == p.name) {
                    known = true;
                    for (lo, hi) in &a.ranges {
                        if version.cmp_precedence(lo).is_ge() && version.cmp_precedence(hi).is_lt()
                        {
                            if self.matches.len() >= 64 {
                                self.truncated = true;
                                break;
                            }
                            self.matches.push(Notice {
                                id: a.id.clone(),
                                package: a.package.clone(),
                                modified: a.modified.clone(),
                                version: version.to_string(),
                                fixed: hi.to_string(),
                                lock_id: file.to_owned(),
                                occurrence_id: blake3::hash(
                                    format!("{file}:{}:{version}", a.id).as_bytes(),
                                )
                                .to_hex()[..32]
                                    .to_owned(),
                            });
                            break;
                        }
                    }
                }
                if known {
                    self.checked += 1;
                } else {
                    self.unsupported += 1;
                }
            }
        }
    }
}
