#![allow(unsafe_op_in_unsafe_fn)]
extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::unsafe_model::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
pub static mut in_place_index_0: std::cell::LazyCell<std_in_place_index_t_0_> =
    std::cell::LazyCell::new(|| unsafe { <std_in_place_index_t_0_>::default() });
pub unsafe fn f_1() -> *mut ::libc::c_void {
    {
        (*libcc2rs::cout_unsafe()).put_c_str((c"f".as_ptr()) as *const libc::c_char);
    };
    return std::ptr::null_mut();
}
pub unsafe fn isnull_2(mut p: *mut ::libc::c_void) -> bool {
    return true;
}
pub unsafe fn isnull_3(mut p: *mut i32) -> bool {
    return (p).is_null();
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    let mut n: *mut ::libc::c_void = std::ptr::null_mut::<::libc::c_void>();
    let mut x: i32 = 0_i32;
    let mut q: *mut i32 = &mut x as *mut i32;
    {
        {
            match (match (match (match (match (match ({
                {
                    {
                        (*libcc2rs::cout_unsafe()).put(true);
                    };
                    {
                        (*libcc2rs::cout_unsafe()).put(true);
                    }
                };
                {
                    (*libcc2rs::cout_unsafe())
                        .put((std::ptr::null_mut()) != (std::ptr::null_mut::<::libc::c_void>()));
                    &raw mut (*libcc2rs::cout_unsafe())
                }
            } as *mut Stream,)
            {
                (__tmp_5,) => {
                    (*__tmp_5).put({
                        let _: *mut ::libc::c_void = f_1();
                        true
                    });
                    &raw mut (*__tmp_5)
                }
            } as *mut Stream,)
            {
                (__tmp_4,) => {
                    (*__tmp_4).put(isnull_2(std::ptr::null_mut()));
                    &raw mut (*__tmp_4)
                }
            } as *mut Stream,)
            {
                (__tmp_3,) => {
                    (*__tmp_3).put(isnull_3(q));
                    &raw mut (*__tmp_3)
                }
            } as *mut Stream,)
            {
                (__tmp_2,) => {
                    (*__tmp_2).put((f_1()) == (std::ptr::null_mut::<::libc::c_void>()));
                    &raw mut (*__tmp_2)
                }
            } as *mut Stream,)
            {
                (__tmp_1,) => {
                    (*__tmp_1).put((f_1()) != (f_1()));
                    &raw mut (*__tmp_1)
                }
            } as *mut Stream,)
            {
                (__tmp_0,) => {
                    (*__tmp_0).put(
                        !(!{
                            let _: *mut ::libc::c_void = f_1();
                            true
                        }),
                    );
                }
            };
            {
                (*libcc2rs::cout_unsafe()).put(if false { 1 } else { 0 });
            }
        };
        {
            (*libcc2rs::cout_unsafe()).put('\n' as libc::c_char);
        }
    };
    0
}
#[derive(Clone, Copy, Default, VaArg, CppRecord, Destructible, TriviallyDestructible)]
pub struct std_in_place_index_t_0_;
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const in_place_index_0);
}
