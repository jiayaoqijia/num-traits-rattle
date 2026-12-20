// Copyright 2026 The num-traits-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

//! Writes cases for the vector test, with the answers of the Rust crate `num-traits` 0.2.19 in a release build.
//!
//! A case is a line `TYPE METHOD A B C N|ANSWER`. A, B and C are numbers of the type in base 10, and N is a `u64`: the
//! method takes those that it needs. For `f32` and `f64`, A is the float's bits. A method `KIND:OTHER` is a conversion
//! to or from the type OTHER. The line of `from_str_radix` is `TYPE from_str_radix RADIX|TEXT|ANSWER`.
//!
//! An answer is a number, `true` or `false`, `None` or `Some(..)`, two values with a comma between them, bytes as
//! hexadecimal digits, a float as `f` and its bits or as `fNaN`, `Ok(..)` or `Err(KIND)`, or `panic`.

use num_traits::ops::overflowing::{OverflowingAdd, OverflowingMul, OverflowingSub};
use num_traits::*;
use std::fmt::Display;
use std::io::Write;
use std::num::Wrapping;
use std::panic::{catch_unwind, AssertUnwindSafe};

struct Random {
    state: u64,
}

impl Random {
    fn next(&mut self) -> u64 {
        self.state = self.state.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut z = self.state;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        z ^ (z >> 31)
    }

    fn wide(&mut self) -> u128 {
        (self.next() as u128) << 64 | self.next() as u128
    }
}

fn opt<T: Display>(value: Option<T>) -> String {
    match value {
        Some(value) => format!("Some({})", value),
        None => "None".to_string(),
    }
}

fn pair<T: Display, U: Display>(value: (T, U)) -> String {
    format!("{},{}", value.0, value.1)
}

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|byte| format!("{:02x}", byte)).collect()
}

/// A float is written as its bits, so that the two zeros stay apart. Any NaN is written as `fNaN`.
trait Shown {
    fn shown(&self) -> String;
}

macro_rules! shown {
    ($($T:ident)*) => {$(
        impl Shown for $T {
            fn shown(&self) -> String {
                format!("{}", self)
            }
        }
    )*};
}

shown!(u8 u16 u32 u64 u128 usize i8 i16 i32 i64 i128 isize);

impl Shown for f32 {
    fn shown(&self) -> String {
        if self.is_nan() { "fNaN".to_string() } else { format!("f{}", self.to_bits()) }
    }
}

impl Shown for f64 {
    fn shown(&self) -> String {
        if self.is_nan() { "fNaN".to_string() } else { format!("f{}", self.to_bits()) }
    }
}

fn shown_opt<T: Shown>(value: Option<T>) -> String {
    match value {
        Some(value) => format!("Some({})", value.shown()),
        None => "None".to_string(),
    }
}

fn guarded(run: impl FnOnce() -> String) -> String {
    match catch_unwind(AssertUnwindSafe(run)) {
        Ok(answer) => answer,
        Err(_) => "panic".to_string(),
    }
}

fn kind(error: &std::num::ParseIntError) -> &'static str {
    match error.kind() {
        std::num::IntErrorKind::Empty => "Empty",
        std::num::IntErrorKind::InvalidDigit => "InvalidDigit",
        std::num::IntErrorKind::PosOverflow => "PosOverflow",
        std::num::IntErrorKind::NegOverflow => "NegOverflow",
        _ => "Other",
    }
}

