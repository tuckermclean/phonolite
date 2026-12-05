# R02 — changelog

| Track | Deps | Unlocks | Size |
|---|---|---|---|
| done | none | none | S |

**Owns:** `CHANGELOG.md`

## Purpose

Imported from the code. `CHANGELOG.md` records what changed, one section per version. It has one section,
`0.1.0 — unreleased`, opened by "First version: a classic-skinned mpg123 frontend on protolith.", and a list of
entries added as the work went in: the audio path through mpg123 and the pump; skins (`.wsz` and folders, the
fallback to the built-in skin, `viscolor.txt`, `pledit.txt`, `region.txt`); the built-in skin; the windows; the
visualizer; the playlist; frugal drawing; settings in `$XDG_CONFIG_HOME/phonolite`; the 86Box measurements;
detachable snapping windows and `tools/check-windows.sh`; the PulseAudio client and `tools/check-pulse.sh`; the
decoder as its own crate; the built-in decoder; outputs handing over to the next on failure; `pacat` and `aplay`
as sinks; direct OSS output; the i486 build and its size pass.

AGENTS.md's housekeeping asks that the changelog is updated in the same commit as the change.

## Tests

None. No test, CI step or script reads `CHANGELOG.md`.

## Changes

none: imported

## Gate

- **R02-AC-1** — `CHANGELOG.md` has one version section, `0.1.0 — unreleased`, whose entries cover the audio path, skins, the built-in skin, the windows, the visualizer, the playlist, frugal drawing, settings, the 86Box measurements, snapping windows, the PulseAudio client, the decoder crate, the built-in decoder, output fallback, `pacat` and `aplay`, direct OSS output and the i486 build. *Verify:* unpinned (no test reads the changelog).

## Risks

- The entries are history kept in the order they were added, so earlier figures stand beside later ones: the
  i486 entry gives 423 KB under a 440 KB budget (468 KB and 480 KB with the built-in decoder and direct output),
  while `tools/build-i486.sh` now holds 520 KB and README.md gives 505 KB; the opening line and the audio entry
  describe an mpg123 frontend, which the later built-in decoder entry widens.
- Nothing checks that a change updates the changelog. A node whose change belongs in it lists R02 among its deps
  so it may edit the file in the same PR.
