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
