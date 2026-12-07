# W02 — app-common

| Track | Deps | Unlocks | Size |
|---|---|---|---|
| done | A03, A07, S01, S02, S04 | W03, W04, W05, W06, W08, W12 | S |

**Owns:** `src/app/common.rs`

## Purpose

Imported from the code. `src/app/common.rs` (the `app::common` module) holds what the three windows' panes (W04,
W05, W06), the popup menus (W03) and the application (W08) share.

- **`Action`**: what a window asks the application to do: transport (previous, play, pause, stop, next, open),
  seek, volume, balance, shuffle, repeat, show or hide the equalizer and the playlist, minimize, quit, start dragging
  the window, open a popup menu of a `MenuKind` at root coordinates, always on top, double size, the next visualizer
  mode, elapsed or remaining time, new equalizer settings (A03's `Equalizer`), the equalizer's AUTO, play or remove
  a playlist entry, the playlist window's new height, and the jump-to-file dialog.
- **`MenuKind`**: the main menu, the equalizer presets, and the playlist's ADD, REM, SEL, MISC and LIST menus.
- **`View`**: everything a window draws from, gathered once a frame: A07's `Status`, position, duration, the
  scrolling text, bitrate, kHz, channels, focus, remaining time, the blink phase, always on top, double size, S01's
  visualizer `Mode`, shuffle, repeat, which windows are shown, volume and balance. The default is stopped, focused,
  blink on, the spectrum, the equalizer and playlist shown, and volume 75.
- **`Fonts`**: the fonts a skin (S04) implies: its `text.bmp` cut 5×6 and its numbers sheet cut 9×13, both with
  S02's cell layouts and a space for characters they lack, and Terminus 12 for the playlist and dialogs.
- **`local(e, scale, dx, dy)`**: a pointer event (button, motion, scroll) moved into a pane: its window
  coordinates divided by the display scale, rounding down (so −1 stays −1 at scale 2), then offset. Root
  coordinates are kept. **`pointer(e)`**: a pointer event's position, `None` for other events.
- **`damage(old, new)`** and **`damage_rows(old, new, y, height)`**: where `new` differs from `old`. For each band of
  8 rows (the last band may be shorter) it gives the span of changed columns, and it looks only at the rows asked.
  Canvases of different sizes give the whole of `new`. It is what a frame sends to the X server.
- **`skin_text`**: text drawn in the skin's 5×6 font (mapped with S02's `text_for_sheet`), clipped to an area. The
  canvas's clip is restored afterwards.

The `pub(crate)` test helpers in its `tests` module (`WIN`, `press`, `press_at`, `release`, `right`, `drag`, `key`,
`click`) make the synthetic protolith events the panes' and dialogs' tests use.

## Tests

Existing, inline in `src/app/common.rs` (`app::common::tests::`): `local_divides_then_offsets` and
`damage_finds_changed_spans`. Run them with
`PHONOLITE_REQUIRE_MPG123=1 PHONOLITE_REQUIRE_XVFB=1 cargo test -p phonolite --lib -- app::common::tests::`. The
panes' tests (W03 to W07) build their events with this module's helpers; W04's and W06's also draw with its
`Fonts` and `View`.

## Changes

none: imported

## Gate

- **W02-AC-1** — `local` moves a press at (41, 300) at scale 2 and offset (0, 116) to (20, 34), keeping its root coordinates (141); at scale 2 a press at x = −1 stays at −1 (rounded down, not toward zero); `pointer` of a key event is `None`. *Verify:* `PHONOLITE_REQUIRE_MPG123=1 PHONOLITE_REQUIRE_XVFB=1 cargo test -p phonolite --lib -- --exact app::common::tests::local_divides_then_offsets` passes.
- **W02-AC-2** — `damage` of two equal 40×20 canvases is empty; with pixels changed at (5, 3), (30, 6) and (10, 17) it is `(5, 0, 26×8)` and `(10, 16, 1×4)` (the last band 4 rows); against a canvas of another size it is the whole new canvas; `damage_rows` over rows 16..20 gives only `(10, 16, 1×4)`. *Verify:* `PHONOLITE_REQUIRE_MPG123=1 PHONOLITE_REQUIRE_XVFB=1 cargo test -p phonolite --lib -- --exact app::common::tests::damage_finds_changed_spans` passes.
- **W02-AC-3** — `local` moves motion and scroll events as it moves presses; `View::default` has volume 75, blink on and the spectrum; `Fonts` draws a space for a character a sheet lacks; `skin_text` clips to its area. *Verify:* unpinned (scratch edits leaving motion or scroll events unmoved, setting the default volume to 50, blink off or the scope, drawing `A` for missing characters in either sheet font, or not clipping `skin_text` each passed every `app::` test).

## Risks

- `damage_rows` compares a full copy of the last frame (W08's `shown` canvas). Issue #1's first proposal would
  replace that copy with recorded rectangles, which changes this function or removes it.
- W08's `act` matches on every `Action`, with no catch-all arm. A variant added here must be handled there, and a
  pane that emits it needs a test of its own.
