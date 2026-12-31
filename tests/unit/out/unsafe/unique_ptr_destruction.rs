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
pub struct std_default_delete_A_ {
    __empty: u8,
}
impl std_default_delete_A_ {
    pub unsafe fn operator_call(this: LvalueRef<Const<Self>>, mut p: *mut A) {
        let this = (this.as_ptr() as *const std_default_delete_A_);
        const _: () = assert!(true, "!is_void<T>::value");;
        const _: () = assert!(((::std::mem::size_of::<A>()) > (0_usize)), "sizeof(T) > 0");;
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
pub struct std_default_delete_intarrarr_ {
    __empty: u8,
}
impl std_default_delete_intarrarr_ {
    pub unsafe fn operator_call_3_int(this: LvalueRef<Const<Self>>, mut p: *mut i32) {
        let this = (this.as_ptr() as *const std_default_delete_intarrarr_);
        const _: () = assert!(
            ((::std::mem::size_of::<i32>()) > (0_usize)),
            "sizeof(T) > 0"
        );;
        {
            let __p = p;
            if !__p.is_null() {
                ::std::mem::drop(Box::from_raw(::std::slice::from_raw_parts_mut(
                    __p,
                    libcc2rs::malloc_usable_size(__p as *mut ::libc::c_void)
                        / ::std::mem::size_of::<i32>(),
                )))
            }
        };
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___unique_ptr_data_A_ptr__std_default_delete_A___true_ {
    pub pointer_: *mut A,
}
impl std___unique_ptr_data_A_ptr__std_default_delete_A___true_ {
    pub unsafe fn constructor_2(this: *mut Self, mut p: *mut A) {
        (&raw mut (*this).pointer_).write(p);
    }
    pub unsafe fn __destroy(this: LvalueRef<Self>, mut p: *mut A) {
        let this =
            (this.as_ptr() as *mut std___unique_ptr_data_A_ptr__std_default_delete_A___true_);
        let mut deleter: std_default_delete_A_ = <std_default_delete_A_>::default();
        std_default_delete_A_::operator_call(LvalueRef::bind(&raw const deleter), p);
    }
    pub unsafe fn __reset(this: LvalueRef<Self>, mut p: *mut A) {
        let this =
            (this.as_ptr() as *mut std___unique_ptr_data_A_ptr__std_default_delete_A___true_);
        let mut old: *mut A = (*this).pointer_;
        (*this).pointer_ = p;
        if !((old).is_null()) {
            std___unique_ptr_data_A_ptr__std_default_delete_A___true_::__destroy(
                LvalueRef::bind(this),
                old,
            );
        }
    }
    pub unsafe fn __assign_8_struct_A_ptr_struct_std_default_delete_struct_A__1(
        this: LvalueRef<Self>,
        mut p: *mut A,
        _a1: LvalueRef<std___unique_ptr_data_A_ptr__std_default_delete_A___true_>,
    ) {
        let this =
            (this.as_ptr() as *mut std___unique_ptr_data_A_ptr__std_default_delete_A___true_);
        let _a1 = (_a1.as_ptr() as *mut std___unique_ptr_data_A_ptr__std_default_delete_A___true_);
        std___unique_ptr_data_A_ptr__std_default_delete_A___true_::__reset(
            LvalueRef::bind(this),
            p,
        );
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___unique_ptr_data_int_ptr__std_default_delete_intarrarr___true_ {
    pub pointer_: *mut i32,
}
impl std___unique_ptr_data_int_ptr__std_default_delete_intarrarr___true_ {
    pub unsafe fn constructor_2(this: *mut Self, mut p: *mut i32) {
        (&raw mut (*this).pointer_).write(p);
    }
    pub unsafe fn __destroy(this: LvalueRef<Self>, mut p: *mut i32) {
        let this = (this.as_ptr()
            as *mut std___unique_ptr_data_int_ptr__std_default_delete_intarrarr___true_);
        let mut deleter: std_default_delete_intarrarr_ = <std_default_delete_intarrarr_>::default();
        std_default_delete_intarrarr_::operator_call_3_int(LvalueRef::bind(&raw const deleter), p);
    }
}
impl std_unique_ptr_A__std_default_delete_A__ {
    pub unsafe fn constructor_3_1(this: *mut Self, mut p: *mut A) {
        std___unique_ptr_data_A_ptr__std_default_delete_A___true_::constructor_2(
            &raw mut (*this).data_,
            p,
        );
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
pub struct std_unique_ptr_A__std_default_delete_A__ {
    data_: std___unique_ptr_data_A_ptr__std_default_delete_A___true_,
}
impl std_unique_ptr_A__std_default_delete_A__ {
    pub unsafe fn operator_arrow(this: LvalueRef<Const<Self>>) -> *mut A {
        let this = (this.as_ptr() as *const std_unique_ptr_A__std_default_delete_A__);
        return (*this).data_.pointer_;
    }
    pub unsafe fn release(this: LvalueRef<Self>) -> *mut A {
        let this = (this.as_ptr() as *mut std_unique_ptr_A__std_default_delete_A__);
        let mut p: *mut A = (*this).data_.pointer_;
        (*this).data_.pointer_ = std::ptr::null_mut();
        return p;
    }
}
impl Destructible for std_unique_ptr_A__std_default_delete_A__ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut std_unique_ptr_A__std_default_delete_A__);
        if !(((*this).data_.pointer_).is_null()) {
            ({
                let _p: *mut A = (*this).data_.pointer_;
                std___unique_ptr_data_A_ptr__std_default_delete_A___true_::__destroy(
                    LvalueRef::bind(&raw mut (*this).data_),
                    _p,
                )
            });
        }
        (*this).data_.pointer_ = std::ptr::null_mut();
    }
}
impl MoveAssignable for std_unique_ptr_A__std_default_delete_A__ {
    unsafe fn move_assign(
        this: LvalueRef<Self>,
        other: RvalueRef<std_unique_ptr_A__std_default_delete_A__>,
    ) -> LvalueRef<std_unique_ptr_A__std_default_delete_A__> {
        let this = (this.as_ptr() as *mut std_unique_ptr_A__std_default_delete_A__);
        let other = (other.as_ptr() as *mut std_unique_ptr_A__std_default_delete_A__);
        ({
            let _p: *mut A = std_unique_ptr_A__std_default_delete_A__::release(LvalueRef::bind(
                &raw mut (*other),
            ));
            let _arg1: *mut std___unique_ptr_data_A_ptr__std_default_delete_A___true_ =
                &mut (*other).data_;
            std___unique_ptr_data_A_ptr__std_default_delete_A___true_::__assign_8_struct_A_ptr_struct_std_default_delete_struct_A__1 ( LvalueRef::bind(&raw mut ( * this ) . data_ ) , _p , LvalueRef ::bind ( _arg1 ) , )
        });
        return LvalueRef::bind(&mut (*this));
    }
}
impl std_unique_ptr_intarrarr__std_default_delete_intarrarr__ {
    pub unsafe fn constructor_3_1(this: *mut Self, mut p: *mut i32) {
        std___unique_ptr_data_int_ptr__std_default_delete_intarrarr___true_::constructor_2(
            &raw mut (*this).data_,
            p,
        );
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
pub struct std_unique_ptr_intarrarr__std_default_delete_intarrarr__ {
    data_: std___unique_ptr_data_int_ptr__std_default_delete_intarrarr___true_,
}
impl std_unique_ptr_intarrarr__std_default_delete_intarrarr__ {
    pub unsafe fn operator_index(this: LvalueRef<Const<Self>>, mut i: usize) -> LvalueRef<i32> {
        let this =
            (this.as_ptr() as *const std_unique_ptr_intarrarr__std_default_delete_intarrarr__);
        return LvalueRef::bind(&mut (*(*this).data_.pointer_.offset((i) as isize)));
    }
}
impl Destructible for std_unique_ptr_intarrarr__std_default_delete_intarrarr__ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut std_unique_ptr_intarrarr__std_default_delete_intarrarr__);
        if !(((*this).data_.pointer_).is_null()) {
            ({
                let _p: *mut i32 = (*this).data_.pointer_;
                std___unique_ptr_data_int_ptr__std_default_delete_intarrarr___true_::__destroy(
                    LvalueRef::bind(&raw mut (*this).data_),
                    _p,
                )
            });
        }
        (*this).data_.pointer_ = std::ptr::null_mut();
    }
}
pub unsafe fn make_unique_0(__return: *mut std_unique_ptr_A__std_default_delete_A__) {
    std_unique_ptr_A__std_default_delete_A__::constructor_3_1(
        __return,
        (Box::leak(Box::<A>::new(<A>::default())) as *mut A),
    );
    return;
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
pub struct A {
    pub k: i32,
}
impl A {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
}
impl Destructible for A {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut A);
        libc::printf(c"~A%d ".as_ptr() as *const libc::c_char, ((*this).k));
    }
}
impl Default for A {
    fn default() -> Self {
        unsafe { A { k: 1 } }
    }
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    object!(
        p,
        std_unique_ptr_A__std_default_delete_A__::constructor_3_1(
            (Box::leak(Box::<A>::new(<A>::default())) as *mut A)
        )
    );
    object!(q, (std_unique_ptr_A__std_default_delete_A__), |q| {
        make_unique_0(q)
    });
    (*std_unique_ptr_A__std_default_delete_A__::operator_arrow(LvalueRef::bind(&raw const q))).k =
        2;
    assign!(p = RvalueRef(q));
    libc::printf(
        c"%d\n".as_ptr() as *const libc::c_char,
        ((*std_unique_ptr_A__std_default_delete_A__::operator_arrow(LvalueRef::bind(
            &raw const p,
        )))
        .k),
    );
    {
        object!(
            r,
            std_unique_ptr_intarrarr__std_default_delete_intarrarr__::constructor_3_1(
                Box::leak((0..3_usize).map(|_| 0_i32).collect::<Box<[i32]>>()).as_mut_ptr()
            )
        );
        (*((std_unique_ptr_intarrarr__std_default_delete_intarrarr__::operator_index(
            LvalueRef::bind(&raw const r),
            1_usize,
        ))
        .as_ptr() as *mut i32)) = 4;
        libc::printf(
            c"%d\n".as_ptr() as *const libc::c_char,
            (*((std_unique_ptr_intarrarr__std_default_delete_intarrarr__::operator_index(
                LvalueRef::bind(&raw const r),
                1_usize,
            ))
            .as_ptr() as *mut i32)),
        );
    }
    let mut a: *mut A = libcc2rs::leak_array(Box::leak(
        (0..2_usize).map(|_| <A>::default()).collect::<Box<[A]>>(),
    ));
    {
        let __p = a;
        if !__p.is_null() {
            let __n = libcc2rs::take_array_length(__p);
            for __i in (0..__n).rev() {
                Destructible::destroy(ReferenceBinding::bind_lvalue(__p.add(__i)));
            }
            ::std::mem::drop(Box::from_raw(::std::slice::from_raw_parts_mut(__p, __n)))
        }
    };
    libc::printf(c"\n".as_ptr() as *const libc::c_char);
    0
}
impl MoveAssignable for std_unique_ptr_intarrarr__std_default_delete_intarrarr__ {
    unsafe fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!(
            "std_unique_ptr_intarrarr__std_default_delete_intarrarr__::move_assign is never defined"
        )
    }
}
pub unsafe fn __cpp2rust_init_globals() {}
