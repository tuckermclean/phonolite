# W11 — closed-window-canvases

| Track | Deps | Unlocks | Size |
|---|---|---|---|
| now | W08, W10 | A08 | S |

**Owns:** none of its own; it changes W08's `src/app/mod.rs` and `tests/xvfb.rs` and W10's `tests/memory.rs`.
**Resolves:** #1

## Purpose

Issue #1's proposal 3, the first cut after the budget test in SPEC.md's order. Today `relayout` gives every
window, shown or not, a `canvas` and a `shown` copy at its size (and a `scaled` one at double size), so a closed
equalizer window still holds 2 × 275 × 116 × 4 = 255,200 bytes, and a closed playlist window twice its own size.
After this node a closed window holds no canvas: the equalizer and playlist windows allocate theirs when they are
shown and free them when they are closed. The main window is always shown.

## Tests

New, in `tests/memory.rs` (under W10's shared lock) and, for what is read back from the server, in
`tests/xvfb.rs`, which stays as it is apart from added tests:
- with the equalizer closed, then the playlist closed, the bytes the windows' canvases hold, read through the app;
- showing, closing and showing a window again: what it holds at each step, and that it is drawn whole when shown;
- the budget test with the equalizer window closed, at the lowered ceiling.

## Changes

1. `src/app/mod.rs`: `relayout` and showing or hiding a window allocate canvases only for shown windows and drop
   a closed window's (all of them: `canvas`, `shown`, `scaled`); a window shown again is drawn whole. A public
   read of the bytes the windows' canvases hold, if the tests need one.
2. `tests/memory.rs`: the ceiling lowered by what the closed equalizer no longer holds.

## Gate

- **W11-AC-1** — With the equalizer window closed, the app holds no canvas for it, at normal size and at double size: the bytes its windows' canvases hold are at least 255,200 less than with the equalizer shown, everything else equal. *Verify:* a test in `tests/memory.rs` passes: `PHONOLITE_REQUIRE_MPG123=1 PHONOLITE_REQUIRE_XVFB=1 cargo test --test memory`.
- **W11-AC-2** — With the playlist window closed, the app holds no canvas for it: the bytes its windows' canvases hold are at least 2 × 275 × (its height) × 4 less than with it shown. *Verify:* a test in `tests/memory.rs` passes: `PHONOLITE_REQUIRE_MPG123=1 PHONOLITE_REQUIRE_XVFB=1 cargo test --test memory`.
- **W11-AC-3** — Closing a shown equalizer or playlist window frees its canvases (the bytes held drop back to the closed figure of AC-1 or AC-2), and showing it again allocates them and draws it whole: its pixels on the server equal its last frame, and that frame equals a from-scratch render. *Verify:* a test in `tests/xvfb.rs` passes: `PHONOLITE_REQUIRE_MPG123=1 PHONOLITE_REQUIRE_XVFB=1 cargo test --test xvfb`.
- **W11-AC-4** — The budget test of W10 runs with the equalizer window closed, and its ceiling is lower than W10's by at least 200,000 bytes (the closed window's 255,200, less the allocator's slack); the test passes. *Verify:* `PHONOLITE_REQUIRE_MPG123=1 PHONOLITE_REQUIRE_XVFB=1 cargo test --test memory` passes, and the diff of `tests/memory.rs` shows the lowered ceiling.
- **W11-AC-5** — The end-to-end tests still pass, hiding and showing included (W08-AC-4's `hiding_windows_unmaps_them`). *Verify:* `PHONOLITE_REQUIRE_MPG123=1 PHONOLITE_REQUIRE_XVFB=1 cargo test --test xvfb` passes.
- **W11-AC-6** — `tools/check-windows.sh` passes after the change, since it changes how windows are shown (SPEC.md's principle 7). *Verify:* recorded run (its output, in the PR, or why it could not run).

## Risks

- A window shown again must be drawn whole on its first frame; a stale or empty canvas would show only on a real
  server, which AC-3's read-back catches.
- The bytes held are the app's own account; `RssAnon` may not fall when a canvas is freed (the allocator may keep
  the pages), so AC-1 to AC-3 read the app's account and only AC-4 reads `RssAnon`.
- W08-AC-10 says a frame that does not redraw a window sends nothing for it; this node keeps that.
