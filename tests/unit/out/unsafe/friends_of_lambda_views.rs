#![allow(unsafe_op_in_unsafe_fn)]
extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::unsafe_model::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
pub unsafe fn operator_eq_0(
    x: LvalueRef<Const<View__lambda_at_friends_of_lambda_views_cpp_17_13___It>>,
    y: LvalueRef<Const<View__lambda_at_friends_of_lambda_views_cpp_17_13___It>>,
) -> bool {
    let x = (x.as_ptr() as *const View__lambda_at_friends_of_lambda_views_cpp_17_13___It);
    let y = (y.as_ptr() as *const View__lambda_at_friends_of_lambda_views_cpp_17_13___It);
    return (((*x).cur) == ((*y).cur));
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct View__lambda_at_friends_of_lambda_views_cpp_17_13___It {
    pub cur: i32,
}
impl View__lambda_at_friends_of_lambda_views_cpp_17_13___It {
    pub unsafe fn constructor_1(this: *mut Self, mut c: i32) {
        (&raw mut (*this).cur).write(c);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, Trivial)]
pub struct View__lambda_at_friends_of_lambda_views_cpp_17_13__ {
    pub p: FnPtr<fn(i32) -> i32>,
}
impl View__lambda_at_friends_of_lambda_views_cpp_17_13__ {
    pub unsafe fn begin(
        this: LvalueRef<Self>,
    ) -> View__lambda_at_friends_of_lambda_views_cpp_17_13___It {
        let this = (this.as_ptr() as *mut View__lambda_at_friends_of_lambda_views_cpp_17_13__);
        return {
            let mut __v: View__lambda_at_friends_of_lambda_views_cpp_17_13___It =
                ZeroInitialization::zero_init();
            View__lambda_at_friends_of_lambda_views_cpp_17_13___It::constructor_1(&raw mut __v, 1);
            __v
        };
    }
    pub unsafe fn end(
        this: LvalueRef<Self>,
    ) -> View__lambda_at_friends_of_lambda_views_cpp_17_13___It {
        let this = (this.as_ptr() as *mut View__lambda_at_friends_of_lambda_views_cpp_17_13__);
        return {
            let mut __v: View__lambda_at_friends_of_lambda_views_cpp_17_13___It =
                ZeroInitialization::zero_init();
            View__lambda_at_friends_of_lambda_views_cpp_17_13___It::constructor_1(&raw mut __v, 1);
            __v
        };
    }
}
pub unsafe fn operator_eq_1(
    x: LvalueRef<Const<View__lambda_at_friends_of_lambda_views_cpp_18_13___It>>,
    y: LvalueRef<Const<View__lambda_at_friends_of_lambda_views_cpp_18_13___It>>,
) -> bool {
    let x = (x.as_ptr() as *const View__lambda_at_friends_of_lambda_views_cpp_18_13___It);
    let y = (y.as_ptr() as *const View__lambda_at_friends_of_lambda_views_cpp_18_13___It);
    return (((*x).cur) == ((*y).cur));
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct View__lambda_at_friends_of_lambda_views_cpp_18_13___It {
    pub cur: i32,
}
impl View__lambda_at_friends_of_lambda_views_cpp_18_13___It {
    pub unsafe fn constructor_1(this: *mut Self, mut c: i32) {
        (&raw mut (*this).cur).write(c);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, Trivial)]
pub struct View__lambda_at_friends_of_lambda_views_cpp_18_13__ {
    pub p: FnPtr<fn(i32) -> i32>,
}
impl View__lambda_at_friends_of_lambda_views_cpp_18_13__ {
    pub unsafe fn begin(
        this: LvalueRef<Self>,
    ) -> View__lambda_at_friends_of_lambda_views_cpp_18_13___It {
        let this = (this.as_ptr() as *mut View__lambda_at_friends_of_lambda_views_cpp_18_13__);
        return {
            let mut __v: View__lambda_at_friends_of_lambda_views_cpp_18_13___It =
                ZeroInitialization::zero_init();
            View__lambda_at_friends_of_lambda_views_cpp_18_13___It::constructor_1(&raw mut __v, 1);
            __v
        };
    }
    pub unsafe fn end(
        this: LvalueRef<Self>,
    ) -> View__lambda_at_friends_of_lambda_views_cpp_18_13___It {
        let this = (this.as_ptr() as *mut View__lambda_at_friends_of_lambda_views_cpp_18_13__);
        return {
            let mut __v: View__lambda_at_friends_of_lambda_views_cpp_18_13___It =
                ZeroInitialization::zero_init();
            View__lambda_at_friends_of_lambda_views_cpp_18_13___It::constructor_1(&raw mut __v, 1);
            __v
        };
    }
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    let mut l1: FnPtr<fn(i32) -> i32> = FnPtr::<fn(i32) -> i32>::new(|mut x: i32| -> i32 {
        unsafe {
            return ((x) % (2));
        }
    });
    let mut l2: FnPtr<fn(i32) -> i32> = FnPtr::<fn(i32) -> i32>::new(|mut x: i32| -> i32 {
        unsafe {
            return ((x) % (2));
        }
    });
    let mut a: View__lambda_at_friends_of_lambda_views_cpp_17_13__ =
        View__lambda_at_friends_of_lambda_views_cpp_17_13__ { p: l1.copy_from() };
    let mut b: View__lambda_at_friends_of_lambda_views_cpp_18_13__ =
        View__lambda_at_friends_of_lambda_views_cpp_18_13__ { p: l2.copy_from() };
    {
        temporary!(__tmp_0: View__lambda_at_friends_of_lambda_views_cpp_17_13___It = ZeroInitialization::zero_init());
        temporary!(__tmp_1: View__lambda_at_friends_of_lambda_views_cpp_17_13___It = ZeroInitialization::zero_init());
        temporary!(__tmp_2: View__lambda_at_friends_of_lambda_views_cpp_18_13___It = ZeroInitialization::zero_init());
        temporary!(__tmp_3: View__lambda_at_friends_of_lambda_views_cpp_18_13___It = ZeroInitialization::zero_init());
        libc::printf(
            c"%d %d\n".as_ptr() as *const libc::c_char,
            (({
                temporary!(
                    __tmp_0 = View__lambda_at_friends_of_lambda_views_cpp_17_13__::begin(
                        LvalueRef::bind(&raw mut a),
                    )
                );
                temporary!(
                    __tmp_1 = View__lambda_at_friends_of_lambda_views_cpp_17_13__::end(
                        LvalueRef::bind(&raw mut a),
                    )
                );
                operator_eq_0(LvalueRef::bind(&mut __tmp_0), LvalueRef::bind(&mut __tmp_1))
            }) as i32),
            (({
                temporary!(
                    __tmp_2 = View__lambda_at_friends_of_lambda_views_cpp_18_13__::begin(
                        LvalueRef::bind(&raw mut b),
                    )
                );
                temporary!(
                    __tmp_3 = View__lambda_at_friends_of_lambda_views_cpp_18_13__::end(
                        LvalueRef::bind(&raw mut b),
                    )
                );
                operator_eq_1(LvalueRef::bind(&mut __tmp_2), LvalueRef::bind(&mut __tmp_3))
            }) as i32),
        )
    };
    0
}
pub unsafe fn __cpp2rust_init_globals() {}
