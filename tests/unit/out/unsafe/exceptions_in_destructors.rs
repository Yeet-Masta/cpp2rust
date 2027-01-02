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
#[is_copy_constructible]
#[derive(CppRecord, Destructible, TriviallyDestructible, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
pub struct T {
    __empty: EmptyObject,
}
impl T {
    pub unsafe fn constructor_1(this: *mut Self) {
        _ = <Self as Default>::default();
    }
    pub unsafe fn constructor_2(this: *mut Self, _a0: LvalueRef<Const<T>>) {
        let _a0 = _a0.as_ptr() as *const T;
        ::libcc2rs::throw_unsafe(
            Box::leak(Box::new(1)) as *mut i32,
            "int",
            [("i", |__p| Box::new(__p))],
        );
    }
}
impl Default for T {
    fn default() -> Self {
        unsafe {
            T {
                __empty: EmptyObject::new(),
            }
        }
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, TriviallyDefaultConstructible, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
pub struct Dt {
    __empty: EmptyObject,
}
impl Destructible for Dt {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut Dt;
        libc::printf(c"~Dt\n".as_ptr() as *const libc::c_char);
        match ::libcc2rs::catch::<()>(&["i"], || unsafe {
            ::libcc2rs::throw_unsafe(
                Box::leak(Box::new(2)) as *mut i32,
                "int",
                [("i", |__p| Box::new(__p))],
            );
            ::libcc2rs::Flow::Next
        }) {
            Ok(::libcc2rs::Flow::Next) => {}
            Err(__caught) => {
                if let Some(__thrown) = __caught.get::<*mut i32>("i") {
                    let mut i: i32 = *__thrown;
                    libc::printf(c"in %d\n".as_ptr() as *const libc::c_char, i);
                } else {
                    unreachable!()
                }
            }
            _ => unreachable!(),
        };
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, TriviallyDefaultConstructible, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
pub struct Bad {
    __empty: EmptyObject,
}
impl Destructible for Bad {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut Bad;
        ::libcc2rs::throw_unsafe(
            Box::leak(Box::new(3)) as *mut i32,
            "int",
            [("i", |__p| Box::new(__p))],
        );
    }
}
pub unsafe fn go_0(mut t: *mut *mut *mut ::libc::c_void, mut n: *const libc::c_char) {
    match ::libcc2rs::catch::<()>(&["PKPKPKv", "..."], || unsafe {
        ::libcc2rs::throw_unsafe(
            Box::leak(Box::new(t)) as *mut *mut *mut *mut ::libc::c_void,
            "void ***",
            [
                ("PPPv", |__p| Box::new(__p)),
                ("PKPPv", |__p| {
                    Box::new(Box::into_raw(Box::new(
                        (*__p) as *const *mut *mut ::libc::c_void,
                    )))
                }),
                ("Pv", |__p| {
                    Box::new(Box::into_raw(Box::new((*__p) as *mut ::libc::c_void)))
                }),
                ("PKv", |__p| {
                    Box::new(Box::into_raw(Box::new((*__p) as *const ::libc::c_void)))
                }),
                ("PKPKPv", |__p| {
                    Box::new(Box::into_raw(Box::new(
                        (*__p) as *const *const *mut ::libc::c_void,
                    )))
                }),
                ("PKPKPKv", |__p| {
                    Box::new(Box::into_raw(Box::new(
                        (*__p) as *const *const *const ::libc::c_void,
                    )))
                }),
            ],
        );
        ::libcc2rs::Flow::Next
    }) {
        Ok(::libcc2rs::Flow::Next) => {}
        Err(__caught) => {
            if let Some(__thrown) =
                __caught.get::<*mut *const *const *const ::libc::c_void>("PKPKPKv")
            {
                libc::printf(c"%s ok\n".as_ptr() as *const libc::c_char, n);
            } else {
                libc::printf(c"%s no\n".as_ptr() as *const libc::c_char, n);
            }
        }
        _ => unreachable!(),
    };
}
pub unsafe fn go_1(mut t: *mut *mut *mut ::libc::c_void, mut n: *const libc::c_char) {
    match ::libcc2rs::catch::<()>(&["PPKPKv", "..."], || unsafe {
        ::libcc2rs::throw_unsafe(
            Box::leak(Box::new(t)) as *mut *mut *mut *mut ::libc::c_void,
            "void ***",
            [
                ("PPPv", |__p| Box::new(__p)),
                ("PKPPv", |__p| {
                    Box::new(Box::into_raw(Box::new(
                        (*__p) as *const *mut *mut ::libc::c_void,
                    )))
                }),
                ("Pv", |__p| {
                    Box::new(Box::into_raw(Box::new((*__p) as *mut ::libc::c_void)))
                }),
                ("PKv", |__p| {
                    Box::new(Box::into_raw(Box::new((*__p) as *const ::libc::c_void)))
                }),
                ("PKPKPv", |__p| {
                    Box::new(Box::into_raw(Box::new(
                        (*__p) as *const *const *mut ::libc::c_void,
                    )))
                }),
                ("PKPKPKv", |__p| {
                    Box::new(Box::into_raw(Box::new(
                        (*__p) as *const *const *const ::libc::c_void,
                    )))
                }),
            ],
        );
        ::libcc2rs::Flow::Next
    }) {
        Ok(::libcc2rs::Flow::Next) => {}
        Err(__caught) => {
            if let Some(__thrown) = __caught.get::<*mut *mut *const *const ::libc::c_void>("PPKPKv")
            {
                libc::printf(c"%s ok\n".as_ptr() as *const libc::c_char, n);
            } else {
                libc::printf(c"%s no\n".as_ptr() as *const libc::c_char, n);
            }
        }
        _ => unreachable!(),
    };
}
pub unsafe fn go_2(mut t: *mut *mut i32, mut n: *const libc::c_char) {
    match ::libcc2rs::catch::<()>(&["PKPKi", "..."], || unsafe {
        ::libcc2rs::throw_unsafe(
            Box::leak(Box::new(t)) as *mut *mut *mut i32,
            "int **",
            [
                ("PPi", |__p| Box::new(__p)),
                ("PKPi", |__p| {
                    Box::new(Box::into_raw(Box::new((*__p) as *const *mut i32)))
                }),
                ("Pv", |__p| {
                    Box::new(Box::into_raw(Box::new((*__p) as *mut ::libc::c_void)))
                }),
                ("PKv", |__p| {
                    Box::new(Box::into_raw(Box::new((*__p) as *const ::libc::c_void)))
                }),
                ("PKPKi", |__p| {
                    Box::new(Box::into_raw(Box::new((*__p) as *const *const i32)))
                }),
            ],
        );
        ::libcc2rs::Flow::Next
    }) {
        Ok(::libcc2rs::Flow::Next) => {}
        Err(__caught) => {
            if let Some(__thrown) = __caught.get::<*mut *const *const i32>("PKPKi") {
                libc::printf(c"%s ok\n".as_ptr() as *const libc::c_char, n);
            } else {
                libc::printf(c"%s no\n".as_ptr() as *const libc::c_char, n);
            }
        }
        _ => unreachable!(),
    };
}
pub unsafe fn go_3(mut t: *mut *mut i32, mut n: *const libc::c_char) {
    match ::libcc2rs::catch::<()>(&["PKPi", "..."], || unsafe {
        ::libcc2rs::throw_unsafe(
            Box::leak(Box::new(t)) as *mut *mut *mut i32,
            "int **",
            [
                ("PPi", |__p| Box::new(__p)),
                ("PKPi", |__p| {
                    Box::new(Box::into_raw(Box::new((*__p) as *const *mut i32)))
                }),
                ("Pv", |__p| {
                    Box::new(Box::into_raw(Box::new((*__p) as *mut ::libc::c_void)))
                }),
                ("PKv", |__p| {
                    Box::new(Box::into_raw(Box::new((*__p) as *const ::libc::c_void)))
                }),
                ("PKPKi", |__p| {
                    Box::new(Box::into_raw(Box::new((*__p) as *const *const i32)))
                }),
            ],
        );
        ::libcc2rs::Flow::Next
    }) {
        Ok(::libcc2rs::Flow::Next) => {}
        Err(__caught) => {
            if let Some(__thrown) = __caught.get::<*mut *const *mut i32>("PKPi") {
                libc::printf(c"%s ok\n".as_ptr() as *const libc::c_char, n);
            } else {
                libc::printf(c"%s no\n".as_ptr() as *const libc::c_char, n);
            }
        }
        _ => unreachable!(),
    };
}
pub unsafe fn go_4(mut t: *mut *mut i32, mut n: *const libc::c_char) {
    match ::libcc2rs::catch::<()>(&["PPKi", "..."], || unsafe {
        ::libcc2rs::throw_unsafe(
            Box::leak(Box::new(t)) as *mut *mut *mut i32,
            "int **",
            [
                ("PPi", |__p| Box::new(__p)),
                ("PKPi", |__p| {
                    Box::new(Box::into_raw(Box::new((*__p) as *const *mut i32)))
                }),
                ("Pv", |__p| {
                    Box::new(Box::into_raw(Box::new((*__p) as *mut ::libc::c_void)))
                }),
                ("PKv", |__p| {
                    Box::new(Box::into_raw(Box::new((*__p) as *const ::libc::c_void)))
                }),
                ("PKPKi", |__p| {
                    Box::new(Box::into_raw(Box::new((*__p) as *const *const i32)))
                }),
            ],
        );
        ::libcc2rs::Flow::Next
    }) {
        Ok(::libcc2rs::Flow::Next) => {}
        Err(__caught) => {
            if let Some(__thrown) = __caught.get::<*mut *mut *const i32>("PPKi") {
                libc::printf(c"%s ok\n".as_ptr() as *const libc::c_char, n);
            } else {
                libc::printf(c"%s no\n".as_ptr() as *const libc::c_char, n);
            }
        }
        _ => unreachable!(),
    };
}
pub unsafe fn go_5(mut t: *mut i32, mut n: *const libc::c_char) {
    match ::libcc2rs::catch::<()>(&["PKv", "..."], || unsafe {
        ::libcc2rs::throw_unsafe(
            Box::leak(Box::new(t)) as *mut *mut i32,
            "int *",
            [
                ("Pi", |__p| Box::new(__p)),
                ("PKi", |__p| {
                    Box::new(Box::into_raw(Box::new((*__p) as *const i32)))
                }),
                ("Pv", |__p| {
                    Box::new(Box::into_raw(Box::new((*__p) as *mut ::libc::c_void)))
                }),
                ("PKv", |__p| {
                    Box::new(Box::into_raw(Box::new((*__p) as *const ::libc::c_void)))
                }),
            ],
        );
        ::libcc2rs::Flow::Next
    }) {
        Ok(::libcc2rs::Flow::Next) => {}
        Err(__caught) => {
            if let Some(__thrown) = __caught.get::<*mut *const ::libc::c_void>("PKv") {
                libc::printf(c"%s ok\n".as_ptr() as *const libc::c_char, n);
            } else {
                libc::printf(c"%s no\n".as_ptr() as *const libc::c_char, n);
            }
        }
        _ => unreachable!(),
    };
}
pub fn main() {
    let mut args: Vec<Vec<u8>> = std::env::args()
        .map(|arg| arg.as_bytes().to_vec())
        .collect();
    args.iter_mut().for_each(|v| v.push(0));
    let mut argv: Vec<*mut libc::c_char> = args
        .iter()
        .map(|arg| arg.as_ptr() as *mut libc::c_char)
        .collect();
    argv.push(::std::ptr::null_mut());
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0((argv.len() - 1) as i32, argv.as_mut_ptr()) as i32)
    }
}
unsafe fn main_0(mut c: i32, mut _a1: *mut *mut libc::c_char) -> i32 {
    match ::libcc2rs::catch::<()>(&["i"], || unsafe {
        let mut d: Dt = <Dt>::default();
        let _dtor_d = DestroyGuard::new(&raw mut d);
        ::libcc2rs::throw_unsafe(
            Box::leak(Box::new(1)) as *mut i32,
            "int",
            [("i", |__p| Box::new(__p))],
        );
        ::libcc2rs::Flow::Next
    }) {
        Ok(::libcc2rs::Flow::Next) => {}
        Err(__caught) => {
            if let Some(__thrown) = __caught.get::<*mut i32>("i") {
                let mut i: i32 = *__thrown;
                libc::printf(c"%d\n".as_ptr() as *const libc::c_char, i);
            } else {
                unreachable!()
            }
        }
        _ => unreachable!(),
    };
    go_0(std::ptr::null_mut(), c"a".as_ptr());
    go_1(std::ptr::null_mut(), c"b".as_ptr());
    go_2(std::ptr::null_mut(), c"c".as_ptr());
    go_3(std::ptr::null_mut(), c"d".as_ptr());
    go_4(std::ptr::null_mut(), c"e".as_ptr());
    go_5(std::ptr::null_mut(), c"f".as_ptr());
    match ::libcc2rs::catch::<()>(&["i"], || unsafe {
        let mut b: Bad = <Bad>::default();
        let _dtor_b = DestroyGuard::new(&raw mut b);
        ::libcc2rs::Flow::Next
    }) {
        Ok(::libcc2rs::Flow::Next) => {}
        Err(__caught) => {
            if let Some(__thrown) = __caught.get::<*mut i32>("i") {
                let mut i: i32 = *__thrown;
                libc::printf(c"bad %d\n".as_ptr() as *const libc::c_char, i);
            } else {
                unreachable!()
            }
        }
        _ => unreachable!(),
    };
    libcc2rs::set_terminate::<Option<unsafe fn()>>(Some(|| unsafe {
        libc::printf(c"terminate\n".as_ptr() as *const libc::c_char);
        libc::fflush(c_stdout());
        libcc2rs::cpp2rust_quick_exit(0);
    }));
    if (c) == (1) {
        match ::libcc2rs::catch::<()>(&["..."], || unsafe {
            let mut b: Bad = <Bad>::default();
            let _dtor_b = DestroyGuard::new(&raw mut b);
            ::libcc2rs::throw_unsafe(
                Box::leak(Box::new(4)) as *mut i32,
                "int",
                [("i", |__p| Box::new(__p))],
            );
            ::libcc2rs::Flow::Next
        }) {
            Ok(::libcc2rs::Flow::Next) => {}
            Err(__caught) => {
                libc::printf(c"no\n".as_ptr() as *const libc::c_char);
            }
            _ => unreachable!(),
        };
    }
    match ::libcc2rs::catch::<()>(&["1T"], || unsafe {
        ::libcc2rs::throw_unsafe(
            Box::leak(Box::<T>::new(<T>::default())) as *mut T,
            "T",
            [("1T", |__p| Box::new(__p))],
        );
        ::libcc2rs::Flow::Next
    }) {
        Ok(::libcc2rs::Flow::Next) => {}
        Err(__caught) => {
            if let Some(__thrown) = __caught.get::<*mut T>("1T") {
                let _noexcept = ::libcc2rs::NoExcept::copying();
                object!(t, T::constructor_2(LvalueRef::bind(__thrown)));
                drop(_noexcept);
                libc::printf(c"no\n".as_ptr() as *const libc::c_char);
            } else {
                unreachable!()
            }
        }
        _ => unreachable!(),
    };
    0
}
pub unsafe fn __cpp2rust_init_globals() {}
