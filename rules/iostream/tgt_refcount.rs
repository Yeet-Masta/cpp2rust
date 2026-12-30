// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

use libcc2rs::*;

fn t2() -> Ptr<Stream> {
    Ptr::null()
}

fn t3() -> Ptr<Stream> {
    Ptr::null()
}

fn t5() -> Ptr<Stream> {
    Ptr::null()
}

fn t6() -> Ptr<Stream> {
    Ptr::null()
}

fn t8() -> Ptr<Stream> {
    Ptr::null()
}

fn t9() -> Ptr<Stream> {
    Ptr::null()
}

fn t11() -> Ptr<Stream> {
    Ptr::null()
}

fn t12() -> Ptr<Stream> {
    Ptr::null()
}

fn t14() -> Ptr<Stream> {
    Ptr::null()
}

fn t15() -> Ptr<Stream> {
    Ptr::null()
}

fn f1() -> Ptr<Stream> {
    libcc2rs::cout()
}

fn f2() -> Ptr<Stream> {
    libcc2rs::cerr()
}

fn f3() -> Ptr<Stream> {
    libcc2rs::clog()
}

fn f4() -> Ptr<Stream> {
    libcc2rs::cin()
}

fn f17(a0: &mut Stream, a1: i8) -> &mut Stream {
    a0.put(a1);
    a0
}

fn f20(a0: &mut Stream, a1: Ptr<i8>) -> &mut Stream {
    let __bytes = a1.to_c_u8_bytes();
    a0.put_str(&__bytes);
    a0
}

fn f21(a0: &mut Stream, a1: Ptr<i8>) -> &mut Stream {
    let __bytes = a1.to_c_u8_bytes();
    a0.put_str(&__bytes);
    a0
}

fn f22(a0: &mut Stream, a1: Ptr<u8>) -> &mut Stream {
    let __bytes = a1.to_c_u8_bytes();
    a0.put_str(&__bytes);
    a0
}

fn f23(a0: &mut Stream, a1: AnyPtr) -> &mut Stream {
    a0.put_address(a1.to_int());
    a0
}

fn f24<'a>(a0: &'a mut Stream, a1: &Vec<i8>) -> &'a mut Stream {
    a0.put_str(&string_bytes(a1));
    a0
}

fn f90<'a>(a0: &'a mut Stream, a1: &mut i8) -> &'a mut Stream {
    a0.extract(a1);
    a0
}

fn f93<'a>(a0: &'a mut Stream, a1: &mut Vec<i8>) -> &'a mut Stream {
    a0.extract_string(a1);
    a0
}

fn f94<'a>(a0: &'a mut Stream, a1: &mut Vec<i8>) -> &'a mut Stream {
    a0.get_line(a1, b'\n');
    a0
}

fn f95<'a>(a0: &'a mut Stream, a1: &mut Vec<i8>, a2: i8) -> &'a mut Stream {
    a0.get_line(a1, a2 as u8);
    a0
}

fn f96(a0: &mut Stream, a1: i8) -> &mut Stream {
    a0.write_bytes(&[a1 as u8]);
    a0
}

fn f97(a0: &mut Stream, a1: Ptr<i8>, a2: i64) -> &mut Stream {
    let __bytes: Vec<u8> = (0..a2 as usize)
        .map(|__i| a1.offset(__i).read() as u8)
        .collect();
    a0.write_bytes(&__bytes);
    a0
}

fn f100<'a>(a0: &'a mut Stream, a1: &mut i8) -> &'a mut Stream {
    a0.get_char(a1);
    a0
}

fn f103(a0: &mut Stream, a1: i8) -> &mut Stream {
    a0.putback(a1 as u8);
    a0
}

fn f105(a0: &mut Stream, a1: Ptr<i8>, a2: i64) -> &mut Stream {
    let __line = a0.bounded_line(a2, b'\n', true);
    for __i in 0..__line.len() {
        a1.offset(__i).write(__line[__i] as i8);
    }
    a1.offset(__line.len()).write(0);
    a0
}

fn f106(a0: &mut Stream, a1: Ptr<i8>, a2: i64, a3: i8) -> &mut Stream {
    let __line = a0.bounded_line(a2, a3 as u8, true);
    for __i in 0..__line.len() {
        a1.offset(__i).write(__line[__i] as i8);
    }
    a1.offset(__line.len()).write(0);
    a0
}

fn f107(a0: &mut Stream, a1: Ptr<i8>, a2: i64) -> &mut Stream {
    let __line = a0.bounded_line(a2, b'\n', false);
    for __i in 0..__line.len() {
        a1.offset(__i).write(__line[__i] as i8);
    }
    a1.offset(__line.len()).write(0);
    a0
}

fn f108(a0: &mut Stream, a1: Ptr<i8>, a2: i64, a3: i8) -> &mut Stream {
    let __line = a0.bounded_line(a2, a3 as u8, false);
    for __i in 0..__line.len() {
        a1.offset(__i).write(__line[__i] as i8);
    }
    a1.offset(__line.len()).write(0);
    a0
}

fn f109(a0: &mut Stream, a1: Ptr<i8>, a2: i64) -> &mut Stream {
    let __bytes = a0.read_bytes(a2 as usize);
    for __i in 0..__bytes.len() {
        a1.offset(__i).write(__bytes[__i] as i8);
    }
    a0
}

fn f117(a0: &Stream) -> i8 {
    a0.fill() as i8
}

fn f118(a0: &mut Stream, a1: i8) -> i8 {
    a0.set_fill(a1 as u8) as i8
}

fn f124(a0: &Stream, a1: Ptr<Stream>) -> Ptr<Stream> {
    a1
}
