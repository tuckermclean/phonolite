//! B09 pins of B03-AC-1 and B03-AC-2: the `gate` and `i486` jobs of the CI workflow, read as plain text.

use std::path::Path;

fn read(rel: &str) -> String {
    std::fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join(rel)).unwrap()
}

/// The trimmed lines of the block that starts at the line `head` and runs to the next line indented no deeper.
fn block(text: &str, head: &str) -> Vec<String> {
    let indent = |l: &str| l.len() - l.trim_start().len();
    let mut lines = text.lines();
    let start = lines.by_ref().find(|l| l.trim_end() == head);
    let start = start.unwrap_or_else(|| panic!("no line `{head}`"));
    let depth = indent(start);
    let mut out = Vec::new();
    for l in lines {
        if !l.trim().is_empty() && !l.trim_start().starts_with('#') && indent(l) <= depth {
            break;
        }
        out.push(l.trim().to_string());
    }
    out
}

fn has(lines: &[String], want: &str) -> bool {
    lines.iter().any(|l| l == want)
}

fn has_pair(lines: &[String], first: &str, second: &str) -> bool {
    lines.windows(2).any(|w| w[0] == first && w[1] == second)
}

fn checks_out_beside(job: &[String]) -> bool {
    has(job, "path: phonolite") && has_pair(job, "repository: tuckermclean/protolith", "path: protolith")
}

#[test]
fn b03_ac1_gate_runs_on_push_and_pull_request() {
    let on = block(&read(".github/workflows/ci.yml"), "on:");
    assert!(has(&on, "push:"), "B03-AC-1: no push trigger");
    assert!(has(&on, "pull_request:"), "B03-AC-1: no pull_request trigger");
}

#[test]
fn b03_ac1_gate_matrix_is_stable_and_msrv() {
    let gate = block(&read(".github/workflows/ci.yml"), "  gate:");
    assert!(has(&gate, "rust: [stable, \"1.75\"]"), "B03-AC-1: matrix is not stable and 1.75");
}

#[test]
fn b03_ac1_gate_requires_mpg123_and_xvfb() {
    let gate = block(&read(".github/workflows/ci.yml"), "  gate:");
    assert!(has(&gate, "PHONOLITE_REQUIRE_MPG123: 1"), "B03-AC-1: mpg123");
    assert!(has(&gate, "PHONOLITE_REQUIRE_XVFB: 1"), "B03-AC-1: xvfb");
}

#[test]
fn b03_ac1_gate_checks_out_protolith_beside_the_repository() {
    let gate = block(&read(".github/workflows/ci.yml"), "  gate:");
    assert!(checks_out_beside(&gate), "B03-AC-1: protolith not beside");
}

#[test]
fn b03_ac1_gate_installs_mpg123_xvfb_and_x11_utils() {
    let gate = block(&read(".github/workflows/ci.yml"), "  gate:");
    let ok = gate.iter().any(|l| l.contains("apt-get install") && ["mpg123", "xvfb", "x11-utils"].iter().all(|p| l.split_whitespace().any(|w| w == *p)));
    assert!(ok, "B03-AC-1: no apt-get install of mpg123 xvfb x11-utils");
}

#[test]
fn b03_ac1_gate_run_step_has_the_checks_and_stress_runs() {
    let gate = block(&read(".github/workflows/ci.yml"), "  gate:");
    for cmd in [
        "cargo fmt --all --check",
        "RUSTFLAGS=\"-D warnings\" cargo clippy --workspace --all-targets",
        "RUSTDOCFLAGS=\"-D warnings\" cargo doc --workspace --no-deps",
        "cargo test --workspace",
        "for i in $(seq 1 10); do cargo test -q --workspace -- --test-threads=16 || exit 1; done",
    ] {
        assert!(has(&gate, cmd), "B03-AC-1: run step lacks `{cmd}`");
    }
}

#[test]
fn b03_ac2_i486_runs_the_build_script() {
    let job = block(&read(".github/workflows/ci.yml"), "  i486:");
    assert!(has(&job, "run: INSIDE_BUILDER=1 STRIP=true sh tools/build-i486.sh"), "B03-AC-2: build command");
}

#[test]
fn b03_ac2_i486_image_is_the_digest_of_the_build_script() {
    let script = read("tools/build-i486.sh");
    let image = script.lines().find_map(|l| l.strip_prefix("IMAGE=")).expect("IMAGE= in tools/build-i486.sh");
    let job = block(&read(".github/workflows/ci.yml"), "  i486:");
    assert!(image.contains("@sha256:"), "B03-AC-2: script image has no digest");
    assert!(has(&job, &format!("image: {image}")), "B03-AC-2: container image is not `{image}`");
}

#[test]
fn b03_ac2_i486_checks_out_protolith_beside_the_repository() {
    let job = block(&read(".github/workflows/ci.yml"), "  i486:");
    assert!(checks_out_beside(&job), "B03-AC-2: protolith not beside");
}

#[test]
fn b03_ac2_i486_uploads_the_binary_as_phonolite_i486() {
    let job = block(&read(".github/workflows/ci.yml"), "  i486:");
    assert!(
        has_pair(&job, "- uses: actions/upload-artifact@v4", "with:") && has(&job, "name: phonolite-i486"),
        "B03-AC-2: no upload-artifact named phonolite-i486"
    );
}

#[test]
fn b03_ac1_gate_toolchain_is_the_matrix_rust() {
    let job = block(&read(".github/workflows/ci.yml"), "  gate:");
    assert!(
        has_pair(&job, "- uses: dtolnay/rust-toolchain@master", "with:") && has_pair(&job, "with:", "toolchain: ${{ matrix.rust }}"),
        "B03-AC-1: the gate does not install the matrix's rust toolchain"
    );
}

