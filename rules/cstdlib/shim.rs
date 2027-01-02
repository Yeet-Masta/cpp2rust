// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

use crate::{
    AnyPtr, FdRegistry, FnPtr, Ptr, cpp2rust_errno, cpp2rust_errno_unsafe, register_exit_handler,
};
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

macro_rules! parse_numbers {
    ($($name:ident $function:ident $type:ty;)*) => {$(
        pub fn $name(s: Ptr<i8>, end: Ptr<Ptr<i8>>) -> $type {
            let (value, len, error) = s.with_c_bytes(|bytes| {
                let text = std::ffi::CString::new(bytes).expect("no zero is in a C string");
                let mut end = std::ptr::null_mut();
                // SAFETY: text ends with a zero, and end points into it.
                unsafe {
                    *cpp2rust_errno_unsafe() = 0;
                    let value = libc::$function(text.as_ptr(), &raw mut end);
                    let len = end.offset_from(text.as_ptr());
                    (value, len, *cpp2rust_errno_unsafe())
                }
            });
            if !end.is_null() {
                end.write(s.offset(len));
            }
            if error != 0 {
                cpp2rust_errno().write(error);
            }
            value
        }
    )*};
}

parse_numbers! {
    c_strtod strtod f64;
    c_strtof strtof f32;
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

pub fn c_posix_memalign(result: Ptr<AnyPtr>, align: usize, size: usize) -> i32 {
    if !align.is_power_of_two() || !align.is_multiple_of(size_of::<usize>()) {
        return libc::EINVAL;
    }
    result.write(crate::c_aligned_alloc(align, size));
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
        // Only one thread of a program of this model runs at a time.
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
    let mut shell = std::process::Command::new("/bin/sh");
    command.with_c_os_str(|command| shell.arg("-c").arg(command));
    let status = crate::without_turn(|| shell.status());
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

pub fn c_mkdtemp(template: Ptr<i8>) -> Ptr<i8> {
    match nix::unistd::mkdtemp(template.to_c_u8_bytes().as_slice()) {
        Ok(path) => {
            template.write_c_bytes(path.as_os_str().as_bytes());
            template
        }
        Err(error) => {
            cpp2rust_errno().write(error as i32);
            Ptr::null()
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

impl<T: 'static> crate::FnPtrArg for DivResult<T> {
    fn to_repr(self) -> crate::ArgRepr {
        crate::record_to_repr(self)
    }
    fn from_repr(r: crate::ArgRepr) -> Self {
        crate::record_from_repr(r)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // The tests that use errno, which is that of the program's main thread, run
    // one at a time.
    static ERRNO: std::sync::Mutex<()> = std::sync::Mutex::new(());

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
        let _errno = ERRNO.lock();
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
        let _errno = ERRNO.lock();
        let parse = |text: &'static [u8]| {
            let s = Ptr::<u8>::from_string_literal(text).reinterpret_cast::<i8>();
            let end = std::rc::Rc::new(std::cell::RefCell::new(Ptr::null()));
            let value = c_strtod(s.clone(), crate::AsPointer::as_pointer(&end));
            (value, end.take() - s)
        };
        assert_eq!(parse(b" 1.5e3x\0"), (1500.0, 6));
        assert_eq!(parse(b"3e+\0"), (3.0, 1));
        assert_eq!(parse(b".\0"), (0.0, 0));
        assert_eq!(parse(b"0x1.8p1\0"), (3.0, 7));
        cpp2rust_errno().write(0);
        assert_eq!(parse(b"1e-999\0"), (0.0, 6));
        assert_eq!(cpp2rust_errno().read(), libc::ERANGE);
    }
}

/// The functions of the unsafe model that the libc crate doesn't have.
pub mod unsafe_stdlib {
    use libc::c_char;

    pub type Digits = unsafe extern "C" fn(f64, i32, *mut i32, *mut i32) -> *mut c_char;

    unsafe extern "C" {
        pub fn ecvt(value: f64, digits: i32, point: *mut i32, sign: *mut i32) -> *mut c_char;
        pub fn fcvt(value: f64, digits: i32, point: *mut i32, sign: *mut i32) -> *mut c_char;
        pub fn gcvt(value: f64, digits: i32, buffer: *mut c_char) -> *mut c_char;
        pub fn getsubopt(
            option: *mut *mut c_char,
            tokens: *const *mut c_char,
            value: *mut *mut c_char,
        ) -> i32;
    }
}

pub fn c_ecvt(value: f64, digits: i32, point: Ptr<i32>, sign: Ptr<i32>) -> Ptr<i8> {
    convert_digits(value, digits, point, sign, unsafe_stdlib::ecvt)
}

pub fn c_fcvt(value: f64, digits: i32, point: Ptr<i32>, sign: Ptr<i32>) -> Ptr<i8> {
    convert_digits(value, digits, point, sign, unsafe_stdlib::fcvt)
}

fn convert_digits(
    value: f64,
    digits: i32,
    point: Ptr<i32>,
    sign: Ptr<i32>,
    convert: unsafe_stdlib::Digits,
) -> Ptr<i8> {
    let (mut c_point, mut c_sign) = (0, 0);
    let string = unsafe {
        let string = convert(value, digits, &mut c_point, &mut c_sign);
        std::ffi::CStr::from_ptr(string).to_bytes()
    };
    point.write(c_point);
    sign.write(c_sign);
    Ptr::alloc_c_str(string)
}

pub fn c_gcvt(value: f64, digits: i32, buffer: Ptr<i8>) -> Ptr<i8> {
    // More digits than a double has are zeros, which aren't written.
    let digits = digits.clamp(0, 17);
    let mut string = [0_u8; 64];
    unsafe { unsafe_stdlib::gcvt(value, digits, string.as_mut_ptr().cast()) };
    let end = string.iter().position(|&c| c == 0).unwrap();
    buffer.write_c_bytes(&string[..=end]);
    buffer
}

/// Changes of the string after the call don't change the environment.
pub fn c_putenv(string: Ptr<i8>) -> i32 {
    let bytes = string.to_c_u8_bytes();
    let name = Ptr::alloc_c_str(bytes.split(|&c| c == b'=').next().unwrap());
    let result = match bytes.iter().position(|&c| c == b'=') {
        Some(i) => c_setenv(name.clone(), string.offset(i + 1), 1),
        None => c_unsetenv(name.clone()),
    };
    name.delete();
    result
}

pub fn c_getsubopt(option: Ptr<Ptr<i8>>, tokens: Ptr<Ptr<i8>>, value: Ptr<Ptr<i8>>) -> i32 {
    let start = option.read();
    let bytes = start.to_c_u8_bytes();
    if bytes.is_empty() {
        return -1;
    }
    let end = bytes.iter().position(|&c| c == b',').unwrap_or(bytes.len());
    let equals = bytes[..end].iter().position(|&c| c == b'=');
    if end < bytes.len() {
        start.offset(end).write(0);
        option.write(start.offset(end + 1));
    } else {
        option.write(start.offset(end));
    }
    let name = &bytes[..equals.unwrap_or(end)];
    let known = (0..)
        .map(|i| tokens.offset(i).read())
        .take_while(|token| !token.is_null())
        .position(|token| token.to_c_u8_bytes() == name);
    match known {
        Some(i) => {
            value.write(equals.map_or(Ptr::null(), |equals| start.offset(equals + 1)));
            i as i32
        }
        None => {
            value.write(start);
            -1
        }
    }
}

pub fn c_at_quick_exit(handler: FnPtr<fn()>) -> i32 {
    crate::register_quick_exit_handler(Box::new(move || handler.call()));
    0
}

/// # Safety
///
/// The handler must be valid to call at the exit of the program.
pub unsafe fn c_at_quick_exit_unsafe(handler: Option<unsafe fn()>) -> i32 {
    if let Some(handler) = handler {
        crate::register_quick_exit_handler(Box::new(move || unsafe { handler() }));
    }
    0
}

/// The handler gets the status that the program exits with.
pub fn c_on_exit(handler: FnPtr<fn(i32, AnyPtr)>, arg: AnyPtr) -> i32 {
    register_exit_handler(Box::new(move || handler.call(crate::exit_status(), arg)));
    0
}

/// # Safety
///
/// The handler must be valid to call at the exit of the program.
pub unsafe fn c_on_exit_unsafe(
    handler: Option<unsafe fn(i32, *mut libc::c_void)>,
    arg: *mut libc::c_void,
) -> i32 {
    if let Some(handler) = handler {
        register_exit_handler(Box::new(move || unsafe {
            handler(crate::exit_status(), arg)
        }));
    }
    0
}

// The states of random that the program made, with the memory of C for them.
crate::thread::runtime_static! {
    static RANDOM_STATES: std::cell::RefCell<RandomStates> = std::cell::RefCell::default();
}

#[derive(Default)]
struct RandomStates {
    states: Vec<(Ptr<i8>, *mut libc::c_char)>,
    // Null for the initial one.
    current: Ptr<i8>,
}

pub fn c_initstate(seed: u32, state: Ptr<i8>, size: usize) -> Ptr<i8> {
    if size < 8 {
        cpp2rust_errno().write(libc::EINVAL);
        return Ptr::null();
    }
    let memory = Box::leak(vec![0_u64; size.div_ceil(8)].into_boxed_slice());
    let native = memory.as_mut_ptr().cast::<libc::c_char>();
    let old = unsafe { initstate(seed, native, size) };
    RANDOM_STATES.with_borrow_mut(|states| {
        if states.states.is_empty() {
            // The program can't access this one, but give it back.
            let initial = Ptr::alloc_array(vec![0_i8; 1].into_boxed_slice());
            states.states.push((initial.clone(), old));
            states.current = initial;
        }
        states.states.retain(|(pointer, _)| *pointer != state);
        states.states.push((state.clone(), native));
        std::mem::replace(&mut states.current, state)
    })
}

unsafe extern "C" {
    fn initstate(seed: u32, state: *mut libc::c_char, size: usize) -> *mut libc::c_char;
    fn setstate(state: *mut libc::c_char) -> *mut libc::c_char;
}

pub fn c_setstate(state: Ptr<i8>) -> Ptr<i8> {
    RANDOM_STATES.with_borrow_mut(|states| {
        let native = states.states.iter().find(|(pointer, _)| *pointer == state);
        let Some(&(_, native)) = native else {
            cpp2rust_errno().write(libc::EINVAL);
            return Ptr::null();
        };
        unsafe { setstate(native) };
        std::mem::replace(&mut states.current, state)
    })
}

crate::thread::runtime_static! {
    // What seed48 returns a pointer to.
    static OLD_SEED: Ptr<u16> = Ptr::alloc_array(vec![0_u16; 3].into_boxed_slice());
}

pub fn c_seed48(seed: Ptr<u16>) -> Ptr<u16> {
    let mut new = [0, 1, 2].map(|i| seed.offset(i).read());
    // SAFETY: both arrays have three elements.
    let old = unsafe { *crate::c_api::seed48(new.as_mut_ptr()).cast::<[u16; 3]>() };
    let result = OLD_SEED.with(Clone::clone);
    for (i, part) in old.into_iter().enumerate() {
        result.offset(i).write(part);
    }
    result
}
