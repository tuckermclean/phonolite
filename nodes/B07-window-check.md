# B07 — window-check

| Track | Deps | Unlocks | Size |
|---|---|---|---|
| done | B01, W09 | none | S |

**Owns:** `tools/check-windows.sh`

## Purpose

Imported from the code. `tools/check-windows.sh [ROUNDS]` checks the detachable, snapping windows with a real
pointer on a real X server, by hand, after a change to `src/app/snap.rs` or to how windows are made, moved or shown
(SPEC.md's principle 7; AGENTS.md asks a node's PR to record its result).

It builds the release binary on the host, then in a throwaway Debian trixie container (podman) installs Xvfb,
xdotool, x11-utils and the window managers, and runs, for `ROUNDS` rounds (default 3), once with no window manager
and once under each of twm, openbox, IceWM, Fluxbox and xfwm4 (`WMS` picks a subset), each on its own Xvfb display
at 1024x768 and within 60 seconds:

1. start `phonolite --no-config` with an empty `HOME` and expect the three windows (`phonolite`,
   `phonolite equalizer`, `phonolite playlist`, read with `xwininfo`) stacked and docked at 374,152, 374,268 and
   374,384;
2. drag the equalizer by its title bar 300 px left and 200 px down: it alone moves, to 74,468;
3. drag it back to 5 px right of the main window and 4 px low, inside the 10 px snap: it lands at 649,152, beside
   the main window with the tops aligned;
4. drag the main window by 150 px left and 100 px up: it carries the equalizer (224,52 and 499,52) and leaves the
   playlist at 374,384.

A mismatch prints the window manager, the step and the positions found, and the run fails; every pass prints
`<wm>: ok`.

## Tests

None. The script needs podman and the network; `tests/xvfb.rs` (W08) checks the windows without a pointer or a
window manager.

## Changes

none: imported

## Gate

- **B07-AC-1** — Under no window manager and under twm, openbox, IceWM, Fluxbox and xfwm4, for each round, the script checks the four layouts above (first run docked at 374,152 / 374,268 / 374,384; the equalizer pulled off to 74,468; snapped to 649,152; carried with the main window to 224,52 / 499,52 with the playlist left at 374,384) and exits non-zero at the first mismatch or timeout, naming the window manager. *Verify:* unpinned (needs podman and the network; not run here).

## Risks

- The positions are absolute numbers for a 1024x768 screen and the windows' current sizes and first-run placement
  (W08), and the snap distance of W01; a change to any of them changes the expected positions here. The script
  runs only W09's binary, built through B01's manifest, so W01 and W08 are not deps; W09 depends on W08, which
  depends on W01.
- It waits with fixed sleeps (1 s after starting Xvfb; up to 3 s polling for a window manager, then 3 s more
  whether or not one announced itself; 3 s after starting phonolite; 0.4 s after a drag), so a slow
  machine can fail it without a bug.
- The container installs whatever Debian trixie ships at the time, by tag; it is not reproducible.
