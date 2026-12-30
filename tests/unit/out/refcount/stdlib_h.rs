extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
pub fn test_getenv_0() {
    assert!(
        (({
            use ::std::os::unix::ffi::OsStrExt;
            match (Ptr::<i8>::from_string_literal(b"CPP2RUST_DEFINITELY_MISSING_VAR"))
                .with_c_bytes(|__name| ::std::env::var_os(::std::ffi::OsStr::from_bytes(__name)))
            {
                Some(__val) => Ptr::<i8>::alloc_c_str(__val.as_bytes()),
                None => Ptr::null(),
            }
        })
        .is_null())
    );
}
pub fn test_realpath_1() {
    let buf: Value<Box<[i8]>> =
        Rc::new(RefCell::new((0..4096).map(|_| 0_i8).collect::<Box<[i8]>>()));
    assert!(
        (!(({
            let mut __tmp_0 = { buf.decay() };
            match (Ptr::<i8>::from_string_literal(b"/"))
                .with_c_os_str(|__path| ::std::fs::canonicalize(__path))
            {
                Ok(__p) => {
                    let mut __bytes = __p.into_os_string().into_encoded_bytes();
                    __bytes.push(0);
                    if (__tmp_0).is_null() {
                        Ptr::alloc_array(CChar::from_byte_vec(__bytes).into_boxed_slice())
                    } else {
                        (__tmp_0).write_c_bytes(&__bytes);
                        ((__tmp_0).clone())
                    }
                }
                Err(__e) => {
                    libcc2rs::cpp2rust_errno().write(__e.raw_os_error().unwrap_or(::libc::EIO));
                    Ptr::null()
                }
            }
        })
        .is_null()))
    );
    assert!(
        ({
            let mut __it1 = (buf.decay()).to_c_string_iterator();
            let mut __it2 = (Ptr::<i8>::from_string_literal(b"/")).to_c_string_iterator();
            loop {
                let __c1 = __it1.next();
                let __c2 = __it2.next();
                if __c1 != __c2 {
                    break (__c1.unwrap_or(0) as u8 as i32) - (__c2.unwrap_or(0) as u8 as i32);
                }
                if __c1.is_none() {
                    break 0;
                }
            }
        } == 0)
    );
    let mut p: Ptr<i8> = match (Ptr::<i8>::from_string_literal(b"/"))
        .with_c_os_str(|__path| ::std::fs::canonicalize(__path))
    {
        Ok(__p) => {
            let mut __bytes = __p.into_os_string().into_encoded_bytes();
            __bytes.push(0);
            if (Ptr::<i8>::null()).is_null() {
                Ptr::alloc_array(CChar::from_byte_vec(__bytes).into_boxed_slice())
            } else {
                (Ptr::<i8>::null()).write_c_bytes(&__bytes);
                (Ptr::<i8>::null())
            }
        }
        Err(__e) => {
            libcc2rs::cpp2rust_errno().write(__e.raw_os_error().unwrap_or(::libc::EIO));
            Ptr::null()
        }
    };
    assert!((!((p).is_null())));
    assert!(
        ({
            let mut __it1 = (p).to_c_string_iterator();
            let mut __it2 = (Ptr::<i8>::from_string_literal(b"/")).to_c_string_iterator();
            loop {
                let __c1 = __it1.next();
                let __c2 = __it2.next();
                if __c1 != __c2 {
                    break (__c1.unwrap_or(0) as u8 as i32) - (__c2.unwrap_or(0) as u8 as i32);
                }
                if __c1.is_none() {
                    break 0;
                }
            }
        } == 0)
    );
    libcc2rs::c_free(((p).to_any()));
    libcc2rs::cpp2rust_errno().write(0);
    assert!(
        (({
            let mut __tmp_1 = { buf.decay() };
            match (Ptr::<i8>::from_string_literal(b"/cpp2rust_definitely_missing"))
                .with_c_os_str(|__path| ::std::fs::canonicalize(__path))
            {
                Ok(__p) => {
                    let mut __bytes = __p.into_os_string().into_encoded_bytes();
                    __bytes.push(0);
                    if (__tmp_1).is_null() {
                        Ptr::alloc_array(CChar::from_byte_vec(__bytes).into_boxed_slice())
                    } else {
                        (__tmp_1).write_c_bytes(&__bytes);
                        ((__tmp_1).clone())
                    }
                }
                Err(__e) => {
                    libcc2rs::cpp2rust_errno().write(__e.raw_os_error().unwrap_or(::libc::EIO));
                    Ptr::null()
                }
            }
        })
        .is_null())
    );
    assert!(((libcc2rs::cpp2rust_errno().read()) == libc::ENOENT));
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    ({ test_getenv_0() });
    ({ test_realpath_1() });
    return 0;
}
pub fn __cpp2rust_init_globals() {}
