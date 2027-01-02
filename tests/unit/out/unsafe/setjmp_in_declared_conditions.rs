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
pub struct __jmp_buf_tag {
    pub __target: [u64; 2],
    pub __mask_was_saved: i32,
    pub __saved_mask: u64,
}
pub unsafe fn __cpp2rust_save_mask_0(mut env: *mut __jmp_buf_tag, mut save: i32) -> *mut u64 {
    (*env).__mask_was_saved = save;
    if save != 0 {
        let mut error: i32 = 0;
        (*env).__saved_mask = {
            let (__mask, __error) = libcc2rs::signal_mask(-1_i32, 0_u64);
            (&mut error as *mut i32).write(__error);
            __mask
        };
    }
    return (*env).__target.as_mut_ptr();
}
pub unsafe fn longjmp_1(mut env: *mut __jmp_buf_tag, mut value: i32) {
    if (*env).__mask_was_saved != 0 {
        let mut error: i32 = 0;
        {
            let (__mask, __error) = libcc2rs::signal_mask(2, (*env).__saved_mask);
            (&mut error as *mut i32).write(__error);
            __mask
        };
    }
    libcc2rs::long_jump(
        (*env).__target[(0) as usize],
        (*env).__target[(1) as usize],
        value,
    );
}
pub static mut jb_2: std::cell::LazyCell<[__jmp_buf_tag; 1]> =
    std::cell::LazyCell::new(|| unsafe { [<__jmp_buf_tag>::default(); 1] });
pub static mut kb_3: std::cell::LazyCell<[__jmp_buf_tag; 1]> =
    std::cell::LazyCell::new(|| unsafe { [<__jmp_buf_tag>::default(); 1] });
pub unsafe fn back_4(mut n: i32) {
    longjmp_1(
        (*std::cell::LazyCell::force_mut(&mut *&raw mut jb_2)).as_mut_ptr(),
        n,
    );
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    let __jumps = ::libcc2rs::JumpFrame::new();
    loop {
        match __jumps.run::<()>(|| unsafe {
            goto_block!({
                '__entry: {
                    if __jumps.enters(0) {
                        goto!('__setjmp_1);
                    }
                    if __jumps.enters(1) {
                        goto!('__setjmp_2);
                    }
                    if __jumps.enters(2) {
                        goto!('__setjmp_3);
                    }
                    if __jumps.enters(3) {
                        goto!('__setjmp_4);
                    }
                    if __jumps.enters(4) {
                        goto!('__setjmp_5);
                    }
                }
                '__setjmp_1: {
                    {
                        let mut r: i32 = __jumps.set_unsafe(
                            0,
                            __cpp2rust_save_mask_0(
                                (*std::cell::LazyCell::force_mut(&mut *&raw mut jb_2)).as_mut_ptr(),
                                0,
                            ),
                        );
                        if r != 0 {
                            libc::printf(c"if %d\n".as_ptr() as *const libc::c_char, r);
                        } else {
                            back_4(3);
                        }
                    }
                }
                '__setjmp_2: {
                    {
                        let mut r: i32 = __jumps.set_unsafe(
                            1,
                            __cpp2rust_save_mask_0(
                                (*std::cell::LazyCell::force_mut(&mut *&raw mut jb_2)).as_mut_ptr(),
                                0,
                            ),
                        );
                        switch!(match r {
                            __v if __v == 0 => {
                                back_4(4);
                                break;
                            }
                            __v if __v == 4 => {
                                libc::printf(c"switch %d\n".as_ptr() as *const libc::c_char, r);
                                break;
                            }
                            _ => {
                                libc::printf(c"no\n".as_ptr() as *const libc::c_char);
                            }
                        })
                    };
                }
                '__setjmp_3: {
                    'loop_: loop {
                        let mut r: i32 = __jumps.set_unsafe(
                            2,
                            __cpp2rust_save_mask_0(
                                (*std::cell::LazyCell::force_mut(&mut *&raw mut jb_2)).as_mut_ptr(),
                                0,
                            ),
                        );
                        if !(r != 0) {
                            break;
                        }
                        libc::printf(c"while %d\n".as_ptr() as *const libc::c_char, r);
                        if (r) == (1) {
                            break;
                        }
                        back_4((r) - (1));
                    }
                    if ((*std::cell::LazyCell::force_mut(&mut *&raw mut n_5)).postfix_inc()) == (0)
                    {
                        back_4(2);
                    }
                }
                '__setjmp_4: {
                    {
                        let mut k: i32 = 5;
                        if (__jumps.set_unsafe(
                            3,
                            __cpp2rust_save_mask_0(
                                (*std::cell::LazyCell::force_mut(&mut *&raw mut kb_3)).as_mut_ptr(),
                                0,
                            ),
                        )) == (0)
                        {
                            libc::printf(c"first\n".as_ptr() as *const libc::c_char);
                            longjmp_1(
                                (*std::cell::LazyCell::force_mut(&mut *&raw mut kb_3)).as_mut_ptr(),
                                1,
                            );
                        } else {
                            libc::printf(
                                c"init %d\n".as_ptr() as *const libc::c_char,
                                ::libcc2rs::volatile_load_unsafe(&mut k),
                            );
                        }
                    }
                }
                '__setjmp_5: {
                    {
                        let mut r: i32 = __jumps.set_unsafe(
                            4,
                            __cpp2rust_save_mask_0(
                                (*std::cell::LazyCell::force_mut(&mut *&raw mut jb_2)).as_mut_ptr(),
                                0,
                            ),
                        );
                        'loop_: while (r) < (3) {
                            'for_body: {
                                libc::printf(c"for %d\n".as_ptr() as *const libc::c_char, r);
                                if (r) == (0) {
                                    back_4(2);
                                }
                            }
                            r.prefix_inc();
                        }
                    }
                }
            });
            ::libcc2rs::Flow::Next
        }) {
            None => {}
            Some(::libcc2rs::Flow::Next) => break,
            _ => unreachable!(),
        }
    }
    0
}
static mut n_5: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0 });
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const jb_2);
    std::cell::LazyCell::force(&*&raw const kb_3);
}
