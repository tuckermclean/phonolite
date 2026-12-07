# A04 — oss-output

| Track | Deps | Unlocks | Size |
|---|---|---|---|
| done | none | A07, A09, W09 | S |

**Owns:** `src/oss.rs`

## Purpose

Imported from the code. `src/oss.rs` (the `oss` module) plays straight to an OSS device (`/dev/dsp`: ALSA's OSS
emulation or a real OSS driver), for a machine with no sound server, no alsa-lib and no out123 (the 486
distribution). The device is exclusive: there is no mixing with other programs.

- **The only `unsafe` code in phonolite** is here: `src/lib.rs` denies `unsafe_code` and this module alone allows
  it (`#![allow(unsafe_code)]`). Its two `unsafe` blocks, each with a `SAFETY` comment, call libc's variadic
  `ioctl` (declared in an `extern "C"` block): `ioctl_int` passes a pointer to one `int`, which the driver reads
  and writes, for `SNDCTL_DSP_SPEED`, `_SETFMT`, `_CHANNELS` and `_SETFRAGMENT`; `ioctl_none` passes no argument,
  for `SNDCTL_DSP_RESET`. The five request numbers are the module's own constants, encoded as on Linux x86.
- **`configure`** asks, through the `Dsp` trait (the real ioctls on a `File`, or a fake in tests), for fragments
  first (`FRAGMENTS`: 8 × 4 KiB, about 0.19 s; failing is ignored), then `AFMT_S16_LE`, two channels and the
  rate. A device that offers another format, another channel count or a rate more than 1% away is refused with
  a message saying what it offered (for the rate, `try --rate <offered>`).
- **`open`** opens the device for writing, configures it (errors name the path) and returns a `Control` with the
  writer for A06's pump. Dropping the `Control` resets the device (dropping what it queued); `finish` lets it play
  out.
- **`exists`** says whether a path is a character device.
- Its test module also holds the repository's guard on principle 1: no other `.rs` file under `src/`, `tests/` or
  `mpeg/src/` may name `unsafe` (AC-5). `examples/` and `mpeg/examples/` are not scanned, and the crates'
  lint settings do not reach them.

## Tests

Existing, inline in `src/oss.rs` (`oss::tests::`): `request_numbers_are_linux_x86s`,
`asks_for_fragments_first_then_the_format`, `refuses_what_it_cannot_play`, `the_real_ioctl_fails_cleanly_on_a_file`
and `no_unsafe_anywhere_else`. No test plays to a real device. Run them with
`PHONOLITE_REQUIRE_MPG123=1 PHONOLITE_REQUIRE_XVFB=1 cargo test -p phonolite --lib -- oss::tests::`.

## Changes

none: imported

## Gate

- **A04-AC-1** — The request numbers are Linux x86's: `SNDCTL_DSP_RESET` 0x5000, `SNDCTL_DSP_SPEED` 0xC0045002, `SNDCTL_DSP_SETFMT` 0xC0045005, `SNDCTL_DSP_CHANNELS` 0xC0045006, `SNDCTL_DSP_SETFRAGMENT` 0xC004500A. *Verify:* `PHONOLITE_REQUIRE_MPG123=1 PHONOLITE_REQUIRE_XVFB=1 cargo test -p phonolite --lib -- --exact oss::tests::request_numbers_are_linux_x86s` passes.
- **A04-AC-2** — `configure` asks, in this order and nothing else, for the fragments (`FRAGMENTS`), the format `AFMT_S16_LE`, two channels and the rate. *Verify:* `PHONOLITE_REQUIRE_MPG123=1 PHONOLITE_REQUIRE_XVFB=1 cargo test -p phonolite --lib -- --exact oss::tests::asks_for_fragments_first_then_the_format` passes.
- **A04-AC-3** — `configure` refuses a device that offers another format (the message says `16-bit`), one channel (the message says `stereo`) or 48000 Hz for 44100 (the message names 48000 and `--rate 48000`), and accepts 44110 Hz for 44100. *Verify:* `PHONOLITE_REQUIRE_MPG123=1 PHONOLITE_REQUIRE_XVFB=1 cargo test -p phonolite --lib -- --exact oss::tests::refuses_what_it_cannot_play` passes.
- **A04-AC-4** — On a plain file the real ioctl fails with `ENOTTY` (25) and the reset ioctl fails; `open` on a plain file fails with a message naming its path; `exists` is false for a plain file and true for `/dev/null`, a character device. *Verify:* `PHONOLITE_REQUIRE_MPG123=1 PHONOLITE_REQUIRE_XVFB=1 cargo test -p phonolite --lib -- --exact oss::tests::the_real_ioctl_fails_cleanly_on_a_file` passes.
- **A04-AC-5** — No `.rs` file under `src/`, `tests/` or `mpeg/src/` other than `src/oss.rs` has the word `unsafe` on a line that does not name `unsafe_code`. *Verify:* `PHONOLITE_REQUIRE_MPG123=1 PHONOLITE_REQUIRE_XVFB=1 cargo test -p phonolite --lib -- --exact oss::tests::no_unsafe_anywhere_else` passes.
- **A04-AC-6** — A failing fragment request does not stop `configure`; dropping the `Control` resets the device while `finish` does not; the writer `open` returns writes to the configured device; the line between an accepted and a refused rate is 1% of the rate asked for. *Verify:* unpinned for `Control` and the writer `open` returns (no test opens a sound device); the failing fragment request and the 1% line are pinned: `PHONOLITE_REQUIRE_MPG123=1 PHONOLITE_REQUIRE_XVFB=1 cargo test --test oss_pins` passes.

## Risks

- The request encoding is x86's (also ARM's); other architectures differ, and the code says so.
- Widening the `unsafe` here, or adding it anywhere else, needs the owner's say (SPEC.md's principle 1); AC-5's
  test is the guard, and it scans only `src/`, `tests/` and `mpeg/src/`.
- Nothing here runs against a real device: the 486 distribution is where this output is used.
