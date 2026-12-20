// Copyright 2026 The num-traits-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

// Reads the file named on the command line, which tests/oracle wrote, and compares each answer. The first lines of
// tests/oracle say how to read it.

use core::num::{IntErrorKind, Wrapping};
use num_traits::bounds::{LowerBounded, UpperBounded};
use num_traits::ops::overflowing::{OverflowingAdd, OverflowingMul, OverflowingSub};
use num_traits::{
    abs, abs_sub, cast, checked_pow, clamp, clamp_max, clamp_min, one, pow, signum, zero, AsPrimitive, Bounded,
    CheckedAdd, CheckedDiv, CheckedEuclid, CheckedMul, CheckedNeg, CheckedRem, CheckedShl, CheckedShr, CheckedSub,
    ConstOne, ConstZero, Euclid, FromBytes, FromPrimitive, MulAdd, MulAddAssign, Num, NumCast, One, Pow, PrimInt,
    Saturating, SaturatingAdd, SaturatingMul, SaturatingSub, Signed, ToBytes, ToPrimitive, WrappingAdd, WrappingMul,
    WrappingNeg, WrappingShl, WrappingShr, WrappingSub, Zero,
};
use std::fmt::Display;

fn shown_int<T: Display>(value: T) -> String {
    format!("{}", value)
}

fn shown_f32(value: f32) -> String {
    if value != value { "fNaN".to_string() } else { format!("f{}", value.to_bits()) }
}

