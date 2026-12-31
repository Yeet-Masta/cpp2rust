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
#[derive(Clone, VaArg, CppRecord, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
pub struct Global {
    pub name: *const libc::c_char,
}
impl Global {
    pub unsafe fn constructor_1(this: *mut Self, mut n: *const libc::c_char) {
        (&raw mut (*this).name).write(n);
        libc::printf(c"+%s\n".as_ptr() as *const libc::c_char, ((*this).name));
    }
}
impl Destructible for Global {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut Global);
        libc::printf(c"-%s\n".as_ptr() as *const libc::c_char, ((*this).name));
    }
}
pub static mut ready_0: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0_i32 });
pub static mut first_1: std::cell::LazyCell<Box<Global>> = std::cell::LazyCell::new(|| unsafe {
    {
        let __static: Box<Global> = {
            let mut __v: Box<Global> = Box::new(ZeroInitialization::zero_init());
            Global::constructor_1(&raw mut *__v, c"first".as_ptr());
            __v
        };
        libcc2rs::register_static_destructor(|| {
            Destructible::destroy(ReferenceBinding::bind_lvalue(
                &mut **std::cell::LazyCell::force_mut(&mut *&raw mut first_1),
            ))
        });
        __static
    }
});
pub unsafe fn setup_2() {
    libc::printf(
        c"setup %d\n".as_ptr() as *const libc::c_char,
        (*std::cell::LazyCell::force_mut(&mut *&raw mut ready_0)),
    );
    (*std::cell::LazyCell::force_mut(&mut *&raw mut ready_0)) = 1;
}
pub static mut second_3: std::cell::LazyCell<Box<Global>> = std::cell::LazyCell::new(|| unsafe {
    {
        let __static: Box<Global> = {
            let mut __v: Box<Global> = Box::new(ZeroInitialization::zero_init());
            Global::constructor_1(&raw mut *__v, c"second".as_ptr());
            __v
        };
        libcc2rs::register_static_destructor(|| {
            Destructible::destroy(ReferenceBinding::bind_lvalue(
                &mut **std::cell::LazyCell::force_mut(&mut *&raw mut second_3),
            ))
        });
        __static
    }
});
pub unsafe fn early_4() {
    libc::puts((c"early 200".as_ptr()));
}
pub unsafe fn earlier_5() {
    libc::puts((c"early 150".as_ptr()));
}
pub unsafe fn after1_6() {
    libc::puts((c"after 1".as_ptr()));
}
pub unsafe fn after2_7() {
    libc::puts((c"after 2".as_ptr()));
}
pub unsafe fn last200_8() {
    libc::puts((c"last 200".as_ptr()));
}
pub unsafe fn last150_9() {
    libc::puts((c"last 150".as_ptr()));
}
pub unsafe fn both_10() {
    libc::puts((c"both".as_ptr()));
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    libcc2rs::c_atexit_unsafe(
        (Some(|| unsafe {
            libc::puts((c"atexit".as_ptr()));
        })),
    );
    libc::printf(
        c"main %d\n".as_ptr() as *const libc::c_char,
        (*std::cell::LazyCell::force_mut(&mut *&raw mut ready_0)),
    );
    0
}
pub unsafe fn __cpp2rust_init_globals() {
    ::libcc2rs::register_exit_handler(Box::new(|| unsafe {
        last150_9();
    }));
    ::libcc2rs::register_exit_handler(Box::new(|| unsafe {
        last200_8();
    }));
    ::libcc2rs::register_exit_handler(Box::new(|| unsafe {
        after1_6();
    }));
    ::libcc2rs::register_exit_handler(Box::new(|| unsafe {
        after2_7();
    }));
    ::libcc2rs::register_exit_handler(Box::new(|| unsafe {
        both_10();
    }));
    earlier_5();
    early_4();
    setup_2();
    both_10();
    std::cell::LazyCell::force(&*&raw const ready_0);
    std::cell::LazyCell::force(&*&raw const first_1);
    std::cell::LazyCell::force(&*&raw const second_3);
}
