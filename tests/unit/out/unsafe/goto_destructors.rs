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
pub struct itimerspec {
    pub it_interval: ::libc::timespec,
    pub it_value: ::libc::timespec,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub union sigval {
    pub sival_int: i32,
    pub sival_ptr: *mut ::libc::c_void,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_default_delete_T_ {
    __empty: u8,
}
impl std_default_delete_T_ {
    pub unsafe fn operator_call(this: LvalueRef<Const<Self>>, mut p: *mut T) {
        let this = (this.as_ptr() as *const std_default_delete_T_);
        const _: () = assert!(true, "!is_void<T>::value");;
        const _: () = assert!(((::std::mem::size_of::<T>()) > (0_usize)), "sizeof(T) > 0");;
        {
            let __p = p;
            if !__p.is_null() {
                Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
                ::std::mem::drop(Box::from_raw(__p))
            }
        };
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___unique_ptr_data_T_ptr__std_default_delete_T___true_ {
    pub pointer_: *mut T,
}
impl std___unique_ptr_data_T_ptr__std_default_delete_T___true_ {
    pub unsafe fn constructor_2(this: *mut Self, mut p: *mut T) {
        (&raw mut (*this).pointer_).write(p);
    }
    pub unsafe fn __destroy(this: LvalueRef<Self>, mut p: *mut T) {
        let this =
            (this.as_ptr() as *mut std___unique_ptr_data_T_ptr__std_default_delete_T___true_);
        let mut deleter: std_default_delete_T_ = <std_default_delete_T_>::default();
        std_default_delete_T_::operator_call(LvalueRef::bind(&raw const deleter), p);
    }
}
impl std_unique_ptr_T__std_default_delete_T__ {
    pub unsafe fn constructor_3_1(this: *mut Self, mut p: *mut T) {
        std___unique_ptr_data_T_ptr__std_default_delete_T___true_::constructor_2(
            &raw mut (*this).data_,
            p,
        );
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
pub struct std_unique_ptr_T__std_default_delete_T__ {
    data_: std___unique_ptr_data_T_ptr__std_default_delete_T___true_,
}
impl std_unique_ptr_T__std_default_delete_T__ {
    pub unsafe fn operator_arrow(this: LvalueRef<Const<Self>>) -> *mut T {
        let this = (this.as_ptr() as *const std_unique_ptr_T__std_default_delete_T__);
        return (*this).data_.pointer_;
    }
    pub unsafe fn to_bool(this: LvalueRef<Const<Self>>) -> bool {
        let this = (this.as_ptr() as *const std_unique_ptr_T__std_default_delete_T__);
        return !(((*this).data_.pointer_).is_null());
    }
}
impl Destructible for std_unique_ptr_T__std_default_delete_T__ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = (this.as_ptr() as *mut std_unique_ptr_T__std_default_delete_T__);
        if !(((*this).data_.pointer_).is_null()) {
            ({
                let _p: *mut T = (*this).data_.pointer_;
                std___unique_ptr_data_T_ptr__std_default_delete_T___true_::__destroy(
                    LvalueRef::bind(&raw mut (*this).data_),
                    _p,
                )
            });
        }
        (*this).data_.pointer_ = std::ptr::null_mut();
    }
}
pub unsafe fn make_unique_0(
    __return: *mut std_unique_ptr_T__std_default_delete_T__,
    args: RvalueRef<i32>,
) {
    let args = (args.as_ptr() as *mut i32);
    std_unique_ptr_T__std_default_delete_T__::constructor_3_1(__return, {
        let __p: *mut T = Box::leak(Box::new(<T>::zero_init()));
        T::constructor_1(__p, (*args));
        __p
    });
    return;
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
pub struct T {
    pub id: i32,
}
impl T {
    pub unsafe fn constructor_1(this: *mut Self, mut i: i32) {
        (&raw mut (*this).id).write(i);
        {
            {
                {
                    (*libcc2rs::cout_unsafe()).put_str(
                        ::std::ffi::CStr::from_ptr((c"+".as_ptr()) as *const libc::c_char)
                            .to_bytes(),
                    );
                };
                {
                    (*libcc2rs::cout_unsafe()).put(((*this).id));
                }
            };
            {
                (*libcc2rs::cout_unsafe()).put((' ' as libc::c_char));
            }
        };
    }
    pub unsafe fn to_bool(this: LvalueRef<Const<Self>>) -> bool {
        let this = (this.as_ptr() as *const T);
        return (((*this).id) > (0));
    }
}
impl Destructible for T {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = (this.as_ptr() as *mut T);
        {
            {
                {
                    (*libcc2rs::cout_unsafe()).put_str(
                        ::std::ffi::CStr::from_ptr((c"-".as_ptr()) as *const libc::c_char)
                            .to_bytes(),
                    );
                };
                {
                    (*libcc2rs::cout_unsafe()).put(((*this).id));
                }
            };
            {
                (*libcc2rs::cout_unsafe()).put((' ' as libc::c_char));
            }
        };
        (*this).id = -1_i32;
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
pub struct M {
    pub t: T,
}
impl M {
    pub unsafe fn constructor_1(this: *mut Self) {
        T::constructor_1(&raw mut (*this).t, 9);
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).t));
            }
        });
    }
}
impl Destructible for M {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = (this.as_ptr() as *mut M);
        '__body: {
            let mut i: i32 = 0_i32;
            let mut l: T = unsafe { <T>::zero_init() };
            let mut _dtor_l = None;
            goto_block!({
                '__entry: {
                    i = 0;
                    l = {
                        let mut __v: T = ZeroInitialization::zero_init();
                        T::constructor_1(&raw mut __v, 8);
                        __v
                    };
                    _dtor_l = Some(DestroyGuard::new(&raw mut l));
                }
                'again: {
                    if ((i.postfix_inc()) < (2)) {
                        object!(k, T::constructor_1(7));
                        goto!('again);
                    }
                    {
                        (*libcc2rs::cout_unsafe()).put_str(
                            ::std::ffi::CStr::from_ptr((c"m ".as_ptr()) as *const libc::c_char)
                                .to_bytes(),
                        );
                    };
                }
            });
        }
        Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).t));
    }
}
pub unsafe fn loops_1(mut n: i32) {
    goto_block!({
        '__entry: {
            {
                object!(a, T::constructor_1(1));
                'loop_: while ((a.id) < (n)) {
                    'for_body: {
                        object!(b, T::constructor_1(2));
                        {
                            let mut i: i32 = 0;
                            'loop_: while ((i) < (4)) {
                                'for_body: {
                                    object!(c, T::constructor_1(3));
                                    object!(d, T::constructor_1(4));
                                    if ((i) == (0)) {
                                        break 'for_body;
                                    }
                                    if ((a.id) == (1)) {
                                        break 'loop_;
                                    }
                                    {
                                        (*libcc2rs::cout_unsafe()).put_str(
                                            ::std::ffi::CStr::from_ptr(
                                                (c"in ".as_ptr()) as *const libc::c_char,
                                            )
                                            .to_bytes(),
                                        );
                                    };
                                    if ((a.id) == (3)) {
                                        goto!('out);
                                    }
                                    if ((i) > (5)) {
                                        break 'loop_;
                                    }
                                }
                                i.postfix_inc();
                            }
                        }
                        {
                            (*libcc2rs::cout_unsafe()).put_str(
                                ::std::ffi::CStr::from_ptr((c"| ".as_ptr()) as *const libc::c_char)
                                    .to_bytes(),
                            );
                        };
                    }
                    a.id.postfix_inc();
                }
            }
        }
        'out: {
            {
                (*libcc2rs::cout_unsafe()).put_str(
                    ::std::ffi::CStr::from_ptr((c"out\n".as_ptr()) as *const libc::c_char)
                        .to_bytes(),
                );
            };
        }
    });
}
pub unsafe fn sw_2(mut n: i32) -> i32 {
    let mut p: std_unique_ptr_T__std_default_delete_T__ =
        unsafe { <std_unique_ptr_T__std_default_delete_T__>::zero_init() };
    let mut _dtor_p = None;
    let mut e: T = unsafe { <T>::zero_init() };
    let mut _dtor_e = None;
    goto_block!({
        '__entry: {
            p = {
                temporary!(__tmp_0: i32 = ZeroInitialization::zero_init());
                {
                    let mut __v: std_unique_ptr_T__std_default_delete_T__ =
                        ZeroInitialization::zero_init();
                    ({
                        temporary!(__tmp_0 = 5);
                        make_unique_0(&raw mut __v, RvalueRef::bind(&mut __tmp_0))
                    });
                    __v
                }
            };
            _dtor_p = Some(DestroyGuard::new(&raw mut p));
            switch!(match n {
                __v if __v == 0 => {
                    {
                        object!(a, T::constructor_1(6));
                        if ((*std_unique_ptr_T__std_default_delete_T__::operator_arrow(
                            LvalueRef::bind(&raw const p),
                        ))
                        .id != 0)
                        {
                            goto!('two);
                        }
                        {
                            (*libcc2rs::cout_unsafe()).put_str(
                                ::std::ffi::CStr::from_ptr((c"no".as_ptr()) as *const libc::c_char)
                                    .to_bytes(),
                            );
                        };
                    }
                    break;
                }
                __v if __v == 2 => 'two: {
                    {
                        (*libcc2rs::cout_unsafe()).put_str(
                            ::std::ffi::CStr::from_ptr((c"two ".as_ptr()) as *const libc::c_char)
                                .to_bytes(),
                        );
                    };
                    break;
                }
                _ => {
                    {
                        object!(z, T::constructor_1(10));
                        break;
                    }
                }
            });
            e = {
                let mut __v: T = ZeroInitialization::zero_init();
                T::constructor_1(&raw mut __v, 11);
                __v
            };
            _dtor_e = Some(DestroyGuard::new(&raw mut e));
            if !((n) == (1)) {
                goto!('__l0);
            }
            {
                object!(f, T::constructor_1(12));
                if std_unique_ptr_T__std_default_delete_T__::to_bool(LvalueRef::bind(&raw const p))
                {
                    goto!('end);
                }
            }
            goto!('__l1);
        }
        '__l0: {}
        'end: {
            {
                (*libcc2rs::cout_unsafe()).put_str(
                    ::std::ffi::CStr::from_ptr((c"end ".as_ptr()) as *const libc::c_char)
                        .to_bytes(),
                );
            };
        }
        '__l1: {
            _dtor_e = None;
            return (*std_unique_ptr_T__std_default_delete_T__::operator_arrow(LvalueRef::bind(
                &raw const p,
            )))
            .id;
        }
    });
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn thrower_3(mut n: i32) {
    let mut a: T = unsafe { <T>::zero_init() };
    let mut _dtor_a = None;
    let mut i: i32 = 0_i32;
    let mut b: T = unsafe { <T>::zero_init() };
    let mut _dtor_b = None;
    goto_block!({
        '__entry: {
            a = {
                let mut __v: T = ZeroInitialization::zero_init();
                T::constructor_1(&raw mut __v, 1);
                __v
            };
            _dtor_a = Some(DestroyGuard::new(&raw mut a));
            i = 0;
        }
        'again: {
            b = {
                let mut __v: T = ZeroInitialization::zero_init();
                T::constructor_1(&raw mut __v, 2);
                __v
            };
            _dtor_b = Some(DestroyGuard::new(&raw mut b));
            if ((i.postfix_inc()) < (n)) {
                {
                    _dtor_b = None;
                    goto!('again);
                };
            }
            ::libcc2rs::throw_unsafe(
                (Box::leak(Box::new(i)) as *mut i32),
                "int",
                [("i", |__p| Box::new(__p))],
            );
        }
    });
}
pub unsafe fn trying_4(mut n: i32) -> i32 {
    let mut a: T = unsafe { <T>::zero_init() };
    let mut _dtor_a = None;
    let mut b: T = unsafe { <T>::zero_init() };
    let mut _dtor_b = None;
    goto_block!({
        '__entry: {
            a = {
                let mut __v: T = ZeroInitialization::zero_init();
                T::constructor_1(&raw mut __v, 1);
                __v
            };
            _dtor_a = Some(DestroyGuard::new(&raw mut a));
        }
        'again: {
            b = {
                let mut __v: T = ZeroInitialization::zero_init();
                T::constructor_1(&raw mut __v, 2);
                __v
            };
            _dtor_b = Some(DestroyGuard::new(&raw mut b));
            match ::libcc2rs::catch::<i32>(&["..."], || unsafe {
                object!(c, T::constructor_1(3));
                if ((n.postfix_dec()) > (0)) {
                    return ::libcc2rs::Flow::Goto(0);
                }
                if ((n) == (-1_i32)) {
                    return ::libcc2rs::Flow::Return(5);
                };
                ::libcc2rs::Flow::Next
            }) {
                Ok(::libcc2rs::Flow::Next) => {}
                Ok(::libcc2rs::Flow::Return(__value)) => {
                    return __value;
                }
                Ok(::libcc2rs::Flow::Goto(0)) => {
                    {
                        _dtor_b = None;
                        goto!('again);
                    };
                }
                Err(__caught) => {}
                _ => unreachable!(),
            };
            return 0;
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
    loops_1(1);
    loops_1(4);
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (4)) {
            'for_body: {
                {
                    {
                        let mut __tmp_1 = { sw_2(i) };
                        (*libcc2rs::cout_unsafe()).put((__tmp_1));
                    };
                    {
                        (*libcc2rs::cout_unsafe()).put(('\n' as libc::c_char));
                    }
                };
            }
            i.postfix_inc();
        }
    }
    {
        object!(m, M::constructor_1());
    }
    {
        (*libcc2rs::cout_unsafe()).put(('\n' as libc::c_char));
    };
    match ::libcc2rs::catch::<()>(&["i"], || unsafe {
        thrower_3(2);
        ::libcc2rs::Flow::Next
    }) {
        Ok(::libcc2rs::Flow::Next) => {}
        Err(__caught) => {
            if let Some(__thrown) = __caught.get::<*mut i32>("i") {
                let mut i: i32 = (*__thrown);
                {
                    {
                        (*libcc2rs::cout_unsafe()).put((i));
                    };
                    {
                        (*libcc2rs::cout_unsafe()).put(('\n' as libc::c_char));
                    }
                };
            } else {
                unreachable!()
            }
        }
        _ => unreachable!(),
    };
    {
        {
            let mut __tmp_2 = { trying_4(2) };
            (*libcc2rs::cout_unsafe()).put((__tmp_2));
        };
        {
            (*libcc2rs::cout_unsafe()).put(('\n' as libc::c_char));
        }
    };
    let mut l: FnPtr<fn(i32) -> i32> = FnPtr::<fn(i32) -> i32>::new(|mut k: i32| -> i32 {
        unsafe {
            let mut q: T = unsafe { <T>::zero_init() };
            let mut _dtor_q = None;
            let mut w: T = unsafe { <T>::zero_init() };
            let mut _dtor_w = None;
            goto_block!({
                '__entry: {
                    q = {
                        let mut __v: T = ZeroInitialization::zero_init();
                        T::constructor_1(&raw mut __v, 1);
                        __v
                    };
                    _dtor_q = Some(DestroyGuard::new(&raw mut q));
                }
                're: {
                    w = {
                        let mut __v: T = ZeroInitialization::zero_init();
                        T::constructor_1(&raw mut __v, 2);
                        __v
                    };
                    _dtor_w = Some(DestroyGuard::new(&raw mut w));
                    if (k.postfix_dec() != 0) {
                        {
                            _dtor_w = None;
                            goto!('re);
                        };
                    }
                    return k;
                }
            });
            panic!("ub: non-void function does not return a value")
        }
    });
    {
        {
            let mut __tmp_3 = { l.call(2) };
            (*libcc2rs::cout_unsafe()).put((__tmp_3));
        };
        {
            (*libcc2rs::cout_unsafe()).put(('\n' as libc::c_char));
        }
    };
    0
}
impl MoveAssignable for std_unique_ptr_T__std_default_delete_T__ {
    unsafe fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!("std_unique_ptr_T__std_default_delete_T__::move_assign is never defined")
    }
}
pub unsafe fn __cpp2rust_init_globals() {}
