# A06 — audio-pump

| Track | Deps | Unlocks | Size |
|---|---|---|---|
| done | none | A02, A07, A08, S01, W09 | M |

**Owns:** `src/audio.rs`

## Purpose

Imported from the code. `src/audio.rs` (the `audio` module) is the audio path between the decoders and the sound
sink: one decoder's output (a `Source`, any `Read`) passes through a pump thread to the sink (a `Sink`, any
`Write`), which applies volume and balance and keeps the last second for the visualizer and for replay after a
pause. There is no second decoder: on a 486 the decode is the expensive part, and it happens once. The format is
fixed for a session: stereo, signed 16-bit little-endian, at the session's rate (`RATE`, 44.1 kHz, unless chosen
otherwise).

- **Pacing**: writes run at most `LEAD` (0.3 s) ahead of the estimated play position (a clock anchored when the
  sink first takes data), so a volume change is heard within `LEAD`. When the sink falls behind, the clock is
  re-anchored at what was written. It reads up to a chunk (1024 frames) at a time, and starts a read only while
  less than a chunk of what it read is unwritten.
- **Gapless**: `queue` adds a source to follow the current one; its frames follow the last one's without a gap,
  and `Snapshot::starts` records the global frame where each began, `finished` the sources read to their end.
- **Pause and resume**: `pause` rewinds what was written to what was heard and drops the sink (the caller kills
  its process); `resume` writes from there to a new sink. **`flush`** drops every source and everything not yet
  heard, and the sink. **`close_sink`** lets the sink play out what it holds (the end of the music).
- **Gain**: `set_gain` sets 16.16 gains per channel (`UNITY` is 1 << 16), applied as samples go out, clamped to
  16 bits.
- **Snapshot**: what is audible, the sources begun and finished, the current one, how many are queued, frames read
  and written, and whether the sink failed (`notify` is called when it fails and when a source ends);
  `drained` says everything read has been heard and nothing more is coming. `forget` drops an ended source's
  records. **`window(n)`**: the `n` frames ending at the play position, mixed to mono, or none when they are not
  in the history.

## Tests

Existing, inline in `src/audio.rs` (`audio::tests::`): `passes_samples_through_paced_by_the_clock`,
`gain_scales_each_channel`, `queued_sources_follow_without_a_gap`,
`pause_rewinds_to_what_was_heard_and_resume_replays_it`, `flush_drops_the_rest`,
`the_visualizer_window_ends_at_the_play_position` and `a_failing_sink_is_reported`. They feed a ramp (frame `i`
holds `(i, -i)`) into a recording sink, in real time. A07's tests run the pump under the player. Run them with
`PHONOLITE_REQUIRE_MPG123=1 PHONOLITE_REQUIRE_XVFB=1 cargo test -p phonolite --lib -- audio::tests::`.

## Changes

none: imported

## Gate

- **A06-AC-1** — One second of audio passes through whole and in order; at 0.1 s no more than 0.1 s plus `LEAD` (and a chunk, with 2000 frames' slack) has been written; draining it takes at least 0.6 s; afterwards the snapshot shows the source begun at frame 0 and finished. *Verify:* `PHONOLITE_REQUIRE_MPG123=1 PHONOLITE_REQUIRE_XVFB=1 cargo test -p phonolite --lib -- --exact audio::tests::passes_samples_through_paced_by_the_clock` passes.
- **A06-AC-2** — Each channel is scaled by its own 16.16 gain: half on the left halves its samples, zero on the right silences it. *Verify:* `PHONOLITE_REQUIRE_MPG123=1 PHONOLITE_REQUIRE_XVFB=1 cargo test -p phonolite --lib -- --exact audio::tests::gain_scales_each_channel` passes.
- **A06-AC-3** — A second queued source follows the first with no frame missing or repeated, and the snapshot's `starts` give each source's first global frame (0 and 3001). *Verify:* `PHONOLITE_REQUIRE_MPG123=1 PHONOLITE_REQUIRE_XVFB=1 cargo test -p phonolite --lib -- --exact audio::tests::queued_sources_follow_without_a_gap` passes.
- **A06-AC-4** — Pausing after 0.2 s leaves the audible position at about 0.2 s (within 0.05 s), behind what the first sink was sent; the position stays still while paused; resuming into a new sink writes from exactly the frame heard to the end, so the frames heard plus those resumed are the whole source. *Verify:* `PHONOLITE_REQUIRE_MPG123=1 PHONOLITE_REQUIRE_XVFB=1 cargo test -p phonolite --lib -- --exact audio::tests::pause_rewinds_to_what_was_heard_and_resume_replays_it` passes.
- **A06-AC-5** — After a flush no source is current or queued and frames read and written equal the audible position; a source queued afterwards to a new sink plays alone, from its first frame, begun at that position. *Verify:* `PHONOLITE_REQUIRE_MPG123=1 PHONOLITE_REQUIRE_XVFB=1 cargo test -p phonolite --lib -- --exact audio::tests::flush_drops_the_rest` passes.
- **A06-AC-6** — `window(512)` gives the 512 frames ending with the last one heard, in order; before anything has been heard it gives none. *Verify:* `PHONOLITE_REQUIRE_MPG123=1 PHONOLITE_REQUIRE_XVFB=1 cargo test -p phonolite --lib -- --exact audio::tests::the_visualizer_window_ends_at_the_play_position` passes.
- **A06-AC-7** — A sink whose writes fail sets the snapshot's `sink_failed` and calls `notify`. *Verify:* `PHONOLITE_REQUIRE_MPG123=1 PHONOLITE_REQUIRE_XVFB=1 cargo test -p phonolite --lib -- --exact audio::tests::a_failing_sink_is_reported` passes.
- **A06-AC-8** — `window` mixes the two channels to mono by their average; the history holds one second; a read starts only while less than a chunk read is unwritten; a sink that falls behind re-anchors the clock; a write that a pause or flush overtook does not count; a partial frame is carried to the next read; samples beyond 16 bits are clamped; `close_sink`, `forget` and `drained` behave as the Purpose says; dropping the pump stops its thread without waiting for it. *Verify:* unpinned.

## Risks

- The tests run in real time and assert timings (pacing, the 0.2 s pause) with margins; a slow or loaded machine
  can make them flaky, and CI's stress loop runs them with 16 test threads on purpose.
- The pump is a single thread under one mutex and condition variable; the player (A07) and the visualizer read
  its state from other threads.
- The visualizer's history and the replay after a pause share the one-second history; issue #1 (idle memory)
  plans to cut it to 0.4 s (SPEC.md, its proposal 4).
