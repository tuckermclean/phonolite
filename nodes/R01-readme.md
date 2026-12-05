# R01 — readme

| Track | Deps | Unlocks | Size |
|---|---|---|---|
| done | none | none | S |

**Owns:** `README.md`

## Purpose

Imported from the code. `README.md` says what phonolite is and does, for a user. It has these parts:

- **The opening**: a skinnable MP3 player for X11 that wears classic 2.x skins (`.wsz`), drawn with protolith;
  mpg123 when it is installed, else the built-in decoder; output straight to a PulseAudio or PipeWire server, else
  the first installed of `out123`, `pacat` and `aplay`, else `/dev/dsp` (OSS), and with none of them it says what
  to install. No toolkit, no C libraries, one Rust dependency, `unsafe` in one small module, aimed at a 486. Three
  example command lines (a folder, a skin, `--rate 22050 --fps 10` for a slow machine).
- **What it does**: the three windows that snap within 10 pixels and dock (double size Ctrl+D, always on top
  Ctrl+A, minimize, hiding), classic skins with per-file fallback to the built-in skin and `viscolor.txt`,
  `pledit.txt` and `region.txt` honoured, the built-in skin generated in code, playback (gapless, streams, tags),
  the equalizer with presets, the visualizer (19-bar spectrum or oscilloscope), the playlist (sort, reverse,
  randomize, crop, M3U/PLS, jump to file), dialogs and popup menus from protolith's widgets, and settings kept in
  `~/.config/phonolite/`.
- **How the audio works**: a diagram of decoder → pump → sink; the decoding paragraph (mpg123 by default, else the
  `phonolite-mpeg` crate, minimp3 ported to safe Rust, within one least significant bit of mpg123 on every test
  file; files only, streams need mpg123); the output paragraph (the Pulse native protocol in `src/pulse.rs` first,
  then `out123`, `pacat`, `aplay`, then the exclusive `/dev/dsp`; a failing output hands over to the next from what
  was last heard, and when none works the error lists each one's reason; `--dsp`, `-o` and `--sink` choose
  explicitly); one decoder and one pass over the samples, the equalizer in the decoder's 32 subbands, writes paced
  0.3 s ahead, pause replaying the unheard tail, seek or skip starting a fresh decoder, gapless queueing.
- **Cost**: the i486 build (`tools/build-i486.sh`) at 505 KB under CI's 520 KB budget, the size pass that removed
  147 KB; the built-in decoder at 406× real time on a modern core; a table of 86Box measurements
  (`tools/bench-86box.sh`) on four period CPUs and five kinds of file; a table of CPU shares measured on x86_64 for
  phonolite, mpg123 and out123 at the default profile and at `--rate 22050 --fps 10`; the 798 KB plain x86_64
  release build.
- **Keys** and **Options**: the keyboard bindings (`z x c v b`, `l`, `j`, arrows, `s`/`r`, Ctrl+D, Ctrl+A, Alt+G,
  Alt+E, Ctrl+Q, media keys, Escape) and the command-line options `-s/--skin`, `-o/--output`, `--sink`,
  `--mpg123`, `--decoder`, `--dsp`, `--fps`, `--rate`, `--no-config`.
- **Not (yet) there**: the documented limits and the planned work SPEC.md takes from it (half-rate decoding,
  trimming the encoder's delay and padding, window-shade mode, multi-select and drag to reorder).
- **Development** (AGENTS.md for the rules; protolith as the path dependency `../protolith`) and **License** (MIT
  or Apache-2.0 at the user's option; the embedded Terminus glyphs are OFL-1.1).

## Tests

None. No test, CI step or script reads `README.md`. The behaviour it describes is checked by the tests of the
nodes that own that code; the Cost figures are by-hand measurements (`tools/bench-86box.sh`, B06; CPU ticks over a
playback window), and only the 520 KB budget is checked, by `tools/build-i486.sh` in CI's `i486` job (B02).

## Changes

none: imported

## Gate

- **R01-AC-1** — `README.md` describes phonolite as a skinnable MP3 player for X11 wearing classic 2.x skins, drawn with protolith, decoding through mpg123 when installed and its built-in decoder otherwise, and playing through a PulseAudio or PipeWire server, else the first installed of `out123`, `pacat` and `aplay`, else `/dev/dsp`. *Verify:* unpinned (no test reads the README).
- **R01-AC-2** — Its "What it does" and "How the audio works" sections list the features and the audio path summarized under Purpose (three snapping windows, classic and built-in skins, playback, equalizer, visualizer, playlist, dialogs and menus, settings in `~/.config/phonolite/`; one decoder, one pass, writes paced 0.3 s ahead, failing outputs handing over to the next). *Verify:* unpinned (no test reads the README).
- **R01-AC-3** — Its "Cost" section gives the i486 build as 505 KB under a 520 KB budget, the built-in decoder at 406× real time on one modern core, the 86Box table for the 486DX2-66, Am486DX4-100, Am5x86-133 and Pentium OverDrive 83, and the x86_64 CPU table. *Verify:* unpinned (no test reads the README; the figures are by-hand measurements).
- **R01-AC-4** — Its "Keys" and "Options" sections list the bindings and the nine options summarized under Purpose. *Verify:* unpinned (no test reads the README).
- **R01-AC-5** — Its "Not (yet) there" section lists the equalizer's shared low subband, single selection in the playlist, the shade button not rolling windows up, the playlist drawn in Terminus, no mini-browser, video window, `gen.bmp` windows or skin cursors, a 486DX2 or DX4 not decoding 44.1 kHz MP3 in real time, time following the sink rather than the card, no encoder delay and padding trim, linear resampling, untested intensity stereo, and OSS-only exclusive direct output; "Development" points to AGENTS.md and "License" gives MIT or Apache-2.0 with OFL-1.1 for the Terminus glyphs. *Verify:* unpinned (no test reads the README).

## Risks

- SPEC.md's principle 5 ("docs never outrun the tests") is kept by hand: nothing fails when the README and the
  code disagree. A node that changes a behaviour the README states lists R01 among its deps so it may update the
  file in the same PR.
- Facts here are copied from other nodes' code and measurements (the 0.3 s lead of A06, the 10 px snap of W01,
  the option parsing of W09, the 520 KB budget of B02, the 86Box figures of B06) and go stale silently when those
  change.
- "Options" omits `-h/--help` and `-V/--version`, which `src/main.rs` accepts.
- The audio diagram shows only `out123` and `/dev/dsp` as sinks; the text below it also names the Pulse client,
  `pacat` and `aplay`.