/// The ends of every integer type, and their neighbours, as far as an `i128` or a `u128` holds them.
fn marks() -> (Vec<i128>, Vec<u128>) {
    let mut signed: Vec<i128> = vec![0, 1, 2, 3, 7, 10, 100, -1, -2, -3, -7, -100];
    let mut unsigned: Vec<u128> = vec![0, 1, 2, 3, 7, 10, 100];
    for bits in [8u32, 16, 32, 64, 128] {
        // 2^(bits-1) and 2^bits, each with its neighbours, and their negatives
        for shift in [bits - 1, bits] {
            for delta in [-2i128, -1, 0, 1, 2] {
                if shift < 127 {
                    signed.push((1i128 << shift) + delta);
                    signed.push(-(1i128 << shift) + delta);
                }
                if shift < 128 {
                    unsigned.push((1u128 << shift).wrapping_add(delta as u128));
                }
            }
        }
        // half the width, where a product starts to overflow
        signed.push(1i128 << (bits / 2));
        signed.push((1i128 << (bits / 2)) - 1);
        signed.push(-(1i128 << (bits / 2)));
        unsigned.push(1u128 << (bits / 2));
        unsigned.push((1u128 << (bits / 2)) - 1);
    }
    signed.extend([i128::MIN, i128::MIN + 1, i128::MIN + 2, i128::MAX, i128::MAX - 1, i128::MAX - 2]);
    unsigned.extend([u128::MAX, u128::MAX - 1, u128::MAX - 2]);
    (signed, unsigned)
}

const AMOUNTS: [u64; 22] = [
    0, 1, 2, 7, 8, 9, 15, 16, 17, 31, 32, 33, 63, 64, 65, 127, 128, 129, 255, 256, 4294967294, 4294967295,
];

const EXPONENTS: [u64; 22] = [
    0, 1, 2, 3, 4, 5, 7, 8, 15, 16, 31, 32, 63, 64, 127, 128, 255, 65535, 4294967295, 4294967296, 4294967297,
    18446744073709551615,
];

macro_rules! conversions {
    ($out:ident, $S:ident, $a:ident; $($T:ident $to:ident $from:ident;)*) => {$(
        writeln!($out, "{} to:{} {} 0 0 0|{}", stringify!($S), stringify!($T), $a.shown(),
            shown_opt($a.$to())).unwrap();
        writeln!($out, "{} as:{} {} 0 0 0|{}", stringify!($S), stringify!($T), $a.shown(),
            AsPrimitive::<$T>::as_($a).shown()).unwrap();
        writeln!($out, "{} w:to:{} {} 0 0 0|{}", stringify!($S), stringify!($T), $a.shown(),
            shown_opt(Wrapping($a).$to())).unwrap();
    )*};
}

macro_rules! from_conversions {
    ($out:ident, $S:ident, $a:ident, $from:ident; $($T:ident)*) => {$(
        writeln!($out, "{} from:{} {} 0 0 0|{}", stringify!($S), stringify!($T), $a,
            opt(<$T as FromPrimitive>::$from($a))).unwrap();
        writeln!($out, "{} numcast:{} {} 0 0 0|{}", stringify!($S), stringify!($T), $a,
            opt(<$T as NumCast>::from($a))).unwrap();
        writeln!($out, "{} cast:{} {} 0 0 0|{}", stringify!($S), stringify!($T), $a, opt(cast::<$S, $T>($a))).unwrap();
        writeln!($out, "{} w:from:{} {} 0 0 0|{}", stringify!($S), stringify!($T), $a,
            opt(<Wrapping<$T> as FromPrimitive>::$from($a).map(|w| w.0))).unwrap();
        writeln!($out, "{} w:numcast:{} {} 0 0 0|{}", stringify!($S), stringify!($T), $a,
            opt(<Wrapping<$T> as NumCast>::from(Wrapping($a)).map(|w| w.0))).unwrap();
    )*};
}

macro_rules! all_conversions {
    ($out:ident, $S:ident, $a:ident) => {
        conversions! {
            $out, $S, $a;
            u8 to_u8 from_u8; u16 to_u16 from_u16; u32 to_u32 from_u32; u64 to_u64 from_u64; u128 to_u128 from_u128;
            usize to_usize from_usize; i8 to_i8 from_i8; i16 to_i16 from_i16; i32 to_i32 from_i32;
            i64 to_i64 from_i64; i128 to_i128 from_i128; isize to_isize from_isize; f32 to_f32 from_f32;
            f64 to_f64 from_f64;
        }
    };
}

