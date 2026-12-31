// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

use crate::{
    ByteRepr, CopyConstructible, DefaultConstructible, MoveConstructible, Ptr, Record, Swappable,
    TriviallyCopyable, TriviallyDefaultConstructible, ZeroInitialization,
};
use crate::{FnPtr, c_free};
use std::cell::RefCell;
use std::ffi::{CStr, CString, c_char};
use std::mem::{offset_of, size_of};

#[derive(
    Clone,
    Record,
    ByteRepr,
    ZeroInitialization,
    DefaultConstructible,
    TriviallyDefaultConstructible,
    CopyConstructible,
    MoveConstructible,
    Swappable,
    TriviallyCopyable,
)]
#[byte_size(size_of::<::libc::glob_t>())]
pub struct Glob {
    #[offset(offset_of!(::libc::glob_t, gl_pathc))]
    pub gl_pathc: usize,
    #[offset(offset_of!(::libc::glob_t, gl_pathv))]
    pub gl_pathv: Ptr<Ptr<i8>>,
    #[offset(offset_of!(::libc::glob_t, gl_offs))]
    pub gl_offs: usize,
}

impl ByteRepr for ::libc::glob_t {}

crate::constructor::impl_trivial_copy_move!(::libc::glob_t,);

crate::constructor::impl_default_by_zeroed!(::libc::glob_t,);

type OnError = FnPtr<fn(Ptr<i8>, i32) -> i32>;

thread_local! {
    static ON_ERROR: RefCell<OnError> = RefCell::new(FnPtr::null());
}

extern "C" fn on_error(path: *const c_char, error: i32) -> i32 {
    let handler = ON_ERROR.with(|handler| handler.borrow().clone());
    let path = Ptr::alloc_c_str(unsafe { CStr::from_ptr(path) }.to_bytes());
    let result = handler.call(path.clone(), error);
    path.delete();
    result
}

pub fn c_glob(pattern: Ptr<i8>, flags: i32, handler: OnError, result: Ptr<Glob>) -> i32 {
    let pattern = CString::new(pattern.to_c_u8_bytes()).expect("no zero is in a C string");
    let callback = (!handler.is_null()).then_some(on_error as extern "C" fn(_, _) -> _);
    let outer = ON_ERROR.with(|current| current.replace(handler));
    let mut found: libc::glob_t = unsafe { std::mem::zeroed() };
    let status = unsafe {
        libc::glob(
            pattern.as_ptr(),
            flags & !(libc::GLOB_APPEND | libc::GLOB_DOOFFS),
            callback,
            &mut found,
        )
    };
    ON_ERROR.with(|current| current.replace(outer));

    let appends = flags & libc::GLOB_APPEND != 0;
    let reserved = if flags & libc::GLOB_DOOFFS != 0 {
        result.with(|glob| glob.gl_offs)
    } else {
        0
    };
    let mut paths = vec![Ptr::null(); reserved];
    if appends {
        let old = result.read();
        paths.extend((0..old.gl_pathc).map(|i| old.gl_pathv.offset(reserved + i).read()));
        if !old.gl_pathv.is_null() {
            c_free(old.gl_pathv.to_any());
        }
    }
    for i in 0..found.gl_pathc {
        let path = unsafe { CStr::from_ptr(*found.gl_pathv.add(i)) };
        paths.push(Ptr::alloc_c_str(path.to_bytes()));
    }
    unsafe { libc::globfree(&mut found) };
    let count = paths.len() - reserved;
    paths.push(Ptr::null());
    result.with_mut(|glob| {
        glob.gl_pathc = count;
        glob.gl_pathv = Ptr::alloc_array(paths.into_boxed_slice());
        glob.gl_offs = reserved;
    });
    status
}

pub fn c_globfree(glob: Ptr<Glob>) {
    let paths = glob.with_mut(|glob| {
        glob.gl_pathc = 0;
        std::mem::replace(&mut glob.gl_pathv, Ptr::null())
    });
    if paths.is_null() {
        return;
    }
    for i in 0..paths.len() {
        let path = paths.offset(i).read();
        if !path.is_null() {
            path.delete();
        }
    }
    paths.delete();
}
