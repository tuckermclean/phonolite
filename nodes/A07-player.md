# A07 — player

| Track | Deps | Unlocks | Size |
|---|---|---|---|
| done | A01, A02, A03, A04, A05, A06, D01, D02 | W02, W04, W06, W08, W09 | L |

**Owns:** `src/player.rs`

## Purpose

Imported from the code. `src/player.rs` (the `player` module) is playback: one decoder per track (A02's mpg123 or
D02's built-in engine) feeding A06's pump, the output the pump writes to, and the settings that go with them. A
track that plays to its end has the next one queued behind it (the application says which on `NeedNext`), so the
music runs on without a gap; anything the user does (play, skip, seek, stop) flushes instead, so nothing stale is
heard.

- **`Tags`** and **`Track`**: title, artist, album, year, genre, a stream's title and station, taken from A01's
  `Tag` messages; ID3v1 fields fill only what ID3v2 left empty; `display` gives `Artist - Title`, the title alone,
  a stream's current song first, else the station.
- **Volume and balance**: `volume_percent` squares the slider (halfway is a quarter of the amplitude, −12 dB);
  `gains` turns volume and balance into A06's 16.16 gains, the louder side at the volume.
- **Outputs**: `SinkCommand` builds `out123`, `pacat` and `aplay` command lines for raw stereo 16-bit at the rate;
  `Output` is a command, an OSS device (A04) or a PulseAudio socket (A05). `Output::choose` looks at the machine
  (`$PULSE_SERVER`, `$XDG_RUNTIME_DIR`'s Pulse and PipeWire sockets, `on_path` for the programs) and `candidates`
  orders what it found: phonolite's own Pulse client, out123, pacat (when a server was seen), aplay, pacat
  (without one), and always `/dev/dsp` last. The player tries them in order until one opens, and when the one in
  use fails while playing it moves on to the next from what was last heard, with an error naming why (the
  program's last line on stderr). When none works, the error lists what each said; a missing `/dev/dsp` as the
  last resort says what to install.
- **`Decoding`**: mpg123 if it runs (`prefer_mpg123`), else the built-in decoder at the same rate.
- **`Player`**: `play`, `enqueue` (gapless; plays at once when stopped), `toggle_pause` (kills the sink; resume
  opens a new one), `stop`, `seek` (clamped to the track's length less 0.1 s; a new decoder from there, loaded
  paused and jumped for mpg123), `current`, `position` (what is heard, not what is decoded), `samples` for the
  visualizer (none unless playing), `set_volume`, `set_balance` and `set_equalizer` (A03's factors given to the
  built-in engine at its start, and sent as `EQ` commands to every live decoder, mpg123 or built-in, when they
  change). `poll` collects the decoders' messages and turns them into `Update`s: `TrackChanged` when a track starts
  being heard, `Info`, `Status`, `NeedNext` when the last queued track has been decoded (or failed to load), `Ended`
  when everything has played, and `Error`.

## Tests

Existing, inline in `src/player.rs` (`player::tests::`): `tags_prefer_v2_and_display_sensibly`, `output_choice`,
`candidates_in_order_always_ending_with_the_device`, `a_failing_output_hands_over_to_the_next`,
`when_no_output_works_it_says_what_each_said`, `programs_are_found_on_path`, `sink_commands`,
`volume_and_balance_gains`, `plays_tracks_back_to_back_without_a_gap`,
`equalizer_volume_and_balance_reach_the_output`, `half_rate_for_slow_machines` and `pause_seek_and_position`. The
last four play on both decoders (mpg123 and the built-in one) and `a_failing_output_hands_over_to_the_next` on the
built-in one; these five write through `out123` (to a file, or its `sleep` output in real time), so they need
mpg123. They use A02's test helpers and D01's `testsignal`. Its `sleep_sink`, `file_sink`, `settled` and
`write_tone` helpers are `pub(crate)`, but no other module's tests use them. Run them with
`PHONOLITE_REQUIRE_MPG123=1 PHONOLITE_REQUIRE_XVFB=1 cargo test -p phonolite --lib -- player::tests::`.

## Changes

none: imported

## Gate

- **A07-AC-1** — `Tags::apply` keeps an ID3v2 title over an ID3v1 one while ID3v1 fills the artist, year and genre ID3v2 left empty; `display` gives `Artist - Title`, a station's name when there is no title, a stream's current title over the station, and nothing for empty tags. *Verify:* `PHONOLITE_REQUIRE_MPG123=1 PHONOLITE_REQUIRE_XVFB=1 cargo test -p phonolite --lib -- --exact player::tests::tags_prefer_v2_and_display_sensibly` passes.
- **A07-AC-2** — Without a Pulse socket, the first output picked is out123 whenever it is installed (with or without a sound server), else pacat when a sound server was seen, else aplay; with none of the three installed it is `/dev/dsp`. *Verify:* `PHONOLITE_REQUIRE_MPG123=1 PHONOLITE_REQUIRE_XVFB=1 cargo test -p phonolite --lib -- --exact player::tests::output_choice` passes.
- **A07-AC-3** — The candidates are, in order, phonolite's own Pulse client (when a socket was found), out123, pacat (when a sound server was seen), aplay, pacat (when none was), and always `/dev/dsp` last. *Verify:* `PHONOLITE_REQUIRE_MPG123=1 PHONOLITE_REQUIRE_XVFB=1 cargo test -p phonolite --lib -- --exact player::tests::candidates_in_order_always_ending_with_the_device` passes.
- **A07-AC-4** — A missing OSS device is skipped when the player starts; an output that dies at once while playing hands over to the next, with an error `<name> failed (<its last stderr line>); playing through <next> instead`, and the track plays there to `Ended`, all but a moment (a tenth of it) of it written out. *Verify:* `PHONOLITE_REQUIRE_MPG123=1 PHONOLITE_REQUIRE_XVFB=1 cargo test -p phonolite --lib -- --exact player::tests::a_failing_output_hands_over_to_the_next` passes.
- **A07-AC-5** — When every output fails, playback stops with an error saying `no audio output works` and what each output said. *Verify:* `PHONOLITE_REQUIRE_MPG123=1 PHONOLITE_REQUIRE_XVFB=1 cargo test -p phonolite --lib -- --exact player::tests::when_no_output_works_it_says_what_each_said` passes.
- **A07-AC-6** — `on_path` finds an executable file in any directory of the path, and not a file that is not executable, a program that is absent, or anything with an empty path. *Verify:* `PHONOLITE_REQUIRE_MPG123=1 PHONOLITE_REQUIRE_XVFB=1 cargo test -p phonolite --lib -- --exact player::tests::programs_are_found_on_path` passes.
- **A07-AC-7** — `pacat` is run as `--playback --raw --format=s16le --channels=2 --latency-msec=100 --rate=<rate>` and `aplay` as `-q -t raw -f S16_LE -c 2 --buffer-time=200000 -r <rate> -`; with a missing OSS device as the only output, `play` fails with `no audio output works`, the device's path, and a hint naming `alsa-utils` and `snd-pcm-oss`. *Verify:* `PHONOLITE_REQUIRE_MPG123=1 PHONOLITE_REQUIRE_XVFB=1 cargo test -p phonolite --lib -- --exact player::tests::sink_commands` passes.
- **A07-AC-8** — The volume slider is squared (50 is 25%, values above 100 are 100%), and `gains` gives unity at full volume, a quarter at 50, half on the left at balance 50 and silence on the right at −100. *Verify:* `PHONOLITE_REQUIRE_MPG123=1 PHONOLITE_REQUIRE_XVFB=1 cargo test -p phonolite --lib -- --exact player::tests::volume_and_balance_gains` passes.
- **A07-AC-9** — With each decoder, a track enqueued on `NeedNext` follows the first without a gap: both play whole (0.8 s at 44.1 kHz, within 600 frames) with no 256-frame stretch of silence, `TrackChanged` comes for each, `current` then names the second's title, and `NeedNext` (again, for the second) and `Ended` follow. *Verify:* `PHONOLITE_REQUIRE_MPG123=1 PHONOLITE_REQUIRE_XVFB=1 cargo test -p phonolite --lib -- --exact player::tests::plays_tracks_back_to_back_without_a_gap` passes.
- **A07-AC-10** — With each decoder, volume 50 gives a quarter of full volume's amplitude (the ratio within 0.01 of 0.25), balance 100 silences the left and keeps the right, and the equalizer on with a −6 dB preamp halves the amplitude (the ratio within 0.01 of 0.501). *Verify:* `PHONOLITE_REQUIRE_MPG123=1 PHONOLITE_REQUIRE_XVFB=1 cargo test -p phonolite --lib -- --exact player::tests::equalizer_volume_and_balance_reach_the_output` passes.
- **A07-AC-11** — With each decoder at 22050 Hz, a 0.5 s track comes out as 11025 to 11324 frames, and the position, once past 0.25 s, reads under 0.45 s (it does not run ahead of the music). *Verify:* `PHONOLITE_REQUIRE_MPG123=1 PHONOLITE_REQUIRE_XVFB=1 cargo test -p phonolite --lib -- --exact player::tests::half_rate_for_slow_machines` passes.
- **A07-AC-12** — With each decoder, a playing 4 s track reports its title and a length of 4 s (within 0.05 s), the visualizer's samples hold the tone; pausing freezes the position and gives no samples; resuming moves on; seeking to 3 s puts the position at 3 s (within 0.05 s); the end brings `NeedNext` and `Ended`; and a file that does not exist gives an `Error` and `NeedNext`, so the playlist moves on. *Verify:* `PHONOLITE_REQUIRE_MPG123=1 PHONOLITE_REQUIRE_XVFB=1 cargo test -p phonolite --lib -- --exact player::tests::pause_seek_and_position` passes.
- **A07-AC-13** — `Output::choose` reads `$PULSE_SERVER`, `$XDG_RUNTIME_DIR` (its Pulse socket and `pipewire-0`) and `$PATH`; `prefer_mpg123` falls back to the built-in decoder when mpg123 does not run; a seek is clamped to the length less 0.1 s; the equalizer is sent again when a track's rate differs from the one it was mapped for, and only the subbands that changed; once a track's length is known mpg123 is told `SILENCE`; an empty output list means `/dev/dsp`; a failing output with none left stops playback with `Status`; the position counts the frames heard at the session's rate (counting them at 44.1 kHz in a 22.05 kHz session still passes AC-11 with both decoders: the 0.5 s tone is 63 Layer I frames, 0.504 s, so even the halved position passes 0.25 s just before the end). *Verify:* unpinned.

## Risks

- The playback tests need mpg123 and out123 and run in real time on both decoders; they are the slowest of the
  library's tests and the most sensitive to a loaded machine.
- The player's behaviour depends on A01's reading of mpg123's messages and on D02's imitation of them; a change in
  either shows up here first.
- The display follows the sink, not the card's latency (a documented limit in README), and output fallback relies
  on the failing program's last stderr line for its message.
