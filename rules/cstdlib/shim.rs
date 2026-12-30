// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

use crate::{AnyPtr, FdRegistry, FnPtr, Ptr, cpp2rust_errno, register_exit_handler};
use std::os::unix::ffi::OsStrExt;
use std::os::unix::process::ExitStatusExt;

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

// The number at the start of a string, without the whitespace before it, and
// the length of its text, or 0 if there is none.
fn parse_float(bytes: &[u8]) -> (f64, usize) {
    let at = |i: usize| bytes.get(i).copied().unwrap_or(0);
    let negative = at(0) == b'-';
    let start = usize::from(matches!(at(0), b'+' | b'-'));
    let signed = |value: f64| if negative { -value } else { value };
    let has = |word: &str| {
        let end = start + word.len();
        bytes.len() >= end && bytes[start..end].eq_ignore_ascii_case(word.as_bytes())
    };
    for (word, value) in [
        ("infinity", f64::INFINITY),
        ("inf", f64::INFINITY),
        ("nan", f64::NAN),
    ] {
        if has(word) {
            return (signed(value), start + word.len());
        }
    }

    let radix = if has("0x") && (at(start + 2).is_ascii_hexdigit() || at(start + 2) == b'.') {
        16
    } else {
        10
    };
    let first = start + if radix == 16 { 2 } else { 0 };
    let mut end = first;
    let mut digits = 0;
    let mut point = None;
    loop {
        let c = at(end);
        if char::from(c).is_digit(radix) {
            digits += 1;
        } else if c == b'.' && point.is_none() {
            point = Some(end);
        } else {
            break;
        }
        end += 1;
    }
    if digits == 0 {
        return if radix == 16 {
            (signed(0.0), start + 1)
        } else {
            (0.0, 0)
        };
    }
    let mantissa_end = end;
    let mut exponent = 0_i64;
    if at(end).eq_ignore_ascii_case(if radix == 16 { &b'p' } else { &b'e' }) {
        let sign = usize::from(matches!(at(end + 1), b'+' | b'-'));
        let mut next = end + 1 + sign;
        if at(next).is_ascii_digit() {
            while at(next).is_ascii_digit() {
                exponent = (exponent * 10 + i64::from(at(next) - b'0')).min(1_000_000);
                next += 1;
            }
            if at(end + 1) == b'-' {
                exponent = -exponent;
            }
            end = next;
        }
    }
    if radix == 10 {
        let text = std::str::from_utf8(&bytes[start..end]).expect("digits are ASCII");
        return (signed(text.parse().expect("a number was parsed")), end);
    }
    // The bits after the most significant ones only affect the rounding.
    let mut mantissa = 0_u64;
    for i in first..mantissa_end {
        let Some(digit) = char::from(at(i)).to_digit(16) else {
            continue;
        };
        if mantissa >> 58 == 0 {
            mantissa = mantissa << 4 | u64::from(digit);
        } else {
            mantissa |= u64::from(digit != 0);
            exponent += 4;
        }
        if point.is_some_and(|point| i > point) {
            exponent -= 4;
        }
    }
    let mut value = mantissa as f64;
    while exponent > 0 && value.is_finite() && value != 0.0 {
        let step = exponent.min(1000);
        value *= 2_f64.powi(step as i32);
        exponent -= step;
    }
    while exponent < 0 && value != 0.0 {
        let step = (-exponent).min(1000);
        value *= 2_f64.powi(-step as i32);
        exponent += step;
    }
    (signed(value), end)
}

pub fn c_strtod(s: Ptr<i8>, end: Ptr<Ptr<i8>>) -> f64 {
    let bytes = s.to_c_u8_bytes();
    let blank = bytes
        .iter()
        .take_while(|c| c.is_ascii_whitespace() || **c == 0x0b)
        .count();
    let (value, len) = parse_float(&bytes[blank..]);
    let used = if len == 0 { 0 } else { blank + len };
    if !end.is_null() {
        end.write(s.offset(used as isize));
    }
    let text = &bytes[blank..blank + len];
    if value.is_infinite() && text.iter().any(u8::is_ascii_digit) {
        cpp2rust_errno().write(libc::ERANGE);
    }
    value
}

