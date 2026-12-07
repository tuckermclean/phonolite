# B10 — manifest-wording

| Track | Deps | Unlocks | Size |
|---|---|---|---|
| later | B01 | none | S |

**Owns:** `tests/manifest.rs`

## Purpose

The small docs change the owner agreed to at adoption (SPEC.md's State, planned item 4). `Cargo.toml` (B01) is out
of date in three places: its package description calls phonolite "a frontend to mpg123" though it also decodes with
its own decoder; its licence comment says the MPEG decoder is in `src/mpeg/`, where it is `mpeg/`; and its
dependency comment says "Audio is mpg123's job (a separate program)". After this node they say what README.md
says: a skinnable MP3 player for X11 that wears classic 2.x skins, drawn with protolith, decoding through mpg123 when
it is installed and with its own decoder when it is not.

## Tests

New, in `tests/manifest.rs`, reading `Cargo.toml` as text (`include_str!`):
- the description does not say "frontend to mpg123", and the file does not name `src/mpeg/` or say "Audio is
  mpg123's job".

## Changes

1. `Cargo.toml`: the description and the two comments; nothing else in the manifest changes.

## Gate

- **B10-AC-1** — `Cargo.toml`'s `description` does not contain "frontend to mpg123" and still names X11, classic skins and protolith. *Verify:* a test in `tests/manifest.rs` passes: `PHONOLITE_REQUIRE_MPG123=1 PHONOLITE_REQUIRE_XVFB=1 cargo test --test manifest`.
- **B10-AC-2** — `Cargo.toml` names no `src/mpeg/` and has no "Audio is mpg123's job"; its licence comment names `mpeg/` as the decoder's folder. *Verify:* a test in `tests/manifest.rs` passes: `PHONOLITE_REQUIRE_MPG123=1 PHONOLITE_REQUIRE_XVFB=1 cargo test --test manifest`.
- **B10-AC-3** — Nothing else in the manifest changed: the dependencies, workspace, profiles, `rust-version` and licence expression are as before. *Verify:* unpinned (the reviewer reads `git diff` of `Cargo.toml`).

## Risks

- The description is published with the crate if it is ever published; README.md's first sentence is the source to
  keep it in step with.
