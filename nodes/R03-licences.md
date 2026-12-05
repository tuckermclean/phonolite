# R03 — licences

| Track | Deps | Unlocks | Size |
|---|---|---|---|
| done | none | none | S |

**Owns:** `LICENSE-*`

## Purpose

Imported from the code. The licence texts at the repository root, under which phonolite is offered "MIT or
Apache-2.0, at your option" (README.md; `Cargo.toml` declares `(MIT OR Apache-2.0) AND OFL-1.1`, the OFL part
for the Terminus glyphs protolith embeds):

- `LICENSE-MIT`: the MIT License with a 2026 copyright line;
- `LICENSE-APACHE`: the Apache License, Version 2.0, the full text with its appendix.

Both are byte-for-byte the same as the decoder crate's `mpeg/LICENSE-MIT` and `mpeg/LICENSE-APACHE`, which D01
owns.

## Tests

None. No test, CI step or script reads these files.

## Changes

none: imported

## Gate

- **R03-AC-1** — `LICENSE-MIT` holds the MIT License and `LICENSE-APACHE` the Apache License, Version 2.0, each identical to its copy under `mpeg/`. *Verify:* unpinned (no test reads or compares the licence files).

## Risks

- The two copies (here and under `mpeg/`, D01) are kept the same by hand.
- No file here carries the OFL-1.1 text that `Cargo.toml`'s licence expression names for the Terminus glyphs;
  the README points to protolith's `font-terminus-12` for it. The minimp3 notice is in `third_party/`, out of
  scope.
