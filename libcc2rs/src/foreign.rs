// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// The functions of C that have no translation rule, but whose arguments and
// result have the same representation in Rust.

use std::ffi::{CString, c_char};

use crate::{CChar, Ptr, cpp2rust_errno, cpp2rust_errno_unsafe};

// The function, which has the ABI of Rust like those of the program.
#[macro_export]
macro_rules! foreign_function_unsafe {
    ($name:ident($($arg:ident: $type:ty),* $(,)?) -> $result:ty) => {{
        unsafe fn $name($($arg: $type),*) -> $result {
            unsafe extern "C" {
                fn $name($($arg: $type),*) -> $result;
            }
            unsafe { $name($($arg),*) }
        }
        $name
    }};
}

#[macro_export]
macro_rules! foreign_function {
    ($name:ident($($arg:ident: $type:ty),* $(,)?) -> $result:ty) => {{
        #[allow(clippy::unused_unit)]
        fn $name($($arg: $type),*) -> $result {
            unsafe extern "C" {
                fn $name($($arg: <$type as $crate::ForeignArg>::Type),*) -> $result;
            }
            $(let $arg = $crate::ForeignArg::hold_foreign($arg);)*
            $crate::with_foreign_errno(|| unsafe {
                $name($(<$type as $crate::ForeignArg>::get_foreign(&$arg)),*)
            })
        }
        $name
    }};
}

// An argument in the refcount model.
pub trait ForeignArg {
    type Type;
    type Held;

    fn hold_foreign(self) -> Self::Held;
    fn get_foreign(held: &Self::Held) -> Self::Type;
}

macro_rules! scalar_args {
    ($($type:ty)*) => {$(
        impl ForeignArg for $type {
            type Type = $type;
            type Held = $type;

            fn hold_foreign(self) -> $type {
                self
            }

            fn get_foreign(held: &$type) -> $type {
                *held
            }
        }
    )*};
}
scalar_args!(bool i8 u8 i16 u16 i32 u32 i64 u64 isize usize f32 f64);

impl<T: CChar> ForeignArg for Ptr<T> {
    type Type = *const c_char;
    type Held = Option<CString>;

    fn hold_foreign(self) -> Option<CString> {
        (!self.is_null())
            .then(|| CString::new(self.to_c_u8_bytes()).expect("no zero is in a C string"))
    }

    fn get_foreign(held: &Option<CString>) -> *const c_char {
        held.as_ref()
            .map_or(std::ptr::null(), |string| string.as_ptr())
    }
}

// The refcount model has an errno of its own.
pub fn with_foreign_errno<R>(call: impl FnOnce() -> R) -> R {
    let errno = unsafe { cpp2rust_errno_unsafe() };
    unsafe { errno.write(0) };
    let result = call();
    let error = unsafe { errno.read() };
    if error != 0 {
        cpp2rust_errno().write(error);
    }
    result
}
