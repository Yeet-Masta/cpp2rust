// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

use libcc2rs::*;

fn f2(a0: &Vec<i8>, a1: i32) -> Stream {
    Stream::from_bytes(string_bytes(a0), a1 | Stream::OUT)
}

fn f4(a0: &Stream) -> Vec<i8> {
    bytes_to_string(a0.contents().to_vec())
}

fn f5(a0: &mut Stream, a1: &Vec<i8>) {
    a0.set_contents(string_bytes(a1))
}

fn f7(a0: &Vec<i8>, a1: i32) -> Stream {
    Stream::from_bytes(string_bytes(a0), a1 | Stream::IN)
}

fn f9(a0: &Stream) -> Vec<i8> {
    bytes_to_string(a0.contents().to_vec())
}

fn f10(a0: &mut Stream, a1: &Vec<i8>) {
    a0.set_contents(string_bytes(a1))
}

fn f12(a0: &Vec<i8>, a1: i32) -> Stream {
    Stream::from_bytes(string_bytes(a0), a1)
}

fn f14(a0: &Stream) -> Vec<i8> {
    bytes_to_string(a0.contents().to_vec())
}

fn f15(a0: &mut Stream, a1: &Vec<i8>) {
    a0.set_contents(string_bytes(a1))
}

fn f16(a0: &mut Vec<i8>, a1: i32) -> Stream {
    Stream::from_bytes(
        string_bytes(&std::mem::replace(a0, vec![0])),
        a1 | Stream::OUT,
    )
}

fn f19(a0: &mut Stream, a1: &mut Vec<i8>) {
    a0.set_contents(string_bytes(&std::mem::replace(a1, vec![0])))
}

fn f17(a0: &mut Vec<i8>, a1: i32) -> Stream {
    Stream::from_bytes(
        string_bytes(&std::mem::replace(a0, vec![0])),
        a1 | Stream::IN,
    )
}

fn f20(a0: &mut Stream, a1: &mut Vec<i8>) {
    a0.set_contents(string_bytes(&std::mem::replace(a1, vec![0])))
}

fn f18(a0: &mut Vec<i8>, a1: i32) -> Stream {
    Stream::from_bytes(string_bytes(&std::mem::replace(a0, vec![0])), a1)
}

fn f21(a0: &mut Stream, a1: &mut Vec<i8>) {
    a0.set_contents(string_bytes(&std::mem::replace(a1, vec![0])))
}

fn f22(a0: Ptr<Stream>) -> Ptr<Stream> {
    a0
}

fn f23(a0: Ptr<Stream>) -> Ptr<Stream> {
    a0
}

fn f24(a0: Ptr<Stream>) -> Ptr<Stream> {
    a0
}

fn f27(a0: &Vec<i8>, a1: i32) -> Stream {
    Stream::from_bytes(string_bytes(a0), a1)
}

fn f28(a0: &Stream) -> Vec<i8> {
    bytes_to_string(a0.contents().to_vec())
}

fn f29(a0: &mut Stream, a1: &Vec<i8>) {
    a0.set_contents(string_bytes(a1))
}
