#![allow(unsafe_op_in_unsafe_fn)]
extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::unsafe_model::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
pub unsafe fn sum_0(a: *const [i32; 0]) -> i32 {
    return (*(*a).as_ptr().add((0) as usize)) + (*(*a).as_ptr().add((1) as usize));
}
pub unsafe fn first_1(mut p: *mut [i32; 0]) -> i32 {
    return *(*p).as_mut_ptr().add((0) as usize);
}
pub unsafe fn rvalue_2(a: *mut [i32; 0]) -> i32 {
    return *(*a).as_mut_ptr().add((1) as usize);
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    let mut a: [i32; 3] = [1, 2, 3];
    {
        temporary!(__tmp_5: [ i32 ; 2] = ZeroInitialization::zero_init());
        temporary!(__tmp_6: [ i32 ; 2] = ZeroInitialization::zero_init());
        {
            match (match (match (match ({
                let mut __tmp_4 = { sum_0(&(*(&raw const *(&mut a) as *const [i32; 0]))) };
                {
                    (*libcc2rs::cout_unsafe()).put(__tmp_4);
                    &raw mut (*libcc2rs::cout_unsafe())
                }
            } as *mut Stream,)
            {
                (__tmp_3,) => {
                    (*__tmp_3).put(first_1(
                        &raw mut *(&mut a as *mut [i32; 3]) as *mut [i32; 0],
                    ));
                    &raw mut (*__tmp_3)
                }
            } as *mut Stream,)
            {
                (__tmp_2,) => {
                    (*__tmp_2).put({
                        temporary!(__tmp_5 = [4, 5,]);
                        sum_0(&raw const *(&mut __tmp_5) as *const [i32; 0])
                    });
                    &raw mut (*__tmp_2)
                }
            } as *mut Stream,)
            {
                (__tmp_1,) => {
                    (*__tmp_1).put(rvalue_2(
                        &raw mut *(temporary!(__tmp_6 = [6, 7,])) as *mut [i32; 0],
                    ));
                    &raw mut (*__tmp_1)
                }
            } as *mut Stream,)
            {
                (__tmp_0,) => {
                    (*__tmp_0).put(sum_0(
                        &(*(&raw const *(&mut (*std::cell::LazyCell::force_mut(
                            &mut *&raw mut table_3,
                        ))) as *const [i32; 0])),
                    ));
                }
            };
            {
                (*libcc2rs::cout_unsafe()).put('\n' as libc::c_char);
            }
        }
    };
    let r: *mut [i32; 0] = &mut (*(&raw mut *(&mut a) as *mut [i32; 0]));
    (*(*r).as_mut_ptr().add((2) as usize)) = 9;
    let s: *const [i32; 0] = &(*(&raw const *(&mut a) as *const [i32; 0]));
    {
        {
            {
                (*libcc2rs::cout_unsafe()).put(a[(2) as usize]);
            };
            {
                (*libcc2rs::cout_unsafe()).put(*(*s).as_ptr().add((2) as usize));
            }
        };
        {
            (*libcc2rs::cout_unsafe()).put('\n' as libc::c_char);
        }
    };
    0
}
pub static mut table_3: std::cell::LazyCell<[i32; 2]> =
    std::cell::LazyCell::new(|| unsafe { [10, 20] });
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const table_3);
}
