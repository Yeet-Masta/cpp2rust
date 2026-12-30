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
pub struct Bits {
    pub a: u32,
    pub b: i32,
    pub c: bool,
    pub d: u64,
    pub e: u8,
    pub f: i8,
    pub g: i32,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct Init {
    pub a: u32,
    pub b: i32,
}
impl Init {
    pub unsafe fn constructor_1(this: *mut Self, mut x: i32) {
        (&raw mut (*this).a).write(((x as u32) & 0x7));
        (&raw mut (*this).b).write((((9) << 28) >> 28));
    }
}
pub static mut glob_0: std::cell::LazyCell<Bits> =
    std::cell::LazyCell::new(|| unsafe { <Bits>::default() });
pub unsafe fn side_1(n: LvalueRef<i32>) -> LvalueRef<Bits> {
    let n = (n.as_ptr() as *mut i32);
    (*n).postfix_inc();
    return LvalueRef::bind(&mut (*std::cell::LazyCell::force_mut(&mut *&raw mut glob_0)));
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    let mut nine: i32 = 9;
    let mut b: Bits = <Bits>::default();
    match ({ (nine as u32) }, &mut (b.a)) {
        (__tmp_0, __tmp_1) => {
            (*__tmp_1) = ((__tmp_0) & 0x7);
        }
    };
    b.b = -3_i32;
    b.c = true;
    libc::printf(
        c"%d %d %d\n".as_ptr() as *const libc::c_char,
        (b.a as i32),
        (b.b),
        (b.c as i32),
    );
    let mut r: i32 = ((match ({ 15_u32 }, &mut (b.a)) {
        (__tmp_2, __tmp_3) => {
            (*__tmp_3) = ((__tmp_2) & 0x7);
            (*__tmp_3)
        }
    }) as i32);
    match ({ 17 }, &mut (b.b)) {
        (__tmp_4, __tmp_5) => {
            (*__tmp_5) = (((__tmp_4) << 27) >> 27);
        }
    };
    libc::printf(
        c"%d %d %d\n".as_ptr() as *const libc::c_char,
        (r),
        (b.a as i32),
        (b.b),
    );
    match ({}, &mut (b.a)) {
        (_, __tmp_6) => {
            (*__tmp_6) = (((*__tmp_6).wrapping_add(1)) & 0x7);
        }
    };
    libc::printf(c"%d ".as_ptr() as *const libc::c_char, (b.a as i32));
    match ({}, &mut (b.a)) {
        (_, __tmp_7) => {
            (*__tmp_7) = (((*__tmp_7).wrapping_sub(1)) & 0x7);
        }
    };
    libc::printf(c"%d ".as_ptr() as *const libc::c_char, (b.a as i32));
    libc::printf(
        c"%d %d ".as_ptr() as *const libc::c_char,
        (match ({}, &mut (b.a)) {
            (_, __tmp_8) => {
                let __old = (*__tmp_8);
                (*__tmp_8) = (((*__tmp_8).wrapping_add(1)) & 0x7);
                __old
            }
        }),
        (b.b),
    );
    libc::printf(
        c"%d\n".as_ptr() as *const libc::c_char,
        (match ({}, &mut (b.a)) {
            (_, __tmp_9) => {
                (*__tmp_9) = (((*__tmp_9).wrapping_add(1)) & 0x7);
                (*__tmp_9)
            }
        } as i32),
    );
    match ({ 13 }, &mut (b.a)) {
        (__tmp_10, __tmp_11) => {
            (*__tmp_11) = (((((*__tmp_11) as i32) + __tmp_10) as u32) & 0x7);
        }
    };
    match ({ 3 }, &mut (b.b)) {
        (__tmp_12, __tmp_13) => {
            (*__tmp_13) = ((((*__tmp_13) * __tmp_12) << 27) >> 27);
        }
    };
    match ({ !0_u64 }, &mut (b.d)) {
        (__tmp_14, __tmp_15) => {
            (*__tmp_15) = ((__tmp_14) & 0xffffffffff);
        }
    };
    match ({ 2_u64 }, &mut (b.d)) {
        (__tmp_16, __tmp_17) => {
            (*__tmp_17) = (((*__tmp_17).wrapping_add(__tmp_16)) & 0xffffffffff);
        }
    };
    match ({ 255_u8 }, &mut (b.e)) {
        (__tmp_18, __tmp_19) => {
            (*__tmp_19) = ((__tmp_18) & 0xf);
        }
    };
    match ({ 1 }, &mut (b.e)) {
        (__tmp_20, __tmp_21) => {
            (*__tmp_21) = (((((*__tmp_21) as i32) << __tmp_20) as u8) & 0xf);
        }
    };
    b.f = 3_i8;
    match ({}, &mut (b.f)) {
        (_, __tmp_22) => {
            (*__tmp_22) = ((((*__tmp_22).wrapping_add(1)) << 5) >> 5);
        }
    };
    libc::printf(
        c"%d %d %llu %d %d\n".as_ptr() as *const libc::c_char,
        (b.a as i32),
        (b.b),
        (b.d),
        (b.e as i32),
        (b.f as i32),
    );
    let mut p: *mut Bits = (&mut b as *mut Bits);
    match (
        {
            ({
                (*p).b = 12;
                (*p).b
            } as u32)
        },
        &mut ((*p).a),
    ) {
        (__tmp_23, __tmp_24) => {
            (*__tmp_24) = ((__tmp_23) & 0x7);
        }
    };
    match ({ 5 }, &mut ((*p).a)) {
        (__tmp_25, __tmp_26) => {
            (*__tmp_26) = (((((*__tmp_26) as i32) ^ __tmp_25) as u32) & 0x7);
        }
    };
    match ({}, &mut ((*p).b)) {
        (_, __tmp_27) => {
            (*__tmp_27) = ((((*__tmp_27).wrapping_sub(1)) << 27) >> 27);
        }
    };
    match ({}, &mut ((*p).b)) {
        (_, __tmp_28) => {
            (*__tmp_28) = ((((*__tmp_28).wrapping_sub(1)) << 27) >> 27);
        }
    };
    libc::printf(
        c"%d %d\n".as_ptr() as *const libc::c_char,
        ((*p).a as i32),
        ((*p).b),
    );
    let mut i: Bits = Bits {
        a: ((10_u32) & (7_u32)),
        b: 3,
        c: false,
        d: 5_u64,
        e: 6_u8,
        f: 1_i8,
        g: 4,
    };
    match ({ 6 }, &mut (i.a)) {
        (__tmp_29, __tmp_30) => {
            (*__tmp_30) = (((((*__tmp_30) as i32) - __tmp_29) as u32) & 0x7);
        }
    };
    libc::printf(
        c"%d %d\n".as_ptr() as *const libc::c_char,
        (i.a as i32),
        (i.g),
    );
    object!(x, Init::constructor_1(nine));
    libc::printf(
        c"%d %d\n".as_ptr() as *const libc::c_char,
        (x.a as i32),
        (x.b),
    );
    let mut l: Bits = Bits {
        a: ((nine as u32) & 0x7),
        b: 0_i32,
        c: false,
        d: 0_u64,
        e: 0_u8,
        f: 0_i8,
        g: 0_i32,
    };
    libc::printf(c"%d\n".as_ptr() as *const libc::c_char, (l.a as i32));
    let mut n: i32 = 0;
    match (
        { 12_u32 },
        &mut ((*((side_1(LvalueRef::bind(&mut n))).as_ptr() as *mut Bits)).a),
    ) {
        (__tmp_31, __tmp_32) => {
            (*__tmp_32) = ((__tmp_31) & 0x7);
        }
    };
    match (
        {},
        &mut ((*((side_1(LvalueRef::bind(&mut n))).as_ptr() as *mut Bits)).a),
    ) {
        (_, __tmp_33) => {
            (*__tmp_33) = (((*__tmp_33).wrapping_add(1)) & 0x7);
        }
    };
    match (
        { 8 },
        &mut ((*((side_1(LvalueRef::bind(&mut n))).as_ptr() as *mut Bits)).a),
    ) {
        (__tmp_34, __tmp_35) => {
            (*__tmp_35) = (((((*__tmp_35) as i32) | __tmp_34) as u32) & 0x7);
        }
    };
    libc::printf(
        c"%d %d\n".as_ptr() as *const libc::c_char,
        (n),
        ((*std::cell::LazyCell::force_mut(&mut *&raw mut glob_0)).a as i32),
    );
    b.a = 6_u32;
    'loop_: while (b.a != 0) {
        'for_body: {
            libc::printf(c"%d".as_ptr() as *const libc::c_char, (b.a as i32));
        }
        match ({}, &mut (b.a)) {
            (_, __tmp_36) => {
                (*__tmp_36) = (((*__tmp_36).wrapping_add(1)) & 0x7);
            }
        };
    }
    libc::printf(c"\n".as_ptr() as *const libc::c_char);
    0
}
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const glob_0);
}
