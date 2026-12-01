# S01 — visualizer

| Track | Deps | Unlocks | Size |
|---|---|---|---|
| done | A06, F01 | F05, W02, W04, W08, W09 | S |

**Owns:** `src/vis.rs`

## Purpose

Imported from the code. `src/vis.rs` (the `vis` module) is the main window's visualizer: a spectrum analyzer of 19
bars with falling peaks, and an oscilloscope, both drawn in a skin's `viscolor.txt` colors (S04 reads them into
`Skin::viscolor`). The application (W08) feeds it the pump's recent samples (A06's history) and chooses the
mode, and the main pane (W04) draws it; F05 keeps the mode between runs.

- **`Mode`**: `Spectrum`, `Scope` or `Off`; `next` cycles them in that order, which clicking the visualizer does.
- **`fft(re, im)`**: an in-place radix-2 FFT (bit-reversal, then butterflies with twiddles from F01's `sin_cos`);
  the length must be a power of two.
- **`Spectrum::with_rate(rate)`**: a Hann window over `FFT_SIZE` (512) samples, and 20 bin edges spaced
  logarithmically from 40 Hz to 16 kHz (F01's `pow`), the top capped at 95% of the rate's Nyquist frequency, each
  edge clamped to bins 1..=256 and pushed up so every bar has at least one bin of its own. `new()` is
  `with_rate(audio::RATE)`; `bins(k)` gives bar `k`'s bins.
- **`levels(samples)`**: windows the samples, runs the FFT, takes each bar's loudest bin normalised so a
  full-scale sine reaches 0 dB, and maps 54 dB (`RANGE_DB`) below full scale to an empty bar and full scale to
  `HEIGHT` (16) pixels (F01's `log10`).
- **`update(samples)`**: one frame (about 30 a second): a bar rises at once to its level and falls 1.5 px a frame;
  a peak follows a rising bar, holds 12 frames, then falls 0.5 px a frame; `None` is silence. `is_idle` is true
  once every bar and peak is below half a pixel.
- **Drawing**: `draw_background` fills with color 0 and puts color 1 on every other pixel (odd x) of every other
  row (even y); `draw_spectrum` draws bar `k` 3 px wide at x = 4k, row `y` (0 at the top) in color `2 + y`, and
  each peak as a row in color 23; `draw_scope` maps one sample per column (sample `x · len / width`) to a row,
  joins each column to the previous one vertically, and colors each pixel by its distance from the center line,
  colors 18 (center) to 22.

## Tests

Existing, inline in `src/vis.rs` (`vis::tests::`): `fft_matches_a_naive_dft`,
`a_tone_lights_its_bar_and_full_scale_reaches_the_top`, `bars_fall_and_peaks_hold` and
`drawing_uses_the_skin_colors`. Run them with
`PHONOLITE_REQUIRE_MPG123=1 PHONOLITE_REQUIRE_XVFB=1 cargo test -p phonolite --lib -- vis::tests::`. The app's
main pane draws the visualizer in its own tests and in `tests/xvfb.rs`.

## Changes

none: imported

## Gate

- **S01-AC-1** — `fft` of a 64-point real sequence equals a naive DFT's real and imaginary parts within 1e-4 in every bin. *Verify:* `PHONOLITE_REQUIRE_MPG123=1 PHONOLITE_REQUIRE_XVFB=1 cargo test -p phonolite --lib -- --exact vis::tests::fft_matches_a_naive_dft` passes.
- **S01-AC-2** — At 44.1 kHz, a full-scale sine at 100, 1000, 1875 or 8000 Hz raises the bar whose bins hold its frequency above 15.5 px, while the bar at the other end of the range (the first for a tone in the upper bars, else the last) stays below 3 px; a 1000 Hz sine at −24 dB raises no bar more than 0.5 px above 16 · 30/54 px; silence gives every bar 0. *Verify:* `PHONOLITE_REQUIRE_MPG123=1 PHONOLITE_REQUIRE_XVFB=1 cargo test -p phonolite --lib -- --exact vis::tests::a_tone_lights_its_bar_and_full_scale_reaches_the_top` passes.
- **S01-AC-3** — After one `update` with a full-scale 1000 Hz tone, a frame of silence lowers the highest bar by exactly 1.5 px while its peak stays where it was; 12 more frames of silence have lowered the peak; 100 more leave the spectrum idle. At 44100, 22050 and 11025 Hz each bar's bins start where the previous bar's end, and the last bar ends at or below bin 256 (the Nyquist frequency). *Verify:* `PHONOLITE_REQUIRE_MPG123=1 PHONOLITE_REQUIRE_XVFB=1 cargo test -p phonolite --lib -- --exact vis::tests::bars_fall_and_peaks_hold` passes.
- **S01-AC-4** — In a 76×16 area with distinct colors: a full bar 0 with its peak at the top shows color 23 at the top and color 17 on the bottom row; a 4 px bar 1 (x = 4) shows color 14 on row 12 and the background (color 0) on row 11; the gap column x = 3 shows a color 1 dot on row 0. The scope of silence draws the center line (row 7) in color 18; a full-scale square wave reaches row 0 in color 22, and its jump from high to low is joined (column 38, row 8, in color 18). `Mode::next` three times from `Spectrum` returns to `Spectrum`. *Verify:* `PHONOLITE_REQUIRE_MPG123=1 PHONOLITE_REQUIRE_XVFB=1 cargo test -p phonolite --lib -- --exact vis::tests::drawing_uses_the_skin_colors` passes.
- **S01-AC-5** — The range shown is 54 dB (a −24 dB tone's bar is only bounded from above); the bars span 40 Hz to 16 kHz; every bar has at least one bin of its own; each edge is clamped to bins 1..=256; a peak holds exactly 12 frames and then falls 0.5 px a frame; `is_idle` waits for every bar and peak to drop below half a pixel; bars are 3 px wide; the background's dots are on every other row only; the scope reads sample `x · len / width` for column `x`; `Mode::next` goes `Spectrum` → `Scope` → `Off` in that order (only the three-step cycle is checked); `fft` panics on a length that is not a power of two. *Verify:* unpinned (scratch edits setting `RANGE_DB` to 60, the top frequency to 9 kHz, dropping the one-bin push, a 2-frame hold, a 1 px peak fall and 2 px bars each passed the tests; so did clamping the edges to 0..=256 or to 1..=512 (the 95% cap alone keeps the last bar within bin 256 at the tested rates), an idle threshold of 2 px, dots on every row, and reading sample `x` (the test's sample counts equal the width)).

## Risks

- The visualizer runs about 30 times a second: AGENTS.md asks for CPU to be measured before and after any change
  to it, on the i486 build; the window and FFT are `f32` with twiddles from F01, not libm.
- At 44.1 kHz the lowest edges round to the same bin, so the first ten bars are pushed up to one bin each (bins 1
  to 10); at 22050 Hz and below the top edge is 95% of the Nyquist frequency (bin 243), not 16 kHz. Only
  contiguity and the Nyquist bound are tested.