macro_rules! unary {
    ($out:ident, $T:ident, $a:expr; $($name:literal $value:expr;)*) => {$(
        writeln!($out, "{} {} {} 0 0 0|{}", stringify!($T), $name, $a, $value).unwrap();
    )*};
}

macro_rules! binary {
    ($out:ident, $T:ident, $a:ident, $b:ident; $($name:literal $value:expr;)*) => {$(
        writeln!($out, "{} {} {} {} 0 0|{}", stringify!($T), $name, $a, $b, guarded(|| $value)).unwrap();
    )*};
}

macro_rules! ternary {
    ($out:ident, $T:ident, $a:ident, $b:ident, $c:ident; $($name:literal $value:expr;)*) => {$(
        writeln!($out, "{} {} {} {} {} 0|{}", stringify!($T), $name, $a, $b, $c, $value).unwrap();
    )*};
}

macro_rules! counted {
    ($out:ident, $T:ident, $a:ident, $n:ident; $($name:literal $value:expr;)*) => {$(
        writeln!($out, "{} {} {} 0 0 {}|{}", stringify!($T), $name, $a, $n, $value).unwrap();
    )*};
}

macro_rules! integers {
    ($out:ident, $random:ident; $($T:ident $Wide:ident $marks:ident $from:ident;)*) => {$(
        // Every mark that the type holds, and some numbers at random.
        let mut wide: Vec<$T> = Vec::new();
        for &mark in $marks.iter() {
            if let Ok(value) = <$T>::try_from(mark) {
                if !wide.contains(&value) {
                    wide.push(value);
                }
            }
        }
        for _ in 0..12 {
            wide.push($random.wide() as $T);
        }
        // The type's own ends and their neighbours, for the methods of two numbers.
        let mut near: Vec<$T> = vec![
            0 as $T, 1 as $T, 2 as $T, 3 as $T, <$T>::MIN, <$T>::MIN + 1, <$T>::MIN + 2, <$T>::MAX, <$T>::MAX - 1,
            <$T>::MAX - 2, <$T>::MAX / 2, <$T>::MAX / 2 + 1, <$T>::MIN / 2,
            (0 as $T).wrapping_sub(1 as $T), (0 as $T).wrapping_sub(2 as $T),
            (1 as $T) << (<$T>::BITS / 2), ((1 as $T) << (<$T>::BITS / 2)) - 1,
            (0 as $T).wrapping_sub((1 as $T) << (<$T>::BITS / 2)),
        ];
        near.dedup();
        for _ in 0..5 {
            near.push($random.wide() as $T);
        }
        let few: Vec<$T> = vec![
            0 as $T, 1 as $T, 2 as $T, <$T>::MIN, <$T>::MIN + 1, <$T>::MAX, <$T>::MAX - 1, <$T>::MAX / 2 + 1,
            (0 as $T).wrapping_sub(1 as $T), (0 as $T).wrapping_sub(2 as $T), $random.wide() as $T,
            $random.wide() as $T,
        ];

        unary! {
            $out, $T, 0;
            "zero" <$T as Zero>::zero();
            "one" <$T as One>::one();
            "free_zero" zero::<$T>();
            "free_one" one::<$T>();
            "const_zero" <$T as ConstZero>::ZERO;
            "const_one" <$T as ConstOne>::ONE;
            "min_value" <$T as Bounded>::min_value();
            "max_value" <$T as Bounded>::max_value();
            "lower_min_value" <$T as bounds::LowerBounded>::min_value();
            "upper_max_value" <$T as bounds::UpperBounded>::max_value();
        }
        for &a in wide.iter() {
            unary! {
                $out, $T, a;
                "is_zero" Zero::is_zero(&a);
                "is_one" One::is_one(&a);
                "set_zero" { let mut x = a; Zero::set_zero(&mut x); x };
                "set_one" { let mut x = a; One::set_one(&mut x); x };
                "checked_neg" opt(CheckedNeg::checked_neg(&a));
                "wrapping_neg" WrappingNeg::wrapping_neg(&a);
                "count_ones" PrimInt::count_ones(a);
                "count_zeros" PrimInt::count_zeros(a);
                "leading_ones" PrimInt::leading_ones(a);
                "leading_zeros" PrimInt::leading_zeros(a);
                "trailing_ones" PrimInt::trailing_ones(a);
                "trailing_zeros" PrimInt::trailing_zeros(a);
                "swap_bytes" PrimInt::swap_bytes(a);
                "reverse_bits" PrimInt::reverse_bits(a);
                "from_be" <$T as PrimInt>::from_be(a);
                "from_le" <$T as PrimInt>::from_le(a);
                "to_be" PrimInt::to_be(a);
                "to_le" PrimInt::to_le(a);
                "to_be_bytes" hex(&ToBytes::to_be_bytes(&a));
                "to_le_bytes" hex(&ToBytes::to_le_bytes(&a));
                "to_ne_bytes" hex(&ToBytes::to_ne_bytes(&a));
                "from_be_bytes" <$T as FromBytes>::from_be_bytes(&a.to_le_bytes());
                "from_le_bytes" <$T as FromBytes>::from_le_bytes(&a.to_le_bytes());
                "from_ne_bytes" <$T as FromBytes>::from_ne_bytes(&a.to_le_bytes());
            }
            integers!(@ $marks $out, $T, a);
            all_conversions!($out, $T, a);
            unary! {
                $out, $T, a;
                "w:zero" <Wrapping<$T> as Zero>::zero().0;
                "w:one" <Wrapping<$T> as One>::one().0;
                "w:min_value" <Wrapping<$T> as Bounded>::min_value().0;
                "w:max_value" <Wrapping<$T> as Bounded>::max_value().0;
                "w:is_zero" Zero::is_zero(&Wrapping(a));
                "w:is_one" One::is_one(&Wrapping(a));
                "w:set_zero" { let mut x = Wrapping(a); Zero::set_zero(&mut x); x.0 };
                "w:set_one" { let mut x = Wrapping(a); One::set_one(&mut x); x.0 };
                "w:wrapping_neg" WrappingNeg::wrapping_neg(&Wrapping(a)).0;
            }
            from_conversions!($out, $T, a, $from; u8 u16 u32 u64 u128 usize i8 i16 i32 i64 i128 isize);
        }
        for &a in near.iter() {
            for &b in near.iter() {
                binary! {
                    $out, $T, a, b;
                    "checked_add" opt(CheckedAdd::checked_add(&a, &b));
                    "checked_sub" opt(CheckedSub::checked_sub(&a, &b));
                    "checked_mul" opt(CheckedMul::checked_mul(&a, &b));
                    "checked_div" opt(CheckedDiv::checked_div(&a, &b));
                    "checked_rem" opt(CheckedRem::checked_rem(&a, &b));
                    "wrapping_add" WrappingAdd::wrapping_add(&a, &b).to_string();
                    "wrapping_sub" WrappingSub::wrapping_sub(&a, &b).to_string();
                    "wrapping_mul" WrappingMul::wrapping_mul(&a, &b).to_string();
                    "saturating_add" SaturatingAdd::saturating_add(&a, &b).to_string();
                    "saturating_sub" SaturatingSub::saturating_sub(&a, &b).to_string();
                    "saturating_mul" SaturatingMul::saturating_mul(&a, &b).to_string();
                    "by_value_saturating_add" Saturating::saturating_add(a, b).to_string();
                    "by_value_saturating_sub" Saturating::saturating_sub(a, b).to_string();
                    "overflowing_add" pair(OverflowingAdd::overflowing_add(&a, &b));
                    "overflowing_sub" pair(OverflowingSub::overflowing_sub(&a, &b));
                    "overflowing_mul" pair(OverflowingMul::overflowing_mul(&a, &b));
                    "div_euclid" Euclid::div_euclid(&a, &b).to_string();
                    "rem_euclid" Euclid::rem_euclid(&a, &b).to_string();
                    "div_rem_euclid" pair(Euclid::div_rem_euclid(&a, &b));
                    "checked_div_euclid" opt(CheckedEuclid::checked_div_euclid(&a, &b));
                    "checked_rem_euclid" opt(CheckedEuclid::checked_rem_euclid(&a, &b));
                    "checked_div_rem_euclid" opt(CheckedEuclid::checked_div_rem_euclid(&a, &b).map(pair));
                    "clamp_min" clamp_min(a, b).to_string();
                    "clamp_max" clamp_max(a, b).to_string();
                }
                integers!(@@ $marks $out, $T, a, b);
                binary! {
                    $out, $T, a, b;
                    "w:wrapping_add" WrappingAdd::wrapping_add(&Wrapping(a), &Wrapping(b)).0.to_string();
                    "w:wrapping_sub" WrappingSub::wrapping_sub(&Wrapping(a), &Wrapping(b)).0.to_string();
                    "w:wrapping_mul" WrappingMul::wrapping_mul(&Wrapping(a), &Wrapping(b)).0.to_string();
                }
            }
            for &n in AMOUNTS.iter() {
                counted! {
                    $out, $T, a, n;
                    "w:wrapping_shl" WrappingShl::wrapping_shl(&Wrapping(a), n as u32).0;
                    "w:wrapping_shr" WrappingShr::wrapping_shr(&Wrapping(a), n as u32).0;
                }
                let amount = n as u32;
                counted! {
                    $out, $T, a, n;
                    "checked_shl" opt(CheckedShl::checked_shl(&a, amount));
                    "checked_shr" opt(CheckedShr::checked_shr(&a, amount));
                    "wrapping_shl" WrappingShl::wrapping_shl(&a, amount);
                    "wrapping_shr" WrappingShr::wrapping_shr(&a, amount);
                    "rotate_left" PrimInt::rotate_left(a, amount);
                    "rotate_right" PrimInt::rotate_right(a, amount);
                    "signed_shl" PrimInt::signed_shl(a, amount);
                    "signed_shr" PrimInt::signed_shr(a, amount);
                    "unsigned_shl" PrimInt::unsigned_shl(a, amount);
                    "unsigned_shr" PrimInt::unsigned_shr(a, amount);
                }
            }
            for &n in EXPONENTS.iter() {
                counted! {
                    $out, $T, a, n;
                    "pow_usize" Pow::pow(a, n as usize);
                    "free_pow" pow(a, n as usize);
                    "checked_pow" opt(checked_pow(a, n as usize));
                }
                if n <= 4294967295 {
                    counted! { $out, $T, a, n; "pow_u32" Pow::pow(a, n as u32); "primint_pow"
                        PrimInt::pow(a, n as u32); }
                }
                if n <= 65535 {
                    counted! { $out, $T, a, n; "pow_u16" Pow::pow(a, n as u16); }
                }
                if n <= 255 {
                    counted! { $out, $T, a, n; "pow_u8" Pow::pow(a, n as u8); }
                }
            }
        }
        for &a in few.iter() {
            for &b in few.iter() {
                for &c in few.iter() {
                    ternary! {
                        $out, $T, a, b, c;
                        "mul_add" MulAdd::mul_add(a, b, c);
                        "mul_add_assign" { let mut x = a; MulAddAssign::mul_add_assign(&mut x, b, c); x };
                        "clamp" clamp(a, b, c);
                    }
                }
            }
        }
        // Texts: each mark in each radix with a sign or none, in either case, and some that are no numbers.
        for radix in [0u32, 1, 37, 38, 4294967295].into_iter().chain(2..=36) {
            let mut texts: Vec<String> = vec![
                "".into(), "+".into(), "-".into(), "+-1".into(), "--1".into(), "++1".into(), " 1".into(),
                "1 ".into(), "1_0".into(), "0".into(), "-0".into(), "+0".into(), "000".into(), "0x10".into(),
                "z".into(), "Z".into(), "9".into(), "a".into(), "g".into(), "/".into(), ":".into(), "@".into(),
                "[".into(), "`".into(), "{".into(), "1é".into(), "٣".into(),
            ];
            if (2..=36).contains(&radix) {
                let digit = std::char::from_digit(radix - 1, radix).unwrap();
                texts.push(digit.to_string());
                texts.push(digit.to_ascii_uppercase().to_string());
                texts.push(((digit as u8 + 1) as char).to_string());
                texts.push(format!("-{}", digit));
                texts.push(std::iter::repeat(digit).take(130).collect());
                for &mark in [<$T>::MIN as $Wide, <$T>::MAX as $Wide, 0, 1, 255, 256, $random.wide() as $T as
                    $Wide].iter() {
                    for delta in [-1i32, 0, 1] {
                        texts.extend(spell(mark as i128 as u128, <$T>::MIN != 0 && (mark as i128) < 0, delta, radix));
                    }
                }
            }
            for text in texts.iter() {
                let answer = guarded(|| match <$T as Num>::from_str_radix(text, radix) {
                    Ok(value) => format!("Ok({})", value),
                    Err(error) => format!("Err({})", kind(&error)),
                });
                writeln!($out, "{} from_str_radix {}|{}|{}", stringify!($T), radix, text, answer).unwrap();
                let answer = guarded(|| match <Wrapping<$T> as Num>::from_str_radix(text, radix) {
                    Ok(value) => format!("Ok({})", value.0),
                    Err(error) => format!("Err({})", kind(&error)),
                });
                writeln!($out, "W{} from_str_radix {}|{}|{}", stringify!($T), radix, text, answer).unwrap();
            }
        }
    )*};
    (@ signed $out:ident, $T:ident, $a:ident) => {
        unary! {
            $out, $T, $a;
            "abs" Signed::abs(&$a);
            "signum" Signed::signum(&$a);
            "is_positive" Signed::is_positive(&$a);
            "is_negative" Signed::is_negative(&$a);
            "free_abs" abs($a);
            "free_signum" signum($a);
            "w:abs" Signed::abs(&Wrapping($a)).0;
            "w:signum" Signed::signum(&Wrapping($a)).0;
            "w:is_positive" Signed::is_positive(&Wrapping($a));
            "w:is_negative" Signed::is_negative(&Wrapping($a));
        }
    };
    (@ unsigned $out:ident, $T:ident, $a:ident) => {};
    (@@ signed $out:ident, $T:ident, $a:ident, $b:ident) => {
        binary! {
            $out, $T, $a, $b;
            "abs_sub" Signed::abs_sub(&$a, &$b).to_string();
            "free_abs_sub" abs_sub($a, $b).to_string();
            "w:abs_sub" Signed::abs_sub(&Wrapping($a), &Wrapping($b)).0.to_string();
        }
    };
    (@@ unsigned $out:ident, $T:ident, $a:ident, $b:ident) => {};
}

