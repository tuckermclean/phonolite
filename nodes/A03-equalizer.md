# A03 — equalizer

| Track | Deps | Unlocks | Size |
|---|---|---|---|
| done | none | A07, F05 | S |

**Owns:** `src/eq.rs`

## Purpose

Imported from the code. `src/eq.rs` (the `eq` module) is the 10-band equalizer and its mapping onto the
decoder's 32 polyphase subbands, which mpg123's equalizer (and D01's `Decoder::eq`) scales. A subband is
`rate / 64` Hz wide (689 Hz at 44.1 kHz), while the classic bands (`FREQUENCIES`: 60, 170, 310, 600 Hz, 1, 3, 6,
12, 14 and 16 kHz) are spaced by octaves.

- **`Equalizer`**: on/off, a preamp and ten band gains in dB (`RANGE_DB` is ±12); the default is off and flat.
- **`subband_db(rate)`**: a subband that holds one or more band centres gets their average (at 44.1 kHz, 60 to
  600 Hz all fall in the first); one that holds none is interpolated on a log-frequency scale between the
  neighbouring bands at its centre frequency; above the top band it follows the top band.
- **`factors(balance, rate)`**: the linear factor per channel and subband: when on, `10^((band + preamp) / 20)`,
  else 1; times the balance (`-100` left only to `100` right only, clamped), which turns the quieter side down
  linearly while the louder side stays at unity.
- **`PRESETS`**: eight named curves (Flat, Bass boost, Treble boost, Loudness, Voice, Warm, Bright, Small
  speakers), Flat first.

It uses `num::pow` and `num::ln` (the `formats` area, not yet mapped) to keep libm out of the i486 build.

## Tests

Existing, inline in `src/eq.rs` (`eq::tests::`): `low_bands_share_the_first_subband`,
`bands_land_in_their_subbands_and_interpolate_between`, `mapping_follows_the_rate`,
`factors_combine_preamp_bands_and_balance` and `presets_stay_in_range`. A07's
`player::tests::equalizer_volume_and_balance_reach_the_output` hears the preamp through both decoders. Run them with
`PHONOLITE_REQUIRE_MPG123=1 PHONOLITE_REQUIRE_XVFB=1 cargo test -p phonolite --lib -- eq::tests::`.

## Changes

none: imported

## Gate

- **A03-AC-1** — At 44.1 kHz the first subband gets the average of the 60, 170, 310 and 600 Hz bands, and the 1 kHz band lands in the second subband (689 to 1378 Hz). *Verify:* `PHONOLITE_REQUIRE_MPG123=1 PHONOLITE_REQUIRE_XVFB=1 cargo test -p phonolite --lib -- --exact eq::tests::low_bands_share_the_first_subband` passes.
- **A03-AC-2** — At 44.1 kHz a band's gain lands in the subband holding its centre (3 kHz in the fifth, 16 kHz in the 24th); a subband holding no centre takes the value interpolated on a log-frequency scale between its neighbouring bands at its centre frequency (the fourth, at 2411.7 Hz, between 1 and 3 kHz); every subband above 16 kHz follows the top band. *Verify:* `PHONOLITE_REQUIRE_MPG123=1 PHONOLITE_REQUIRE_XVFB=1 cargo test -p phonolite --lib -- --exact eq::tests::bands_land_in_their_subbands_and_interpolate_between` passes.
- **A03-AC-3** — The mapping follows the rate: at 32 kHz (500 Hz subbands) the 1 kHz band lands in the third subband, at 44.1 kHz in the second. *Verify:* `PHONOLITE_REQUIRE_MPG123=1 PHONOLITE_REQUIRE_XVFB=1 cargo test -p phonolite --lib -- --exact eq::tests::mapping_follows_the_rate` passes.
- **A03-AC-4** — `factors` gives, when on, `10^((band + preamp) / 20)` per subband (+6 dB bands with a −6 dB preamp are unity; +6 dB alone is 1.9952623), times the balance: at 50 the left side is halved and the right stays at unity; the default equalizer (off and flat) gives the balance alone (−100: left unity, right 0); a balance above 100 is clamped. *Verify:* `PHONOLITE_REQUIRE_MPG123=1 PHONOLITE_REQUIRE_XVFB=1 cargo test -p phonolite --lib -- --exact eq::tests::factors_combine_preamp_bands_and_balance` passes.
- **A03-AC-5** — Every preset's preamp and bands lie within ±12 dB, and the first preset's bands are all 0 dB. *Verify:* `PHONOLITE_REQUIRE_MPG123=1 PHONOLITE_REQUIRE_XVFB=1 cargo test -p phonolite --lib -- --exact eq::tests::presets_stay_in_range` passes.
- **A03-AC-6** — The presets are the eight named curves of `PRESETS`, in that order and with those values; a rate of 0 is taken as 1 Hz; when off, the bands and preamp are ignored (every factor is the balance's); a balance below −100 is clamped. *Verify:* unpinned (`eq::tests::factors_combine_preamp_bands_and_balance` checks off only with flat bands, and clamping only above 100).

## Risks

- The shared low subband is a documented limit (README's "Not (yet) there"): at 44.1 kHz the four lowest bands
  cannot be told apart.
- The mapping is used for both decoders: mpg123 receives it as `EQ` commands (A07), the built-in decoder takes
  the factors directly (D02).
