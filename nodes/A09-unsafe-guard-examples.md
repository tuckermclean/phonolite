# A09 — unsafe-guard-examples

| Track | Deps | Unlocks | Size |
|---|---|---|---|
| now | A04 | none | S |

**Owns:** `tests/unsafe_guard.rs`, `tests/oss_pins.rs` (the pins of A04-AC-6's device-free parts)
**Resolves:** #10

## Purpose

AGENTS.md allows `unsafe` only in `src/oss.rs`, and a test holds every other file to it: A04's
`oss::tests::no_unsafe_anywhere_else` (A04-AC-5) scans the `.rs` files under `src/`, `tests/` and `mpeg/src/`.
It does not scan `examples/` (A05's `pulse-tone`) or `mpeg/examples/` (D01's bench), so an example could use
`unsafe` with every test still passing. Neither does today. After this node the guard scans every folder of Rust
sources the repository ships, those two included, under the same rule (a line that names `unsafe` must name
`unsafe_code`), and a test shows the guard failing on a scratch example that breaks the rule.

## Tests

New, in `tests/unsafe_guard.rs`:
- the guard run on the repository: no `.rs` file outside `src/oss.rs` breaks the rule, `examples/` and
  `mpeg/examples/` among those scanned;
- the guard run on a scratch tree (a temporary folder) holding an `examples/` file with an `unsafe` block: it
  fails, naming the file; with only a `#![deny(unsafe_code)]` line it passes.

A04's inline guard stays as it is and passes; extending its walk is allowed, weakening it is not.

## Changes

1. `src/oss.rs`: the guard's walk covers every folder of Rust sources in the repository except build output
   (`target*/`), and its check can be run on a given folder so a test can run it on a scratch tree.

## Gate

- **A09-AC-1** — The guard scans `examples/` and `mpeg/examples/` as well as `src/`, `tests/` and `mpeg/src/`: every `.rs` file in the repository outside build output, and it finds no line naming `unsafe` without `unsafe_code` outside `src/oss.rs`. *Verify:* a test in `tests/unsafe_guard.rs` passes: `PHONOLITE_REQUIRE_MPG123=1 PHONOLITE_REQUIRE_XVFB=1 cargo test --test unsafe_guard`.
- **A09-AC-2** — On a scratch tree whose `examples/` holds a file with an `unsafe { }` block, the guard fails and names that file; on the same tree with that line replaced by `#![deny(unsafe_code)]` it passes. *Verify:* a test in `tests/unsafe_guard.rs` passes: `PHONOLITE_REQUIRE_MPG123=1 PHONOLITE_REQUIRE_XVFB=1 cargo test --test unsafe_guard`.
- **A09-AC-3** — A `.rs` file in a new folder (not one of the five above) that uses `unsafe` also fails the guard on a scratch tree. *Verify:* a test in `tests/unsafe_guard.rs` passes: `PHONOLITE_REQUIRE_MPG123=1 PHONOLITE_REQUIRE_XVFB=1 cargo test --test unsafe_guard`.
- **A09-AC-4** — A04's guard still passes, unweakened. *Verify:* `PHONOLITE_REQUIRE_MPG123=1 PHONOLITE_REQUIRE_XVFB=1 cargo test -p phonolite --lib -- --exact oss::tests::no_unsafe_anywhere_else` passes.

## Risks

- A scan of the whole tree must skip build output (`target/`, `target-i486/`), which holds generated `.rs` files
  from other crates; a scan that reads them could fail on code that is not the repository's.
- The rule matches the word, so a comment or string naming `unsafe` fails it unless the line names
  `unsafe_code`, as today.
- `tests/unsafe_guard.rs` is itself scanned: the scratch file's `unsafe` must be written so that no line of the
  test file names the word without naming `unsafe_code` (built from parts, say), or the guard fails on its own test.
