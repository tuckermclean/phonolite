# W04 — main-pane

| Track | Deps | Unlocks | Size |
|---|---|---|---|
| done | A07, F04, S01, S02, S04, W02 | W08 | M |

**Owns:** `src/app/main_pane.rs`

## Purpose

Imported from the code. `src/app/main_pane.rs` (the `app::main_pane` module) is the main window's pane: its
widgets at the classic places S02's `layout::main` gives, the actions they report (W02's `Action`), and its drawing
from the skin's sheets (S04's `Skin`). It does nothing itself. The application (W08) gives it events in pane
coordinates and a `View`, and carries out what it returns.

- **Widgets**: the title bar's menu, minimize, shade and close buttons; six transport buttons (previous, play,
  pause, stop, next, open); the shuffle, repeat, EQ and PL toggles; and three sliders. Volume runs 0–100, and a
  wheel notch on it moves 5. Balance is stored plus 100 (0–200, 10 a notch). The seek bar is in tenths of a second
  (5 s a notch). It also has the clutter bar, the scrolling title's offset, and S01's `Spectrum`.
- **`sync(view)`**: the toggles and sliders follow the application's state, except one the user is holding or
  dragging. The seek bar works only while a track with a known length plays or is paused.
- **`handle(event, view)`**: a right press anywhere opens the main menu at the pointer (the release does nothing).
  The buttons and toggles report their actions; the shade button shows both the equalizer and the playlist when
  neither is shown, and hides both otherwise. Volume reports while it changes. Balance reports too, and within 12
  of the middle it snaps to 0. The seek bar reports only when released, in seconds. A press on the visualizer
  cycles its mode, and one on the time cycles elapsed and remaining. The clutter bar's buttons fire on release over
  the same button: menu, always on top, jump to file, double size and the visualizer. A press anywhere that is not
  a control drags the window. The wheel outside the sliders changes the volume by 5 a notch.
- **`tick(view)`**: a title wider than the 154-pixel marquee scrolls 1 pixel a tick and wraps after the text and
  the `  ***  ` separator; a title that fits stays put.
