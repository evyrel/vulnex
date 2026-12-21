use quality::{CargoReport, Profile, Report, Snapshot};
use std::{fs, sync::atomic::AtomicBool};
const ALL: Profile = Profile {
    security: true,
    quality: true,
    architecture: true,
    dependencies: true,
};

fn review(source: &str, profile: Profile) -> Report {
    let dir = tempfile::tempdir().unwrap();
    fs::write(dir.path().join("MASK_TEST.rs"), source).unwrap();
    let stop = AtomicBool::new(false);
    Snapshot::load(dir.path(), &stop)
        .unwrap()
        .review(80, profile, &stop, |_| {})
        .unwrap()
}
#[test]
fn syntax_rules_and_negative_controls() {
    for (rule, yes, no) in [
        (
            "RS-UNSAFE-REVIEW@1",
            "fn f(){unsafe { work(); }}",
            "fn f(){ /* unsafe {} */ work(); }",
        ),
        (
            "RS-DEBUG-OUTPUT@1",
            "fn f(){std::dbg!(\"MASK_TEST\");}",
            "fn f(){let _ = \"dbg!(x)\"; other::dbg!(x);}",
        ),
        (
            "RS-PARSE-DISCARD@1",
            "fn f(s:&str){let _ = s.parse::<i32>();}",
            "fn f(s:&str){let value = s.parse::<i32>();}",
        ),
        (
            "RS-MODULE-WIDTH@1",
            "mod a; mod b; mod c; mod d; mod e; mod f; mod g; mod h; mod i;",
            "mod a; mod b; mod c; mod d; mod e; mod f; mod g; mod h;",
        ),
    ] {
        let r = review(yes, ALL);
        assert_eq!(r.findings.len(), 1, "{rule}");
        assert_eq!(r.findings[0].rule, rule);
        assert!(!serde_json::to_string(&r).unwrap().contains("MASK"));
        let r = review(no, ALL);
        assert_eq!(r.invalid, 0);
        assert!(r.findings.is_empty());
    }
    assert!(review("fn f(){dbg!(1);unsafe{work()}}", Profile::default())
        .findings
        .is_empty());
}
#[test]
fn catalog_boundaries_and_provenance() {
    for (name, v, hit) in [
        ("idna", "0.5.0", true),
        ("idna", "1.0.0", false),
        ("regex", "1.5.4", true),
        ("regex", "1.5.5", false),
        ("time", "0.2.6", false),
        ("time", "0.2.7", true),
        ("time", "0.2.23", false),
        ("idna", "0.5.0-MASK-TEST", false),
        ("unknown", "0.1.0", false),
    ] {
        let mut report = CargoReport::default();
        let lock = format!("version=3\n[[package]]\nname='{name}'\nversion='{v}'");
        report.ingest("synthetic", true, &lock, true, true);
        assert!(report.matches.is_empty());
        report.ingest(
            "synthetic",
            true,
            &format!("{lock}\nsource='registry+https://github.com/rust-lang/crates.io-index'"),
            true,
            true,
        );
        assert_eq!(report.matches.len(), usize::from(hit), "{name} {v}");
        assert_eq!(report.locks, 2);
        assert!(!serde_json::to_string(&report).unwrap().contains("MASK"));
    }
}
#[test]
fn graph_resolves_only_unique_references() {
    let mut report = CargoReport::default();
    report.ingest(
        "synthetic",
        true,
        r#"version=4
[[package]]
name="a"
version="1.0.0"
dependencies=["b","b 2.0.0","unknown"]
[[package]]
name="b"
version="1.0.0"
[[package]]
name="b"
version="2.0.0"
dependencies=["a"]
"#,
        true,
        false,
    );
    assert_eq!(
        (
            report.packages,
            report.edges,
            report.unresolved,
            report.cycles
        ),
        (3, 2, 2, 1)
    );
    assert_eq!(report.max_fanout, 1);
}
#[test]
fn malformed_and_target_specific_metadata() {
    let mut report = CargoReport::default();
    report.ingest(
        "synthetic",
        false,
        "[workspace.dependencies]\na='1'\n[target.unix.dev-dependencies]\nb={path='MASK_TEST'}",
        true,
        true,
    );
    assert_eq!(report.declarations, 2);
    report.ingest("synthetic", false, "[dependencies", true, true);
    report.ingest(
        "synthetic",
        false,
        "[package]\nname='test'\n[dependencies]\nx=12",
        true,
        true,
    );
    report.ingest("synthetic", true, "version=99\npackage=[]", true, true);
    assert_eq!(report.invalid, 3);
    assert!(!serde_json::to_string(&report).unwrap().contains("MASK"));
}
#[test]
fn actual_snapshot_and_history_compatibility() {
    let stop = AtomicBool::new(false);
    let dir =
        std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../tests/fixtures/workspace");
    let snap = Snapshot::load(&dir, &stop).unwrap();
    let mut progress = vec![];
    let r = snap.review(80, ALL, &stop, |n| progress.push(n)).unwrap();
    assert_eq!(progress, [1, 2, 3]);
    assert_eq!(r.parsed, 3);
    assert_eq!(r.status, "partial");
    assert_eq!(r.findings.len(), 2);
    let cargo = r.cargo.as_ref().unwrap();
    assert_eq!(
        (
            cargo.edges,
            cargo.cycles,
            cargo.declarations,
            cargo.matches.len()
        ),
        (1, 0, 1, 1)
    );
    let mut old = serde_json::to_value(r).unwrap();
    old.as_object_mut().unwrap().remove("profile");
    old.as_object_mut().unwrap().remove("cargo");
    let restored: Report = serde_json::from_value(old).unwrap();
    assert!(restored.profile.quality && !restored.profile.dependencies);
}

