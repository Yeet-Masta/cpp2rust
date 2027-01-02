// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

use libcc2rs::unsafe_model::*;

fn t1() -> Vec<libc::c_char> {
    vec![0]
}

fn t4() -> Vec<libc::c_char> {
    vec![0]
}

fn t5() -> *mut libc::c_char {
    ::std::ptr::null_mut()
}

fn t6() -> *const libc::c_char {
    ::std::ptr::null()
}

fn t3() -> usize {
    0_usize
}

fn t7() -> libc::c_char {
    0 as libc::c_char
}

fn f1(a0: &Vec<libc::c_char>, a1: usize, a2: usize) -> Vec<libc::c_char> {
    let __range = a1..::std::cmp::min(a1.saturating_add(a2), a0.len() - 1);
    let mut __tmp1 = a0[__range].to_vec();
    __tmp1.push(0);
    __tmp1
}
fn f2(a0: &Vec<libc::c_char>) -> usize {
    (a0.len() - 1)
}
unsafe fn f3(a0: Vec<libc::c_char>, a1: *const libc::c_char) -> Vec<libc::c_char> {
    let mut __tmp2 = a0;
    __tmp2.pop();
    __tmp2.extend_from_slice(::std::slice::from_raw_parts(
        a1,
        (0..).position(|i| *a1.add(i) == 0).unwrap(),
    ));
    __tmp2.push(0);
    __tmp2
}
unsafe fn f4(
    a0: &mut Vec<libc::c_char>,
    a1: *mut libc::c_char,
    a2: usize,
) -> &mut Vec<libc::c_char> {
    a0.splice(a0.len().saturating_sub(1)..a0.len(), {
        let mut v = ::std::slice::from_raw_parts(a1, a2).to_vec();
        v.push(0);
        v
    });
    a0
}
fn f5(a0: &Vec<libc::c_char>) -> *const libc::c_char {
    a0.as_ptr()
}
fn f6(a0: &mut Vec<libc::c_char>) -> *const libc::c_char {
    a0.as_mut_ptr()
}
unsafe fn f7(a0: *const libc::c_char, a1: usize) -> Vec<libc::c_char> {
    std::slice::from_raw_parts(a0, a1)
        .to_vec()
        .iter()
        .copied()
        .chain(std::iter::once(0))
        .collect::<Vec<_>>()
}
// TODO: this does not care for a1
fn f9(a0: usize, a1: libc::c_char) -> Vec<libc::c_char> {
    vec![a1; (a0) as usize]
        .iter()
        .cloned()
        .chain(std::iter::once(0))
        .collect::<Vec<_>>()
}
unsafe fn f10(a0: *const libc::c_char) -> Vec<libc::c_char> {
    std::slice::from_raw_parts(a0, (0..).take_while(|&i| *a0.add(i) != 0).count() + 1).to_vec()
}
fn f11(a0: &Vec<libc::c_char>) -> *const libc::c_char {
    a0.as_ptr()
}
fn f12(a0: &mut Vec<libc::c_char>) -> RandomAccessIterator<libc::c_char> {
    RandomAccessIterator::Vec(a0.as_mut_ptr())
}
fn f13(a0: &mut Vec<libc::c_char>, a1: usize) {
    a0.pop();
    a0.resize((a1) as usize, 0);
    a0.push(0)
}
unsafe fn f14(
    a0: &mut Vec<libc::c_char>,
    a1: usize,
    a2: usize,
    a3: *const libc::c_char,
    a4: usize,
) -> &mut Vec<libc::c_char> {
    // The characters may be in a0.
    let __s = ::std::slice::from_raw_parts(a3, a4).to_vec();
    a0.replace_chars(a1, a2, &__s);
    a0
}
unsafe fn f15(a0: &mut Vec<libc::c_char>) -> RandomAccessIterator<libc::c_char> {
    RandomAccessIterator::Vec(a0.as_mut_ptr().add(a0.len() - 1))
}
unsafe fn f16(a0: &Vec<libc::c_char>, a1: *const libc::c_char) -> usize {
    match a0.iter().rposition(|&c| {
        ::std::ffi::CStr::from_ptr(a1)
            .to_bytes()
            .contains(&(c as u8))
    }) {
        Some(idx) => idx,
        None => usize::MAX,
    }
}
unsafe fn f17(a0: Vec<libc::c_char>, a1: *const libc::c_char) -> Vec<libc::c_char> {
    let mut __tmp2 = a0;
    __tmp2.pop();
    __tmp2.extend_from_slice(::std::slice::from_raw_parts(
        a1,
        (0..).position(|i| *a1.add(i) == 0).unwrap(),
    ));
    __tmp2.push(0);
    __tmp2
}
unsafe fn f18(a0: &Vec<libc::c_char>, a1: *const libc::c_char) -> bool {
    *a0 == {
        std::slice::from_raw_parts(a1, (0..).take_while(|&i| *a1.add(i) != 0).count() + 1).to_vec()
    }
}
fn f19(a0: &Vec<libc::c_char>) -> usize {
    (a0.len() - 1)
}
fn f21(a0: &mut Vec<libc::c_char>, a1: usize, a2: libc::c_char) -> &mut Vec<libc::c_char> {
    a0.splice(
        a0.len() - 1..a0.len() - 1,
        ::std::vec::from_elem(a2, a1 as usize),
    );
    a0
}

