//! Pins F01-AC-6: the edge behaviour of `phonolite::num` that F06 keeps.

use phonolite::num::{exp, fixed, ln, parse_decimal};

fn close(a: f64, b: f64) -> bool {
    (a - b).abs() <= 1e-12 * b.abs().max(1.0)
}

#[test]
fn f01_ac6_ln_of_infinity_is_infinity() {
    assert_eq!(ln(f64::INFINITY), f64::INFINITY);
}

#[test]
fn f01_ac6_ln_of_subnormal_is_normalized_first() {
    for x in [5e-324, 1e-310, 2.5e-315] {
        assert!(x > 0.0 && x < f64::MIN_POSITIVE, "{x} is subnormal");
        assert!(close(ln(x), x.ln()), "ln {x}: {} vs {}", ln(x), x.ln());
    }
}

#[test]
fn f01_ac6_exp_below_minus_745_is_zero_and_nan_is_nan() {
    for x in [-745.5, -746.0, -800.0, -1000.0, -1e6] {
        assert_eq!(exp(x), 0.0, "exp {x}");
    }
    assert!(exp(f64::NAN).is_nan());
}

#[test]
fn f01_ac6_fixed_takes_at_most_9_decimals() {
    assert_eq!(fixed(1.5, 9), "1.500000000");
    for d in [10, 12, 18] {
        assert_eq!(fixed(1.5, d), "1.500000000", "{d} decimals");
        assert_eq!(fixed(-0.25, d), "-0.250000000", "{d} decimals");
    }
}

#[test]
fn f01_ac6_parse_decimal_ignores_fraction_digits_past_the_18th_significant() {
    for (s, kept) in [
        ("1.23456789012345678999", "1.23456789012345678"),
        ("123.4567890123456789012", "123.456789012345678"),
        ("-1.23456789012345678999", "-1.23456789012345678"),
    ] {
        let got = parse_decimal(s).unwrap_or_else(|| panic!("{s} was refused"));
        let want: f64 = kept.parse().unwrap();
        assert!((got - want).abs() <= 1e-15 * want.abs(), "{s}: {got} vs {want}");
    }
}

// ---- F06: parse_decimal never panics on long fractions ----

use phonolite::config::Config;
use phonolite::playlist::{parse_m3u, parse_pls};
use std::panic::catch_unwind;
use std::path::Path;

/// The rule of F06: fraction digits past the 18th decimal place or past the
/// 18th significant digit, whichever comes first, are dropped.
fn kept_by_rule(s: &str) -> String {
    let (sign, body) = match s.as_bytes()[0] {
        b'-' => ("-", &s[1..]),
        b'+' => ("", &s[1..]),
        _ => ("", s),
    };
    let (int, frac) = body.split_once('.').unwrap_or((body, ""));
    let mut sig = int.trim_start_matches('0').len();
    let mut kept = String::new();
    for c in frac.chars() {
        if kept.len() == 18 || sig == 18 {
            break;
        }
        if sig > 0 || c != '0' {
            sig += 1;
        }
        kept.push(c);
    }
    format!("{sign}{}.{kept}0", if int.is_empty() { "0" } else { int })
}

fn zeros_then(zeros: usize, digits: &str) -> String {
    format!("0.{}{digits}", "0".repeat(zeros))
}

#[test]
fn f06_ac1_the_issue_example_reads_as_a_tiny_value_without_panic() {
    let forty = zeros_then(39, "1");
    assert_eq!(forty.len() - 2, 40);
    for s in ["0.0000000000000000001".to_string(), "-0.0000000000000000001".to_string(), forty, format!("-{}", zeros_then(39, "1"))] {
        let got = catch_unwind(|| parse_decimal(&s)).unwrap_or_else(|_| panic!("F06-AC-1: {s} panicked"));
        let v = got.unwrap_or_else(|| panic!("F06-AC-1: {s} was refused"));
        assert!(v.abs() <= 1e-18, "F06-AC-1: {s} read as {v}");
    }
}

#[test]
fn f06_ac1_long_fractions_follow_the_ignore_rule() {
    for zeros in [16, 17, 18, 19, 25, 39] {
        for digits in ["1", "7", "123456789", "98765432109876543210"] {
            for sign in ["", "-", "+"] {
                let s = format!("{sign}{}", zeros_then(zeros, digits));
                let got = catch_unwind(|| parse_decimal(&s)).unwrap_or_else(|_| panic!("F06-AC-1: {s} panicked"));
                let v = got.unwrap_or_else(|| panic!("F06-AC-1: {s} was refused"));
                let want: f64 = kept_by_rule(&s).parse().unwrap();
                assert!((v - want).abs() <= 1e-15 * want.abs() || (v - want).abs() <= 1e-18, "F06-AC-1: {s} read as {v}, rule says {want}");
                if zeros >= 18 {
                    assert!(v.abs() <= 1e-18, "F06-AC-1: {s} read as {v}");
                }
            }
        }
    }
}

