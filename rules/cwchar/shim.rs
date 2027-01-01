// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

use crate::Ptr;

// The characters of a wide string, without its terminator.
pub fn wide(string: &Ptr<i32>) -> Vec<i32> {
    let mut at = string.clone();
    let mut characters = Vec::new();
    loop {
        match at.read() {
            0 => return characters,
            c => characters.push(c),
        }
        at += 1;
    }
}

fn write_wide(to: &Ptr<i32>, characters: &[i32]) {
    let mut to = to.clone();
    for &c in characters {
        to.write(c);
        to += 1;
    }
}

fn read_wide(from: &Ptr<i32>, size: usize) -> Vec<i32> {
    let mut from = from.clone();
    let mut characters = Vec::with_capacity(size);
    for _ in 0..size {
        characters.push(from.read());
        from += 1;
    }
    characters
}

fn order(ordering: std::cmp::Ordering) -> i32 {
    ordering as i32
}

pub fn c_wcscpy(to: Ptr<i32>, from: Ptr<i32>) -> Ptr<i32> {
    let mut characters = wide(&from);
    characters.push(0);
    write_wide(&to, &characters);
    to
}

pub fn c_wcsncpy(to: Ptr<i32>, from: Ptr<i32>, size: usize) -> Ptr<i32> {
    let mut characters = wide(&from);
    characters.resize(size, 0);
    write_wide(&to, &characters);
    to
}

pub fn c_wcscat(to: Ptr<i32>, from: Ptr<i32>) -> Ptr<i32> {
    c_wcscpy(to.offset(wide(&to).len()), from);
    to
}

pub fn c_wcscmp(a: Ptr<i32>, b: Ptr<i32>) -> i32 {
    order(wide(&a).cmp(&wide(&b)))
}

pub fn c_wcsncmp(a: Ptr<i32>, b: Ptr<i32>, size: usize) -> i32 {
    let mut at = (a, b);
    for _ in 0..size {
        let (x, y) = (at.0.read(), at.1.read());
        if x != y || x == 0 {
            return order(x.cmp(&y));
        }
        at.0 += 1;
        at.1 += 1;
    }
    0
}

pub fn c_wcschr(string: Ptr<i32>, c: i32) -> Ptr<i32> {
    let mut characters = wide(&string);
    characters.push(0);
    match characters.iter().position(|&x| x == c) {
        Some(at) => string.offset(at),
        None => Ptr::null(),
    }
}

pub fn c_wcsrchr(string: Ptr<i32>, c: i32) -> Ptr<i32> {
    let mut characters = wide(&string);
    characters.push(0);
    match characters.iter().rposition(|&x| x == c) {
        Some(at) => string.offset(at),
        None => Ptr::null(),
    }
}

pub fn c_wcsstr(string: Ptr<i32>, part: Ptr<i32>) -> Ptr<i32> {
    let (text, part) = (wide(&string), wide(&part));
    match (0..=text.len()).find(|&i| text[i..].starts_with(&part)) {
        Some(at) => string.offset(at),
        None => Ptr::null(),
    }
}

pub fn c_wmemcpy(to: Ptr<i32>, from: Ptr<i32>, size: usize) -> Ptr<i32> {
    write_wide(&to, &read_wide(&from, size));
    to
}

pub fn c_wmemset(to: Ptr<i32>, c: i32, size: usize) -> Ptr<i32> {
    write_wide(&to, &vec![c; size]);
    to
}

pub fn c_wmemcmp(a: Ptr<i32>, b: Ptr<i32>, size: usize) -> i32 {
    order(read_wide(&a, size).cmp(&read_wide(&b, size)))
}

pub fn c_wmemchr(string: Ptr<i32>, c: i32, size: usize) -> Ptr<i32> {
    match read_wide(&string, size).iter().position(|&x| x == c) {
        Some(at) => string.offset(at),
        None => Ptr::null(),
    }
}

// Calls `parse` with a copy of the string, and stores the end of the number.
fn parse_wide<T>(
    string: Ptr<i32>,
    end: Ptr<Ptr<i32>>,
    parse: impl FnOnce(*const i32, *mut *mut i32) -> T,
) -> T {
    let mut characters = wide(&string);
    characters.push(0);
    let start = characters.as_ptr();
    let mut number_end = std::ptr::null_mut();
    let value = parse(start, &mut number_end);
    if !end.is_null() {
        end.write(string.offset((number_end as usize - start as usize) / size_of::<i32>()));
    }
    value
}

pub fn c_wcstol(string: Ptr<i32>, end: Ptr<Ptr<i32>>, base: i32) -> i64 {
    parse_wide(string, end, |s, end| unsafe {
        crate::c_api::wcstol(s, end, base)
    })
}

pub fn c_wcstod(string: Ptr<i32>, end: Ptr<Ptr<i32>>) -> f64 {
    parse_wide(string, end, |s, end| unsafe {
        crate::c_api::wcstod(s, end)
    })
}