- **Drawing**: `draw` paints main.bmp, the focused or unfocused title bar, the pressed or lit clutter buttons, the
  play state and, while playing, the working indicator, and the clock from the numbers sheet. The clock shows
  minutes and seconds, or what remains with a minus (nums_ex's cell or numbers.bmp's bar). It is hidden while
  stopped, and it blinks while paused. `draw` also paints the visualizer (S01's spectrum or scope, only while
  playing), the marquee, kbps and kHz in text.bmp, the stereo and mono lamps, the sliders and the buttons. While the
  seek, volume or balance slider is dragged, the marquee shows `SEEK TO: m:ss/m:ss (n%)`, `VOLUME: n%` or
  `BALANCE: …` instead (F04's `format_time`).
  `draw_vis` and `draw_marquee` redraw only those areas. `look(view)` summarizes the rest of what the view and the
  sliders make the pane show (not the pressed buttons: W08 redraws a pane any event reached), so W08 can tell when
  redrawing those two is enough.

## Tests

Existing, inline in `src/app/main_pane.rs` (`app::main_pane::tests::`): `transport_buttons_fire_their_actions`,
`toggles_sliders_and_areas`, `seek_fires_on_release_only`, `clutter_bar`, `draws_state_from_the_skin` and
`long_titles_scroll`. They use W02's event helpers, and the drawing test uses S03's built-in skin. Run them with
`PHONOLITE_REQUIRE_MPG123=1 PHONOLITE_REQUIRE_XVFB=1 cargo test -p phonolite --lib -- app::main_pane::tests::`.
W08's `tests/xvfb.rs` reads the drawn window back from a real X server.

## Changes

none: imported

## Gate

- **W04-AC-1** — Clicking each of the six transport buttons at its classic place reports, in order, `Previous`, `Play`, `Pause`, `Stop`, `Next` and `Open`; pressing on play and releasing elsewhere reports nothing (and does not drag the window). *Verify:* `PHONOLITE_REQUIRE_MPG123=1 PHONOLITE_REQUIRE_XVFB=1 cargo test -p phonolite --lib -- --exact app::main_pane::tests::transport_buttons_fire_their_actions` passes.
- **W04-AC-2** — With the default view: clicking shuffle (170, 95) reports `Shuffle(true)`, repeat (215, 95) `Repeat(true)`, the EQ toggle (225, 62) `ShowEq(false)`, the visualizer (30, 50) `NextVisMode`, the time (60, 30) `TimeMode`, close (268, 7) `Quit` and minimize (248, 7) `Minimize`; a press at the volume slider's right end first reports `Volume(100)`; a click at the balance slider's middle reports no balance other than `Balance(0)`; a right click at (5, 50) opens the main menu at the root position (105, 150); a press on the title bar at (150, 6) drags the window from (250, 106). *Verify:* `PHONOLITE_REQUIRE_MPG123=1 PHONOLITE_REQUIRE_XVFB=1 cargo test -p phonolite --lib -- --exact app::main_pane::tests::toggles_sliders_and_areas` passes.
- **W04-AC-3** — While a 100 s track plays, pressing on the seek bar and dragging reports nothing and the marquee starts `SEEK TO: `; the release reports one `Seek` between 40 and 60 s; when stopped (no length) a click on the seek bar reports no `Seek`. *Verify:* `PHONOLITE_REQUIRE_MPG123=1 PHONOLITE_REQUIRE_XVFB=1 cargo test -p phonolite --lib -- --exact app::main_pane::tests::seek_fires_on_release_only` passes.
- **W04-AC-4** — The clutter bar's second, fourth and fifth buttons report `AlwaysOnTop`, `DoubleSize` and `NextVisMode` on release; pressed on one and released on another reports nothing. *Verify:* `PHONOLITE_REQUIRE_MPG123=1 PHONOLITE_REQUIRE_XVFB=1 cargo test -p phonolite --lib -- --exact app::main_pane::tests::clutter_bar` passes.
- **W04-AC-5** — Drawn with the built-in skin while playing at 754 s of 800 (128 kbps, 44 kHz, stereo): the clock's first and last digits are the numbers sheet's 1 and 4 (12:34), the stereo lamp is lit and the mono lamp unlit, the working indicator is shown, and the focused title bar is drawn; with remaining time, nums_ex's minus is drawn and the last digit is 6 (0:46); stopped, the clock's place shows main.bmp and the play state is the stopped sprite. *Verify:* `PHONOLITE_REQUIRE_MPG123=1 PHONOLITE_REQUIRE_XVFB=1 cargo test -p phonolite --lib -- --exact app::main_pane::tests::draws_state_from_the_skin` passes.
- **W04-AC-6** — A 5-letter title does not scroll; a 40-letter title scrolls 1 pixel a tick and is back at 0 after 5·47 ticks (its 40 letters and the 7-character separator). *Verify:* `PHONOLITE_REQUIRE_MPG123=1 PHONOLITE_REQUIRE_XVFB=1 cargo test -p phonolite --lib -- --exact app::main_pane::tests::long_titles_scroll` passes.
- **W04-AC-7** — The balance slider reports its value; the balance snaps to 0 within 12 of the middle; the wheel changes the volume by 5 a notch, and on a slider moves only that slider, by its own step (5, 10, 50 tenths); the seek bar is dead while stopped even with a known length, and while the length is unknown even when playing; the shade button shows or hides both other windows; the menu button and the clutter bar's first and third buttons open the main menu and the jump dialog; the marquee reads `VOLUME: n%`, `BALANCE: CENTER` and the seek percentage while dragging; kbps is right-aligned in 3 characters and kHz in 2; `sync` leaves a dragged slider alone; the visualizer is drawn only while playing, as the spectrum or the scope by mode; the clutter bar's O is lit while on top and D while doubled; a dead seek bar is drawn without its thumb; `look` changes with everything `draw` shows outside the visualizer and the marquee; the paused clock blinks; numbers.bmp's minus bar is drawn without nums_ex; a title that fits resets its scroll. *Verify:* unpinned (scratch edits dropping the balance report (W04-AC-2's check passes when nothing is reported), removing the balance snap or narrowing it to 1, a wheel step of 10, wheel steps of 10, 20 and 10 tenths on the volume, balance and seek sliders, the wheel on a slider also changing the volume, a seek bar that ignores the stopped state, or the length, alone, the shade button always showing, the menu button minimizing, the clutter bar's first and third buttons swapped for others, other marquee texts, a 10× seek percentage, a 4-wide kbps, `sync` overriding a dragged volume, drawing the visualizer when stopped, the scope drawn as the spectrum, a 3-wide kHz, never lighting O or D, a thumb on a dead seek bar, dropping the volume from `look`, a paused clock that never blinks, no minus bar, and keeping the scroll offset of a fitting title each passed every `app::` test).

## Risks

- The positions come from S02's layout and the pictures from the skin's sheets; the tests check them only against
  the built-in skin (no real skin is committed: AGENTS.md's rule against copied skin art).
- `look` must change whenever anything outside the visualizer and the marquee changes, or W08 sends a stale
  picture; `tests/xvfb.rs`'s check of a fresh render against the last frame is what catches a missing field.
- The visualizer and the marquee are redrawn every frame while playing; their cost is per frame (AGENTS.md: measure
  CPU before and after such a change).
- The tests import S03's `skin::builtin` (the drawing test's skin) and W02's `common::tests` event helpers. S03 is
  not a dep: the pane's own code uses only S04's `Skin`.
