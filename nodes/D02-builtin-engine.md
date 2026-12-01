# D02 — builtin-engine

| Track | Deps | Unlocks | Size |
|---|---|---|---|
| done | A01, A02, D01 | A07 | M |

**Owns:** `src/builtin.rs`

## Purpose

Imported from the code. `src/builtin.rs` (the `builtin` module) is the built-in decoder as an engine: what the
player uses when mpg123 is not installed (`Decoding::Builtin` in `src/player.rs`). `Engine::start(path, offset,
rate, eq, notify)` spawns a thread that reads the file in pieces (a 16 KB window) and decodes it with D01's
`Decoder`, and it returns the engine and a `PcmReader`, a pipe-like `Read` over 16-bit little-endian stereo at the
session's `rate`. The engine speaks mpg123's `remote::Message`s, so the player cannot tell the two apart: a
`Tag` per tag field, `State(Playing)`, `Stream` (MPEG version, layer, rate, mode, channels, bitrate, VBR), one
`Progress` with the start offset and the length left, and at the natural end `State(Ended)` then
`State(Stopped)`; a failure ends the stream with one `Error` (messages and PCM already sent stay sent).

- **Probing** (`probe`): an ID3v1 tag (the last 128 bytes, `parse_id3v1`, given as the `id3v1` field mpg123
  sends, its fields joined by U+001F) and an ID3v2 tag at the start (`parse_id3v2`: v2.2, v2.3 and v2.4, Latin-1,
  UTF-16 with or without a BOM and UTF-8 text; title, artist, album, year and genre; at most 256 KB of the tag is
  read) are read and kept out of the audio, v2's fields first. A Xing or Info header in the first frame
  (`parse_xing`) gives the frame count, the seek table and the VBR flag, and that frame is not played.
- **Length**: from the Xing/Info frame count, else from the bytes and the first frame's bitrate.
- **Seeking**: a start offset, clamped to the length, starts reading at the Xing seek table's position, else at
  the same fraction of the audio bytes, with the decoder reset.
- **Output**: mono is doubled into both channels; a file whose rate differs from the session's is resampled
  linearly (`Resampler`). PCM goes out in chunks of at least 4 KB (the last may be shorter) through a channel two
  chunks deep; when the reader is dropped the thread stops at its next send.
- **Commands**: `send` applies mpg123's `EQ` command (channel 1, 2 or 3 for both, subband, gain) to the gains
  the decoder uses from the next frame on (flat gains are passed as none); other commands have no effect here.
  `kill` (and dropping the engine) stops the thread before its next frame (a thread blocked on a full PCM
  channel first waits for the reader to read or be dropped); `has_exited` says it has ended.
- **Errors**: a URL is refused ("streams need mpg123"), a file that cannot be opened names its path, and a file
  with no MPEG audio says so.

It relies on D01 for decoding, on A02 for `engine::Notify` (and its tests on `engine::tests::scratch`) and on A01
for `remote`'s messages and commands. It also uses `playlist::is_url`, in the `formats` area, not yet mapped.

## Tests

Existing, inline in `src/builtin.rs` (`builtin::tests::`): `id3v2_versions_and_encodings`, `id3v1`,
`lame_files_report_length_tags_and_play_whole`, `same_samples_as_the_plain_decoder`,
`mono_and_low_rates_come_out_stereo_at_the_session_rate`, `seeking_starts_later`, `eq_commands_reach_the_decoder`
and `unreadable_files_say_so`. They decode the fixtures of `tests/data/mpeg/` (D01) and Layer I tones from
`testsignal`, and use `engine::tests::scratch` for temporary files. The player's tests in `src/player.rs` also run
playback on this engine. Run them with
`PHONOLITE_REQUIRE_MPG123=1 PHONOLITE_REQUIRE_XVFB=1 cargo test -p phonolite --lib -- builtin::tests::`.

## Changes

none: imported

## Gate

