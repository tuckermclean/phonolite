# A02 — mpg123-engine

| Track | Deps | Unlocks | Size |
|---|---|---|---|
| done | A01, A06, D01 | A07, D02, W08, W09 | S |

**Owns:** `src/engine.rs`

## Purpose

Imported from the code. `src/engine.rs` (the `engine` module) runs mpg123 as the decoder, one process per track
(a fresh process is the only way to drop what is already in its pipe).

- **`Mpg123`**: the program (default `mpg123` on `PATH`), extra arguments, and the output rate (default
  `audio::RATE`, 44.1 kHz; 22050 halves the work). `Engine::spawn` adds `-R --remote-err -s --stereo -e s16 -r
  <rate>`: remote mode with its replies on stderr and raw stereo 16-bit samples on stdout. A program that cannot
  be run is an error naming it.
- **Replies**: a thread reads stderr line by line; lines starting with `@` are parsed by A01's `remote::parse` and
  handed over through a channel (`try_recv`, `recv_timeout`); `notify` (a `Notify`, typically protolith's waker)
  is called for each, except `Progress` and `Other`. Other lines are mpg123 complaining: the last is kept
  (`stderr_tail`). When stderr closes, `has_exited` turns true and a last `Error` says `mpg123 exited`, with that
  last line when there is one.
- **Audio**: `take_audio` hands over stdout once, for A06's pump.
- **Commands**: `send` writes a command's line (refusing a path with a line break) and fails once mpg123 is gone;
  `finish` sends `QUIT` and closes stdin, so mpg123 exits once its audio has been read; `kill` (and dropping the
  engine) kills the process, abandoning its pipe.
- `read_all` reads a pipe to its end (for tests and tools).

Its test module also holds helpers other modules' tests use: `have_mpg123` (panics when
`PHONOLITE_REQUIRE_MPG123` is set and mpg123 cannot run), `scratch` (a temporary directory per test) and
`wait_for`. D02's tests use `scratch`, A07's use `have_mpg123` and `scratch`, and only this module uses `wait_for`.
`notify`'s type `Notify` is D02's too, so D02 depends on A02; A02's default rate is A06's `audio::RATE`, so A02
depends on A06.

## Tests

Existing, inline in `src/engine.rs` (`engine::tests::`): `plays_reports_and_ends` and
`errors_and_exit_are_reported`. Both need mpg123 (they pass silently without it unless `PHONOLITE_REQUIRE_MPG123` is
set, as the gate sets it) and build their input with D01's `testsignal`. Run them with
`PHONOLITE_REQUIRE_MPG123=1 PHONOLITE_REQUIRE_XVFB=1 cargo test -p phonolite --lib -- engine::tests::`.

## Changes

none: imported

## Gate

- **A02-AC-1** — Spawned with the defaults and told to load a 0.5 s Layer I tone at 48 kHz with an ID3v2 tag, mpg123 reports `Ready`, the tag's title and artist as `Tag`s, a `Stream` of 48000 Hz, Layer 1, two channels, progress whose last line totals 0.5 s (within 0.02 s), then `State(Ended)` and `State(Stopped)`; `notify` has been called at least three times by then; `take_audio` gives the audio once (a second call gives none), and that audio is 44.1 kHz stereo 16-bit (22050 to 22349 frames) with a peak above 10000. *Verify:* `PHONOLITE_REQUIRE_MPG123=1 PHONOLITE_REQUIRE_XVFB=1 cargo test -p phonolite --lib -- --exact engine::tests::plays_reports_and_ends` passes.
- **A02-AC-2** — Loading a file that does not exist gives an `Error`; sending a path with a line break fails; after `QUIT`, a last `Error` starting with `mpg123 exited` arrives and `has_exited` is true; spawning a program that does not exist fails. *Verify:* `PHONOLITE_REQUIRE_MPG123=1 PHONOLITE_REQUIRE_XVFB=1 cargo test -p phonolite --lib -- --exact engine::tests::errors_and_exit_are_reported` passes.
- **A02-AC-3** — `Progress` and `Other` messages do not call `notify`; lines on stderr that do not start with `@` are kept as `stderr_tail` and named in the exit message; `send` fails once `kill` or `finish` has closed stdin; `kill` and dropping the engine kill the process; the extra arguments come before the fixed ones. *Verify:* unpinned.

## Risks

- The tests need mpg123 (1.32.10 is what A01's lines were copied from) and a few seconds of real time; their
  `wait_for` gives up after 10 s.
- mpg123 replies on stderr so stdout can carry audio (AGENTS.md's hard-won lessons); a library on stderr
  complaining without `@` is taken as the reason for an exit.
- One process per track is deliberate: the pipe (about 0.37 s) cannot be shrunk without `fcntl`, so a flush
  kills the process.