fn f22(a0: &Vec<libc::c_char>) -> bool {
    a0.len() <= 1
}

fn f23() -> Vec<libc::c_char> {
    vec![0]
}

fn f24(a0: &mut Vec<libc::c_char>) {
    a0.clear();
    a0.push(0)
}

fn f41(a0: &mut Vec<libc::c_char>, a1: libc::c_char) {
    a0.pop();
    a0.push(a1);
    a0.push(0)
}

fn f25(a0: &mut Vec<libc::c_char>) {
    a0.shrink_to_fit()
}

fn f26(a0: &mut Vec<libc::c_char>, a1: usize) -> &mut libc::c_char {
    if a1 >= a0.len() - 1 {
        panic!("out of bounds access")
    }
    &mut a0[a1]
}

fn f27(a0: &Vec<libc::c_char>) -> Vec<libc::c_char> {
    a0.clone()
}

fn f28(a0: &mut Vec<libc::c_char>) -> Vec<libc::c_char> {
    std::mem::replace(a0, vec![0])
}

fn f29(a0: &mut Vec<libc::c_char>, a1: Vec<libc::c_char>) -> &mut Vec<libc::c_char> {
    *a0 = a1;
    a0
}

fn f30<'a>(a0: &'a mut Vec<libc::c_char>, a1: &mut Vec<libc::c_char>) -> &'a mut Vec<libc::c_char> {
    *a0 = std::mem::replace(a1, vec![0]);
    a0
}

unsafe fn f31(a0: &Vec<libc::c_char>, a1: *const libc::c_char) -> bool {
    *a0 != {
        std::slice::from_raw_parts(a1, (0..).take_while(|&i| *a1.add(i) != 0).count() + 1).to_vec()
    }
}

unsafe fn f32(a0: &Vec<libc::c_char>, a1: *const libc::c_char, a2: usize) -> usize {
    a0.find_chars(::std::slice::from_raw_parts(a1, libc::strlen(a1)), a2)
}

// The digits, and the terminator.
fn f33(a0: i32) -> Vec<libc::c_char> {
    i32::format_into(a0, &mut std::fmt::NumBuffer::new())
        .bytes()
        .map(|__b| __b as libc::c_char)
        .chain([0])
        .collect::<Vec<_>>()
}

fn f34(a0: i64) -> Vec<libc::c_char> {
    i64::format_into(a0, &mut std::fmt::NumBuffer::new())
        .bytes()
        .map(|__b| __b as libc::c_char)
        .chain([0])
        .collect::<Vec<_>>()
}

