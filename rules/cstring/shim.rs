// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

use crate::{AnyPtr, CChar, Ptr};
use std::cell::RefCell;
use std::ffi::{CStr, CString};

fn c_string(s: &Ptr<i8>) -> CString {
    CString::new(s.to_c_u8_bytes()).unwrap()
}

crate::thread::runtime_static! {
    static STRTOK: RefCell<Ptr<i8>> = RefCell::new(Ptr::null());
}

// The token at the start of `s`, which is ended with a NUL, and the rest.
fn next_token(s: Ptr<i8>, delimiters: Ptr<i8>) -> (Ptr<i8>, Ptr<i8>) {
    if s.is_null() {
        return (Ptr::null(), s);
    }
    let delimiters = delimiters.to_c_bytes();
    let string = s.to_c_bytes();
    let is_delimiter = |c: &i8| delimiters.contains(c);
    let Some(start) = string.iter().position(|c| !is_delimiter(c)) else {
        return (Ptr::null(), s.offset(string.len()));
    };
    let token = s.offset(start);
    match string[start..].iter().position(is_delimiter) {
        Some(len) => {
            token.offset(len).write(0);
            (token, s.offset(start + len + 1))
        }
        None => (token, s.offset(string.len())),
    }
}

pub fn c_strtok(s: Ptr<i8>, delimiters: Ptr<i8>) -> Ptr<i8> {
    let s = if s.is_null() {
        STRTOK.with(|p| p.borrow().clone())
    } else {
        s
    };
    let (token, rest) = next_token(s, delimiters);
    STRTOK.with(|p| *p.borrow_mut() = rest);
    token
}

pub fn c_strtok_r(s: Ptr<i8>, delimiters: Ptr<i8>, rest: Ptr<Ptr<i8>>) -> Ptr<i8> {
    let s = if s.is_null() { rest.read() } else { s };
    let (token, tail) = next_token(s, delimiters);
    rest.write(tail);
    token
}

pub fn c_strsep(string: Ptr<Ptr<i8>>, delimiters: Ptr<i8>) -> Ptr<i8> {
    let token = string.read();
    if token.is_null() {
        return token;
    }
    let delimiters = delimiters.to_c_bytes();
    let end = token
        .to_c_string_iterator()
        .position(|c| delimiters.contains(&c));
    string.write(match end {
        Some(end) => {
            token.offset(end).write(0);
            token.offset(end + 1)
        }
        None => Ptr::null(),
    });
    token
}

pub fn c_strcoll(a: Ptr<i8>, b: Ptr<i8>) -> i32 {
    unsafe { libc::strcoll(c_string(&a).as_ptr(), c_string(&b).as_ptr()) }
}

pub fn c_strxfrm(to: Ptr<i8>, from: Ptr<i8>, size: usize) -> usize {
    let from = c_string(&from);
    let mut buffer = vec![0u8; size];
    let len = unsafe { libc::strxfrm(buffer.as_mut_ptr().cast(), from.as_ptr(), size) };
    if len < size {
        to.write_c_bytes(&buffer[..=len]);
    }
    len
}

pub fn c_strcasestr(string: Ptr<i8>, part: Ptr<i8>) -> Ptr<i8> {
    let lower = |s: &Ptr<i8>| s.to_c_u8_bytes().to_ascii_lowercase();
    let (text, part) = (lower(&string), lower(&part));
    match (0..=text.len()).find(|&i| text[i..].starts_with(&part)) {
        Some(i) => string.offset(i),
        None => Ptr::null(),
    }
}

pub fn c_strncasecmp(a: Ptr<i8>, b: Ptr<i8>, len: usize) -> i32 {
    let lower = |c: Option<i8>| c.unwrap_or(0).to_byte().to_ascii_lowercase() as i32;
    let mut a = a.to_c_string_iterator();
    let mut b = b.to_c_string_iterator();
    for _ in 0..len {
        let (x, y) = (lower(a.next()), lower(b.next()));
        if x != y || x == 0 {
            return x - y;
        }
    }
    0
}

pub fn c_strnlen(string: Ptr<i8>, max: usize) -> usize {
    string.to_c_string_iterator().take(max).count()
}

pub fn c_strndup(string: Ptr<i8>, max: usize) -> Ptr<i8> {
    let bytes = string.to_c_string_iterator().take(max);
    Ptr::alloc_c_str(&bytes.map(i8::to_byte).collect::<Vec<u8>>())
}

pub fn c_stpcpy(to: Ptr<i8>, from: Ptr<i8>) -> Ptr<i8> {
    let mut bytes = from.to_c_u8_bytes();
    bytes.push(0);
    to.write_c_bytes(&bytes);
    to.offset(bytes.len() - 1)
}

pub fn c_stpncpy(to: Ptr<i8>, from: Ptr<i8>, size: usize) -> Ptr<i8> {
    let len = c_strnlen(from.clone(), size);
    let bytes = from.to_c_string_iterator().take(len).map(i8::to_byte);
    let bytes: Vec<u8> = bytes.chain(std::iter::repeat_n(0, size - len)).collect();
    to.write_c_bytes(&bytes);
    to.offset(len)
}

