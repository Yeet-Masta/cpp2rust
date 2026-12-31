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
                let __p = (__p as *mut A);
                let __f = (*__p).__vptr.get().__delete;
                __f(__p);
            }
        };
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_default_delete_B_ {
    __empty: u8,
}
impl std_default_delete_B_ {
    pub unsafe fn operator_call(this: LvalueRef<Const<Self>>, mut p: *mut B) {
        let this = (this.as_ptr() as *const std_default_delete_B_);
        const _: () = assert!(true, "!is_void<T>::value");;
        const _: () = assert!(((::std::mem::size_of::<B>()) > (0_usize)), "sizeof(T) > 0");;
        {
            let __p = p;
            if !__p.is_null() {
                let __p = (base_ptr!(__p, __base) as *mut A);
                let __f = (*__p).__vptr.get().__delete;
                __f(__p);
            }
        };
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_default_delete_C_ {
    __empty: u8,
}
impl std_default_delete_C_ {
    pub unsafe fn operator_call(this: LvalueRef<Const<Self>>, mut p: *mut C) {
        let this = (this.as_ptr() as *const std_default_delete_C_);
        const _: () = assert!(true, "!is_void<T>::value");;
        const _: () = assert!(((::std::mem::size_of::<C>()) > (0_usize)), "sizeof(T) > 0");;
        {
            let __p = p;
            if !__p.is_null() {
                let __p = (base_ptr!(__p, __base) as *mut A);
                let __f = (*__p).__vptr.get().__delete;
                __f(__p);
            }
        };
    }
}
impl std___unique_ptr_data_A_ptr__std_default_delete_A___true_ {
    pub unsafe fn constructor_4_1(
        this: *mut Self,
        mut p: *mut A,
        _a1: LvalueRef<std___unique_ptr_data_B_ptr__std_default_delete_B___true_>,
        mut _a2: TrueType,
    ) {
        let _a1 = (_a1.as_ptr() as *mut std___unique_ptr_data_B_ptr__std_default_delete_B___true_);
        (&raw mut (*this).pointer_).write(p);
    }
}
impl std___unique_ptr_data_A_ptr__std_default_delete_A___true_ {
    pub unsafe fn constructor_4_2(
        this: *mut Self,
        mut p: *mut A,
        _a1: LvalueRef<std___unique_ptr_data_C_ptr__std_default_delete_C___true_>,
        mut _a2: TrueType,
    ) {
        let _a1 = (_a1.as_ptr() as *mut std___unique_ptr_data_C_ptr__std_default_delete_C___true_);
        (&raw mut (*this).pointer_).write(p);
    }
}
impl std___unique_ptr_data_A_ptr__std_default_delete_A___true_ {
    pub unsafe fn constructor_4_3(
        this: *mut Self,
        mut p: *mut A,
        _a1: LvalueRef<std___unique_ptr_data_A_ptr__std_default_delete_A___true_>,
        mut _a2: TrueType,
    ) {
        let _a1 = (_a1.as_ptr() as *mut std___unique_ptr_data_A_ptr__std_default_delete_A___true_);
        (&raw mut (*this).pointer_).write(p);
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
    pub unsafe fn __assign_8_struct_C_ptr_struct_std_default_delete_struct_C__1(
        this: LvalueRef<Self>,
        mut p: *mut A,
        _a1: LvalueRef<std___unique_ptr_data_C_ptr__std_default_delete_C___true_>,
    ) {
        let this =
            (this.as_ptr() as *mut std___unique_ptr_data_A_ptr__std_default_delete_A___true_);
        let _a1 = (_a1.as_ptr() as *mut std___unique_ptr_data_C_ptr__std_default_delete_C___true_);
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
pub struct std___unique_ptr_data_B_ptr__std_default_delete_B___true_ {
    pub pointer_: *mut B,
}
impl std___unique_ptr_data_B_ptr__std_default_delete_B___true_ {
    pub unsafe fn constructor_2(this: *mut Self, mut p: *mut B) {
        (&raw mut (*this).pointer_).write(p);
    }
    pub unsafe fn __destroy(this: LvalueRef<Self>, mut p: *mut B) {
        let this =
            (this.as_ptr() as *mut std___unique_ptr_data_B_ptr__std_default_delete_B___true_);
        let mut deleter: std_default_delete_B_ = <std_default_delete_B_>::default();
        std_default_delete_B_::operator_call(LvalueRef::bind(&raw const deleter), p);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___unique_ptr_data_C_ptr__std_default_delete_C___true_ {
    pub pointer_: *mut C,
}
impl std___unique_ptr_data_C_ptr__std_default_delete_C___true_ {
    pub unsafe fn constructor_2(this: *mut Self, mut p: *mut C) {
        (&raw mut (*this).pointer_).write(p);
    }
    pub unsafe fn __destroy(this: LvalueRef<Self>, mut p: *mut C) {
        let this =
            (this.as_ptr() as *mut std___unique_ptr_data_C_ptr__std_default_delete_C___true_);
        let mut deleter: std_default_delete_C_ = <std_default_delete_C_>::default();
        std_default_delete_C_::operator_call(LvalueRef::bind(&raw const deleter), p);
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
impl std_unique_ptr_A__std_default_delete_A__ {
    pub unsafe fn constructor_7_2(
        this: *mut Self,
        other: RvalueRef<std_unique_ptr_B__std_default_delete_B__>,
    ) {
        let other = (other.as_ptr() as *mut std_unique_ptr_B__std_default_delete_B__);
        std___unique_ptr_data_A_ptr__std_default_delete_A___true_::constructor_4_1(
            &raw mut (*this).data_,
            (base_ptr!(
                std_unique_ptr_B__std_default_delete_B__::release(LvalueRef::bind(
                    &raw mut (*other)
                ),),
                __base
            ) as *mut A),
            LvalueRef::bind(&mut (*other).data_),
            TrueType,
        );
    }
}
impl std_unique_ptr_A__std_default_delete_A__ {
    pub unsafe fn constructor_7_3(
        this: *mut Self,
        other: RvalueRef<std_unique_ptr_C__std_default_delete_C__>,
    ) {
        let other = (other.as_ptr() as *mut std_unique_ptr_C__std_default_delete_C__);
        std___unique_ptr_data_A_ptr__std_default_delete_A___true_::constructor_4_2(
            &raw mut (*this).data_,
            (base_ptr!(
                std_unique_ptr_C__std_default_delete_C__::release(LvalueRef::bind(
                    &raw mut (*other)
                ),),
                __base
            ) as *mut A),
            LvalueRef::bind(&mut (*other).data_),
            TrueType,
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
    pub unsafe fn constructor_6(
        this: *mut Self,
        other: RvalueRef<std_unique_ptr_A__std_default_delete_A__>,
    ) {
        let other = (other.as_ptr() as *mut std_unique_ptr_A__std_default_delete_A__);
        std___unique_ptr_data_A_ptr__std_default_delete_A___true_::constructor_4_3(
            &raw mut (*this).data_,
            std_unique_ptr_A__std_default_delete_A__::release(LvalueRef::bind(&raw mut (*other))),
            LvalueRef::bind(&mut (*other).data_),
            TrueType,
        );
    }
    pub unsafe fn operator_deref(this: LvalueRef<Const<Self>>) -> LvalueRef<A> {
        let this = (this.as_ptr() as *const std_unique_ptr_A__std_default_delete_A__);
        return LvalueRef::bind(&mut (*(*this).data_.pointer_));
    }
    pub unsafe fn operator_arrow(this: LvalueRef<Const<Self>>) -> *mut A {
        let this = (this.as_ptr() as *const std_unique_ptr_A__std_default_delete_A__);
        return (*this).data_.pointer_;
    }
    pub unsafe fn to_bool(this: LvalueRef<Const<Self>>) -> bool {
        let this = (this.as_ptr() as *const std_unique_ptr_A__std_default_delete_A__);
        return !(((*this).data_.pointer_).is_null());
    }
    pub unsafe fn release(this: LvalueRef<Self>) -> *mut A {
        let this = (this.as_ptr() as *mut std_unique_ptr_A__std_default_delete_A__);
        let mut p: *mut A = (*this).data_.pointer_;
        (*this).data_.pointer_ = std::ptr::null_mut();
        return p;
    }
    pub unsafe fn reset(this: LvalueRef<Self>, mut p: *mut A) {
        let this = (this.as_ptr() as *mut std_unique_ptr_A__std_default_delete_A__);
        std___unique_ptr_data_A_ptr__std_default_delete_A___true_::__reset(
            LvalueRef::bind(&raw mut (*this).data_),
            p,
        );
    }
    pub unsafe fn operator_assign_11_struct_C_struct_std_default_delete_struct_C_(
        this: LvalueRef<Self>,
        other: RvalueRef<std_unique_ptr_C__std_default_delete_C__>,
    ) -> LvalueRef<std_unique_ptr_A__std_default_delete_A__> {
        let this = (this.as_ptr() as *mut std_unique_ptr_A__std_default_delete_A__);
        let other = (other.as_ptr() as *mut std_unique_ptr_C__std_default_delete_C__);
        ({
            let _p: *mut A = (base_ptr!(
                std_unique_ptr_C__std_default_delete_C__::release(LvalueRef::bind(
                    &raw mut (*other)
                ),),
                __base
            ) as *mut A);
            let _arg1: *mut std___unique_ptr_data_C_ptr__std_default_delete_C___true_ =
                &mut (*other).data_;
            std___unique_ptr_data_A_ptr__std_default_delete_A___true_::__assign_8_struct_C_ptr_struct_std_default_delete_struct_C__1 ( LvalueRef::bind(&raw mut ( * this ) . data_ ) , _p , LvalueRef ::bind ( _arg1 ) , )
        });
        return LvalueRef::bind(&mut (*this));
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
impl std_unique_ptr_B__std_default_delete_B__ {
    pub unsafe fn constructor_3_1(this: *mut Self, mut p: *mut B) {
        std___unique_ptr_data_B_ptr__std_default_delete_B___true_::constructor_2(
            &raw mut (*this).data_,
            p,
        );
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
pub struct std_unique_ptr_B__std_default_delete_B__ {
    data_: std___unique_ptr_data_B_ptr__std_default_delete_B___true_,
}
impl std_unique_ptr_B__std_default_delete_B__ {
    pub unsafe fn get(this: LvalueRef<Const<Self>>) -> *mut B {
        let this = (this.as_ptr() as *const std_unique_ptr_B__std_default_delete_B__);
        return (*this).data_.pointer_;
    }
    pub unsafe fn release(this: LvalueRef<Self>) -> *mut B {
        let this = (this.as_ptr() as *mut std_unique_ptr_B__std_default_delete_B__);
        let mut p: *mut B = (*this).data_.pointer_;
        (*this).data_.pointer_ = std::ptr::null_mut();
        return p;
    }
}
impl Destructible for std_unique_ptr_B__std_default_delete_B__ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut std_unique_ptr_B__std_default_delete_B__);
        if !(((*this).data_.pointer_).is_null()) {
            ({
                let _p: *mut B = (*this).data_.pointer_;
                std___unique_ptr_data_B_ptr__std_default_delete_B___true_::__destroy(
                    LvalueRef::bind(&raw mut (*this).data_),
                    _p,
                )
            });
        }
        (*this).data_.pointer_ = std::ptr::null_mut();
    }
}
impl std_unique_ptr_C__std_default_delete_C__ {
    pub unsafe fn constructor_3_1(this: *mut Self, mut p: *mut C) {
        std___unique_ptr_data_C_ptr__std_default_delete_C___true_::constructor_2(
            &raw mut (*this).data_,
            p,
        );
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
pub struct std_unique_ptr_C__std_default_delete_C__ {
    data_: std___unique_ptr_data_C_ptr__std_default_delete_C___true_,
}
impl std_unique_ptr_C__std_default_delete_C__ {
    pub unsafe fn release(this: LvalueRef<Self>) -> *mut C {
        let this = (this.as_ptr() as *mut std_unique_ptr_C__std_default_delete_C__);
        let mut p: *mut C = (*this).data_.pointer_;
        (*this).data_.pointer_ = std::ptr::null_mut();
        return p;
    }
}
impl Destructible for std_unique_ptr_C__std_default_delete_C__ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut std_unique_ptr_C__std_default_delete_C__);
        if !(((*this).data_.pointer_).is_null()) {
            ({
                let _p: *mut C = (*this).data_.pointer_;
                std___unique_ptr_data_C_ptr__std_default_delete_C___true_::__destroy(
                    LvalueRef::bind(&raw mut (*this).data_),
                    _p,
                )
            });
        }
        (*this).data_.pointer_ = std::ptr::null_mut();
    }
}
pub unsafe fn operator_eq_0(
    p: LvalueRef<Const<std_unique_ptr_A__std_default_delete_A__>>,
    mut _a1: *mut ::libc::c_void,
) -> bool {
    let p = (p.as_ptr() as *const std_unique_ptr_A__std_default_delete_A__);
    return !(std_unique_ptr_A__std_default_delete_A__::to_bool(LvalueRef::bind(&raw const (*p))));
}
pub unsafe fn make_unique_1(
    __return: *mut std_unique_ptr_B__std_default_delete_B__,
    args: RvalueRef<Vec<libc::c_char>>,
) {
    let args = (args.as_ptr() as *mut Vec<libc::c_char>);
    std_unique_ptr_B__std_default_delete_B__::constructor_3_1(__return, {
        let __p: *mut B = Box::leak(Box::new(<B>::zero_init()));
        {
            temporary!(__tmp_0: Vec<libc::c_char> = ZeroInitialization::zero_init());
            B::constructor_1(
                __p,
                ParameterObject::bind(temporary!(
                    __tmp_0 = std::mem::replace((&mut (*args)), vec![0])
                )),
            )
        };
        __p
    });
    return;
}
pub unsafe fn make_unique_2(
    __return: *mut std_unique_ptr_C__std_default_delete_C__,
    args: LvalueRef<i32>,
) {
    let args = (args.as_ptr() as *mut i32);
    std_unique_ptr_C__std_default_delete_C__::constructor_3_1(__return, {
        let __p: *mut C = Box::leak(Box::new(<C>::zero_init()));
        C::constructor_1(__p, (*args));
        __p
    });
    return;
}
pub unsafe fn make_unique_3(
    __return: *mut std_unique_ptr_C__std_default_delete_C__,
    args: RvalueRef<i32>,
) {
    let args = (args.as_ptr() as *mut i32);
    std_unique_ptr_C__std_default_delete_C__::constructor_3_1(__return, {
        let __p: *mut C = Box::leak(Box::new(<C>::zero_init()));
        C::constructor_1(__p, (*args));
        __p
    });
    return;
}
pub unsafe fn make_unique_4(
    __return: *mut std_unique_ptr_B__std_default_delete_B__,
    args: *const [libc::c_char; 2],
) {
    std_unique_ptr_B__std_default_delete_B__::constructor_3_1(__return, {
        let __p: *mut B = Box::leak(Box::new(<B>::zero_init()));
        {
            temporary!(__tmp_1: Vec<libc::c_char> = ZeroInitialization::zero_init());
            B::constructor_1(
                __p,
                ParameterObject::bind(temporary!(
                    __tmp_1 = {
                        let mut __tmp_2 = { (*args).as_ptr() };
                        std::slice::from_raw_parts(
                            (__tmp_2),
                            (0..).take_while(|&i| *(__tmp_2).add(i) != 0).count() + 1,
                        )
                        .to_vec()
                    }
                )),
            )
        };
        __p
    });
    return;
}
#[repr(C)]
#[derive(TypeTraits, CppRecord, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
pub struct A {
    pub __vptr: VPtr<A_VTable>,
    pub k: i32,
}
pub struct A_VTable {
    pub __type: TypeInfo,
    pub __cast: unsafe fn(*mut A, ::std::any::TypeId) -> *mut (),
    pub __delete: unsafe fn(*mut A),
    pub __destroy: unsafe fn(*mut A),
    pub who: unsafe fn(LvalueRef<Const<A>>, *mut Vec<libc::c_char>),
}
impl A {
    const __VTABLE_0: A_VTable = A_VTable {
        __type: TypeInfo::of::<A>(c"1A"),
        __cast: |__this, __type| unsafe {
            let __p = __this;
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<A>() {
                return __p.cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |_| pure_virtual_call(),
        __destroy: |_| pure_virtual_call(),
        who: |__this, __a0| pure_virtual_call(),
    };
    pub unsafe fn who_virtual(this: LvalueRef<Const<A>>, __a0: *mut Vec<libc::c_char>) {
        let __f = (*(this.as_ptr() as *const A)).__vptr.get().who;
        __f(this, __a0)
    }
}
impl Polymorphic for A {
    unsafe fn dynamic_cast<__D: 'static>(__p: *mut A) -> *mut __D {
        if __p.is_null() {
            return ::std::ptr::null_mut();
        }
        let __p = (__p as *mut A);
        let __f = (*__p).__vptr.get().__cast;
        __f(__p, ::std::any::TypeId::of::<__D>()) as *mut __D
    }
}
impl A {
    unsafe fn delete_virtual(__p: *mut A) {
        let __p = (__p as *mut A);
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl A {
    unsafe fn destroy_virtual(this: LvalueRef<A>) {
        let __p = (this.as_ptr() as *mut A);
        let __p = (__p as *mut A);
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl A {
    pub unsafe fn constructor_2(this: *mut Self, _a0: LvalueRef<Const<A>>) {
        let _a0 = (_a0.as_ptr() as *const A);
        (&raw mut (*this).__vptr).write(VPtr::new(&A::__VTABLE_0));
        (&raw mut (*this).k).write((*_a0).k);
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).__vptr).write(VPtr::new(&A::__VTABLE_0));
        (&raw mut (*this).k).write(1);
    }
}
impl Destructible for A {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut A);
        (&raw mut (*this).__vptr).write(VPtr::new(&A::__VTABLE_0));
        libc::printf(c"~A ".as_ptr() as *const libc::c_char);
    }
    unsafe fn delete_object(this: *mut Self) {
        Self::delete_virtual(this)
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
pub struct B {
    pub __base: A,
    pub s: Vec<libc::c_char>,
}
impl B {
    const __VTABLE_0: A_VTable = A_VTable {
        __type: TypeInfo::of::<B>(c"1B"),
        __cast: |__this, __type| unsafe {
            let __p = (derived_ptr!(__this, B, __base) as *mut B);
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<B>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<A>() {
                return (base_ptr!(__p, __base) as *mut A).cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |__this| unsafe {
            let __p = (derived_ptr!(__this, B, __base) as *mut B);
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
            ::std::mem::drop(Box::from_raw(__p));
        },
        __destroy: |__this| unsafe {
            let __p = (derived_ptr!(__this, B, __base) as *mut B);
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        who: |__this, __a0| unsafe {
            B::who(
                LvalueRef::bind(
                    (derived_ptr!((__this.as_ptr() as *const A), B, __base) as *const B),
                ),
                __a0,
            )
        },
    };
    pub unsafe fn who_virtual(this: LvalueRef<Const<B>>, __a0: *mut Vec<libc::c_char>) {
        A::who_virtual(
            LvalueRef::bind((base_ptr!((this.as_ptr() as *const B), __base) as *const A)),
            __a0,
        )
    }
}
impl Upcast<A> for B {
    unsafe fn upcast(__p: *mut B) -> *mut A {
        (base_ptr!(__p, __base) as *mut A)
    }
}
impl Downcast<B> for A {
    unsafe fn downcast(__p: *mut A) -> *mut B {
        (derived_ptr!(__p, B, __base) as *mut B)
    }
}
impl Polymorphic for B {
    unsafe fn dynamic_cast<__D: 'static>(__p: *mut B) -> *mut __D {
        if __p.is_null() {
            return ::std::ptr::null_mut();
        }
        let __p = (base_ptr!(__p, __base) as *mut A);
        let __f = (*__p).__vptr.get().__cast;
        __f(__p, ::std::any::TypeId::of::<__D>()) as *mut __D
    }
}
impl B {
    unsafe fn delete_virtual(__p: *mut B) {
        let __p = (base_ptr!(__p, __base) as *mut A);
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl B {
    unsafe fn destroy_virtual(this: LvalueRef<B>) {
        let __p = (this.as_ptr() as *mut B);
        let __p = (base_ptr!(__p, __base) as *mut A);
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl B {
    pub unsafe fn constructor_1(this: *mut Self, s: ParameterObject<Vec<libc::c_char>>) {
        let s = (s.as_ptr() as *mut Vec<libc::c_char>);
        A::constructor_1(&raw mut (*this).__base);
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&B::__VTABLE_0));
        (&raw mut (*this).s).write((*s).clone());
    }
    pub unsafe fn who(this: LvalueRef<Const<Self>>, __return: *mut Vec<libc::c_char>) {
        let this = (this.as_ptr() as *const B);
        __return.write({
            let mut __s =
                ::std::slice::from_raw_parts((c"B".as_ptr()), libc::strlen((c"B".as_ptr())))
                    .to_vec();
            __s.extend_from_slice((&(*this).s));
            __s
        });
        return;
    }
    pub unsafe fn constructor_3(this: *mut Self, _a0: LvalueRef<Const<B>>) {
        let _a0 = (_a0.as_ptr() as *const B);
        A::constructor_2(&raw mut (*this).__base, LvalueRef::bind(&(*_a0).__base));
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&B::__VTABLE_0));
        (&raw mut (*this).s).write(((*_a0).s).clone());
    }
}
impl Destructible for B {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut B);
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&B::__VTABLE_0));
        libc::printf(
            c"~B(%s) ".as_ptr() as *const libc::c_char,
            (((*this).s).as_ptr()),
        );
        Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).s));
        Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
    }
    unsafe fn delete_object(this: *mut Self) {
        Self::delete_virtual(this)
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[virtual_delete]
#[memberwise(copy_assign, move_assign)]
pub struct C {
    pub __base: A,
    pub n: i32,
}
impl C {
    const __VTABLE_0: A_VTable = A_VTable {
        __type: TypeInfo::of::<C>(c"1C"),
        __cast: |__this, __type| unsafe {
            let __p = (derived_ptr!(__this, C, __base) as *mut C);
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<C>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<A>() {
                return (base_ptr!(__p, __base) as *mut A).cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |__this| unsafe {
            let __p = (derived_ptr!(__this, C, __base) as *mut C);
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
            ::std::mem::drop(Box::from_raw(__p));
        },
        __destroy: |__this| unsafe {
            let __p = (derived_ptr!(__this, C, __base) as *mut C);
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        who: |__this, __a0| unsafe {
            C::who(
                LvalueRef::bind(
                    (derived_ptr!((__this.as_ptr() as *const A), C, __base) as *const C),
                ),
                __a0,
            )
        },
    };
    pub unsafe fn who_virtual(this: LvalueRef<Const<C>>, __a0: *mut Vec<libc::c_char>) {
        A::who_virtual(
            LvalueRef::bind((base_ptr!((this.as_ptr() as *const C), __base) as *const A)),
            __a0,
        )
    }
}
impl Upcast<A> for C {
    unsafe fn upcast(__p: *mut C) -> *mut A {
        (base_ptr!(__p, __base) as *mut A)
    }
}
impl Downcast<C> for A {
    unsafe fn downcast(__p: *mut A) -> *mut C {
        (derived_ptr!(__p, C, __base) as *mut C)
    }
}
impl Polymorphic for C {
    unsafe fn dynamic_cast<__D: 'static>(__p: *mut C) -> *mut __D {
        if __p.is_null() {
            return ::std::ptr::null_mut();
        }
        let __p = (base_ptr!(__p, __base) as *mut A);
        let __f = (*__p).__vptr.get().__cast;
        __f(__p, ::std::any::TypeId::of::<__D>()) as *mut __D
    }
}
impl C {
    unsafe fn delete_virtual(__p: *mut C) {
        let __p = (base_ptr!(__p, __base) as *mut A);
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl C {
    unsafe fn destroy_virtual(this: LvalueRef<C>) {
        let __p = (this.as_ptr() as *mut C);
        let __p = (base_ptr!(__p, __base) as *mut A);
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl C {
    pub unsafe fn constructor_1(this: *mut Self, mut n: i32) {
        A::constructor_1(&raw mut (*this).__base);
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&C::__VTABLE_0));
        (&raw mut (*this).n).write(n);
    }
    pub unsafe fn who(this: LvalueRef<Const<Self>>, __return: *mut Vec<libc::c_char>) {
        let this = (this.as_ptr() as *const C);
        __return.write({
            temporary!(__tmp_3: Vec<libc::c_char> = ZeroInitialization::zero_init());
            {
                let mut __s =
                    ::std::slice::from_raw_parts((c"C".as_ptr()), libc::strlen((c"C".as_ptr())))
                        .to_vec();
                __s.extend_from_slice(
                    (&(*temporary!(
                        __tmp_3 = ((*this).n)
                            .format_into(&mut std::fmt::NumBuffer::new())
                            .bytes()
                            .map(|__b| __b as libc::c_char)
                            .chain([0])
                            .collect::<Vec<_>>()
                    ))),
                );
                __s
            }
        });
        return;
    }
    pub unsafe fn constructor_3(this: *mut Self, _a0: LvalueRef<Const<C>>) {
        let _a0 = (_a0.as_ptr() as *const C);
        A::constructor_2(&raw mut (*this).__base, LvalueRef::bind(&(*_a0).__base));
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&C::__VTABLE_0));
        (&raw mut (*this).n).write((*_a0).n);
    }
    pub unsafe fn constructor_4(this: *mut Self, _a0: RvalueRef<C>) {
        let _a0 = (_a0.as_ptr() as *mut C);
        A::constructor_2(&raw mut (*this).__base, LvalueRef::bind(&mut (*_a0).__base));
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&C::__VTABLE_0));
        (&raw mut (*this).n).write((*_a0).n);
    }
}
pub unsafe fn make_5(__return: *mut std_unique_ptr_A__std_default_delete_A__, mut i: i32) {
    if (((i) % (2)) != 0) {
        {
            temporary!(__tmp_5: Vec<libc::c_char> = ZeroInitialization::zero_init());
            temporary!(__tmp_4: std_unique_ptr_B__std_default_delete_B__ = ZeroInitialization::zero_init());
            std_unique_ptr_A__std_default_delete_A__::constructor_7_2(
                __return,
                RvalueRef::bind(temporary!(
                    __tmp_4,
                    ({
                        temporary!(
                            __tmp_5 = (i)
                                .format_into(&mut std::fmt::NumBuffer::new())
                                .bytes()
                                .map(|__b| __b as libc::c_char)
                                .chain([0])
                                .collect::<Vec<_>>()
                        );
                        make_unique_1(&raw mut __tmp_4, RvalueRef::bind(&mut __tmp_5))
                    })
                )),
            )
        };
        return;
    }
    {
        temporary!(__tmp_6: std_unique_ptr_C__std_default_delete_C__ = ZeroInitialization::zero_init());
        std_unique_ptr_A__std_default_delete_A__::constructor_7_3(
            __return,
            RvalueRef::bind(temporary!(
                __tmp_6,
                make_unique_2(&raw mut __tmp_6, LvalueRef::bind(&mut i),)
            )),
        )
    };
    return;
}
pub unsafe fn use_6(a: LvalueRef<Const<A>>) {
    let a = (a.as_ptr() as *const A);
    {
        temporary!(__tmp_7: Vec<libc::c_char> = ZeroInitialization::zero_init());
        libc::printf(
            c"%s ".as_ptr() as *const libc::c_char,
            ((*temporary!(
                __tmp_7,
                A::who_virtual(LvalueRef::bind(&raw const (*a)), &raw mut __tmp_7,)
            ))
            .as_ptr()),
        )
    };
}
pub unsafe fn take_7(a: ParameterObject<std_unique_ptr_A__std_default_delete_A__>) {
    let a = (a.as_ptr() as *mut std_unique_ptr_A__std_default_delete_A__);
    {
        temporary!(__tmp_8: Vec<libc::c_char> = ZeroInitialization::zero_init());
        libc::printf(
            c"t:%s ".as_ptr() as *const libc::c_char,
            ((*temporary!(
                __tmp_8,
                A::who_virtual(
                    LvalueRef::bind(
                        &raw const (*(std_unique_ptr_A__std_default_delete_A__::operator_arrow(
                            LvalueRef::bind(&raw const (*a)),
                        ))
                        .cast_const())
                    ),
                    &raw mut __tmp_8,
                )
            ))
            .as_ptr()),
        )
    };
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    object!(
        v,
        (CxxVector<std_unique_ptr_A__std_default_delete_A__>),
        |v| Constructor::construct((v), ())
    );
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (4)) {
            'for_body: {
                {
                    temporary!(__tmp_9: std_unique_ptr_A__std_default_delete_A__ = ZeroInitialization::zero_init());
                    CxxVector::push_back(
                        (&mut v).bind_lvalue(),
                        (temporary!(__tmp_9, make_5(&raw mut __tmp_9, i,))).bind_rvalue(),
                    )
                };
            }
            i.postfix_inc();
        }
    }
    {
        let mut __begin1: RandomAccessIterator<std_unique_ptr_A__std_default_delete_A__> =
            (v).begin();
        let mut __end1: RandomAccessIterator<std_unique_ptr_A__std_default_delete_A__> = (v).end();
        'loop_: for _ in Iterator::new(
            (&mut __begin1).bind_lvalue(),
            (&mut __end1).bind_lvalue_const(),
        ) {
            let p: *mut std_unique_ptr_A__std_default_delete_A__ =
                &mut (*((Indirection::indirection((&mut __begin1).bind_lvalue_const())).as_ptr()
                    as *mut std_unique_ptr_A__std_default_delete_A__));
            use_6(LvalueRef::bind(
                &(*((std_unique_ptr_A__std_default_delete_A__::operator_deref(LvalueRef::bind(
                    &raw const (*p),
                )))
                .as_ptr() as *mut A)),
            ));
            (*std_unique_ptr_A__std_default_delete_A__::operator_arrow(LvalueRef::bind(
                &raw const (*p),
            )))
            .k
            .postfix_inc();
        }
    }
    libc::printf(
        c"%d\n".as_ptr() as *const libc::c_char,
        ((*std_unique_ptr_A__std_default_delete_A__::operator_arrow(LvalueRef::bind(
            &raw const (*(v).element((0_usize))),
        )))
        .k),
    );
    object!(
        p,
        std_unique_ptr_A__std_default_delete_A__::constructor_3_1(
            (base_ptr!(
                {
                    let __p: *mut B = Box::leak(Box::new(<B>::zero_init()));
                    {
                        temporary!(__tmp_10: Vec<libc::c_char> = ZeroInitialization::zero_init());
                        B::constructor_1(
                            __p,
                            ParameterObject::bind(temporary!(
                                __tmp_10 = std::slice::from_raw_parts(
                                    (c"x".as_ptr()),
                                    (0..).take_while(|&i| *(c"x".as_ptr()).add(i) != 0).count() + 1
                                )
                                .to_vec()
                            )),
                        )
                    };
                    __p
                },
                __base
            ) as *mut A)
        )
    );
    {
        temporary!(__tmp_12: i32 = ZeroInitialization::zero_init());
        temporary!(__tmp_11: std_unique_ptr_C__std_default_delete_C__ = ZeroInitialization::zero_init());
        ({
            temporary!(
                __tmp_11,
                ({
                    temporary!(__tmp_12 = 7);
                    make_unique_3(&raw mut __tmp_11, RvalueRef::bind(&mut __tmp_12))
                })
            );
            std_unique_ptr_A__std_default_delete_A__ :: operator_assign_11_struct_C_struct_std_default_delete_struct_C_ ( LvalueRef::bind(&raw mut p ) , RvalueRef ::bind ( & mut __tmp_11 ) , )
        })
    };
    use_6(LvalueRef::bind(
        &(*((std_unique_ptr_A__std_default_delete_A__::operator_deref(LvalueRef::bind(
            &raw const p,
        )))
        .as_ptr() as *mut A)),
    ));
    std_unique_ptr_A__std_default_delete_A__::reset(
        LvalueRef::bind(&raw mut p),
        (base_ptr!(
            {
                let __p: *mut B = Box::leak(Box::new(<B>::zero_init()));
                {
                    temporary!(__tmp_13: Vec<libc::c_char> = ZeroInitialization::zero_init());
                    B::constructor_1(
                        __p,
                        ParameterObject::bind(temporary!(
                            __tmp_13 = std::slice::from_raw_parts(
                                (c"y".as_ptr()),
                                (0..).take_while(|&i| *(c"y".as_ptr()).add(i) != 0).count() + 1
                            )
                            .to_vec()
                        )),
                    )
                };
                __p
            },
            __base
        ) as *mut A),
    );
    use_6(LvalueRef::bind(
        &(*((std_unique_ptr_A__std_default_delete_A__::operator_deref(LvalueRef::bind(
            &raw const p,
        )))
        .as_ptr() as *mut A)),
    ));
    {
        temporary!(__tmp_14: std_unique_ptr_A__std_default_delete_A__ = ZeroInitialization::zero_init());
        ({
            temporary!(
                __tmp_14,
                std_unique_ptr_A__std_default_delete_A__::constructor_6(
                    &raw mut __tmp_14,
                    RvalueRef::bind(&mut p)
                )
            );
            take_7(ParameterObject::bind(&mut __tmp_14))
        })
    };
    libc::printf(
        c"%d\n".as_ptr() as *const libc::c_char,
        (({
            let _p: *const std_unique_ptr_A__std_default_delete_A__ = &p;
            operator_eq_0(LvalueRef::bind(_p), std::ptr::null_mut())
        }) as i32),
    );
    object!(b, (std_unique_ptr_B__std_default_delete_B__), |b| {
        make_unique_4(b, &std::mem::transmute(*b"z\0"))
    });
    let mut raw_: *mut A = (base_ptr!(
        std_unique_ptr_B__std_default_delete_B__::get(LvalueRef::bind(&raw const b),),
        __base
    ) as *mut A);
    use_6(LvalueRef::bind(&(*raw_)));
    object!(
        up,
        std_unique_ptr_A__std_default_delete_A__::constructor_7_2(RvalueRef::bind(&mut b))
    );
    use_6(LvalueRef::bind(
        &(*((std_unique_ptr_A__std_default_delete_A__::operator_deref(LvalueRef::bind(
            &raw const up,
        )))
        .as_ptr() as *mut A)),
    ));
    let mut rel: *mut A =
        std_unique_ptr_A__std_default_delete_A__::release(LvalueRef::bind(&raw mut up));
    {
        let __p = rel;
        if !__p.is_null() {
            let __p = (__p as *mut A);
            let __f = (*__p).__vptr.get().__delete;
            __f(__p);
        }
    };
    libc::printf(c"\n".as_ptr() as *const libc::c_char);
    CxxVector::clear((&mut v).bind_lvalue());
    libc::printf(c"\n".as_ptr() as *const libc::c_char);
    0
}
impl Constructor<(RvalueRef<Self>,)> for std_unique_ptr_A__std_default_delete_A__ {
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *mut Self);
        std_unique_ptr_A__std_default_delete_A__::constructor_6(__return, RvalueRef::bind(args));
    }
}
impl MoveAssignable for std_unique_ptr_A__std_default_delete_A__ {
    unsafe fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!("std_unique_ptr_A__std_default_delete_A__::move_assign is never defined")
    }
}
impl MoveAssignable for std_unique_ptr_B__std_default_delete_B__ {
    unsafe fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!("std_unique_ptr_B__std_default_delete_B__::move_assign is never defined")
    }
}
impl MoveAssignable for std_unique_ptr_C__std_default_delete_C__ {
    unsafe fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!("std_unique_ptr_C__std_default_delete_C__::move_assign is never defined")
    }
}
pub unsafe fn __cpp2rust_init_globals() {}
