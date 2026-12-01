# W09 — crate-roots

| Track | Deps | Unlocks | Size |
|---|---|---|---|
| done | A01, A02, A03, A04, A05, A06, A07, D01, D02, F01, F02, F03, F04, F05, S01, S04, W08 | none | S |

**Owns:** `src/lib.rs`, `src/main.rs`

## Purpose

Imported from the code. The two roots of the `phonolite` crate.

- **`src/lib.rs`**, the library: its doc comment says what phonolite is and lists the modules. It declares every
  top-level module public, so each can be tested on its own: `app` (W08), `audio` (A06), `builtin` (D02), `config`
  (F05), `engine` (A02), `eq` (A03), `inflate` (F02), `num` (F01), `oss` (A04), `player` (A07), `playlist` (F04),
  `pulse` (A05), `remote` (A01), `skin` (S04), `vis` (S01) and `zip` (F03). It re-exports the decoder crate (D01) as
  `mpeg`, and its `testsignal` module, hidden from the docs, for the tests. It denies `unsafe_code` everywhere
  (A04's `oss` allows it for itself), and warns on missing docs, Rust 2018 idioms and unreachable `pub`.
- **`src/main.rs`**, the `phonolite` binary, which forbids `unsafe_code`. It reads the command line, opens the
  display, and runs W08's `App` step by step until it quits. Its options: `-s`/`--skin PATH`; `-o`/`--output MODULE`
  (out123 with that output module); `--sink COMMAND` (a program reading raw 16-bit stereo, split on whitespace);
  `--mpg123 PATH`; `--decoder auto|mpg123|builtin` (`built-in` too; auto prefers mpg123 if it runs, A07's
  `prefer_mpg123`); `--dsp DEVICE` (A04); `--fps N` (default 30); `--rate HZ` (8000 to 192000, default A06's 44100);
  `--no-config`; `-h`/`--help`; `-V`/`--version`; `--` ends the options. Any other argument is a file, folder,
  playlist or URL to play. The output is `--sink` if given, else `--dsp`, else out123 with `--output`, else A07's
  `Output::choose` at the rate. The settings folder is F05's `config::dir()`. An unknown option or a bad value exits
  with status 2 and a message on stderr; a display that cannot be opened, an `App` that cannot start, or a failing
  step exits with status 1. The help text lists the keys.

## Tests

None run these files directly. Every test reaches the library through `src/lib.rs` (the inline modules are
compiled as its children, and `tests/xvfb.rs` uses `phonolite::` paths), and no test runs the binary. A04's
`oss::tests::no_unsafe_anywhere_else` reads both files and allows the lines naming `unsafe_code`. CI's clippy and
doc steps (`-D warnings`) turn the library's lint warnings into failures.

## Changes

none: imported

## Gate

- **W09-AC-1** — `src/lib.rs` declares `app`, `audio`, `builtin`, `config`, `engine`, `eq`, `inflate`, `num`, `oss`, `player`, `playlist`, `pulse`, `remote`, `skin`, `vis` and `zip` as public modules, re-exports `phonolite_mpeg` as `mpeg` and its `testsignal` (hidden from the docs), denies `unsafe_code`, and warns on missing docs, Rust 2018 idioms and unreachable `pub`. *Verify:* unpinned (every test compiles through it, but no test checks the lints or the list; dropping any module but `app` from it breaks the library's build, and dropping `app` breaks the binary's and `tests/xvfb.rs`'s).
- **W09-AC-2** — The binary takes `-s`/`--skin`, `-o`/`--output`, `--sink`, `--mpg123`, `--decoder auto|mpg123|builtin|built-in`, `--dsp`, `--fps`, `--rate` (8000 to 192000 Hz), `--no-config`, `-h`/`--help`, `-V`/`--version` and `--`; any other argument is a file to play; the output is `--sink`, else `--dsp`, else out123 with `--output`, else `Output::choose`; an unknown option or a bad value exits with status 2, a display that cannot be opened, an `App` that cannot start or a failing step with status 1; the binary forbids `unsafe_code`. *Verify:* unpinned (no test runs the binary).

## Risks

- `src/lib.rs`'s doc comment and the binary's help text and doc comment still call phonolite "a frontend to mpg123",
  and the library's doc comment maps the equalizer onto "mpg123's 32 subbands". Since the built-in decoder, mpg123
  is optional. SPEC.md plans a small docs change for the same words in `Cargo.toml`.
- A module added to the crate must be declared here, so a node that adds one changes `src/lib.rs` and needs W09
  among its deps. W09's own deps are then not extended to the new module: that would make a cycle.
- `--sink` splits its command on whitespace, so an argument holding a space cannot be passed. `--rate` applies
  to both decoders, so a `--sink` must expect that rate (the help text says so).
- The binary has no test; its options are checked only by hand.
