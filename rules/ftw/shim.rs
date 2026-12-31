// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

use crate::{
    ByteRepr, CopyConstructible, DefaultConstructible, FnPtr, MoveConstructible, Ptr, Record, Stat,
    Swappable, TriviallyCopyable, TriviallyDefaultConstructible, ZeroInitialization,
    with_foreign_errno,
};
use libc::{c_char, stat};
use std::cell::RefCell;
use std::ffi::{CStr, CString};
use std::rc::Rc;

/// `struct FTW`.
#[repr(C)]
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
#[byte_size(8)]
pub struct Ftw {
    #[offset(0)]
    pub base: i32,
    #[offset(4)]
    pub level: i32,
}

type VisitFile = FnPtr<fn(Ptr<i8>, Ptr<Stat>, i32) -> i32>;
type VisitPosition = FnPtr<fn(Ptr<i8>, Ptr<Stat>, i32, Ptr<Ftw>) -> i32>;
type Visit = Rc<dyn Fn(*const c_char, *const stat, i32, *mut Ftw) -> i32>;

// The functions of C have no argument for the visitor.
thread_local! {
    static VISITORS: RefCell<Vec<Visit>> = const { RefCell::new(Vec::new()) };
}

struct Visitor;

impl Visitor {
    fn new(visit: Visit) -> Self {
        VISITORS.with_borrow_mut(|visitors| visitors.push(visit));
        Visitor
    }
}

impl Drop for Visitor {
    fn drop(&mut self) {
        VISITORS.with_borrow_mut(Vec::pop);
    }
}

unsafe extern "C" fn visit(
    path: *const c_char,
    status: *const stat,
    kind: i32,
    position: *mut Ftw,
) -> i32 {
    let visitor = VISITORS.with_borrow(|visitors| visitors.last().cloned());
    visitor.expect("a visitor is set")(path, status, kind, position)
}

unsafe extern "C" fn visit_file(path: *const c_char, status: *const stat, kind: i32) -> i32 {
    unsafe { visit(path, status, kind, std::ptr::null_mut()) }
}

unsafe extern "C" {
    fn ftw(
        path: *const c_char,
        visit: unsafe extern "C" fn(*const c_char, *const stat, i32) -> i32,
        descriptors: i32,
    ) -> i32;
    fn nftw(
        path: *const c_char,
        visit: unsafe extern "C" fn(*const c_char, *const stat, i32, *mut Ftw) -> i32,
        descriptors: i32,
        flags: i32,
    ) -> i32;
}

// Without flags it is ftw, and nftw otherwise.
fn walk(path: &CStr, descriptors: i32, flags: Option<i32>, visitor: Visit) -> i32 {
    let _visitor = Visitor::new(visitor);
    with_foreign_errno(|| unsafe {
        match flags {
            Some(flags) => nftw(path.as_ptr(), visit, descriptors, flags),
            None => ftw(path.as_ptr(), visit_file, descriptors),
        }
    })
}

fn c_path(path: Ptr<i8>) -> CString {
    CString::new(path.to_c_u8_bytes()).expect("no zero is in a C string")
}

// Calls the function with copies of the path and of the status.
fn with_file(
    path: *const c_char,
    status: *const stat,
    call: impl FnOnce(Ptr<i8>, Ptr<Stat>) -> i32,
) -> i32 {
    let path = Ptr::alloc_c_str(unsafe { CStr::from_ptr(path) }.to_bytes());
    let status = Ptr::alloc(Stat::from_libc(unsafe { &*status }));
    let result = call(path.clone(), status.clone());
    path.delete();
    status.delete();
    result
}

pub fn c_ftw(path: Ptr<i8>, function: VisitFile, descriptors: i32) -> i32 {
    let visitor = move |path: *const c_char, status: *const stat, kind: i32, _: *mut Ftw| {
        with_file(path, status, |path, status| {
            function.call(path, status, kind)
        })
    };
    walk(&c_path(path), descriptors, None, Rc::new(visitor))
}

pub fn c_nftw(path: Ptr<i8>, function: VisitPosition, descriptors: i32, flags: i32) -> i32 {
    let visitor = move |path: *const c_char, status: *const stat, kind: i32, at: *mut Ftw| {
        let position = Ptr::alloc(unsafe { (*at).clone() });
        let result = with_file(path, status, |path, status| {
            function.call(path, status, kind, position.clone())
        });
        position.delete();
        result
    };
    walk(&c_path(path), descriptors, Some(flags), Rc::new(visitor))
}

pub mod unsafe_ftw {
    use super::{Ftw, Rc, walk};
    use libc::{c_char, stat};
    use std::ffi::CStr;

    type VisitPosition = Option<unsafe fn(*const c_char, *const stat, i32, *mut Ftw) -> i32>;

    /// # Safety
    /// Same contract as C's `ftw`.
    pub unsafe fn ftw(
        path: *const c_char,
        function: Option<unsafe fn(*const c_char, *const stat, i32) -> i32>,
        descriptors: i32,
    ) -> i32 {
        let function = function.expect("ub: ftw needs a function");
        let visitor = move |path, status, kind, _| unsafe { function(path, status, kind) };
        walk(
            unsafe { CStr::from_ptr(path) },
            descriptors,
            None,
            Rc::new(visitor),
        )
    }

    /// # Safety
    /// Same contract as C's `nftw`.
    pub unsafe fn nftw(
        path: *const c_char,
        function: VisitPosition,
        descriptors: i32,
        flags: i32,
    ) -> i32 {
        let function = function.expect("ub: nftw needs a function");
        let visitor = move |path, status, kind, at| unsafe { function(path, status, kind, at) };
        walk(
            unsafe { CStr::from_ptr(path) },
            descriptors,
            Some(flags),
            Rc::new(visitor),
        )
    }
}
