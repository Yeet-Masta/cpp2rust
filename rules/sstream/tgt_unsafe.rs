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

fn t4() -> Stream {
    Stream::from_bytes(Vec::new(), Stream::IN | Stream::OUT)
}

fn f1() -> Stream {
    Stream::from_bytes(Vec::new(), Stream::OUT)
}

fn f2(a0: &Vec<libc::c_char>, a1: i32) -> Stream {
    Stream::from_bytes(string_bytes(a0), a1 | Stream::OUT)
}

fn f3(a0: &mut Stream) -> Stream {
    a0.take()
}

fn f4(a0: &Stream) -> Vec<libc::c_char> {
    bytes_to_string(a0.contents().to_vec())
}

fn f5(a0: &mut Stream, a1: &Vec<libc::c_char>) {
    a0.set_contents(string_bytes(a1))
}

fn f6() -> Stream {
    Stream::from_bytes(Vec::new(), Stream::IN)
}

fn f7(a0: &Vec<libc::c_char>, a1: i32) -> Stream {
    Stream::from_bytes(string_bytes(a0), a1 | Stream::IN)
}

fn f8(a0: &mut Stream) -> Stream {
    a0.take()
}

fn f9(a0: &Stream) -> Vec<libc::c_char> {
    bytes_to_string(a0.contents().to_vec())
}

fn f10(a0: &mut Stream, a1: &Vec<libc::c_char>) {
    a0.set_contents(string_bytes(a1))
}

fn f11() -> Stream {
    Stream::from_bytes(Vec::new(), Stream::IN | Stream::OUT)
}

fn f12(a0: &Vec<libc::c_char>, a1: i32) -> Stream {
    Stream::from_bytes(string_bytes(a0), a1)
}

fn f13(a0: &mut Stream) -> Stream {
    a0.take()
}

fn f14(a0: &Stream) -> Vec<libc::c_char> {
    bytes_to_string(a0.contents().to_vec())
}

fn f15(a0: &mut Stream, a1: &Vec<libc::c_char>) {
    a0.set_contents(string_bytes(a1))
}

fn f16(a0: &mut Vec<libc::c_char>, a1: i32) -> Stream {
    Stream::from_bytes(
        string_bytes(&std::mem::replace(a0, vec![0])),
        a1 | Stream::OUT,
    )
}

fn f19(a0: &mut Stream, a1: &mut Vec<libc::c_char>) {
    a0.set_contents(string_bytes(&std::mem::replace(a1, vec![0])))
}

fn f17(a0: &mut Vec<libc::c_char>, a1: i32) -> Stream {
    Stream::from_bytes(
        string_bytes(&std::mem::replace(a0, vec![0])),
        a1 | Stream::IN,
    )
}

fn f20(a0: &mut Stream, a1: &mut Vec<libc::c_char>) {
    a0.set_contents(string_bytes(&std::mem::replace(a1, vec![0])))
}

fn f18(a0: &mut Vec<libc::c_char>, a1: i32) -> Stream {
    Stream::from_bytes(string_bytes(&std::mem::replace(a0, vec![0])), a1)
}

fn f21(a0: &mut Stream, a1: &mut Vec<libc::c_char>) {
    a0.set_contents(string_bytes(&std::mem::replace(a1, vec![0])))
}

fn f22(a0: *const Stream) -> *mut Stream {
    a0.cast_mut()
}

fn f23(a0: *const Stream) -> *mut Stream {
    a0.cast_mut()
}

fn f24(a0: *const Stream) -> *mut Stream {
    a0.cast_mut()
}

fn f25() -> Stream {
    Stream::from_bytes(Vec::new(), Stream::IN | Stream::OUT)
}

fn f26(a0: i32) -> Stream {
    Stream::from_bytes(Vec::new(), a0)
}

fn f30(a0: i32) -> Stream {
    Stream::from_bytes(Vec::new(), a0 | Stream::OUT)
}

fn f31(a0: i32) -> Stream {
    Stream::from_bytes(Vec::new(), a0 | Stream::IN)
}

fn f32(a0: i32) -> Stream {
    Stream::from_bytes(Vec::new(), a0)
}

fn f27(a0: &Vec<libc::c_char>, a1: i32) -> Stream {
    Stream::from_bytes(string_bytes(a0), a1)
}

fn f28(a0: &Stream) -> Vec<libc::c_char> {
    bytes_to_string(a0.contents().to_vec())
}

fn f29(a0: &mut Stream, a1: &Vec<libc::c_char>) {
    a0.set_contents(string_bytes(a1))
}

fn f33<'a>(a0: &'a mut Stream, a1: &mut Stream) -> &'a mut Stream {
    *a0 = a1.take();
    a0
}

fn f34(a0: &mut Stream, a1: &mut Stream) {
    ::std::mem::swap(a0, a1)
}

fn f35(a0: &mut Stream, a1: &mut Stream) {
    ::std::mem::swap(a0, a1)
}

fn f36<'a>(a0: &'a mut Stream, a1: &mut Stream) -> &'a mut Stream {
    *a0 = a1.take();
    a0
}

fn f37(a0: &mut Stream, a1: &mut Stream) {
    ::std::mem::swap(a0, a1)
}

fn f38(a0: &mut Stream, a1: &mut Stream) {
    ::std::mem::swap(a0, a1)
}

fn f39<'a>(a0: &'a mut Stream, a1: &mut Stream) -> &'a mut Stream {
    *a0 = a1.take();
    a0
}

fn f40(a0: &mut Stream, a1: &mut Stream) {
    ::std::mem::swap(a0, a1)
}

fn f41(a0: &mut Stream, a1: &mut Stream) {
    ::std::mem::swap(a0, a1)
}

fn f42<'a>(a0: &'a mut Stream, a1: &mut Stream) -> &'a mut Stream {
    *a0 = a1.take();
    a0
}

fn f43(a0: &mut Stream, a1: &mut Stream) {
    ::std::mem::swap(a0, a1)
}

fn f44(a0: &mut Stream, a1: &mut Stream) {
    ::std::mem::swap(a0, a1)
}
