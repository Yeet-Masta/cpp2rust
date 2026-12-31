// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

use crate::Ptr;
use std::cell::RefCell;
use std::collections::VecDeque;
use std::ffi::{CStr, CString, c_char};

/// The number of the network interface at the position, or 0 after the last.
pub fn interface_at(position: i32) -> u32 {
    let interfaces = nix::net::if_::if_nameindex();
    let interfaces = interfaces
        .as_ref()
        .map(|all| all.iter().nth(position as usize));
    interfaces
        .ok()
        .flatten()
        .map_or(0, |interface| interface.index())
}

#[repr(C)]
struct Words {
    count: usize,
    words: *mut *mut c_char,
    offset: usize,
    // Some systems have more members.
    others: [usize; 8],
}

unsafe extern "C" {
    fn wordexp(words: *const c_char, result: *mut Words, flags: i32) -> i32;
    fn wordfree(result: *mut Words);
}

thread_local! {
    static WORDS: RefCell<VecDeque<CString>> = const { RefCell::new(VecDeque::new()) };
    // The one that the program has a pointer to.
    static WORD: RefCell<(CString, Ptr<i8>)> = RefCell::default();
}

fn expand_words(words: &CStr, flags: i32) -> i32 {
    // WRDE_NOCMD, WRDE_SHOWERR, and WRDE_UNDEF.
    let flags = flags & (4 | 16 | 32);
    let mut result = Words {
        count: 0,
        words: std::ptr::null_mut(),
        offset: 0,
        others: [0; 8],
    };
    let status = unsafe { wordexp(words.as_ptr(), &mut result, flags) };
    if status == 0 {
        let expanded = (0..result.count).map(|i| unsafe { CStr::from_ptr(*result.words.add(i)) });
        WORDS.set(expanded.map(CStr::to_owned).collect());
        unsafe { wordfree(&mut result) };
    }
    status
}

pub fn c_wordexp(words: Ptr<i8>, flags: i32) -> i32 {
    let words = CString::new(words.to_c_u8_bytes()).expect("no zero is in a C string");
    expand_words(&words, flags)
}

/// # Safety
/// As for wordexp.
pub unsafe fn c_wordexp_unsafe(words: *const c_char, flags: i32) -> i32 {
    expand_words(unsafe { CStr::from_ptr(words) }, flags)
}

/// The next word that c_wordexp found, which is valid until the next call.
pub fn c_next_word() -> Ptr<i8> {
    let Some(word) = WORDS.with_borrow_mut(VecDeque::pop_front) else {
        return Ptr::null();
    };
    let pointer = crate::c_string(word.as_bytes());
    let old = WORD.replace((word, pointer.clone()));
    if !old.1.is_null() {
        old.1.delete();
    }
    pointer
}

pub fn c_next_word_unsafe() -> *const c_char {
    let Some(word) = WORDS.with_borrow_mut(VecDeque::pop_front) else {
        return std::ptr::null();
    };
    WORD.with_borrow_mut(|(current, _)| {
        *current = word;
        current.as_ptr()
    })
}
