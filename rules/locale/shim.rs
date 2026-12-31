// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

use crate::Ptr;
use std::cell::RefCell;
use std::collections::HashMap;
use std::ffi::{CStr, CString};

thread_local! {
    // The strings that the functions below returned.
    static NAMES: RefCell<HashMap<CString, Ptr<i8>>> = RefCell::default();
}

/// Sets the locale of the C library, on which the conversions between
/// multibyte and wide characters depend. The other functions of the runtime
/// behave as in the locale "C".
pub fn c_setlocale(category: i32, locale: Ptr<i8>) -> Ptr<i8> {
    let locale = (!locale.is_null()).then(|| CString::new(locale.to_c_u8_bytes()).unwrap());
    let locale = locale.as_ref().map_or(std::ptr::null(), |l| l.as_ptr());
    // SAFETY: locale is null or a C string, and so is the result.
    let name = unsafe {
        let name = libc::setlocale(category, locale);
        if name.is_null() {
            return Ptr::null();
        }
        CStr::from_ptr(name)
    };
    get_string(name)
}

/// The text of an item of the locale of the C library.
pub fn c_nl_langinfo(item: i32) -> Ptr<i8> {
    // SAFETY: the result is a C string, even for an unknown item.
    get_string(unsafe { CStr::from_ptr(libc::nl_langinfo(item)) })
}

fn get_string(text: &CStr) -> Ptr<i8> {
    NAMES.with_borrow_mut(|names| {
        let string = || crate::c_string(text.to_bytes());
        names.entry(text.to_owned()).or_insert_with(string).clone()
    })
}
