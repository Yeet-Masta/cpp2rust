// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

use crate::thread::runtime_static;
use crate::{AsPointer, In6Addr, Ptr, Value};
use std::ffi::{CStr, c_char};

unsafe extern "C" {
    static mut daylight: i32;
    static mut timezone: i64;
    static mut tzname: [*mut c_char; 2];
    static mut signgam: i32;
}

static IN6ADDR_ANY: libc::in6_addr = libc::in6_addr { s6_addr: [0; 16] };

static IN6ADDR_LOOPBACK: libc::in6_addr = libc::in6_addr {
    s6_addr: [0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1],
};

pub fn in6addr_any_unsafe() -> *const libc::in6_addr {
    &raw const IN6ADDR_ANY
}

pub fn in6addr_loopback_unsafe() -> *const libc::in6_addr {
    &raw const IN6ADDR_LOOPBACK
}

pub fn daylight_unsafe() -> *mut i32 {
    &raw mut daylight
}

pub fn timezone_unsafe() -> *mut i64 {
    &raw mut timezone
}

pub fn tzname_unsafe() -> *mut [*mut c_char; 2] {
    &raw mut tzname
}

pub fn signgam_unsafe() -> *mut i32 {
    &raw mut signgam
}

// In the refcount model the program reads copies, which are made again at each
// use, as the functions of C change the variables.
runtime_static! {
    static DAYLIGHT: Value<i32> = Value::default();
    static TIMEZONE: Value<i64> = Value::default();
    static TZNAME: Value<Box<[Ptr<i8>]>> = Value::new(std::cell::RefCell::new(
        vec![Ptr::null(); 2].into_boxed_slice(),
    ));
    static SIGNGAM: Value<i32> = Value::default();
}

// The same pointer as before if the string hasn't changed.
fn update_string(copy: &mut Ptr<i8>, string: *const c_char) {
    if string.is_null() {
        *copy = Ptr::null();
        return;
    }
    // SAFETY: a variable of the C library is a string.
    let bytes = unsafe { CStr::from_ptr(string) }.to_bytes();
    if copy.is_null() || copy.to_c_u8_bytes() != bytes {
        *copy = Ptr::alloc_c_str(bytes);
    }
}

pub fn c_daylight() -> Ptr<i32> {
    DAYLIGHT.with(|value| {
        *value.borrow_mut() = unsafe { daylight };
        value.as_pointer()
    })
}

pub fn c_timezone() -> Ptr<i64> {
    TIMEZONE.with(|value| {
        *value.borrow_mut() = unsafe { timezone };
        value.as_pointer()
    })
}

pub fn c_tzname() -> Ptr<Box<[Ptr<i8>]>> {
    TZNAME.with(|value| {
        let names = unsafe { tzname };
        for (copy, name) in value.borrow_mut().iter_mut().zip(names) {
            update_string(copy, name);
        }
        value.as_pointer()
    })
}

pub fn c_signgam() -> Ptr<i32> {
    SIGNGAM.with(|value| {
        *value.borrow_mut() = unsafe { signgam };
        value.as_pointer()
    })
}

pub fn c_in6addr(is_loopback: bool) -> Ptr<In6Addr> {
    runtime_static! {
        static ANY: Value<In6Addr> = {
            let address = In6Addr {
                s6_addr: Box::new(IN6ADDR_ANY.s6_addr),
            };
            Value::new(std::cell::RefCell::new(address))
        };
        static LOOPBACK: Value<In6Addr> = {
            let address = In6Addr {
                s6_addr: Box::new(IN6ADDR_LOOPBACK.s6_addr),
            };
            Value::new(std::cell::RefCell::new(address))
        };
    }
    if is_loopback {
        LOOPBACK.with(AsPointer::as_pointer)
    } else {
        ANY.with(AsPointer::as_pointer)
    }
}

#[cfg(target_os = "linux")]
mod glibc {
    use super::*;

    unsafe extern "C" {
        static mut program_invocation_name: *mut c_char;
        static mut program_invocation_short_name: *mut c_char;
        static mut __libc_single_threaded: c_char;
    }

    pub fn program_name_unsafe() -> *mut *mut c_char {
        &raw mut program_invocation_name
    }

    pub fn program_short_name_unsafe() -> *mut *mut c_char {
        &raw mut program_invocation_short_name
    }

    pub fn single_threaded_unsafe() -> *mut c_char {
        &raw mut __libc_single_threaded
    }

    // The program may set these.
    pub fn c_program_name(is_short: bool) -> Ptr<Ptr<i8>> {
        fn copy(name: *const c_char) -> Value<Ptr<i8>> {
            let mut copy = Ptr::null();
            update_string(&mut copy, name);
            Value::new(std::cell::RefCell::new(copy))
        }
        runtime_static! {
            static NAME: Value<Ptr<i8>> = copy(unsafe { program_invocation_name });
            static SHORT_NAME: Value<Ptr<i8>> =
                copy(unsafe { program_invocation_short_name });
        }
        if is_short {
            SHORT_NAME.with(AsPointer::as_pointer)
        } else {
            NAME.with(AsPointer::as_pointer)
        }
    }

    pub fn c_single_threaded() -> Ptr<i8> {
        runtime_static! {
            static VALUE: Value<i8> = Value::default();
        }
        VALUE.with(|value| {
            *value.borrow_mut() = unsafe { __libc_single_threaded };
            value.as_pointer()
        })
    }
}
#[cfg(target_os = "linux")]
pub use glibc::*;