/// The number `magnitude` + `delta`, negative or not, in the radix: plain, with a `+`, with zeros in front, and in
/// upper case. A `u128`'s own end plus one takes one more digit, which is added by hand.
fn spell(mark: u128, negative: bool, delta: i32, radix: u32) -> Vec<String> {
    let magnitude = if negative { (mark as i128).unsigned_abs() } else { mark };
    let delta = if negative { -delta } else { delta };
    let mut digits: Vec<u32> = Vec::new();
    let mut rest = magnitude;
    while rest > 0 {
        digits.push((rest % radix as u128) as u32);
        rest /= radix as u128;
    }
    // Add or take one, on the digits, so that it can pass the end of a `u128`.
    let mut place = 0;
    if delta > 0 {
        loop {
            if place == digits.len() {
                digits.push(1);
                break;
            }
            if digits[place] + 1 < radix {
                digits[place] += 1;
                break;
            }
            digits[place] = 0;
            place += 1;
        }
    } else if delta < 0 {
        if digits.is_empty() {
            return vec!["-1".to_string()];
        }
        loop {
            if digits[place] > 0 {
                digits[place] -= 1;
                break;
            }
            digits[place] = radix - 1;
            place += 1;
        }
        while digits.len() > 1 && digits[digits.len() - 1] == 0 {
            digits.pop();
        }
    }
    if digits.is_empty() {
        digits.push(0);
    }
    let text: String = digits.iter().rev().map(|&digit| std::char::from_digit(digit, radix).unwrap()).collect();
    let sign = if negative { "-" } else { "" };
    let mut texts = vec![
        format!("{}{}", sign, text),
        format!("{}00{}", sign, text),
        format!("{}{}", sign, text.to_ascii_uppercase()),
    ];
    if !negative {
        texts.push(format!("+{}", text));
        texts.push(format!("-{}", text));
    }
    texts
}

