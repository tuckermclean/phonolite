# S03 — builtin-skin

| Track | Deps | Unlocks | Size |
|---|---|---|---|
| done | S02 | S04, W04, W05, W06, W08 | M |

**Owns:** `src/skin/builtin.rs`

## Purpose

Imported from the code. `src/skin/builtin.rs` (the `skin::builtin` module) is phonolite's own skin, drawn in code
in the classic sheet layout (S02's rectangles and sizes): speckled volcanic stone, a mint LCD, amber lamps. Its
doc comment says no pixel of it comes from another skin (AGENTS.md's "no copied skin art"). It is the skin used
when none is given, and the source of every file a loaded skin lacks except `balance.bmp` (S04).

- **`skin()`**: a `Skin` (the type S04 declares) named `built-in` with every sheet generated at its classic
  size: main, titlebar, cbuttons, shufrep, volume and balance (drawn by one function: the volume's frames filled
  from the left toward mint, the balance's filled outward from the middle toward amber), posbar, playpaus,
  monoster, numbers in the nums_ex layout (108×13: digits, a blank and a minus, so `numbers_ex` is true), text,
  pledit and eqmain; the 24 visualizer colors (LCD background and grid, amber to mint to teal bars, five mint
  scope colors, a pale peak); the playlist colors (mint text, white current track, the LCD background, a dark
  green selection); no region; no fallbacks.
- **Drawing helpers**: a 3×5 font (`GLYPHS`, one per text.bmp cell) for labels and text.bmp; a 5×7 alphabet for
  window titles (`PHONOLITE`, `EQUALIZER`, `PLAYLIST`) with a 2 px gap and a dark shadow; a position hash for the
  stone texture; raised and pressed bevels; recessed LCD panels; seven-segment digits.
- **Sheets' content**: pressed sprites are drawn sunken, and the transport buttons', toggles', ON/AUTO's and
  PRESETS' contents move one pixel down and right (the title-bar buttons' icons and the playlist's close cross one
  pixel right; the slider and scroll thumbs, menu items and the equalizer's close do not move); the toggles' and
  ON/AUTO's lamps light amber, the mono and stereo lamps their label in mint; the focused title bars are tinted
  toward the mint; the playlist's menu items are labelled (ADD URL, REM ALL, SEL ALL, SORT LIST, LOAD LIST and the
  rest) with amber bars beside them; the equalizer's slider field carries dB marks (+12, 0, −12) and the band
  labels 60 to 16K.

## Tests

Existing, inline in `src/skin/builtin.rs` (`skin::builtin::tests::`): `sheets_have_their_classic_sizes`,
`every_text_cell_has_a_glyph`, `titles_are_separate_letters` and `states_differ`. Run them with
`PHONOLITE_REQUIRE_MPG123=1 PHONOLITE_REQUIRE_XVFB=1 cargo test -p phonolite --lib -- skin::builtin::tests::`.
S04's loading test compares a loaded skin's fallbacks with these sheets; the app's pane tests and `tests/xvfb.rs`
draw with this skin.

## Changes

none: imported

## Gate

- **S03-AC-1** — Every sheet of `skin()` has its `size::` size (volume and balance both `size::VOLUME`), and `numbers` is 108×13. *Verify:* `PHONOLITE_REQUIRE_MPG123=1 PHONOLITE_REQUIRE_XVFB=1 cargo test -p phonolite --lib -- --exact skin::builtin::tests::sheets_have_their_classic_sizes` passes.
- **S03-AC-2** — Every character of `TEXT_LAYOUT` other than a newline, `\0` or a space has a glyph in `GLYPHS`. *Verify:* `PHONOLITE_REQUIRE_MPG123=1 PHONOLITE_REQUIRE_XVFB=1 cargo test -p phonolite --lib -- --exact skin::builtin::tests::every_text_cell_has_a_glyph` passes.
- **S03-AC-3** — In the focused title bars, the columns holding the title's ink (`0xe8fff4`) form one run per letter: 9 for `PHONOLITE` in titlebar.bmp, 9 for `EQUALIZER` in eqmain.bmp, 8 for `PLAYLIST` in pledit.bmp's title piece; the main title is 7 rows tall; `title_width` is 3 for `I` and 5 + `TITLE_GAP` + 3 for `MI`. *Verify:* `PHONOLITE_REQUIRE_MPG123=1 PHONOLITE_REQUIRE_XVFB=1 cargo test -p phonolite --lib -- --exact skin::builtin::tests::titles_are_separate_letters` passes.
- **S03-AC-4** — These pairs of sprites differ in at least one pixel: each transport button's up and down; for shuffle, repeat and the equalizer and playlist toggles, off and on, off and off pressed, on and on pressed; playing and paused, paused and stopped; the stereo lamp lit and unlit; the focused and unfocused main title bars; the first and last equalizer slider frames. *Verify:* `PHONOLITE_REQUIRE_MPG123=1 PHONOLITE_REQUIRE_XVFB=1 cargo test -p phonolite --lib -- --exact skin::builtin::tests::states_differ` passes.
- **S03-AC-5** — The skin is named `built-in`, has no region and no fallbacks, and its `numbers_ex` is true; a title's letters are 2 px apart; its visualizer and playlist colors are those the Purpose gives; the sheets' art (palette, texture, labels, icons) is as described; none of it is copied from another skin. *Verify:* unpinned (scratch edits renaming the skin, giving it a region and a fallback, setting `numbers_ex` false, and setting `TITLE_GAP` to 1 or 3 each passed the tests (a gap of 0 fails S03-AC-3); nothing checks the colors or the art, and no test can show where art came from).

## Risks

- The built-in sheets are 4 bytes per pixel and take about 1.1 MB of an idle player (issue #1, which proposes
  drawing them as indexed images once protolith has them).
- The focused and unfocused title bars also differ through the stone texture's position hash alone, so
  S03-AC-4's title pair would pass even if the tint and title colors were the same.
- The code uses the `Skin` and `PlaylistColors` types of `src/skin/mod.rs` (S04), while S04 calls `skin()` for
  its fallbacks; the graph records only S04's dependency on this node (a cycle is not allowed), so a node that
  changes those types needs both S03 and S04 among its deps.
