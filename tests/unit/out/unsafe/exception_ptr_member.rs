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
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct B {
    pub e: ExceptionPtr,
    pub x: i32,
}
impl B {
    pub unsafe fn constructor_3(this: *mut Self, _a0: RvalueRef<B>) {
        let _a0 = _a0.as_ptr() as *mut B;
        (&raw mut (*this).e).write(::std::mem::take(&mut (*_a0).e));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).e));
            }
        });
        (&raw mut (*this).x).write((*_a0).x);
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).e).write(ExceptionPtr::default());
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).e));
            }
        });
        (&raw mut (*this).x).write(1);
    }
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    object!(b, B::constructor_1());
    match ::libcc2rs::catch::<()>(&["..."], || unsafe {
        ::libcc2rs::throw_unsafe(
            Box::leak(Box::new(3)) as *mut i32,
            "int",
            [("i", |__p| Box::new(__p))],
        );
        ::libcc2rs::Flow::Next
    }) {
        Ok(::libcc2rs::Flow::Next) => {}
        Err(__caught) => {
            {
                temporary!(__tmp_0: ExceptionPtr = ZeroInitialization::zero_init());
                {
                    b.e = ::std::mem::take(
                        &mut (*(temporary!(__tmp_0 = libcc2rs::current_exception()))),
                    );
                }
            };
        }
        _ => unreachable!(),
    };
    let mut c: B = b.clone();
    let _dtor_c = DestroyGuard::new(&raw mut c);
    object!(d, B::constructor_3(RvalueRef::bind(&mut c)));
    assign!(b = d);
    match ::libcc2rs::catch::<()>(&["i"], || unsafe {
        libcc2rs::rethrow_exception(b.e.clone());
        ::libcc2rs::Flow::Next
    }) {
        Ok(::libcc2rs::Flow::Next) => {}
        Err(__caught) => {
            if let Some(__thrown) = __caught.get::<*mut i32>("i") {
                let mut i: i32 = *__thrown;
                {
                    temporary!(__tmp_1: ExceptionPtr = ZeroInitialization::zero_init());
                    libc::printf(
                        c"%d %d %d\n".as_ptr() as *const libc::c_char,
                        i,
                        ((c.e) == (*temporary!(__tmp_1 = ExceptionPtr::default()))) as i32,
                        ((d.e) == (b.e)) as i32,
                    )
                };
            } else {
                unreachable!()
            }
        }
        _ => unreachable!(),
    };
    0
}
#[derive(Clone, Copy, Default, VaArg, CppRecord, Destructible, TriviallyDestructible)]
pub struct std_in_place_index_t_0_;
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const in_place_index_0);
}