pub fn c_wcstof(string: Ptr<i32>, end: Ptr<Ptr<i32>>) -> f32 {
    parse_wide(string, end, |s, end| unsafe {
        crate::c_api::wcstof(s, end)
    })
}

pub fn c_wcstoul(string: Ptr<i32>, end: Ptr<Ptr<i32>>, base: i32) -> u64 {
    parse_wide(string, end, |s, end| unsafe {
        crate::c_api::wcstoul(s, end, base)
    })
}

pub fn c_wcsspn(string: Ptr<i32>, set: Ptr<i32>) -> usize {
    let set = wide(&set);
    let string = wide(&string);
    string.iter().take_while(|c| set.contains(c)).count()
}

pub fn c_wcscspn(string: Ptr<i32>, set: Ptr<i32>) -> usize {
    let set = wide(&set);
    let string = wide(&string);
    string.iter().take_while(|c| !set.contains(c)).count()
}

pub fn c_wcspbrk(string: Ptr<i32>, set: Ptr<i32>) -> Ptr<i32> {
    let at = string.offset(c_wcscspn(string.clone(), set));
    if at.read() == 0 { Ptr::null() } else { at }
}

pub fn c_wcsdup(string: Ptr<i32>) -> Ptr<i32> {
    let mut characters = wide(&string);
    characters.push(0);
    Ptr::alloc_array(characters.into_boxed_slice())
}

// The conversions depend on the locale of the C library.

/// The bytes of a wide string, or None if a character has none.
fn multibyte(mut characters: Vec<i32>) -> Option<Vec<u8>> {
    characters.push(0);
    let mut bytes = vec![0u8; characters.len() * 6];
    // SAFETY: a character takes at most six bytes.
    let len = unsafe {
        crate::c_api::wcstombs(bytes.as_mut_ptr().cast(), characters.as_ptr(), bytes.len())
    };
    if len == usize::MAX {
        crate::cpp2rust_errno().write(libc::EILSEQ);
        return None;
    }
    bytes.truncate(len);
    Some(bytes)
}

/// The characters of a multibyte string, or None if it is invalid.
pub fn wide_characters(mut bytes: Vec<u8>) -> Option<Vec<i32>> {
    bytes.push(0);
    let mut characters = vec![0; bytes.len()];
    // SAFETY: a character takes at least one byte.
    let len = unsafe {
        crate::c_api::mbstowcs(
            characters.as_mut_ptr(),
            bytes.as_ptr().cast(),
            characters.len(),
        )
    };
    if len == usize::MAX {
        crate::cpp2rust_errno().write(libc::EILSEQ);
        return None;
    }
    characters.truncate(len);
    Some(characters)
}

pub fn c_mbstowcs(to: Ptr<i32>, from: Ptr<i8>, size: usize) -> usize {
    let Some(mut characters) = wide_characters(from.to_c_u8_bytes()) else {
        return usize::MAX;
    };
    let len = characters.len();
    if to.is_null() {
        return len;
    }
    characters.push(0);
    write_wide(&to, &characters[..size.min(len + 1)]);
    size.min(len)
}

pub fn c_wcstombs(to: Ptr<i8>, from: Ptr<i32>, size: usize) -> usize {
    let characters = wide(&from);
    if to.is_null() {
        return multibyte(characters).map_or(usize::MAX, |bytes| bytes.len());
    }
    // A character is written whole, or not at all.
    let mut bytes = Vec::new();
    for c in characters {
        let Some(encoded) = multibyte(vec![c]) else {
            return usize::MAX;
        };
        if bytes.len() + encoded.len() > size {
            to.write_c_bytes(&bytes);
            return bytes.len();
        }
        bytes.extend(encoded);
    }
    let len = bytes.len();
    if len < size {
        bytes.push(0);
    }
    to.write_c_bytes(&bytes);
    len
}

pub fn c_mbtowc(to: Ptr<i32>, from: Ptr<i8>, size: usize) -> i32 {
    // The encodings have no states.
    if from.is_null() {
        return 0;
    }
    let mut bytes = Vec::new();
    for i in 0..size.min(6) {
        bytes.push(from.offset(i).read() as u8);
        let mut c = 0;
        // SAFETY: it reads at most the bytes that there are.
        let len = unsafe { crate::c_api::mbtowc(&mut c, bytes.as_ptr().cast(), bytes.len()) };
        if len >= 0 {
            if !to.is_null() {
                to.write(c);
            }
            return len;
        }
        // SAFETY: it only resets the state.
        unsafe { crate::c_api::mbtowc(&mut c, std::ptr::null(), 0) };
    }
    crate::cpp2rust_errno().write(libc::EILSEQ);
    -1
}

pub fn c_mblen(string: Ptr<i8>, size: usize) -> i32 {
    c_mbtowc(Ptr::null(), string, size)
}

