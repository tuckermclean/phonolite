# F02 — inflate

| Track | Deps | Unlocks | Size |
|---|---|---|---|
| done | none | B04, F03, W09 | S |

**Owns:** `src/inflate.rs`, `tests/data/*.deflate`

## Purpose

Imported from the code. `src/inflate.rs` (the `inflate` module) is DEFLATE decompression (RFC 1951) for `.wsz`
skins, after Mark Adler's `puff.c`: canonical Huffman codes decoded one bit at a time, small and plainly correct
rather than fast. It also holds `crc32`, the IEEE CRC-32 of ZIP and PNG.

- **`inflate(data, limit)`**: a raw DEFLATE stream (no zlib or gzip wrapper) to its output and the number of input
  bytes consumed, with stored, fixed-Huffman and dynamic-Huffman blocks. It refuses to produce more than `limit`
  bytes (`TooLarge`), reports input that ends mid-stream (`Truncated`), and reports a malformed stream as
  `Invalid` with the reason: block type 3, a stored block whose length check fails, too many length or distance
  codes, an over-subscribed code, an incomplete code where RFC 1951 forbids one (only a distance code of at most one symbol,
  or a literal/length code of one symbol, may be incomplete), a repeat with no previous length, code lengths that
  overrun, no end-of-block code, length codes 286 and 287, a distance before the start of the output, and a bit
  pattern that is no code. Distance codes 30 and 31 (possible only in a fixed block) are such a pattern: the
  module's own `distance code 30 or 31` check comes after decoding and is never reached.
- **`crc32(data)`**: bitwise, polynomial `0xEDB88320`.
- **The fixtures** `tests/data/*.deflate` are deterministic sample data (`text`, `random` and `runs`) compressed
  by Python's zlib, an independent DEFLATE implementation, at several levels and strategies so that every block
  type occurs. `tools/fixtures.py` (the `build` area) generates them; the test's `sample()` regenerates the
  uncompressed side, which is not committed. F03's `zip` tests share that `sample()`.

## Tests

Existing, inline in `src/inflate.rs` (`inflate::tests::`): `zlib_streams_of_every_block_type`,
`block_types_are_what_the_fixtures_claim`, `damage_is_an_error_never_a_panic` and `crc`. Run them with
`PHONOLITE_REQUIRE_MPG123=1 PHONOLITE_REQUIRE_XVFB=1 cargo test -p phonolite --lib -- inflate::tests::`.

## Changes

none: imported

## Gate

- **F02-AC-1** — Each fixture inflates to exactly the sample data `tools/fixtures.py` compressed and consumes all of its input bytes: `text-l9.deflate` (40000 bytes of text), `text-l0.deflate` (10000, stored), `text-l1.deflate` (40000), `random-l6.deflate` (5000 random bytes), `runs-l9.deflate` (70000 bytes of runs), `short-fixed.deflate` (60 bytes, fixed Huffman) and `empty.deflate` (nothing). *Verify:* `PHONOLITE_REQUIRE_MPG123=1 PHONOLITE_REQUIRE_XVFB=1 cargo test -p phonolite --lib -- --exact inflate::tests::zlib_streams_of_every_block_type` passes.
- **F02-AC-2** — The fixtures cover every block type: the first block of `text-l0.deflate` is stored, that of `short-fixed.deflate` fixed Huffman, that of `text-l9.deflate` dynamic Huffman. *Verify:* `PHONOLITE_REQUIRE_MPG123=1 PHONOLITE_REQUIRE_XVFB=1 cargo test -p phonolite --lib -- --exact inflate::tests::block_types_are_what_the_fixtures_claim` passes.
- **F02-AC-3** — Damaged input is an error, never a panic: every prefix of `text-l9.deflate` cut at a multiple of 97 bytes (the empty one included) is an error; 300 seeded corruptions of it (four flipped bits each) return without panicking; a block of type 3 is `Invalid("block type 3")`; a stored block whose length and its complement disagree is `Invalid("stored block length check")`; `runs-l9.deflate` with a limit of 1000 bytes is `TooLarge`; a fixed block whose first code is a match is `Invalid("distance before the start")`. *Verify:* `PHONOLITE_REQUIRE_MPG123=1 PHONOLITE_REQUIRE_XVFB=1 cargo test -p phonolite --lib -- --exact inflate::tests::damage_is_an_error_never_a_panic` passes.
- **F02-AC-4** — `crc32` of the empty input is 0, and of `"123456789"` is `0xCBF43926`. *Verify:* `PHONOLITE_REQUIRE_MPG123=1 PHONOLITE_REQUIRE_XVFB=1 cargo test -p phonolite --lib -- --exact inflate::tests::crc` passes.
- **F02-AC-5** — The other malformed streams return their `Invalid` reason rather than panicking or producing output: length codes 286 and 287 (in a fixed block), a repeat with no previous length, too many length or distance codes, no end-of-block code, an incomplete literal/length code, and a bit pattern that is no code (distance codes 30 and 31 in a fixed block among them, as `no such Huffman code`); a truncated stream's error is `Truncated` in particular; and the output never passes the limit: a stored block, a literal and a match are each checked before they are written. *Verify:* unpinned (a scratch edit that panicked on, or dropped the check for, each of these passed `damage_is_an_error_never_a_panic`; its truncated prefixes are all `Truncated` today, but it checks only that each is an error; and its `runs-l9.deflate` case is `TooLarge` with the literal check alone or the match check alone).

## Risks

- The random corruptions reach only some of the error paths (of the 300: a distance before the start, an
  over-subscribed code, an incomplete code-length or distance code, overrunning code lengths and `Truncated`; 121
  inflate without an error); the others are guarded by reading, not by a test.
- Decoding bit by bit is slow by design; a skin of a few hundred kilobytes is the expected input.
- The fixtures must stay in step with `tools/fixtures.py` and with `sample()` here; regenerating them with another
  zlib version may change the compressed bytes but not what they inflate to.
