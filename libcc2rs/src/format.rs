// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

use crate::va_args::{VaArg, VaArgGet};

// The flags, the width and the precision of a conversion specification.
#[derive(Clone, Copy, Default)]
pub(crate) struct Spec {
    pub left: bool,
    pub plus: bool,
    pub space: bool,
    pub alt: bool,
    pub zero: bool,
    pub width: usize,
    pub precision: Option<usize>,
}

// Writes `body`, which follows `prefix`, i.e., the sign and the base, padded to
// the width. Zeros go between the two.
fn pad(out: &mut Vec<u8>, spec: &Spec, zero: bool, prefix: &[u8], body: &[u8]) {
    let fill = spec.width.saturating_sub(prefix.len() + body.len());
    if !spec.left && !zero {
        out.resize(out.len() + fill, b' ');
    }
    out.extend_from_slice(prefix);
    if !spec.left && zero {
        out.resize(out.len() + fill, b'0');
    }
    out.extend_from_slice(body);
    if spec.left {
        out.resize(out.len() + fill, b' ');
    }
}

fn sign(spec: &Spec, negative: bool) -> &'static str {
    if negative {
        "-"
    } else if spec.plus {
        "+"
    } else if spec.space {
        " "
    } else {
        ""
    }
}

// The mantissa and the exponent of `value`, rounded to `precision` digits after
// the point.
fn scientific(value: f64, precision: usize) -> (String, i32) {
    let text = format!("{value:.precision$e}");
    let (mantissa, exponent) = text.split_once('e').unwrap();
    (mantissa.to_string(), exponent.parse().unwrap())
}

fn with_exponent(mut mantissa: String, exponent: i32) -> String {
    let sign = if exponent < 0 { '-' } else { '+' };
    mantissa.push_str(&format!("e{sign}{:02}", exponent.abs()));
    mantissa
}

fn strip_zeros(number: &mut String) {
    if number.contains('.') {
        number.truncate(number.trim_end_matches('0').trim_end_matches('.').len());
    }
}

fn hexadecimal(value: f64, precision: Option<usize>, alt: bool) -> String {
    let bits = value.to_bits();
    let mut mantissa = bits & ((1 << 52) - 1);
    let mut exponent = ((bits >> 52) & 0x7ff) as i32;
    if exponent != 0 {
        mantissa |= 1 << 52;
        exponent -= 1023;
    } else if mantissa != 0 {
        exponent = -1022;
    }
    if let Some(precision) = precision
        && precision < 13
    {
        // Ties are rounded to even.
        let dropped = 4 * (13 - precision);
        let half = 1u64 << (dropped - 1);
        let rest = mantissa & ((1 << dropped) - 1);
        mantissa >>= dropped;
        if rest > half || (rest == half && mantissa & 1 == 1) {
            mantissa += 1;
        }
        mantissa <<= dropped;
    }
    let mut digits = format!("{:013x}", mantissa & ((1 << 52) - 1));
    match precision {
        Some(precision) if precision > 13 => {
            digits.push_str(&"0".repeat(precision - 13));
        }
        Some(precision) => digits.truncate(precision),
        None => digits.truncate(digits.trim_end_matches('0').len()),
    }
    let point = if alt || !digits.is_empty() { "." } else { "" };
    format!("0x{}{point}{digits}p{exponent:+}", mantissa >> 52)
}

// The absolute value of `value` as the conversion, a lowercase letter, writes
// it.
fn float_body(value: f64, conversion: u8, precision: Option<usize>, alt: bool) -> String {
    let digits = precision.unwrap_or(6);
    let point = |mut number: String, precision: usize| {
        if alt && precision == 0 {
            number.push('.');
        }
        number
    };
    match conversion {
        b'f' => point(format!("{value:.digits$}"), digits),
        b'e' => {
            let (mantissa, exponent) = scientific(value, digits);
            with_exponent(point(mantissa, digits), exponent)
        }
        b'g' => {
            let digits = digits.max(1);
            let (mut mantissa, exponent) = scientific(value, digits - 1);
            if exponent < -4 || exponent >= digits as i32 {
                if alt {
                    mantissa = point(mantissa, digits - 1);
                } else {
                    strip_zeros(&mut mantissa);
                }
                with_exponent(mantissa, exponent)
            } else {
                let decimals = (digits as i32 - 1 - exponent) as usize;
                let mut number = format!("{value:.decimals$}");
                if alt {
                    number = point(number, decimals);
                } else {
                    strip_zeros(&mut number);
                }
                number
            }
        }
        b'a' => hexadecimal(value, precision, alt),
        _ => unreachable!(),
    }
}