pub fn c_wctomb(to: Ptr<i8>, c: i32) -> i32 {
    if to.is_null() {
        return 0;
    }
    if c == 0 {
        to.write(0);
        return 1;
    }
    match multibyte(vec![c]) {
        Some(bytes) => {
            to.write_c_bytes(&bytes);
            bytes.len() as i32
        }
        None => -1,
    }
}

pub fn c_fputwc(c: i32, file: Ptr<crate::CFile>) -> u32 {
    match multibyte(vec![c]) {
        Some(bytes) if file.write_stream(&bytes) == bytes.len() => c as u32,
        _ => u32::MAX,
    }
}

pub fn c_fputws(string: Ptr<i32>, file: Ptr<crate::CFile>) -> i32 {
    match multibyte(wide(&string)) {
        Some(bytes) if file.write_stream(&bytes) == bytes.len() => 1,
        _ => -1,
    }
}

// The conversions of a wide format mean the same as those of a multibyte one.
fn format_wide(format: Ptr<i32>, va: &[crate::VaArg]) -> Option<Vec<i32>> {
    wide_characters(crate::format_c(&multibyte(wide(&format))?, va))
}

pub fn c_fwprintf(file: Ptr<crate::CFile>, format: Ptr<i32>, va: &[crate::VaArg]) -> i32 {
    let Some(text) = format_wide(format, va) else {
        return -1;
    };
    let len = text.len() as i32;
    match multibyte(text) {
        Some(bytes) if file.write_stream(&bytes) == bytes.len() => len,
        _ => -1,
    }
}

pub fn c_swprintf(to: Ptr<i32>, size: usize, format: Ptr<i32>, va: &[crate::VaArg]) -> i32 {
    match format_wide(format, va) {
        Some(mut text) if text.len() < size => {
            let len = text.len() as i32;
            text.push(0);
            write_wide(&to, &text);
            len
        }
        _ => -1,
    }
}

/// The character of the `count` bytes of which `bytes` holds the first one as
/// its lowest, or -1 (EILSEQ), or -2 if they are the start of one.
pub fn decode_character(bytes: u32, count: i32) -> i32 {
    let bytes = bytes.to_le_bytes();
    let mut c = 0;
    let mut state = [0u32; 2];
    // SAFETY: it reads at most the bytes that there are.
    match unsafe {
        crate::c_api::mbrtowc(&mut c, bytes.as_ptr().cast(), count as usize, &mut state)
    } as isize
    {
        -2 if count < 4 => -2,
        error if error < 0 => -1,
        _ => c,
    }
}

/// The bytes of the character, in the same way, and above the lowest 32 bits
/// their count, or -1 (EILSEQ).
pub fn encode_character(c: i32) -> i64 {
    let mut bytes = [0u8; 16];
    let mut state = [0u32; 2];
    // SAFETY: a character takes fewer bytes than there are.
    let count = unsafe { crate::c_api::wcrtomb(bytes.as_mut_ptr().cast(), c, &mut state) };
    if count == usize::MAX {
        return -1;
    }
    let bytes = u32::from_le_bytes([bytes[0], bytes[1], bytes[2], bytes[3]]);
    (count as i64) << 32 | bytes as i64
}

/// The characters that the locale encodes as the bytes, without those that
/// aren't valid.
pub fn decode_characters(mut bytes: &[u8]) -> Vec<i32> {
    let mut characters = Vec::new();
    while !bytes.is_empty() {
        let c = (1..=bytes.len().min(4)).find_map(|count| {
            let mut first = [0; 4];
            first[..count].copy_from_slice(&bytes[..count]);
            let c = decode_character(u32::from_le_bytes(first), count as i32);
            (c >= 0).then_some((c, count))
        });
        characters.extend(c.map(|(c, _)| c));
        bytes = &bytes[c.map_or(1, |(_, count)| count)..];
    }
    characters
}

pub fn c_decode_character(bytes: u32, count: i32) -> i32 {
    let c = decode_character(bytes, count);
    if c == -1 {
        crate::cpp2rust_errno().write(libc::EILSEQ);
    }
    c
}

pub fn c_encode_character(c: i32) -> i64 {
    let bytes = encode_character(c);
    if bytes == -1 {
        crate::cpp2rust_errno().write(libc::EILSEQ);
    }
    bytes
}

pub fn c_fgetwc(file: Ptr<crate::CFile>) -> u32 {
    let mut bytes = 0;
    for count in 0..4 {
        let byte = file.getc();
        if byte < 0 {
            return u32::MAX;
        }
        bytes |= (byte as u32) << (8 * count);
        match c_decode_character(bytes, count + 1) {
            -2 => {}
            c => return c as u32,
        }
    }
    u32::MAX
}

pub fn c_ungetwc(c: u32, file: Ptr<crate::CFile>) -> u32 {
    if c == u32::MAX {
        return c;
    }
    let bytes = c_encode_character(c as i32);
    if bytes < 0 {
        return u32::MAX;
    }
    for i in (0..bytes >> 32).rev() {
        file.with_mut(|file| file.ungetc((bytes >> (8 * i) & 0xff) as i32));
    }
    c
}
