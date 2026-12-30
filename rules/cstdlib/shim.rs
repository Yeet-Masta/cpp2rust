// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

use crate::{Ptr, cpp2rust_errno};

// The integer at the start of a C string.
#[derive(Debug, PartialEq)]
struct ParsedInteger {
    // The absolute value, or None if it does not fit.
    magnitude: Option<u64>,
    negative: bool,
    // The number of characters read, which is 0 if there is no integer.
    len: usize,
}

// Parses the subject sequence of [7.24.1.8] of the C standard. The base must be
// valid.
fn parse_integer(s: &[u8], base: u32) -> ParsedInteger {
    let is_space = |c: &u8| matches!(c, b' ' | b'\t'..=b'\r');
    let digit = |i: usize, base: u32| s.get(i).and_then(|&c| (c as char).to_digit(base));

    let mut pos = s.iter().take_while(|&c| is_space(c)).count();
    let negative = s.get(pos) == Some(&b'-');
    if matches!(s.get(pos), Some(b'+' | b'-')) {
        pos += 1;
    }

    let has_hex_prefix = s.get(pos) == Some(&b'0')
        && matches!(s.get(pos + 1), Some(b'x' | b'X'))
        && digit(pos + 2, 16).is_some();
    let base = match base {
        0 if has_hex_prefix => 16,
        0 if s.get(pos) == Some(&b'0') => 8,
        0 => 10,
        base => base,
    };
    if base == 16 && has_hex_prefix {
        pos += 2;
    }

    let start = pos;
    let mut magnitude = Some(0_u64);
    while let Some(d) = digit(pos, base) {
        magnitude = magnitude
            .and_then(|m| m.checked_mul(base as u64))
            .and_then(|m| m.checked_add(d as u64));
        pos += 1;
    }
    ParsedInteger {
        magnitude,
        negative,
        len: if pos == start { 0 } else { pos },
    }
}

fn parse_c_str(s: Ptr<i8>, end: Ptr<Ptr<i8>>, base: i32) -> ParsedInteger {
    if base != 0 && !(2..=36).contains(&base) {
        cpp2rust_errno().write(libc::EINVAL);
        return ParsedInteger {
            magnitude: Some(0),
            negative: false,
            len: 0,
        };
    }
    let parsed = s.with_c_bytes(|s| parse_integer(s, base as u32));
    if !end.is_null() {
        end.write(s.offset(parsed.len));
    }
    parsed
}

// strtol and strtoll, as long and long long have the same size.
pub fn c_strtol(s: Ptr<i8>, end: Ptr<Ptr<i8>>, base: i32) -> i64 {
    let parsed = parse_c_str(s, end, base);
    let value = parsed.magnitude.and_then(|m| {
        if parsed.negative {
            0_i64.checked_sub_unsigned(m)
        } else {
            i64::try_from(m).ok()
        }
    });
    value.unwrap_or_else(|| {
        cpp2rust_errno().write(libc::ERANGE);
        if parsed.negative { i64::MIN } else { i64::MAX }
    })
}

// strtoul and strtoull, which negate the value of a negative number.
pub fn c_strtoul(s: Ptr<i8>, end: Ptr<Ptr<i8>>, base: i32) -> u64 {
    let parsed = parse_c_str(s, end, base);
    match parsed.magnitude {
        Some(m) if parsed.negative => m.wrapping_neg(),
        Some(m) => m,
        None => {
            cpp2rust_errno().write(libc::ERANGE);
            u64::MAX
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn parse(s: &str, base: u32) -> (Option<u64>, bool, usize) {
        let parsed = parse_integer(s.as_bytes(), base);
        (parsed.magnitude, parsed.negative, parsed.len)
    }

    #[test]
    fn prefixes() {
        assert_eq!(parse("0x1fz", 0), (Some(0x1f), false, 4));
        assert_eq!(parse("0X1F", 16), (Some(0x1f), false, 4));
        assert_eq!(parse("0x", 0), (Some(0), false, 1));
        assert_eq!(parse("0xg", 16), (Some(0), false, 1));
        assert_eq!(parse("017", 0), (Some(15), false, 3));
        assert_eq!(parse("017", 10), (Some(17), false, 3));
        assert_eq!(parse("08", 0), (Some(0), false, 1));
    }

    #[test]
    fn signs_and_spaces() {
        assert_eq!(parse(" \t\n\x0b\x0c\r-42 7", 10), (Some(42), true, 9));
        assert_eq!(parse("+5", 10), (Some(5), false, 2));
        assert_eq!(parse("+-5", 10).2, 0);
        assert_eq!(parse("  -", 10).2, 0);
        assert_eq!(parse("", 10).2, 0);
        assert_eq!(parse("zz", 36), (Some(35 * 36 + 35), false, 2));
    }

    #[test]
    fn limits() {
        let end = Ptr::<Ptr<i8>>::null;
        let long = |s: &'static [u8]| c_strtol(Ptr::<i8>::from_string_literal(s), end(), 10);
        let ulong = |s: &'static [u8]| c_strtoul(Ptr::<i8>::from_string_literal(s), end(), 10);
        assert_eq!(long(b"9223372036854775807"), i64::MAX);
        assert_eq!(long(b"9223372036854775808"), i64::MAX);
        assert_eq!(long(b"-9223372036854775808"), i64::MIN);
        assert_eq!(long(b"-99999999999999999999"), i64::MIN);
        assert_eq!(ulong(b"18446744073709551615"), u64::MAX);
        assert_eq!(ulong(b"-1"), u64::MAX);
        assert_eq!(ulong(b"18446744073709551616"), u64::MAX);
        assert_eq!(cpp2rust_errno().read(), libc::ERANGE);
    }
}
