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
pub struct std_default_delete_Point_ {
    __empty: u8,
}
impl std_default_delete_Point_ {
    pub unsafe fn operator_call(this: LvalueRef<Const<Self>>, mut p: *mut Point) {
        let this = (this.as_ptr() as *const std_default_delete_Point_);
        const _: () = assert!(true, "!is_void<T>::value");;
        const _: () = assert!(
            ((::std::mem::size_of::<Point>()) > (0_usize)),
            "sizeof(T) > 0"
        );;
        {
            let __p = p;
            if !__p.is_null() {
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
pub struct std___unique_ptr_data_Point_ptr__std_default_delete_Point___true_ {
    pub pointer_: *mut Point,
}
impl std___unique_ptr_data_Point_ptr__std_default_delete_Point___true_ {
    pub unsafe fn constructor_2(this: *mut Self, mut p: *mut Point) {
        (&raw mut (*this).pointer_).write(p);
    }
    pub unsafe fn __destroy(this: LvalueRef<Self>, mut p: *mut Point) {
        let this = (this.as_ptr()
            as *mut std___unique_ptr_data_Point_ptr__std_default_delete_Point___true_);
        let mut deleter: std_default_delete_Point_ = <std_default_delete_Point_>::default();
        std_default_delete_Point_::operator_call(LvalueRef::bind(&raw const deleter), p);
    }
}
impl std_unique_ptr_Point__std_default_delete_Point__ {
    pub unsafe fn constructor_3_1(this: *mut Self, mut p: *mut Point) {
        std___unique_ptr_data_Point_ptr__std_default_delete_Point___true_::constructor_2(
            &raw mut (*this).data_,
            p,
        );
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
pub struct std_unique_ptr_Point__std_default_delete_Point__ {
    data_: std___unique_ptr_data_Point_ptr__std_default_delete_Point___true_,
}
impl std_unique_ptr_Point__std_default_delete_Point__ {
    pub unsafe fn operator_deref(this: LvalueRef<Const<Self>>) -> LvalueRef<Point> {
        let this = (this.as_ptr() as *const std_unique_ptr_Point__std_default_delete_Point__);
        return LvalueRef::bind(&mut (*(*this).data_.pointer_));
    }
    pub unsafe fn operator_arrow(this: LvalueRef<Const<Self>>) -> *mut Point {
        let this = (this.as_ptr() as *const std_unique_ptr_Point__std_default_delete_Point__);
        return (*this).data_.pointer_;
    }
}
impl Destructible for std_unique_ptr_Point__std_default_delete_Point__ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut std_unique_ptr_Point__std_default_delete_Point__);
        if !(((*this).data_.pointer_).is_null()) {
            ({
                let _p: *mut Point = (*this).data_.pointer_;
                std___unique_ptr_data_Point_ptr__std_default_delete_Point___true_::__destroy(
                    LvalueRef::bind(&raw mut (*this).data_),
                    _p,
                )
            });
        }
        (*this).data_.pointer_ = std::ptr::null_mut();
    }
}
pub unsafe fn make_unique_0(
    __return: *mut std_unique_ptr_Point__std_default_delete_Point__,
    args: RvalueRef<Point>,
) {
    let args = (args.as_ptr() as *mut Point);
    std_unique_ptr_Point__std_default_delete_Point__::constructor_3_1(
        __return,
        (Box::leak(Box::new((*args))) as *mut Point),
    );
    return;
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct Point {
    pub x: i32,
    pub y: i32,
}
pub unsafe fn sum_1(mut p: Point) -> i32 {
    return ((p.x) + (p.y));
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    object!(p, (std_unique_ptr_Point__std_default_delete_Point__), |p| {
        temporary!(__tmp_0: Point = ZeroInitialization::zero_init());
        ({
            temporary!(__tmp_0 = Point { x: 3, y: 4 });
            make_unique_0(p, RvalueRef::bind(&mut __tmp_0))
        })
    });
    (*std_unique_ptr_Point__std_default_delete_Point__::operator_arrow(LvalueRef::bind(
        &raw const p,
    )))
    .x += 10;
    (*std_unique_ptr_Point__std_default_delete_Point__::operator_arrow(LvalueRef::bind(
        &raw const p,
    )))
    .y = (((*std_unique_ptr_Point__std_default_delete_Point__::operator_arrow(LvalueRef::bind(
        &raw const p,
    )))
    .x) + ((*std_unique_ptr_Point__std_default_delete_Point__::operator_arrow(
        LvalueRef::bind(&raw const p),
    ))
    .y));
    let mut s: i32 = sum_1(
        (*((std_unique_ptr_Point__std_default_delete_Point__::operator_deref(LvalueRef::bind(
            &raw const p,
        )))
        .as_ptr() as *mut Point)),
    );
    assert!(((s) == (30)));
    return 0;
}
impl MoveAssignable for std_unique_ptr_Point__std_default_delete_Point__ {
    unsafe fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!(
            "std_unique_ptr_Point__std_default_delete_Point__::move_assign is never defined"
        )
    }
}
pub unsafe fn __cpp2rust_init_globals() {}
