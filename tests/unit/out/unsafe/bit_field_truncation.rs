#![allow(unsafe_op_in_unsafe_fn)]
extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::unsafe_model::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
#[repr(C, align(8))]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct Bits {
    __bits0: [u8; 8],
    pub g: i32,
}
#[repr(C, align(4))]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct Init {
    __bits0: [u8; 1],
}
impl Init {
    pub unsafe fn constructor_1(this: *mut Self, mut x: i32) {
        (&raw mut (*this).__bits0).write([0; 1]);
        (*this).__bits0.set_bits::<u32>(0, 3, (x as u32));
        (*this).__bits0.set_bits::<i32>(3, 4, 9);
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
    match ({ (nine as u32) }, &mut (b.__bits0)) {
        (__tmp_0, __tmp_1) => {
            (*__tmp_1).set_bits::<u32>(0, 3, __tmp_0);
        }
    };
    match ({ -3_i32 }, &mut (b.__bits0)) {
        (__tmp_2, __tmp_3) => {
            (*__tmp_3).set_bits::<i32>(3, 5, __tmp_2);
        }
    };
    match ({ true }, &mut (b.__bits0)) {
        (__tmp_4, __tmp_5) => {
            (*__tmp_5).set_bits::<bool>(8, 1, __tmp_4);
        }
    };
    libc::printf(
        c"%d %d %d\n".as_ptr() as *const libc::c_char,
        (b.__bits0.bits::<u32>(0, 3) as i32),
        (b.__bits0.bits::<i32>(3, 5)),
        (b.__bits0.bits::<bool>(8, 1) as i32),
    );
    let mut r: i32 = ((match ({ 15_u32 }, &mut (b.__bits0)) {
        (__tmp_6, __tmp_7) => {
            (*__tmp_7).set_bits::<u32>(0, 3, __tmp_6);
            (*__tmp_7).bits::<u32>(0, 3)
        }
    }) as i32);
    match ({ 17 }, &mut (b.__bits0)) {
        (__tmp_8, __tmp_9) => {
            (*__tmp_9).set_bits::<i32>(3, 5, __tmp_8);
        }
    };
    libc::printf(
        c"%d %d %d\n".as_ptr() as *const libc::c_char,
        (r),
        (b.__bits0.bits::<u32>(0, 3) as i32),
        (b.__bits0.bits::<i32>(3, 5)),
    );
    match ({}, &mut (b.__bits0)) {
        (_, __tmp_10) => {
            (*__tmp_10).set_bits::<u32>(0, 3, (*__tmp_10).bits::<u32>(0, 3).wrapping_add(1));
        }
    };
    libc::printf(
        c"%d ".as_ptr() as *const libc::c_char,
        (b.__bits0.bits::<u32>(0, 3) as i32),
    );
    match ({}, &mut (b.__bits0)) {
        (_, __tmp_11) => {
            (*__tmp_11).set_bits::<u32>(0, 3, (*__tmp_11).bits::<u32>(0, 3).wrapping_sub(1));
        }
    };
    libc::printf(
        c"%d ".as_ptr() as *const libc::c_char,
        (b.__bits0.bits::<u32>(0, 3) as i32),
    );
    libc::printf(
        c"%d %d ".as_ptr() as *const libc::c_char,
        (match ({}, &mut (b.__bits0)) {
            (_, __tmp_12) => {
                let __old = (*__tmp_12).bits::<u32>(0, 3);
                (*__tmp_12).set_bits::<u32>(0, 3, (*__tmp_12).bits::<u32>(0, 3).wrapping_add(1));
                __old
            }
        }),
        (b.__bits0.bits::<i32>(3, 5)),
    );
    libc::printf(
        c"%d\n".as_ptr() as *const libc::c_char,
        (match ({}, &mut (b.__bits0)) {
            (_, __tmp_13) => {
                (*__tmp_13).set_bits::<u32>(0, 3, (*__tmp_13).bits::<u32>(0, 3).wrapping_add(1));
                (*__tmp_13).bits::<u32>(0, 3)
            }
        } as i32),
    );
    match ({ 13 }, &mut (b.__bits0)) {
        (__tmp_14, __tmp_15) => {
            (*__tmp_15).set_bits::<u32>(
                0,
                3,
                (((*__tmp_15).bits::<u32>(0, 3) as i32) + __tmp_14) as u32,
            );
        }
    };
    match ({ 3 }, &mut (b.__bits0)) {
        (__tmp_16, __tmp_17) => {
            (*__tmp_17).set_bits::<i32>(3, 5, (*__tmp_17).bits::<i32>(3, 5) * __tmp_16);
        }
    };
    match ({ !0_u64 }, &mut (b.__bits0)) {
        (__tmp_18, __tmp_19) => {
            (*__tmp_19).set_bits::<u64>(9, 40, __tmp_18);
        }
    };
    match ({ 2_u64 }, &mut (b.__bits0)) {
        (__tmp_20, __tmp_21) => {
            (*__tmp_21).set_bits::<u64>(
                9,
                40,
                (*__tmp_21).bits::<u64>(9, 40).wrapping_add(__tmp_20),
            );
        }
    };
    match ({ 255_u8 }, &mut (b.__bits0)) {
        (__tmp_22, __tmp_23) => {
            (*__tmp_23).set_bits::<u8>(49, 4, __tmp_22);
        }
    };
    match ({ 1 }, &mut (b.__bits0)) {
        (__tmp_24, __tmp_25) => {
            (*__tmp_25).set_bits::<u8>(
                49,
                4,
                (((*__tmp_25).bits::<u8>(49, 4) as i32) << __tmp_24) as u8,
            );
        }
    };
    match ({ 3_i8 }, &mut (b.__bits0)) {
        (__tmp_26, __tmp_27) => {
            (*__tmp_27).set_bits::<i8>(53, 3, __tmp_26);
        }
    };
    match ({}, &mut (b.__bits0)) {
        (_, __tmp_28) => {
            (*__tmp_28).set_bits::<i8>(53, 3, (*__tmp_28).bits::<i8>(53, 3).wrapping_add(1));
        }
    };
    libc::printf(
        c"%d %d %llu %d %d\n".as_ptr() as *const libc::c_char,
        (b.__bits0.bits::<u32>(0, 3) as i32),
        (b.__bits0.bits::<i32>(3, 5)),
        (b.__bits0.bits::<u64>(9, 40)),
        (b.__bits0.bits::<u8>(49, 4) as i32),
        (b.__bits0.bits::<i8>(53, 3) as i32),
    );
    let mut p: *mut Bits = (&mut b as *mut Bits);
    match (
        {
            (match ({ 12 }, &mut ((*p).__bits0)) {
                (__tmp_29, __tmp_30) => {
                    (*__tmp_30).set_bits::<i32>(3, 5, __tmp_29);
                    (*__tmp_30).bits::<i32>(3, 5)
                }
            } as u32)
        },
        &mut ((*p).__bits0),
    ) {
        (__tmp_31, __tmp_32) => {
            (*__tmp_32).set_bits::<u32>(0, 3, __tmp_31);
        }
    };
    match ({ 5 }, &mut ((*p).__bits0)) {
        (__tmp_33, __tmp_34) => {
            (*__tmp_34).set_bits::<u32>(
                0,
                3,
                (((*__tmp_34).bits::<u32>(0, 3) as i32) ^ __tmp_33) as u32,
            );
        }
    };
    match ({}, &mut ((*p).__bits0)) {
        (_, __tmp_35) => {
            (*__tmp_35).set_bits::<i32>(3, 5, (*__tmp_35).bits::<i32>(3, 5).wrapping_sub(1));
        }
    };
    match ({}, &mut ((*p).__bits0)) {
        (_, __tmp_36) => {
            (*__tmp_36).set_bits::<i32>(3, 5, (*__tmp_36).bits::<i32>(3, 5).wrapping_sub(1));
        }
    };
    libc::printf(
        c"%d %d\n".as_ptr() as *const libc::c_char,
        ((*p).__bits0.bits::<u32>(0, 3) as i32),
        ((*p).__bits0.bits::<i32>(3, 5)),
    );
    let mut i: Bits = Bits {
        __bits0: [0u8; 8]
            .with_bits::<u32>(0, 3, ((10_u32) & (7_u32)))
            .with_bits::<i32>(3, 5, 3)
            .with_bits::<bool>(8, 1, false)
            .with_bits::<u64>(9, 40, 5_u64)
            .with_bits::<u8>(49, 4, 6_u8)
            .with_bits::<i8>(53, 3, 1_i8),
        g: 4,
    };
    match ({ 6 }, &mut (i.__bits0)) {
        (__tmp_37, __tmp_38) => {
            (*__tmp_38).set_bits::<u32>(
                0,
                3,
                (((*__tmp_38).bits::<u32>(0, 3) as i32) - __tmp_37) as u32,
            );
        }
    };
    libc::printf(
        c"%d %d\n".as_ptr() as *const libc::c_char,
        (i.__bits0.bits::<u32>(0, 3) as i32),
        (i.g),
    );
    object!(x, Init::constructor_1(nine));
    libc::printf(
        c"%d %d\n".as_ptr() as *const libc::c_char,
        (x.__bits0.bits::<u32>(0, 3) as i32),
        (x.__bits0.bits::<i32>(3, 4)),
    );
    let mut l: Bits = Bits {
        __bits0: [0u8; 8]
            .with_bits::<u32>(0, 3, (nine as u32))
            .with_bits::<i32>(3, 5, 0_i32)
            .with_bits::<bool>(8, 1, false)
            .with_bits::<u64>(9, 40, 0_u64)
            .with_bits::<u8>(49, 4, 0_u8)
            .with_bits::<i8>(53, 3, 0_i8),
        g: 0_i32,
    };
    libc::printf(
        c"%d\n".as_ptr() as *const libc::c_char,
        (l.__bits0.bits::<u32>(0, 3) as i32),
    );
    let mut n: i32 = 0;
    match (
        { 12_u32 },
        &mut ((*((side_1(LvalueRef::bind(&mut n))).as_ptr() as *mut Bits)).__bits0),
    ) {
        (__tmp_39, __tmp_40) => {
            (*__tmp_40).set_bits::<u32>(0, 3, __tmp_39);
        }
    };
    match (
        {},
        &mut ((*((side_1(LvalueRef::bind(&mut n))).as_ptr() as *mut Bits)).__bits0),
    ) {
        (_, __tmp_41) => {
            (*__tmp_41).set_bits::<u32>(0, 3, (*__tmp_41).bits::<u32>(0, 3).wrapping_add(1));
        }
    };
    match (
        { 8 },
        &mut ((*((side_1(LvalueRef::bind(&mut n))).as_ptr() as *mut Bits)).__bits0),
    ) {
        (__tmp_42, __tmp_43) => {
            (*__tmp_43).set_bits::<u32>(
                0,
                3,
                (((*__tmp_43).bits::<u32>(0, 3) as i32) | __tmp_42) as u32,
            );
        }
    };
    libc::printf(
        c"%d %d\n".as_ptr() as *const libc::c_char,
        (n),
        ((*std::cell::LazyCell::force_mut(&mut *&raw mut glob_0))
            .__bits0
            .bits::<u32>(0, 3) as i32),
    );
    match ({ 6_u32 }, &mut (b.__bits0)) {
        (__tmp_44, __tmp_45) => {
            (*__tmp_45).set_bits::<u32>(0, 3, __tmp_44);
        }
    };
    'loop_: while (b.__bits0.bits::<u32>(0, 3) != 0) {
        'for_body: {
            libc::printf(
                c"%d".as_ptr() as *const libc::c_char,
                (b.__bits0.bits::<u32>(0, 3) as i32),
            );
        }
        match ({}, &mut (b.__bits0)) {
            (_, __tmp_46) => {
                (*__tmp_46).set_bits::<u32>(0, 3, (*__tmp_46).bits::<u32>(0, 3).wrapping_add(1));
            }
        };
    }
    libc::printf(c"\n".as_ptr() as *const libc::c_char);
    0
}
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const glob_0);
}