// Writes `value` with one of the conversions aAeEfFgG.
pub(crate) fn format_float(out: &mut Vec<u8>, spec: &Spec, conversion: u8, value: f64) {
    let mut prefix = sign(spec, value.is_sign_negative()).to_string();
    let value = value.abs();
    let mut body = if value.is_nan() {
        "nan".to_string()
    } else if value.is_infinite() {
        "inf".to_string()
    } else {
        float_body(
            value,
            conversion.to_ascii_lowercase(),
            spec.precision,
            spec.alt,
        )
    };
    if body.starts_with("0x") {
        prefix.push_str("0x");
        body.drain(..2);
    }
    if conversion.is_ascii_uppercase() {
        prefix.make_ascii_uppercase();
        body.make_ascii_uppercase();
    }
    let zero = spec.zero && value.is_finite();
    pad(out, spec, zero, prefix.as_bytes(), body.as_bytes());
}

// Writes the integer with one of the conversions diuoxXbB.
pub(crate) fn format_integer(
    out: &mut Vec<u8>,
    spec: &Spec,
    conversion: u8,
    negative: bool,
    magnitude: u64,
) {
    let (prefix, mut digits) = match conversion {
        b'd' | b'i' => (sign(spec, negative), magnitude.to_string()),
        b'u' => ("", magnitude.to_string()),
        b'o' => ("", format!("{magnitude:o}")),
        b'x' if spec.alt && magnitude != 0 => ("0x", format!("{magnitude:x}")),
        b'x' => ("", format!("{magnitude:x}")),
        b'X' if spec.alt && magnitude != 0 => ("0X", format!("{magnitude:X}")),
        b'X' => ("", format!("{magnitude:X}")),
        b'b' if spec.alt && magnitude != 0 => ("0b", format!("{magnitude:b}")),
        b'B' if spec.alt && magnitude != 0 => ("0B", format!("{magnitude:b}")),
        b'b' | b'B' => ("", format!("{magnitude:b}")),
        _ => unreachable!(),
    };
    if let Some(precision) = spec.precision {
        if precision == 0 && magnitude == 0 {
            digits.clear();
        }
        digits.insert_str(0, &"0".repeat(precision.saturating_sub(digits.len())));
    }
    if conversion == b'o' && spec.alt && !digits.starts_with('0') {
        digits.insert(0, '0');
    }
    let zero = spec.zero && spec.precision.is_none();
    pad(out, spec, zero, prefix.as_bytes(), digits.as_bytes());
}

// The characters of type wchar_t in UTF-8.
fn wide_to_bytes(text: &[i32]) -> Vec<u8> {
    text.iter()
        .map(|c| char::from_u32(*c as u32).unwrap_or(char::REPLACEMENT_CHARACTER))
        .collect::<String>()
        .into_bytes()
}

// Writes the bytes, up to the precision.
pub(crate) fn format_bytes(out: &mut Vec<u8>, spec: &Spec, bytes: &[u8]) {
    let len = spec.precision.map_or(bytes.len(), |p| p.min(bytes.len()));
    pad(out, spec, false, b"", &bytes[..len]);
}

#[derive(Clone, Copy, PartialEq)]
enum Length {
    Char,
    Short,
    Long,
    Other,
}

fn integer_arg(arg: &VaArg, length: Length, signed: bool) -> (bool, u64) {
    let (value, bits) = match arg {
        VaArg::Int(v) => (*v as u64, 32),
        VaArg::UInt(v) => (*v as u64, 32),
        VaArg::Long(v) => (*v as u64, 64),
        VaArg::ULong(v) => (*v, 64),
        VaArg::Ptr(p) => (p.to_int() as u64, 64),
        VaArg::RawPtr(v) => (*v as usize as u64, 64),
        VaArg::Double(_) | VaArg::Record(_) | VaArg::Object(_) => {
            panic!("format_c: integer conversion expects an integer argument")
        }
    };
    let bits = match length {
        Length::Char => 8,
        Length::Short => 16,
        Length::Long | Length::Other => bits,
    };
    let unused = 64 - bits;
    if signed {
        let value = ((value << unused) as i64) >> unused;
        (value < 0, value.unsigned_abs())
    } else {
        (false, (value << unused) >> unused)
    }
}

// Splits a number off the start of `rest`.
fn number(rest: &mut &[u8]) -> usize {
    let len = rest.iter().take_while(|b| b.is_ascii_digit()).count();
    let (digits, tail) = rest.split_at(len);
    *rest = tail;
    digits
        .iter()
        .fold(0, |number, b| number * 10 + (b - b'0') as usize)
}

// Formats like C's printf. The format, the strings and the result are bytes,
// which need not be UTF-8.
pub fn format_c(fmt: &[u8], va: &[VaArg]) -> Vec<u8> {
    format_va(fmt, va.iter())
}

