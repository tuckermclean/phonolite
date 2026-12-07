# B03 — ci-workflow

| Track | Deps | Unlocks | Size |
|---|---|---|---|
| done | B01, B02 | B09 | S |

**Owns:** `.github/`

## Purpose

Imported from the code. `.github/workflows/ci.yml`, the workflow `CI`, run on every push and every pull request.

- **`gate`**, on `ubuntu-latest` for Rust `stable` and `1.75` (a matrix), with `PHONOLITE_REQUIRE_MPG123=1` and
  `PHONOLITE_REQUIRE_XVFB=1` set: it checks out the repository and protolith side by side (`phonolite/` and
  `protolith/`, since protolith is the path dependency `../protolith`), installs `mpg123`, `xvfb` and `x11-utils`,
  installs the toolchain with `rustfmt` and `clippy`, and runs in one step `cargo fmt --all --check`,
  `RUSTFLAGS="-D warnings" cargo clippy --workspace --all-targets`,
  `RUSTDOCFLAGS="-D warnings" cargo doc --workspace --no-deps`, `cargo test --workspace` (the graph's gate) and
  a stress loop of ten `cargo test -q --workspace -- --test-threads=16` runs that stops at the first failure.
- **`i486`**, on `ubuntu-latest` inside the monolith-builder image (pinned by digest): the same two checkouts, then
  `INSIDE_BUILDER=1 STRIP=true sh tools/build-i486.sh` (B02, with its size budget), and the binary uploaded as
  the artifact `phonolite-i486`.

AGENTS.md's CI evidence for a node is these jobs' results on the node's PR.

## Tests

None. The workflow runs only on the forge.

## Changes

none: imported

## Gate

- **B03-AC-1** — The `gate` job runs on push and pull request for Rust `stable` and `1.75`, with `PHONOLITE_REQUIRE_MPG123=1` and `PHONOLITE_REQUIRE_XVFB=1`, protolith checked out beside the repository, and `mpg123`, `xvfb` and `x11-utils` installed; its run step is `cargo fmt --all --check`, clippy with `-D warnings` on the workspace's targets, `cargo doc --workspace --no-deps` with `-D warnings`, `cargo test --workspace`, and ten stress runs with `--test-threads=16`. *Verify:* `PHONOLITE_REQUIRE_MPG123=1 PHONOLITE_REQUIRE_XVFB=1 cargo test --test ci_workflow -- b03_ac1_` passes (pinned by B09: the workflow's text; the jobs themselves run only on the forge).
- **B03-AC-2** — The `i486` job runs `INSIDE_BUILDER=1 STRIP=true sh tools/build-i486.sh` in the monolith-builder image pinned by the same digest as `tools/build-i486.sh`, with protolith beside the repository, and uploads the binary as `phonolite-i486`. *Verify:* `PHONOLITE_REQUIRE_MPG123=1 PHONOLITE_REQUIRE_XVFB=1 cargo test --test ci_workflow -- b03_ac2_` passes (pinned by B09: the workflow's text; the job itself runs only on the forge).

## Risks

- protolith is checked out at its default branch, unpinned: a protolith change can turn CI red with no change here.
- The package install has no retries: one timed-out download fails the job, and the matrix's default fail-fast
  then cancels the other Rust version's job (issue #15 asks for retries).
- The run step is one shell block: a failing `cargo fmt` hides whether clippy, doc and the tests pass. Its
  commands run under the runner's default `bash -e`, so the first failure ends the step.
- The workflow lists the builder image's digest a second time (also in B02's and B06's scripts); they must move
  together.
- The actions are pinned by major version (`actions/checkout@v4`, `actions/upload-artifact@v4`) and
  `dtolnay/rust-toolchain@master` by branch, not by commit.
- The stress loop differs from AGENTS.md's copy of the gate: CI's ends a failing run with `|| exit 1`, AGENTS.md's
  with `|| break`, so locally a failing stress run stops the loop without failing the gate's shell.
