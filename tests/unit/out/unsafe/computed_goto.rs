#![allow(unsafe_op_in_unsafe_fn)]
extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::unsafe_model::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
pub type anon_0 = u32;
pub const anon_0_PUSH: anon_0 = 0;
pub const anon_0_ADD: anon_0 = 1;
pub const anon_0_MUL: anon_0 = 2;
pub const anon_0_DUP: anon_0 = 3;
pub const anon_0_JNZ: anon_0 = 4;
pub const anon_0_DEC: anon_0 = 5;
pub const anon_0_PRINT: anon_0 = 6;
pub const anon_0_HALT: anon_0 = 7;
pub unsafe fn run_1(mut code: *const i32) -> i32 {
    let mut stack: [i32; 16] = [0_i32; 16];
    let mut sp: *mut i32 = std::ptr::null_mut();
    let mut pc: *const i32 = std::ptr::null();
    goto_block!({
        '__entry: {
            sp = stack.as_mut_ptr();
            pc = code;
            'switch: {
                match {
                    (((*std::cell::LazyCell::force_mut(&mut *&raw mut table_2))
                        [(*pc.postfix_inc()) as usize])
                        .cast_const() as u64)
                } {
                    __v if __v == 1_u64 => {
                        goto!('push);
                    }
                    __v if __v == 2_u64 => {
                        goto!('add);
                    }
                    __v if __v == 3_u64 => {
                        goto!('mul);
                    }
                    __v if __v == 4_u64 => {
                        goto!('dup);
                    }
                    __v if __v == 5_u64 => {
                        goto!('jnz);
                    }
                    __v if __v == 6_u64 => {
                        goto!('dec);
                    }
                    __v if __v == 7_u64 => {
                        goto!('print);
                    }
                    __v if __v == 8_u64 => {
                        goto!('halt);
                    }
                    _ => {}
                }
            };
        }
        'push: {
            (*sp.postfix_inc()) = (*pc.postfix_inc());
            'switch: {
                match {
                    (((*std::cell::LazyCell::force_mut(&mut *&raw mut table_2))
                        [(*pc.postfix_inc()) as usize])
                        .cast_const() as u64)
                } {
                    __v if __v == 1_u64 => {
                        goto!('push);
                    }
                    __v if __v == 2_u64 => {
                        goto!('add);
                    }
                    __v if __v == 3_u64 => {
                        goto!('mul);
                    }
                    __v if __v == 4_u64 => {
                        goto!('dup);
                    }
                    __v if __v == 5_u64 => {
                        goto!('jnz);
                    }
                    __v if __v == 6_u64 => {
                        goto!('dec);
                    }
                    __v if __v == 7_u64 => {
                        goto!('print);
                    }
                    __v if __v == 8_u64 => {
                        goto!('halt);
                    }
                    _ => {}
                }
            };
        }
        'add: {
            sp.prefix_dec();
            (*sp.offset((-1_i32) as isize)) += (*sp);
            'switch: {
                match {
                    (((*std::cell::LazyCell::force_mut(&mut *&raw mut table_2))
                        [(*pc.postfix_inc()) as usize])
                        .cast_const() as u64)
                } {
                    __v if __v == 1_u64 => {
                        goto!('push);
                    }
                    __v if __v == 2_u64 => {
                        goto!('add);
                    }
                    __v if __v == 3_u64 => {
                        goto!('mul);
                    }
                    __v if __v == 4_u64 => {
                        goto!('dup);
                    }
                    __v if __v == 5_u64 => {
                        goto!('jnz);
                    }
                    __v if __v == 6_u64 => {
                        goto!('dec);
                    }
                    __v if __v == 7_u64 => {
                        goto!('print);
                    }
                    __v if __v == 8_u64 => {
                        goto!('halt);
                    }
                    _ => {}
                }
            };
        }
        'mul: {
            sp.prefix_dec();
            (*sp.offset((-1_i32) as isize)) *= (*sp);
            'switch: {
                match {
                    (((*std::cell::LazyCell::force_mut(&mut *&raw mut table_2))
                        [(*pc.postfix_inc()) as usize])
                        .cast_const() as u64)
                } {
                    __v if __v == 1_u64 => {
                        goto!('push);
                    }
                    __v if __v == 2_u64 => {
                        goto!('add);
                    }
                    __v if __v == 3_u64 => {
                        goto!('mul);
                    }
                    __v if __v == 4_u64 => {
                        goto!('dup);
                    }
                    __v if __v == 5_u64 => {
                        goto!('jnz);
                    }
                    __v if __v == 6_u64 => {
                        goto!('dec);
                    }
                    __v if __v == 7_u64 => {
                        goto!('print);
                    }
                    __v if __v == 8_u64 => {
                        goto!('halt);
                    }
                    _ => {}
                }
            };
        }
        'dup: {
            (*sp.offset((0) as isize)) = (*sp.offset((-1_i32) as isize));
            sp.prefix_inc();
            'switch: {
                match {
                    (((*std::cell::LazyCell::force_mut(&mut *&raw mut table_2))
                        [(*pc.postfix_inc()) as usize])
                        .cast_const() as u64)
                } {
                    __v if __v == 1_u64 => {
                        goto!('push);
                    }
                    __v if __v == 2_u64 => {
                        goto!('add);
                    }
                    __v if __v == 3_u64 => {
                        goto!('mul);
                    }
                    __v if __v == 4_u64 => {
                        goto!('dup);
                    }
                    __v if __v == 5_u64 => {
                        goto!('jnz);
                    }
                    __v if __v == 6_u64 => {
                        goto!('dec);
                    }
                    __v if __v == 7_u64 => {
                        goto!('print);
                    }
                    __v if __v == 8_u64 => {
                        goto!('halt);
                    }
                    _ => {}
                }
            };
        }
        'jnz: {
            if ((*sp.offset((-1_i32) as isize)) != 0) {
                pc = code.offset((*pc) as isize);
                'switch: {
                    match {
                        (((*std::cell::LazyCell::force_mut(&mut *&raw mut table_2))
                            [(*pc.postfix_inc()) as usize])
                            .cast_const() as u64)
                    } {
                        __v if __v == 1_u64 => {
                            goto!('push);
                        }
                        __v if __v == 2_u64 => {
                            goto!('add);
                        }
                        __v if __v == 3_u64 => {
                            goto!('mul);
                        }
                        __v if __v == 4_u64 => {
                            goto!('dup);
                        }
                        __v if __v == 5_u64 => {
                            goto!('jnz);
                        }
                        __v if __v == 6_u64 => {
                            goto!('dec);
                        }
                        __v if __v == 7_u64 => {
                            goto!('print);
                        }
                        __v if __v == 8_u64 => {
                            goto!('halt);
                        }
                        _ => {}
                    }
                };
            }
            pc.prefix_inc();
            'switch: {
                match {
                    (((*std::cell::LazyCell::force_mut(&mut *&raw mut table_2))
                        [(*pc.postfix_inc()) as usize])
                        .cast_const() as u64)
                } {
                    __v if __v == 1_u64 => {
                        goto!('push);
                    }
                    __v if __v == 2_u64 => {
                        goto!('add);
                    }
                    __v if __v == 3_u64 => {
                        goto!('mul);
                    }
                    __v if __v == 4_u64 => {
                        goto!('dup);
                    }
                    __v if __v == 5_u64 => {
                        goto!('jnz);
                    }
                    __v if __v == 6_u64 => {
                        goto!('dec);
                    }
                    __v if __v == 7_u64 => {
                        goto!('print);
                    }
                    __v if __v == 8_u64 => {
                        goto!('halt);
                    }
                    _ => {}
                }
            };
        }
        'dec: {
            (*sp.offset((-1_i32) as isize)).prefix_dec();
            'switch: {
                match {
                    (((*std::cell::LazyCell::force_mut(&mut *&raw mut table_2))
                        [(*pc.postfix_inc()) as usize])
                        .cast_const() as u64)
                } {
                    __v if __v == 1_u64 => {
                        goto!('push);
                    }
                    __v if __v == 2_u64 => {
                        goto!('add);
                    }
                    __v if __v == 3_u64 => {
                        goto!('mul);
                    }
                    __v if __v == 4_u64 => {
                        goto!('dup);
                    }
                    __v if __v == 5_u64 => {
                        goto!('jnz);
                    }
                    __v if __v == 6_u64 => {
                        goto!('dec);
                    }
                    __v if __v == 7_u64 => {
                        goto!('print);
                    }
                    __v if __v == 8_u64 => {
                        goto!('halt);
                    }
                    _ => {}
                }
            };
        }
        'print: {
            libc::printf(
                (c"%d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
                (*sp.offset((-1_i32) as isize)),
            );
            'switch: {
                match {
                    (((*std::cell::LazyCell::force_mut(&mut *&raw mut table_2))
                        [(*pc.postfix_inc()) as usize])
                        .cast_const() as u64)
                } {
                    __v if __v == 1_u64 => {
                        goto!('push);
                    }
                    __v if __v == 2_u64 => {
                        goto!('add);
                    }
                    __v if __v == 3_u64 => {
                        goto!('mul);
                    }
                    __v if __v == 4_u64 => {
                        goto!('dup);
                    }
                    __v if __v == 5_u64 => {
                        goto!('jnz);
                    }
                    __v if __v == 6_u64 => {
                        goto!('dec);
                    }
                    __v if __v == 7_u64 => {
                        goto!('print);
                    }
                    __v if __v == 8_u64 => {
                        goto!('halt);
                    }
                    _ => {}
                }
            };
        }
        'halt: {
            return ((((sp as usize)
                .wrapping_sub(stack.as_mut_ptr() as usize)
                .cast_signed()
                / ::std::mem::size_of::<i32>().cast_signed()) as i64) as i32);
        }
    });
    panic!("ub: non-void function does not return a value")
}
static mut table_2: std::cell::LazyCell<[*mut ::libc::c_void; 8]> =
    std::cell::LazyCell::new(|| unsafe {
        [
            (1_u64 as *mut ::libc::c_void),
            (2_u64 as *mut ::libc::c_void),
            (3_u64 as *mut ::libc::c_void),
            (4_u64 as *mut ::libc::c_void),
            (5_u64 as *mut ::libc::c_void),
            (6_u64 as *mut ::libc::c_void),
            (7_u64 as *mut ::libc::c_void),
            (8_u64 as *mut ::libc::c_void),
        ]
    });
pub unsafe fn offsets_3(mut n: i32) -> i32 {
    let mut total: i32 = 0;
    'loop_: while true {
        let mut next: *mut ::libc::c_void = std::ptr::null_mut();
        goto_block!({
            '__entry: {
                if ((n) < (0)) {
                    return total;
                }
                next = (1_u64 as *mut ::libc::c_void).offset(
                    ((*std::cell::LazyCell::force_mut(&mut *&raw mut table_4))
                        [((n.postfix_dec()) % (3)) as usize]) as isize,
                );
                'switch: {
                    match { ((next).cast_const() as u64) } {
                        __v if __v == 1_u64 => {
                            goto!('zero);
                        }
                        __v if __v == 2_u64 => {
                            goto!('one);
                        }
                        __v if __v == 3_u64 => {
                            goto!('two);
                        }
                        _ => {}
                    }
                };
            }
            'zero: {
                total += 1;
                continue 'loop_;
            }
            'one: {
                total += 10;
                continue 'loop_;
            }
            'two: {
                total += 100;
            }
        });
    }
    panic!("ub: non-void function does not return a value")
}
static mut table_4: std::cell::LazyCell<[i32; 3]> = std::cell::LazyCell::new(|| unsafe {
    [
        (((((1_u64 as *mut ::libc::c_void) as usize)
            .wrapping_sub((1_u64 as *mut ::libc::c_void) as usize)
            .cast_signed()) as i64) as i32),
        (((((2_u64 as *mut ::libc::c_void) as usize)
            .wrapping_sub((1_u64 as *mut ::libc::c_void) as usize)
            .cast_signed()) as i64) as i32),
        (((((3_u64 as *mut ::libc::c_void) as usize)
            .wrapping_sub((1_u64 as *mut ::libc::c_void) as usize)
            .cast_signed()) as i64) as i32),
    ]
});
pub unsafe fn state_5(mut s: *const libc::c_char) -> *const libc::c_char {
    let mut next: *mut ::libc::c_void = std::ptr::null_mut();
    goto_block!({
        '__entry: {
            next = (1_u64 as *mut ::libc::c_void);
            'loop_: while ((*s) != 0) {
                'for_body: {
                    goto_block!({
                        '__entry: {
                            'switch: {
                                match { ((next).cast_const() as u64) } {
                                    __v if __v == 1_u64 => {
                                        goto!('start);
                                    }
                                    __v if __v == 2_u64 => {
                                        goto!('seen);
                                    }
                                    _ => {}
                                }
                            };
                        }
                        'start: {
                            next = if (((*s) as i32) == ('a' as i32)) {
                                (2_u64 as *mut ::libc::c_void)
                            } else {
                                (1_u64 as *mut ::libc::c_void)
                            };
                            break 'for_body;
                        }
                        'seen: {
                            if (((*s) as i32) == ('b' as i32)) {
                                goto!('found);
                            }
                            next = (1_u64 as *mut ::libc::c_void);
                        }
                    });
                }
                s.prefix_inc();
            }
            return (c"no".as_ptr().cast_mut()).cast_const();
        }
        'found: {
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
    let mut code: [i32; 13] = [
        (anon_0_PUSH as i32),
        3,
        (anon_0_PRINT as i32),
        (anon_0_DEC as i32),
        (anon_0_JNZ as i32),
        2,
        (anon_0_PUSH as i32),
        5,
        (anon_0_ADD as i32),
        (anon_0_DUP as i32),
        (anon_0_MUL as i32),
        (anon_0_PRINT as i32),
        (anon_0_HALT as i32),
    ];
    libc::printf(
        (c"%d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (run_1((code.as_mut_ptr()).cast_const())),
    );
    libc::printf(
        (c"%d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (offsets_3(7)),
    );
    libc::printf(
        (c"%s %s\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (state_5((c"xxabyy".as_ptr().cast_mut()).cast_const())),
        (state_5((c"ba".as_ptr().cast_mut()).cast_const())),
    );
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