fn f35(a0: i64) -> Vec<libc::c_char> {
    i64::format_into(a0, &mut std::fmt::NumBuffer::new())
        .bytes()
        .map(|__b| __b as libc::c_char)
        .chain([0])
        .collect::<Vec<_>>()
}

fn f36(a0: u32) -> Vec<libc::c_char> {
    u32::format_into(a0, &mut std::fmt::NumBuffer::new())
        .bytes()
        .map(|__b| __b as libc::c_char)
        .chain([0])
        .collect::<Vec<_>>()
}

fn f37(a0: u64) -> Vec<libc::c_char> {
    u64::format_into(a0, &mut std::fmt::NumBuffer::new())
        .bytes()
        .map(|__b| __b as libc::c_char)
        .chain([0])
        .collect::<Vec<_>>()
}

fn f38(a0: u64) -> Vec<libc::c_char> {
    u64::format_into(a0, &mut std::fmt::NumBuffer::new())
        .bytes()
        .map(|__b| __b as libc::c_char)
        .chain([0])
        .collect::<Vec<_>>()
}

// As sprintf's %f.
fn f39(a0: f32) -> Vec<libc::c_char> {
    libcc2rs::format_c(b"%f", &[VaArg::Double(a0 as f64)])
        .into_iter()
        .map(|__b| __b as libc::c_char)
        .chain([0])
        .collect::<Vec<_>>()
}

fn f40(a0: f64) -> Vec<libc::c_char> {
    libcc2rs::format_c(b"%f", &[VaArg::Double(a0 as f64)])
        .into_iter()
        .map(|__b| __b as libc::c_char)
        .chain([0])
        .collect::<Vec<_>>()
}

fn f42() -> usize {
    usize::MAX
}

fn f43(a0: Vec<libc::c_char>, a1: &Vec<libc::c_char>) -> Vec<libc::c_char> {
    let mut __s = a0;
    __s.append_chars(a1.chars());
    __s
}

fn f44(a0: Vec<libc::c_char>, a1: &Vec<libc::c_char>) -> Vec<libc::c_char> {
    let mut __s = a0;
    __s.append_chars(a1.chars());
    __s
}

fn f45(a0: Vec<libc::c_char>, a1: &Vec<libc::c_char>) -> Vec<libc::c_char> {
    let mut __s = a0;
    __s.append_chars(a1.chars());
    __s
}

fn f46(a0: Vec<libc::c_char>, a1: &Vec<libc::c_char>) -> Vec<libc::c_char> {
    let mut __s = a0;
    __s.append_chars(a1.chars());
    __s
}

unsafe fn f47(a0: *const libc::c_char, a1: &Vec<libc::c_char>) -> Vec<libc::c_char> {
    let mut __s = ::std::slice::from_raw_parts(a0, libc::strlen(a0)).to_vec();
    __s.extend_from_slice(a1);
    __s
}

unsafe fn f48(a0: *const libc::c_char, a1: &Vec<libc::c_char>) -> Vec<libc::c_char> {
    let mut __s = ::std::slice::from_raw_parts(a0, libc::strlen(a0)).to_vec();
    __s.extend_from_slice(a1);
    __s
}

fn f49(a0: Vec<libc::c_char>, a1: libc::c_char) -> Vec<libc::c_char> {
    let mut __s = a0;
    __s.append_chars(&[a1]);
    __s
}

fn f50(a0: Vec<libc::c_char>, a1: libc::c_char) -> Vec<libc::c_char> {
    let mut __s = a0;
    __s.append_chars(&[a1]);
    __s
}

fn f51(a0: libc::c_char, a1: &Vec<libc::c_char>) -> Vec<libc::c_char> {
    let mut __s = vec![a0];
    __s.extend_from_slice(a1);
    __s
}

fn f52(a0: libc::c_char, a1: &Vec<libc::c_char>) -> Vec<libc::c_char> {
    let mut __s = vec![a0];
    __s.extend_from_slice(a1);
    __s
}