macro_rules! floats {
    ($out:ident, $random:ident; $($F:ident $Bits:ident;)*) => {$(
        let mut values: Vec<$F> = vec![
            0.0, -0.0, 0.5, -0.5, 0.99999, -0.99999, 1.0, -1.0, 1.5, -1.5, 2.5, -2.5, 255.0, 255.5, 256.0, -128.0,
                -128.5,
            -129.0, 127.5, 128.0, <$F>::INFINITY, <$F>::NEG_INFINITY, <$F>::NAN, -<$F>::NAN, <$F>::MAX, <$F>::MIN,
            <$F>::MIN_POSITIVE, <$F>::EPSILON, <$F>::from_bits(1),
        ];
        // Each power of two that is an end of a type, with the floats on either side of it.
        for exponent in [7i32, 8, 15, 16, 31, 32, 63, 64, 127, 128] {
            let power = (2.0 as $F).powi(exponent);
            for value in [power, -power] {
                let bits = value.to_bits();
                values.extend([value, <$F>::from_bits(bits - 1), <$F>::from_bits(bits + 1), value - 1.0, value + 1.0,
                    value - 0.5, value + 0.5]);
            }
        }
        for _ in 0..40 {
            values.push(<$F>::from_bits($random.next() as $Bits));
        }
        for &a in values.iter() {
            let bits = a.to_bits();
            floats!(@ $out, $F, a, bits; u8 u16 u32 u64 u128 usize i8 i16 i32 i64 i128 isize f32 f64);
        }
    )*};
    (@ $out:ident, $F:ident, $a:ident, $bits:ident; $($T:ident)*) => {$(
        writeln!($out, "{} as:{} {} 0 0 0|{}", stringify!($F), stringify!($T), $bits,
            AsPrimitive::<$T>::as_($a).shown()).unwrap();
    )*};
}

fn main() {
    let path = std::env::args().nth(1).expect("name the file to write");
    let mut out = std::io::BufWriter::new(std::fs::File::create(&path).expect("the file can't be made"));
    // A panic is an answer here, so its message isn't printed.
    std::panic::set_hook(Box::new(|_| {}));
    let mut random = Random { state: 0x6e75_6d2d_7472_6169 };
    let (signed, unsigned) = marks();
    integers! {
        out, random;
        u8 u128 unsigned from_u8;
        u16 u128 unsigned from_u16;
        u32 u128 unsigned from_u32;
        u64 u128 unsigned from_u64;
        u128 u128 unsigned from_u128;
        usize u128 unsigned from_usize;
        i8 i128 signed from_i8;
        i16 i128 signed from_i16;
        i32 i128 signed from_i32;
        i64 i128 signed from_i64;
        i128 i128 signed from_i128;
        isize i128 signed from_isize;
    }
    floats! {
        out, random;
        f32 u32;
        f64 u64;
    }
    out.flush().unwrap();
}
