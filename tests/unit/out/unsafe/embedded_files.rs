#![allow(unsafe_op_in_unsafe_fn)]
extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::unsafe_model::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct A {
    pub a: [i32; 40],
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct P {
    pub b: [u8; 6],
    pub n: i32,
}
pub unsafe fn sum_0(mut a: A) -> i32 {
    let mut s: i32 = 0;
    {
        let mut i: i32 = 0;
        'loop_: while (i) < (40) {
            'for_body: {
                s += a.a[(i) as usize];
            }
            i.prefix_inc();
        }
    }
    return s;
}
pub static mut raw_1: std::cell::LazyCell<[u8; 12]> = std::cell::LazyCell::new(|| unsafe {
    [
        47 as u8, 47 as u8, 32 as u8, 67 as u8, 111 as u8, 112 as u8, 121 as u8, 114 as u8,
        105 as u8, 103 as u8, 104 as u8, 116 as u8,
    ]
});
pub static mut ints_2: std::cell::LazyCell<[i32; 5]> =
    std::cell::LazyCell::new(|| unsafe { [7, 47, 47, 32, 9] });
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    libc::printf(
        c"%d\n".as_ptr() as *const libc::c_char,
        sum_0(A {
            a: [
                47, 47, 32, 67, 111, 112, 121, 114, 105, 103, 104, 116, 32, 40, 99, 41, 32, 50, 48,
                50, 0_i32, 0_i32, 0_i32, 0_i32, 0_i32, 0_i32, 0_i32, 0_i32, 0_i32, 0_i32, 0_i32,
                0_i32, 0_i32, 0_i32, 0_i32, 0_i32, 0_i32, 0_i32, 0_i32, 0_i32,
            ],
        }),
    );
    let mut p: P = P {
        b: [47_u8, 47_u8, 32_u8, 67_u8, 0_u8, 0_u8],
        n: 5,
    };
    {
        let mut __begin1: *const u8 =
            (*std::cell::LazyCell::force_mut(&mut *&raw mut raw_1)).as_ptr();
        let mut __end1: *const u8 = (*std::cell::LazyCell::force_mut(&mut *&raw mut raw_1))
            .as_ptr()
            .offset((12_i64) as isize);
        'loop_: for _ in Iterator::new(
            (&mut __begin1).bind_lvalue(),
            (&mut __end1).bind_lvalue_const(),
        ) {
            let mut x: u8 = *__begin1;
            libc::printf(c"%d ".as_ptr() as *const libc::c_char, x as i32);
        }
    }
    {
        let mut __begin1: *mut i32 =
            (*std::cell::LazyCell::force_mut(&mut *&raw mut ints_2)).as_mut_ptr();
        let mut __end1: *mut i32 = (*std::cell::LazyCell::force_mut(&mut *&raw mut ints_2))
            .as_mut_ptr()
            .offset((5_i64) as isize);
        'loop_: for _ in Iterator::new(
            (&mut __begin1).bind_lvalue(),
            (&mut __end1).bind_lvalue_const(),
        ) {
            let mut x: i32 = *__begin1;
            libc::printf(c"%d ".as_ptr() as *const libc::c_char, x);
        }
    }
    libc::printf(
        c"%zu %d %d %d\n".as_ptr() as *const libc::c_char,
        (::std::mem::size_of::<[i32; 5]>() as usize)
            .wrapping_div(::std::mem::size_of::<i32>() as usize),
        p.b[(3) as usize] as i32,
        p.b[(4) as usize] as i32,
        p.n,
    );
    let mut a: A = A {
        a: [
            47, 47, 32, 67, 111, 112, 121, 114, 105, 103, 104, 116, 32, 40, 99, 41, 32, 50, 48, 50,
            50, 45, 112, 114, 101, 115, 101, 110, 116, 32, 73, 78, 69, 83, 67, 45, 73, 68, 46, 10,
        ],
    };
    libc::printf(c"%d\n".as_ptr() as *const libc::c_char, sum_0(a));
    0
}
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const raw_1);
    std::cell::LazyCell::force(&*&raw const ints_2);
}
