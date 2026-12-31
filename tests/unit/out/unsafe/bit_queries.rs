#![allow(unsafe_op_in_unsafe_fn)]
extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::unsafe_model::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    libc::printf(
        (c"%u %u %u %u %u %u %u %u %u %u %d %u %llu %llu\n"
            .as_ptr()
            .cast_mut())
        .cast_const() as *const libc::c_char,
        ((0 as u8).leading_zeros() as u32),
        ((0 as u8).leading_ones() as u32),
        ((0 as u8).trailing_zeros() as u32),
        ((0 as u8).trailing_ones() as u32),
        ((((0 as u8).leading_ones() + 1) % 9) as u32),
        ((((0 as u8).leading_zeros() + 1) % 9) as u32),
        ((((0 as u8).trailing_ones() + 1) % 9) as u32),
        ((((0 as u8).trailing_zeros() + 1) % 9) as u32),
        ((8 - (0 as u8).count_ones()) as u32),
        ((0 as u8).count_ones() as u32),
        (((0 as u8).is_power_of_two()) as i32),
        ((8 - (0 as u8).leading_zeros()) as u32),
        (((0 as u8).checked_ilog2().map_or(0, |bit| (1 as u8) << bit)) as u64),
        (((0 as u8).checked_next_power_of_two().unwrap_or(0)) as u64),
    );
    libc::printf(
        (c"%u %u %u %u %u %u %u %u %u %u %d %u %llu %llu\n"
            .as_ptr()
            .cast_mut())
        .cast_const() as *const libc::c_char,
        ((255 as u8).leading_zeros() as u32),
        ((255 as u8).leading_ones() as u32),
        ((255 as u8).trailing_zeros() as u32),
        ((255 as u8).trailing_ones() as u32),
        ((((255 as u8).leading_ones() + 1) % 9) as u32),
        ((((255 as u8).leading_zeros() + 1) % 9) as u32),
        ((((255 as u8).trailing_ones() + 1) % 9) as u32),
        ((((255 as u8).trailing_zeros() + 1) % 9) as u32),
        ((8 - (255 as u8).count_ones()) as u32),
        ((255 as u8).count_ones() as u32),
        (((255 as u8).is_power_of_two()) as i32),
        ((8 - (255 as u8).leading_zeros()) as u32),
        (((255 as u8)
            .checked_ilog2()
            .map_or(0, |bit| (1 as u8) << bit)) as u64),
        (((255 as u8).checked_next_power_of_two().unwrap_or(0)) as u64),
    );
    libc::printf(
        (c"%u %u %u %u %u %u %u %u %u %u %d %u %llu %llu\n"
            .as_ptr()
            .cast_mut())
        .cast_const() as *const libc::c_char,
        ((20 as u8).leading_zeros() as u32),
        ((20 as u8).leading_ones() as u32),
        ((20 as u8).trailing_zeros() as u32),
        ((20 as u8).trailing_ones() as u32),
        ((((20 as u8).leading_ones() + 1) % 9) as u32),
        ((((20 as u8).leading_zeros() + 1) % 9) as u32),
        ((((20 as u8).trailing_ones() + 1) % 9) as u32),
        ((((20 as u8).trailing_zeros() + 1) % 9) as u32),
        ((8 - (20 as u8).count_ones()) as u32),
        ((20 as u8).count_ones() as u32),
        (((20 as u8).is_power_of_two()) as i32),
        ((8 - (20 as u8).leading_zeros()) as u32),
        (((20 as u8).checked_ilog2().map_or(0, |bit| (1 as u8) << bit)) as u64),
        (((20 as u8).checked_next_power_of_two().unwrap_or(0)) as u64),
    );
    libc::printf(
        (c"%u %u %u %u %u %u %u %u %u %u %d %u %llu %llu\n"
            .as_ptr()
            .cast_mut())
        .cast_const() as *const libc::c_char,
        ((1 as u16).leading_zeros() as u32),
        ((1 as u16).leading_ones() as u32),
        ((1 as u16).trailing_zeros() as u32),
        ((1 as u16).trailing_ones() as u32),
        ((((1 as u16).leading_ones() + 1) % 17) as u32),
        ((((1 as u16).leading_zeros() + 1) % 17) as u32),
        ((((1 as u16).trailing_ones() + 1) % 17) as u32),
        ((((1 as u16).trailing_zeros() + 1) % 17) as u32),
        ((16 - (1 as u16).count_ones()) as u32),
        ((1 as u16).count_ones() as u32),
        (((1 as u16).is_power_of_two()) as i32),
        ((16 - (1 as u16).leading_zeros()) as u32),
        (((1 as u16)
            .checked_ilog2()
            .map_or(0, |bit| (1 as u16) << bit)) as u64),
        (((1 as u16).checked_next_power_of_two().unwrap_or(0)) as u64),
    );
    libc::printf(
        (c"%u %u %u %u %u %u %u %u %u %u %d %u %llu %llu\n"
            .as_ptr()
            .cast_mut())
        .cast_const() as *const libc::c_char,
        (0_u32.leading_zeros() as u32),
        (0_u32.leading_ones() as u32),
        (0_u32.trailing_zeros() as u32),
        (0_u32.trailing_ones() as u32),
        (((0_u32.leading_ones() + 1) % 33) as u32),
        (((0_u32.leading_zeros() + 1) % 33) as u32),
        (((0_u32.trailing_ones() + 1) % 33) as u32),
        (((0_u32.trailing_zeros() + 1) % 33) as u32),
        ((32 - 0_u32.count_ones()) as u32),
        (0_u32.count_ones() as u32),
        ((0_u32.is_power_of_two()) as i32),
        ((32 - 0_u32.leading_zeros()) as u32),
        ((0_u32.checked_ilog2().map_or(0, |bit| (1 as u32) << bit)) as u64),
        ((0_u32.checked_next_power_of_two().unwrap_or(0)) as u64),
    );
    libc::printf(
        (c"%u %u %u %u %u %u %u %u %u %u %d %u %llu %llu\n"
            .as_ptr()
            .cast_mut())
        .cast_const() as *const libc::c_char,
        (100_u32.leading_zeros() as u32),
        (100_u32.leading_ones() as u32),
        (100_u32.trailing_zeros() as u32),
        (100_u32.trailing_ones() as u32),
        (((100_u32.leading_ones() + 1) % 33) as u32),
        (((100_u32.leading_zeros() + 1) % 33) as u32),
        (((100_u32.trailing_ones() + 1) % 33) as u32),
        (((100_u32.trailing_zeros() + 1) % 33) as u32),
        ((32 - 100_u32.count_ones()) as u32),
        (100_u32.count_ones() as u32),
        ((100_u32.is_power_of_two()) as i32),
        ((32 - 100_u32.leading_zeros()) as u32),
        ((100_u32.checked_ilog2().map_or(0, |bit| (1 as u32) << bit)) as u64),
        ((100_u32.checked_next_power_of_two().unwrap_or(0)) as u64),
    );
    libc::printf(
        (c"%u %u %u %u %u %u %u %u %u %u %d %u %llu %llu\n"
            .as_ptr()
            .cast_mut())
        .cast_const() as *const libc::c_char,
        (((!0_u32) >> (1)).leading_zeros() as u32),
        (((!0_u32) >> (1)).leading_ones() as u32),
        (((!0_u32) >> (1)).trailing_zeros() as u32),
        (((!0_u32) >> (1)).trailing_ones() as u32),
        (((((!0_u32) >> (1)).leading_ones() + 1) % 33) as u32),
        (((((!0_u32) >> (1)).leading_zeros() + 1) % 33) as u32),
        (((((!0_u32) >> (1)).trailing_ones() + 1) % 33) as u32),
        (((((!0_u32) >> (1)).trailing_zeros() + 1) % 33) as u32),
        ((32 - ((!0_u32) >> (1)).count_ones()) as u32),
        (((!0_u32) >> (1)).count_ones() as u32),
        ((((!0_u32) >> (1)).is_power_of_two()) as i32),
        ((32 - ((!0_u32) >> (1)).leading_zeros()) as u32),
        ((((!0_u32) >> (1))
            .checked_ilog2()
            .map_or(0, |bit| (1 as u32) << bit)) as u64),
        ((((!0_u32) >> (1)).checked_next_power_of_two().unwrap_or(0)) as u64),
    );
    libc::printf(
        (c"%u %u %u %u %u %u %u %u %u %u %d %u %llu %llu\n"
            .as_ptr()
            .cast_mut())
        .cast_const() as *const libc::c_char,
        (64_u64.leading_zeros() as u32),
        (64_u64.leading_ones() as u32),
        (64_u64.trailing_zeros() as u32),
        (64_u64.trailing_ones() as u32),
        (((64_u64.leading_ones() + 1) % 65) as u32),
        (((64_u64.leading_zeros() + 1) % 65) as u32),
        (((64_u64.trailing_ones() + 1) % 65) as u32),
        (((64_u64.trailing_zeros() + 1) % 65) as u32),
        ((64 - 64_u64.count_ones()) as u32),
        (64_u64.count_ones() as u32),
        ((64_u64.is_power_of_two()) as i32),
        ((64 - 64_u64.leading_zeros()) as u32),
        ((64_u64.checked_ilog2().map_or(0, |bit| (1 as u64) << bit)) as u64),
        ((64_u64.checked_next_power_of_two().unwrap_or(0)) as u64),
    );
    libc::printf(
        (c"%u %u %u %u %u %u %u %u %u %u %d %u %llu %llu\n"
            .as_ptr()
            .cast_mut())
        .cast_const() as *const libc::c_char,
        ((!0_u64 as u64).wrapping_div(3_u64).leading_zeros() as u32),
        ((!0_u64 as u64).wrapping_div(3_u64).leading_ones() as u32),
        ((!0_u64 as u64).wrapping_div(3_u64).trailing_zeros() as u32),
        ((!0_u64 as u64).wrapping_div(3_u64).trailing_ones() as u32),
        ((((!0_u64 as u64).wrapping_div(3_u64).leading_ones() + 1) % 65) as u32),
        ((((!0_u64 as u64).wrapping_div(3_u64).leading_zeros() + 1) % 65) as u32),
        ((((!0_u64 as u64).wrapping_div(3_u64).trailing_ones() + 1) % 65) as u32),
        ((((!0_u64 as u64).wrapping_div(3_u64).trailing_zeros() + 1) % 65) as u32),
        ((64 - (!0_u64 as u64).wrapping_div(3_u64).count_ones()) as u32),
        ((!0_u64 as u64).wrapping_div(3_u64).count_ones() as u32),
        (((!0_u64 as u64).wrapping_div(3_u64).is_power_of_two()) as i32),
        ((64 - (!0_u64 as u64).wrapping_div(3_u64).leading_zeros()) as u32),
        ((!0_u64 as u64)
            .wrapping_div(3_u64)
            .checked_ilog2()
            .map_or(0, |bit| (1 as u64) << bit)),
        ((!0_u64 as u64)
            .wrapping_div(3_u64)
            .checked_next_power_of_two()
            .unwrap_or(0)),
    );
    libc::printf(
        (c"%u %u\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (((3) as u8).leading_zeros() as u32),
        (((33) as u64).checked_next_power_of_two().unwrap_or(0)),
    );
    libc::printf(
        (c"%d %d %d %d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (1_u32.leading_zeros() as i32),
        (8_u64.trailing_zeros() as i32),
        ((7 as u8).count_ones() as i32),
        (match 0_u32.leading_zeros() as i32 {
            32 => -1_i32,
            count => count,
        }),
    );
    0
}
pub unsafe fn __cpp2rust_init_globals() {}
