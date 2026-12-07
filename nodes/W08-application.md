# W08 — application

| Track | Deps | Unlocks | Size |
|---|---|---|---|
| done | A03, A07, F04, F05, S01, S02, S03, S04, W01, W02, W03, W04, W05, W06, W07 | W09, W10, W11, W12, W13 | L |

**Owns:** `src/app/mod.rs`, `tests/xvfb.rs`

## Purpose

Imported from the code. `src/app/mod.rs` (the `app` module) is the running application. It has three borderless
windows: the main window (shaped by the skin's region), the equalizer and the playlist. It also has popup menus
(W03) and one dialog at a time (W07). Behind them are A07's player, F04's playlist, F05's settings and S04's skin.
It declares the `app` submodules (W01 to W07). `tests/xvfb.rs` runs it end to end on a real X server.

- **`Options`**: the skin to wear (over the saved one), A07's `Decoding` and outputs, frames per second, the
  files, folders, playlists or URLs to play (replacing the saved playlist), and the settings folder (`None` keeps
  nothing).
- **Starting** (`App::new`): F05's settings are loaded, and the equalizer starts flat unless AUTO was on. The skin
  comes from `Options`, else the settings. When it fails to load, the built-in skin (S03) is worn with the error as
  the message, and the setting is dropped. The player starts with the saved volume, balance and equalizer. Files on
  the command line replace the playlist and start playing; otherwise the saved `playlist.m3u` and its current
  entry come back. Then the three windows are created, borderless, with the class `phonolite`/`Phonolite`, a 32×32
  icon, always on top as saved, the equalizer and playlist shown as saved and marked transient for the main window.
- **Placement** (`placement`): on a first run the windows are centered on the screen, stacked and docked (the shown
  ones first, then the hidden), and from the top when the screen is too short. Saved places are kept as long as the
  main window would still be on the screen: more than 8 pixels of it visible horizontally, and its top between −8
  and 8 pixels short of the screen's bottom. Otherwise all three go back to the first-run places. For 2 s after
  windows are mapped (`SETTLE`), a window the window manager put elsewhere is moved back. After that, a move by
  anyone else stands, and the app reads the windows' real places before it drags or saves.
- **Moving** (W01): the main window's title bar drags everything docked to it, directly or through others. Another
  window goes alone, leaving its group. Both snap. Double size keeps the windows docked to the main one docked, at
  twice the offsets. A new playlist height moves a window docked under the playlist.
- **Events** (`handle`, `key`): a popup gets its window's events, and Escape closes it. So does a click in one of the
  windows, or, once it has been open 300 ms, the focus being on none of phonolite's windows. A dialog gets its own
  events, and its outcome is carried out: add (playing the first added when the dialog asks), add a URL (the same), wear
  a skin (keeping the current one, with a message, when it fails), load a list (stopping playback and replacing the
  list), save a list (adding `.m3u` when there is no extension), or play an entry. The last folder browsed is
  remembered. The panes get pointer events scaled to 1× (W02's `local`), and their actions are carried out. The keys: z
  x c v b for previous, play, pause, stop and next; l and j for the add and jump dialogs; s and r for shuffle and
  repeat; Left and Right seek 5 s; Up and Down change the volume by 5 (Mute sets 0); Ctrl+D double size; Ctrl+A always
  on top; Ctrl+Q quit; Alt+G and Alt+E show or hide the equalizer and the playlist; and the media keys. The playlist
  takes its own navigation keys while it has the keyboard. Play resumes when paused, restarts when playing, and when
  stopped plays the selected entry, else the current, else the first, or opens the add dialog for an empty list. Closing
  the main window quits.
- **Playback news** (`handle_updates`): a track heard moves the playlist's current entry and resets the title's scroll.
  What the decoder learns (A07's tags, the length) goes into the entry and the window title (`n. name - phonolite`).
  `NeedNext` enqueues the next entry, without a gap. After five errors in a row it stops with `too many errors in a row:
  stopped`; a second of playing resets the count. Messages show in the title for 5 s. Those said after the start also go
  in full to stderr; the start's skin and file errors and a skin's fallback note do not.
- **Frames** (`timeout`, `tick`, `render`, `step`): a frame comes at the frame rate while playing (1 to 100 fps).
  While paused it is every 250 ms. A message, an open menu or a settling window asks for one every 50 ms (or
  the frame period, if longer), and so, when stopped, does a falling spectrum or a title too long to fit. When stopped and idle it waits for an event (at most 1 s in `step`). The title
  scrolls 20 pixels a second whatever the frame rate. The main window redraws fully only when `look` (W04) changed
  or an event reached it, else only the visualizer and the title. The equalizer and playlist redraw only when an
  event reached them or what they show changed. Only the changed 8-row bands' spans are sent (W02's
  `damage_rows`), scaled 2× at double size. The skin's region shapes the main window when the server has the SHAPE
  extension.
- **Saving** (`save`, on drop): the windows' places, the playing entry and F05's settings are saved, along with
  the playlist as `playlist.m3u` in the settings folder.
- **For tests**: `render_all` draws a pane from scratch, `frame` is what was last sent, plus `bounds`, `window`,
  `is_shown`, `scale_factor`, `skin`, `marquee`, `popup_open` and `dialog_kind`.

## Tests

Existing:
- inline in `src/app/mod.rs` (`app::tests::`): `first_run_stacks_the_windows_docked_in_the_middle` and
  `saved_places_are_kept_unless_the_main_window_would_be_lost`, which are pure. Run them with
  `PHONOLITE_REQUIRE_MPG123=1 PHONOLITE_REQUIRE_XVFB=1 cargo test -p phonolite --lib -- app::tests::`.
- `tests/xvfb.rs`: `plays_and_the_screen_keeps_up`, `hiding_windows_unmaps_them`,
  `windows_snap_off_and_back_on_and_docked_ones_follow_the_main_window`,
  `a_run_of_bad_files_stops_instead_of_spinning`, `region_txt_shapes_the_window`,
  `window_places_survive_a_restart` and `a_window_placed_elsewhere_at_the_start_is_put_back`. Each starts its own
  Xvfb (800×1000, 24-bit) and runs the app in-process with mpg123 (A02) and out123 (`-o sleep`, except
  `region_txt_shapes_the_window`, which uses out123's default output). `plays_and_the_screen_keeps_up` plays tones
  made with D01's `testsignal`. The file's `assert_on_screen` checks that every shown window's pixels on the server
  equal the last frame (scaled), and that the last frame equals a from-scratch render, except where things move with
  the clock. Without Xvfb or mpg123 a test skips, unless `PHONOLITE_REQUIRE_XVFB` or `PHONOLITE_REQUIRE_MPG123` is
  set, as in the gate. `region_txt_shapes_the_window` also skips without `xwininfo` (CI installs `x11-utils`). Run
  them with `PHONOLITE_REQUIRE_MPG123=1 PHONOLITE_REQUIRE_XVFB=1 cargo test --test xvfb`.

## Changes

none: imported

## Gate

- **W08-AC-1** — On a first run on a 1024×768 screen, the main window, equalizer and playlist (275×116, 275×116, 275×232) are placed at (374, 152), (374, 268) and (374, 384); with the equalizer hidden, the playlist goes under the main window (374, 326) and the equalizer below it (374, 558); on a 640×400 screen the main window is at (182, 0). *Verify:* `PHONOLITE_REQUIRE_MPG123=1 PHONOLITE_REQUIRE_XVFB=1 cargo test -p phonolite --lib -- --exact app::tests::first_run_stacks_the_windows_docked_in_the_middle` passes.
- **W08-AC-2** — Saved places (10, 20) and (600, 20) are kept and a missing one takes its first-run place; places from a bigger screen, off this one, all go back to the first-run places; a main window at (−200, 100), partly off the left edge, is kept. *Verify:* `PHONOLITE_REQUIRE_MPG123=1 PHONOLITE_REQUIRE_XVFB=1 cargo test -p phonolite --lib -- --exact app::tests::saved_places_are_kept_unless_the_main_window_would_be_lost` passes.
- **W08-AC-3** — On Xvfb, two tagged 1.2 s tones given on the command line play at once and the title shows `Tester - Song 0` from the tags; after 0.6 s of playing (about 20 frames at 30 fps) every shown window's pixels on the server equal its last frame, and that frame equals a from-scratch render outside what moves with the clock (so the main window's and the playlist's skipped redraws really were unchanged); the same holds once the second song is heard; Ctrl+D makes the scale 2 and the windows show the frames scaled 2×; at the end playback is stopped. *Verify:* `PHONOLITE_REQUIRE_MPG123=1 PHONOLITE_REQUIRE_XVFB=1 cargo test --test xvfb -- --exact plays_and_the_screen_keeps_up` passes.
- **W08-AC-4** — Clicking the main window's EQ and PL toggles hides both windows and the server has them unmapped, and the main window stays 275×116; clicking EQ again maps it (viewable), and every shown window's pixels equal its last frame. *Verify:* `PHONOLITE_REQUIRE_MPG123=1 PHONOLITE_REQUIRE_XVFB=1 cargo test --test xvfb -- --exact hiding_windows_unmaps_them` passes.
- **W08-AC-5** — On an 800×1000 screen the first run stacks the windows docked in the middle; the equalizer dragged by its title bar away from every edge goes exactly where dragged; dragged back to 6 px from the main window's right side it snaps there, tops aligned; dragging the main window carries the equalizer docked to it but not the playlist; the playlist dragged to 5 px from the screen's left edge snaps to it, and dragged near under the main window snaps there, aligned; then all three move together; Ctrl+D keeps the equalizer and playlist docked at twice their offsets. *Verify:* `PHONOLITE_REQUIRE_MPG123=1 PHONOLITE_REQUIRE_XVFB=1 cargo test --test xvfb -- --exact windows_snap_off_and_back_on_and_docked_ones_follow_the_main_window` passes.
- **W08-AC-6** — Twelve URLs that fail at once are tried one after another until too many errors in a row; then the title says `too many errors in a row` and playback stays stopped for 2 s, the current entry one of the first eight. *Verify:* `PHONOLITE_REQUIRE_MPG123=1 PHONOLITE_REQUIRE_XVFB=1 cargo test --test xvfb -- --exact a_run_of_bad_files_stops_instead_of_spinning` passes.
- **W08-AC-7** — A skin folder holding only `region.txt` with a 200×100 triangle shapes the main window: `xwininfo -shape` reports the shape's extents as `199x100+0+0`. *Verify:* `PHONOLITE_REQUIRE_MPG123=1 PHONOLITE_REQUIRE_XVFB=1 cargo test --test xvfb -- --exact region_txt_shapes_the_window` passes.
- **W08-AC-8** — With a settings folder, the playlist window dragged elsewhere is where it was after the app is dropped (saving) and started again, as are the other two, and every window's pixels equal its last frame. *Verify:* `PHONOLITE_REQUIRE_MPG123=1 PHONOLITE_REQUIRE_XVFB=1 cargo test --test xvfb -- --exact window_places_survive_a_restart` passes.
- **W08-AC-9** — Just after the start, the equalizer moved to (0, 0) by another client is put back where the app placed it; once the windows have settled (2.5 s later), a move by another client to (5, 6) stands. *Verify:* `PHONOLITE_REQUIRE_MPG123=1 PHONOLITE_REQUIRE_XVFB=1 cargo test --test xvfb -- --exact a_window_placed_elsewhere_at_the_start_is_put_back` passes.
- **W08-AC-10** — The next button skips to the next track; `NeedNext` enqueues the next entry; a track heard becomes the playlist's current entry and resets the title's scroll; it gives up after exactly five errors in a row, and a second of playing resets the count; a saved main window place is kept only within all four 8-pixel margins; a frame that does not redraw the main window in full redraws and sends its visualizer and title; a window shown again is redrawn in full; double size keeps a hidden window's place docked too; windows are held for 2 s (`SETTLE`); the keys (x plays, the media Play key plays only when stopped, the others); the popup, once open 300 ms, closes when none of phonolite's windows has the focus, and menus stay on the screen; a saved list gets `.m3u` and the settings folder's list is `playlist.m3u`; loading a list stops playback; messages last 5 s; the window title is `n. name - phonolite`; Play while playing restarts the track; idle and stopped, the loop waits for an event; a skin that fails at the start is dropped from the settings, and a skin with fallbacks says so; a new playlist height moves a window docked under it; the equalizer redraws only when it changed; the visualizer cycles its mode; Quit quits; the equalizer starts flat unless AUTO was on; a new dialog takes the focus; the frame rate is clamped to 1–100. *Verify:* unpinned (scratch edits making the next button do nothing, enqueueing nothing on `NeedNext` (the next button reaches the second song), leaving the current entry or the title's scroll alone on a track change, giving up after 4, 6, 7 or 8 errors, never resetting the count, dropping any one of the four margin checks, not drawing the visualizer or not sending the title's band on such frames, not redrawing a window shown again, ignoring hidden windows when doubling, a `SETTLE` of 100 ms, x pausing, the media Play key always playing, never closing a popup on focus loss, not keeping menus on screen, no `.m3u`, saving to another name, not stopping on load, 50 s messages, a bare title, Play doing nothing while playing, a 50 ms idle wait, keeping a failed skin's setting, no fallback message, not moving a docked window on resize, redrawing the equalizer only on events, a fixed visualizer mode, Quit doing nothing, keeping the equalizer without AUTO, no focus for dialogs, and a clamp to 1000 fps each passed every test in `tests/xvfb.rs`).

## Risks

- Issue #1's memory proposals 1, 3 and 5 change this file: one canvas per window instead of `canvas` and `shown`
  (with W02's `damage_rows`), no canvases for hidden windows, and double size scaled at present time instead of a
  2× `scaled` canvas per window.
- `tests/xvfb.rs` runs in real time against real processes (Xvfb, mpg123, out123). Races show only under load,
  hence the gate's stress loop.
- The Xvfb tests have no window manager. How real ones place, move and decorate the windows is checked by hand
  with `tools/check-windows.sh` (AGENTS.md: after touching window creation, moving or showing).
- `tests/xvfb.rs` imports A02's `engine::Mpg123`, A07's `player` and D01's `testsignal` (through W09's re-export in
  `src/lib.rs`), and reaches the app through the library W09 declares. These are test imports, not deps; a change
  there can break these tests.
- Much of the application (most keys, the menus' contents, the dialogs' outcomes, the popups' closing, messages,
  the redraw caching of the equalizer and playlist) is only partly tested; see the unpinned criteria.
