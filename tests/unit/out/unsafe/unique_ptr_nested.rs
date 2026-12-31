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
pub struct std_default_delete_Inner_ {
    __empty: u8,
}
impl std_default_delete_Inner_ {
    pub unsafe fn operator_call(this: LvalueRef<Const<Self>>, mut p: *mut Inner) {
        let this = (this.as_ptr() as *const std_default_delete_Inner_);
        const _: () = assert!(true, "!is_void<T>::value");;
        const _: () = assert!(
            ((::std::mem::size_of::<Inner>()) > (0_usize)),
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
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_default_delete_Outer_ {
    __empty: u8,
}
impl std_default_delete_Outer_ {
    pub unsafe fn operator_call(this: LvalueRef<Const<Self>>, mut p: *mut Outer) {
        let this = (this.as_ptr() as *const std_default_delete_Outer_);
        const _: () = assert!(true, "!is_void<T>::value");;
        const _: () = assert!(
            ((::std::mem::size_of::<Outer>()) > (0_usize)),
            "sizeof(T) > 0"
        );;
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
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_default_delete_int_ {
    __empty: u8,
}
impl std_default_delete_int_ {
    pub unsafe fn operator_call(this: LvalueRef<Const<Self>>, mut p: *mut i32) {
        let this = (this.as_ptr() as *const std_default_delete_int_);
        const _: () = assert!(true, "!is_void<T>::value");;
        const _: () = assert!(
            ((::std::mem::size_of::<i32>()) > (0_usize)),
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
impl std___unique_ptr_data_Inner_ptr__std_default_delete_Inner___true_ {
    pub unsafe fn constructor_4_1(
        this: *mut Self,
        mut p: *mut Inner,
        _a1: LvalueRef<std___unique_ptr_data_Inner_ptr__std_default_delete_Inner___true_>,
        mut _a2: TrueType,
    ) {
        let _a1 = (_a1.as_ptr()
            as *mut std___unique_ptr_data_Inner_ptr__std_default_delete_Inner___true_);
        (&raw mut (*this).pointer_).write(p);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___unique_ptr_data_Inner_ptr__std_default_delete_Inner___true_ {
    pub pointer_: *mut Inner,
}
impl std___unique_ptr_data_Inner_ptr__std_default_delete_Inner___true_ {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn constructor_2(this: *mut Self, mut p: *mut Inner) {
        (&raw mut (*this).pointer_).write(p);
    }
    pub unsafe fn __destroy(this: LvalueRef<Self>, mut p: *mut Inner) {
        let this = (this.as_ptr()
            as *mut std___unique_ptr_data_Inner_ptr__std_default_delete_Inner___true_);
        let mut deleter: std_default_delete_Inner_ = <std_default_delete_Inner_>::default();
        std_default_delete_Inner_::operator_call(LvalueRef::bind(&raw const deleter), p);
    }
    pub unsafe fn __reset(this: LvalueRef<Self>, mut p: *mut Inner) {
        let this = (this.as_ptr()
            as *mut std___unique_ptr_data_Inner_ptr__std_default_delete_Inner___true_);
        let mut old: *mut Inner = (*this).pointer_;
        (*this).pointer_ = p;
        if !((old).is_null()) {
            std___unique_ptr_data_Inner_ptr__std_default_delete_Inner___true_::__destroy(
                LvalueRef::bind(this),
                old,
            );
        }
    }
    pub unsafe fn __assign_8_struct_Inner_ptr_struct_std_default_delete_struct_Inner__1(
        this: LvalueRef<Self>,
        mut p: *mut Inner,
        _a1: LvalueRef<std___unique_ptr_data_Inner_ptr__std_default_delete_Inner___true_>,
    ) {
        let this = (this.as_ptr()
            as *mut std___unique_ptr_data_Inner_ptr__std_default_delete_Inner___true_);
        let _a1 = (_a1.as_ptr()
            as *mut std___unique_ptr_data_Inner_ptr__std_default_delete_Inner___true_);
        std___unique_ptr_data_Inner_ptr__std_default_delete_Inner___true_::__reset(
            LvalueRef::bind(this),
            p,
        );
    }
}
impl Default for std___unique_ptr_data_Inner_ptr__std_default_delete_Inner___true_ {
    fn default() -> Self {
        unsafe {
            std___unique_ptr_data_Inner_ptr__std_default_delete_Inner___true_ {
                pointer_: std::ptr::null_mut(),
            }
        }
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___unique_ptr_data_Outer_ptr__std_default_delete_Outer___true_ {
    pub pointer_: *mut Outer,
}
impl std___unique_ptr_data_Outer_ptr__std_default_delete_Outer___true_ {
    pub unsafe fn constructor_2(this: *mut Self, mut p: *mut Outer) {
        (&raw mut (*this).pointer_).write(p);
    }
    pub unsafe fn __destroy(this: LvalueRef<Self>, mut p: *mut Outer) {
        let this = (this.as_ptr()
            as *mut std___unique_ptr_data_Outer_ptr__std_default_delete_Outer___true_);
        let mut deleter: std_default_delete_Outer_ = <std_default_delete_Outer_>::default();
        std_default_delete_Outer_::operator_call(LvalueRef::bind(&raw const deleter), p);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___unique_ptr_data_int_ptr__std_default_delete_int___true_ {
    pub pointer_: *mut i32,
}
impl std___unique_ptr_data_int_ptr__std_default_delete_int___true_ {
    pub unsafe fn constructor_2(this: *mut Self, mut p: *mut i32) {
        (&raw mut (*this).pointer_).write(p);
    }
    pub unsafe fn __destroy(this: LvalueRef<Self>, mut p: *mut i32) {
        let this =
            (this.as_ptr() as *mut std___unique_ptr_data_int_ptr__std_default_delete_int___true_);
        let mut deleter: std_default_delete_int_ = <std_default_delete_int_>::default();
        std_default_delete_int_::operator_call(LvalueRef::bind(&raw const deleter), p);
    }
}
impl std_unique_ptr_Inner__std_default_delete_Inner__ {
    pub unsafe fn constructor_1_1(this: *mut Self) {
        (&raw mut (*this).data_)
            .write(<std___unique_ptr_data_Inner_ptr__std_default_delete_Inner___true_>::default());
    }
}
impl std_unique_ptr_Inner__std_default_delete_Inner__ {
    pub unsafe fn constructor_3_2(this: *mut Self, mut p: *mut Inner) {
        std___unique_ptr_data_Inner_ptr__std_default_delete_Inner___true_::constructor_2(
            &raw mut (*this).data_,
            p,
        );
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
pub struct std_unique_ptr_Inner__std_default_delete_Inner__ {
    data_: std___unique_ptr_data_Inner_ptr__std_default_delete_Inner___true_,
}
impl std_unique_ptr_Inner__std_default_delete_Inner__ {
    pub unsafe fn constructor_6(
        this: *mut Self,
        other: RvalueRef<std_unique_ptr_Inner__std_default_delete_Inner__>,
    ) {
        let other = (other.as_ptr() as *mut std_unique_ptr_Inner__std_default_delete_Inner__);
        std___unique_ptr_data_Inner_ptr__std_default_delete_Inner___true_::constructor_4_1(
            &raw mut (*this).data_,
            std_unique_ptr_Inner__std_default_delete_Inner__::release(LvalueRef::bind(
                &raw mut (*other),
            )),
            LvalueRef::bind(&mut (*other).data_),
            TrueType,
        );
    }
    pub unsafe fn operator_arrow(this: LvalueRef<Const<Self>>) -> *mut Inner {
        let this = (this.as_ptr() as *const std_unique_ptr_Inner__std_default_delete_Inner__);
        return (*this).data_.pointer_;
    }
    pub unsafe fn release(this: LvalueRef<Self>) -> *mut Inner {
        let this = (this.as_ptr() as *mut std_unique_ptr_Inner__std_default_delete_Inner__);
        let mut p: *mut Inner = (*this).data_.pointer_;
        (*this).data_.pointer_ = std::ptr::null_mut();
        return p;
    }
}
impl Destructible for std_unique_ptr_Inner__std_default_delete_Inner__ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut std_unique_ptr_Inner__std_default_delete_Inner__);
        if !(((*this).data_.pointer_).is_null()) {
            ({
                let _p: *mut Inner = (*this).data_.pointer_;
                std___unique_ptr_data_Inner_ptr__std_default_delete_Inner___true_::__destroy(
                    LvalueRef::bind(&raw mut (*this).data_),
                    _p,
                )
            });
        }
        (*this).data_.pointer_ = std::ptr::null_mut();
    }
}
impl MoveAssignable for std_unique_ptr_Inner__std_default_delete_Inner__ {
    unsafe fn move_assign(
        this: LvalueRef<Self>,
        other: RvalueRef<std_unique_ptr_Inner__std_default_delete_Inner__>,
    ) -> LvalueRef<std_unique_ptr_Inner__std_default_delete_Inner__> {
        let this = (this.as_ptr() as *mut std_unique_ptr_Inner__std_default_delete_Inner__);
        let other = (other.as_ptr() as *mut std_unique_ptr_Inner__std_default_delete_Inner__);
        ({
            let _p: *mut Inner = std_unique_ptr_Inner__std_default_delete_Inner__::release(
                LvalueRef::bind(&raw mut (*other)),
            );
            let _arg1: *mut std___unique_ptr_data_Inner_ptr__std_default_delete_Inner___true_ =
                &mut (*other).data_;
            std___unique_ptr_data_Inner_ptr__std_default_delete_Inner___true_::__assign_8_struct_Inner_ptr_struct_std_default_delete_struct_Inner__1 ( LvalueRef::bind(&raw mut ( * this ) . data_ ) , _p , LvalueRef ::bind ( _arg1 ) , )
        });
        return LvalueRef::bind(&mut (*this));
    }
}
impl std_unique_ptr_Outer__std_default_delete_Outer__ {
    pub unsafe fn constructor_3_1(this: *mut Self, mut p: *mut Outer) {
        std___unique_ptr_data_Outer_ptr__std_default_delete_Outer___true_::constructor_2(
            &raw mut (*this).data_,
            p,
        );
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
pub struct std_unique_ptr_Outer__std_default_delete_Outer__ {
    data_: std___unique_ptr_data_Outer_ptr__std_default_delete_Outer___true_,
}
impl std_unique_ptr_Outer__std_default_delete_Outer__ {
    pub unsafe fn operator_arrow(this: LvalueRef<Const<Self>>) -> *mut Outer {
        let this = (this.as_ptr() as *const std_unique_ptr_Outer__std_default_delete_Outer__);
        return (*this).data_.pointer_;
    }
}
impl Destructible for std_unique_ptr_Outer__std_default_delete_Outer__ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut std_unique_ptr_Outer__std_default_delete_Outer__);
        if !(((*this).data_.pointer_).is_null()) {
            ({
                let _p: *mut Outer = (*this).data_.pointer_;
                std___unique_ptr_data_Outer_ptr__std_default_delete_Outer___true_::__destroy(
                    LvalueRef::bind(&raw mut (*this).data_),
                    _p,
                )
            });
        }
        (*this).data_.pointer_ = std::ptr::null_mut();
    }
}
impl std_unique_ptr_int__std_default_delete_int__ {
    pub unsafe fn constructor_3_1(this: *mut Self, mut p: *mut i32) {
        std___unique_ptr_data_int_ptr__std_default_delete_int___true_::constructor_2(
            &raw mut (*this).data_,
            p,
        );
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
pub struct std_unique_ptr_int__std_default_delete_int__ {
    data_: std___unique_ptr_data_int_ptr__std_default_delete_int___true_,
}
impl std_unique_ptr_int__std_default_delete_int__ {
    pub unsafe fn operator_deref(this: LvalueRef<Const<Self>>) -> LvalueRef<i32> {
        let this = (this.as_ptr() as *const std_unique_ptr_int__std_default_delete_int__);
        return LvalueRef::bind(&mut (*(*this).data_.pointer_));
    }
}
impl Destructible for std_unique_ptr_int__std_default_delete_int__ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut std_unique_ptr_int__std_default_delete_int__);
        if !(((*this).data_.pointer_).is_null()) {
            ({
                let _p: *mut i32 = (*this).data_.pointer_;
                std___unique_ptr_data_int_ptr__std_default_delete_int___true_::__destroy(
                    LvalueRef::bind(&raw mut (*this).data_),
                    _p,
                )
            });
        }
        (*this).data_.pointer_ = std::ptr::null_mut();
    }
}
pub unsafe fn make_unique_0(
    __return: *mut std_unique_ptr_Inner__std_default_delete_Inner__,
    args: RvalueRef<Inner>,
) {
    let args = (args.as_ptr() as *mut Inner);
    std_unique_ptr_Inner__std_default_delete_Inner__::constructor_3_2(
        __return,
        (Box::leak(Box::new((*args))) as *mut Inner),
    );
    return;
}
pub unsafe fn make_unique_1(
    __return: *mut std_unique_ptr_Outer__std_default_delete_Outer__,
    args: RvalueRef<Outer>,
) {
    let args = (args.as_ptr() as *mut Outer);
    std_unique_ptr_Outer__std_default_delete_Outer__::constructor_3_1(__return, {
        let __p: *mut Outer = Box::leak(Box::new(<Outer>::zero_init()));
        Outer::constructor_3(__p, RvalueRef::bind(args));
        __p
    });
    return;
}
pub unsafe fn make_unique_2(
    __return: *mut std_unique_ptr_int__std_default_delete_int__,
    args: RvalueRef<i32>,
) {
    let args = (args.as_ptr() as *mut i32);
    std_unique_ptr_int__std_default_delete_int__::constructor_3_1(
        __return,
        (Box::leak(Box::new((*args))) as *mut i32),
    );
    return;
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct Inner {
    pub x: i32,
    pub y: i32,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(move_assign)]
pub struct Outer {
    pub inner: std_unique_ptr_Inner__std_default_delete_Inner__,
}
impl Outer {
    pub unsafe fn constructor_3(this: *mut Self, _a0: RvalueRef<Outer>) {
        let _a0 = (_a0.as_ptr() as *mut Outer);
        std_unique_ptr_Inner__std_default_delete_Inner__::constructor_6(
            &raw mut (*this).inner,
            RvalueRef::bind(&mut (*_a0).inner),
        );
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        std_unique_ptr_Inner__std_default_delete_Inner__::constructor_1_1(&raw mut (*this).inner);
    }
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    object!(o, (std_unique_ptr_Outer__std_default_delete_Outer__), |o| {
        temporary!(__tmp_1: Inner = ZeroInitialization::zero_init());
        temporary!(__tmp_0: Outer = ZeroInitialization::zero_init());
        ({
            temporary!(__tmp_0, {
                ({
                    temporary!(__tmp_1 = Inner { x: 10, y: 20 });
                    make_unique_0(
                        &raw mut (*&raw mut __tmp_0).inner,
                        RvalueRef::bind(&mut __tmp_1),
                    )
                });
            });
            make_unique_1(o, RvalueRef::bind(&mut __tmp_0))
        })
    });
    (*std_unique_ptr_Inner__std_default_delete_Inner__::operator_arrow(LvalueRef::bind(
        &raw const (*std_unique_ptr_Outer__std_default_delete_Outer__::operator_arrow(
            LvalueRef::bind(&raw const o),
        ))
        .inner,
    )))
    .x += 5;
    let mut sum: i32 = (((*std_unique_ptr_Inner__std_default_delete_Inner__::operator_arrow(
        LvalueRef::bind(
            &raw const (*std_unique_ptr_Outer__std_default_delete_Outer__::operator_arrow(
                LvalueRef::bind(&raw const o),
            ))
            .inner,
        ),
    ))
    .x)
        + ((*std_unique_ptr_Inner__std_default_delete_Inner__::operator_arrow(LvalueRef::bind(
            &raw const (*std_unique_ptr_Outer__std_default_delete_Outer__::operator_arrow(
                LvalueRef::bind(&raw const o),
            ))
            .inner,
        )))
        .y));
    object!(a, (std_unique_ptr_int__std_default_delete_int__), |a| {
        temporary!(__tmp_2: i32 = ZeroInitialization::zero_init());
        ({
            temporary!(__tmp_2 = 100);
            make_unique_2(a, RvalueRef::bind(&mut __tmp_2))
        })
    });
    object!(b, (std_unique_ptr_int__std_default_delete_int__), |b| {
        temporary!(__tmp_3: i32 = ZeroInitialization::zero_init());
        ({
            temporary!(__tmp_3 = 0);
            make_unique_2(b, RvalueRef::bind(&mut __tmp_3))
        })
    });
    (*((std_unique_ptr_int__std_default_delete_int__::operator_deref(LvalueRef::bind(&raw const b)))
        .as_ptr() as *mut i32)) = (*((std_unique_ptr_int__std_default_delete_int__::operator_deref(
        LvalueRef::bind(&raw const a),
    ))
    .as_ptr() as *mut i32));
    assert!(
        (((sum)
            + (*((std_unique_ptr_int__std_default_delete_int__::operator_deref(LvalueRef::bind(
                &raw const b
            ),))
            .as_ptr() as *mut i32)))
            == (135))
    );
    return 0;
}
impl MoveAssignable for std_unique_ptr_Outer__std_default_delete_Outer__ {
    unsafe fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!(
            "std_unique_ptr_Outer__std_default_delete_Outer__::move_assign is never defined"
        )
    }
}
impl MoveAssignable for std_unique_ptr_int__std_default_delete_int__ {
    unsafe fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!("std_unique_ptr_int__std_default_delete_int__::move_assign is never defined")
    }
}
pub unsafe fn __cpp2rust_init_globals() {}
