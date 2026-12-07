# W13 — double-size-at-present

| Track | Deps | Unlocks | Size |
|---|---|---|---|
| later | W08, W12 | none | M |

**Owns:** none of its own; it changes W08's `src/app/mod.rs` and `tests/xvfb.rs` and W10's `tests/memory.rs`.
**Resolves:** #1

## Purpose

Issue #1's proposal 5, last in SPEC.md's order. At double size (Ctrl+D) each shown window keeps a `scaled` canvas at
2×, four times its 1× canvas: about 2 MB more with all three windows shown. After this node no window keeps a 2×
canvas: what a frame sends is scaled band by band as it is sent, through a scratch buffer no bigger than a band of
the widest window at 2×. Issue #1 calls this worth it only if double size matters on a 486; SPEC.md plans it last.

## Tests

New, in `tests/memory.rs` (under W10's lock) and `tests/xvfb.rs` (added tests only):
- the bytes the windows' canvases and the scaling scratch hold at double size, against normal size;
- on Xvfb at double size: each shown window's pixels on the server equal its last frame scaled 2× pixel by pixel,
  after playback and a redraw of every window.

## Changes

1. `src/app/mod.rs`: no `scaled` canvas; `render` scales each rectangle it sends into a band-sized scratch buffer
   and presents that.
2. `tests/memory.rs`: a double-size budget.

## Gate

- **W13-AC-1** — At double size the bytes the windows' canvases and any scaling scratch hold are at most the normal-size figure plus 4 × (2 × 275) × 16 = 35,200 bytes (one 16-row band of a 2× window) plus 4,096 bytes of slack. *Verify:* a test in `tests/memory.rs` passes: `PHONOLITE_REQUIRE_MPG123=1 PHONOLITE_REQUIRE_XVFB=1 cargo test --test memory`.
- **W13-AC-2** — On Xvfb at double size, after playback, a track change and a slider move, every shown window's pixels on the server equal its last frame scaled 2× pixel by pixel, and that frame equals a from-scratch render. *Verify:* `PHONOLITE_REQUIRE_MPG123=1 PHONOLITE_REQUIRE_XVFB=1 cargo test --test xvfb` passes (its tests unchanged, and a new one for a double-size session with all three windows shown).
- **W13-AC-3** — Switching double size off and on again redraws every shown window whole at the new size, as before. *Verify:* a test in `tests/xvfb.rs` passes: `PHONOLITE_REQUIRE_MPG123=1 PHONOLITE_REQUIRE_XVFB=1 cargo test --test xvfb`.
- **W13-AC-4** — CPU at double size is measured before and after over a fixed playback window (`/proc/<pid>/stat` ticks), three runs each, on the release build. *Verify:* recorded run (the figures, in the PR; a rise beyond the runs' spread is named and explained there).

## Risks

- Scaling per frame moves work from the 2× copy kept between frames to every send; AC-4 measures it. On a 486 the
  trade may not pay, which is why it is last.
- A band scratch shared by the windows must not carry pixels from one window to another; AC-2's read-back checks it.