macro_rules! random_numbers {
    ($($name:ident $function:ident($($arg:ident: $type:ty)?) $(-> $result:ty)?;)*) => {$(
        pub fn $name($($arg: $type)?) $(-> $result)? {
            unsafe { libc::$function($($arg)?) }
        }
    )*};
}

random_numbers! {
    c_rand rand() -> i32;
    c_srand srand(seed: u32);
    c_drand48 drand48() -> f64;
    c_lrand48 lrand48() -> i64;
    c_mrand48 mrand48() -> i64;
    c_srand48 srand48(seed: i64);
}

pub fn c_rand_r(seed: Ptr<u32>) -> i32 {
    let mut value = seed.read();
    let result = unsafe { crate::c_api::rand_r(&mut value) };
    seed.write(value);
    result
}

pub fn c_posix_memalign(result: Ptr<AnyPtr>, size: usize) -> i32 {
    result.write(crate::c_malloc(size));
    0
}

pub fn c_atexit(handler: FnPtr<fn()>) -> i32 {
    register_exit_handler(Box::new(move || handler.call()));
    0
}

/// # Safety
///
/// The handler must be valid to call at the exit of the program.
pub unsafe fn c_atexit_unsafe(handler: Option<unsafe fn()>) -> i32 {
    if let Some(handler) = handler {
        register_exit_handler(Box::new(move || unsafe { handler() }));
    }
    0
}

pub fn c_setenv(name: Ptr<i8>, value: Ptr<i8>, overwrite: i32) -> i32 {
    let (name, value) = (name.to_c_u8_bytes(), value.to_c_u8_bytes());
    if name.is_empty() || name.contains(&b'=') {
        cpp2rust_errno().write(libc::EINVAL);
        return -1;
    }
    let name = std::ffi::OsStr::from_bytes(&name);
    if overwrite != 0 || std::env::var_os(name).is_none() {
        // The programs of this model have a single thread.
        unsafe { std::env::set_var(name, std::ffi::OsStr::from_bytes(&value)) };
    }
    0
}

pub fn c_unsetenv(name: Ptr<i8>) -> i32 {
    let name = name.to_c_u8_bytes();
    if name.is_empty() || name.contains(&b'=') {
        cpp2rust_errno().write(libc::EINVAL);
        return -1;
    }
    unsafe { std::env::remove_var(std::ffi::OsStr::from_bytes(&name)) };
    0
}

pub fn c_system(command: Ptr<i8>) -> i32 {
    if command.is_null() {
        return 1;
    }
    let status = command.with_c_os_str(|command| {
        let mut shell = std::process::Command::new("/bin/sh");
        shell.arg("-c").arg(command).status()
    });
    match status {
        Ok(status) => status.into_raw(),
        Err(error) => {
            cpp2rust_errno().write(error.raw_os_error().unwrap_or(libc::EIO));
            -1
        }
    }
}

pub fn c_mkstemp(template: Ptr<i8>) -> i32 {
    match nix::unistd::mkstemp(template.to_c_u8_bytes().as_slice()) {
        Ok((fd, path)) => {
            template.write_c_bytes(path.as_os_str().as_bytes());
            FdRegistry::register(fd)
        }
        Err(error) => {
            cpp2rust_errno().write(error as i32);
            -1
        }
    }
}

// The result of div. It is generic instead of three equal structs.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
#[repr(C)]
pub struct DivResult<T> {
    pub quot: T,
    pub rem: T,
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

    #[test]
    fn floats() {
        assert_eq!(parse_float(b"1.5e3x"), (1500.0, 5));
        assert_eq!(parse_float(b"-.5"), (-0.5, 3));
        assert_eq!(parse_float(b"3e"), (3.0, 1));
        assert_eq!(parse_float(b"3e+"), (3.0, 1));
        assert_eq!(parse_float(b"."), (0.0, 0));
        assert_eq!(parse_float(b"x"), (0.0, 0));
        assert_eq!(parse_float(b"0x1.8p1"), (3.0, 7));
        assert_eq!(parse_float(b"0xff"), (255.0, 4));
        assert_eq!(parse_float(b"0xg"), (0.0, 1));
        assert_eq!(parse_float(b"-INFinite"), (f64::NEG_INFINITY, 4));
        assert_eq!(parse_float(b"1e999"), (f64::INFINITY, 5));
    }
}
