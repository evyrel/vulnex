use quality::{Profile, Snapshot};
use std::{fs, sync::atomic::AtomicBool};

#[test]
fn mixed_inventory_and_boundaries() {
    let dir = tempfile::tempdir().unwrap();
    let stop = AtomicBool::new(false);
    for (extension, header) in [
        ("rs", "fn main(){"),
        ("go", "package p\nfunc main(){"),
        ("cpp", "void demo(){"),
        ("c", "void demo(){"),
    ] {
        for lines in [10, 11] {
            let body = format!("{header}{}{}", "\n".repeat(lines - 1), "}");
            fs::write(dir.path().join(format!("測試{lines}.{extension}")), body).unwrap();
        }
    }
    fs::write(dir.path().join("notes.txt"), "fn f(){}").unwrap();
    let snap = Snapshot::load(dir.path(), &stop).unwrap();
    let r = snap.run(10, &stop, |_| {}).unwrap();
    assert_eq!(r.files, 8);
    assert_eq!(r.parsed, 8);
    assert_eq!(r.ignored_files, 1);
    assert_eq!(r.inventory, r.parsed_languages);
    assert_eq!(r.inventory.len(), 4);
    assert_eq!(r.findings.len(), 4);
    assert!(r
        .findings
        .iter()
        .all(|f| f.measured == 11 && f.evidence.is_some()));
    let security = snap
        .review(
            10,
            Profile {
                security: true,
                quality: false,
                ..Default::default()
            },
            &stop,
            |_| {},
        )
        .unwrap();
    assert!(security.reasons.contains("unsupported_profile"));
    assert!(security.findings.is_empty());
}
#[test]
fn exhaustive_returns_and_fallthrough() {
    let dir = tempfile::tempdir().unwrap();
    let stop = AtomicBool::new(false);
    for (ext, prefix, test, suffix) in [
        ("rs", "fn f(x:bool){", "if x", "work();}"),
        (
            "go",
            "package example\nfunc f(x bool){",
            "if x",
            "work()\n}",
        ),
        ("c", "void f(int x){", "if(x)", "work();}"),
        ("cpp", "void f(bool x){", "if(x)", "work();}"),
    ] {
        for (name, alternative) in [
            ("both", "else {return;}"),
            ("one", ""),
            ("join", "else {work();}"),
        ] {
            let body = format!("{prefix}\n{test} {{return;}} {alternative}\n{suffix}");
            fs::write(dir.path().join(format!("{name}.{ext}")), body).unwrap();
        }
    }
    let r = Snapshot::load(dir.path(), &stop)
        .unwrap()
        .run(80, &stop, |_| {})
        .unwrap();
    assert_eq!(r.parsed, 12);
    assert_eq!(r.findings.len(), 4, "{:?}", r.findings);
    for ext in [".rs", ".go", ".c", ".cpp"] {
        assert_eq!(
            r.findings
                .iter()
                .filter(|f| f.file.ends_with(ext) && f.rule == "FLOW-AFTER-RETURN@1")
                .count(),
            1
        );
    }
}
#[test]
fn malformed_files_are_excluded() {
    let dir = tempfile::tempdir().unwrap();
    let stop = AtomicBool::new(false);
    for ext in ["rs", "c", "cpp", "go"] {
        fs::write(dir.path().join(format!("invalid.{ext}")), "{{{(").unwrap();
    }
    let r = Snapshot::load(dir.path(), &stop)
        .unwrap()
        .run(80, &stop, |_| {})
        .unwrap();
    assert_eq!(r.invalid, 4);
    assert!(r.findings.is_empty());
    assert!(r.reasons.contains("syntax"));
}
