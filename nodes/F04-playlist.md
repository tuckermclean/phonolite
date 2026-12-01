# F04 — playlist

| Track | Deps | Unlocks | Size |
|---|---|---|---|
| done | F01 | D02, W04, W06, W07, W08, W09 | M |

**Owns:** `src/playlist.rs`

## Purpose

Imported from the code. `src/playlist.rs` (the `playlist` module) is the playlist as data, with no window (the
playlist pane and the app, in the `app` area not yet mapped, draw and drive it): the entries, the current one, the
play order under shuffle and repeat, the edits, and M3U and PLS files.

- **`Entry`**: a path or URL, an optional title ("Artist - Title") and duration, and an `id` unique within its
  playlist, given when the entry is added, so a track can be found again after edits (`index_of`). `display` is the
  title, else a URL as it is, else the file name without its extension. `is_url` is a `scheme://` with a
  non-empty alphanumeric (or `+`) scheme.
- **`Playlist`**: `next(by_user)` steps through the play order; at its end it wraps when repeating or when the
  user pressed next, and otherwise gives nothing (playback stops). `previous` wraps to the end. Shuffle makes the
  play order a random permutation (`Rng`, a seedable xorshift64*) that starts with the current track, and a wrap
  while shuffling starts a new order whose first track is not the one just played. `remove`, `move_entry`,
  `reverse`, `sort_by_title` (by what is displayed, ignoring case), `sort_by_path` and `randomize` keep the current
  track current (removing it leaves none current); `clear` empties the list and leaves none current.
  `total_duration` sums the known lengths and says whether any is unknown. `to_m3u` writes extended M3U, with an
  `#EXTINF:<seconds>,<title>` line only for entries with a title or a duration.
- **`parse_m3u` and `parse_pls`**: M3U/M3U8 (a byte-order mark skipped, `#EXTINF` giving the next path's duration
  and title, comments and blank lines skipped) and PLS (`File<n>`, `Title<n>`, `Length<n>` keys in any case,
  grouped and ordered by `n`); a negative duration is unknown; relative paths are resolved against the list's
  folder, a `file://` prefix is dropped, URLs and absolute paths are kept. Durations are read with F01's
  `parse_decimal`.
- **`expand(paths)`**: command-line arguments or browser picks into entries: URLs as they are, directories
  searched recursively in name order (16 levels at most, against symlink loops) for `AUDIO_EXTENSIONS` in any case,
  `LIST_EXTENSIONS` files read with `read_list` (PLS by its extension, else M3U), other existing files as they are;
  a missing file or an unreadable list is reported in the error list, not fatal.
- **`format_time`**: `m:ss`, or `h:mm:ss` from an hour, truncated to whole seconds, negative times with a minus.

## Tests

Existing, inline in `src/playlist.rs` (`playlist::tests::`): `next_and_previous_in_order`,
`shuffle_visits_everything_once_starting_after_current`, `edits_keep_the_current_track`,
`m3u_round_trip_and_resolution`, `pls`, `expand_scans_directories_and_reads_lists` and `display_and_time`. Run them
with `PHONOLITE_REQUIRE_MPG123=1 PHONOLITE_REQUIRE_XVFB=1 cargo test -p phonolite --lib -- playlist::tests::`. The
`app` area's tests and `tests/xvfb.rs` drive a playlist through the app.

## Changes

none: imported

## Gate

