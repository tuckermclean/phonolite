# A01 — remote-protocol

| Track | Deps | Unlocks | Size |
|---|---|---|---|
| done | none | A02, A07, D02 | S |

**Owns:** `src/remote.rs`

## Purpose

Imported from the code. `src/remote.rs` (the `remote` module) is mpg123's generic remote-control protocol
(`mpg123 -R`) as text in and values out, with no processes (those are A02's): `parse` turns one line mpg123 prints
into a `Message`, and `Command::line` renders the commands it reads.

- **Messages**: `@R` is `Ready` (the rest of the line); `@P 0`/`1`/`2`/`3` are `State(Stopped, Paused, Playing,
  Ended)`; `@J <frame>` is `Jumped`; `@V <percent>%` is `Volume`; `@E` is `Error` with its text; `@S` is
  `Stream(StreamInfo)` (version, layer, rate, mode, channels from the 7th field, bitrate from the 11th, VBR when a
  13th field is not `0`); `@F` is `Progress` (frames done and left, seconds done and left). A line that does not
  start with `@`, or that does not parse, is `Other` with the line. Trailing `\r`/`\n` are trimmed.
- **`@I` lines**: `ID3v2.<key>:<value>` and `ID3.<key>:<value>` are `Tag(<key in lower case>, <value>)`; `ID3:` is
  the ID3v1 block, cut at fixed byte widths of the UTF-8 text (title, artist, album 30 bytes each, year 4, comment
  30, then the genre's name), each field trimmed, a cut inside a character moved past it, sent as one
  `Tag("id3v1", …)` with the fields joined by U+001F and split back by `id3v1_fields`; `ICY-NAME:`, `ICY-URL:`
  and `ICY-META: StreamTitle='…'` are the `icy-name`, `icy-url` and `stream-title` tags; `@I {` and `@I }` are
  `Other`, and so are an `ID3v2.`/`ID3.` line without a colon and an `ICY-META:` line without `StreamTitle='`;
  an `@I` line with none of these prefixes is `Name` (a file with no tags, named after the file).
- **`StreamInfo::samples_per_frame`**: 384 for Layer I, 576 for Layer III of MPEG-2 and 2.5, else 1152.
- **Commands**: `LOAD`, `LOADPAUSED`, `PAUSE`, `STOP`, `JUMP <s>s` (three decimals), `VOLUME <percent>` (one
  decimal), `EQ <channel> <subband> <factor>` (four decimals), `SILENCE`, `PROGRESS`, `QUIT`, each ending in a
  newline. Negative jumps, volumes and factors are sent as 0. A path holding a line break gives `None`: mpg123
  reads one command per line, so it would split into two commands.

It formats and parses numbers with `num::fixed` and `num::parse_decimal` (the `formats` area, not yet mapped), so
no float formatting of std reaches the i486 build. D02 (the built-in engine) sends these messages too.

## Tests

Existing, inline in `src/remote.rs` (`remote::tests::`): `ready_state_jump_volume_error`, `stream_info`,
`progress`, `tags`, `id3v1_is_fixed_width_in_bytes` and `commands`, on lines copied from mpg123 1.32.10's output.
A02's `engine::tests::` run the protocol against a live mpg123. Run them with
`PHONOLITE_REQUIRE_MPG123=1 PHONOLITE_REQUIRE_XVFB=1 cargo test -p phonolite --lib -- remote::tests::`.

## Changes

none: imported

## Gate

- **A01-AC-1** — `parse` reads `@R MPG123 …` as `Ready` with the rest of the line, `@P 0`, `@P 1`, `@P 2` and `@P 3` (a trailing newline trimmed) as `State` `Stopped`, `Paused`, `Playing` and `Ended`, `@J 250` as `Jumped(250)`, `@V 50.000000%` as `Volume(50.0)` and `@E <text>` as `Error(<text>)`; `@P 9`, a bare `@`, a line without `@` and an empty line are `Other` with the line. *Verify:* `PHONOLITE_REQUIRE_MPG123=1 PHONOLITE_REQUIRE_XVFB=1 cargo test -p phonolite --lib -- --exact remote::tests::ready_state_jump_volume_error` passes.
- **A01-AC-2** — An `@S` line gives the version, layer, rate, mode, channels (7th field), bitrate (11th field) and VBR flag (a 13th field other than `0`); `samples_per_frame` is 1152 for MPEG-1 Layer III, 576 for MPEG-2 Layer III and 384 for Layer I; `@S 1.0 3 x` (a rate that is not a number) is `Other`. *Verify:* `PHONOLITE_REQUIRE_MPG123=1 PHONOLITE_REQUIRE_XVFB=1 cargo test -p phonolite --lib -- --exact remote::tests::stream_info` passes.
- **A01-AC-3** — An `@F` line of four fields gives frames done and left and seconds done and left; one of three fields, or whose first field is not a number, is `Other`. *Verify:* `PHONOLITE_REQUIRE_MPG123=1 PHONOLITE_REQUIRE_XVFB=1 cargo test -p phonolite --lib -- --exact remote::tests::progress` passes.
- **A01-AC-4** — `@I ID3v2.<key>:<value>` and `@I ID3.<key>:<value>` give `Tag(<key>, <value>)` with the value taken after the first colon (so it may hold colons); `@I ICY-NAME:` and `@I ICY-URL:` give the trimmed `icy-name` and `icy-url` tags; `@I ICY-META: StreamTitle='…'` gives `stream-title`, the text up to `';` or, without one, up to the closing quote; `@I {` and `@I }` are `Other`; an `@I` line with none of these prefixes (`@I tone3`) is `Name`. *Verify:* `PHONOLITE_REQUIRE_MPG123=1 PHONOLITE_REQUIRE_XVFB=1 cargo test -p phonolite --lib -- --exact remote::tests::tags` passes.
- **A01-AC-5** — An `@I ID3:` line is cut at fixed byte widths (30, 30, 30, 4, 30, then the rest) into title, artist, album, year, comment and genre, each trimmed, and sent as `Tag("id3v1", …)`, which `id3v1_fields` splits back into six fields (empty when the line is short); a cut that falls inside a UTF-8 character moves past it, without a panic. *Verify:* `PHONOLITE_REQUIRE_MPG123=1 PHONOLITE_REQUIRE_XVFB=1 cargo test -p phonolite --lib -- --exact remote::tests::id3v1_is_fixed_width_in_bytes` passes.
- **A01-AC-6** — `Command::line` renders `LOAD <path>`, `LOADPAUSED <path>`, `JUMP <s>s` with three decimals (a negative jump as `0.000s`), `VOLUME` with one decimal, `EQ <channel> <subband> <factor>` with four decimals, and `PAUSE`, `STOP`, `SILENCE`, `PROGRESS` and `QUIT`, each with a newline; a path holding a newline gives `None`. *Verify:* `PHONOLITE_REQUIRE_MPG123=1 PHONOLITE_REQUIRE_XVFB=1 cargo test -p phonolite --lib -- --exact remote::tests::commands` passes.
- **A01-AC-7** — Tag keys are lower-cased; a path holding a carriage return also gives `None`; a negative volume or equalizer factor is sent as 0; MPEG-2.5 Layer III has 576 samples per frame; an `@I ICY-META:` line without a `StreamTitle='` and an `@I ID3v2.` line without a colon are `Other`; so are an `@S` line of fewer than 11 fields and an `@F` line whose second, third or fourth field is not a number. *Verify:* unpinned (`remote::tests::stream_info`'s short line fails on its rate before the field count matters, and `remote::tests::progress` puts its non-number in the first field).

## Risks

- The parse follows mpg123 1.32.10's output as the tests copy it; another mpg123 version that prints a field
  differently is read as `Other` (or with wrong fields) without an error.
- D02 imitates these messages for the built-in decoder, so a change to the reading here changes what D02 must
  send, and the player (A07) relies on both.
- ID3v1 fields are cut in bytes after mpg123's UTF-8 conversion (AGENTS.md's hard-won lessons); cutting in
  characters would misplace every field after a non-ASCII one.
