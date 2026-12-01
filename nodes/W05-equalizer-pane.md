# W05 — equalizer-pane

| Track | Deps | Unlocks | Size |
|---|---|---|---|
| done | A03, S02, S04, W02 | W08 | S |

**Owns:** `src/app/eq_pane.rs`

## Purpose

Imported from the code. `src/app/eq_pane.rs` (the `app::eq_pane` module) is the equalizer window's pane, at the
places S02's `layout::eq` gives. It shows and edits A03's `Equalizer`, and draws from the skin's eqmain.bmp (S04).

- **Widgets**: the close button, the ON and AUTO toggles, the PRESETS button, and eleven vertical sliders (the
  preamp and ten bands). Each slider has 24 steps (25 positions) from −12 to +12 dB (`RANGE_DB`, one step per
  dB), and a value outside the range is clamped to it.
- **`set(eq, auto)`** shows settings, leaving alone a widget the user is holding. **`equalizer()`** reads the
  settings back: ON, the preamp and the ten bands in order.
- **`handle(event)`** returns W02 actions. Clicking ON, or moving the preamp or a band, gives `Equalizer` with the
  widgets' settings. AUTO gives `EqAuto`. PRESETS, or a right click anywhere, opens the presets menu at the pointer.
  Close hides the equalizer. A left press that is not on a control drags the window.
- **`draw(canvas, skin, focused)`**: the background, the focused or unfocused title, the widgets, and the response
  curve. The curve joins the bands across the graph (band `i` at x = 2 + 12·i, interpolated between them), with
  each column's pixels colored by height from the sheet's color column, and the preamp drawn as a line.

## Tests

Existing, inline in `src/app/eq_pane.rs` (`app::eq_pane::tests::`): `values_round_trip`,
`dragging_a_band_reports_the_curve` and `the_curve_follows_the_bands` (with S03's built-in skin). Run them with
`PHONOLITE_REQUIRE_MPG123=1 PHONOLITE_REQUIRE_XVFB=1 cargo test -p phonolite --lib -- app::eq_pane::tests::`.

## Changes

none: imported

## Gate

- **W05-AC-1** — −12, −3, 0, 5 and 12 dB come back unchanged from a slider; 40 dB is shown at the top step; settings shown with `set` (on, −4 dB preamp, ten bands) are read back by `equalizer()` unchanged. *Verify:* `PHONOLITE_REQUIRE_MPG123=1 PHONOLITE_REQUIRE_XVFB=1 cargo test -p phonolite --lib -- --exact app::eq_pane::tests::values_round_trip` passes.
- **W05-AC-2** — Dragging the fourth band from its middle to the top reports `Equalizer` with that band at +12 dB and the third still at 0, and does not drag the window; clicking ON reports `Equalizer` with `on`; clicking PRESETS opens the presets menu; close (268, 7) reports `ShowEq(false)`; a press on the title bar at (150, 6) drags the window. *Verify:* `PHONOLITE_REQUIRE_MPG123=1 PHONOLITE_REQUIRE_XVFB=1 cargo test -p phonolite --lib -- --exact app::eq_pane::tests::dragging_a_band_reports_the_curve` passes.
- **W05-AC-3** — Drawn with the built-in skin, the first band at +12 dB and the last at −12 dB, the curve's column 0 reaches the graph's top row, column 112 its bottom row (18), and column 56 the middle row (9). *Verify:* `PHONOLITE_REQUIRE_MPG123=1 PHONOLITE_REQUIRE_XVFB=1 cargo test -p phonolite --lib -- --exact app::eq_pane::tests::the_curve_follows_the_bands` passes.
- **W05-AC-4** — A slider step is one dB (24 steps), and a value between steps is shown at the nearest one; a right click opens the presets menu; AUTO reports `EqAuto`; moving the preamp reports `Equalizer`; only a left press drags the window; the preamp is drawn as a line; `set` leaves a held toggle or a dragged slider alone; the title follows the focus; band `i` sits at x = 2 + 12·i on the graph, and each column of the curve is joined to the one before; the curve's colors come from the sheet's color column. *Verify:* unpinned (scratch edits to 48 steps, rounding down, a right click opening the main menu, AUTO always off, the preamp reporting nothing, a right press dragging the window, no preamp line, `set` overriding a dragged band or a held ON, the titles swapped, bands 11 px apart, columns not joined, and a fixed curve color each passed every `app::` test).

## Risks

- The slider resolution (whole dB) is coarser than A03's settings: a preset or a saved setting between steps is
  shown rounded, and reading the widgets back (`equalizer()`) rounds it.
- A hidden equalizer window still has its canvases allocated (W08's `relayout`; issue #1, proposal 3). The issue
  says the equalizer is closed by default, but F05's `Config::default` shows it.
- The tests import S03's `skin::builtin` (the skin they draw with) and W02's `common::tests` event helpers. A test
  import is not a dep, so S03 is not among the deps; W02 is, for `Action` and `MenuKind`.
