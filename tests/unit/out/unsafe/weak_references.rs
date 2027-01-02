#![allow(unsafe_op_in_unsafe_fn)]
extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::unsafe_model::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
pub static mut in_place_index_0: std::cell::LazyCell<std_in_place_index_t_0_> =
    std::cell::LazyCell::new(|| unsafe { <std_in_place_index_t_0_>::default() });
pub unsafe fn real_target_1(mut x: i32) -> i32 {
    return (x) + (100);
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct P {
    pub a: i32,
    pub b: i32,
}
pub unsafe fn impl2_3(mut a: i32, mut b: f64) -> i32 {
    return (a) + (b as i32);
}
pub unsafe fn add_4(mut a: i32, mut b: i32) -> i32 {
    return (a) + (b);
}
pub unsafe fn pick_5() -> Option<unsafe fn(i32, i32) -> i32> {
    return Some(add_4 as unsafe fn(i32, i32) -> i32);
}
pub unsafe fn doit_6(mut a: i32, mut b: i32) -> i32 {
    return (pick_5()).unwrap()(a, b);
}
pub unsafe fn ver_7(s: LvalueRef<Const<Vec<libc::c_char>>>, mut n: i32) -> i32 {
    let s = s.as_ptr() as *const Vec<libc::c_char>;
    if ((::std::arch::is_x86_feature_detected!("sse4.2")) as bool)
        && ((::std::arch::is_x86_feature_detected!("popcnt")) as bool)
    {
        return ver_sse4_2_popcnt_8(LvalueRef::bind(s), n);
    }
    {
        return (((*s).len() - 1).wrapping_mul(n as usize)) as i32;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn ver_sse4_2_popcnt_8(s: LvalueRef<Const<Vec<libc::c_char>>>, mut n: i32) -> i32 {
    let s = s.as_ptr() as *const Vec<libc::c_char>;
    return (((((7_u32).count_ones() as i32) - (3)) as usize)
        .wrapping_add(((*s).len() - 1).wrapping_mul(n as usize))) as i32;
}
pub static mut table_9: std::cell::LazyCell<[Option<unsafe fn(i32, i32) -> i32>; 3]> =
    std::cell::LazyCell::new(|| unsafe {
        [
            Some(doit_6 as unsafe fn(i32, i32) -> i32),
            Some(add_4 as unsafe fn(i32, i32) -> i32),
            None,
        ]
    });
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    {
        libc::puts(c"no wr".as_ptr());
    }
    {
        libc::printf(
            c"%zu\n".as_ptr() as *const libc::c_char,
            libc::strlen(c"four".as_ptr()),
        );
    }
    libc::printf(c"%d\n".as_ptr() as *const libc::c_char, real_target_1(1));
    libc::printf(
        c"%d\n".as_ptr() as *const libc::c_char,
        if false {
            (*::std::hint::black_box(::std::ptr::without_provenance_mut::<()>(0) as *mut P)).a
        } else {
            -1_i32
        },
    );
    libc::printf(
        c"%d %d %d\n".as_ptr() as *const libc::c_char,
        impl2_3(1, 2.5_f64),
        doit_6(3, 4),
        ((*std::cell::LazyCell::force_mut(&mut *&raw mut table_9))[(0) as usize]).unwrap()(5, 6),
    );
    {
        temporary!(__tmp_0: Vec<libc::c_char> = ZeroInitialization::zero_init());
        libc::printf(c"%d\n".as_ptr() as *const libc::c_char, {
            temporary!(
                __tmp_0 = std::slice::from_raw_parts(
                    c"abc".as_ptr(),
                    (0..)
                        .take_while(|&i| *(c"abc".as_ptr()).add(i) != 0)
                        .count()
                        + 1
                )
                .to_vec()
            );
            ver_7(LvalueRef::bind(&mut __tmp_0), 4)
        })
    };
    let mut q: Option<unsafe fn(LvalueRef<Const<Vec<libc::c_char>>>, i32) -> i32> =
        Some(ver_7 as unsafe fn(LvalueRef<Const<Vec<libc::c_char>>>, i32) -> i32);
    {
        temporary!(__tmp_1: Vec<libc::c_char> = ZeroInitialization::zero_init());
        libc::printf(c"%d\n".as_ptr() as *const libc::c_char, {
            temporary!(
                __tmp_1 = std::slice::from_raw_parts(
                    c"ab".as_ptr(),
                    (0..).take_while(|&i| *(c"ab".as_ptr()).add(i) != 0).count() + 1
                )
                .to_vec()
            );
            (q).unwrap()(LvalueRef::bind(&mut __tmp_1), 2)
        })
    };
    libc::printf(
        c"%d\n".as_ptr() as *const libc::c_char,
        ((((::std::arch::is_x86_feature_detected!("sse2")) as bool) as i32) != (0)) as i32,
    );
    0
}
#[derive(Clone, Copy, Default, VaArg, CppRecord, Destructible, TriviallyDestructible)]
pub struct std_in_place_index_t_0_;
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const in_place_index_0);
    std::cell::LazyCell::force(&*&raw const table_9);
}
