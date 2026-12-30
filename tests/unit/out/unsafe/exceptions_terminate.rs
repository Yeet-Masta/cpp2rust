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
#[derive(Clone, VaArg, CppRecord, TriviallyDefaultConstructible, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
pub struct Object {
    __empty: u8,
}
impl Destructible for Object {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = (this.as_ptr() as *mut Object);
        libc::printf(c"destroyed\n".as_ptr() as *const libc::c_char);
    }
}
pub unsafe fn ends_0() {
    let _noexcept = ::libcc2rs::NoExcept::new();
    ::libcc2rs::throw_unsafe(
        (Box::leak(Box::new(1)) as *mut i32),
        "int",
        [("i", |__p| Box::new(__p))],
    );
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    libcc2rs::set_terminate::<Option<unsafe fn()>>(
        (Some(|| unsafe {
            libc::printf(c"terminate\n".as_ptr() as *const libc::c_char);
            libc::fflush((c_stdout()));
            libcc2rs::cpp2rust_quick_exit((0));
        })),
    );
    match ::libcc2rs::catch::<()>(&["i"], || unsafe {
        let mut object: Object = <Object>::default();
        let _dtor_object = DestroyGuard::new(&raw mut object);
        ends_0();
        ::libcc2rs::Flow::Next
    }) {
        Ok(::libcc2rs::Flow::Next) => {}
        Err(__caught) => {
            if let Some(__thrown) = __caught.get::<*mut i32>("i") {
                libc::printf(c"caught\n".as_ptr() as *const libc::c_char);
            } else {
                unreachable!()
            }
        }
        _ => unreachable!(),
    };
    0
}
pub unsafe fn __cpp2rust_init_globals() {}
