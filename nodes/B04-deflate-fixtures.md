# B04 — deflate-fixtures

| Track | Deps | Unlocks | Size |
|---|---|---|---|
| done | none | none | S |

**Owns:** `tools/fixtures.py`

## Purpose

Imported from the code. `tools/fixtures.py` regenerates the inflater's and the ZIP reader's fixtures, run from the
repository root as `python3 tools/fixtures.py`. It is a test path for the role guard (`.noodlebot/roles.yaml`), so
only a tester changes it.

- **`sample(kind, n)`**: `n` bytes of deterministic sample data from a 64-bit linear congruential generator
  (seed `0x12345678`, top byte of each step): `text` (words from a fixed list of twelve, each followed by a space),
  `random` (the bytes themselves) or `runs` (a byte repeated three times the next byte's value). It mirrors the
  `sample()` of F02's tests in `src/inflate.rs`, which regenerates the uncompressed side; only the compressed side
  is committed.
- **The DEFLATE fixtures**, compressed by Python's zlib as raw DEFLATE (window bits -15, memory level 9) into
  `tests/data/`: `text-l9` (40000 bytes of text, level 9), `text-l0` (10000, level 0), `text-l1` (40000, level 1),
  `random-l6` (5000 random bytes, level 6), `runs-l9` (70000 bytes of runs, level 9), `short-fixed` (60 bytes of
  text, level 9, the fixed-Huffman strategy) and `empty` (nothing), each `<name>.deflate`.
- **`tests/data/skin.zip`**, a skin-shaped archive for F03: a folder entry `MySkin/`, `MySkin/Main.BMP` (20000
  bytes of runs, deflated), `MySkin/viscolor.txt` (300 bytes of text, stored) and `readme.txt`
  (`made by tools/fixtures.py\n`, deflated).

## Tests

None run the script. F02's `inflate::tests::` and F03's `zip::tests::` read what it wrote, and F02's tests
regenerate the samples with their own `sample()`.

## Changes

none: imported

## Gate

- **B04-AC-1** — Run from the repository root, the script writes the seven `.deflate` fixtures and `skin.zip` named above into `tests/data/`, from `sample()` with the kinds, sizes, levels and strategies listed; with zlib 1.3.1 the seven `.deflate` files it writes are byte for byte the committed ones. *Verify:* unpinned (no test runs the script; checked by running it in a scratch directory and comparing).
- **B04-AC-2** — `sample()` produces the same bytes as the `sample()` in `src/inflate.rs`'s tests, for every kind and length. *Verify:* unpinned (F02's `inflate::tests::zlib_streams_of_every_block_type` fails only once the fixtures are regenerated from a changed `sample()`; changing the script alone fails nothing).

## Risks

- `skin.zip` is not reproducible: its file entries carry the time of the run (the committed one has 2026-11-25),
  so regenerating it always changes its bytes, though not what F03's tests read from it.
- The `.deflate` bytes depend on the zlib version; another version may compress differently, which F02's tests
  accept as long as each fixture still inflates to its sample and `text-l0`, `short-fixed` and `text-l9` still
  start with a stored, a fixed and a dynamic block (the only block types they check).
- The script and `src/inflate.rs` each hold a copy of `sample()`; they must change together.
- The script uses no node's code: it writes F02's and F03's fixtures, and the `sample()` it mirrors is in F02's
  tests. These are test-side ties (the role guard makes the script a test path), so F02 and F03 are not deps.