fn f53<'a>(a0: &'a mut Vec<libc::c_char>, a1: &Vec<libc::c_char>) -> &'a mut Vec<libc::c_char> {
    a0.append_chars(a1.chars());
    a0
}

unsafe fn f54(a0: &mut Vec<libc::c_char>, a1: *const libc::c_char) -> &mut Vec<libc::c_char> {
    // The characters may be in a0.
    let __s = ::std::slice::from_raw_parts(a1, libc::strlen(a1)).to_vec();
    a0.append_chars(&__s);
    a0
}

fn f55(a0: &mut Vec<libc::c_char>, a1: libc::c_char) -> &mut Vec<libc::c_char> {
    a0.append_chars(&[a1]);
    a0
}

fn f56<'a>(a0: &'a mut Vec<libc::c_char>, a1: &Vec<libc::c_char>) -> &'a mut Vec<libc::c_char> {
    a0.append_chars(a1.chars());
    a0
}

unsafe fn f57(a0: &mut Vec<libc::c_char>, a1: *const libc::c_char) -> &mut Vec<libc::c_char> {
    // The characters may be in a0.
    let __s = ::std::slice::from_raw_parts(a1, libc::strlen(a1)).to_vec();
    a0.append_chars(&__s);
    a0
}

unsafe fn f58(a0: &mut Vec<libc::c_char>, a1: *const libc::c_char) -> &mut Vec<libc::c_char> {
    // The characters may be in a0.
    let mut __s = ::std::slice::from_raw_parts(a1, libc::strlen(a1)).to_vec();
    __s.push(0);
    *a0 = __s;
    a0
}

fn f59(a0: &mut Vec<libc::c_char>, a1: libc::c_char) -> &mut Vec<libc::c_char> {
    *a0 = vec![a1, 0];
    a0
}

fn f60(a0: &Vec<libc::c_char>, a1: &Vec<libc::c_char>) -> bool {
    a0 == a1
}

fn f61(a0: &Vec<libc::c_char>, a1: &Vec<libc::c_char>) -> i32 {
    a0.compare_chars(a1.chars()) as i32
}

unsafe fn f62(a0: &Vec<libc::c_char>, a1: *const libc::c_char) -> i32 {
    a0.compare_chars(&::std::slice::from_raw_parts(a1, libc::strlen(a1)).to_vec()) as i32
}

fn f63(a0: &Vec<libc::c_char>, a1: libc::c_char, a2: usize) -> usize {
    a0.find_chars(&[a1], a2)
}

fn f64(a0: &Vec<libc::c_char>, a1: &Vec<libc::c_char>, a2: usize) -> usize {
    a0.find_chars(a1.chars(), a2)
}

fn f65(a0: &Vec<libc::c_char>, a1: libc::c_char, a2: usize) -> usize {
    a0.rfind_chars(&[a1], a2)
}

fn f66(a0: &Vec<libc::c_char>, a1: &Vec<libc::c_char>, a2: usize) -> usize {
    a0.rfind_chars(a1.chars(), a2)
}

unsafe fn f67(a0: &Vec<libc::c_char>, a1: *const libc::c_char, a2: usize) -> usize {
    a0.rfind_chars(
        &::std::slice::from_raw_parts(a1, libc::strlen(a1)).to_vec(),
        a2,
    )
}

fn f68(a0: &mut Vec<libc::c_char>) {
    a0.pop();
    a0.pop();
    a0.push(0)
}

fn f69(a0: &mut Vec<libc::c_char>) -> &mut libc::c_char {
    let __n = a0.len() - 2;
    &mut a0[__n]
}

fn f70(a0: &Vec<libc::c_char>) -> &libc::c_char {
    let __n = a0.len() - 2;
    &a0[__n]
}

fn f71(a0: &mut Vec<libc::c_char>) -> &mut libc::c_char {
    &mut a0[0]
}

fn f72(a0: &Vec<libc::c_char>) -> &libc::c_char {
    &a0[0]
}

