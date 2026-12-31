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

fn f29(a0: *const Stream) -> *mut Stream {
    a0.cast_mut()
}

fn f30(a0: *const Stream) -> *mut Stream {
    a0.cast_mut()
}

fn f31(a0: *const Stream) -> *mut Stream {
    BufferPointer::buffer(&a0.cast_mut())
}

fn f32(a0: *mut Stream, a1: *mut Stream) -> *mut Stream {
    BufferPointer::set_buffer(&a0, a1)
}

fn f33(a0: *mut Stream) -> Stream {
    Stream::over(a0)
}

fn f34(a0: *mut Stream) -> Stream {
    Stream::over(a0)
}

fn f35(a0: *mut Stream) -> Stream {
    Stream::over(a0)
}

fn f36(a0: &mut Stream) -> i32 {
    a0.buffer_peek()
}

fn f37(a0: &mut Stream) -> i32 {
    a0.buffer_next()
}

fn f38(a0: &mut Stream) -> i32 {
    a0.buffer_next();
    a0.buffer_peek()
}

fn f39(a0: &mut Stream) -> i32 {
    a0.buffer_back(None)
}

fn f40(a0: &mut Stream, a1: libc::c_char) -> i32 {
    a0.buffer_back(Some(a1 as u8))
}

fn f41(a0: &mut Stream, a1: libc::c_char) -> i32 {
    if a0.buffer_write(&[a1 as u8]) == 1 {
        a1 as u8 as i32
    } else {
        -1
    }
}

unsafe fn f42(a0: &mut Stream, a1: *const libc::c_char, a2: i64) -> i64 {
    a0.buffer_write(::std::slice::from_raw_parts(a1.cast(), a2 as usize))
}

unsafe fn f43(a0: &mut Stream, a1: *mut libc::c_char, a2: i64) -> i64 {
    let __bytes = a0.buffer_read(a2 as usize);
    ::std::ptr::copy_nonoverlapping(__bytes.as_ptr().cast(), a1, __bytes.len());
    __bytes.len() as i64
}

fn f44(a0: &mut Stream) -> i32 {
    a0.buffer_sync()
}

fn f45(a0: &Stream) -> i64 {
    a0.buffer_available()
}

fn f46(a0: &mut Stream, a1: *mut Stream) -> &mut Stream {
    a0.put_buffer(&a1);
    a0
}

fn f47(a0: &mut Stream, a1: *mut Stream) -> &mut Stream {
    a0.get_buffer(&a1);
    a0
}

fn f50<'a>(a0: &'a mut Stream, a1: &mut Stream) -> &'a mut Stream {
    *a0 = a1.take();
    a0
}

fn f51(a0: &mut Stream, a1: &mut Stream) {
    ::std::mem::swap(a0, a1)
}

fn f52(a0: &mut Stream, a1: &mut Stream) {
    ::std::mem::swap(a0, a1)
}

fn f53<'a>(a0: &'a mut Stream, a1: &mut Stream) -> &'a mut Stream {
    *a0 = a1.take();
    a0
}

fn f54(a0: &mut Stream, a1: &mut Stream) {
    ::std::mem::swap(a0, a1)
}

fn f55(a0: &mut Stream, a1: &mut Stream) {
    ::std::mem::swap(a0, a1)
}

fn f56<'a>(a0: &'a mut Stream, a1: &mut Stream) -> &'a mut Stream {
    *a0 = a1.take();
    a0
}

fn f57(a0: &mut Stream, a1: &mut Stream) {
    ::std::mem::swap(a0, a1)
}

fn f58(a0: &mut Stream, a1: &mut Stream) {
    ::std::mem::swap(a0, a1)
}
