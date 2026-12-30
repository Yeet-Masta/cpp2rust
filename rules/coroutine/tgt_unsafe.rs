// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

use libcc2rs::unsafe_model::*;

fn f1(a0: *mut ::libc::c_void) -> *mut ::libc::c_void {
    <*mut ::libc::c_void as libcc2rs::coroutine::Handle>::from_promise(a0)
}

fn f2(a0: *mut ::libc::c_void) -> *mut ::libc::c_void {
    libcc2rs::coroutine::promise(a0)
}

fn f3(a0: *mut ::libc::c_void) -> bool {
    libcc2rs::coroutine::done(a0)
}

fn f4(a0: *mut ::libc::c_void) {
    libcc2rs::coroutine::resume(a0)
}

fn f5(a0: *mut ::libc::c_void) {
    libcc2rs::coroutine::destroy(a0)
}

fn f6() -> *mut ::libc::c_void {
    <*mut ::libc::c_void as libcc2rs::coroutine::Handle>::noop()
}
