// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

use crate::Ptr;
use std::cell::RefCell;
use std::collections::HashMap;
use std::ffi::{CStr, CString, c_char};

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

unsafe fn with_locale<R>(f: impl FnOnce(&libc::lconv) -> R) -> R {
    // SAFETY: the result is valid until the locale changes.
    f(unsafe { &*libc::localeconv() })
}

fn string_of_locale(index: i32) -> *mut c_char {
    unsafe {
        with_locale(|c| {
            [
                c.decimal_point,
                c.thousands_sep,
                c.grouping,
                c.int_curr_symbol,
                c.currency_symbol,
                c.mon_decimal_point,
                c.mon_thousands_sep,
                c.mon_grouping,
                c.positive_sign,
                c.negative_sign,
            ][index as usize]
        })
    }
}

/// A string of localeconv.
pub fn c_locale_string(index: i32) -> Ptr<i8> {
    get_string(unsafe { CStr::from_ptr(string_of_locale(index)) })
}

pub fn c_locale_string_unsafe(index: i32) -> *mut c_char {
    string_of_locale(index)
}

/// A number of localeconv.
pub fn c_locale_number(index: i32) -> i8 {
    unsafe {
        with_locale(|c| {
            [
                c.int_frac_digits,
                c.frac_digits,
                c.p_cs_precedes,
                c.p_sep_by_space,
                c.n_cs_precedes,
                c.n_sep_by_space,
                c.p_sign_posn,
                c.n_sign_posn,
                c.int_p_cs_precedes,
                c.int_p_sep_by_space,
                c.int_n_cs_precedes,
                c.int_n_sep_by_space,
                c.int_p_sign_posn,
                c.int_n_sign_posn,
            ][index as usize]
        })
    }
}

/// What locale_t points to: the address of the object of C.
pub struct CLocale(usize);

impl crate::ByteRepr for CLocale {
    const IS_OBJECT: bool = true;

    fn byte_size() -> usize {
        size_of::<Self>()
    }
}

type LocalePtr = Ptr<CLocale>;

fn native_of(locale: &LocalePtr) -> libc::locale_t {
    let address = if locale.is_null() || is_global(locale) {
        locale.to_int()
    } else {
        locale.with(|locale| locale.0)
    };
    std::ptr::with_exposed_provenance_mut(address)
}

// LC_GLOBAL_LOCALE.
const GLOBAL_LOCALE: usize = usize::MAX;

fn is_global(locale: &LocalePtr) -> bool {
    locale.to_int() == GLOBAL_LOCALE
}

impl crate::ForeignPointee for CLocale {
    fn copy_foreign(pointer: Ptr<Self>, _extent: crate::ForeignExtent) -> crate::ForeignCopy {
        crate::ForeignCopy::of_address(native_of(&pointer).expose_provenance())
    }
}

fn new_locale(native: libc::locale_t) -> LocalePtr {
    if native.is_null() {
        return Ptr::null();
    }
    Ptr::alloc(CLocale(native.expose_provenance()))
}

/// The base becomes the result, or is freed.
pub fn c_newlocale(mask: i32, name: Ptr<i8>, base: LocalePtr) -> LocalePtr {
    let name = CString::new(name.to_c_u8_bytes()).expect("no zero is in a C string");
    let native = crate::with_foreign_errno(|| unsafe {
        libc::newlocale(mask, name.as_ptr(), native_of(&base))
    });
    if native.is_null() || base.is_null() {
        return new_locale(native);
    }
    base.with_mut(|locale| locale.0 = native.expose_provenance());
    base
}

pub fn c_duplocale(locale: LocalePtr) -> LocalePtr {
    new_locale(crate::with_foreign_errno(|| unsafe {
        libc::duplocale(native_of(&locale))
    }))
}

pub fn c_freelocale(locale: LocalePtr) {
    unsafe { libc::freelocale(native_of(&locale)) };
    locale.delete();
}

thread_local! {
    static CURRENT: RefCell<LocalePtr> = RefCell::new(global_locale());
}

fn global_locale() -> LocalePtr {
    Ptr::from_int(GLOBAL_LOCALE)
}

pub fn c_uselocale(locale: LocalePtr) -> LocalePtr {
    if locale.is_null() {
        return CURRENT.with_borrow(Clone::clone);
    }
    let result = crate::with_foreign_errno(|| unsafe { libc::uselocale(native_of(&locale)) });
    if result.is_null() {
        return Ptr::null();
    }
    CURRENT.replace(locale)
}

/// strfmon and strfmon_l. All the arguments that a format can use are numbers.
///
/// # Safety
///
/// The pointers are valid.
pub unsafe fn c_strfmon_unsafe(
    result: *mut c_char,
    size: usize,
    locale: Option<libc::locale_t>,
    format: *const c_char,
    va: &[crate::VaArg],
) -> isize {
    unsafe extern "C" {
        fn strfmon(result: *mut c_char, size: usize, format: *const c_char, ...) -> isize;
        fn strfmon_l(
            result: *mut c_char,
            size: usize,
            locale: libc::locale_t,
            format: *const c_char,
            ...
        ) -> isize;
    }
    assert!(va.len() <= 8, "strfmon has more than 8 numbers");
    let n: [f64; 8] = std::array::from_fn(|i| va.get(i).map_or(0.0, <f64 as crate::VaArgGet>::get));
    let [a, b, c, d, e, f, g, h] = n;
    crate::with_foreign_errno(|| unsafe {
        match locale {
            None => strfmon(result, size, format, a, b, c, d, e, f, g, h),
            Some(locale) => strfmon_l(result, size, locale, format, a, b, c, d, e, f, g, h),
        }
    })
}

pub fn c_strfmon(
    result: Ptr<i8>,
    size: usize,
    locale: Option<LocalePtr>,
    format: Ptr<i8>,
    va: &[crate::VaArg],
) -> isize {
    let format = CString::new(format.to_c_u8_bytes()).expect("no zero is in a C string");
    let locale = locale.as_ref().map(native_of);
    let mut bytes = vec![0_u8; size];
    let to = bytes.as_mut_ptr().cast();
    let written = unsafe { c_strfmon_unsafe(to, size, locale, format.as_ptr(), va) };
    if written >= 0 {
        for (i, byte) in bytes[..=written as usize].iter().enumerate() {
            result.offset(i).write(*byte as i8);
        }
    }
    written
}
