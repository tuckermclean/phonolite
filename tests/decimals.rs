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
