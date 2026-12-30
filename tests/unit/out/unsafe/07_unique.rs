#![allow(unsafe_op_in_unsafe_fn)]
extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::unsafe_model::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
pub unsafe fn fn_0(__return: *mut UniquePtr<i32>, u: ParameterObject<UniquePtr<i32>>) {
    let u = (u.as_ptr() as *mut UniquePtr<i32>);
    (*(*u).get()) = 10;
    __return.write((*u).take());
    return;
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    let mut f: UniquePtr<i32> = UniquePtr::<i32>::make(8);
    let _dtor_f = DestroyGuard::new(&raw mut f);
    (*(f).get()) = 9;
    let mut f_ptr1: *mut i32 = (f).get();
    (*f_ptr1) = 10;
    let mut f_ptr2: *mut i32 = (&mut (*(f).get()) as *mut i32);
    (*f_ptr2) = 11;
    {
        temporary!(__tmp_0: UniquePtr<i32> = ZeroInitialization::zero_init());
        {
            let __p = (*(temporary!(__tmp_0 = UniquePtr::<i32>::make(9)))).release();
            UniquePtr::reset((&mut f).bind_lvalue(), __p);
        }
    };
    {
        temporary!(__tmp_2: UniquePtr<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_1: UniquePtr<i32> = ZeroInitialization::zero_init());
        {
            let __p = (*(temporary!(
                __tmp_1,
                ({
                    temporary!(__tmp_2 = (f).take());
                    fn_0(&raw mut __tmp_1, ParameterObject::bind(&mut __tmp_2))
                })
            )))
            .release();
            UniquePtr::reset((&mut f).bind_lvalue(), __p);
        }
    };
    assert!(((*(f).get()) == (10)));
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
