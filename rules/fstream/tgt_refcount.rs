// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

use libcc2rs::*;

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

fn f30(a0: Ptr<Stream>) -> Ptr<Stream> {
    a0
}

fn f31(a0: Ptr<Stream>) -> Ptr<Stream> {
    BufferPointer::buffer(&a0)
}

fn f32(a0: Ptr<Stream>, a1: Ptr<Stream>) -> Ptr<Stream> {
    BufferPointer::set_buffer(&a0, a1)
}

fn f33(a0: Ptr<Stream>) -> Stream {
    Stream::over(a0)
}

fn f34(a0: Ptr<Stream>) -> Stream {
    Stream::over(a0)
}

fn f35(a0: Ptr<Stream>) -> Stream {
    Stream::over(a0)
}

fn f40(a0: &mut Stream, a1: i8) -> i32 {
    a0.buffer_back(Some(a1 as u8))
}

fn f41(a0: &mut Stream, a1: i8) -> i32 {
    if a0.buffer_write(&[a1 as u8]) == 1 {
        a1 as u8 as i32
    } else {
        -1
    }
}

fn f42(a0: &mut Stream, a1: Ptr<i8>, a2: i64) -> i64 {
    a1.with_slice(a2 as usize, |__chars| {
        let __bytes: Vec<u8> = __chars.iter().map(|&__c| __c as u8).collect();
        a0.buffer_write(&__bytes)
    })
}

fn f43(a0: &mut Stream, a1: Ptr<i8>, a2: i64) -> i64 {
    let __bytes = a0.buffer_read(a2 as usize);
    a1.with_slice_mut(__bytes.len(), |__chars| {
        for (__c, __byte) in __chars.iter_mut().zip(&__bytes) {
            *__c = *__byte as i8;
        }
    });
    __bytes.len() as i64
}

fn f46(a0: &mut Stream, a1: Ptr<Stream>) -> &mut Stream {
    a0.put_buffer(&a1);
    a0
}

fn f47(a0: &mut Stream, a1: Ptr<Stream>) -> &mut Stream {
    a0.get_buffer(&a1);
    a0
}
