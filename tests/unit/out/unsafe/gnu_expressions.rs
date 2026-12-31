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
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct flex {
    pub n: i32,
    pub data: [i32; 0],
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct zero {
    pub n: i32,
    pub data: [i32; 0],
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub union num {
    pub i: i32,
    pub f: f32,
}
pub static mut counter_0: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0_i32 });
pub unsafe fn before_1() {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut counter_0)) = 100;
}
pub unsafe fn classify_2(mut c: i32) -> i32 {
    'switch: {
        match { c } {
            __v if __v >= ('a' as i32) && __v <= ('z' as i32) => {
                return 1;
            }
            __v if __v >= ('A' as i32) && __v <= ('Z' as i32) => {
                return 2;
            }
            __v if __v >= ('0' as i32) && __v <= ('9' as i32) => {
                return 3;
            }
            _ => {
                return 0;
            }
        }
    };
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn kr_3(mut a: i32, mut b: libc::c_char) -> i32 {
    return ((a) + (b as i32));
}
pub unsafe fn sum_4(mut n: i32, mut m: i32, mut a: *mut f64) -> f64 {
    let mut s: f64 = 0_f64;
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (n)) {
            'for_body: {
                {
                    let mut j: i32 = 0;
                    'loop_: while ((j) < (m)) {
                        'for_body: {
                            s += (*(a.offset(((i as i64) * (m as i64)) as isize))
                                .offset((j) as isize));
                        }
                        j.prefix_inc();
                    }
                }
            }
            i.prefix_inc();
        }
    }
    return s;
}
pub unsafe fn next_5() -> i32 {
    return (*(*std::cell::LazyCell::force_mut(&mut *&raw mut counter_0)).prefix_inc());
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    let __frame = ::libcc2rs::Frame::default();
    libc::printf(
        (c"%d %d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (*std::cell::LazyCell::force_mut(&mut *&raw mut counter_0)),
        ({
            let mut _a: i32 = (3);
            let mut _b: i32 = (next_5());
            if ((_a) > (_b)) { _a } else { _b }
        }),
    );
    let mut table: [i32; 6] = [7, 7, 7, 7, 0_i32, 1];
    libc::printf(
        (c"%zu %d %d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (((::std::mem::size_of::<[i32; 6]>() as usize)
            .wrapping_div((::std::mem::size_of::<i32>() as usize)) as usize)
            .wrapping_add(
                ((0_usize).wrapping_mul((::std::mem::size_of::<[libc::c_char; 1]>() as usize))
                    as usize),
            )),
        (table[(2) as usize]),
        (table[(4) as usize]),
    );
    libc::printf(
        (c"%s %s %s %s\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (c"int".as_ptr().cast_mut()),
        (c"double".as_ptr().cast_mut()),
        (c"char *".as_ptr().cast_mut()),
        (c"other".as_ptr().cast_mut()),
    );
    libc::printf(
        (c"%d%d%d%d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (classify_2(('q' as i32))),
        (classify_2(('Q' as i32))),
        (classify_2(('5' as i32))),
        (classify_2(('-' as i32))),
    );
    libc::printf(
        (c"%d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (kr_3(1, (('A' as i32) as libc::c_char))),
    );
    let mut n: i32 = 2;
    let mut m: i32 = 3;
    let mut vla: Box<[f64]> = (0..((n as i64) * (m as i64)))
        .map(|_| 0_f64)
        .collect::<Box<[f64]>>();
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (n)) {
            'for_body: {
                {
                    let mut j: i32 = 0;
                    'loop_: while ((j) < (m)) {
                        'for_body: {
                            (*(vla.as_mut_ptr().offset(((i as i64) * (m as i64)) as isize))
                                .offset((j) as isize)) = ((((i) * (m)) + (j)) as f64);
                        }
                        j.prefix_inc();
                    }
                }
            }
            i.prefix_inc();
        }
    }
    libc::printf(
        (c"%g %zu %zu\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (sum_4(n, m, (vla.as_mut_ptr() as *mut f64))),
        ((((n as i64) * (m as i64)) as usize)
            .wrapping_mul((::std::mem::size_of::<f64>() as usize))),
        (((m as i64) as usize).wrapping_mul((::std::mem::size_of::<f64>() as usize))),
    );
    let mut pv: *mut f64 = (vla.as_mut_ptr() as *mut f64);
    libc::printf(
        (c"%g\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (*(pv.offset(((1_i64) * (m as i64)) as isize)).offset((2) as isize)),
    );
    let mut s: *mut libc::c_char = (__frame.alloca_unsafe(8_usize) as *mut libc::c_char);
    libc::strcpy((s), ((c"alloca".as_ptr().cast_mut()).cast_const()));
    libc::puts(((s).cast_const()));
    let mut k: i32 = {
        let __tmp_0 = next_5();
        if (__tmp_0 != 0) { __tmp_0 } else { 5 }
    };
    let mut l: i32 = if (0 != 0) { 0 } else { 6 };
    libc::printf(
        (c"%d %d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (k),
        (l),
    );
    let mut u: num = num { f: 1_f32 };
    libc::printf(
        (c"%#x\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (u.i),
    );
    let mut fl: *mut flex = (c_malloc(
        ((::std::mem::size_of::<flex>() as usize).wrapping_add(
            ((3_usize).wrapping_mul((::std::mem::size_of::<i32>() as usize)) as usize),
        )),
    ) as *mut flex);
    (*fl).n = 3;
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (3)) {
            'for_body: {
                (*(*fl).data.as_mut_ptr().add((i) as usize)) = i;
            }
            i.prefix_inc();
        }
    }
    libc::printf(
        (c"%d %zu\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (*(*fl).data.as_mut_ptr().add((2) as usize)),
        (::std::mem::size_of::<zero>()),
    );
    c_free((fl as *mut ::libc::c_void));
    let mut big: i128 = ((1 as i128) << (100));
    libc::printf(
        (c"%llx %d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (((big) >> (64)) as u64),
        ((1_u64).leading_zeros() as i32),
    );
    {
        goto_block!({
            '__entry: {
                {
                    let mut i: i32 = 0;
                    'loop_: while true {
                        'for_body: {
                            if ((i) == (3)) {
                                goto!('out);
                            }
                        }
                        i.prefix_inc();
                    }
                }
            }
            'out: {
                libc::puts(((c"out".as_ptr().cast_mut()).cast_const()));
            }
        });
    }
    let mut x: i32 = 5;
    x = (({
        x.postfix_inc();
        x
    }) + ({
        let mut y: i32 = x;
        ((y) * (2))
    }));
    libc::printf(
        (c"%d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (x),
    );
    libc::printf(
        (c"%s\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (c"main".as_ptr()),
    );
    libc::printf(
        (c"%d %d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        ((255_u32).count_ones() as i32),
        ((((x) > (1)) as i32) as i64),
    );
    let mut over: i32 = 0_i32;
    libc::printf(
        (c"%d".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (::libcc2rs::add_overflow_unsafe(2147483647, 1, (&mut over as *mut i32)) as i32),
    );
    libc::printf(
        (c" %d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (over),
    );
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {
    before_1();
    std::cell::LazyCell::force(&*&raw const counter_0);
}
