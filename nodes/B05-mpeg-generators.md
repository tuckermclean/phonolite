# B05 — mpeg-generators

| Track | Deps | Unlocks | Size |
|---|---|---|---|
| done | none | none | S |

**Owns:** `tools/mpeg-*`

## Purpose

Imported from the code. The generators of the decoder's inputs that are not written by hand. All three are test
paths for the role guard (`.noodlebot/roles.yaml`'s `tools/mpeg-*`), so only a tester changes them.

- **`tools/mpeg-signals.py <dir>`** writes the source signals as 16-bit PCM WAV files into the directory: `music.wav`
  (two chords, the left with vibrato, 0.5 s stereo at 44100 Hz), `clicks.wav` (decaying noise clicks every 0.1 s, for
  short blocks), `noise.wav` (a sweep with noise), `mono.wav` (a 300 Hz tone switching between full and a fifth of its level every 50 ms, mono), `music22.wav` (the
  music at 22050 Hz) and `music8.wav` (its left channel at 8000 Hz, mono). Its noise is seeded (`random.Random(7)`),
  so it writes the same files every run.
- **`tools/mpeg-fixtures.sh`**, run from the repository root, regenerates `tests/data/mpeg/`: it writes the signals
  to a scratch directory and encodes them in a throwaway Alpine 3.20 container (podman) with LAME 3.100 and ffmpeg's
  MP2 encoder into the twelve fixtures: `l3-128-stereo.mp3`, `l3-128-joint.mp3`, `l3-320-noise.mp3`,
  `l3-112-clicks.mp3`, `l3-vbr-noise.mp3`, `l3-64-mono.mp3`, `l3-mpeg2-22k.mp3`, `l3-mpeg25-8k.mp3`,
  `l3-128-notag.mp3` (LAME with `-t`, no Xing/Info tag), `l2-192-stereo.mp2`, `l2-64-mono.mp2` and
  `l2-mpeg2-22k.mp2`. Nothing is installed on the host.
- **`tools/mpeg-tables.py path/to/minimp3.h > mpeg/src/tables.rs`** extracts the decoder's tables from minimp3's
  C source as written (arrays the C pads with zeros padded here, `g_deq_L12` computed in float32 the way the C
  macro does) and prints D01's `mpeg/src/tables.rs`, whose header records the source's sha256 and says not to edit
  it by hand.

## Tests

None run the scripts. D01's tests in `mpeg/src/tests.rs` decode the fixtures in `tests/data/mpeg/` and compare
them with mpg123's decode of the same files, D02's tests in `src/builtin.rs` play some of them, and every decoder
test uses the tables.

## Changes

none: imported

## Gate

- **B05-AC-1** — `tools/mpeg-signals.py <dir>` writes `music.wav`, `clicks.wav`, `noise.wav`, `mono.wav`, `music22.wav` and `music8.wav` into the directory, and two runs write identical files. *Verify:* unpinned (no test runs it; checked by running it twice into scratch directories and comparing).
- **B05-AC-2** — `tools/mpeg-fixtures.sh` encodes those signals with LAME 3.100 and ffmpeg's MP2 encoder in an Alpine 3.20 container into the twelve files of `tests/data/mpeg/` named above, with the bit rates and modes its encode script lists. *Verify:* unpinned (needs podman and the network; not run here).
- **B05-AC-3** — `tools/mpeg-tables.py` prints a Rust module of the tables `HALFRATE`, `BITALLOC_CODE_TAB`, `DEQ_L12`, `SCF_LONG`, `SCF_SHORT`, `SCF_MIXED`, `SCFC_DECODE`, `MOD`, `SCF_PARTITIONS`, `PREAMP`, `EXPFRAC`, `POW43`, `HUFF_TABS`, `TAB32`, `TAB33`, `TABINDEX`, `LINBITS`, `PAN`, `AA`, `TWID9`, `TWID3`, `MDCT_WINDOW`, `SEC` and `SYNTH_WIN`, headed by the source file's sha256. *Verify:* unpinned (minimp3.h is not in the repository, so it cannot be run here).

## Risks

- The encoders are not bit-exact across versions (the script says so): regenerated fixtures may differ, which the
  tests accept because they compare against mpg123's decode of whatever is there. A test that pins a fixture's exact
  bytes or frame count would break on regeneration.
- `mpeg/src/tables.rs` is kept as generated (`mpeg/src/lib.rs` skips rustfmt for it); its recorded sha256 names the
  `minimp3.h` it came from, which is not in the repository.
- The container image is named by tag (`alpine:3.20`), not by digest, and the packages are whatever that release
  ships.
- The scripts use no node's code: they write D01's fixtures and print D01's `mpeg/src/tables.rs`, and the role
  guard makes all three test paths, so D01 is not a dep.
