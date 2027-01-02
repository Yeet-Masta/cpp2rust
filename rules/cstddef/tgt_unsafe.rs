// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

fn t1() -> u8 {
    Default::default()
}

fn t2() -> usize {
    0_usize
}

fn t3() -> isize {
    0_isize
}

fn t4() -> isize {
    0_isize
}

fn t5() -> usize {
    0_usize
}

fn t6() -> isize {
    0_isize
}

fn t9() -> usize {
    0_usize
}

fn t10() -> [u128; 2] {
    [0; 2]
}

fn t12() -> [u128; 2] {
    [0; 2]
}

fn f1<T1>(a0: u8, a1: T1) -> u8
where
    u32: ::std::ops::Shl<T1, Output = u32>,
{
    ((a0 as u32) << a1) as u8
}

fn f2<T1>(a0: u8, a1: T1) -> u8
where
    u32: ::std::ops::Shr<T1, Output = u32>,
{
    ((a0 as u32) >> a1) as u8
}

fn f3<T1>(a0: &mut u8, a1: T1) -> &mut u8
where
    u32: ::std::ops::Shl<T1, Output = u32>,
{
    *a0 = ((*a0 as u32) << a1) as u8;
    a0
}

fn f4<T1>(a0: &mut u8, a1: T1) -> &mut u8
where
    u32: ::std::ops::Shr<T1, Output = u32>,
{
    *a0 = ((*a0 as u32) >> a1) as u8;
    a0
}

fn f5(a0: u8, a1: u8) -> u8 {
    a0 | a1
}

fn f6(a0: &mut u8, a1: u8) -> &mut u8 {
    *a0 |= a1;
    a0
}

fn f7(a0: u8, a1: u8) -> u8 {
    a0 & a1
}

fn f8(a0: &mut u8, a1: u8) -> &mut u8 {
    *a0 &= a1;
    a0
}

fn f9(a0: u8, a1: u8) -> u8 {
    a0 ^ a1
}

fn f10(a0: &mut u8, a1: u8) -> &mut u8 {
    *a0 ^= a1;
    a0
}

fn f11(a0: u8) -> u8 {
    !a0
}

fn t13() -> isize {
    0_isize
}
