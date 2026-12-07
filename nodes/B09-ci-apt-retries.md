# B09 — ci-apt-retries

| Track | Deps | Unlocks | Size |
|---|---|---|---|
| now | B03 | none | S |

**Owns:** `tests/ci_workflow.rs`
**Resolves:** #15

## Purpose

CI's `gate` jobs install their packages with `sudo apt-get update && sudo apt-get install -y mpg123 xvfb x11-utils`
(B03), with no retries. On PR #13's push run one download from the Ubuntu mirror timed out, the `gate (stable)` job
failed and fail-fast cancelled `gate (1.75)`, though nothing in the PR caused it (issue #15; the pull-request run
at the same commit passed). After this node apt retries a failed download: every `apt-get` call in the workflows
carries `-o Acquire::Retries=3` (or more), and a test over the workflow files keeps it so.

## Tests

New, in `tests/ci_workflow.rs`, plain text over `.github/workflows/*.yml` (no YAML parser: one dependency):
- every `apt-get update` and `apt-get install` in them carries `-o Acquire::Retries=<n>` with n of 3 or more;
- the same check on a scratch text with an `apt-get install` lacking the option fails, naming the line.

## Changes

1. `.github/workflows/ci.yml`: the install step's `apt-get update` and `apt-get install` with
   `-o Acquire::Retries=3`.

## Gate

- **B09-AC-1** — Every `apt-get update` and `apt-get install` in `.github/workflows/*.yml` carries `-o Acquire::Retries=<n>` with n ≥ 3. *Verify:* a test in `tests/ci_workflow.rs` passes: `PHONOLITE_REQUIRE_MPG123=1 PHONOLITE_REQUIRE_XVFB=1 cargo test --test ci_workflow`.
- **B09-AC-2** — The check fails on a workflow text whose `apt-get install` (or `update`) lacks the option, naming the line, and passes on one where both carry it. *Verify:* a test in `tests/ci_workflow.rs` passes: `PHONOLITE_REQUIRE_MPG123=1 PHONOLITE_REQUIRE_XVFB=1 cargo test --test ci_workflow`.
- **B09-AC-3** — The workflow still runs: on the PR's head the `gate (stable)`, `gate (1.75)` and `i486` jobs pass, the install step's log showing the retry option. *Verify:* recorded run (the CI run, in the PR).

## Risks

- Retries cover a transient download failure, not a mirror that stays down; such a run still fails, as it should.
- The matrix's fail-fast still cancels the other Rust version's job when one fails; the issue asks only for
  retries, so this node leaves it.
