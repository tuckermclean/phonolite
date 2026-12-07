# A08 — audio-history

| Track | Deps | Unlocks | Size |
|---|---|---|---|
| now | A06, W10, W11 | W12 | S |

**Owns:** `tests/audio_history.rs`
**Resolves:** #1

## Purpose

Issue #1's proposal 4, second after W11 in SPEC.md's order. The pump keeps a second of audio as history
(`history_len` is the rate; `Audio::new` reserves it up front): 44,100 × 4 = 176,400 bytes at 44.1 kHz. The
history serves the visualizer (`window(n)`, `FFT_SIZE` = 512 frames ending at the play position) and the replay
after a pause, which must cover what was written but not yet heard (up to `LEAD`, 300 ms) and what was read ahead
of the writes (less than a chunk). 0.4 s covers both. This node cuts the history to 0.4 s of frames at the pump's
rate, saving about 105 KB at 44.1 kHz.

## Tests

New, in `tests/audio_history.rs` (the `audio` module is public): the pump driven with in-memory sources and
sinks, as `audio::tests` does:
- after more than a second of playback, `window(n)` for n above 0.4 s of frames gives none, and `window(512)`
  gives the 512 frames ending with the last one heard;
- a pause after more than a second of playback, then resume into a new sink: the new sink gets the audio from the
  audible position on, no frame missing or repeated;
- what `Audio::new(44100)` reserves, through the budget test of W10 (`tests/memory.rs`, its ceiling lowered).

The inline `audio::tests` stay as they are and pass.

## Changes

1. `src/audio.rs`: `history_len` is 0.4 s of frames at the rate (rounded up), and `Audio::new` reserves no more
   than that.
2. `tests/memory.rs`: the ceiling lowered by what the shorter history saves.

## Gate

- **A08-AC-1** — After more than a second of playback at 44,100 Hz, `window(n)` gives none for every `n` above 17,640 frames (0.4 s), and `window(512)` gives the 512 frames ending with the last one heard, in order. *Verify:* a test in `tests/audio_history.rs` passes: `PHONOLITE_REQUIRE_MPG123=1 PHONOLITE_REQUIRE_XVFB=1 cargo test --test audio_history`.
- **A08-AC-2** — Pausing after more than a second of playback leaves the audible position where it was heard (within 0.05 s), and resuming into a new sink plays on from there with no frame missing or repeated. *Verify:* a test in `tests/audio_history.rs` passes: `PHONOLITE_REQUIRE_MPG123=1 PHONOLITE_REQUIRE_XVFB=1 cargo test --test audio_history`.
- **A08-AC-3** — The same two hold at 48,000 Hz and at 8,000 Hz (the history is 0.4 s at the pump's rate, not a fixed frame count). *Verify:* a test in `tests/audio_history.rs` passes: `PHONOLITE_REQUIRE_MPG123=1 PHONOLITE_REQUIRE_XVFB=1 cargo test --test audio_history`.
- **A08-AC-4** — The budget test's ceiling (`tests/memory.rs`) is lower than before this node by at least 90,000 bytes (0.6 s × 44,100 × 4 = 105,840, less the allocator's slack), and the test passes. *Verify:* `PHONOLITE_REQUIRE_MPG123=1 PHONOLITE_REQUIRE_XVFB=1 cargo test --test memory` passes, and the diff of `tests/memory.rs` shows the lowered ceiling.
- **A08-AC-5** — The pump's existing tests still pass, pause and replay and the visualizer window included. *Verify:* `PHONOLITE_REQUIRE_MPG123=1 PHONOLITE_REQUIRE_XVFB=1 cargo test -p phonolite --lib -- audio::` passes.
- **A08-AC-6** — The player's visualizer still draws during playback: the end-to-end tests pass. *Verify:* `PHONOLITE_REQUIRE_MPG123=1 PHONOLITE_REQUIRE_XVFB=1 cargo test --test xvfb` passes.

## Risks

- A06-AC-8 (unpinned) says the history holds one second; this node supersedes that clause and leaves the rest of
  A06's criteria as they are.
- The margin is about 60 ms at 44.1 kHz (`LEAD` 300 ms, under a chunk read ahead, 512 frames for the visualizer).
  A later change that raises `LEAD` or the read-ahead must raise the history with it; AC-2 catches a replay that
  falls short.
