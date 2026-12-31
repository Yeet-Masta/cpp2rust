#![allow(unsafe_op_in_unsafe_fn)]
extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::unsafe_model::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
pub unsafe fn free_text_0(mut p: *mut *mut libc::c_char) {
    libc::printf(
        (c"free %s\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (if !(*p).is_null() {
            (*p)
        } else {
            c"-".as_ptr().cast_mut()
        }),
    );
    c_free(((*p) as *mut ::libc::c_void));
}
pub unsafe fn left_1(mut p: *mut i32) {
    libc::printf(
        (c"left %d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (*p),
    );
}
pub unsafe fn text_2(mut c: libc::c_char) -> *mut libc::c_char {
    let mut p: *mut libc::c_char = (c_malloc((2_usize)) as *mut libc::c_char);
    {
        (*p.offset((0) as isize)) = c;
        (*p.offset((1) as isize)) = (0 as libc::c_char)
    };
    return p;
}
pub unsafe fn f_3(mut n: i32) -> i32 {
    let mut depth: i32 = 0_i32;
    let mut _dtor_depth = None;
    let mut a: *mut libc::c_char = std::ptr::null_mut();
    let mut _dtor_a = None;
    goto_block!({
        '__entry: {
            depth = n;
            _dtor_depth = Some({
                let __address = (&mut depth as *mut i32);
                ScopeGuard::new(move || unsafe {
                    left_1(__address);
                })
            });
            a = text_2((('a' as i32) as libc::c_char));
            _dtor_a = Some({
                let __address = (&mut a as *mut *mut libc::c_char);
                ScopeGuard::new(move || unsafe {
                    free_text_0(__address);
                })
            });
            if ((n) == (1)) {
                return ((depth) + (10));
            }
            {
                let mut i: i32 = 0;
                'loop_: while ((i) < (3)) {
                    'for_body: {
                        let mut b: *mut libc::c_char =
                            text_2(((('b' as i32) + (i)) as libc::c_char));
                        let _dtor_b = {
                            let __address = (&mut b as *mut *mut libc::c_char);
                            ScopeGuard::new(move || unsafe {
                                free_text_0(__address);
                            })
                        };
                        if ((i) == (0)) {
                            break 'for_body;
                        }
                        if ((n) == (2)) {
                            break 'loop_;
                        }
                        if ((n) == (3)) {
                            goto!('out);
                        }
                    }
                    i.prefix_inc();
                }
            }
            depth += 100;
            {
                let mut c: *mut libc::c_char = std::ptr::null_mut();
                let _dtor_c = {
                    let __address = (&mut c as *mut *mut libc::c_char);
                    ScopeGuard::new(move || unsafe {
                        free_text_0(__address);
                    })
                };
            }
        }
        'out: {
            libc::puts(((c"out".as_ptr().cast_mut()).cast_const()));
            return depth;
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
    {
        let mut n: i32 = 1;
        'loop_: while ((n) < (5)) {
            'for_body: {
                libc::printf(
                    (c"%d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
                    (f_3(n)),
                );
            }
            n.prefix_inc();
        }
    }
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
