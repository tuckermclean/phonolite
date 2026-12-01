# W01 — window-snapping

| Track | Deps | Unlocks | Size |
|---|---|---|---|
| done | none | B07, W08 | S |

**Owns:** `src/app/snap.rs`

## Purpose

Imported from the code. `src/app/snap.rs` (the `app::snap` module) is the geometry of docking and snapping, the way
classic players do it, with no X11 in it. The application (W08) moves its windows itself, and asks this module
where a dragged window lands and which windows move with the main one.

- **`Bounds`**: a window's place on the screen (`x`, `y`, `w`, `h`), with `right` and `bottom` one past its edges
  and `at` to move it.
- **`docked(a, b)`**: the two share an edge. They touch side by side and overlap vertically, or touch top to bottom
  and overlap horizontally. Corner to corner is not docked, and neither is a one-pixel gap.
- **`group(windows, start)`**: the windows reachable from `start` through shared edges, `start` first, then in the
  order found. A `None` entry (a hidden window) docks nothing, so it breaks a chain.
- **`snap(moving, others, screen)`**: how far to nudge the windows being dragged together so that they snap. On each
  axis it takes the smallest adjustment of at most `SNAP` (10) screen pixels. That adjustment puts an edge of a moving
  window on an edge of another window: side by side, or aligned (left with left, top with top, and so on). It only
  counts when the two windows are less than `SNAP` apart along the other axis (or overlap on it). It may also put the
  edge on an edge of the screen. Every moving window counts, so a docked group snaps by whichever member is nearest.

## Tests

Existing, inline in `src/app/snap.rs` (`app::snap::tests::`): `docking_is_sharing_an_edge`,
`groups_follow_chains_of_edges`, `snaps_to_edges_and_alignment` and
`a_docked_group_snaps_by_whichever_member_is_nearest`. They are pure: no X server, no files. Run them with
`PHONOLITE_REQUIRE_MPG123=1 PHONOLITE_REQUIRE_XVFB=1 cargo test -p phonolite --lib -- app::snap::tests::`.
W08's `tests/xvfb.rs` drags real windows through these functions
(`windows_snap_off_and_back_on_and_docked_ones_follow_the_main_window`).

## Changes

none: imported

## Gate

- **W01-AC-1** — `docked` holds, both ways, for the main window (100, 100, 275×116) and a window right under it; it holds for a window to its right overlapping it vertically and for one to its left; a window corner to corner with it, or one pixel below where it would dock, is not docked. *Verify:* `PHONOLITE_REQUIRE_MPG123=1 PHONOLITE_REQUIRE_XVFB=1 cargo test -p phonolite --lib -- --exact app::snap::tests::docking_is_sharing_an_edge` passes.
- **W01-AC-2** — `group` follows chains of shared edges: with the equalizer under the main window and the playlist under the equalizer it is `[0, 1, 2]`, and with the playlist beside the main window instead too; with the equalizer hidden (`None`) the playlist under where it was is not reached (`[0]`). *Verify:* `PHONOLITE_REQUIRE_MPG123=1 PHONOLITE_REQUIRE_XVFB=1 cargo test -p phonolite --lib -- --exact app::snap::tests::groups_follow_chains_of_edges` passes.
- **W01-AC-3** — With the main window at (100, 100) on a 1024×768 screen, a 275×116 window dropped at (106, 222) lands at (100, 216), docked under it and aligned; at (381, 104) it lands at (375, 100), beside it with the tops aligned; 7 px left of its left side it snaps there on x while y, far from any edge, stays; at (500, 500) it stays. On the screen's edges it snaps 7 px from the left, 9 px from the bottom (not 11), 4 px past the right and 5 px above the top. At (381, 400), far below the main window, it does not snap sideways to it; and with another window at (380, 400, 100×100) present, dropped at (108, 219) it lands at (100, 216). *Verify:* `PHONOLITE_REQUIRE_MPG123=1 PHONOLITE_REQUIRE_XVFB=1 cargo test -p phonolite --lib -- --exact app::snap::tests::snaps_to_edges_and_alignment` passes.
- **W01-AC-4** — Every one of the windows dragged together counts for snapping: the main window with the equalizer docked under it, the equalizer 4 px below the screen's bottom, are moved by (0, −4); with a window outside the group 6 px to the main window's right, by (6, −4). *Verify:* `PHONOLITE_REQUIRE_MPG123=1 PHONOLITE_REQUIRE_XVFB=1 cargo test -p phonolite --lib -- --exact app::snap::tests::a_docked_group_snaps_by_whichever_member_is_nearest` passes.
- **W01-AC-5** — On each axis the smallest adjustment wins, and between two equally small ones the first found; a window `SNAP` or more to the side of another does not snap its top or bottom to that window's. *Verify:* unpinned (scratch edits keeping the first adjustment found within `SNAP`, the largest, or the last of equals each passed every `app::` test and every test in `tests/xvfb.rs`; dropping the nearness check before vertical snapping passed W01's tests, which check it only for sideways snapping).

## Risks

- The snapping rules are the classic players' as the module's doc comment states them; the window managers phonolite
  runs under move windows their own way too, which `tools/check-windows.sh` checks by hand (AGENTS.md: run it after
  touching this file).
- `snap` measures in screen pixels, so at double size the windows' bounds must already be scaled (W08 passes them
  scaled).
