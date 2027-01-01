// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

fn f1(a0: usize, a1: usize) -> usize {
    a0
}
fn f2(a0: u32) -> i32 {
    a0.trailing_zeros() as i32
}
fn f3(a0: u32) -> i32 {
    a0.leading_zeros() as i32
}
fn f4(a0: u16) -> u16 {
    a0.swap_bytes()
}
fn f5(a0: u32) -> u32 {
    a0.swap_bytes()
}
fn f6(a0: u64) -> u64 {
    a0.swap_bytes()
}
fn f7(a0: u64) -> i32 {
    a0.trailing_zeros() as i32
}
fn f8(a0: u64) -> i32 {
    a0.count_ones() as i32
}
#[cfg(any(target_arch = "x86_64", target_arch = "x86"))]
fn f11() {
    std::hint::spin_loop();
}

fn f16(a0: u64) -> i32 {
    a0.leading_zeros() as i32
}

fn f17() -> f32 {
    f32::INFINITY
}

fn f19(a0: u32) -> i32 {
    a0.count_ones() as i32
}

fn f20(a0: u32) -> i32 {
    (a0.count_ones() % 2) as i32
}

fn f21(a0: u64) -> i32 {
    (a0.count_ones() % 2) as i32
}

fn f22(a0: u64) -> i32 {
    a0.count_ones() as i32
}

fn f23(a0: u64) -> i32 {
    a0.trailing_zeros() as i32
}

fn f24(a0: u64) -> i32 {
    a0.leading_zeros() as i32
}

fn f25(a0: u64) -> i32 {
    (a0.count_ones() % 2) as i32
}

fn f26(a0: i32) -> i32 {
    let __x: i32 = a0;
    if __x == 0 {
        0
    } else {
        __x.trailing_zeros() as i32 + 1
    }
}

fn f27(a0: i64) -> i32 {
    let __x: i64 = a0;
    if __x == 0 {
        0
    } else {
        __x.trailing_zeros() as i32 + 1
    }
}

fn f28(a0: i64) -> i32 {
    let __x: i64 = a0;
    if __x == 0 {
        0
    } else {
        __x.trailing_zeros() as i32 + 1
    }
}

fn f29(a0: f32) -> i32 {
    a0.is_nan() as i32
}

fn f30(a0: f32) -> i32 {
    a0.is_infinite() as i32
}

fn f31(a0: f32) -> i32 {
    a0.is_finite() as i32
}

fn f32(a0: f32) -> i32 {
    a0.is_normal() as i32
}

fn f33(a0: f32) -> i32 {
    a0.is_sign_negative() as i32
}

fn f34(a0: f32) -> i32 {
    libcc2rs::math::isinf_sign(a0 as f64)
}

fn f35(a0: i32, a1: i32, a2: i32, a3: i32, a4: i32, a5: f32) -> i32 {
    match a5.classify() {
        std::num::FpCategory::Nan => a0,
        std::num::FpCategory::Infinite => a1,
        std::num::FpCategory::Normal => a2,
        std::num::FpCategory::Subnormal => a3,
        std::num::FpCategory::Zero => a4,
    }
}

fn f36(a0: f32, a1: f32) -> i32 {
    (a0 > a1) as i32
}

fn f37(a0: f32, a1: f32) -> i32 {
    (a0 >= a1) as i32
}

fn f38(a0: f32, a1: f32) -> i32 {
    (a0 < a1) as i32
}

fn f39(a0: f32, a1: f32) -> i32 {
    (a0 <= a1) as i32
}

fn f40(a0: f32, a1: f32) -> i32 {
    (a0 < a1 || a0 > a1) as i32
}

fn f41(a0: f32, a1: f32) -> i32 {
    (a0.is_nan() || a1.is_nan()) as i32
}

fn f42(a0: f64) -> i32 {
    a0.is_nan() as i32
}

fn f43(a0: f64) -> i32 {
    a0.is_infinite() as i32
}

fn f44(a0: f64) -> i32 {
    a0.is_finite() as i32
}

fn f45(a0: f64) -> i32 {
    a0.is_normal() as i32
}

fn f46(a0: f64) -> i32 {
    a0.is_sign_negative() as i32
}

fn f47(a0: f64) -> i32 {
    libcc2rs::math::isinf_sign(a0 as f64)
}

fn f48(a0: i32, a1: i32, a2: i32, a3: i32, a4: i32, a5: f64) -> i32 {
    match a5.classify() {
        std::num::FpCategory::Nan => a0,
        std::num::FpCategory::Infinite => a1,
        std::num::FpCategory::Normal => a2,
        std::num::FpCategory::Subnormal => a3,
        std::num::FpCategory::Zero => a4,
    }
}

fn f49(a0: f64, a1: f64) -> i32 {
    (a0 > a1) as i32
}

fn f50(a0: f64, a1: f64) -> i32 {
    (a0 >= a1) as i32
}

fn f51(a0: f64, a1: f64) -> i32 {
    (a0 < a1) as i32
}

