#![allow(unsafe_op_in_unsafe_fn)]
extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::unsafe_model::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
pub unsafe fn f_0() -> i32 {
    let mut j: i32 = 0_i32;
    let mut k: i32 = 0_i32;
    let mut i: i32 = 0_i32;
    goto_block!({
        '__entry: {
            j = 0;
            k = 0;
            i = 0;
        }
        'l: {
            if j != 0 {
                return ((i) * (10)) + (k);
            }
            {
                let mut __value = 0_i32;
                goto_block!({
                    '__entry: {
                        k = 0;
                    }
                    'l: {
                        if (*k.prefix_inc()) <= (2) {
                            goto!('l);
                        }
                        __value = *i.prefix_inc();
                    }
                });
                __value
            };
            if (i) > (3) {
                return -1_i32;
            }
            j = 1;
            goto!('l);
        }
    });
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn g_1(mut n: i32) -> i32 {
    let mut s: i32 = 0_i32;
    goto_block!({
        '__entry: {
            s = 0;
            {
                let mut q: i32 = 0;
                'loop_: while (q) < (n) {
                    'for_body: {
                        s += {
                            let mut __value = 0_i32;
                            let mut r: i32 = 0_i32;
                            goto_block!({
                                '__entry: {
                                    r = 0;
                                    {
                                        let mut i: i32 = 0;
                                        'loop_: while (i) < (5) {
                                            'for_body: {
                                                {
                                                    let mut j: i32 = 0;
                                                    'loop_: while (j) < (5) {
                                                        'for_body: {
                                                            if ((i) * (j)) == (q) {
                                                                r = (i) + (j);
                                                                goto!('out_509);
                                                            }
                                                        }
                                                        j.prefix_inc();
                                                    }
                                                }
                                            }
                                            i.prefix_inc();
                                        }
                                    }
                                }
                                'out_509: {
                                    __value = r;
                                }
                            });
                            __value
                        };
                    }
                    q.prefix_inc();
                }
            }
        }
        'out: {
            if (s) < (20) {
                s += 7;
                goto!('out);
            }
            return s;
        }
    });
    panic!("ub: non-void function does not return a value")
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    libc::printf(
        c"%d %d %d\n".as_ptr() as *const libc::c_char,
        f_0(),
        g_1(3),
        g_1(9),
    );
    0
}
pub unsafe fn __cpp2rust_init_globals() {}
