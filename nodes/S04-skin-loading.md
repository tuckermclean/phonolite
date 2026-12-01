# S04 — skin-loading

| Track | Deps | Unlocks | Size |
|---|---|---|---|
| done | F03, S03 | W02, W03, W04, W05, W06, W08, W09 | S |

**Owns:** `src/skin/mod.rs`

## Purpose

Imported from the code. `src/skin/mod.rs` (the `skin` module) loads classic 2.x skins, a `.wsz` (ZIP) file or a
folder of the same files, into a `Skin`: every sheet decoded (protolith's BMP decoder), the visualizer and
playlist colors, and the main window's shape. A file the skin lacks, or cannot decode, comes from the built-in
skin (S03), except `balance.bmp`, which falls back to the skin's own `volume.bmp`. It also declares the
`builtin` (S03) and `layout` (S02) submodules. The app (the `app` area, not yet mapped) loads the configured skin
at start (the built-in skin when that fails) and one chosen in the skin dialog (keeping the current skin when that
fails), and shapes the main window with `region_mask`.

- **`Skin`**: its name; the sheets main, titlebar, cbuttons, shufrep, volume, balance, posbar, playpaus,
  monoster, numbers (nums_ex.bmp when present and decodable, flagged by `numbers_ex`, else numbers.bmp), text,
  pledit and eqmain; `viscolor` (24 colors); `playlist` (`PlaylistColors`: normal, current, normal background,
  selected background); `region`, the `[Normal]` polygons of region.txt; and `fallbacks`, the files that came from
  the built-in skin.
- **`load(path)`**: the name is the file's stem; a folder's files are read with those one level down (skins
  unpacked inside their own folder), the top-level ones first; a file is parsed as a ZIP (F03) and its members
  found by file name ignoring ASCII case, as a folder's files are. A missing file or folder, or a file that is not a
  ZIP, is an error naming the path. A sheet missing is listed in `fallbacks` by name, one that fails to decode as
  `name (error)`; a missing `viscolor.txt` or `pledit.txt` is listed too; a missing `region.txt` leaves no region.
- **`parse_viscolor(text, defaults)`**: one `r,g,b` per line until 24 colors are read (skipped lines do not
  count), anything after the third number ignored, each value capped at 255; a line that does not start with a
  digit (a comment, even one holding numbers) or has fewer than three numbers is skipped; colors not given keep
  the defaults.
- **`parse_pledit(text, defaults)`**: the `[Text]` section's `Normal`, `Current`, `NormalBG` and `SelectedBG`
  (keys in any case) as `#RRGGBB` with the `#` optional; other keys, and values whose first six characters are not
  hex, are ignored (a leading `+`, as in `+12345`, is the exception: Rust's `u32::from_str_radix` accepts it).
- **`parse_region(text, section)`**: the section's `NumPoints` (polygon sizes) and `PointList` (x,y pairs, comma
  or space separated); `None` when the section or a key is absent, a number does not parse, a polygon has fewer
  than 3 points, or the counts and points disagree.
- **INI reading** (for both): section names and keys ignore case, `;` and `//` lines are comments, and only the
  first section of a name counts.
- **`region_mask(polygons, width, height)`**: a pixel is in the mask when its center is inside any polygon (even-odd
  within each).

## Tests

Existing, inline in `src/skin/mod.rs` (`skin::tests::`): `viscolor_lines`, `pledit_colors`,
`region_polygons_and_mask` and `loads_a_zip_with_fallbacks_and_nums_ex` (which builds archives with F03's `store`
and BMPs with its own `solid_bmp`). Run them with
`PHONOLITE_REQUIRE_MPG123=1 PHONOLITE_REQUIRE_XVFB=1 cargo test -p phonolite --lib -- skin::tests::`.

## Changes

none: imported

## Gate

- **S04-AC-1** — `parse_viscolor` reads `0,0,0, // color 0 = black`, `24,33,41, // grey` and `150, 150, 150, // peak` as `0x000000`, `0x182129` and `0x969696`, skips an empty line and a comment line holding three numbers, reads `300,1,2` as `0xff0102` (capped at 255), and leaves the fifth color, which the text does not reach, at its default. *Verify:* `PHONOLITE_REQUIRE_MPG123=1 PHONOLITE_REQUIRE_XVFB=1 cargo test -p phonolite --lib -- --exact skin::tests::viscolor_lines` passes.
- **S04-AC-2** — `parse_pledit` reads `[Text]`'s `Normal=#00FF00`, `Current=FFFFFF` (no `#`), `NormalBG=#000000` and `SelectedBG=#0000C6` (keys in mixed case), ignores `Font=Arial` (a value that is not hex) and a later section's `Normal`, and leaves every color at its default for `Normal=#00FF00` outside any section. *Verify:* `PHONOLITE_REQUIRE_MPG123=1 PHONOLITE_REQUIRE_XVFB=1 cargo test -p phonolite --lib -- --exact skin::tests::pledit_colors` passes.
- **S04-AC-3** — `parse_region` finds the section `normal` as `[Normal]` and reads `NumPoints=4, 4` with a `PointList` separated by commas and spaces as two 4-point polygons; an absent section, 3 points for a count of 4, and a 2-point polygon give `None`. `region_mask` of those polygons over 5×4 is `####.`, `####.`, `.##..`, `.##..`, and of the triangle (0,0), (4,0), (0,4) over 4×4 is `###.`, `##..`, `#...`, `....` (pixel centers decide). *Verify:* `PHONOLITE_REQUIRE_MPG123=1 PHONOLITE_REQUIRE_XVFB=1 cargo test -p phonolite --lib -- --exact skin::tests::region_polygons_and_mask` passes.
- **S04-AC-4** — Loading `Test Skin.wsz`, whose members sit in a `Skin/` folder with mixed-case names: the name is `Test Skin`; `MAIN.BMP` is decoded; `nums_ex.bmp` is used (`numbers_ex`, 108 wide); with no `balance.bmp`, the balance is the skin's own `Volume.bmp` and is not listed as a fallback; a missing `cbuttons.bmp` is the built-in one, listed as `cbuttons.bmp`; an undecodable `text.bmp` is the built-in one, listed as `text.bmp (…)`; a missing `pledit.txt` is listed; a one-line `viscolor.txt` sets color 0 and leaves color 1 at the built-in skin's; `region.txt`'s polygon is read. A folder holding `main.bmp` one level down loads it, without nums_ex; a missing path is an error, and a file that is not a ZIP is an error containing `not a ZIP`. *Verify:* `PHONOLITE_REQUIRE_MPG123=1 PHONOLITE_REQUIRE_XVFB=1 cargo test -p phonolite --lib -- --exact skin::tests::loads_a_zip_with_fallbacks_and_nums_ex` passes.
- **S04-AC-5** — Only the first section of a name counts; `;` and `//` lines are comments; points beyond the counts, or a number that does not parse, give `None`; a pixel inside two polygons is in the mask; `viscolor.txt` stops after 24 colors; a folder's top-level files win over those in a subfolder, and its files are found ignoring case; a missing `viscolor.txt` is listed as a fallback; a missing `region.txt` leaves no region; a `balance.bmp` present is used; an undecodable `nums_ex.bmp` gives way to numbers.bmp; a load error names the path; a `pledit.txt` value shorter than six hex digits, or one under a key other than the four, is ignored. *Verify:* unpinned (scratch edits dropping the first-section rule, the `;` or `//` comment rule, the exact count check, the 24-line limit, the top-level ordering, the case-insensitive folder lookup and the `viscolor.txt` fallback entry each passed the tests; so did skipping numbers that do not parse, toggling mask pixels instead of setting them (the test's polygons do not overlap), an empty region for a missing `region.txt`, ignoring `balance.bmp`, keeping the built-in numbers for an undecodable `nums_ex.bmp`, dropping the path from both load errors, parsing a short value whole, and reading `Font` as `Normal` (its value `Arial` is not hex)).

## Risks

- `Skin` holds every sheet at 4 bytes per pixel, and loading clones each built-in sheet it falls back to; issue #1
  proposes indexed sheets, which would change the field types here and S03's drawing.
- A real skin's region.txt, pledit.txt and viscolor.txt vary widely; the parsers are lenient, and only the cases
  above are tested.
- The fallback rules (built-in sheets, balance from volume) are the format's as the module's doc comment states
  them; no real skin is committed to check them against (AGENTS.md: no copied skin art).
