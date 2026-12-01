# F01 — numeric

| Track | Deps | Unlocks | Size |
|---|---|---|---|
| done | none | A01, A03, F04, F05, S01 | S |

**Owns:** `src/num.rs`

## Purpose

Imported from the code. `src/num.rs` (the `num` module) holds small numeric helpers that keep big library code out
of the i486 build (AGENTS.md's "Size, on the i486 build"): decimal text in and out without std's general float
formatting and parsing (about 24 KB), and the elementary functions without musl's libm (about 17 KB). Each covers
only what phonolite needs.

- **`parse_decimal(s)`**: a plain decimal, trimmed: an optional sign, digits, an optional point and digits
  (`"-3.5"`, `"7."`, `".25"`). No exponent, `nan` or `inf`. The digits are gathered into an integer and divided by
  an exact power of ten, which rounds correctly while that integer is below 2^53 (with 16 or more significant
  digits it can be one unit in the last place off std's: `"92.87403708276331"`). An integer part longer than 18
  significant digits is refused; fraction digits past the 18th significant digit are ignored. A value below 1
  whose fraction runs past 18 digits before its 18th significant digit (`"0.0000000000000000001"`) panics: its
  scale indexes past the module's table of powers of ten.
- **`fixed(v, decimals)`**: `v` with exactly `decimals` digits after the point (at most 9), rounded half away from
  zero (std's `format!` rounds ties to even), with no minus sign when the result rounds to zero.
- **`ln`**, **`exp`**, **`pow`** (`exp(e · ln base)`), **`log10`** and **`sin_cos`**: series evaluations after
  range reduction (`ln` on the mantissa in (√½, √2] by the atanh series, `exp` on `r` with |r| ≤ ½ ln 2 and a
  power of two, `sin_cos` on |r| ≤ π/4 with the quadrant). `ln` of zero, a negative number or NaN is NaN, `ln(∞)`
  is ∞; `exp` above 709 is ∞, below −745 is 0. `sin_cos` reduces its argument plainly, for |x| up to a few turns.

Its users: `remote` (A01) writes and reads its decimals with `fixed` and `parse_decimal`, `eq` (A03) uses `pow`
and `ln`, `playlist` (F04) reads durations with `parse_decimal` (it writes whole seconds itself), `config` (F05)
parses and writes decimals, and `vis` (the `skin` area, not yet mapped) uses `sin_cos`, `pow` and `log10`.

## Tests

Existing, inline in `src/num.rs` (`num::tests::`): `decimals_parse_exactly`, `fixed_decimals` and
`elementary_functions_match_std`. Run them with
`PHONOLITE_REQUIRE_MPG123=1 PHONOLITE_REQUIRE_XVFB=1 cargo test -p phonolite --lib -- num::tests::`.

## Changes

none: imported

## Gate

- **F01-AC-1** — `parse_decimal` reads `"2.02"`, `"-3.5"`, `"50.000000"`, `"0"`, `"7."`, `".25"`, `"+1"`, `" 12.346 "` (trimmed) and `"26.12"` as those values, and gives exactly std's correctly rounded `parse::<f64>` result for `"0.1"`, `"123.456789"`, `"0.000001"`, `"99999.99999"`, `"1.0000000000000002"` and `"3.14159265358979"`. *Verify:* `PHONOLITE_REQUIRE_MPG123=1 PHONOLITE_REQUIRE_XVFB=1 cargo test -p phonolite --lib -- --exact num::tests::decimals_parse_exactly` passes.
- **F01-AC-2** — `parse_decimal` gives `None` for `""`, `"-"`, `"."`, `"1e5"`, `"1.2.3"`, `"abc"`, `"1,5"`, `"--1"`, `"nan"`, `"inf"` and an integer part past 18 digits (`"1234567890123456789012"`). *Verify:* `PHONOLITE_REQUIRE_MPG123=1 PHONOLITE_REQUIRE_XVFB=1 cargo test -p phonolite --lib -- --exact num::tests::decimals_parse_exactly` passes.
- **F01-AC-3** — `fixed` writes exactly the given number of decimals (`12.3456` to 3 is `12.346`, `1.5` to 4 is `1.5000`, `2.0` to 0 is `2` with no point), rounds ties away from zero (`0.125` to 2 is `0.13`), and writes no minus sign for a negative value that rounds to zero (`-0.0004` to 3 is `0.000`) while keeping it otherwise (`-3.5` to 2 is `-3.50`). *Verify:* `PHONOLITE_REQUIRE_MPG123=1 PHONOLITE_REQUIRE_XVFB=1 cargo test -p phonolite --lib -- --exact num::tests::fixed_decimals` passes.
- **F01-AC-4** — `ln` and `log10` agree with std's within 1e-12 (relative, or absolute below 1) from 1e-300 to 1e300 at the test's points (√½, √2, 689.0625 and 16000 among them), and `ln` of 0 and of −1 is NaN; `exp` agrees with std's within the same bound from −700 to 700 and is ∞ at 800; `pow(10, 0.3)` is 1.9952623149688795 and `pow(400, 0.5)` is 20 within that bound. *Verify:* `PHONOLITE_REQUIRE_MPG123=1 PHONOLITE_REQUIRE_XVFB=1 cargo test -p phonolite --lib -- --exact num::tests::elementary_functions_match_std` passes.
- **F01-AC-5** — `sin_cos(x)` agrees with std's `sin` and `cos` within 1e-14 for `x = 0.17·i`, `i` from −40 to 40 (every quadrant up to |x| = 6.8). *Verify:* `PHONOLITE_REQUIRE_MPG123=1 PHONOLITE_REQUIRE_XVFB=1 cargo test -p phonolite --lib -- --exact num::tests::elementary_functions_match_std` passes.
- **F01-AC-6** — `ln(∞)` is ∞; `ln` of a subnormal is normalized first; `exp` below −745 is 0 and `exp(NaN)` is NaN; `fixed` takes at most 9 decimals; `parse_decimal` ignores fraction digits past its 18th significant digit rather than refusing them. *Verify:* unpinned (the tests use no infinite, subnormal or below −745 argument, no more than 4 decimals, and no decimal whose digits run past the 18th; a scratch edit breaking each of these passed them).

## Risks

- Accuracy is checked only at the test's points; the helpers are meant for the modest ranges the equalizer and
  visualizer use, and `sin_cos` is not exact for large arguments.
- `parse_decimal` panics on a value below 1 whose fraction runs past 18 digits before its 18th significant digit
  (Purpose), and it reads text from files a user may hand phonolite: an M3U `#EXTINF` duration, a PLS
  `Length<n>`, and `phonolite.conf`'s preamp and bands. No test covers it; changing it is a later node's work.
- Replacing a helper with std's float formatting or libm would pass the tests but grow the i486 build; that budget
  is `tools/build-i486.sh`'s, not this module's tests.
