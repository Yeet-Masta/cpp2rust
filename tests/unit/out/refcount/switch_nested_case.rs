extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
pub fn copy_0(mut n: i32) -> i32 {
    let mut c: i32 = 0;
    let mut k: i32 = ((n + 3) / 4);
    goto_block!({
        '__entry: {
            match { (n % 4) } {
                __v if __v == 0 => {
                    goto!('__l1);
                }
                __v if __v == 3 => {
                    goto!('__l2);
                }
                __v if __v == 2 => {
                    goto!('__l3);
                }
                __v if __v == 1 => {
                    goto!('__l4);
                }
                _ => {
                    goto!('__l0);
                }
            }
        }
        '__l1: {}
        '__l5: {
            c.postfix_inc();
        }
        '__l2: {
            c.postfix_inc();
        }
        '__l3: {
            c.postfix_inc();
        }
        '__l4: {
            c.postfix_inc();
        }
        '__l6: {
            if !((*k.prefix_dec()) > 0) {
                goto!('__l7);
            };
            goto!('__l5);
        }
        '__l7: {}
        '__l0: {}
    });
    return c;
}
pub fn nest_1(mut x: i32) -> i32 {
    let mut r: i32 = 0;
    goto_block!({
        '__entry: {
            match { x } {
                __v if __v == 1 => {
                    goto!('__l9);
                }
                __v if __v == 2 => {
                    goto!('__l10);
                }
                __v if __v == 3 => {
                    goto!('__l11);
                }
                __v if __v == 4 => {
                    goto!('__l12);
                }
                _ => {
                    goto!('__l13);
                }
            }
        }
        '__l9: {
            if !(r != 0) {
                goto!('__l14);
            }
        }
        '__l10: {
            r += 5;
        }
        '__l14: {
            r.postfix_inc();
            goto!('__l8);
        }
        '__l11: {
            r = 9;
        }
        '__l12: {
            r.postfix_inc();
        }
        '__l13: {
            r += 100;
        }
        '__l8: {}
    });
    return r;
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    {
        let mut i: i32 = 1;
        'loop_: while (i < 9) {
            'for_body: {
                printf!(b"%d ", ({ copy_0(i,) }));
            }
            i.postfix_inc();
        }
    }
    {
        let mut i: i32 = 0;
        'loop_: while (i < 5) {
            'for_body: {
                printf!(b"%d ", ({ nest_1(i,) }));
            }
            i.postfix_inc();
        }
    }
    printf!(b"\n");
    0
}
pub fn __cpp2rust_init_globals() {}