pub fn c_strchrnul(string: Ptr<i8>, c: i32) -> Ptr<i8> {
    let len = string
        .to_c_string_iterator()
        .take_while(|&x| x != c as i8)
        .count();
    string.offset(len)
}

pub fn c_strchr(string: Ptr<i8>, c: i32) -> Ptr<i8> {
    let found = c_strchrnul(string, c);
    if found.read() == c as i8 {
        found
    } else {
        Ptr::null()
    }
}

pub fn c_strrchr(string: Ptr<i8>, c: i32) -> Ptr<i8> {
    let c = c as i8;
    let mut last = Ptr::null();
    let mut len = 0;
    for x in string.to_c_string_iterator() {
        if x == c {
            last = string.offset(len);
        }
        len += 1;
    }
    if c == 0 { string.offset(len) } else { last }
}

pub fn c_memchr(memory: AnyPtr, c: i32, len: usize) -> AnyPtr {
    let mut byte = memory.reinterpret_cast::<u8>();
    for _ in 0..len {
        if byte.read() == c as u8 {
            return byte.to_any();
        }
        byte += 1;
    }
    Ptr::<u8>::null().to_any()
}

/// That of `<string.h>`, which doesn't change the path.
pub fn c_gnu_basename(path: Ptr<i8>) -> Ptr<i8> {
    let slash = c_strrchr(path.clone(), i32::from(b'/'));
    if slash.is_null() {
        path
    } else {
        slash.offset(1)
    }
}

pub fn c_strerror(error: i32) -> Ptr<i8> {
    let mut buffer = [0 as libc::c_char; 256];
    unsafe { libc::strerror_r(error, buffer.as_mut_ptr(), buffer.len()) };
    Ptr::alloc_c_str(unsafe { CStr::from_ptr(buffer.as_ptr()) }.to_bytes())
}

pub fn c_strsignal(signal: i32) -> Ptr<i8> {
    Ptr::alloc_c_str(unsafe { CStr::from_ptr(libc::strsignal(signal)) }.to_bytes())
}

fn bytes(p: &AnyPtr, size: usize) -> Vec<u8> {
    if size == 0 {
        return Vec::new();
    }
    p.reinterpret_cast::<u8>().with_slice(size, <[u8]>::to_vec)
}

pub fn c_memmem(from: AnyPtr, size: usize, part: AnyPtr, part_size: usize) -> AnyPtr {
    let (text, part) = (bytes(&from, size), bytes(&part, part_size));
    match (0..=text.len()).find(|&i| text[i..].starts_with(&part)) {
        Some(at) => from.reinterpret_cast::<u8>().offset(at).to_any(),
        None => AnyPtr::default(),
    }
}

pub fn c_memccpy(to: AnyPtr, from: AnyPtr, c: i32, size: usize) -> AnyPtr {
    let mut to = to.reinterpret_cast::<u8>();
    let mut from = from.reinterpret_cast::<u8>();
    for _ in 0..size {
        let byte = from.read();
        to.write(byte);
        to += 1;
        from += 1;
        if byte == c as u8 {
            return to.to_any();
        }
    }
    AnyPtr::default()
}

pub fn c_strlcpy(to: Ptr<i8>, from: Ptr<i8>, size: usize) -> usize {
    let mut bytes = from.to_c_u8_bytes();
    let length = bytes.len();
    if size > 0 {
        bytes.truncate(size - 1);
        bytes.push(0);
        to.write_c_bytes(&bytes);
    }
    length
}

pub fn c_strlcat(to: Ptr<i8>, from: Ptr<i8>, size: usize) -> usize {
    let length = (0..size)
        .find(|&i| to.offset(i).read() == 0)
        .unwrap_or(size);
    length + c_strlcpy(to.offset(length), from, size - length)
}

/// The functions of the unsafe model, which old C libraries don't have.
pub mod unsafe_cstring {
    use std::ffi::{CStr, c_char, c_int};

    /// # Safety
    /// Same contract as C's `strlcpy`.
    pub unsafe fn strlcpy(to: *mut c_char, from: *const c_char, size: usize) -> usize {
        let length = unsafe { CStr::from_ptr(from) }.count_bytes();
        if size > 0 {
            let copied = length.min(size - 1);
            unsafe {
                to.copy_from_nonoverlapping(from, copied);
                to.add(copied).write(0);
            }
        }
        length
    }

    /// # Safety
    /// Same contract as that of the `basename` of `<string.h>`.
    pub unsafe fn gnu_basename(path: *const c_char) -> *mut c_char {
        let slash = unsafe { libc::strrchr(path, c_int::from(b'/')) };
        if slash.is_null() {
            path.cast_mut()
        } else {
            unsafe { slash.add(1) }
        }
    }

    /// # Safety
    /// Same contract as C's `strlcat`.
    pub unsafe fn strlcat(to: *mut c_char, from: *const c_char, size: usize) -> usize {
        unsafe {
            let length = libc::strnlen(to, size);
            length + strlcpy(to.add(length), from, size - length)
        }
    }
}