- **F04-AC-1** — In a list of three, with nothing current, `next(false)` gives the first track, then the second and third; at the end it gives `None` and the third stays current; `next(true)` wraps to the first; `previous` from the first wraps to the last; with `repeat` on, `next(false)` wraps to the first; an empty list's `next(true)` is `None`. *Verify:* `PHONOLITE_REQUIRE_MPG123=1 PHONOLITE_REQUIRE_XVFB=1 cargo test -p phonolite --lib -- --exact playlist::tests::next_and_previous_in_order` passes.
- **F04-AC-2** — Turning shuffle on with track 7 of 20 current puts track 7 first in the play order, and `next(false)` then visits every other track once before it gives `None`; turning shuffle off makes the play order the list's order again. *Verify:* `PHONOLITE_REQUIRE_MPG123=1 PHONOLITE_REQUIRE_XVFB=1 cargo test -p phonolite --lib -- --exact playlist::tests::shuffle_visits_everything_once_starting_after_current` passes.
- **F04-AC-3** — Edits keep the current track: removing an entry before it keeps the same track current, removing the current entry leaves none current; moving the current entry makes its new position current; after `reverse`, `sort_by_title` (by displayed text, so a title `aardvark` sorts after the digit-named files) and `randomize` the same track is current; `sort_by_path` puts the edited list back in path order; `clear` empties the list and leaves none current. *Verify:* `PHONOLITE_REQUIRE_MPG123=1 PHONOLITE_REQUIRE_XVFB=1 cargo test -p phonolite --lib -- --exact playlist::tests::edits_keep_the_current_track` passes.
- **F04-AC-4** — `parse_m3u` skips a leading byte-order mark, comments and blank lines; `#EXTINF:123,Band - Song` gives the next path a duration of 123 and that title, and `#EXTINF:-1,Radio` a title and no duration; a relative path is resolved against the given folder, an absolute path and a URL are kept, and `file:///abs/y.mp3` becomes `/abs/y.mp3`; `to_m3u` of those entries parses back to the same entries; entries added to a playlist get the ids 1, 2, 3, 4, and after the first is removed `index_of(3)` is 1 and `index_of(1)` is `None`. *Verify:* `PHONOLITE_REQUIRE_MPG123=1 PHONOLITE_REQUIRE_XVFB=1 cargo test -p phonolite --lib -- --exact playlist::tests::m3u_round_trip_and_resolution` passes.
- **F04-AC-5** — `parse_pls` groups `File<n>`, `Title<n>` and `Length<n>` by `n` in `n` order whatever the order of the lines, resolves a relative file against the given folder, keeps a URL, takes `Length` −1 as no duration, drops an entry whose `File` is empty, and ignores other keys (`NumberOfEntries`, `Version`). *Verify:* `PHONOLITE_REQUIRE_MPG123=1 PHONOLITE_REQUIRE_XVFB=1 cargo test -p phonolite --lib -- --exact playlist::tests::pls` passes.
- **F04-AC-6** — `expand` keeps its arguments' order; it searches a directory recursively for audio files whatever the case of their extension (`1.mp3`, `2.MP3`, `c/3.mp2`), skipping other files (`notes.txt`); it reads an `.m3u` with paths relative to it; it passes a URL through; and it reports a missing file as one error naming it. *Verify:* `PHONOLITE_REQUIRE_MPG123=1 PHONOLITE_REQUIRE_XVFB=1 cargo test -p phonolite --lib -- --exact playlist::tests::expand_scans_directories_and_reads_lists` passes.
- **F04-AC-7** — `display` is the file name without its extension, a URL as it is, or the title when there is one; `is_url` holds for `http://a` and `https://a` and not for `/a://b` or `://x`; `format_time` gives `0:00`, `1:01` for 61.9 s, `59:59`, `1:01:01` for 3661 s and `-1:15` for −75 s; `total_duration` of a list with one 10 s entry and one unknown is (10, true). *Verify:* `PHONOLITE_REQUIRE_MPG123=1 PHONOLITE_REQUIRE_XVFB=1 cargo test -p phonolite --lib -- --exact playlist::tests::display_and_time` passes.
- **F04-AC-8** — Shuffle's order is random rather than the list's order; a wrap while shuffling starts a new order whose first track is not the last one played; moving another entry across the current one shifts the current index; `sort_by_title` ignores case; `sort_by_path` orders by path rather than by when entries were added; `set_current` ignores an index past the end; `parse_pls` reads its keys in any case; `expand` searches a directory in name order, passes other existing files through and reads `.pls` lists as PLS; `to_m3u` rounds durations to whole seconds; the 16-level depth limit. *Verify:* unpinned (a scratch edit removing the shuffle, the wrap's new order or its swap, the move fix-ups, the lowercasing in `sort_by_title`, the path sort key, the bounds check, the pass-through or the PLS choice, or rounding down, passed the tests; so did matching the PLS keys only as `File`, `Title` and `Length`, the case the test writes; and dropping `expand`'s sort passed with `/tmp` on tmpfs, which lists the test's files in name order already, though it failed with the temporary folder on ext4).

## Risks

- The shuffle test checks that the current track leads, that the order is a permutation and that it is not the
  list's own order from the current track on; an unshuffled order with the current track moved to the front
  passes it too, whatever the seed.
- `expand` touches the file system (it writes and removes a temporary folder in its test); the app calls it on the
  command line's arguments and on the file browser's picks.
- `config` (F05) documents `playlist.m3u` as kept beside `phonolite.conf`, but the app writes and reads it with
  `to_m3u` and `read_list`.