fn f52(a0: f64, a1: f64) -> i32 {
    (a0 <= a1) as i32
}

fn f53(a0: f64, a1: f64) -> i32 {
    (a0 < a1 || a0 > a1) as i32
}

fn f54(a0: f64, a1: f64) -> i32 {
    (a0.is_nan() || a1.is_nan()) as i32
}

fn f55(a0: f64) -> i32 {
    a0.is_nan() as i32
}

fn f56(a0: f64) -> i32 {
    a0.is_infinite() as i32
}

fn f57(a0: f64) -> i32 {
    a0.is_finite() as i32
}

fn f58(a0: f64) -> i32 {
    a0.is_normal() as i32
}

fn f59(a0: f64) -> i32 {
    a0.is_sign_negative() as i32
}

fn f60(a0: f64) -> i32 {
    libcc2rs::math::isinf_sign(a0 as f64)
}

fn f61(a0: i32, a1: i32, a2: i32, a3: i32, a4: i32, a5: f64) -> i32 {
    match a5.classify() {
        std::num::FpCategory::Nan => a0,
        std::num::FpCategory::Infinite => a1,
        std::num::FpCategory::Normal => a2,
        std::num::FpCategory::Subnormal => a3,
        std::num::FpCategory::Zero => a4,
    }
}

fn f62(a0: f64, a1: f64) -> i32 {
    (a0 > a1) as i32
}

fn f63(a0: f64, a1: f64) -> i32 {
    (a0 >= a1) as i32
}

fn f64(a0: f64, a1: f64) -> i32 {
    (a0 < a1) as i32
}

fn f65(a0: f64, a1: f64) -> i32 {
    (a0 <= a1) as i32
}

fn f66(a0: f64, a1: f64) -> i32 {
    (a0 < a1 || a0 > a1) as i32
}

fn f67(a0: f64, a1: f64) -> i32 {
    (a0.is_nan() || a1.is_nan()) as i32
}

fn f69() {
    std::process::abort()
}

fn f70() {
    unreachable!()
}

fn f71(a0: u16) -> u16 {
    a0.swap_bytes()
}

fn f72(a0: u32) -> u32 {
    a0.swap_bytes()
}

fn f73(a0: u64) -> u64 {
    a0.swap_bytes()
}

fn f74(a0: i32) -> i32 {
    (a0 ^ (a0 >> (i32::BITS - 1))).leading_zeros() as i32 - 1
}

fn f75(a0: i64) -> i32 {
    (a0 ^ (a0 >> (i64::BITS - 1))).leading_zeros() as i32 - 1
}

fn f76(a0: i64) -> i32 {
    (a0 ^ (a0 >> (i64::BITS - 1))).leading_zeros() as i32 - 1
}

fn f77(a0: u8) -> u8 {
    a0.reverse_bits()
}

fn f78(a0: u8, a1: u8) -> u8 {
    a0.rotate_left(a1 as u32)
}

fn f79(a0: u8, a1: u8) -> u8 {
    a0.rotate_right(a1 as u32)
}

fn f80(a0: u16) -> u16 {
    a0.reverse_bits()
}

fn f81(a0: u16, a1: u16) -> u16 {
    a0.rotate_left(a1 as u32)
}

fn f82(a0: u16, a1: u16) -> u16 {
    a0.rotate_right(a1 as u32)
}

fn f83(a0: u32) -> u32 {
    a0.reverse_bits()
}

fn f84(a0: u32, a1: u32) -> u32 {
    a0.rotate_left(a1)
}

fn f85(a0: u32, a1: u32) -> u32 {
    a0.rotate_right(a1)
}

fn f86(a0: u64) -> u64 {
    a0.reverse_bits()
}

fn f87(a0: u64, a1: u64) -> u64 {
    a0.rotate_left(a1 as u32)
}

fn f88(a0: u64, a1: u64) -> u64 {
    a0.rotate_right(a1 as u32)
}

fn f89() -> f64 {
    f64::INFINITY
}

fn f90() -> f32 {
    f32::INFINITY
}

fn f91() -> f64 {
    f64::INFINITY
}

fn f92() -> f64 {
    f64::INFINITY
}

fn f93() -> f64 {
    f64::INFINITY
}

fn f94(a0: *const libc::c_char) -> f64 {
    f64::from_bits(0x7ff4_0000_0000_0000)
}

fn f95(a0: *const libc::c_char) -> f32 {
    f32::from_bits(0x7fa0_0000)
}

fn f96(a0: *const libc::c_char) -> f64 {
    f64::from_bits(0x7ff4_0000_0000_0000)
}

fn f97(a0: f32) -> i32 {
    (a0.is_nan() && a0.to_bits() & 0x40_0000 == 0) as i32
}

fn f98(a0: f64) -> i32 {
    (a0.is_nan() && a0.to_bits() & 0x8_0000_0000_0000 == 0) as i32
}

fn f99(a0: f64) -> i32 {
    (a0.is_nan() && a0.to_bits() & 0x8_0000_0000_0000 == 0) as i32
}
