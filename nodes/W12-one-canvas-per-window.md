# W12 — one-canvas-per-window

| Track | Deps | Unlocks | Size |
|---|---|---|---|
| now | W02, W08, W10, A08 | S05, W13 | M |

**Owns:** `tests/damage.rs`
**Resolves:** #1

## Purpose

Issue #1's proposal 1, third in SPEC.md's order. Each window keeps two canvases at 1×: `canvas`, drawn into, and
`shown`, a full copy of the last frame sent, which `common::damage_rows` compares with `canvas` in bands of 8
rows to find what to send. After this node each window keeps one canvas. A frame sends the areas its draws touched
(the main window's visualizer and title on most frames, a whole window when it is redrawn), narrowed to what
changed, through protolith's `present_rect`. A redraw that changes nothing still sends nothing (SPEC.md's principle
2: only changed pixels are sent); issue #1 suggests a cheap per-band hash of the last frame for that, at 4 bytes per
8 rows, but the way is the node's choice. This saves one canvas per shown window: about 510 KB with all three
shown at normal size.

## Tests

New, in `tests/damage.rs` (for what a frame sends) and `tests/memory.rs` (W10's budget):
- what a frame sends, read through the app (a public record of the rectangles the last frame presented, if the
  tests need one): after a change of the clock's digits alone, after a frame where nothing changed, after a slider
  move, at normal and double size;
- the budget test's ceiling lowered.

`tests/xvfb.rs` stays as it is and passes: its `assert_on_screen` checks that every shown window's pixels on the
server equal the last frame and that the last frame equals a from-scratch render (AGENTS.md's tier 5).
`common::damage` and `damage_rows` keep their test (W02-AC-2) even if the app stops calling them.

## Changes

1. `src/app/mod.rs`: one canvas per window at 1×; `render` finds what to send without a full copy of the last
   frame, and `App::frame(p)` still gives what was last sent to a window.
2. `src/app/common.rs`: whatever helper finds the changed areas, if it lives there.
3. `tests/memory.rs`: the ceiling lowered.

## Gate

- **W12-AC-1** — Each window keeps one full-size canvas at normal size: the bytes the windows' canvases hold are one canvas per shown window less than before (with all three shown at the default playlist height, at least 4 × 275 × (116 + 116 + 232) = 510,400 bytes less). *Verify:* a test in `tests/memory.rs` passes: `PHONOLITE_REQUIRE_MPG123=1 PHONOLITE_REQUIRE_XVFB=1 cargo test --test memory`.
- **W12-AC-2** — When only the clock's digits change between two frames, the frame sends only rectangles inside the main window's time area (`layout::main::TIME_AREA`, 36,26 63×13), and nothing for the other windows. *Verify:* a test in `tests/damage.rs` passes: `PHONOLITE_REQUIRE_MPG123=1 PHONOLITE_REQUIRE_XVFB=1 cargo test --test damage`.
- **W12-AC-3** — A frame in which no window's pixels changed sends nothing, even when the visualizer and the title were redrawn. *Verify:* a test in `tests/damage.rs` passes: `PHONOLITE_REQUIRE_MPG123=1 PHONOLITE_REQUIRE_XVFB=1 cargo test --test damage`.
- **W12-AC-4** — AC-2 and AC-3 hold at double size too, the rectangles sent scaled by 2. *Verify:* a test in `tests/damage.rs` passes: `PHONOLITE_REQUIRE_MPG123=1 PHONOLITE_REQUIRE_XVFB=1 cargo test --test damage`.
- **W12-AC-5** — On Xvfb, through playback, a track change, a slider move and double size, every shown window's pixels on the server equal its last frame, and that frame equals a from-scratch render. *Verify:* `PHONOLITE_REQUIRE_MPG123=1 PHONOLITE_REQUIRE_XVFB=1 cargo test --test xvfb` passes (its tests unchanged).
- **W12-AC-6** — The budget test's ceiling (`tests/memory.rs`) is lower than before this node by at least the canvases that test's shown windows no longer keep, less 30,000 bytes of slack, and the test passes. *Verify:* `PHONOLITE_REQUIRE_MPG123=1 PHONOLITE_REQUIRE_XVFB=1 cargo test --test memory` passes, and the diff of `tests/memory.rs` shows the lowered ceiling.
- **W12-AC-7** — CPU is measured before and after over a fixed playback window (`/proc/<pid>/stat` ticks, AGENTS.md's non-negotiable 2), idle and playing with the spectrum on, three runs each, on the release build. *Verify:* recorded run (the figures, in the PR; a rise beyond the runs' spread is named and explained there).

## Risks

- This is the change most likely to leave stale pixels; AC-5's read-back is the proof, and it runs only on Xvfb.
- Without a full copy, a redraw that changes nothing is caught only by what the node keeps in its place; AC-3 holds
  it to principle 2.
- W08's Purpose and W02's Risks describe the two canvases and `damage_rows`; they are imported history, unchanged
  by this node.
