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
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct S {
    pub n: i32,
}
impl S {
    pub unsafe fn f(this: LvalueRef<Self>) -> i32 {
        let this = this.as_ptr() as *mut S;
        return (*this).n;
    }
}
pub unsafe fn test_1(mut name: *const libc::c_char) {
    match ::libcc2rs::catch::<()>(&["Pi"], || unsafe {
        ::libcc2rs::throw_unsafe(
            Box::leak(Box::new(std::ptr::null_mut())) as *mut *mut ::libc::c_void,
            "std::nullptr_t",
            [
                ("Dn", |__p| Box::new(__p)),
                ("Pi", |__p| {
                    Box::new(Box::into_raw(Box::<*mut i32>::new(std::ptr::null_mut())))
                }),
                ("PKc", |__p| {
                    Box::new(Box::into_raw(Box::<*const libc::c_char>::new(
                        std::ptr::null(),
                    )))
                }),
                ("Pv", |__p| {
                    Box::new(Box::into_raw(Box::<*mut ::libc::c_void>::new(
                        std::ptr::null_mut(),
                    )))
                }),
                ("P1S", |__p| {
                    Box::new(Box::into_raw(Box::<*mut S>::new(std::ptr::null_mut())))
                }),
                ("M1Si", |__p| {
                    Box::new(Box::into_raw(Box::<DataMemberPointer>::new(
                        DataMemberPointer::null(),
                    )))
                }),
                ("M1SFivE", |__p| {
                    Box::new(Box::into_raw(Box::<
                        MemberFunctionPointer<Option<unsafe fn(LvalueRef<S>) -> i32>>,
                    >::new(
                        MemberFunctionPointer::null()
                    )))
                }),
                ("PFiiE", |__p| {
                    Box::new(Box::into_raw(Box::<Option<unsafe fn(i32) -> i32>>::new(
                        None,
                    )))
                }),
                ("PK1S", |__p| {
                    Box::new(Box::into_raw(Box::<*const S>::new(std::ptr::null())))
                }),
            ],
        );
        ::libcc2rs::Flow::Next
    }) {
        Ok(::libcc2rs::Flow::Next) => {}
        Err(__caught) => {
            if let Some(__thrown) = __caught.get::<*mut *mut i32>("Pi") {
                let mut p: *mut i32 = *__thrown;
                {
                    {
                        {
                            (*libcc2rs::cout_unsafe()).put_c_str((name) as *const libc::c_char);
                        };
                        {
                            (*libcc2rs::cout_unsafe()).put((p).is_null());
                        }
                    };
                    {
                        (*libcc2rs::cout_unsafe()).put('\n' as libc::c_char);
                    }
                };
            } else {
                unreachable!()
            }
        }
        _ => unreachable!(),
    };
}
pub unsafe fn test_2(mut name: *const libc::c_char) {
    match ::libcc2rs::catch::<()>(&["PKc"], || unsafe {
        ::libcc2rs::throw_unsafe(
            Box::leak(Box::new(std::ptr::null_mut())) as *mut *mut ::libc::c_void,
            "std::nullptr_t",
            [
                ("Dn", |__p| Box::new(__p)),
                ("Pi", |__p| {
                    Box::new(Box::into_raw(Box::<*mut i32>::new(std::ptr::null_mut())))
                }),
                ("PKc", |__p| {
                    Box::new(Box::into_raw(Box::<*const libc::c_char>::new(
                        std::ptr::null(),
                    )))
                }),
                ("Pv", |__p| {
                    Box::new(Box::into_raw(Box::<*mut ::libc::c_void>::new(
                        std::ptr::null_mut(),
                    )))
                }),
                ("P1S", |__p| {
                    Box::new(Box::into_raw(Box::<*mut S>::new(std::ptr::null_mut())))
                }),
                ("M1Si", |__p| {
                    Box::new(Box::into_raw(Box::<DataMemberPointer>::new(
                        DataMemberPointer::null(),
                    )))
                }),
                ("M1SFivE", |__p| {
                    Box::new(Box::into_raw(Box::<
                        MemberFunctionPointer<Option<unsafe fn(LvalueRef<S>) -> i32>>,
                    >::new(
                        MemberFunctionPointer::null()
                    )))
                }),
                ("PFiiE", |__p| {
                    Box::new(Box::into_raw(Box::<Option<unsafe fn(i32) -> i32>>::new(
                        None,
                    )))
                }),
                ("PK1S", |__p| {
                    Box::new(Box::into_raw(Box::<*const S>::new(std::ptr::null())))
                }),
            ],
        );
        ::libcc2rs::Flow::Next
    }) {
        Ok(::libcc2rs::Flow::Next) => {}
        Err(__caught) => {
            if let Some(__thrown) = __caught.get::<*mut *const libc::c_char>("PKc") {
                let mut p: *const libc::c_char = *__thrown;
                {
                    {
                        {
                            (*libcc2rs::cout_unsafe()).put_c_str((name) as *const libc::c_char);
                        };
                        {
                            (*libcc2rs::cout_unsafe()).put((p).is_null());
                        }
                    };
                    {
                        (*libcc2rs::cout_unsafe()).put('\n' as libc::c_char);
                    }
                };
            } else {
                unreachable!()
            }
        }
        _ => unreachable!(),
    };
}
pub unsafe fn test_3(mut name: *const libc::c_char) {
    match ::libcc2rs::catch::<()>(&["Pv"], || unsafe {
        ::libcc2rs::throw_unsafe(
            Box::leak(Box::new(std::ptr::null_mut())) as *mut *mut ::libc::c_void,
            "std::nullptr_t",
            [
                ("Dn", |__p| Box::new(__p)),
                ("Pi", |__p| {
                    Box::new(Box::into_raw(Box::<*mut i32>::new(std::ptr::null_mut())))
                }),
                ("PKc", |__p| {
                    Box::new(Box::into_raw(Box::<*const libc::c_char>::new(
                        std::ptr::null(),
                    )))
                }),
                ("Pv", |__p| {
                    Box::new(Box::into_raw(Box::<*mut ::libc::c_void>::new(
                        std::ptr::null_mut(),
                    )))
                }),
                ("P1S", |__p| {
                    Box::new(Box::into_raw(Box::<*mut S>::new(std::ptr::null_mut())))
                }),
                ("M1Si", |__p| {
                    Box::new(Box::into_raw(Box::<DataMemberPointer>::new(
                        DataMemberPointer::null(),
                    )))
                }),
                ("M1SFivE", |__p| {
                    Box::new(Box::into_raw(Box::<
                        MemberFunctionPointer<Option<unsafe fn(LvalueRef<S>) -> i32>>,
                    >::new(
                        MemberFunctionPointer::null()
                    )))
                }),
                ("PFiiE", |__p| {
                    Box::new(Box::into_raw(Box::<Option<unsafe fn(i32) -> i32>>::new(
                        None,
                    )))
                }),
                ("PK1S", |__p| {
                    Box::new(Box::into_raw(Box::<*const S>::new(std::ptr::null())))
                }),
            ],
        );
        ::libcc2rs::Flow::Next
    }) {
        Ok(::libcc2rs::Flow::Next) => {}
        Err(__caught) => {
            if let Some(__thrown) = __caught.get::<*mut *mut ::libc::c_void>("Pv") {
                let mut p: *mut ::libc::c_void = *__thrown;
                {
                    {
                        {
                            (*libcc2rs::cout_unsafe()).put_c_str((name) as *const libc::c_char);
                        };
                        {
                            (*libcc2rs::cout_unsafe()).put((p).is_null());
                        }
                    };
                    {
                        (*libcc2rs::cout_unsafe()).put('\n' as libc::c_char);
                    }
                };
            } else {
                unreachable!()
            }
        }
        _ => unreachable!(),
    };
}
pub unsafe fn test_4(mut name: *const libc::c_char) {
    match ::libcc2rs::catch::<()>(&["P1S"], || unsafe {
        ::libcc2rs::throw_unsafe(
            Box::leak(Box::new(std::ptr::null_mut())) as *mut *mut ::libc::c_void,
            "std::nullptr_t",
            [
                ("Dn", |__p| Box::new(__p)),
                ("Pi", |__p| {
                    Box::new(Box::into_raw(Box::<*mut i32>::new(std::ptr::null_mut())))
                }),
                ("PKc", |__p| {
                    Box::new(Box::into_raw(Box::<*const libc::c_char>::new(
                        std::ptr::null(),
                    )))
                }),
                ("Pv", |__p| {
                    Box::new(Box::into_raw(Box::<*mut ::libc::c_void>::new(
                        std::ptr::null_mut(),
                    )))
                }),
                ("P1S", |__p| {
                    Box::new(Box::into_raw(Box::<*mut S>::new(std::ptr::null_mut())))
                }),
                ("M1Si", |__p| {
                    Box::new(Box::into_raw(Box::<DataMemberPointer>::new(
                        DataMemberPointer::null(),
                    )))
                }),
                ("M1SFivE", |__p| {
                    Box::new(Box::into_raw(Box::<
                        MemberFunctionPointer<Option<unsafe fn(LvalueRef<S>) -> i32>>,
                    >::new(
                        MemberFunctionPointer::null()
                    )))
                }),
                ("PFiiE", |__p| {
                    Box::new(Box::into_raw(Box::<Option<unsafe fn(i32) -> i32>>::new(
                        None,
                    )))
                }),
                ("PK1S", |__p| {
                    Box::new(Box::into_raw(Box::<*const S>::new(std::ptr::null())))
                }),
            ],
        );
        ::libcc2rs::Flow::Next
    }) {
        Ok(::libcc2rs::Flow::Next) => {}
        Err(__caught) => {
            if let Some(__thrown) = __caught.get::<*mut *mut S>("P1S") {
                let mut p: *mut S = *__thrown;
                {
                    {
                        {
                            (*libcc2rs::cout_unsafe()).put_c_str((name) as *const libc::c_char);
                        };
                        {
                            (*libcc2rs::cout_unsafe()).put((p).is_null());
                        }
                    };
                    {
                        (*libcc2rs::cout_unsafe()).put('\n' as libc::c_char);
                    }
                };
            } else {
                unreachable!()
            }
        }
        _ => unreachable!(),
    };
}
pub unsafe fn test_5(mut name: *const libc::c_char) {
    match ::libcc2rs::catch::<()>(&["M1Si"], || unsafe {
        ::libcc2rs::throw_unsafe(
            Box::leak(Box::new(std::ptr::null_mut())) as *mut *mut ::libc::c_void,
            "std::nullptr_t",
            [
                ("Dn", |__p| Box::new(__p)),
                ("Pi", |__p| {
                    Box::new(Box::into_raw(Box::<*mut i32>::new(std::ptr::null_mut())))
                }),
                ("PKc", |__p| {
                    Box::new(Box::into_raw(Box::<*const libc::c_char>::new(
                        std::ptr::null(),
                    )))
                }),
                ("Pv", |__p| {
                    Box::new(Box::into_raw(Box::<*mut ::libc::c_void>::new(
                        std::ptr::null_mut(),
                    )))
                }),
                ("P1S", |__p| {
                    Box::new(Box::into_raw(Box::<*mut S>::new(std::ptr::null_mut())))
                }),
                ("M1Si", |__p| {
                    Box::new(Box::into_raw(Box::<DataMemberPointer>::new(
                        DataMemberPointer::null(),
                    )))
                }),
                ("M1SFivE", |__p| {
                    Box::new(Box::into_raw(Box::<
                        MemberFunctionPointer<Option<unsafe fn(LvalueRef<S>) -> i32>>,
                    >::new(
                        MemberFunctionPointer::null()
                    )))
                }),
                ("PFiiE", |__p| {
                    Box::new(Box::into_raw(Box::<Option<unsafe fn(i32) -> i32>>::new(
                        None,
                    )))
                }),
                ("PK1S", |__p| {
                    Box::new(Box::into_raw(Box::<*const S>::new(std::ptr::null())))
                }),
            ],
        );
        ::libcc2rs::Flow::Next
    }) {
        Ok(::libcc2rs::Flow::Next) => {}
        Err(__caught) => {
            if let Some(__thrown) = __caught.get::<*mut DataMemberPointer>("M1Si") {
                let mut p: DataMemberPointer = *__thrown;
                {
                    {
                        {
                            (*libcc2rs::cout_unsafe()).put_c_str((name) as *const libc::c_char);
                        };
                        {
                            (*libcc2rs::cout_unsafe()).put((p).is_null());
                        }
                    };
                    {
                        (*libcc2rs::cout_unsafe()).put('\n' as libc::c_char);
                    }
                };
            } else {
                unreachable!()
            }
        }
        _ => unreachable!(),
    };
}
pub unsafe fn test_6(mut name: *const libc::c_char) {
    match ::libcc2rs::catch::<()>(&["M1SFivE"], || unsafe {
        ::libcc2rs::throw_unsafe(
            Box::leak(Box::new(std::ptr::null_mut())) as *mut *mut ::libc::c_void,
            "std::nullptr_t",
            [
                ("Dn", |__p| Box::new(__p)),
                ("Pi", |__p| {
                    Box::new(Box::into_raw(Box::<*mut i32>::new(std::ptr::null_mut())))
                }),
                ("PKc", |__p| {
                    Box::new(Box::into_raw(Box::<*const libc::c_char>::new(
                        std::ptr::null(),
                    )))
                }),
                ("Pv", |__p| {
                    Box::new(Box::into_raw(Box::<*mut ::libc::c_void>::new(
                        std::ptr::null_mut(),
                    )))
                }),
                ("P1S", |__p| {
                    Box::new(Box::into_raw(Box::<*mut S>::new(std::ptr::null_mut())))
                }),
                ("M1Si", |__p| {
                    Box::new(Box::into_raw(Box::<DataMemberPointer>::new(
                        DataMemberPointer::null(),
                    )))
                }),
                ("M1SFivE", |__p| {
                    Box::new(Box::into_raw(Box::<
                        MemberFunctionPointer<Option<unsafe fn(LvalueRef<S>) -> i32>>,
                    >::new(
                        MemberFunctionPointer::null()
                    )))
                }),
                ("PFiiE", |__p| {
                    Box::new(Box::into_raw(Box::<Option<unsafe fn(i32) -> i32>>::new(
                        None,
                    )))
                }),
                ("PK1S", |__p| {
                    Box::new(Box::into_raw(Box::<*const S>::new(std::ptr::null())))
                }),
            ],
        );
        ::libcc2rs::Flow::Next
    }) {
        Ok(::libcc2rs::Flow::Next) => {}
        Err(__caught) => {
            if let Some(__thrown) = __caught.get::<*mut MemberFunctionPointer<
                Option<unsafe fn(LvalueRef<S>) -> i32>,
            >>("M1SFivE")
            {
                let mut p: MemberFunctionPointer<Option<unsafe fn(LvalueRef<S>) -> i32>> =
                    *__thrown;
                {
                    {
                        {
                            (*libcc2rs::cout_unsafe()).put_c_str((name) as *const libc::c_char);
                        };
                        {
                            (*libcc2rs::cout_unsafe()).put((p).is_null());
                        }
                    };
                    {
                        (*libcc2rs::cout_unsafe()).put('\n' as libc::c_char);
                    }
                };
            } else {
                unreachable!()
            }
        }
        _ => unreachable!(),
    };
}
pub unsafe fn test_7(mut name: *const libc::c_char) {
    match ::libcc2rs::catch::<()>(&["PFiiE"], || unsafe {
        ::libcc2rs::throw_unsafe(
            Box::leak(Box::new(std::ptr::null_mut())) as *mut *mut ::libc::c_void,
            "std::nullptr_t",
            [
                ("Dn", |__p| Box::new(__p)),
                ("Pi", |__p| {
                    Box::new(Box::into_raw(Box::<*mut i32>::new(std::ptr::null_mut())))
                }),
                ("PKc", |__p| {
                    Box::new(Box::into_raw(Box::<*const libc::c_char>::new(
                        std::ptr::null(),
                    )))
                }),
                ("Pv", |__p| {
                    Box::new(Box::into_raw(Box::<*mut ::libc::c_void>::new(
                        std::ptr::null_mut(),
                    )))
                }),
                ("P1S", |__p| {
                    Box::new(Box::into_raw(Box::<*mut S>::new(std::ptr::null_mut())))
                }),
                ("M1Si", |__p| {
                    Box::new(Box::into_raw(Box::<DataMemberPointer>::new(
                        DataMemberPointer::null(),
                    )))
                }),
                ("M1SFivE", |__p| {
                    Box::new(Box::into_raw(Box::<
                        MemberFunctionPointer<Option<unsafe fn(LvalueRef<S>) -> i32>>,
                    >::new(
                        MemberFunctionPointer::null()
                    )))
                }),
                ("PFiiE", |__p| {
                    Box::new(Box::into_raw(Box::<Option<unsafe fn(i32) -> i32>>::new(
                        None,
                    )))
                }),
                ("PK1S", |__p| {
                    Box::new(Box::into_raw(Box::<*const S>::new(std::ptr::null())))
                }),
            ],
        );
        ::libcc2rs::Flow::Next
    }) {
        Ok(::libcc2rs::Flow::Next) => {}
        Err(__caught) => {
            if let Some(__thrown) = __caught.get::<*mut Option<unsafe fn(i32) -> i32>>("PFiiE") {
                let mut p: Option<unsafe fn(i32) -> i32> = *__thrown;
                {
                    {
                        {
                            (*libcc2rs::cout_unsafe()).put_c_str((name) as *const libc::c_char);
                        };
                        {
                            (*libcc2rs::cout_unsafe()).put((p).is_none());
                        }
                    };
                    {
                        (*libcc2rs::cout_unsafe()).put('\n' as libc::c_char);
                    }
                };
            } else {
                unreachable!()
            }
        }
        _ => unreachable!(),
    };
}
pub unsafe fn test_8(mut name: *const libc::c_char) {
    match ::libcc2rs::catch::<()>(&["Dn"], || unsafe {
        ::libcc2rs::throw_unsafe(
            Box::leak(Box::new(std::ptr::null_mut())) as *mut *mut ::libc::c_void,
            "std::nullptr_t",
            [
                ("Dn", |__p| Box::new(__p)),
                ("Pi", |__p| {
                    Box::new(Box::into_raw(Box::<*mut i32>::new(std::ptr::null_mut())))
                }),
                ("PKc", |__p| {
                    Box::new(Box::into_raw(Box::<*const libc::c_char>::new(
                        std::ptr::null(),
                    )))
                }),
                ("Pv", |__p| {
                    Box::new(Box::into_raw(Box::<*mut ::libc::c_void>::new(
                        std::ptr::null_mut(),
                    )))
                }),
                ("P1S", |__p| {
                    Box::new(Box::into_raw(Box::<*mut S>::new(std::ptr::null_mut())))
                }),
                ("M1Si", |__p| {
                    Box::new(Box::into_raw(Box::<DataMemberPointer>::new(
                        DataMemberPointer::null(),
                    )))
                }),
                ("M1SFivE", |__p| {
                    Box::new(Box::into_raw(Box::<
                        MemberFunctionPointer<Option<unsafe fn(LvalueRef<S>) -> i32>>,
                    >::new(
                        MemberFunctionPointer::null()
                    )))
                }),
                ("PFiiE", |__p| {
                    Box::new(Box::into_raw(Box::<Option<unsafe fn(i32) -> i32>>::new(
                        None,
                    )))
                }),
                ("PK1S", |__p| {
                    Box::new(Box::into_raw(Box::<*const S>::new(std::ptr::null())))
                }),
            ],
        );
        ::libcc2rs::Flow::Next
    }) {
        Ok(::libcc2rs::Flow::Next) => {}
        Err(__caught) => {
            if let Some(__thrown) = __caught.get::<*mut *mut ::libc::c_void>("Dn") {
                let mut p: *mut ::libc::c_void = *__thrown;
                {
                    {
                        {
                            (*libcc2rs::cout_unsafe()).put_c_str((name) as *const libc::c_char);
                        };
                        {
                            (*libcc2rs::cout_unsafe()).put(true);
                        }
                    };
                    {
                        (*libcc2rs::cout_unsafe()).put('\n' as libc::c_char);
                    }
                };
            } else {
                unreachable!()
            }
        }
        _ => unreachable!(),
    };
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    test_1(c"int".as_ptr());
    test_2(c"char".as_ptr());
    test_3(c"void".as_ptr());
    test_4(c"S".as_ptr());
    test_5(c"member".as_ptr());
    test_6(c"method".as_ptr());
    test_7(c"function".as_ptr());
    test_8(c"nullptr".as_ptr());
    match ::libcc2rs::catch::<()>(&["i", "PK1S", "..."], || unsafe {
        ::libcc2rs::throw_unsafe(
            Box::leak(Box::new(std::ptr::null_mut())) as *mut *mut ::libc::c_void,
            "std::nullptr_t",
            [
                ("Dn", |__p| Box::new(__p)),
                ("Pi", |__p| {
                    Box::new(Box::into_raw(Box::<*mut i32>::new(std::ptr::null_mut())))
                }),
                ("PKc", |__p| {
                    Box::new(Box::into_raw(Box::<*const libc::c_char>::new(
                        std::ptr::null(),
                    )))
                }),
                ("Pv", |__p| {
                    Box::new(Box::into_raw(Box::<*mut ::libc::c_void>::new(
                        std::ptr::null_mut(),
                    )))
                }),
                ("P1S", |__p| {
                    Box::new(Box::into_raw(Box::<*mut S>::new(std::ptr::null_mut())))
                }),
                ("M1Si", |__p| {
                    Box::new(Box::into_raw(Box::<DataMemberPointer>::new(
                        DataMemberPointer::null(),
                    )))
                }),
                ("M1SFivE", |__p| {
                    Box::new(Box::into_raw(Box::<
                        MemberFunctionPointer<Option<unsafe fn(LvalueRef<S>) -> i32>>,
                    >::new(
                        MemberFunctionPointer::null()
                    )))
                }),
                ("PFiiE", |__p| {
                    Box::new(Box::into_raw(Box::<Option<unsafe fn(i32) -> i32>>::new(
                        None,
                    )))
                }),
                ("PK1S", |__p| {
                    Box::new(Box::into_raw(Box::<*const S>::new(std::ptr::null())))
                }),
            ],
        );
        ::libcc2rs::Flow::Next
    }) {
        Ok(::libcc2rs::Flow::Next) => {}
        Err(__caught) => {
            if let Some(__thrown) = __caught.get::<*mut i32>("i") {
                {
                    (*libcc2rs::cout_unsafe())
                        .put_c_str((c"int\n".as_ptr()) as *const libc::c_char);
                };
            } else if let Some(__thrown) = __caught.get::<*mut *const S>("PK1S") {
                let p: *const *const S = __thrown;
                {
                    {
                        {
                            (*libcc2rs::cout_unsafe())
                                .put_c_str((c"reference".as_ptr()) as *const libc::c_char);
                        };
                        {
                            (*libcc2rs::cout_unsafe()).put(!(!(*p).is_null()));
                        }
                    };
                    {
                        (*libcc2rs::cout_unsafe()).put('\n' as libc::c_char);
                    }
                };
            } else {
                {
                    (*libcc2rs::cout_unsafe())
                        .put_c_str((c"any\n".as_ptr()) as *const libc::c_char);
                };
            }
        }
        _ => unreachable!(),
    };
    match ::libcc2rs::catch::<()>(&["Dn"], || unsafe {
        match ::libcc2rs::catch::<()>(&["P1S"], || unsafe {
            ::libcc2rs::throw_unsafe(
                Box::leak(Box::new(std::ptr::null_mut())) as *mut *mut ::libc::c_void,
                "std::nullptr_t",
                [
                    ("Dn", |__p| Box::new(__p)),
                    ("Pi", |__p| {
                        Box::new(Box::into_raw(Box::<*mut i32>::new(std::ptr::null_mut())))
                    }),
                    ("PKc", |__p| {
                        Box::new(Box::into_raw(Box::<*const libc::c_char>::new(
                            std::ptr::null(),
                        )))
                    }),
                    ("Pv", |__p| {
                        Box::new(Box::into_raw(Box::<*mut ::libc::c_void>::new(
                            std::ptr::null_mut(),
                        )))
                    }),
                    ("P1S", |__p| {
                        Box::new(Box::into_raw(Box::<*mut S>::new(std::ptr::null_mut())))
                    }),
                    ("M1Si", |__p| {
                        Box::new(Box::into_raw(Box::<DataMemberPointer>::new(
                            DataMemberPointer::null(),
                        )))
                    }),
                    ("M1SFivE", |__p| {
                        Box::new(Box::into_raw(Box::<
                            MemberFunctionPointer<Option<unsafe fn(LvalueRef<S>) -> i32>>,
                        >::new(
                            MemberFunctionPointer::null()
                        )))
                    }),
                    ("PFiiE", |__p| {
                        Box::new(Box::into_raw(Box::<Option<unsafe fn(i32) -> i32>>::new(
                            None,
                        )))
                    }),
                    ("PK1S", |__p| {
                        Box::new(Box::into_raw(Box::<*const S>::new(std::ptr::null())))
                    }),
                ],
            );
            ::libcc2rs::Flow::Next
        }) {
            Ok(::libcc2rs::Flow::Next) => {}
            Err(__caught) => {
                if let Some(__thrown) = __caught.get::<*mut *mut S>("P1S") {
                    ::libcc2rs::rethrow();
                } else {
                    unreachable!()
                }
            }
            _ => unreachable!(),
        };
        ::libcc2rs::Flow::Next
    }) {
        Ok(::libcc2rs::Flow::Next) => {}
        Err(__caught) => {
            if let Some(__thrown) = __caught.get::<*mut *mut ::libc::c_void>("Dn") {
                {
                    (*libcc2rs::cout_unsafe())
                        .put_c_str((c"rethrown\n".as_ptr()) as *const libc::c_char);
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
