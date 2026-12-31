#![allow(unsafe_op_in_unsafe_fn)]
extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::unsafe_model::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
pub unsafe fn into_loop_0(mut n: i32) -> i32 {
    let mut i: i32 = 0_i32;
    let mut s: i32 = 0_i32;
    goto_block!({
        '__entry: {
            i = 0;
            s = 0;
            if ((n) > (5)) {
                goto!('mid);
            }
            i = 0;
        }
        '__l0: {
            if !((i) < (n)) {
                goto!('__l2);
            }
            s += 1;
        }
        'mid: {
            s += 10;
            if ((s) > (100)) {
                goto!('__l2);
            }
            if ((i) == (2)) {
                goto!('__l1);
            }
            s += 1000;
        }
        '__l1: {
            i.postfix_inc();
            goto!('__l0);
        }
        '__l2: {
            return s;
        }
    });
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn into_if_1(mut a: i32) -> i32 {
    let mut r: i32 = 0_i32;
    goto_block! ( { '__entry: { r = 0 ;
;
;
if ( ( ( a ) == ( 1 ) ) ) { goto!('in) ;
} if ! ( ( ( ( a ) == ( 2 ) ) ) ) { goto!('__l3); } r = 5 ;
} 'in: { r += 7 ;
goto!('__l4); } '__l3: { { r = 100 ;
goto!('in2) ;
} } '__l4: { r .postfix_inc() ;
if ! ( ( ( ( r ) < ( 0 ) ) ) ) { goto!('__l5); } } 'in2: { r += 2 ;
} '__l5: { return r ;
} } );
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn into_while_2(mut n: i32) -> i32 {
    let mut x: i32 = 0_i32;
    goto_block!({
        '__entry: {
            x = n;
            goto!('test);
        }
        '__l6: {
            if !((x) > (0)) {
                goto!('__l7);
            }
            libc::printf(
                (c"w%d ".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
                (x),
            );
            x -= 2;
        }
        'test: {
            if ((x) == (5)) {
                x.postfix_dec();
                goto!('test);
            }
            libc::printf(
                (c"t%d ".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
                (x),
            );
            goto!('__l6);
        }
        '__l7: {
            return x;
        }
    });
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn range_3(mut c: i32) -> i32 {
    'switch: {
        match { c } {
            __v if __v >= ('a' as i32) && __v <= ('f' as i32) => {
                return (((c) - ('a' as i32)) + (10));
            }
            __v if __v >= ('0' as i32) && __v <= ('9' as i32) => {
                return ((c) - ('0' as i32));
            }
            _ => {
                return -1_i32;
            }
        }
    };
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn shadow_4(mut x: i32) -> i32 {
    let mut t_8: i32 = 0_i32;
    let mut t_9: i32 = 0_i32;
    goto_block!({
        '__entry: {
            t_8 = 1;
            if (x != 0) {
                goto!('l);
            }
            t_9 = 50;
        }
        'l: {
            t_9 = 7;
            x += t_9;
            {
                let mut t: i32 = 3;
                x += t;
            }
            return (((x) * (100)) + (t_8));
        }
    });
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn before_5(mut v: i32) -> i32 {
    let mut y: i32 = 0_i32;
    let mut z: i32 = 0_i32;
    goto_block!({
        '__entry: {
            match { v } {
                __v if __v == 0 => {
                    goto!('__l11);
                }
                __v if __v == 1 => {
                    goto!('__l12);
                }
                _ => {
                    goto!('__l10);
                }
            }
            y = 3;
        }
        '__l11: {
            z = 4;
            y = 1;
            goto!('__l10);
        }
        '__l12: {
            y = 2;
            z = y;
            y += z;
        }
        '__l10: {}
    });
    return if ((v) < (2)) { y } else { 0 };
}
pub unsafe fn nosw_6(mut v: i32) -> i32 {
    goto_block!({
        '__entry: {
            match { v } {
                __v if __v == 3 => {
                    goto!('__l14);
                }
                _ => {
                    goto!('__l13);
                }
            }
        }
        '__l14: {
            return 1;
        }
        '__l13: {}
    });
    return 0;
}
pub unsafe fn sendn_7(mut to: *mut libc::c_char, mut from: *const libc::c_char, mut count: i32) {
    let mut n: i32 = (((count) + (7)) / (8));
    goto_block!({
        '__entry: {
            match { ((count) % (8)) } {
                __v if __v == 0 => {
                    goto!('__l16);
                }
                __v if __v == 7 => {
                    goto!('__l17);
                }
                __v if __v == 6 => {
                    goto!('__l18);
                }
                __v if __v == 5 => {
                    goto!('__l19);
                }
                __v if __v == 4 => {
                    goto!('__l20);
                }
                __v if __v == 3 => {
                    goto!('__l21);
                }
                __v if __v == 2 => {
                    goto!('__l22);
                }
                __v if __v == 1 => {
                    goto!('__l23);
                }
                _ => {
                    goto!('__l15);
                }
            }
        }
        '__l16: {}
        '__l24: {
            (*to.postfix_inc()) = (*from.postfix_inc());
        }
        '__l17: {
            (*to.postfix_inc()) = (*from.postfix_inc());
        }
        '__l18: {
            (*to.postfix_inc()) = (*from.postfix_inc());
        }
        '__l19: {
            (*to.postfix_inc()) = (*from.postfix_inc());
        }
        '__l20: {
            (*to.postfix_inc()) = (*from.postfix_inc());
        }
        '__l21: {
            (*to.postfix_inc()) = (*from.postfix_inc());
        }
        '__l22: {
            (*to.postfix_inc()) = (*from.postfix_inc());
        }
        '__l23: {
            (*to.postfix_inc()) = (*from.postfix_inc());
        }
        '__l25: {
            if !((*n.prefix_dec()) > (0)) {
                goto!('__l26);
            };
            goto!('__l24);
        }
        '__l26: {}
        '__l15: {}
    });
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct co {
    pub state: i32,
    pub i: i32,
}
pub unsafe fn gen_8(mut c: *mut co) -> i32 {
    goto_block!({
        '__entry: {
            match { (*c).state } {
                __v if __v == 0 => {
                    goto!('__l28);
                }
                __v if __v == 1 => {
                    goto!('__l29);
                }
                __v if __v == 2 => {
                    goto!('__l30);
                }
                _ => {
                    goto!('__l27);
                }
            }
        }
        '__l28: {
            (*c).i = 0;
        }
        '__l31: {
            if !(((*c).i) < (3)) {
                goto!('__l33);
            }
            (*c).state = 1;
            return (*c).i;
        }
        '__l29: {}
        '__l32: {
            (*c).i.postfix_inc();
            goto!('__l31);
        }
        '__l33: {
            (*c).state = 2;
        }
        '__l30: {}
        '__l27: {}
    });
    return -1_i32;
}
pub unsafe fn inner_9(mut k: i32) -> i32 {
    let mut r: i32 = 0;
    {
        let mut j: i32 = 0;
        'loop_: while ((j) < (4)) {
            'for_body: {
                goto_block!({
                    '__entry: {
                        match { k } {
                            __v if __v == 1 => {
                                goto!('__l35);
                            }
                            __v if __v == 2 => {
                                goto!('__l36);
                            }
                            __v if __v == 3 => {
                                goto!('__l37);
                            }
                            _ => {
                                goto!('__l38);
                            }
                        }
                    }
                    '__l35: {}
                    '__l39: {
                        if !((r) < (100)) {
                            goto!('__l40);
                        }
                        r += 9;
                        if (((r) % (2)) != 0) {
                            goto!('__l39);
                        }
                        if ((r) > (40)) {
                            goto!('__l40);
                        }
                    }
                    '__l36: {
                        r += 4;
                        goto!('__l39);
                    }
                    '__l40: {
                        goto!('__l34);
                    }
                    '__l37: {
                        if ((j) == (2)) {
                            break 'for_body;
                        }
                    }
                    '__l38: {
                        r += j;
                    }
                    '__l34: {}
                });
            }
            j.postfix_inc();
        }
    }
    return r;
}
pub unsafe fn in_switch_10(mut v: i32) -> i32 {
    let mut n: i32 = 0_i32;
    goto_block!({
        '__entry: {
            n = 0;
        }
        'again: {
            match { v } {
                __v if __v == 1 => {
                    goto!('__l42);
                }
                __v if __v == 2 => {
                    goto!('__l43);
                }
                __v if __v == 3 => {
                    goto!('__l44);
                }
                __v if __v == 4 => {
                    goto!('__l45);
                }
                _ => {
                    goto!('__l41);
                }
            }
        }
        '__l42: {
            n += 1;
            v = 2;
            goto!('again);
        }
        '__l43: {
            n += 10;
            goto!('deep);
        }
        '__l44: {
            n += 100;
        }
        'deep: {
            n += 1000;
            goto!('__l41);
        }
        '__l45: {
            goto!('done);
        }
        '__l41: {
            n += 5;
        }
        'done: {
            return n;
        }
    });
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn unused_11(mut x: i32) -> i32 {
    if (x != 0) {
        x.postfix_inc();
    };
    return x;
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (9)) {
            'for_body: {
                libc::printf(
                    (c"%d %d %d %d %d %d | ".as_ptr().cast_mut()).cast_const()
                        as *const libc::c_char,
                    (into_loop_0(i)),
                    (into_if_1(i)),
                    (shadow_4(i)),
                    (before_5(i)),
                    (nosw_6(i)),
                    (into_while_2(i)),
                );
            }
            i.postfix_inc();
        }
    }
    libc::printf(
        (c"\n%d %d %d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (range_3(('c' as i32))),
        (range_3(('7' as i32))),
        (range_3(('z' as i32))),
    );
    let mut b: [libc::c_char; 32] = [(0 as libc::c_char); 32];
    sendn_7(
        b.as_mut_ptr(),
        (c"hello duff device!".as_ptr().cast_mut()).cast_const(),
        19,
    );
    libc::printf(
        (c"%s\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (b.as_mut_ptr()),
    );
    let mut c: co = co { state: 0, i: 0 };
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (5)) {
            'for_body: {
                libc::printf(
                    (c"%d ".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
                    (gen_8((&mut c as *mut co))),
                );
            }
            i.postfix_inc();
        }
    }
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (5)) {
            'for_body: {
                libc::printf(
                    (c"%d %d ".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
                    (inner_9(i)),
                    (in_switch_10(i)),
                );
            }
            i.postfix_inc();
        }
    }
    libc::printf(
        (c"%d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (unused_11(2)),
    );
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