// Formats like vprintf.
pub fn format_va(fmt: &[u8], mut va: impl crate::VaArgs) -> Vec<u8> {
    let mut out = Vec::with_capacity(fmt.len());
    let mut next = || crate::VaArgs::next_arg(&mut va);
    let mut rest = fmt;
    while let Some(start) = rest.iter().position(|&b| b == b'%') {
        out.extend_from_slice(&rest[..start]);
        rest = &rest[start + 1..];
        let mut spec = Spec::default();
        while let Some(flag) = rest.first() {
            match flag {
                b'-' => spec.left = true,
                b'+' => spec.plus = true,
                b' ' => spec.space = true,
                b'#' => spec.alt = true,
                b'0' => spec.zero = true,
                _ => break,
            }
            rest = &rest[1..];
        }
        if rest.starts_with(b"*") {
            rest = &rest[1..];
            let width = i32::get(&next());
            spec.left |= width < 0;
            spec.width = width.unsigned_abs() as usize;
        } else {
            spec.width = number(&mut rest);
        }
        if rest.starts_with(b".") {
            rest = &rest[1..];
            spec.precision = if rest.starts_with(b"*") {
                rest = &rest[1..];
                usize::try_from(i32::get(&next())).ok()
            } else {
                Some(number(&mut rest))
            };
        }
        let mut length = Length::Other;
        while let Some(modifier) = rest.first()
            && b"hlLqjzZt".contains(modifier)
        {
            if *modifier == b'h' {
                length = if length == Length::Short {
                    Length::Char
                } else {
                    Length::Short
                };
            } else if *modifier == b'l' {
                length = Length::Long;
            }
            rest = &rest[1..];
        }
        let Some((&conversion, tail)) = rest.split_first() else {
            panic!(
                "format_c: incomplete conversion in {:?}",
                String::from_utf8_lossy(fmt)
            );
        };
        rest = tail;
        match conversion {
            b'%' => out.push(b'%'),
            b'c' if length != Length::Long => {
                spec.precision = None;
                format_bytes(&mut out, &spec, &[i32::get(&next()) as u8]);
            }
            b'c' => {
                spec.precision = None;
                format_bytes(&mut out, &spec, &wide_to_bytes(&[i32::get(&next())]));
            }
            b's' if length == Length::Long => {
                let string = next();
                let limit = spec.precision.unwrap_or(usize::MAX);
                let mut bytes = Vec::new();
                for i in 0.. {
                    // A character is written whole, or not at all.
                    if bytes.len() >= limit {
                        break;
                    }
                    let c = string.wide_char(i);
                    let encoded = wide_to_bytes(&[c]);
                    if c == 0 || bytes.len() + encoded.len() > limit {
                        break;
                    }
                    bytes.extend(encoded);
                }
                format_bytes(&mut out, &spec, &bytes);
            }
            b's' => {
                let string = next().c_bytes(spec.precision.unwrap_or(usize::MAX));
                format_bytes(&mut out, &spec, &string);
            }
            b'p' => {
                let (_, address) = integer_arg(&next(), Length::Other, false);
                if address == 0 {
                    spec.precision = None;
                    format_bytes(&mut out, &spec, b"(nil)");
                } else {
                    spec.alt = true;
                    format_integer(&mut out, &spec, b'x', false, address);
                }
            }
            b'd' | b'i' | b'u' | b'o' | b'x' | b'X' | b'b' | b'B' => {
                let signed = matches!(conversion, b'd' | b'i');
                let (negative, magnitude) = integer_arg(&next(), length, signed);
                format_integer(&mut out, &spec, conversion, negative, magnitude);
            }
            b'a' | b'A' | b'e' | b'E' | b'f' | b'F' | b'g' | b'G' => {
                format_float(&mut out, &spec, conversion, f64::get(&next()));
            }
            b'n' => match length {
                Length::Char => next().store(out.len() as i8),
                Length::Short => next().store(out.len() as i16),
                Length::Long => next().store(out.len() as i64),
                Length::Other => next().store(out.len() as i32),
            },
            _ => panic!(
                "format_c: conversion %{} is not supported",
                conversion as char
            ),
        }
    }
    out.extend_from_slice(rest);
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Ptr;

    fn s(lit: &'static [u8]) -> VaArg {
        Ptr::<i8>::from_string_literal(lit).into()
    }

    #[test]
    fn integers() {
        let va: Vec<VaArg> = vec![(-5i32).into(), 7u32.into(), (-9i64).into(), u64::MAX.into()];
        assert_eq!(
            format_c(b"%d %u %ld %lu", &va),
            b"-5 7 -9 18446744073709551615"
        );
        let va: Vec<VaArg> = vec![(-1i32).into(), 255u32.into(), 8i64.into(), 255u64.into()];
        assert_eq!(format_c(b"%x %X %lo %lx", &va), b"ffffffff FF 10 ff");
        assert_eq!(
            format_c(b"[%5d|%-5d|%05d]", &[1i32.into(), 2i32.into(), 3i32.into()]),
            b"[    1|2    |00003]"
        );
    }

    #[test]
    fn strings_chars_and_floats() {
        let va: Vec<VaArg> = vec![s(b"abc"), (b'z' as i32).into(), 2.5f64.into()];
        assert_eq!(format_c(b"%s %c %.2f", &va), b"abc z 2.50");
        assert_eq!(
            format_c(b"%8s|%-8s|", &[s(b"hi"), s(b"yo")]),
            b"      hi|yo      |"
        );
        assert_eq!(format_c(b"%e", &[1500.0f64.into()]), b"1.500000e+03");
        assert_eq!(format_c(b"%g", &[0.5f64.into()]), b"0.5");
    }

    #[test]
    fn bytes_need_not_be_utf8() {
        // Widths and precisions count bytes, and invalid UTF-8 is copied.
        let va: Vec<VaArg> = vec![
            s(b"a\xe9"),
            s(b"b\xc3\xa9"),
            s(b"\xc3\xa9"),
            (0xe9i32).into(),
        ];
        assert_eq!(
            format_c(b"\xff[%s|%5s|%.1s|%-2c]", &va),
            b"\xff[a\xe9|  b\xc3\xa9|\xc3|\xe9 ]"
        );
    }

    #[test]
    fn percent_signs_consume_no_argument() {
        assert_eq!(format_c(b"100%% %d%%", &[3i32.into()]), b"100% 3%");
        assert_eq!(format_c(b"no conversions", &[]), b"no conversions");
    }

    #[test]
    fn raw_pointers_as_hex() {
        let va: Vec<VaArg> = vec![
            VaArg::RawPtr(std::ptr::null_mut()),
            VaArg::RawPtr(0x10 as *mut _),
        ];
        assert_eq!(format_c(b"%x %x", &va), b"0 10");
    }

    #[test]
    #[should_panic(expected = "integer conversion expects an integer argument")]
    fn wrong_argument_type_panics() {
        format_c(b"%d", &[1.5f64.into()]);
    }

    fn double(fmt: &[u8], value: f64) -> String {
        String::from_utf8(format_c(fmt, &[value.into()])).unwrap()
    }

    #[test]
    fn compact_floats() {
        assert_eq!(double(b"%g", 1e10), "1e+10");
        assert_eq!(double(b"%g", 6.0), "6");
        assert_eq!(double(b"%g", 0.0), "0");
        assert_eq!(double(b"%g", 100000.0), "100000");
        assert_eq!(double(b"%g", 1e6), "1e+06");
        assert_eq!(double(b"%g", 999999.5), "1e+06");
        assert_eq!(double(b"%g", 0.0001), "0.0001");
        assert_eq!(double(b"%g", 0.00001), "1e-05");
        assert_eq!(double(b"%#g", 1.0), "1.00000");
        assert_eq!(double(b"%.3G", 1e-10), "1E-10");
        assert_eq!(double(b"%.0e", 15.0), "2e+01");
        assert_eq!(double(b"%#.0f", 2.5), "2.");
    }

    #[test]
    fn special_floats() {
        assert_eq!(double(b"%05f", f64::INFINITY), "  inf");
        assert_eq!(double(b"%F", -f64::INFINITY), "-INF");
        assert_eq!(double(b"%g", f64::NAN), "nan");
        assert_eq!(double(b"%+08.2f", -0.0), "-0000.00");
        assert_eq!(double(b"%a", 3.0), "0x1.8p+1");
        assert_eq!(double(b"%.0a", 1.5), "0x2p+0");
        assert_eq!(double(b"%a", 0.0), "0x0p+0");
    }

    #[test]
    fn widths_and_precisions() {
        let va: Vec<VaArg> = vec![5i32.into(), 42i32.into(), (-5i32).into(), 42i32.into()];
        assert_eq!(format_c(b"[%*d][%*d]", &va), b"[   42][42   ]");
        assert_eq!(format_c(b"%.*f", &[1i32.into(), 2.25f64.into()]), b"2.2");
        assert_eq!(
            format_c(
                b"[%.3d|%+d|% d|%#x|%#o]",
                &[
                    7i32.into(),
                    7i32.into(),
                    7i32.into(),
                    255i32.into(),
                    8i32.into()
                ]
            ),
            b"[007|+7| 7|0xff|010]"
        );
        assert_eq!(
            format_c(b"%hhd %hu", &[300i32.into(), 65537i32.into()]),
            b"44 1"
        );
        assert_eq!(format_c(b"%p", &[VaArg::RawPtr(0x10 as *mut _)]), b"0x10");
    }
}
