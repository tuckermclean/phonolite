# S02 — skin-layout

| Track | Deps | Unlocks | Size |
|---|---|---|---|
| done | none | F05, S03, W02, W04, W05, W06, W08 | S |

**Owns:** `src/skin/layout.rs`

## Purpose

Imported from the code. `src/skin/layout.rs` (the `skin::layout` module) holds the facts of the classic 2.x skin
format that the built-in skin (S03) and the windows (the `app` area, not yet mapped) share: where each sprite is
in the sheets, and where each piece goes in the three windows. It is constants and one text function; it draws
nothing.

- **Sizes**: every window is `WIDTH` 275 px wide; the main and equalizer windows are `HEIGHT` 116 tall. `size::`
  gives each sheet's size (main 275×116, titlebar 344×87, cbuttons 136×36, shufrep 92×85, volume and balance
  68×433, posbar 307×10, playpaus 42×9, monoster 58×24, numbers 99×13, text 155×18, pledit 280×186, eqmain
  275×315).
- **`main::`**: the title bar (focused and unfocused) and its menu, minimize, shade and close buttons; the clutter
  bar and its pressed sprites in titlebar.bmp; the play-state and working indicators; the time digits, the minus
  of a remaining time (a nums_ex.bmp cell, or the 2's middle bar borrowed from plain numbers.bmp); the
  visualizer's area (24, 43, 76×16); the marquee, kbps and kHz; the mono and stereo lamps; the volume and balance
  sliders (28 frames each, the balance's filled outward from the middle); the equalizer and playlist toggles; the
  seek bar; the six transport buttons; shuffle and repeat.
- **`eq::`**: the equalizer window's background, title bars, close, ON, AUTO, PRESETS, the response graph with its
  background, color column and preamp line, the preamp slider and ten band sliders at x = 78 + 18i, and the 28
  slider frames (14 per row) with the thumb.
- **`pl::`**: the resizable playlist window: its smallest (116), step (29) and default (232) heights; the title
  bar pieces, side tiles, bottom corners and filler, scroll thumb, close button; the list's inset; the ADD, REM,
  SEL, MISC and LIST buttons and the sprites of their menus; the running time, mini time, mini transport and
  resize grip, placed from the bottom-right corner.
- **`TEXT_LAYOUT`**: text.bmp's 5×6 cells row by row (`\0` marks cells never drawn); **`NUMBERS_LAYOUT`**:
  numbers.bmp's 9×13 cells, `0`–`9` then nums_ex.bmp's blank and minus.
- **`text_for_sheet(s)`**: upper-cases text, strips common Latin accents (À–Ã, Ç, È–Ë, Ì–Ï, Ñ, Ò–Õ and Ø, Ù–Ü,
  Ý), maps `<{` to `(`, `>}` to `)`, `|` to `/`, `` ` `` and `´` to `'`, `~` to `-`, `;` to `:` and a tab to a
  space, keeps any other character text.bmp has (Å, Ö and Ä among them), and turns the rest into spaces.

## Tests

Existing, inline in `src/skin/layout.rs` (`skin::layout::tests::`): `text_layout_rows_fit_the_sheet`,
`text_mapping` and `sprites_lie_inside_their_sheets`. Run them with
`PHONOLITE_REQUIRE_MPG123=1 PHONOLITE_REQUIRE_XVFB=1 cargo test -p phonolite --lib -- skin::layout::tests::`.
S03's tests check the built-in sheets against `size::`; the app's pane tests and `tests/xvfb.rs` draw with these
positions.

## Changes

none: imported

## Gate

- **S02-AC-1** — Every row of `TEXT_LAYOUT` has at most 31 cells; the space is cell 30 of row 0; cells 10, 11, 12 and 30 of row 1 are `…`, `.`, `:` and `#`. *Verify:* `PHONOLITE_REQUIRE_MPG123=1 PHONOLITE_REQUIRE_XVFB=1 cargo test -p phonolite --lib -- --exact skin::layout::tests::text_layout_rows_fit_the_sheet` passes.
- **S02-AC-2** — `text_for_sheet` gives `HELLO (WÖRLD) 1:23 - OK?` for `Héllo <wörld> 1:23 ~ ok?` (upper case, `é` to `E`, `<>` to `()`, `~` to `-`, `Ö` kept as text.bmp has it), three spaces for `日本\0` (characters off the sheet, NUL included), and `ÅSA` for `Åsa`. *Verify:* `PHONOLITE_REQUIRE_MPG123=1 PHONOLITE_REQUIRE_XVFB=1 cargo test -p phonolite --lib -- --exact skin::layout::tests::text_mapping` passes.
- **S02-AC-3** — These sprites lie inside their sheet's `size::`: the transport buttons' up and down in cbuttons; every state of shuffle, repeat and the equalizer and playlist toggles in shufrep; the 28 track frames of the volume and balance sliders in volume.bmp's size and of the equalizer sliders in eqmain; every state of the equalizer's ON and AUTO in eqmain; the playlist's title pieces, side tiles, bottom pieces and scroll thumbs in pledit; the five pressed clutter buttons in titlebar. *Verify:* `PHONOLITE_REQUIRE_MPG123=1 PHONOLITE_REQUIRE_XVFB=1 cargo test -p phonolite --lib -- --exact skin::layout::tests::sprites_lie_inside_their_sheets` passes.
- **S02-AC-4** — The positions in the windows and every sprite rectangle are those of the classic format, and so are the sheet sizes in `size::`, `WIDTH` and `HEIGHT`; the title-bar buttons', play-state, monoster, seek-bar, PRESETS, equalizer close, graph and playlist-menu sprites lie inside their sheets; `TEXT_LAYOUT`'s cells other than those S02-AC-1 names hold text.bmp's characters in the format's order; `text_for_sheet` strips the accents other than `É` (À–Ã, Ç, È, Ê, Ë, Ì–Ï, Ñ, Ò–Õ and Ø, Ù–Ü, Ý), and `{`, `}`, `|`, `` ` ``, `´`, `;` and a tab map as the Purpose says; `NUMBERS_LAYOUT` is `0`–`9`, blank, minus. *Verify:* unpinned (the tests check only the sprites AC-3 lists against the sizes, not against real sheets, and so bound the sizes only from below; scratch edits moving the seek bar's pressed thumb outside posbar.bmp, dropping the `;`, `` ` ``, `À`, `Ñ` or `Ø` mapping, swapping `A` and `B` or `0` and `1` in `TEXT_LAYOUT`, widening cbuttons.bmp's or main.bmp's size, and adding 1 to `WIDTH` or `HEIGHT` each passed them).

## Risks

- The rectangles were measured on real skins' sheets, which may not be committed (AGENTS.md: no copied skin
  art); a wrong position shows only when a real skin is drawn, by hand.
- `size::` is the built-in skin's sheet size; a user's skin may have other sizes, and nothing here checks them.
