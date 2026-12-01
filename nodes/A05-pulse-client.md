# A05 — pulse-client

| Track | Deps | Unlocks | Size |
|---|---|---|---|
| done | none | A07, B08, W09 | M |

**Owns:** `src/pulse.rs`, `examples/`

## Purpose

Imported from the code. `src/pulse.rs` (the `pulse` module) is a PulseAudio client in safe Rust over a Unix
socket: just enough of the native protocol to play one stream, to PulseAudio itself and to everything that speaks
it (PipeWire's Pulse layer, WSLg). It claims protocol version 13 and no shared memory, so audio travels in the
socket; constants and field orders follow PulseAudio's `native-common.h`, `tagstruct.c` and `protocol-native.c`.

- **Encoding**: `Tags` writes a tagstruct (`L` u32, `t` string with its NUL or `N` for none, `1`/`0` booleans, `x`
  arbitrary bytes, `a` sample spec, `m` channel map, `v` volumes, `P` property lists); `Fields` reads its u32s;
  `packet` puts a 20-byte header (length, channel, three zero words) before a payload.
- **`server_path`**: `$PULSE_SERVER`'s first local entry (`unix:PATH` or `/PATH`, a `{machine-id}` prefix
  skipped), none when it lists only TCP entries, else `$XDG_RUNTIME_DIR/pulse/native`.
- **`open(path, rate)`**: connects (a 3 s read timeout for the handshake), authenticates with the cookie
  (the first of `$PULSE_COOKIE`, `$XDG_CONFIG_HOME/pulse/cookie` (`~/.config` when unset) and `~/.pulse-cookie`
  that holds at least 256 bytes, else zeros), refuses a server older than
  protocol 13, names the client `phonolite`, and creates a 16-bit stereo playback stream at `rate` on the default
  sink with about 0.2 s of buffer at the server. Errors say `PulseAudio at <path>`; a refusal names the error
  (`access denied — no valid cookie?` for 1).
- **`Writer`** (A06's sink) sends audio on the stream's channel, never more than the credit the server granted
  (with `REQUEST`) and at most 64 KB per packet, waiting for more credit when none is left; the server killing
  the stream is an error. **`Control`**: dropping it hangs up (the server drops what it queued); `finish` drains
  the stream in the background, then hangs up.
- **`examples/pulse-tone.rs`** plays one second of a 440 Hz tone through this client, to the socket given as its
  argument or found by `server_path`; `tools/check-pulse.sh` (the `build` area) runs it against real PulseAudio
  and PipeWire in containers.

## Tests

Existing, inline in `src/pulse.rs` (`pulse::tests::`): `tagstruct_bytes_match_pulseaudios_encoding`,
`finding_the_server`, `handshake_stream_and_flow_control` and `refusal_and_absence_are_errors_that_say_so`, the
last two against a pretend server scripted from `protocol-native.c`'s side, which encodes only our reading of the
protocol. The gate builds the example but nothing runs it. Run the tests with
`PHONOLITE_REQUIRE_MPG123=1 PHONOLITE_REQUIRE_XVFB=1 cargo test -p phonolite --lib -- pulse::tests::`.

## Changes

none: imported

## Gate

- **A05-AC-1** — `Tags` encodes as `tagstruct.c` does: a u32 as `L` and four big-endian bytes, a string as `t`, its bytes and a NUL, no string as `N`, booleans as `1` and `0`, arbitrary bytes as `x`, a big-endian length and the bytes, a sample spec as `a`, format, channels and a big-endian rate, a channel map as `m`, a count and the positions, volumes as `v`, a count and big-endian u32s, and a property list as `P`, each key, an `L` length and an `x` value with its NUL, then `N`; `packet` puts the payload's length and the channel first in a 20-byte header; `Fields` reads u32s and fails when fewer than five bytes are left. *Verify:* `PHONOLITE_REQUIRE_MPG123=1 PHONOLITE_REQUIRE_XVFB=1 cargo test -p phonolite --lib -- --exact pulse::tests::tagstruct_bytes_match_pulseaudios_encoding` passes.
- **A05-AC-2** — `server_path` gives `<runtime dir>/pulse/native` with no `$PULSE_SERVER`, the path of a `unix:` entry (WSLg's), the first local entry after a TCP one, the path after a `{machine-id}` prefix, nothing for TCP entries only, and nothing with neither variable. *Verify:* `PHONOLITE_REQUIRE_MPG123=1 PHONOLITE_REQUIRE_XVFB=1 cargo test -p phonolite --lib -- --exact pulse::tests::finding_the_server` passes.
- **A05-AC-3** — Against a server that grants 1000 bytes at first and more as they are used, `open` authenticates with the client's `VERSION`, creates a stream whose sample spec is 16-bit little-endian, two channels, 44100 Hz, with a `media.name` property; 10000 bytes written arrive whole and in order on the stream's channel, never more than granted; and `finish` drains the stream. *Verify:* `PHONOLITE_REQUIRE_MPG123=1 PHONOLITE_REQUIRE_XVFB=1 cargo test -p phonolite --lib -- --exact pulse::tests::handshake_stream_and_flow_control` passes.
- **A05-AC-4** — A server that refuses the authentication with error 1 makes `open` fail with a message saying `access denied`; a socket that does not exist makes it fail with `PulseAudio at` and the path. *Verify:* `PHONOLITE_REQUIRE_MPG123=1 PHONOLITE_REQUIRE_XVFB=1 cargo test -p phonolite --lib -- --exact pulse::tests::refusal_and_absence_are_errors_that_say_so` passes.
- **A05-AC-5** — `VERSION` is 13 (AC-3's pretend server checks the field against the same constant); a server older than protocol 13 is refused; `Fields` refuses a field whose tag is not `L`; the cookie is read from `$PULSE_COOKIE`, then the config folder, then `~/.pulse-cookie`, else zeros; the handshake gives up after 3 s of silence; a packet over 16 MB is refused; a write sends at most 64 KB; the server killing the stream fails the writer; dropping the `Control` hangs up; the stream asks for about 0.2 s of buffer. *Verify:* unpinned.
- **A05-AC-6** — `examples/pulse-tone.rs` plays one second of a 440 Hz tone through `pulse::open`, to the socket it is given or the one `server_path` finds, and is heard on real PulseAudio and PipeWire servers. *Verify:* unpinned (`tools/check-pulse.sh` runs it in containers, by hand; the gate only builds it).

## Risks

- The pretend server encodes only our reading of the protocol: AGENTS.md says `tools/check-pulse.sh` (real
  PulseAudio and PipeWire, with podman) is the proof, to be run after touching `src/pulse.rs`, and AGENTS.md's CI
  evidence asks for its result.
- Version 13 is the oldest protocol with property lists; a server change that stops accepting it would show only
  against a real server.
- The writer blocks for as long as the server grants no credit; only the server (more credit, killing the stream
  or hanging up) or dropping the `Control` (which shuts the socket) ends the wait.