fn f73(a0: &mut Vec<libc::c_char>, a1: usize, a2: usize) -> &mut Vec<libc::c_char> {
    a0.replace_chars(a1, a2, &[]);
    a0
}

fn f74<'a>(
    a0: &'a mut Vec<libc::c_char>,
    a1: usize,
    a2: &Vec<libc::c_char>,
) -> &'a mut Vec<libc::c_char> {
    a0.insert_chars(a1, a2.chars());
    a0
}

unsafe fn f75(
    a0: &mut Vec<libc::c_char>,
    a1: usize,
    a2: *const libc::c_char,
) -> &mut Vec<libc::c_char> {
    // The characters may be in a0.
    let __s = ::std::slice::from_raw_parts(a2, libc::strlen(a2)).to_vec();
    a0.insert_chars(a1, &__s);
    a0
}

fn f76(a0: &mut Vec<libc::c_char>, a1: usize) {
    let __capacity = a0.capacity().max(16) - 1;
    let __size = if a1 > __capacity {
        a1.max(2 * __capacity)
    } else {
        __capacity
    };
    a0.reserve_exact(__size + 1 - a0.len())
}

fn f77(a0: &Vec<libc::c_char>, a1: &Vec<libc::c_char>) -> bool {
    a0 != a1
}

fn f78(a0: &Vec<libc::c_char>, a1: &Vec<libc::c_char>) -> bool {
    a0.compare_chars(a1.chars()).is_lt()
}

fn f79(a0: &Vec<libc::c_char>, a1: &Vec<libc::c_char>) -> bool {
    a0.compare_chars(a1.chars()).is_gt()
}

fn f80(a0: &Vec<libc::c_char>, a1: &Vec<libc::c_char>) -> bool {
    a0.compare_chars(a1.chars()).is_le()
}

fn f81(a0: &Vec<libc::c_char>, a1: &Vec<libc::c_char>) -> bool {
    a0.compare_chars(a1.chars()).is_ge()
}

fn f82(a0: &Vec<libc::c_char>, a1: &Vec<libc::c_char>) -> StrongOrdering {
    StrongOrdering::from(a0.compare_chars(a1.chars()))
}

unsafe fn f83(a0: &Vec<libc::c_char>, a1: *const libc::c_char) -> StrongOrdering {
    StrongOrdering::from(
        a0.compare_chars(&::std::slice::from_raw_parts(a1, libc::strlen(a1)).to_vec()),
    )
}

fn f84(a0: &Vec<libc::c_char>) -> RandomAccessIterator<libc::c_char> {
    RandomAccessIterator::Vec(a0.as_ptr().cast_mut())
}

unsafe fn f85(a0: &Vec<libc::c_char>) -> RandomAccessIterator<libc::c_char> {
    RandomAccessIterator::Vec(a0.as_ptr().add(a0.len() - 1).cast_mut())
}

fn f86(a0: &Vec<libc::c_char>) -> RandomAccessIterator<libc::c_char> {
    RandomAccessIterator::Vec(a0.as_ptr().cast_mut())
}

unsafe fn f87(a0: &Vec<libc::c_char>) -> RandomAccessIterator<libc::c_char> {
    RandomAccessIterator::Vec(a0.as_ptr().add(a0.len() - 1).cast_mut())
}

fn f88(a0: &CxxAllocator<libc::c_char>) -> Vec<libc::c_char> {
    vec![0]
}

fn f89(a0: &Vec<libc::c_char>, a1: &CxxAllocator<libc::c_char>) -> Vec<libc::c_char> {
    a0.clone()
}

fn f90(a0: &mut Vec<libc::c_char>, a1: &CxxAllocator<libc::c_char>) -> Vec<libc::c_char> {
    std::mem::replace(a0, vec![0])
}

fn f91(a0: &Vec<libc::c_char>) -> usize {
    // Of a string that fits in its object.
    a0.capacity().max(16) - 1
}

fn f92(a0: &mut Vec<libc::c_char>) {
    a0.shrink_to_fit()
}
