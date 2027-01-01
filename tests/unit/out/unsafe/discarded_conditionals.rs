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
pub struct cpu_set_t {
    pub __bits: [u64; 16],
}
pub unsafe fn v1_0() {
    let mut c: cpu_set_t = <cpu_set_t>::default();
    let mut __do_while = true;
    'loop_: while __do_while || (false) {
        __do_while = false;
        {
            let mut __tmp_0 = { (&mut c as *mut cpu_set_t) as *mut ::libc::c_void };
            let byte_0 = (__tmp_0) as *mut u8;
            for offset in 0..(::std::mem::size_of::<cpu_set_t>()) {
                *byte_0.offset(offset as isize) = ('\0' as i32) as u8;
            }
            (__tmp_0)
        };
    }
    ({
        let mut __cpu: usize = (3) as usize;
        if ((__cpu).wrapping_div(8_usize)) < (::std::mem::size_of::<cpu_set_t>()) {
            (*(((*(&mut c as *mut cpu_set_t)).__bits).as_mut_ptr()).offset(
                (((__cpu) as u64).wrapping_div(
                    ((8_usize).wrapping_mul(::std::mem::size_of::<u64>() as usize)) as u64,
                )) as isize,
            )) |= (1 as u64)
                << (((__cpu) as u64).wrapping_rem(
                    ((8_usize).wrapping_mul(::std::mem::size_of::<u64>() as usize)) as u64,
                ));
        } else {
        }
    });
    libc::printf(
        (c"%d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        __sched_cpucount_foreign(
            ::std::mem::size_of::<cpu_set_t>(),
            (&raw mut c as *mut cpu_set_t).cast_const(),
        ),
    );
}
pub unsafe fn v2_1() {
    let mut a: i32 = 1;
    let mut b: i32 = 2;
    {
        if a != 0 {
            b |= 4;
        } else {
        }
    };
    {
        let mut z: i32 = 3;
        if a != 0 {
            b += z;
        } else {
        }
    };
    &({
        if a != 0 {
            b += 1;
        } else {
        }
    });
    libc::printf(
        (c"%d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        b,
    );
}
pub unsafe fn v3_2() {
    let mut a: i32 = 1;
    let mut b: i32 = 2;
    let mut c: i32 = {
        if a != 0 {
            {
                b |= 4;
                b
            }
        } else {
            0
        }
    };
    let mut d: i64 = {
        let mut z: i32 = 1;
        if !(a != 0) {
            0
        } else {
            {
                b += z;
                b
            }
        }
    } as i64;
    {
        if a != 0 {
            b = 1;
        } else {
        }
    };
    'loop_: while (b) < (5) {
        'for_body: {
            c.postfix_inc();
        }
        {
            if a != 0 {
                b.prefix_inc();
            } else {
            }
        };
    }
    libc::printf(
        (c"%d %ld %d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        c,
        d,
        b,
    );
}
pub unsafe fn v4_3() {
    let mut a: i32 = 1;
    let mut b: i32 = 2;
    if a != 0 {
        b = 7;
    } else {
    };
    if a != 0 {
        {
            if a != 0 {
                b = 7;
            } else {
            }
        };
    } else {
        {
            0
        };
    }
    {
        a;
        {
            if a != 0 {
                b.postfix_inc();
            } else {
            }
        }
    };
    if a != 0 {
        {
            if a != 0 {
                b.postfix_inc();
            } else {
            }
        };
    } else {
    };
    libc::printf(
        (c"%d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        b,
    );
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    v1_0();
    v2_1();
    v3_2();
    v4_3();
    0
}
::libcc2rs::foreign_function_unsafe!(__sched_cpucount_foreign = __sched_cpucount(a0: usize , a1: *const cpu_set_t , ) -> i32 );
pub unsafe fn __cpp2rust_init_globals() {}
