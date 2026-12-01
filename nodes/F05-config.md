# F05 — config

| Track | Deps | Unlocks | Size |
|---|---|---|---|
| done | A03, F01 | none | S |

**Owns:** `src/config.rs`

## Purpose

Imported from the code. `src/config.rs` (the `config` module) is the settings kept between runs, in
`phonolite.conf` (`key=value` lines) in the settings folder: `$XDG_CONFIG_HOME/phonolite`, else
`$HOME/.config/phonolite` (`dir()`, empty variables skipped). The app (the `app` area, not yet mapped) loads it at
start, saves it, and keeps the playlist as `playlist.m3u` in the same folder; `--no-config` turns both off.

- **`Config`**: volume (0 to 100), balance (−100 to 100), shuffle, repeat, A03's `Equalizer` (on, preamp, ten
  bands), the equalizer's AUTO, whether the equalizer and playlist windows are shown, the playlist's height, double
  size, always on top, the visualizer mode (`vis::Mode`), remaining instead of elapsed time, the skin, the file
  browser's last folder, the current playlist entry, and the three windows' positions. The defaults: volume 75,
  equalizer off and flat with AUTO on, both windows shown, the playlist's default height, the spectrum, nothing
  else set.
- **`to_text`**: a comment line, then one `key=value` line per setting; flags as `0`/`1`, the equalizer's preamp
  and bands with two decimals (F01's `fixed`), the visualizer as `spectrum`, `scope` or `off`, the skin, last folder,
  current entry and positions (`main_pos`, `eq_pos`, `pl_pos` as `x,y`) only when set.
- **`from_text`**: the defaults, overridden line by line; unknown keys, lines without `=`, an empty `skin` or
  `last_dir`, and a value that is not a number for volume, balance, the preamp or `pl_height` are ignored. Volume
  is capped at 100, balance clamped to ±100, the preamp and bands to ±12 dB (bands only when exactly ten of the
  comma-separated values parse); a flag is on for `1` or `true` in any case and off for any other value; an unknown
  visualizer is the spectrum, and a `current` or position that does not parse is unset. Decimals are read with
  F01's `parse_decimal`.
- **`load(dir)`** reads `phonolite.conf` (the defaults when it is missing); **`save(dir)`** creates the folder and
  writes `phonolite.conf.new`, then renames it over `phonolite.conf`.

## Tests

Existing, inline in `src/config.rs` (`config::tests::`): `round_trip` and `save_and_load`. Run them with
`PHONOLITE_REQUIRE_MPG123=1 PHONOLITE_REQUIRE_XVFB=1 cargo test -p phonolite --lib -- config::tests::`. The `app`
area's tests place windows from a `Config`'s positions.

## Changes

none: imported

## Gate

- **F05-AC-1** — A configuration with nearly every field set away from its default (a negative balance, a preamp of −3.5 and bands with halves and ±12, a skin path with a space, positions with a negative coordinate and one unset) reads back from its `to_text` unchanged; empty text reads as the defaults; a volume of 900 reads as 100; a balance that is not a number, an `eq_bands` line without ten values, a line without `=`, an unknown visualizer (read as the spectrum) and a position that is not two numbers (read as unset) leave the defaults. *Verify:* `PHONOLITE_REQUIRE_MPG123=1 PHONOLITE_REQUIRE_XVFB=1 cargo test -p phonolite --lib -- --exact config::tests::round_trip` passes.
- **F05-AC-2** — `load` from a folder with no `phonolite.conf` gives the defaults; `save` into a folder that does not exist yet creates it, and `load` from it gives back what was saved. *Verify:* `PHONOLITE_REQUIRE_MPG123=1 PHONOLITE_REQUIRE_XVFB=1 cargo test -p phonolite --lib -- --exact config::tests::save_and_load` passes.
- **F05-AC-3** — The default values other than a balance of 0 and flat bands, which F05-AC-1 checks (volume 75, the visualizer, `eq_auto` and the rest); balance clamped to ±100; preamp and bands clamped to ±12 dB; `true` accepted as a flag; `save` writing through `phonolite.conf.new` and a rename; `dir()`'s choice of folder. *Verify:* unpinned (a scratch edit changing the default volume, visualizer or `eq_auto`, dropping either clamp or the `true` spelling, or writing `phonolite.conf` directly passed the tests; nothing tests `dir()`).

## Risks

- It reads `vis::Mode` and `skin::layout::pl::DEFAULT_HEIGHT` from the `skin` area, not yet mapped, which is not
  among its deps.
- The rename keeps a half-written file from replacing the settings, but nothing checks that.
