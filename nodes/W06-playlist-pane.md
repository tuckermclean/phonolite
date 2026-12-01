# W06 — playlist-pane

| Track | Deps | Unlocks | Size |
|---|---|---|---|
| done | A07, F04, S02, S04, W02 | W08 | M |

**Owns:** `src/app/pl_pane.rs`

## Purpose

Imported from the code. `src/app/pl_pane.rs` (the `app::pl_pane` module) is the playlist window's pane. It holds
the track list in the skin's colors, its scroll bar, the menu buttons, the mini transport and the resize grip, at
the places S02's `layout::pl` gives. It draws from pledit.bmp (S04). The rows are F04's playlist entries, which
W08 hands it.

- **`snap_height(h)`**: heights go in steps of 29 pixels from 116, to the nearest step, and no more than 40 steps.
  **`set_height`** lays the pane out for a snapped height.
- **`set_rows`** replaces the rows, keeping the selection (when the row still exists) and the scroll. **`show_row`**
  scrolls just enough to show a row.
- **`handle(event)`** returns W02 actions. A press on the grip starts a resize, and each motion while
  resizing whose snapped height differs from the pane's height reports `ResizePlaylist`, so it repeats until W08
  calls `set_height`. A right click on the list selects the row under it and
  opens the REM menu. On the list (protolith's `List`), a double click or Enter plays the row, and the keys move the
  selection and scroll to keep it shown. Delete removes the selected row while the list has the keyboard. The scroll
  bar moves the list, with the bar's bottom as the list's end. Close hides the playlist. The ADD, REM, SEL, MISC and
  LIST buttons open their menus at the pointer. The mini transport gives previous, play, pause, stop, next and open.
  A press on the title bar (except the close button) drags the window.
- **`draw`**: the frame from pledit.bmp, tiled to the height, with a focused or unfocused title. The rows are drawn
  in Terminus: `n. name`, cut with `~` when too long, and the length right-aligned. The selected row's background is
  the selected color; the playing row's text is the current color, the others the normal color, all on the normal
  background. It also draws the scroll thumb, the running time (the selected entry's length, then the total, with
  `+` when some lengths are unknown), and the mini clock (elapsed, or `-` remaining) unless stopped.

## Tests

Existing, inline in `src/app/pl_pane.rs` (`app::pl_pane::tests::`): `heights_snap`,
`double_click_plays_and_delete_removes`, `scroll_bar_moves_the_list`, `grip_resizes_in_steps`, `buttons_and_title`
and `draws_rows_in_the_skin_colors` (with S03's built-in skin and F04's `Entry`). Run them with
`PHONOLITE_REQUIRE_MPG123=1 PHONOLITE_REQUIRE_XVFB=1 cargo test -p phonolite --lib -- app::pl_pane::tests::`.

## Changes

none: imported

## Gate

- **W06-AC-1** — `snap_height` gives 116 for 0, 232 for 232, 261 for 250 and 232 for 240; a pane made 250 tall is 261. *Verify:* `PHONOLITE_REQUIRE_MPG123=1 PHONOLITE_REQUIRE_XVFB=1 cargo test -p phonolite --lib -- --exact app::pl_pane::tests::heights_snap` passes.
- **W06-AC-2** — In a 232-tall pane of 30 rows, a single press on the third row reports nothing and a second press 200 ms later (a double click) reports `PlayIndex(2)`; Delete then reports `Remove(2)`; End selects row 29 and the list is scrolled. *Verify:* `PHONOLITE_REQUIRE_MPG123=1 PHONOLITE_REQUIRE_XVFB=1 cargo test -p phonolite --lib -- --exact app::pl_pane::tests::double_click_plays_and_delete_removes` passes.
- **W06-AC-3** — With 100 rows, dragging the scroll thumb from the top to the bottom scrolls the list to its last top row. *Verify:* `PHONOLITE_REQUIRE_MPG123=1 PHONOLITE_REQUIRE_XVFB=1 cargo test -p phonolite --lib -- --exact app::pl_pane::tests::scroll_bar_moves_the_list` passes.
- **W06-AC-4** — A press on the grip reports nothing; dragging it 31 px down reports `ResizePlaylist(261)`; once the pane is 261 tall, dragging to 35 px (the same step) and releasing reports nothing. *Verify:* `PHONOLITE_REQUIRE_MPG123=1 PHONOLITE_REQUIRE_XVFB=1 cargo test -p phonolite --lib -- --exact app::pl_pane::tests::grip_resizes_in_steps` passes.
- **W06-AC-5** — In a 232-tall pane, clicking ADD opens the ADD menu, the LIST button the LIST menu, the mini play button reports `Play`, close (W − 7, 7) reports `ShowPlaylist(false)`, and a press on the title bar drags the window. *Verify:* `PHONOLITE_REQUIRE_MPG123=1 PHONOLITE_REQUIRE_XVFB=1 cargo test -p phonolite --lib -- --exact app::pl_pane::tests::buttons_and_title` passes.
- **W06-AC-6** — Drawn with the built-in skin, five entries, the second selected and the third playing: the second row holds the selected background, the third the current color, the first the normal color on the normal background, and an empty eighth row only the normal background. *Verify:* `PHONOLITE_REQUIRE_MPG123=1 PHONOLITE_REQUIRE_XVFB=1 cargo test -p phonolite --lib -- --exact app::pl_pane::tests::draws_rows_in_the_skin_colors` passes.
- **W06-AC-7** — A right click on the list selects the row under it and opens the REM menu; REM, SEL and MISC open their own menus, and the mini transport's other buttons give previous, pause, stop, next and open; long names end in `~`; the running time ends in `+` when a length is unknown; the mini clock shows `-` before the remaining time; `set_rows` keeps the selection and the scroll; the scroll bar is disabled when the rows fit; the height stops at 40 steps; Delete needs the list to have the keyboard; rows show their number and their length, right-aligned; the title is drawn focused or unfocused; the running time starts with the selected entry's length; the mini clock is hidden while stopped; the pane itself scrolls to a row selected with a key (protolith's `List` scrolls too); releasing the grip ends the resize. *Verify:* unpinned (scratch edits opening ADD on a right click, not selecting on a right click, swapping REM and SEL, swapping the mini previous and next or pause and stop, ending cut names in `.`, dropping the `+` or the `-`, clearing the selection or resetting the scroll in `set_rows`, always enabling the scroll bar, a 400-step cap, Delete without the keyboard, rows without lengths or numbers, lengths drawn at the left, always the unfocused title, a running time of 0:00 for the selection, a mini clock while stopped, no `show_row` on keys, and a resize the release does not end each passed every `app::` test).

## Risks

- The playlist is drawn in Terminus, not in the skin's own font (a documented limit in README); a long name is cut
  by character count, which assumes Terminus's fixed width.
- One row is selected at a time. README lists multi-select and drag to reorder as not (yet) there; adding them
  would change `handle` and `draw` here and F04's playlist.
- The tests import S03's `skin::builtin` (the drawing test's skin) and W02's `common::tests` event helpers. S03 is
  not a dep: the pane's own code uses only S04's `Skin`.
