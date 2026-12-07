# F06 — decimal-overflow

| Track | Deps | Unlocks | Size |
|---|---|---|---|
| now | F01, F04, F05 | none | S |

**Owns:** `tests/decimals.rs`
**Resolves:** #12

## Purpose

`num::parse_decimal` (F01) panics with an index out of bounds on a decimal below 1 whose fraction runs past 18
digits before its 18th significant digit (`"0.0000000000000000001"`): leading zeros after the point raise the scale without counting
as significant digits, and the scale then indexes past `POW10`'s 19 entries. F01's Risks record it. It is
reached from files a user may hand phonolite: an M3U `#EXTINF` duration, a PLS `Length<n>` and
`phonolite.conf`'s `eq_preamp` and `eq_bands`, so a downloaded playlist or a hand-edited config can crash it.

After this node `parse_decimal` never panics. Its doc comment already says digits past the 18th are ignored; the
rule now holds for every input: fraction digits past the 18th decimal place or past the 18th significant digit,
whichever comes first, are ignored, so such a value reads as the nearest value with those digits dropped
(`"0.0000000000000000001"` reads as 0). Its other results are unchanged.

## Tests

New, in `tests/decimals.rs` (`num`, `playlist` and `config` are public):
- `parse_decimal` on the issue's example, its negative, and long fractions;
- the same values through `playlist::parse_m3u`, `playlist::parse_pls` and `Config::from_text`;
- a seeded, deterministic fuzz of decimal strings (sign, up to 20 integer digits, up to 40 fraction digits, runs of
  leading zeros), compared with std's `parse::<f64>`.

F01's inline `num::tests` stay as they are and pass.

## Changes

1. `src/num.rs`: `parse_decimal` stops reading fraction digits once the scale reaches 18, and its doc comment
   states the rule above.

## Gate

- **F06-AC-1** — `parse_decimal("0.0000000000000000001")` returns `Some(v)` with `|v| ≤ 1e-18`, without a panic; so does the same with a minus sign, and with 40 fraction digits (`"0."` then 39 zeros and a 1). *Verify:* a test in `tests/decimals.rs` passes: `PHONOLITE_REQUIRE_MPG123=1 PHONOLITE_REQUIRE_XVFB=1 cargo test --test decimals`.
- **F06-AC-2** — Through the files: `parse_m3u` of `#EXTINF:0.0000000000000000001,x` then `a.mp3` gives the entry `a.mp3` titled `x` with a duration of at most 1e-18 s; `parse_pls` with `File1=a.mp3` and `Length1=0.0000000000000000001` gives `a.mp3` with such a duration; `Config::from_text` with `eq_preamp=0.0000000000000000001` and `eq_bands=` that value ten times gives a preamp and bands within 1e-18 of 0; none panics. *Verify:* a test in `tests/decimals.rs` passes: `PHONOLITE_REQUIRE_MPG123=1 PHONOLITE_REQUIRE_XVFB=1 cargo test --test decimals`.
- **F06-AC-3** — A seeded fuzz of at least 10,000 decimal strings with up to 20 integer and up to 40 fraction digits never panics; each `Some(v)` is within 1e-15 relative, or 1e-18 absolute, of std's `parse::<f64>` of the same string, and `None` comes only for an integer part past 18 significant digits. *Verify:* a test in `tests/decimals.rs` passes: `PHONOLITE_REQUIRE_MPG123=1 PHONOLITE_REQUIRE_XVFB=1 cargo test --test decimals`.
- **F06-AC-4** — F01's results are unchanged: its tests pass as they are. *Verify:* `PHONOLITE_REQUIRE_MPG123=1 PHONOLITE_REQUIRE_XVFB=1 cargo test -p phonolite --lib -- num::tests::` passes.
- **F06-AC-5** — `parse_decimal`'s doc comment states which digits it ignores and that it does not panic. *Verify:* unpinned (a doc comment; the reviewer reads it against AC-1 and AC-3).
- **F06-AC-6** — The i486 build stays within its size budget (no std float parsing pulled in). *Verify:* recorded run (CI's `i486` job on the PR's head).

## Risks

- F01-AC-6 (unpinned) says fraction digits past the 18th significant digit are ignored; this node keeps that and
  adds the 18th decimal place as a second limit. A value like `"0.000000000000000000123"` (about 1.2e-19) then
  reads as 0, not as 1.23e-19; nothing phonolite reads needs that precision.
- Using std's `parse::<f64>` in the library would fix the panic but add about 24 KB to the i486 build (AGENTS.md's
  "Size, on the i486 build"); the fuzz may use it, since tests are not in the binary.