#[test]
fn b03_ac2_i486_uploads_the_built_binary() {
    let job = block(&read(".github/workflows/ci.yml"), "  i486:");
    assert!(
        has_pair(&job, "name: phonolite-i486", "path: phonolite/target-i486/i486-monolith-linux-musl/release/phonolite"),
        "B03-AC-2: the upload does not carry the built binary"
    );
}
// ---- B09: every apt-get update and install of a workflow retries a failed download ----

/// The retry count `n` of an `-o Acquire::Retries=<n>` (or `-oAcquire::Retries=<n>`) option among the words of a call.
fn retries_of(words: &[&str]) -> Option<u32> {
    const KEY: &str = "Acquire::Retries=";
    words.iter().enumerate().find_map(|(i, w)| {
        let value = if *w == "-o" { words.get(i + 1)?.strip_prefix(KEY) } else { w.strip_prefix("-o")?.strip_prefix(KEY) };
        value?.parse().ok()
    })
}

/// Every `apt-get update` and `apt-get install` call of a workflow text that lacks `-o Acquire::Retries=<n>` with n >= 3,
/// as a message naming its 1-based line number and the line. The second element counts the calls found.
fn apt_retry_scan(text: &str) -> (Vec<String>, usize) {
    let mut problems = Vec::new();
    let mut calls = 0;
    for (i, line) in text.lines().enumerate() {
        if line.trim_start().starts_with('#') {
            continue;
        }
        for call in line.replace("&&", ";").replace("||", ";").split(';') {
            let words: Vec<&str> = call.split_whitespace().collect();
            let Some(at) = words.iter().position(|w| *w == "apt-get") else { continue };
            let Some(verb) = words[at + 1..].iter().find(|w| **w == "update" || **w == "install") else { continue };
            calls += 1;
            if !retries_of(&words).is_some_and(|n| n >= 3) {
                problems.push(format!("line {}: `apt-get {verb}` lacks `-o Acquire::Retries=<n>` with n >= 3: {}", i + 1, line.trim()));
            }
        }
    }
    (problems, calls)
}

fn apt_retry_problems(text: &str) -> Vec<String> {
    apt_retry_scan(text).0
}

#[test]
fn b09_ac1_every_workflow_apt_get_call_retries() {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join(".github/workflows");
    let mut problems = Vec::new();
    let mut calls = 0;
    for entry in std::fs::read_dir(dir).unwrap() {
        let path = entry.unwrap().path();
        if path.extension().and_then(|e| e.to_str()) != Some("yml") {
            continue;
        }
        let (found, n) = apt_retry_scan(&std::fs::read_to_string(&path).unwrap());
        calls += n;
        let name = path.file_name().unwrap().to_string_lossy().into_owned();
        problems.extend(found.into_iter().map(|p| format!("{name}: {p}")));
    }
    assert!(calls > 0, "B09-AC-1: no apt-get update or install found in .github/workflows/*.yml");
    assert!(problems.is_empty(), "B09-AC-1: apt-get calls without the retry option:\n{}", problems.join("\n"));
}

#[test]
fn b09_ac2_install_without_the_option_is_named() {
    let text = "steps:\n  - run: sudo apt-get update -o Acquire::Retries=3\n  - run: sudo apt-get install -y mpg123\n";
    let p = apt_retry_problems(text);
    assert_eq!(p.len(), 1, "B09-AC-2: {p:?}");
    assert!(p[0].contains("line 3") && p[0].contains("apt-get install -y mpg123"), "B09-AC-2: {p:?}");
}

#[test]
fn b09_ac2_update_without_the_option_is_named() {
    let text = "steps:\n  - run: sudo apt-get update\n  - run: sudo apt-get -o Acquire::Retries=3 install -y mpg123\n";
    let p = apt_retry_problems(text);
    assert_eq!(p.len(), 1, "B09-AC-2: {p:?}");
    assert!(p[0].contains("line 2") && p[0].contains("sudo apt-get update"), "B09-AC-2: {p:?}");
}

#[test]
fn b09_ac2_both_with_the_option_pass() {
    let text = "  - run: sudo apt-get update -o Acquire::Retries=3\n  - run: sudo apt-get install -y -o Acquire::Retries=3 xvfb\n";
    assert_eq!(apt_retry_scan(text), (Vec::new(), 2), "B09-AC-2");
    let one_line = "  - run: sudo apt-get -o Acquire::Retries=5 update && sudo apt-get -o Acquire::Retries=3 install -y xvfb\n";
    assert_eq!(apt_retry_scan(one_line), (Vec::new(), 2), "B09-AC-2");
}

#[test]
fn b09_ac2_fewer_than_three_retries_is_a_problem() {
    let p = apt_retry_problems("  - run: sudo apt-get install -y -o Acquire::Retries=2 xvfb\n");
    assert_eq!(p.len(), 1, "B09-AC-2: {p:?}");
    assert!(p[0].contains("line 1"), "B09-AC-2: {p:?}");
}

#[test]
fn b09_ac2_one_line_update_and_install_with_one_option_is_a_problem() {
    let text = "  - run: sudo apt-get -o Acquire::Retries=3 update && sudo apt-get install -y xvfb\n";
    let p = apt_retry_problems(text);
    assert_eq!(p.len(), 1, "B09-AC-2: {p:?}");
    assert!(p[0].contains("apt-get install") && p[0].contains("line 1"), "B09-AC-2: {p:?}");
    let text = "  - run: sudo apt-get update && sudo apt-get -o Acquire::Retries=3 install -y xvfb\n";
    let p = apt_retry_problems(text);
    assert_eq!(p.len(), 1, "B09-AC-2: {p:?}");
    assert!(p[0].contains("apt-get update"), "B09-AC-2: {p:?}");
}
