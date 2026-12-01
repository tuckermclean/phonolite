# W03 — popup-menus

| Track | Deps | Unlocks | Size |
|---|---|---|---|
| done | S04, W02 | W08 | S |

**Owns:** `src/app/popup.rs`

## Purpose

Imported from the code. `src/app/popup.rs` (the `app::popup` module) is the popup menus: borderless
override-redirect windows holding a protolith `List` and drawn in the skin's playlist colors (S04's
`PlaylistColors`). The application (W08) opens them, gives them their window's events and runs the command picked.

- **`Cmd`**: what a menu item does. It is a window `Action` (W02) or one of these: apply equalizer preset `i`; ask for
  a URL; remove the selected entry; crop to it; clear the list; select the playing entry or none; sort by title or
  path; reverse; randomize; save or load a list; start a new list; choose a skin; or go back to the built-in skin.
- **`style(colors)`**: the look of menus and dialogs (W08 draws W07's dialogs with it too). The face is the normal background
  mixed 50/255 of the way toward the normal text color. `light` and `shadow` are derived from the face and the
  background. Text is in the normal color on the normal background, and the highlight is the selected background
  with the current-track color as its text.
- **`Menu`**: `size` is the widest label plus 16 (at least 80) by `ROW` (14) per item plus 4. `new` lays the list
  out 2 pixels in. `handle` highlights the row under the pointer as it moves, and returns a row's command when the
  left button is pressed on it (nothing outside the rows). `draw` fills the background, draws the rows and puts a
  1-pixel border in the current-track color.

## Tests

Existing, inline in `src/app/popup.rs` (`app::popup::tests::`): `hover_highlights_and_click_picks`, which uses
W02's event helpers. Run it with
`PHONOLITE_REQUIRE_MPG123=1 PHONOLITE_REQUIRE_XVFB=1 cargo test -p phonolite --lib -- app::popup::tests::`.

## Changes

none: imported

## Gate

- **W03-AC-1** — A menu of two items is 2·`ROW` + 4 pixels tall; moving the pointer over the second row highlights it and returns nothing; a left press on the first row returns its command, and one below the rows nothing; drawn, its corner pixel is the current-track color (the border) and the highlighted row is filled with the selected background. *Verify:* `PHONOLITE_REQUIRE_MPG123=1 PHONOLITE_REQUIRE_XVFB=1 cargo test -p phonolite --lib -- --exact app::popup::tests::hover_highlights_and_click_picks` passes.
- **W03-AC-2** — A menu is the widest label plus 16 pixels wide, at least 80; `ROW` is 14; the border runs along all four sides; `style`'s face is the background mixed 50/255 toward the text color, its text the normal color and its highlight's text the current-track color; only the left button picks. *Verify:* unpinned (scratch edits to a minimum of 60, a padding of 8, a `ROW` of 15 (the test measures in `ROW`s), dropping the border's top line (the left line still colors the corner the test reads), a 100/255 mix, the current-track color for the text or the normal color for the highlight's text, or picking with any button each passed every `app::` test).

## Risks

- A menu picks the item under a press, not a release: pressing on the opening button, dragging into the menu and
  releasing there picks nothing. How the menu closes (Escape, a click elsewhere, losing the focus) is W08's, untested here.
- `style` serves the dialogs too, so a change in it changes how W07's dialogs look.
