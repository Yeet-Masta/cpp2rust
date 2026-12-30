// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

use libcc2rs::*;

fn t4() -> Ptr<Stream> {
    Ptr::null()
}

fn f2(a0: Ptr<i8>, a1: i32) -> Stream {
    a0.with_c_bytes(|__path| Stream::from_file(__path, a1 | Stream::IN))
}

fn f3(a0: &Vec<i8>, a1: i32) -> Stream {
    Stream::from_file(&string_bytes(a0), a1 | Stream::IN)
}

fn f5(a0: &mut Stream, a1: Ptr<i8>, a2: i32) {
    let __path = a1.to_c_u8_bytes();
    a0.open(&__path, a2 | Stream::IN)
}

fn f6(a0: &mut Stream, a1: &Vec<i8>, a2: i32) {
    a0.open(&string_bytes(a1), a2 | Stream::IN)
}

fn f10(a0: Ptr<i8>, a1: i32) -> Stream {
    a0.with_c_bytes(|__path| Stream::from_file(__path, a1 | Stream::OUT))
}

fn f11(a0: &Vec<i8>, a1: i32) -> Stream {
    Stream::from_file(&string_bytes(a0), a1 | Stream::OUT)
}

fn f13(a0: &mut Stream, a1: Ptr<i8>, a2: i32) {
    let __path = a1.to_c_u8_bytes();
    a0.open(&__path, a2 | Stream::OUT)
}

fn f14(a0: &mut Stream, a1: &Vec<i8>, a2: i32) {
    a0.open(&string_bytes(a1), a2 | Stream::OUT)
}

fn f18(a0: Ptr<i8>, a1: i32) -> Stream {
    a0.with_c_bytes(|__path| Stream::from_file(__path, a1))
}

fn f19(a0: &Vec<i8>, a1: i32) -> Stream {
    Stream::from_file(&string_bytes(a0), a1)
}

fn f21(a0: &mut Stream, a1: Ptr<i8>, a2: i32) {
    let __path = a1.to_c_u8_bytes();
    a0.open(&__path, a2)
}

fn f22(a0: &mut Stream, a1: &Vec<i8>, a2: i32) {
    a0.open(&string_bytes(a1), a2)
}

fn f28(a0: Ptr<Stream>) -> Ptr<Stream> {
    a0
}

fn f29(a0: Ptr<Stream>) -> Ptr<Stream> {
    a0
}

fn f30(a0: LvalueRef<Stream>) -> Ptr<Stream> {
    a0.as_pointer()
}

fn f31() -> Ptr<Stream> {
    Ptr::null()
}

fn f32(a0: &Ptr<Stream>) -> Ptr<Stream> {
    a0.clone()
}
