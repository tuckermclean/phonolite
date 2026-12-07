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