- **D02-AC-1** — `parse_id3v2` reads a v2.4 tag's UTF-8 frames, a v2.3 frame in UTF-16 with a little-endian BOM and a v2.2 tag's three-letter frames, maps `TIT2`/`TT2` to `title` and `TPE1` to `artist`, skips frames it does not know (`TXXX`), gives the length of a tag without a footer as 10 plus its header's size, not counting bytes that follow the tag, and returns `None` for data that is not an ID3v2 tag. *Verify:* `PHONOLITE_REQUIRE_MPG123=1 PHONOLITE_REQUIRE_XVFB=1 cargo test -p phonolite --lib -- --exact builtin::tests::id3v2_versions_and_encodings` passes.
- **D02-AC-2** — `parse_id3v1` turns a 128-byte `TAG` block into the six fields mpg123's `id3v1` value carries (title, artist, album, year, comment, an empty genre), which `remote::id3v1_fields` splits back, and returns `None` for a block that is not 128 bytes. *Verify:* `PHONOLITE_REQUIRE_MPG123=1 PHONOLITE_REQUIRE_XVFB=1 cargo test -p phonolite --lib -- --exact builtin::tests::id3v1` passes.
- **D02-AC-3** — Playing a LAME file with an ID3v2 tag in front sends the tag's title as a `Tag` message, a `Stream` message with its rate, layer, channels and mode (`Joint-Stereo`), a first `Progress` whose length left is the file's 0.5 s (within 0.08 s), exactly one `State(Ended)`, and stereo PCM whose first frame is audio: the Info frame is not played. *Verify:* `PHONOLITE_REQUIRE_MPG123=1 PHONOLITE_REQUIRE_XVFB=1 cargo test -p phonolite --lib -- --exact builtin::tests::lame_files_report_length_tags_and_play_whole` passes.
- **D02-AC-4** — A stereo file at the session's rate comes out sample for sample as D01's `decode_all` output, starting right after the Info frame. *Verify:* `PHONOLITE_REQUIRE_MPG123=1 PHONOLITE_REQUIRE_XVFB=1 cargo test -p phonolite --lib -- --exact builtin::tests::same_samples_as_the_plain_decoder` passes.
- **D02-AC-5** — A mono file comes out with the same sample in both channels and its `Stream` message says one channel; an 8 kHz file in a 44.1 kHz session comes out at 44.1 kHz (44100/8000 output frames per decoded sample, within two frames) and keeps its shape (correlation above 0.95 with a sample-and-hold upsampling of the plain decode). *Verify:* `PHONOLITE_REQUIRE_MPG123=1 PHONOLITE_REQUIRE_XVFB=1 cargo test -p phonolite --lib -- --exact builtin::tests::mono_and_low_rates_come_out_stereo_at_the_session_rate` passes.
- **D02-AC-6** — Starting a 4 s constant-bitrate file without a Xing header at 3 s gives a first `Progress` at 3 s whose length (offset plus length left) is 4 s, computed from the bitrate, and about 1 s of PCM, where the whole file gives 4 s. *Verify:* `PHONOLITE_REQUIRE_MPG123=1 PHONOLITE_REQUIRE_XVFB=1 cargo test -p phonolite --lib -- --exact builtin::tests::seeking_starts_later` passes.
- **D02-AC-7** — An `EQ` command sent while decoding, for channel 3 (both), scales that subband in both channels from then on: a gain of 0.5 halves the output's peak (within 0.02). *Verify:* `PHONOLITE_REQUIRE_MPG123=1 PHONOLITE_REQUIRE_XVFB=1 cargo test -p phonolite --lib -- --exact builtin::tests::eq_commands_reach_the_decoder` passes.
- **D02-AC-8** — Each of these three failures gives exactly one message, an `Error`: a file that cannot be opened (the message names its path, and no PCM comes out), a file with no tag and no MPEG audio ("no MPEG audio"), and a URL ("streams need mpg123"). *Verify:* `PHONOLITE_REQUIRE_MPG123=1 PHONOLITE_REQUIRE_XVFB=1 cargo test -p phonolite --lib -- --exact builtin::tests::unreadable_files_say_so` passes.
- **D02-AC-9** — Seeking in a file with a Xing seek table starts reading at the table's position for the offset (interpolated between its entries), and an offset past the end is clamped to the length. *Verify:* unpinned.
- **D02-AC-10** — An ID3v1 tag at the end is not decoded as audio; each non-empty ID3v2 field the engine knows (title, artist, album, year, genre) and the ID3v1 field are sent as their own `Tag` messages, the ID3v2 fields first; and an ID3v2 tag's padding (inside its size) and a v2.4 footer count in its length. *Verify:* unpinned.
- **D02-AC-11** — The `Stream` message's MPEG version (`1.0`, `2.0`, `2.5`) and VBR flag (a Xing header, not an Info header) come from the first frame, and the length comes from a Xing/Info header's frame count when there is one, not from the bitrate. *Verify:* unpinned (with the frame count dropped, the bitrate's estimate still passes AC-3's tolerance).
- **D02-AC-12** — The resampler interpolates linearly between neighbouring samples. *Verify:* unpinned.
- **D02-AC-13** — Bytes that never sync are stepped over without ending the stream, `kill` (or dropping the engine) stops the thread before its next frame and dropping the reader stops it at its next send, an `EQ` command for channel 1 changes only the left gains and one for channel 2 only the right, a file with no MPEG audio and a URL give no PCM, `Progress` messages do not call `notify` while the others do, and only the first 256 KB of a large ID3v2 tag is read. *Verify:* unpinned.

## Risks

- Several criteria rest on timing-free but thread-based tests; the player's own tests run playback on this engine
  too, so a change here can show up first as a failure in `player::tests::`.
- Seeking without a seek table assumes a constant bitrate; in a VBR file without one the position is approximate.
- Resampling is linear (README lists it as a documented limit), and the 16 KB window assumes a frame and the next
  header fit in half of it.
- The messages imitate mpg123's remote protocol as `src/remote.rs` reads it; a change to that reading changes what
  this engine must send.
