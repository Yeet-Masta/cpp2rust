// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

use libcc2rs::unsafe_model::*;

fn t1() -> Stream {
    Stream::closed()
}

fn t2() -> Stream {
    Stream::closed()
}

fn t3() -> Stream {
    Stream::closed()
}

fn t4() -> *mut Stream {
    ::std::ptr::null_mut()
}

fn t5() -> Stream {
    Stream::closed()
}

fn t6() -> Stream {
    Stream::closed()
}

fn f1() -> Stream {
    Stream::closed()
}

unsafe fn f2(a0: *const libc::c_char, a1: i32) -> Stream {
    Stream::from_file(::std::ffi::CStr::from_ptr(a0).to_bytes(), a1 | Stream::IN)
}

fn f3(a0: &Vec<libc::c_char>, a1: i32) -> Stream {
    Stream::from_file(&string_bytes(a0), a1 | Stream::IN)
}

fn f4(a0: &mut Stream) -> Stream {
    a0.take()
}

unsafe fn f5(a0: &mut Stream, a1: *const libc::c_char, a2: i32) {
    a0.open(::std::ffi::CStr::from_ptr(a1).to_bytes(), a2 | Stream::IN)
}

fn f6(a0: &mut Stream, a1: &Vec<libc::c_char>, a2: i32) {
    a0.open(&string_bytes(a1), a2 | Stream::IN)
}

fn f7(a0: &mut Stream) {
    a0.close()
}

fn f8(a0: &Stream) -> bool {
    a0.is_open()
}

fn f9() -> Stream {
    Stream::closed()
}

unsafe fn f10(a0: *const libc::c_char, a1: i32) -> Stream {
    Stream::from_file(::std::ffi::CStr::from_ptr(a0).to_bytes(), a1 | Stream::OUT)
}

fn f11(a0: &Vec<libc::c_char>, a1: i32) -> Stream {
    Stream::from_file(&string_bytes(a0), a1 | Stream::OUT)
}

fn f12(a0: &mut Stream) -> Stream {
    a0.take()
}

unsafe fn f13(a0: &mut Stream, a1: *const libc::c_char, a2: i32) {
    a0.open(::std::ffi::CStr::from_ptr(a1).to_bytes(), a2 | Stream::OUT)
}

fn f14(a0: &mut Stream, a1: &Vec<libc::c_char>, a2: i32) {
    a0.open(&string_bytes(a1), a2 | Stream::OUT)
}

fn f15(a0: &mut Stream) {
    a0.close()
}

fn f16(a0: &Stream) -> bool {
    a0.is_open()
}

fn f17() -> Stream {
    Stream::closed()
}

unsafe fn f18(a0: *const libc::c_char, a1: i32) -> Stream {
    Stream::from_file(::std::ffi::CStr::from_ptr(a0).to_bytes(), a1)
}

fn f19(a0: &Vec<libc::c_char>, a1: i32) -> Stream {
    Stream::from_file(&string_bytes(a0), a1)
}

fn f20(a0: &mut Stream) -> Stream {
    a0.take()
}

unsafe fn f21(a0: &mut Stream, a1: *const libc::c_char, a2: i32) {
    a0.open(::std::ffi::CStr::from_ptr(a1).to_bytes(), a2)
}

fn f22(a0: &mut Stream, a1: &Vec<libc::c_char>, a2: i32) {
    a0.open(&string_bytes(a1), a2)
}

fn f23(a0: &mut Stream) {
    a0.close()
}

fn f24(a0: &Stream) -> bool {
    a0.is_open()
}

fn f25(a0: &Stream) -> bool {
    a0.is_open()
}

fn f26(a0: &Stream) -> bool {
    a0.is_open()
}

fn f27(a0: &Stream) -> bool {
    a0.is_open()
}

fn f28(a0: *const Stream) -> *mut Stream {
    a0.cast_mut()
}

fn f29(a0: *mut Stream) -> *mut Stream {
    a0
}

fn f30(a0: LvalueRef<Stream>) -> *mut Stream {
    a0.as_ptr()
}

fn f31() -> *mut Stream {
    ::std::ptr::null_mut()
}

fn f32(a0: &*mut Stream) -> *mut Stream {
    *a0
}
