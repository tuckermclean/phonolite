//! A09: the guard that keeps the forbidden keyword out of every Rust source but `src/oss.rs` scans every folder of the repository.
//!
//! This file is scanned by the guard itself: the keyword is built from parts, so no line names it.

use phonolite::oss::unsafe_guard;
use std::path::{Path, PathBuf};

/// A scratch folder, unique per test, removed on drop.
struct Scratch(PathBuf);

impl Scratch {
    fn new(test: &str) -> Scratch {
        let dir = std::env::temp_dir().join(format!("A09-{}-{test}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        Scratch(dir)
    }

    fn write(&self, rel: &str, text: &str) -> PathBuf {
        let p = self.0.join(rel);
        std::fs::create_dir_all(p.parent().unwrap()).unwrap();
        std::fs::write(&p, text).unwrap();
        p
    }
}

impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

/// A source file whose function holds a block of the forbidden kind.
fn offending() -> String {
    let kw = ["un", "safe"].concat();
    format!("fn f() {{\n    {kw} {{ }}\n}}\n")
}

fn clean() -> &'static str {
    "#![deny(unsafe_code)]\nfn f() {}\n"
}

#[test]
fn guard_scans_the_whole_repository() {
    // A09-AC-1
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let files = unsafe_guard(root).unwrap_or_else(|e| panic!("A09-AC-1: the guard fails on the repository: {e}"));
    let has = |rel: &str| files.iter().any(|f| f.ends_with(rel));
    assert!(has("examples/pulse-tone.rs"), "A09-AC-1: examples/ is scanned: {files:?}");
    assert!(has("mpeg/examples/bench.rs"), "A09-AC-1: mpeg/examples/ is scanned: {files:?}");
    for dir in ["src", "tests", "mpeg/src"] {
        assert!(files.iter().any(|f| f.starts_with(root.join(dir))), "A09-AC-1: {dir}/ is scanned");
    }
    assert!(has("tests/unsafe_guard.rs"), "A09-AC-1: this file is scanned");
    for f in &files {
        assert_eq!(f.extension().and_then(|x| x.to_str()), Some("rs"), "A09-AC-1: {}", f.display());
        let rel = f.strip_prefix(root).unwrap_or(f);
        let top = rel.components().next().unwrap().as_os_str().to_string_lossy().into_owned();
        assert!(top != "target" && !top.starts_with("target-"), "A09-AC-1: build output is scanned: {}", f.display());
    }
}

#[test]
fn guard_fails_on_an_example_and_passes_once_it_is_fixed() {
    // A09-AC-2
    let s = Scratch::new("example");
    s.write("src/lib.rs", clean());
    let bad = s.write("examples/demo.rs", &offending());
    let err = unsafe_guard(&s.0).expect_err("A09-AC-2: a block in examples/ must fail the guard");
    assert!(err.contains(bad.to_str().unwrap()) || err.contains("examples/demo.rs"), "A09-AC-2: the message names the file: {err}");

    s.write("examples/demo.rs", "#![deny(unsafe_code)]\n");
    let files = unsafe_guard(&s.0).unwrap_or_else(|e| panic!("A09-AC-2: the fixed tree passes: {e}"));
    assert!(files.iter().any(|f| f.ends_with("examples/demo.rs")), "A09-AC-2: the example is scanned: {files:?}");
}

#[test]
fn guard_fails_on_a_new_folder() {
    // A09-AC-3
    for rel in ["benches/b.rs", "tools/x/y.rs"] {
        let s = Scratch::new(&format!("folder-{}", rel.replace('/', "-")));
        s.write("src/lib.rs", clean());
        s.write(rel, &offending());
        let err = unsafe_guard(&s.0).expect_err("A09-AC-3: a block in a new folder must fail the guard");
        assert!(err.contains(rel), "A09-AC-3: the message names {rel}: {err}");
    }
}

#[test]
fn guard_skips_build_output() {
    // A09 Risks: generated sources of other crates under target*/ are not the repository's.
    let s = Scratch::new("target");
    s.write("src/lib.rs", clean());
    s.write("target/debug/build/x/out.rs", &offending());
    s.write("target-i486/release/build/y/out.rs", &offending());
    let files = unsafe_guard(&s.0).unwrap_or_else(|e| panic!("A09 Risks: build output is skipped: {e}"));
    assert!(files.iter().all(|f| !f.starts_with(s.0.join("target")) && !f.starts_with(s.0.join("target-i486"))), "{files:?}");
}

#[test]
fn guard_exempts_the_oss_module() {
    // A09 Change 1: src/oss.rs is the one file that holds the keyword.
    let s = Scratch::new("oss");
    s.write("src/oss.rs", &offending());
    unsafe_guard(&s.0).unwrap_or_else(|e| panic!("A09 Change 1: src/oss.rs is exempt: {e}"));
    s.write("src/other.rs", &offending());
    assert!(unsafe_guard(&s.0).is_err(), "A09 Change 1: only src/oss.rs is exempt");
}

#[test]
fn guard_catches_every_form_of_the_word() {
    // A09-AC-1 / A09-AC-3: any line naming the word fails, whatever the form; a line also naming unsafe_code passes.
    let kw = ["un", "safe"].concat();
    let forms = [
        ("fn", format!("{kw} fn f() {{}}\n")),
        ("impl", format!("{kw} impl Send for X {{}}\n")),
        ("comment", format!("// the {kw} word\n")),
        ("string", format!("const S: &str = \"{kw}\";\n")),
    ];
    for (name, text) in &forms {
        let s = Scratch::new(&format!("form-{name}"));
        s.write("src/lib.rs", clean());
        s.write("examples/e.rs", text);
        let err = unsafe_guard(&s.0).expect_err(&format!("A09-AC-1: the {name} form must fail the guard"));
        assert!(err.contains("examples/e.rs"), "A09-AC-1: the message names the file for the {name} form: {err}");
    }
    let s = Scratch::new("form-code");
    s.write("src/lib.rs", clean());
    s.write("examples/e.rs", &format!("#![allow(unsafe_code)] // {kw}\n"));
    unsafe_guard(&s.0).unwrap_or_else(|e| panic!("A09-AC-3: a line naming unsafe_code passes: {e}"));
}

#[test]
fn guard_scans_nested_folders_named_like_build_output() {
    // A09 Change 1: only the root's target*/ is build output; a nested one holds the repository's own sources.
    for rel in ["examples/target/main.rs", "examples/target-x/main.rs", "tools/target-x/y.rs"] {
        let s = Scratch::new(&format!("nested-{}", rel.replace('/', "-")));
        s.write("src/lib.rs", clean());
        s.write(rel, &offending());
        let err = unsafe_guard(&s.0).expect_err(&format!("A09 Change 1: a nested {rel} must be scanned"));
        assert!(err.contains(rel), "A09 Change 1: the message names {rel}: {err}");
    }
}

#[test]
fn guard_exempts_only_the_root_src_oss_file() {
    // A09-AC-1: "outside src/oss.rs" means the one file at the root, not any file of that name.
    for rel in ["mpeg/src/oss.rs", "tools/oss.rs"] {
        let s = Scratch::new(&format!("oss-name-{}", rel.replace('/', "-")));
        s.write("src/lib.rs", clean());
        s.write("src/oss.rs", &offending());
        s.write(rel, &offending());
        let err = unsafe_guard(&s.0).expect_err(&format!("A09-AC-1: {rel} is not exempt"));
        assert!(err.contains(rel), "A09-AC-1: the message names {rel}: {err}");
    }
}

#[test]
fn guard_scans_hidden_folders_other_than_git() {
    // A09-AC-1: every .rs file outside build output is scanned, a hidden folder's too.
    let s = Scratch::new("hidden");
    s.write("src/lib.rs", clean());
    s.write(".git/x/y.rs", &offending());
    unsafe_guard(&s.0).unwrap_or_else(|e| panic!("A09-AC-1: .git is skipped: {e}"));
    s.write(".github/x/y.rs", &offending());
    let err = unsafe_guard(&s.0).expect_err("A09-AC-1: a block in a hidden folder must fail the guard");
    assert!(err.contains(".github/x/y.rs"), "A09-AC-1: the message names the file: {err}");
}