fn shown_f64(value: f64) -> String {
    if value != value { "fNaN".to_string() } else { format!("f{}", value.to_bits()) }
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

// The number in a `Wrapping`, if there is one.
fn inside<T>(value: Option<Wrapping<T>>) -> Option<T> {
    match value {
        Some(wrapped) => Some(wrapped.0),
        None => None,
    }
}

fn opt_pair<T: Display>(value: Option<(T, T)>) -> String {
    match value {
        Some(both) => format!("Some({},{})", both.0, both.1),
        None => "None".to_string(),
    }
}

fn hex(bytes: &[u8]) -> String {
    let digits = b"0123456789abcdef";
    let mut text = String::new();
    for &byte in bytes {
        text.push(digits[(byte >> 4) as usize] as char);
        text.push(digits[(byte & 15) as usize] as char);
    }
    text
}

// A number in base 10, with a `-` or none, as the bits of a `u128`: a cast then gives any type's number.
fn number(text: &[u8]) -> u128 {
    let negative = !text.is_empty() && text[0] == b'-';
    let mut value: u128 = 0;
    let mut i = if negative { 1 } else { 0 };
    while i < text.len() {
        value = value.wrapping_mul(10).wrapping_add((text[i] - b'0') as u128);
        i += 1;
    }
    if negative { 0u128.wrapping_sub(value) } else { value }
}

macro_rules! answers {
    ($($T:ident $run:ident $kind:ident $from:ident;)*) => {$(
        // What this library gives for a case, or `None` if the method is unknown.
        fn $run(method: &str, a: $T, b: $T, c: $T, n: u64) -> Option<String> {
            let amount = n as u32;
            // `Euclid` panics exactly here, and so does the Rust crate.
            let undivided = b == 0 || (<$T>::MIN != 0 && a == <$T>::MIN && b == (0 as $T).wrapping_sub(1));
            answers! {
                @ method;
                "zero" shown_int(<$T as Zero>::zero());
                "one" shown_int(<$T as One>::one());
                "free_zero" shown_int(zero::<$T>());
                "free_one" shown_int(one::<$T>());
                "const_zero" shown_int(<$T as ConstZero>::ZERO);
                "const_one" shown_int(<$T as ConstOne>::ONE);
                "min_value" shown_int(<$T as Bounded>::min_value());
                "max_value" shown_int(<$T as Bounded>::max_value());
                "lower_min_value" shown_int(<$T as LowerBounded>::min_value());
                "upper_max_value" shown_int(<$T as UpperBounded>::max_value());
                "is_zero" shown_int(Zero::is_zero(&a));
                "is_one" shown_int(One::is_one(&a));
                "set_zero" { let mut x = a; Zero::set_zero(&mut x); shown_int(x) };
                "set_one" { let mut x = a; One::set_one(&mut x); shown_int(x) };
                "checked_neg" opt(CheckedNeg::checked_neg(&a));
                "wrapping_neg" shown_int(WrappingNeg::wrapping_neg(&a));
                "count_ones" shown_int(PrimInt::count_ones(a));
                "count_zeros" shown_int(PrimInt::count_zeros(a));
                "leading_ones" shown_int(PrimInt::leading_ones(a));
                "leading_zeros" shown_int(PrimInt::leading_zeros(a));
                "trailing_ones" shown_int(PrimInt::trailing_ones(a));
                "trailing_zeros" shown_int(PrimInt::trailing_zeros(a));
                "swap_bytes" shown_int(PrimInt::swap_bytes(a));
                "reverse_bits" shown_int(PrimInt::reverse_bits(a));
                "from_be" shown_int(<$T as PrimInt>::from_be(a));
                "from_le" shown_int(<$T as PrimInt>::from_le(a));
                "to_be" shown_int(PrimInt::to_be(a));
                "to_le" shown_int(PrimInt::to_le(a));
                "to_be_bytes" hex(&ToBytes::to_be_bytes(&a));
                "to_le_bytes" hex(&ToBytes::to_le_bytes(&a));
                "to_ne_bytes" hex(&ToBytes::to_ne_bytes(&a));
                "from_be_bytes" shown_int(<$T as FromBytes>::from_be_bytes(&a.to_le_bytes()));
                "from_le_bytes" shown_int(<$T as FromBytes>::from_le_bytes(&a.to_le_bytes()));
                "from_ne_bytes" shown_int(<$T as FromBytes>::from_ne_bytes(&a.to_le_bytes()));
                "checked_add" opt(CheckedAdd::checked_add(&a, &b));
                "checked_sub" opt(CheckedSub::checked_sub(&a, &b));
                "checked_mul" opt(CheckedMul::checked_mul(&a, &b));
                "checked_div" opt(CheckedDiv::checked_div(&a, &b));
                "checked_rem" opt(CheckedRem::checked_rem(&a, &b));
                "wrapping_add" shown_int(WrappingAdd::wrapping_add(&a, &b));
                "wrapping_sub" shown_int(WrappingSub::wrapping_sub(&a, &b));
                "wrapping_mul" shown_int(WrappingMul::wrapping_mul(&a, &b));
                "saturating_add" shown_int(SaturatingAdd::saturating_add(&a, &b));
                "saturating_sub" shown_int(SaturatingSub::saturating_sub(&a, &b));
                "saturating_mul" shown_int(SaturatingMul::saturating_mul(&a, &b));
                "by_value_saturating_add" shown_int(Saturating::saturating_add(a, b));
                "by_value_saturating_sub" shown_int(Saturating::saturating_sub(a, b));
                "overflowing_add" pair(OverflowingAdd::overflowing_add(&a, &b));
                "overflowing_sub" pair(OverflowingSub::overflowing_sub(&a, &b));
                "overflowing_mul" pair(OverflowingMul::overflowing_mul(&a, &b));
                "div_euclid" if undivided { "panic".to_string() } else { shown_int(Euclid::div_euclid(&a, &b)) };
                "rem_euclid" if undivided { "panic".to_string() } else { shown_int(Euclid::rem_euclid(&a, &b)) };
                "div_rem_euclid" if undivided { "panic".to_string() } else { pair(Euclid::div_rem_euclid(&a, &b)) };
                "checked_div_euclid" opt(CheckedEuclid::checked_div_euclid(&a, &b));
                "checked_rem_euclid" opt(CheckedEuclid::checked_rem_euclid(&a, &b));
                "checked_div_rem_euclid" opt_pair(CheckedEuclid::checked_div_rem_euclid(&a, &b));
                "clamp_min" shown_int(clamp_min(a, b));
                "clamp_max" shown_int(clamp_max(a, b));
                "checked_shl" opt(CheckedShl::checked_shl(&a, amount));
                "checked_shr" opt(CheckedShr::checked_shr(&a, amount));
                "wrapping_shl" shown_int(WrappingShl::wrapping_shl(&a, amount));
                "wrapping_shr" shown_int(WrappingShr::wrapping_shr(&a, amount));
                "rotate_left" shown_int(PrimInt::rotate_left(a, amount));
                "rotate_right" shown_int(PrimInt::rotate_right(a, amount));
                "signed_shl" shown_int(PrimInt::signed_shl(a, amount));
                "signed_shr" shown_int(PrimInt::signed_shr(a, amount));
                "unsigned_shl" shown_int(PrimInt::unsigned_shl(a, amount));
                "unsigned_shr" shown_int(PrimInt::unsigned_shr(a, amount));
                "pow_usize" shown_int(Pow::pow(a, n as usize));
                "free_pow" shown_int(pow(a, n as usize));
                "checked_pow" opt(checked_pow(a, n as usize));
                "pow_u32" shown_int(Pow::pow(a, n as u32));
                "primint_pow" shown_int(PrimInt::pow(a, n as u32));
                "pow_u16" shown_int(Pow::pow(a, n as u16));
                "pow_u8" shown_int(Pow::pow(a, n as u8));
                "mul_add" shown_int(MulAdd::mul_add(a, b, c));
                "mul_add_assign" { let mut x = a; MulAddAssign::mul_add_assign(&mut x, b, c); shown_int(x) };
                "clamp" shown_int(clamp(a, b, c));
                "to:f32" match a.to_f32() { Some(x) => format!("Some({})", shown_f32(x)), None => "None".to_string() };
                "to:f64" match a.to_f64() { Some(x) => format!("Some({})", shown_f64(x)), None => "None".to_string() };
                "as:f32" shown_f32(AsPrimitive::<f32>::as_(a));
                "as:f64" shown_f64(AsPrimitive::<f64>::as_(a));
                "w:to:f32" match Wrapping(a).to_f32() {
                    Some(x) => format!("Some({})", shown_f32(x)),
                    None => "None".to_string(),
                };
                "w:to:f64" match Wrapping(a).to_f64() {
                    Some(x) => format!("Some({})", shown_f64(x)),
                    None => "None".to_string(),
                };
                "w:zero" shown_int(<Wrapping<$T> as Zero>::zero().0);
                "w:one" shown_int(<Wrapping<$T> as One>::one().0);
                "w:min_value" shown_int(<Wrapping<$T> as Bounded>::min_value().0);
                "w:max_value" shown_int(<Wrapping<$T> as Bounded>::max_value().0);
                "w:is_zero" shown_int(Zero::is_zero(&Wrapping(a)));
                "w:is_one" shown_int(One::is_one(&Wrapping(a)));
                "w:set_zero" { let mut x = Wrapping(a); Zero::set_zero(&mut x); shown_int(x.0) };
                "w:set_one" { let mut x = Wrapping(a); One::set_one(&mut x); shown_int(x.0) };
                "w:wrapping_neg" shown_int(WrappingNeg::wrapping_neg(&Wrapping(a)).0);
                "w:wrapping_add" shown_int(WrappingAdd::wrapping_add(&Wrapping(a), &Wrapping(b)).0);
                "w:wrapping_sub" shown_int(WrappingSub::wrapping_sub(&Wrapping(a), &Wrapping(b)).0);
                "w:wrapping_mul" shown_int(WrappingMul::wrapping_mul(&Wrapping(a), &Wrapping(b)).0);
                "w:wrapping_shl" shown_int(WrappingShl::wrapping_shl(&Wrapping(a), amount).0);
                "w:wrapping_shr" shown_int(WrappingShr::wrapping_shr(&Wrapping(a), amount).0);
            }
            answers!(@ $kind method, $T, a, b);
            answers! {
                @@ method, $T, a, $from;
            u8 "to:u8" "as:u8" "from:u8" "numcast:u8" "cast:u8"
                "w:to:u8" "w:from:u8" "w:numcast:u8" to_u8;
            u16 "to:u16" "as:u16" "from:u16" "numcast:u16" "cast:u16"
                "w:to:u16" "w:from:u16" "w:numcast:u16" to_u16;
            u32 "to:u32" "as:u32" "from:u32" "numcast:u32" "cast:u32"
                "w:to:u32" "w:from:u32" "w:numcast:u32" to_u32;
            u64 "to:u64" "as:u64" "from:u64" "numcast:u64" "cast:u64"
                "w:to:u64" "w:from:u64" "w:numcast:u64" to_u64;
            u128 "to:u128" "as:u128" "from:u128" "numcast:u128" "cast:u128"
                "w:to:u128" "w:from:u128" "w:numcast:u128" to_u128;
            usize "to:usize" "as:usize" "from:usize" "numcast:usize" "cast:usize"
                "w:to:usize" "w:from:usize" "w:numcast:usize" to_usize;
            i8 "to:i8" "as:i8" "from:i8" "numcast:i8" "cast:i8"
                "w:to:i8" "w:from:i8" "w:numcast:i8" to_i8;
            i16 "to:i16" "as:i16" "from:i16" "numcast:i16" "cast:i16"
                "w:to:i16" "w:from:i16" "w:numcast:i16" to_i16;
            i32 "to:i32" "as:i32" "from:i32" "numcast:i32" "cast:i32"
                "w:to:i32" "w:from:i32" "w:numcast:i32" to_i32;
            i64 "to:i64" "as:i64" "from:i64" "numcast:i64" "cast:i64"
                "w:to:i64" "w:from:i64" "w:numcast:i64" to_i64;
            i128 "to:i128" "as:i128" "from:i128" "numcast:i128" "cast:i128"
                "w:to:i128" "w:from:i128" "w:numcast:i128" to_i128;
            isize "to:isize" "as:isize" "from:isize" "numcast:isize" "cast:isize"
                "w:to:isize" "w:from:isize" "w:numcast:isize" to_isize;
            }
            None
        }
    )*};
    (@ $method:ident; $($name:literal $value:expr;)*) => {$(
        if $method == $name {
            return Some($value);
        }
    )*};
    (@ signed $method:ident, $T:ident, $a:ident, $b:ident) => {
        answers! {
            @ $method;
            "abs" shown_int(Signed::abs(&$a));
            "signum" shown_int(Signed::signum(&$a));
            "is_positive" shown_int(Signed::is_positive(&$a));
            "is_negative" shown_int(Signed::is_negative(&$a));
            "free_abs" shown_int(abs($a));
            "free_signum" shown_int(signum($a));
            "abs_sub" shown_int(Signed::abs_sub(&$a, &$b));
            "w:abs" shown_int(Signed::abs(&Wrapping($a)).0);
            "w:signum" shown_int(Signed::signum(&Wrapping($a)).0);
            "w:is_positive" shown_int(Signed::is_positive(&Wrapping($a)));
            "w:is_negative" shown_int(Signed::is_negative(&Wrapping($a)));
            "w:abs_sub" shown_int(Signed::abs_sub(&Wrapping($a), &Wrapping($b)).0);
            "free_abs_sub" shown_int(abs_sub($a, $b));
        }
    };
    (@ unsigned $method:ident, $T:ident, $a:ident, $b:ident) => {};
    (
        @@ $method:ident, $S:ident, $a:ident, $from:ident;
        $($T:ident $to_name:literal $as_name:literal $from_name:literal $numcast_name:literal $cast_name:literal
            $w_to:literal $w_from:literal $w_numcast:literal $to:ident;)*
    ) => {$(
        answers! {
            @ $method;
            $to_name opt($a.$to());
            $as_name shown_int(AsPrimitive::<$T>::as_($a));
            $from_name opt(<$T as FromPrimitive>::$from($a));
            $numcast_name opt(<$T as NumCast>::from($a));
            $cast_name opt(cast::<$S, $T>($a));
            $w_to opt(Wrapping($a).$to());
            $w_from opt(inside(<Wrapping<$T> as FromPrimitive>::$from($a)));
            $w_numcast opt(inside(<Wrapping<$T> as NumCast>::from(Wrapping($a))));
        }
    )*};
}

answers! {
    u8 run_u8 unsigned from_u8;
    u16 run_u16 unsigned from_u16;
    u32 run_u32 unsigned from_u32;
    u64 run_u64 unsigned from_u64;
    u128 run_u128 unsigned from_u128;
    usize run_usize unsigned from_usize;
    i8 run_i8 signed from_i8;
    i16 run_i16 signed from_i16;
    i32 run_i32 signed from_i32;
    i64 run_i64 signed from_i64;
    i128 run_i128 signed from_i128;
    isize run_isize signed from_isize;
}

fn float32(method: &str, value: f32) -> Option<String> {
    if method == "as:u8" {
        return Some(shown_int(AsPrimitive::<u8>::as_(value)));
    }
    if method == "as:u16" {
        return Some(shown_int(AsPrimitive::<u16>::as_(value)));
    }
    if method == "as:u32" {
        return Some(shown_int(AsPrimitive::<u32>::as_(value)));
    }
    if method == "as:u64" {
        return Some(shown_int(AsPrimitive::<u64>::as_(value)));
    }
    if method == "as:u128" {
        return Some(shown_int(AsPrimitive::<u128>::as_(value)));
    }
    if method == "as:usize" {
        return Some(shown_int(AsPrimitive::<usize>::as_(value)));
    }
    if method == "as:i8" {
        return Some(shown_int(AsPrimitive::<i8>::as_(value)));
    }
    if method == "as:i16" {
        return Some(shown_int(AsPrimitive::<i16>::as_(value)));
    }
    if method == "as:i32" {
        return Some(shown_int(AsPrimitive::<i32>::as_(value)));
    }
    if method == "as:i64" {
        return Some(shown_int(AsPrimitive::<i64>::as_(value)));
    }
    if method == "as:i128" {
        return Some(shown_int(AsPrimitive::<i128>::as_(value)));
    }
    if method == "as:isize" {
        return Some(shown_int(AsPrimitive::<isize>::as_(value)));
    }
    if method == "as:f32" {
        return Some(shown_f32(AsPrimitive::<f32>::as_(value)));
    }
    if method == "as:f64" {
        return Some(shown_f64(AsPrimitive::<f64>::as_(value)));
    }
    None
}

fn float64(method: &str, value: f64) -> Option<String> {
    if method == "as:u8" {
        return Some(shown_int(AsPrimitive::<u8>::as_(value)));
    }
    if method == "as:u16" {
        return Some(shown_int(AsPrimitive::<u16>::as_(value)));
    }
    if method == "as:u32" {
        return Some(shown_int(AsPrimitive::<u32>::as_(value)));
    }
    if method == "as:u64" {
        return Some(shown_int(AsPrimitive::<u64>::as_(value)));
    }
    if method == "as:u128" {
        return Some(shown_int(AsPrimitive::<u128>::as_(value)));
    }
    if method == "as:usize" {
        return Some(shown_int(AsPrimitive::<usize>::as_(value)));
    }
    if method == "as:i8" {
        return Some(shown_int(AsPrimitive::<i8>::as_(value)));
    }
    if method == "as:i16" {
        return Some(shown_int(AsPrimitive::<i16>::as_(value)));
    }
    if method == "as:i32" {
        return Some(shown_int(AsPrimitive::<i32>::as_(value)));
    }
    if method == "as:i64" {
        return Some(shown_int(AsPrimitive::<i64>::as_(value)));
    }
    if method == "as:i128" {
        return Some(shown_int(AsPrimitive::<i128>::as_(value)));
    }
    if method == "as:isize" {
        return Some(shown_int(AsPrimitive::<isize>::as_(value)));
    }
    if method == "as:f32" {
        return Some(shown_f32(AsPrimitive::<f32>::as_(value)));
    }
    if method == "as:f64" {
        return Some(shown_f64(AsPrimitive::<f64>::as_(value)));
    }
    None
}

fn answer(kind: &[u8], method: &str, a: &[u8], b: &[u8], c: &[u8], n: u64) -> Option<String> {
    if kind == b"u8" {
        return run_u8(method, number(a) as u8, number(b) as u8, number(c) as u8, n);
    }
    if kind == b"u16" {
        return run_u16(method, number(a) as u16, number(b) as u16, number(c) as u16, n);
    }
    if kind == b"u32" {
        return run_u32(method, number(a) as u32, number(b) as u32, number(c) as u32, n);
    }
    if kind == b"u64" {
        return run_u64(method, number(a) as u64, number(b) as u64, number(c) as u64, n);
    }
    if kind == b"u128" {
        return run_u128(method, number(a) as u128, number(b) as u128, number(c) as u128, n);
    }
    if kind == b"usize" {
        return run_usize(method, number(a) as usize, number(b) as usize, number(c) as usize, n);
    }
    if kind == b"i8" {
        return run_i8(method, number(a) as i8, number(b) as i8, number(c) as i8, n);
    }
    if kind == b"i16" {
        return run_i16(method, number(a) as i16, number(b) as i16, number(c) as i16, n);
    }
    if kind == b"i32" {
        return run_i32(method, number(a) as i32, number(b) as i32, number(c) as i32, n);
    }
    if kind == b"i64" {
        return run_i64(method, number(a) as i64, number(b) as i64, number(c) as i64, n);
    }
    if kind == b"i128" {
        return run_i128(method, number(a) as i128, number(b) as i128, number(c) as i128, n);
    }
    if kind == b"isize" {
        return run_isize(method, number(a) as isize, number(b) as isize, number(c) as isize, n);
    }
    if kind == b"f32" {
        return float32(method, f32::from_bits(number(a) as u32));
    }
    if kind == b"f64" {
        return float64(method, f64::from_bits(number(a) as u64));
    }
    None
}

// What `from_str_radix` gives, with the kind of an error. A radix out of range panics, here and in the Rust crate.
fn shown_error(error: &core::num::ParseIntError) -> String {
    let kind = *error.kind();
    if kind == IntErrorKind::Empty {
        "Err(Empty)".to_string()
    } else if kind == IntErrorKind::InvalidDigit {
        "Err(InvalidDigit)".to_string()
    } else if kind == IntErrorKind::PosOverflow {
        "Err(PosOverflow)".to_string()
    } else if kind == IntErrorKind::NegOverflow {
        "Err(NegOverflow)".to_string()
    } else {
        "Err(Other)".to_string()
    }
}

fn parsed<T: Num<FromStrRadixErr = core::num::ParseIntError> + Display>(text: &str, radix: u32) -> Option<String> {
    if radix < 2 || radix > 36 {
        return Some("panic".to_string());
    }
    Some(match T::from_str_radix(text, radix) {
        Ok(value) => format!("Ok({})", value),
        Err(error) => shown_error(&error),
    })
}

// The same through `Wrapping<T>`.
fn parsed_wrapping<T: Num<FromStrRadixErr = core::num::ParseIntError> + Display>(
    text: &str,
    radix: u32,
) -> Option<String>
where
    Wrapping<T>: Num<FromStrRadixErr = core::num::ParseIntError>,
{
    if radix < 2 || radix > 36 {
        return Some("panic".to_string());
    }
    Some(match <Wrapping<T> as Num>::from_str_radix(text, radix) {
        Ok(value) => format!("Ok({})", value.0),
        Err(error) => shown_error(&error),
    })
}

fn read(kind: &[u8], text: &str, radix: u32) -> Option<String> {
    if kind == b"u8" {
        return parsed::<u8>(text, radix);
    }
    if kind == b"u16" {
        return parsed::<u16>(text, radix);
    }
    if kind == b"u32" {
        return parsed::<u32>(text, radix);
    }
    if kind == b"u64" {
        return parsed::<u64>(text, radix);
    }
    if kind == b"u128" {
        return parsed::<u128>(text, radix);
    }
    if kind == b"usize" {
        return parsed::<usize>(text, radix);
    }
    if kind == b"i8" {
        return parsed::<i8>(text, radix);
    }
    if kind == b"i16" {
        return parsed::<i16>(text, radix);
    }
    if kind == b"i32" {
        return parsed::<i32>(text, radix);
    }
    if kind == b"i64" {
        return parsed::<i64>(text, radix);
    }
    if kind == b"i128" {
        return parsed::<i128>(text, radix);
    }
    if kind == b"isize" {
        return parsed::<isize>(text, radix);
    }
    if kind == b"Wu8" {
        return parsed_wrapping::<u8>(text, radix);
    }
    if kind == b"Wu16" {
        return parsed_wrapping::<u16>(text, radix);
    }
    if kind == b"Wu32" {
        return parsed_wrapping::<u32>(text, radix);
    }
    if kind == b"Wu64" {
        return parsed_wrapping::<u64>(text, radix);
    }
    if kind == b"Wu128" {
        return parsed_wrapping::<u128>(text, radix);
    }
    if kind == b"Wusize" {
        return parsed_wrapping::<usize>(text, radix);
    }
    if kind == b"Wi8" {
        return parsed_wrapping::<i8>(text, radix);
    }
    if kind == b"Wi16" {
        return parsed_wrapping::<i16>(text, radix);
    }
    if kind == b"Wi32" {
        return parsed_wrapping::<i32>(text, radix);
    }
    if kind == b"Wi64" {
        return parsed_wrapping::<i64>(text, radix);
    }
    if kind == b"Wi128" {
        return parsed_wrapping::<i128>(text, radix);
    }
    if kind == b"Wisize" {
        return parsed_wrapping::<isize>(text, radix);
    }
    None
}

// Where the next `stop` is, from `from` on, or the end of the line.
fn until(data: &[u8], from: usize, stop: u8) -> usize {
    let mut i = from;
    while i < data.len() && data[i] != stop && data[i] != b'\n' {
        i += 1;
    }
    i
}

fn main() {
    let mut passed = 0;
    let mut failed = 0;
    let path = match std::env::args().nth(1) {
        Some(path) => path,
        None => {
            println!("name the file that tests/oracle wrote");
            std::process::exit(2);
        }
    };
    let data = match std::fs::read(&path) {
        Ok(data) => data,
        Err(_) => {
            println!("cannot read {}", path);
            std::process::exit(2);
        }
    };
    let mut from = 0;
    while from < data.len() {
        let end = until(&data, from, b'\n');
        let kind_end = until(&data, from, b' ');
        let method_end = until(&data, kind_end + 1, b' ');
        let kind = &data[from..kind_end];
        let method = core::str::from_utf8(&data[kind_end + 1..method_end]).unwrap_or("");
        let mut expected: &[u8] = b"";
        let got = if method == "from_str_radix" {
            let radix_end = until(&data, method_end + 1, b'|');
            let text_end = until(&data, radix_end + 1, b'|');
            expected = &data[text_end + 1..end];
            let radix = number(&data[method_end + 1..radix_end]) as u32;
            match core::str::from_utf8(&data[radix_end + 1..text_end]) {
                Ok(text) => read(kind, text, radix),
                Err(_) => None,
            }
        } else {
            let a_end = until(&data, method_end + 1, b' ');
            let b_end = until(&data, a_end + 1, b' ');
            let c_end = until(&data, b_end + 1, b' ');
            let n_end = until(&data, c_end + 1, b'|');
            expected = &data[n_end + 1..end];
            answer(
                kind,
                method,
                &data[method_end + 1..a_end],
                &data[a_end + 1..b_end],
                &data[b_end + 1..c_end],
                number(&data[c_end + 1..n_end]) as u64,
            )
        };
        let same = match &got {
            Some(text) => text.as_bytes() == expected,
            None => false,
        };
        if same {
            passed += 1;
        } else {
            failed += 1;
            if failed <= 20 {
                let line = core::str::from_utf8(&data[from..end]).unwrap_or("a line that is no text");
                match &got {
                    Some(text) => println!("wrong: {} but this gives {}", line, text),
                    None => println!("wrong: {} is a case that this test doesn't know", line),
                }
            }
        }
        from = end + 1;
    }
    println!("vector_test: {} passed, {} failed", passed, failed);
    if failed != 0 || passed < 100000 {
        std::process::exit(1);
    }
}