#[test]
fn f06_ac2_m3u_duration_through_the_file() {
    let base = Path::new("/music");
    let list = parse_m3u("#EXTINF:0.0000000000000000001,x\na.mp3\n", base);
    assert_eq!(list.len(), 1, "F06-AC-2: {list:?}");
    assert_eq!(list[0].path, base.join("a.mp3").to_string_lossy());
    assert_eq!(list[0].title.as_deref(), Some("x"));
    let d = list[0].duration.expect("F06-AC-2: m3u duration was refused");
    assert!((0.0..=1e-18).contains(&d), "F06-AC-2: duration {d}");
}

#[test]
fn f06_ac2_pls_duration_through_the_file() {
    let base = Path::new("/music");
    let list = parse_pls("[playlist]\nFile1=a.mp3\nLength1=0.0000000000000000001\n", base);
    assert_eq!(list.len(), 1, "F06-AC-2: {list:?}");
    assert_eq!(list[0].path, base.join("a.mp3").to_string_lossy());
    let d = list[0].duration.expect("F06-AC-2: pls duration was refused");
    assert!((0.0..=1e-18).contains(&d), "F06-AC-2: duration {d}");
}

#[test]
fn f06_ac2_config_eq_values_through_the_file() {
    let tiny = "0.0000000000000000001";
    let text = format!("eq_preamp={tiny}\neq_bands={}\n", [tiny; 10].join(","));
    let c = Config::from_text(&text);
    assert!(c.eq.preamp.abs() <= 1e-18, "F06-AC-2: preamp {}", c.eq.preamp);
    for (i, b) in c.eq.bands.iter().enumerate() {
        assert!(b.abs() <= 1e-18, "F06-AC-2: band {i} is {b}");
    }
}

struct SplitMix(u64);

impl SplitMix {
    fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }
    fn below(&mut self, n: u64) -> usize {
        (self.next() % n) as usize
    }
}

/// `len` digits, starting with a run of zeros about half the time.
fn digits(r: &mut SplitMix, len: usize, zero_run: bool) -> String {
    let lead = if zero_run && r.below(2) == 0 { r.below(len as u64 + 1) } else { 0 };
    (0..len).map(|i| if i < lead { '0' } else { char::from(b'0' + r.below(10) as u8) }).collect()
}

#[test]
fn f06_ac3_seeded_fuzz_never_panics_and_agrees_with_std() {
    let mut r = SplitMix(0x5EED_F006);
    let mut failures = Vec::new();
    let (mut some, mut none) = (0, 0);
    for _ in 0..20_000 {
        let sign = ["", "-", "+"][r.below(3)];
        let small = r.below(2) == 0;
        let int_len = if small { r.below(2) } else { r.below(21) };
        let int = digits(&mut r, int_len, true);
        let point = r.below(4) != 0;
        let frac_len = if point { r.below(41) } else { 0 };
        let mut frac = digits(&mut r, frac_len, true);
        if small && frac_len > 0 && r.below(2) == 0 {
            // a long run of zeros, then a few digits: the shape that panicked
            let zeros = 15 + r.below(25);
            let tail_len = r.below(6);
            let tail = digits(&mut r, tail_len, false);
            frac = format!("{}{tail}", "0".repeat(zeros.min(40))).chars().take(40).collect();
        }
        let mut s = format!("{sign}{int}{}{frac}", if point { "." } else { "" });
        if !s.bytes().any(|b| b.is_ascii_digit()) {
            s.push('0');
        }
        let sig_int = int.trim_start_matches('0').len();
        match catch_unwind(|| parse_decimal(&s)) {
            Err(_) => failures.push(format!("{s}: panicked")),
            Ok(None) => {
                none += 1;
                if sig_int <= 18 {
                    failures.push(format!("{s}: refused with {sig_int} significant integer digits"));
                }
            }
            Ok(Some(v)) => {
                some += 1;
                if sig_int > 18 {
                    failures.push(format!("{s}: read as {v}, but its integer part is past 18 digits"));
                    continue;
                }
                let want: f64 = s.parse().unwrap();
                let err = (v - want).abs();
                if !(err <= 1e-15 * want.abs() || err <= 1e-18) {
                    failures.push(format!("{s}: read as {v}, std says {want}"));
                }
            }
        }
    }
    assert!(some > 5_000 && none > 100, "fuzz mix: {some} read, {none} refused");
    assert!(failures.is_empty(), "F06-AC-3: {} failures, first: {:?}", failures.len(), &failures[..failures.len().min(5)]);
}
