# S05 — indexed-skin-sheets

| Track | Deps | Unlocks | Size |
|---|---|---|---|
| later | S03, S04, W12 | none | M |

**Owns:** none of its own; it changes S03's `src/skin/builtin.rs`, S04's `src/skin/mod.rs` and W10's
`tests/memory.rs`.
**Resolves:** #1

## Purpose

Issue #1's proposals 2 and 6, which SPEC.md says wait for protolith's issue #1: part B (indexed images, one byte per
pixel with a palette) and part A (the X upload fix, about 130 KB steady on a 16-bit display at no cost here).

**It waits for protolith.** It starts only once both parts are on protolith's main branch (what CI checks out
beside this repository). A session that finds either missing asks the owner instead of starting.

Classic skin BMPs are 8-bit, but protolith's BMP decoder expands them to 4 bytes per pixel; the built-in skin's
sheets, drawn in code, take 1,088,560 bytes at 4 bytes per pixel. After this node the skin's sheets are protolith's
indexed images: a loaded skin's 8-bit sheets are decoded indexed, and the built-in skin draws its sheets (few
colours) into indexed images. phonolite gets no image format of its own; images are protolith's job. The panes'
blits are meant to stay as they are; if they must change, the panes' nodes join `deps` by a spec change first.

With part A on protolith's main too, the node records the idle figure issue #1 aims at: The Monolith build at about
1.5 MB resident, down from 3.0 MB.

## Tests

New, in `tests/memory.rs` (under W10's lock) and `tests/xvfb.rs` (added tests only):
- the budget test's ceiling lowered;
- with the built-in skin and with `tests/data/skin.zip`, every shown window's pixels on the server equal a
  from-scratch render, as `assert_on_screen` checks.

The skin's inline tests (`skin::`) stay as they are and pass.

## Changes

1. `src/skin/mod.rs`: the `Skin`'s sheets as protolith's indexed images, loaded with its indexed decode.
2. `src/skin/builtin.rs`: the built-in sheets drawn into indexed images.
3. `tests/memory.rs`: the ceiling lowered.

## Gate

- **S05-AC-1** — With the built-in skin, the app's live memory at idle falls by at least 750,000 bytes (its sheets at one byte per pixel instead of four: 1,088,560 → 272,140, less palettes and slack): the budget test's ceiling is lowered by that much and passes. *Verify:* `PHONOLITE_REQUIRE_MPG123=1 PHONOLITE_REQUIRE_XVFB=1 cargo test --test memory` passes, and the diff of `tests/memory.rs` shows the lowered ceiling.
- **S05-AC-2** — A classic skin's 8-bit sheets are kept indexed: loading `tests/data/skin.zip` gives sheets that hold one byte per pixel plus a palette. *Verify:* a test in `tests/xvfb.rs` or a new `tests/<topic>.rs` passes (`PHONOLITE_REQUIRE_MPG123=1 PHONOLITE_REQUIRE_XVFB=1 cargo test --test <file>`).
- **S05-AC-3** — Every window looks as before with the built-in skin and with `tests/data/skin.zip`: on Xvfb each shown window's pixels equal its last frame and that frame equals a from-scratch render; the skin's existing tests pass. *Verify:* `PHONOLITE_REQUIRE_MPG123=1 PHONOLITE_REQUIRE_XVFB=1 cargo test --workspace` passes (`tests/xvfb.rs` and `skin::` unchanged).
- **S05-AC-4** — With protolith's upload fix and indexed images on its main, The Monolith build's idle resident size on a 16-bit Xvfb is measured as issue #1 measured it (`/proc/<pid>/status`, `--no-config`, idle 4 s) and recorded. *Verify:* recorded run (the figure against issue #1's 3.0 MB, in the PR).

## Risks

- protolith's indexed-image interface is not known yet; this spec names outcomes only, and the session that starts
  it reads protolith's main first.
- A skin whose sheets are not 8-bit (24-bit BMPs exist) may still need 4 bytes per pixel; AC-2 covers the 8-bit
  case only, and how a 24-bit sheet is kept is the node's choice, stated in its PR.