#[test]
fn separate_lock_occurrences() {
    let d = tempfile::tempdir().unwrap();
    for folder in ["a", "b"] {
        let path = d.path().join(folder);
        fs::create_dir(&path).unwrap();
        fs::write(
            path.join("Cargo.lock"),
            include_str!("../../../tests/fixtures/workspace/Cargo.lock"),
        )
        .unwrap();
    }
    let cancel = AtomicBool::new(false);
    let report = Snapshot::load(d.path(), &cancel)
        .unwrap()
        .review(80, ALL, &cancel, |_| {})
        .unwrap();
    let c = serde_json::to_value(report.cargo).unwrap();
    assert_eq!(c["catalog"]["count"], 3);
    assert_ne!(
        c["matches"][0]["occurrence_id"],
        c["matches"][1]["occurrence_id"]
    );
    assert_ne!(c["matches"][0]["lock_id"], c["matches"][1]["lock_id"]);
}

#[test]
fn binding_flow_requires_all_paths_and_preserves_evidence() {
    let check = |stmt: &str| {
        review(
            &format!("fn run(flag:bool){{\nlet mut число:u32=1;\n{stmt}\nconsume(число);}}"),
            ALL,
        )
    };
    for stmt in [
        "число=2;",
        "if flag{число=2;}else{число=3;}",
        "if flag{число=2;}else if flag{число=4;}else{число=3;}",
    ] {
        let r = check(stmt);
        assert_eq!(r.parsed, 1);
        assert_eq!(r.findings.len(), 1, "{stmt}");
        let f = &r.findings[0];
        assert_eq!(f.rule, "RS-INITIAL-OVERWRITE@1");
        assert_eq!((f.first, f.last), (2, 3));
        assert!(!serde_json::to_string(&r).unwrap().contains("число"));
    }
    for stmt in [
        "if flag{число=2;}",
        "if flag{число=2;}else{consume(число);}",
        "число+=2;",
        "число=число+1;",
        "let число=2;",
        "if flag {let mut число=2;}else{число=3;}",
        "call();число=2;",
        "число=read();",
        "while flag{число=1;}",
    ] {
        let r = check(stmt);
        assert_eq!(r.parsed, 1);
        assert!(r.findings.is_empty(), "{stmt}");
    }
    assert_ne!(
        check("число=2;").findings[0].fingerprint,
        check("число=3;").findings[0].fingerprint
    );
}

#[test]
fn compare_only_full_matching_scopes_and_count_duplicates() {
    use quality::comparison::{Baseline, Comparison, Reason};
    let d = tempfile::tempdir().unwrap();
    let file = d.path().join("one.rs");
    let cancel = AtomicBool::new(false);
    let run = |path: &std::path::Path, content: &str| {
        fs::write(path, content).unwrap();
        Snapshot::load(d.path(), &cancel)
            .unwrap()
            .run(80, &cancel, |_| {})
            .unwrap()
    };
    let first = run(&file, "fn f(){let _=a.parse();let _=a.parse();}");
    let previous = Baseline::from(&first);
    let mut next = run(&file, "fn f(){\nlet _=a.parse();let _=b.parse();}");
    assert_eq!(
        Baseline::from(&next).compare(&previous),
        Comparison::Compared {
            added: 1,
            unchanged: 1,
            resolved: 1
        }
    );
    next.threshold = 100;
    assert_eq!(
        Baseline::from(&next).compare(&previous),
        Comparison::Incompatible {
            reason: Reason::Profile,
            unverified: 2
        }
    );
    next.threshold = 80;
    next.revision = "other".into();
    assert_eq!(
        Baseline::from(&next).compare(&previous),
        Comparison::Incompatible {
            reason: Reason::Revision,
            unverified: 2
        }
    );
    let invalid = run(&file, "fn f(");
    assert_eq!(
        Baseline::from(&invalid).compare(&previous),
        Comparison::Incompatible {
            reason: Reason::Incomplete,
            unverified: 2
        }
    );
    fs::remove_file(file).unwrap();
    let moved = run(&d.path().join("renamed.rs"), "fn g(){}");
    assert_eq!(
        Baseline::from(&moved).compare(&previous),
        Comparison::Incompatible {
            reason: Reason::Scope,
            unverified: 2
        }
    );
}
