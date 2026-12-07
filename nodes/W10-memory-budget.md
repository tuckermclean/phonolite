# W10 — memory-budget

| Track | Deps | Unlocks | Size |
|---|---|---|---|
| now | W08 | A08, W11, W12 | M |

**Owns:** `tests/memory.rs`
**Resolves:** #1

## Purpose

Issue #1 measured where phonolite's idle memory goes (about 2.6 MB of its own on a desktop build, 3.0 MB resident on
The Monolith's i486 build) and proposed six ways to cut it. SPEC.md puts its memory budget test first: a test that
starts the app idle on Xvfb, measures the process's own memory and fails above a ceiling, the same idea as the
binary-size budget in `tools/build-i486.sh`. The ceiling starts at today's figure; each later memory node of issue
#1 (W11, A08, W12, W13, S05) lowers it by what it saved, so a regression cannot slip back in.

The measure is the process's anonymous resident memory (`RssAnon` in `/proc/self/status`, Linux only), read
after the app has started and drawn its first frames. A counting global allocator is not an option here: it needs
`unsafe impl GlobalAlloc`, and `unsafe` lives only in `src/oss.rs` (SPEC.md's principle 1).

## Tests

New, in `tests/memory.rs`, a test binary of its own, so no other test's allocations share its process:
- the idle budget: the app started on Xvfb as `tests/xvfb.rs` starts it (no saved settings, the built-in skin,
  no files), stepped until its windows are drawn, then `RssAnon` read and compared with the ceiling, a constant in
  the file with a comment giving the figure measured and the date;
- the same skip rule as `tests/xvfb.rs`: without Xvfb the test returns early, unless `PHONOLITE_REQUIRE_XVFB` is
  set, when it fails.

Later nodes add their measurements to this file; its tests take one shared lock, so two never measure at once.

## Changes

1. `tests/memory.rs`: the budget test and the helper that reads `RssAnon` (the tester writes both; no library
   code changes unless the test needs a public way to start the app that `tests/xvfb.rs` does not already use).

## Gate

- **W10-AC-1** — With Xvfb present, a test in `tests/memory.rs` starts the app idle with no saved settings, steps it until every shown window has been presented, reads `RssAnon` from `/proc/self/status` and fails when it is above the ceiling stated in the file. *Verify:* `PHONOLITE_REQUIRE_MPG123=1 PHONOLITE_REQUIRE_XVFB=1 cargo test --test memory` passes.
- **W10-AC-2** — The ceiling is the figure measured at the node's base commit plus a margin smaller than one main-window canvas (275 × 116 × 4 = 127,600 bytes); the PR records the figures of five runs and the margin. *Verify:* recorded run (the five measurements, in the PR).
- **W10-AC-3** — The budget catches one canvas more: a scratch change that allocates and draws one more 275 × 116 canvas when the app starts makes the test fail, and reverting it makes it pass. *Verify:* recorded run (the scratch diff and both test outputs, in the PR; the scratch change is not committed).
- **W10-AC-4** — Without Xvfb the test is skipped (it passes with a note) unless `PHONOLITE_REQUIRE_XVFB` is set, in which case it fails naming Xvfb. *Verify:* recorded run (on a machine or container without Xvfb, the test run once without and once with `PHONOLITE_REQUIRE_XVFB=1`, in the PR).
- **W10-AC-5** — The budget holds in CI: the `gate (stable)` and `gate (1.75)` jobs pass on the PR's head, the stress loop's ten runs included. *Verify:* recorded run (the CI run's jobs, in the PR).

## Risks

- `RssAnon` counts pages touched, not bytes allocated: freed memory that the allocator keeps is still counted, and
  the debug test build differs from the release build issue #1 measured. The ceiling is a regression guard for this
  build on this test, not The Monolith's figure; S05 records that one.
- CI's machines may measure a little differently from a session's; AC-2's five runs and AC-5's stress loop show
  the spread. If CI's figure is above a session's, the ceiling follows CI's, still within AC-2's margin.
- Issue #1 says the equalizer window is closed by default; `Config::default()` shows it (`show_eq: true`). The
  test states which windows it shows rather than relying on either.
