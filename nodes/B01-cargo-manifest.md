# B01 — cargo-manifest

| Track | Deps | Unlocks | Size |
|---|---|---|---|
| done | D01 | B02, B03, B06, B07, B08, B10 | S |

**Owns:** `Cargo.toml`, `rustfmt.toml`, `.gitignore`

## Purpose

Imported from the code. The files at the repository root that say how the crate is built and formatted.

- **`Cargo.toml`**, the manifest of the `phonolite` package (version 0.1.0, edition 2021, `rust-version = "1.75"`,
  licence `(MIT OR Apache-2.0) AND OFL-1.1`) and of the workspace. Its comment calls protolith the "one dependency,
  by design" (a path dependency on `../protolith`, default features off, the features `x11`, `bmp`, `ui` and
  `font-terminus-12`), "plus `phonolite-mpeg`" (D01, the decoder crate at `mpeg/`, a path dependency in this
  repository). The workspace's members are the package and `mpeg`. The release profile builds for size:
  `opt-level = "z"`, fat LTO, one codegen unit, panics that abort, symbols stripped; the `phonolite-mpeg` package
  alone is built at `opt-level = 3` (the decoder is the hot loop).
  The library, the binary and the examples are found by Cargo's conventions (`src/lib.rs`, `src/main.rs`,
  `examples/`); the manifest names no target.
- **`rustfmt.toml`**: `max_width = 160` and `use_small_heuristics = "Max"`, which `cargo fmt --all --check` (the
  first command of CI's `gate` run step and of AGENTS.md's gate) holds every Rust file to, except
  `mpeg/src/tables.rs`, which D01 declares `#[rustfmt::skip]`.
- **`.gitignore`**: Cargo's `/target` and the i486 build's `/target-i486` (B02).

## Tests

None run or read these files. Every build and test goes through `Cargo.toml`, and CI's `cargo fmt --all --check`
step reads `rustfmt.toml`; neither checks what the files say.

## Changes

none: imported

## Gate

- **B01-AC-1** — `Cargo.toml` declares the package `phonolite` 0.1.0, edition 2021, `rust-version = "1.75"`, licence `(MIT OR Apache-2.0) AND OFL-1.1`, with exactly two dependencies: `phonolite-mpeg` at the path `mpeg` and protolith at the path `../protolith` with default features off and the features `x11`, `bmp`, `ui` and `font-terminus-12`; the workspace's members are the package and `mpeg`. *Verify:* pinned (B10): `PHONOLITE_REQUIRE_MPG123=1 PHONOLITE_REQUIRE_XVFB=1 cargo test --test manifest -- b01_ac1_` passes (`tests/manifest.rs` reads the manifest as text).
- **B01-AC-2** — The release profile has `opt-level = "z"`, `lto = "fat"`, `codegen-units = 1`, `panic = "abort"` and `strip = true`, and builds the `phonolite-mpeg` package at `opt-level = 3`. *Verify:* pinned (B10): `PHONOLITE_REQUIRE_MPG123=1 PHONOLITE_REQUIRE_XVFB=1 cargo test --test manifest -- b01_ac2_` passes (`tests/manifest.rs` reads the manifest as text).
- **B01-AC-3** — `rustfmt.toml` sets `max_width = 160` and `use_small_heuristics = "Max"`, and `.gitignore` ignores `/target` and `/target-i486`. *Verify:* unpinned (no test reads them; CI's `cargo fmt --all --check` step depends on the first).

## Risks

- `Cargo.toml`'s description still calls phonolite "a frontend to mpg123", and its licence comment places the
  decoder in `src/mpeg/` (it is `mpeg/`). SPEC.md plans a small docs change for both; that change is this node's
  file.
- protolith is a path dependency on `../protolith` with no version or revision, so a build takes whatever
  checkout sits beside the repository (CI checks out protolith's default branch).
- The "one dependency" principle (SPEC.md) is kept here: a new entry under `[dependencies]` breaks it.
