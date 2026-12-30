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
#[derive(CppRecord, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
pub struct std_exception {
    pub __vptr: VPtr<std_exception_VTable>,
}
pub struct std_exception_VTable {
    pub __type: TypeInfo,
    pub __cast: unsafe fn(*mut std_exception, ::std::any::TypeId) -> *mut (),
    pub __delete: unsafe fn(*mut std_exception),
    pub what: unsafe fn(LvalueRef<Const<std_exception>>) -> *const libc::c_char,
}
impl std_exception {
    const __VTABLE_0: std_exception_VTable = std_exception_VTable {
        __type: TypeInfo::of::<std_exception>(c"St9exception"),
        __cast: |__this, __type| unsafe {
            let __p = __this;
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<std_exception>() {
                return __p.cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |__this| unsafe {
            let __p = __this;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
            ::std::mem::drop(Box::from_raw(__p));
        },
        what: |__this| unsafe {
            std_exception::what(LvalueRef::bind((__this.as_ptr() as *const std_exception)))
        },
    };
    pub unsafe fn what_virtual(this: LvalueRef<Const<std_exception>>) -> *const libc::c_char {
        let __f = (*(this.as_ptr() as *const std_exception)).__vptr.get().what;
        __f(this)
    }
}
impl Polymorphic for std_exception {
    unsafe fn dynamic_cast<__D: 'static>(__p: *mut std_exception) -> *mut __D {
        if __p.is_null() {
            return ::std::ptr::null_mut();
        }
        let __p = (__p as *mut std_exception);
        let __f = (*__p).__vptr.get().__cast;
        __f(__p, ::std::any::TypeId::of::<__D>()) as *mut __D
    }
}
impl std_exception {
    unsafe fn delete_virtual(__p: *mut std_exception) {
        let __p = (__p as *mut std_exception);
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl std_exception {
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).__vptr).write(VPtr::new(&std_exception::__VTABLE_0));
    }
    pub unsafe fn constructor_2(this: *mut Self, _a0: LvalueRef<Const<std_exception>>) {
        let _a0 = (_a0.as_ptr() as *const std_exception);
        (&raw mut (*this).__vptr).write(VPtr::new(&std_exception::__VTABLE_0));
    }
    pub unsafe fn what(this: LvalueRef<Const<Self>>) -> *const libc::c_char {
        let this = (this.as_ptr() as *const std_exception);
        return c"std::exception".as_ptr();
    }
}
impl Destructible for std_exception {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut std_exception);
        (&raw mut (*this).__vptr).write(VPtr::new(&std_exception::__VTABLE_0));
    }
    unsafe fn delete_object(this: *mut Self) {
        Self::delete_virtual(this)
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_default_delete_W_I_ {
    __empty: u8,
}
impl std_default_delete_W_I_ {
    pub unsafe fn operator_call(this: LvalueRef<Const<Self>>, mut p: *mut W_I) {
        let this = (this.as_ptr() as *const std_default_delete_W_I_);
        const _: () = assert!(true, "!is_void<T>::value");;
        const _: () = assert!(
            ((::std::mem::size_of::<W_I>()) > (0_usize)),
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
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_default_delete_L_ {
    __empty: u8,
}
impl std_default_delete_L_ {
    pub unsafe fn operator_call(this: LvalueRef<Const<Self>>, mut p: *mut L) {
        let this = (this.as_ptr() as *const std_default_delete_L_);
        const _: () = assert!(true, "!is_void<T>::value");;
        const _: () = assert!(((::std::mem::size_of::<L>()) > (0_usize)), "sizeof(T) > 0");;
        {
            let __p = p;
            if !__p.is_null() {
                Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
                ::std::mem::drop(Box::from_raw(__p))
            }
        };
    }
}
impl std___unique_ptr_data_W_I_ptr__std_default_delete_W_I___true_ {
    pub unsafe fn constructor_4_1(
        this: *mut Self,
        mut p: *mut W_I,
        _a1: LvalueRef<std___unique_ptr_data_W_I_ptr__std_default_delete_W_I___true_>,
        mut _a2: TrueType,
    ) {
        let _a1 =
            (_a1.as_ptr() as *mut std___unique_ptr_data_W_I_ptr__std_default_delete_W_I___true_);
        (&raw mut (*this).pointer_).write(p);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___unique_ptr_data_W_I_ptr__std_default_delete_W_I___true_ {
    pub pointer_: *mut W_I,
}
impl std___unique_ptr_data_W_I_ptr__std_default_delete_W_I___true_ {
    pub unsafe fn constructor_2(this: *mut Self, mut p: *mut W_I) {
        (&raw mut (*this).pointer_).write(p);
    }
    pub unsafe fn __destroy(this: LvalueRef<Self>, mut p: *mut W_I) {
        let this =
            (this.as_ptr() as *mut std___unique_ptr_data_W_I_ptr__std_default_delete_W_I___true_);
        let mut deleter: std_default_delete_W_I_ = <std_default_delete_W_I_>::default();
        std_default_delete_W_I_::operator_call(LvalueRef::bind(&raw const deleter), p);
    }
}
impl std___unique_ptr_data_T_ptr__std_default_delete_T___true_ {
    pub unsafe fn constructor_4_1(
        this: *mut Self,
        mut p: *mut T,
        _a1: LvalueRef<std___unique_ptr_data_T_ptr__std_default_delete_T___true_>,
        mut _a2: TrueType,
    ) {
        let _a1 = (_a1.as_ptr() as *mut std___unique_ptr_data_T_ptr__std_default_delete_T___true_);
        (&raw mut (*this).pointer_).write(p);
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
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn constructor_2(this: *mut Self, mut p: *mut T) {
        (&raw mut (*this).pointer_).write(p);
    }
    pub unsafe fn __destroy(this: LvalueRef<Self>, mut p: *mut T) {
        let this =
            (this.as_ptr() as *mut std___unique_ptr_data_T_ptr__std_default_delete_T___true_);
        let mut deleter: std_default_delete_T_ = <std_default_delete_T_>::default();
        std_default_delete_T_::operator_call(LvalueRef::bind(&raw const deleter), p);
    }
    pub unsafe fn __reset(this: LvalueRef<Self>, mut p: *mut T) {
        let this =
            (this.as_ptr() as *mut std___unique_ptr_data_T_ptr__std_default_delete_T___true_);
        let mut old: *mut T = (*this).pointer_;
        (*this).pointer_ = p;
        if !((old).is_null()) {
            std___unique_ptr_data_T_ptr__std_default_delete_T___true_::__destroy(
                LvalueRef::bind(this),
                old,
            );
        }
    }
    pub unsafe fn __assign_8_struct_T_ptr_struct_std_default_delete_struct_T__1(
        this: LvalueRef<Self>,
        mut p: *mut T,
        _a1: LvalueRef<std___unique_ptr_data_T_ptr__std_default_delete_T___true_>,
    ) {
        let this =
            (this.as_ptr() as *mut std___unique_ptr_data_T_ptr__std_default_delete_T___true_);
        let _a1 = (_a1.as_ptr() as *mut std___unique_ptr_data_T_ptr__std_default_delete_T___true_);
        std___unique_ptr_data_T_ptr__std_default_delete_T___true_::__reset(
            LvalueRef::bind(this),
            p,
        );
    }
}
impl Default for std___unique_ptr_data_T_ptr__std_default_delete_T___true_ {
    fn default() -> Self {
        unsafe {
            std___unique_ptr_data_T_ptr__std_default_delete_T___true_ {
                pointer_: std::ptr::null_mut(),
            }
        }
    }
}
impl std___unique_ptr_data_L_ptr__std_default_delete_L___true_ {
    pub unsafe fn constructor_4_1(
        this: *mut Self,
        mut p: *mut L,
        _a1: LvalueRef<std___unique_ptr_data_L_ptr__std_default_delete_L___true_>,
        mut _a2: TrueType,
    ) {
        let _a1 = (_a1.as_ptr() as *mut std___unique_ptr_data_L_ptr__std_default_delete_L___true_);
        (&raw mut (*this).pointer_).write(p);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___unique_ptr_data_L_ptr__std_default_delete_L___true_ {
    pub pointer_: *mut L,
}
impl std___unique_ptr_data_L_ptr__std_default_delete_L___true_ {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn constructor_2(this: *mut Self, mut p: *mut L) {
        (&raw mut (*this).pointer_).write(p);
    }
    pub unsafe fn __destroy(this: LvalueRef<Self>, mut p: *mut L) {
        let this =
            (this.as_ptr() as *mut std___unique_ptr_data_L_ptr__std_default_delete_L___true_);
        let mut deleter: std_default_delete_L_ = <std_default_delete_L_>::default();
        std_default_delete_L_::operator_call(LvalueRef::bind(&raw const deleter), p);
    }
    pub unsafe fn __reset(this: LvalueRef<Self>, mut p: *mut L) {
        let this =
            (this.as_ptr() as *mut std___unique_ptr_data_L_ptr__std_default_delete_L___true_);
        let mut old: *mut L = (*this).pointer_;
        (*this).pointer_ = p;
        if !((old).is_null()) {
            std___unique_ptr_data_L_ptr__std_default_delete_L___true_::__destroy(
                LvalueRef::bind(this),
                old,
            );
        }
    }
    pub unsafe fn __assign_8_struct_L_ptr_struct_std_default_delete_struct_L__1(
        this: LvalueRef<Self>,
        mut p: *mut L,
        _a1: LvalueRef<std___unique_ptr_data_L_ptr__std_default_delete_L___true_>,
    ) {
        let this =
            (this.as_ptr() as *mut std___unique_ptr_data_L_ptr__std_default_delete_L___true_);
        let _a1 = (_a1.as_ptr() as *mut std___unique_ptr_data_L_ptr__std_default_delete_L___true_);
        std___unique_ptr_data_L_ptr__std_default_delete_L___true_::__reset(
            LvalueRef::bind(this),
            p,
        );
    }
}
impl Default for std___unique_ptr_data_L_ptr__std_default_delete_L___true_ {
    fn default() -> Self {
        unsafe {
            std___unique_ptr_data_L_ptr__std_default_delete_L___true_ {
                pointer_: std::ptr::null_mut(),
            }
        }
    }
}
impl std_unique_ptr_W_I__std_default_delete_W_I__ {
    pub unsafe fn constructor_3_1(this: *mut Self, mut p: *mut W_I) {
        std___unique_ptr_data_W_I_ptr__std_default_delete_W_I___true_::constructor_2(
            &raw mut (*this).data_,
            p,
        );
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
pub struct std_unique_ptr_W_I__std_default_delete_W_I__ {
    data_: std___unique_ptr_data_W_I_ptr__std_default_delete_W_I___true_,
}
impl std_unique_ptr_W_I__std_default_delete_W_I__ {
    pub unsafe fn constructor_6(
        this: *mut Self,
        other: RvalueRef<std_unique_ptr_W_I__std_default_delete_W_I__>,
    ) {
        let other = (other.as_ptr() as *mut std_unique_ptr_W_I__std_default_delete_W_I__);
        std___unique_ptr_data_W_I_ptr__std_default_delete_W_I___true_::constructor_4_1(
            &raw mut (*this).data_,
            std_unique_ptr_W_I__std_default_delete_W_I__::release(LvalueRef::bind(
                &raw mut (*other),
            )),
            LvalueRef::bind(&mut (*other).data_),
            TrueType,
        );
    }
    pub unsafe fn operator_arrow(this: LvalueRef<Const<Self>>) -> *mut W_I {
        let this = (this.as_ptr() as *const std_unique_ptr_W_I__std_default_delete_W_I__);
        return (*this).data_.pointer_;
    }
    pub unsafe fn to_bool(this: LvalueRef<Const<Self>>) -> bool {
        let this = (this.as_ptr() as *const std_unique_ptr_W_I__std_default_delete_W_I__);
        return !(((*this).data_.pointer_).is_null());
    }
    pub unsafe fn release(this: LvalueRef<Self>) -> *mut W_I {
        let this = (this.as_ptr() as *mut std_unique_ptr_W_I__std_default_delete_W_I__);
        let mut p: *mut W_I = (*this).data_.pointer_;
        (*this).data_.pointer_ = std::ptr::null_mut();
        return p;
    }
}
impl Destructible for std_unique_ptr_W_I__std_default_delete_W_I__ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut std_unique_ptr_W_I__std_default_delete_W_I__);
        if !(((*this).data_.pointer_).is_null()) {
            ({
                let _p: *mut W_I = (*this).data_.pointer_;
                std___unique_ptr_data_W_I_ptr__std_default_delete_W_I___true_::__destroy(
                    LvalueRef::bind(&raw mut (*this).data_),
                    _p,
                )
            });
        }
        (*this).data_.pointer_ = std::ptr::null_mut();
    }
}
impl std_unique_ptr_T__std_default_delete_T__ {
    pub unsafe fn constructor_1_1(this: *mut Self) {
        (&raw mut (*this).data_)
            .write(<std___unique_ptr_data_T_ptr__std_default_delete_T___true_>::default());
    }
}
impl std_unique_ptr_T__std_default_delete_T__ {
    pub unsafe fn constructor_3_2(this: *mut Self, mut p: *mut T) {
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
    pub unsafe fn constructor_6(
        this: *mut Self,
        other: RvalueRef<std_unique_ptr_T__std_default_delete_T__>,
    ) {
        let other = (other.as_ptr() as *mut std_unique_ptr_T__std_default_delete_T__);
        std___unique_ptr_data_T_ptr__std_default_delete_T___true_::constructor_4_1(
            &raw mut (*this).data_,
            std_unique_ptr_T__std_default_delete_T__::release(LvalueRef::bind(&raw mut (*other))),
            LvalueRef::bind(&mut (*other).data_),
            TrueType,
        );
    }
    pub unsafe fn operator_arrow(this: LvalueRef<Const<Self>>) -> *mut T {
        let this = (this.as_ptr() as *const std_unique_ptr_T__std_default_delete_T__);
        return (*this).data_.pointer_;
    }
    pub unsafe fn get(this: LvalueRef<Const<Self>>) -> *mut T {
        let this = (this.as_ptr() as *const std_unique_ptr_T__std_default_delete_T__);
        return (*this).data_.pointer_;
    }
    pub unsafe fn to_bool(this: LvalueRef<Const<Self>>) -> bool {
        let this = (this.as_ptr() as *const std_unique_ptr_T__std_default_delete_T__);
        return !(((*this).data_.pointer_).is_null());
    }
    pub unsafe fn release(this: LvalueRef<Self>) -> *mut T {
        let this = (this.as_ptr() as *mut std_unique_ptr_T__std_default_delete_T__);
        let mut p: *mut T = (*this).data_.pointer_;
        (*this).data_.pointer_ = std::ptr::null_mut();
        return p;
    }
}
impl Destructible for std_unique_ptr_T__std_default_delete_T__ {
    unsafe fn destroy(this: LvalueRef<Self>) {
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
impl MoveAssignable for std_unique_ptr_T__std_default_delete_T__ {
    unsafe fn move_assign(
        this: LvalueRef<Self>,
        other: RvalueRef<std_unique_ptr_T__std_default_delete_T__>,
    ) -> LvalueRef<std_unique_ptr_T__std_default_delete_T__> {
        let this = (this.as_ptr() as *mut std_unique_ptr_T__std_default_delete_T__);
        let other = (other.as_ptr() as *mut std_unique_ptr_T__std_default_delete_T__);
        ({
            let _p: *mut T = std_unique_ptr_T__std_default_delete_T__::release(LvalueRef::bind(
                &raw mut (*other),
            ));
            let _arg1: *mut std___unique_ptr_data_T_ptr__std_default_delete_T___true_ =
                &mut (*other).data_;
            std___unique_ptr_data_T_ptr__std_default_delete_T___true_ :: __assign_8_struct_T_ptr_struct_std_default_delete_struct_T__1 ( LvalueRef::bind(&raw mut ( * this ) . data_ ) , _p , LvalueRef ::bind ( _arg1 ) , )
        });
        return LvalueRef::bind(&mut (*this));
    }
}
impl std_unique_ptr_L__std_default_delete_L__ {
    pub unsafe fn constructor_1_1(this: *mut Self) {
        (&raw mut (*this).data_)
            .write(<std___unique_ptr_data_L_ptr__std_default_delete_L___true_>::default());
    }
}
impl std_unique_ptr_L__std_default_delete_L__ {
    pub unsafe fn constructor_3_2(this: *mut Self, mut p: *mut L) {
        std___unique_ptr_data_L_ptr__std_default_delete_L___true_::constructor_2(
            &raw mut (*this).data_,
            p,
        );
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
pub struct std_unique_ptr_L__std_default_delete_L__ {
    data_: std___unique_ptr_data_L_ptr__std_default_delete_L___true_,
}
impl std_unique_ptr_L__std_default_delete_L__ {
    pub unsafe fn constructor_6(
        this: *mut Self,
        other: RvalueRef<std_unique_ptr_L__std_default_delete_L__>,
    ) {
        let other = (other.as_ptr() as *mut std_unique_ptr_L__std_default_delete_L__);
        std___unique_ptr_data_L_ptr__std_default_delete_L___true_::constructor_4_1(
            &raw mut (*this).data_,
            std_unique_ptr_L__std_default_delete_L__::release(LvalueRef::bind(&raw mut (*other))),
            LvalueRef::bind(&mut (*other).data_),
            TrueType,
        );
    }
    pub unsafe fn operator_arrow(this: LvalueRef<Const<Self>>) -> *mut L {
        let this = (this.as_ptr() as *const std_unique_ptr_L__std_default_delete_L__);
        return (*this).data_.pointer_;
    }
    pub unsafe fn get(this: LvalueRef<Const<Self>>) -> *mut L {
        let this = (this.as_ptr() as *const std_unique_ptr_L__std_default_delete_L__);
        return (*this).data_.pointer_;
    }
    pub unsafe fn release(this: LvalueRef<Self>) -> *mut L {
        let this = (this.as_ptr() as *mut std_unique_ptr_L__std_default_delete_L__);
        let mut p: *mut L = (*this).data_.pointer_;
        (*this).data_.pointer_ = std::ptr::null_mut();
        return p;
    }
}
impl Destructible for std_unique_ptr_L__std_default_delete_L__ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut std_unique_ptr_L__std_default_delete_L__);
        if !(((*this).data_.pointer_).is_null()) {
            ({
                let _p: *mut L = (*this).data_.pointer_;
                std___unique_ptr_data_L_ptr__std_default_delete_L___true_::__destroy(
                    LvalueRef::bind(&raw mut (*this).data_),
                    _p,
                )
            });
        }
        (*this).data_.pointer_ = std::ptr::null_mut();
    }
}
impl MoveAssignable for std_unique_ptr_L__std_default_delete_L__ {
    unsafe fn move_assign(
        this: LvalueRef<Self>,
        other: RvalueRef<std_unique_ptr_L__std_default_delete_L__>,
    ) -> LvalueRef<std_unique_ptr_L__std_default_delete_L__> {
        let this = (this.as_ptr() as *mut std_unique_ptr_L__std_default_delete_L__);
        let other = (other.as_ptr() as *mut std_unique_ptr_L__std_default_delete_L__);
        ({
            let _p: *mut L = std_unique_ptr_L__std_default_delete_L__::release(LvalueRef::bind(
                &raw mut (*other),
            ));
            let _arg1: *mut std___unique_ptr_data_L_ptr__std_default_delete_L___true_ =
                &mut (*other).data_;
            std___unique_ptr_data_L_ptr__std_default_delete_L___true_ :: __assign_8_struct_L_ptr_struct_std_default_delete_struct_L__1 ( LvalueRef::bind(&raw mut ( * this ) . data_ ) , _p , LvalueRef ::bind ( _arg1 ) , )
        });
        return LvalueRef::bind(&mut (*this));
    }
}
pub unsafe fn make_unique_0(
    __return: *mut std_unique_ptr_T__std_default_delete_T__,
    args: LvalueRef<i32>,
) {
    let args = (args.as_ptr() as *mut i32);
    std_unique_ptr_T__std_default_delete_T__::constructor_3_2(__return, {
        let __p: *mut T = Box::leak(Box::new(<T>::zero_init()));
        T::constructor_1(__p, (*args));
        __p
    });
    return;
}
pub unsafe fn make_unique_1(__return: *mut std_unique_ptr_L__std_default_delete_L__) {
    std_unique_ptr_L__std_default_delete_L__::constructor_3_2(__return, {
        let __p: *mut L = Box::leak(Box::new(<L>::zero_init()));
        L::constructor_1(__p);
        __p
    });
    return;
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_type_info {
    name_: *const libc::c_char,
}
impl std_type_info {
    pub unsafe fn constructor_1(this: *mut Self, mut name: *const libc::c_char) {
        (&raw mut (*this).name_).write(name);
    }
    pub unsafe fn name(this: LvalueRef<Const<Self>>) -> *const libc::c_char {
        let this = (this.as_ptr() as *const std_type_info);
        return (*this).name_;
    }
    pub unsafe fn before(
        this: LvalueRef<Const<Self>>,
        other: LvalueRef<Const<std_type_info>>,
    ) -> bool {
        let this = (this.as_ptr() as *const std_type_info);
        let other = (other.as_ptr() as *const std_type_info);
        return ((std_type_info::__compare(LvalueRef::bind(this), LvalueRef::bind(other))) < (0));
    }
    pub unsafe fn hash_code(this: LvalueRef<Const<Self>>) -> usize {
        let this = (this.as_ptr() as *const std_type_info);
        let mut hash: usize = (14695981039346656037_u64 as usize);
        {
            let mut c: *const libc::c_char = (*this).name_;
            'loop_: while (((*c) as i32) != (0)) {
                'for_body: {
                    hash = ((((hash) ^ (((*c) as u8) as usize)) as u64)
                        .wrapping_mul((1099511628211_u64 as u64))
                        as usize);
                }
                c.prefix_inc();
            }
        }
        return hash;
    }
    pub unsafe fn operator_eq(
        this: LvalueRef<Const<Self>>,
        other: LvalueRef<Const<std_type_info>>,
    ) -> bool {
        let this = (this.as_ptr() as *const std_type_info);
        let other = (other.as_ptr() as *const std_type_info);
        return ((std_type_info::__compare(LvalueRef::bind(this), LvalueRef::bind(other))) == (0));
    }
    pub unsafe fn operator_ne(
        this: LvalueRef<Const<Self>>,
        other: LvalueRef<Const<std_type_info>>,
    ) -> bool {
        let this = (this.as_ptr() as *const std_type_info);
        let other = (other.as_ptr() as *const std_type_info);
        return ((std_type_info::__compare(LvalueRef::bind(this), LvalueRef::bind(other))) != (0));
    }
    unsafe fn __compare(
        this: LvalueRef<Const<Self>>,
        other: LvalueRef<Const<std_type_info>>,
    ) -> i32 {
        let this = (this.as_ptr() as *const std_type_info);
        let other = (other.as_ptr() as *const std_type_info);
        let mut a: *const libc::c_char = (*this).name_;
        let mut b: *const libc::c_char = (*other).name_;
        'loop_: while (((*a) as i32) != (0)) && (((*a) as i32) == ((*b) as i32)) {
            a.prefix_inc();
            b.prefix_inc();
        }
        return ((((*a) as u8) as i32) - (((*b) as u8) as i32));
    }
}
impl std_shared_ptr_Obs_ {
    pub unsafe fn constructor_13_1(this: *mut Self, other: LvalueRef<Const<std_weak_ptr_Obs_>>) {
        let other = (other.as_ptr() as *const std_weak_ptr_Obs_);
        (&raw mut (*this).pointer_).write((*other).pointer_);
        (&raw mut (*this).block_).write((*other).block_);
        if std_weak_ptr_Obs_::expired(LvalueRef::bind(&raw const (*other))) {
            ::libcc2rs::throw_unsafe(
                {
                    let __p: *mut std_bad_weak_ptr =
                        Box::leak(Box::new(<std_bad_weak_ptr>::zero_init()));
                    std_bad_weak_ptr::constructor_1(__p);
                    __p
                },
                "bad_weak_ptr",
                [
                    ("St12bad_weak_ptr", |__p| Box::new(__p)),
                    ("St9exception", |__p| {
                        Box::new((base_ptr!(__p, __base) as *mut std_exception))
                    }),
                ],
            );
        }
        std___control_block::acquire((*this).block_);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord)]
pub struct std_shared_ptr_Obs_ {
    pointer_: *mut Obs,
    block_: *mut std___control_block,
}
impl std_shared_ptr_Obs_ {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn operator_arrow(this: LvalueRef<Const<Self>>) -> *mut Obs {
        let this = (this.as_ptr() as *const std_shared_ptr_Obs_);
        return (*this).pointer_;
    }
    pub unsafe fn to_bool(this: LvalueRef<Const<Self>>) -> bool {
        let this = (this.as_ptr() as *const std_shared_ptr_Obs_);
        return !(((*this).pointer_).is_null());
    }
}
impl Destructible for std_shared_ptr_Obs_ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut std_shared_ptr_Obs_);
        std___control_block::release((*this).block_);
    }
}
impl Default for std_shared_ptr_Obs_ {
    fn default() -> Self {
        unsafe {
            std_shared_ptr_Obs_ {
                pointer_: std::ptr::null_mut(),
                block_: std::ptr::null_mut(),
            }
        }
    }
}
impl std_shared_ptr_std_basic_string_char__ {
    pub unsafe fn constructor_3_1(this: *mut Self, mut p: *mut Vec<libc::c_char>) {
        (&raw mut (*this).pointer_).write(p);
        (&raw mut (*this).block_).write(
            std_shared_ptr_std_basic_string_char__::__new_block_39_class_std_basic_string_char_(
                p, FalseType,
            ),
        );
        std_shared_ptr_std_basic_string_char__::__share_this_43_class_std_basic_string_char_(
            LvalueRef::bind(this),
            p,
        );
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord)]
pub struct std_shared_ptr_std_basic_string_char__ {
    pointer_: *mut Vec<libc::c_char>,
    block_: *mut std___control_block,
}
impl std_shared_ptr_std_basic_string_char__ {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn constructor_2(this: *mut Self, mut _a0: *mut ::libc::c_void) {
        (&raw mut (*this).pointer_).write(std::ptr::null_mut());
        (&raw mut (*this).block_).write(std::ptr::null_mut());
    }
    pub unsafe fn constructor_9(
        this: *mut Self,
        other: LvalueRef<Const<std_shared_ptr_std_basic_string_char__>>,
    ) {
        let other = (other.as_ptr() as *const std_shared_ptr_std_basic_string_char__);
        (&raw mut (*this).pointer_).write((*other).pointer_);
        (&raw mut (*this).block_).write((*other).block_);
        std___control_block::acquire((*this).block_);
    }
    pub unsafe fn constructor_11(
        this: *mut Self,
        other: RvalueRef<std_shared_ptr_std_basic_string_char__>,
    ) {
        let other = (other.as_ptr() as *mut std_shared_ptr_std_basic_string_char__);
        (&raw mut (*this).pointer_).write((*other).pointer_);
        (&raw mut (*this).block_).write((*other).block_);
        (*other).pointer_ = std::ptr::null_mut();
        (*other).block_ = std::ptr::null_mut();
    }
    pub unsafe fn swap(
        this: LvalueRef<Self>,
        other: LvalueRef<std_shared_ptr_std_basic_string_char__>,
    ) {
        let this = (this.as_ptr() as *mut std_shared_ptr_std_basic_string_char__);
        let other = (other.as_ptr() as *mut std_shared_ptr_std_basic_string_char__);
        swap(
            (&mut (*this).pointer_).bind_lvalue(),
            (&mut (*other).pointer_).bind_lvalue(),
        );
        swap(
            (&mut (*this).block_).bind_lvalue(),
            (&mut (*other).block_).bind_lvalue(),
        );
    }
    pub unsafe fn operator_arrow(this: LvalueRef<Const<Self>>) -> *mut Vec<libc::c_char> {
        let this = (this.as_ptr() as *const std_shared_ptr_std_basic_string_char__);
        return (*this).pointer_;
    }
    pub unsafe fn use_count(this: LvalueRef<Const<Self>>) -> i64 {
        let this = (this.as_ptr() as *const std_shared_ptr_std_basic_string_char__);
        return if ((*this).block_).is_null() {
            0_i64
        } else {
            (*(*this).block_).uses
        };
    }
    unsafe fn __new_block_39_class_std_basic_string_char_(
        mut p: *mut Vec<libc::c_char>,
        mut _a1: FalseType,
    ) -> *mut std___control_block {
        const _: () = assert!(true, "!is_void<U>::value");;
        const _: () = assert!(
            ((::std::mem::size_of::<Vec<libc::c_char>>()) > (0_usize)),
            "sizeof(U) > 0"
        );;
        match ::libcc2rs::catch::<*mut std___control_block>(&["..."], || unsafe {
            return ::libcc2rs::Flow::Return(
                (base_ptr!(
                    {
                        let __p: *mut std___pointer_block_std_basic_string_char__ = Box::leak(
                            Box::new(<std___pointer_block_std_basic_string_char__>::zero_init()),
                        );
                        std___pointer_block_std_basic_string_char__::constructor_1(__p, p);
                        __p
                    },
                    __base
                ) as *mut std___control_block),
            );
            ::libcc2rs::Flow::Next
        }) {
            Ok(::libcc2rs::Flow::Next) => {}
            Ok(::libcc2rs::Flow::Return(__value)) => return __value,
            Err(__caught) => {
                {
                    let __p = p;
                    if !__p.is_null() {
                        Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
                        ::std::mem::drop(Box::from_raw(__p))
                    }
                };
                ::libcc2rs::rethrow();
            }
            _ => unreachable!(),
        };
        panic!("ub: non-void function does not return a value")
    }
    unsafe fn __share_42_class_std_basic_string_char__struct_std_integral_constant__Bool__false_(
        this: LvalueRef<Self>,
        mut _a0: *mut Vec<libc::c_char>,
        mut _a1: FalseType,
        mut _a2: i64,
    ) {
        let this = (this.as_ptr() as *mut std_shared_ptr_std_basic_string_char__);
    }
    unsafe fn __share_this_43_class_std_basic_string_char_(
        this: LvalueRef<Self>,
        mut p: *mut Vec<libc::c_char>,
    ) {
        let this = (this.as_ptr() as *mut std_shared_ptr_std_basic_string_char__);
        std_shared_ptr_std_basic_string_char__ :: __share_42_class_std_basic_string_char__struct_std_integral_constant__Bool__false_ ( LvalueRef::bind(this ) , p , FalseType , 0_i64 , ) ;
    }
}
impl Destructible for std_shared_ptr_std_basic_string_char__ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut std_shared_ptr_std_basic_string_char__);
        std___control_block::release((*this).block_);
    }
}
impl CopyAssignable for std_shared_ptr_std_basic_string_char__ {
    unsafe fn copy_assign(
        this: LvalueRef<Self>,
        other: LvalueRef<Const<std_shared_ptr_std_basic_string_char__>>,
    ) -> LvalueRef<std_shared_ptr_std_basic_string_char__> {
        let this = (this.as_ptr() as *mut std_shared_ptr_std_basic_string_char__);
        let other = (other.as_ptr() as *const std_shared_ptr_std_basic_string_char__);
        {
            temporary!(__tmp_0: std_shared_ptr_std_basic_string_char__ = ZeroInitialization::zero_init());
            std_shared_ptr_std_basic_string_char__::swap(
                LvalueRef::bind(
                    &mut (*(temporary!(
                        __tmp_0,
                        std_shared_ptr_std_basic_string_char__::constructor_9(
                            &raw mut __tmp_0,
                            LvalueRef::bind(other)
                        )
                    ))),
                ),
                LvalueRef::bind(&mut (*this)),
            )
        };
        return LvalueRef::bind(&mut (*this));
    }
}
impl MoveAssignable for std_shared_ptr_std_basic_string_char__ {
    unsafe fn move_assign(
        this: LvalueRef<Self>,
        other: RvalueRef<std_shared_ptr_std_basic_string_char__>,
    ) -> LvalueRef<std_shared_ptr_std_basic_string_char__> {
        let this = (this.as_ptr() as *mut std_shared_ptr_std_basic_string_char__);
        let other = (other.as_ptr() as *mut std_shared_ptr_std_basic_string_char__);
        {
            temporary!(__tmp_1: std_shared_ptr_std_basic_string_char__ = ZeroInitialization::zero_init());
            std_shared_ptr_std_basic_string_char__::swap(
                LvalueRef::bind(
                    &mut (*(temporary!(
                        __tmp_1,
                        std_shared_ptr_std_basic_string_char__::constructor_11(
                            &raw mut __tmp_1,
                            RvalueRef::bind(other)
                        )
                    ))),
                ),
                LvalueRef::bind(&mut (*this)),
            )
        };
        return LvalueRef::bind(&mut (*this));
    }
}
impl Default for std_shared_ptr_std_basic_string_char__ {
    fn default() -> Self {
        unsafe {
            std_shared_ptr_std_basic_string_char__ {
                pointer_: std::ptr::null_mut(),
                block_: std::ptr::null_mut(),
            }
        }
    }
}
impl std_shared_ptr_P_ {
    pub unsafe fn constructor_3_1(this: *mut Self, mut p: *mut P) {
        (&raw mut (*this).pointer_).write(p);
        (&raw mut (*this).block_).write(std_shared_ptr_P_::__new_block_39_struct_P(p, FalseType));
        std_shared_ptr_P_::__share_this_43_struct_P(LvalueRef::bind(this), p);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord)]
pub struct std_shared_ptr_P_ {
    pointer_: *mut P,
    block_: *mut std___control_block,
}
impl std_shared_ptr_P_ {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn constructor_2(this: *mut Self, mut _a0: *mut ::libc::c_void) {
        (&raw mut (*this).pointer_).write(std::ptr::null_mut());
        (&raw mut (*this).block_).write(std::ptr::null_mut());
    }
    pub unsafe fn constructor_11(this: *mut Self, other: RvalueRef<std_shared_ptr_P_>) {
        let other = (other.as_ptr() as *mut std_shared_ptr_P_);
        (&raw mut (*this).pointer_).write((*other).pointer_);
        (&raw mut (*this).block_).write((*other).block_);
        (*other).pointer_ = std::ptr::null_mut();
        (*other).block_ = std::ptr::null_mut();
    }
    pub unsafe fn swap(this: LvalueRef<Self>, other: LvalueRef<std_shared_ptr_P_>) {
        let this = (this.as_ptr() as *mut std_shared_ptr_P_);
        let other = (other.as_ptr() as *mut std_shared_ptr_P_);
        swap(
            (&mut (*this).pointer_).bind_lvalue(),
            (&mut (*other).pointer_).bind_lvalue(),
        );
        swap(
            (&mut (*this).block_).bind_lvalue(),
            (&mut (*other).block_).bind_lvalue(),
        );
    }
    pub unsafe fn operator_arrow(this: LvalueRef<Const<Self>>) -> *mut P {
        let this = (this.as_ptr() as *const std_shared_ptr_P_);
        return (*this).pointer_;
    }
    unsafe fn __new_block_39_struct_P(
        mut p: *mut P,
        mut _a1: FalseType,
    ) -> *mut std___control_block {
        const _: () = assert!(true, "!is_void<U>::value");;
        const _: () = assert!(((::std::mem::size_of::<P>()) > (0_usize)), "sizeof(U) > 0");;
        match ::libcc2rs::catch::<*mut std___control_block>(&["..."], || unsafe {
            return ::libcc2rs::Flow::Return(
                (base_ptr!(
                    {
                        let __p: *mut std___pointer_block_P_ =
                            Box::leak(Box::new(<std___pointer_block_P_>::zero_init()));
                        std___pointer_block_P_::constructor_1(__p, p);
                        __p
                    },
                    __base
                ) as *mut std___control_block),
            );
            ::libcc2rs::Flow::Next
        }) {
            Ok(::libcc2rs::Flow::Next) => {}
            Ok(::libcc2rs::Flow::Return(__value)) => return __value,
            Err(__caught) => {
                {
                    let __p = p;
                    if !__p.is_null() {
                        let __p = (base_ptr!(__p, __base) as *mut Obs);
                        let __f = (*__p).__vptr.get().__delete;
                        __f(__p);
                    }
                };
                ::libcc2rs::rethrow();
            }
            _ => unreachable!(),
        };
        panic!("ub: non-void function does not return a value")
    }
    unsafe fn __share_42_struct_P_struct_std_integral_constant__Bool__false_(
        this: LvalueRef<Self>,
        mut _a0: *mut P,
        mut _a1: FalseType,
        mut _a2: i64,
    ) {
        let this = (this.as_ptr() as *mut std_shared_ptr_P_);
    }
    unsafe fn __share_this_43_struct_P(this: LvalueRef<Self>, mut p: *mut P) {
        let this = (this.as_ptr() as *mut std_shared_ptr_P_);
        std_shared_ptr_P_::__share_42_struct_P_struct_std_integral_constant__Bool__false_(
            LvalueRef::bind(this),
            p,
            FalseType,
            0_i64,
        );
    }
}
impl Destructible for std_shared_ptr_P_ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut std_shared_ptr_P_);
        std___control_block::release((*this).block_);
    }
}
impl MoveAssignable for std_shared_ptr_P_ {
    unsafe fn move_assign(
        this: LvalueRef<Self>,
        other: RvalueRef<std_shared_ptr_P_>,
    ) -> LvalueRef<std_shared_ptr_P_> {
        let this = (this.as_ptr() as *mut std_shared_ptr_P_);
        let other = (other.as_ptr() as *mut std_shared_ptr_P_);
        {
            temporary!(__tmp_2: std_shared_ptr_P_ = ZeroInitialization::zero_init());
            std_shared_ptr_P_::swap(
                LvalueRef::bind(
                    &mut (*(temporary!(
                        __tmp_2,
                        std_shared_ptr_P_::constructor_11(&raw mut __tmp_2, RvalueRef::bind(other))
                    ))),
                ),
                LvalueRef::bind(&mut (*this)),
            )
        };
        return LvalueRef::bind(&mut (*this));
    }
}
impl Default for std_shared_ptr_P_ {
    fn default() -> Self {
        unsafe {
            std_shared_ptr_P_ {
                pointer_: std::ptr::null_mut(),
                block_: std::ptr::null_mut(),
            }
        }
    }
}
impl std_weak_ptr_Obs_ {
    pub unsafe fn constructor_4_1(this: *mut Self, other: LvalueRef<Const<std_shared_ptr_P_>>) {
        let other = (other.as_ptr() as *const std_shared_ptr_P_);
        (&raw mut (*this).pointer_).write((base_ptr!((*other).pointer_, __base) as *mut Obs));
        (&raw mut (*this).block_).write((*other).block_);
        std___control_block::acquire_weak((*this).block_);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord)]
pub struct std_weak_ptr_Obs_ {
    pointer_: *mut Obs,
    block_: *mut std___control_block,
}
impl std_weak_ptr_Obs_ {
    pub unsafe fn constructor_2(this: *mut Self, other: LvalueRef<Const<std_weak_ptr_Obs_>>) {
        let other = (other.as_ptr() as *const std_weak_ptr_Obs_);
        (&raw mut (*this).pointer_).write((*other).pointer_);
        (&raw mut (*this).block_).write((*other).block_);
        std___control_block::acquire_weak((*this).block_);
    }
    pub unsafe fn constructor_5(this: *mut Self, other: RvalueRef<std_weak_ptr_Obs_>) {
        let other = (other.as_ptr() as *mut std_weak_ptr_Obs_);
        (&raw mut (*this).pointer_).write((*other).pointer_);
        (&raw mut (*this).block_).write((*other).block_);
        (*other).pointer_ = std::ptr::null_mut();
        (*other).block_ = std::ptr::null_mut();
    }
    pub unsafe fn swap(this: LvalueRef<Self>, other: LvalueRef<std_weak_ptr_Obs_>) {
        let this = (this.as_ptr() as *mut std_weak_ptr_Obs_);
        let other = (other.as_ptr() as *mut std_weak_ptr_Obs_);
        swap(
            (&mut (*this).pointer_).bind_lvalue(),
            (&mut (*other).pointer_).bind_lvalue(),
        );
        swap(
            (&mut (*this).block_).bind_lvalue(),
            (&mut (*other).block_).bind_lvalue(),
        );
    }
    pub unsafe fn use_count(this: LvalueRef<Const<Self>>) -> i64 {
        let this = (this.as_ptr() as *const std_weak_ptr_Obs_);
        return if ((*this).block_).is_null() {
            0_i64
        } else {
            (*(*this).block_).uses
        };
    }
    pub unsafe fn expired(this: LvalueRef<Const<Self>>) -> bool {
        let this = (this.as_ptr() as *const std_weak_ptr_Obs_);
        return ((std_weak_ptr_Obs_::use_count(LvalueRef::bind(this))) == (0_i64));
    }
    pub unsafe fn lock(this: LvalueRef<Const<Self>>, __return: *mut std_shared_ptr_Obs_) {
        let this = (this.as_ptr() as *const std_weak_ptr_Obs_);
        if std_weak_ptr_Obs_::expired(LvalueRef::bind(this)) {
            (__return).write(<std_shared_ptr_Obs_>::default());
        } else {
            std_shared_ptr_Obs_::constructor_13_1(__return, LvalueRef::bind(&(*this)));
        };
        return;
    }
}
impl Destructible for std_weak_ptr_Obs_ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut std_weak_ptr_Obs_);
        std___control_block::release_weak((*this).block_);
    }
}
impl CopyAssignable for std_weak_ptr_Obs_ {
    unsafe fn copy_assign(
        this: LvalueRef<Self>,
        other: LvalueRef<Const<std_weak_ptr_Obs_>>,
    ) -> LvalueRef<std_weak_ptr_Obs_> {
        let this = (this.as_ptr() as *mut std_weak_ptr_Obs_);
        let other = (other.as_ptr() as *const std_weak_ptr_Obs_);
        {
            temporary!(__tmp_3: std_weak_ptr_Obs_ = ZeroInitialization::zero_init());
            std_weak_ptr_Obs_::swap(
                LvalueRef::bind(
                    &mut (*(temporary!(
                        __tmp_3,
                        std_weak_ptr_Obs_::constructor_2(&raw mut __tmp_3, LvalueRef::bind(other))
                    ))),
                ),
                LvalueRef::bind(&mut (*this)),
            )
        };
        return LvalueRef::bind(&mut (*this));
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[virtual_delete]
#[memberwise(copy_assign, move_assign)]
pub struct std_bad_weak_ptr {
    pub __base: std_exception,
}
impl std_bad_weak_ptr {
    const __VTABLE_0: std_exception_VTable = std_exception_VTable {
        __type: TypeInfo::of::<std_bad_weak_ptr>(c"St12bad_weak_ptr"),
        __cast: |__this, __type| unsafe {
            let __p = (derived_ptr!(__this, std_bad_weak_ptr, __base) as *mut std_bad_weak_ptr);
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<std_bad_weak_ptr>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<std_exception>() {
                return (base_ptr!(__p, __base) as *mut std_exception).cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |__this| unsafe {
            let __p = (derived_ptr!(__this, std_bad_weak_ptr, __base) as *mut std_bad_weak_ptr);
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
            ::std::mem::drop(Box::from_raw(__p));
        },
        what: |__this| unsafe {
            std_bad_weak_ptr::what(LvalueRef::bind(
                (derived_ptr!(
                    (__this.as_ptr() as *const std_exception),
                    std_bad_weak_ptr,
                    __base
                ) as *const std_bad_weak_ptr),
            ))
        },
    };
    pub unsafe fn what_virtual(this: LvalueRef<Const<std_bad_weak_ptr>>) -> *const libc::c_char {
        std_exception::what_virtual(LvalueRef::bind(
            (base_ptr!((this.as_ptr() as *const std_bad_weak_ptr), __base) as *const std_exception),
        ))
    }
}
impl Upcast<std_exception> for std_bad_weak_ptr {
    unsafe fn upcast(__p: *mut std_bad_weak_ptr) -> *mut std_exception {
        (base_ptr!(__p, __base) as *mut std_exception)
    }
}
impl Downcast<std_bad_weak_ptr> for std_exception {
    unsafe fn downcast(__p: *mut std_exception) -> *mut std_bad_weak_ptr {
        (derived_ptr!(__p, std_bad_weak_ptr, __base) as *mut std_bad_weak_ptr)
    }
}
impl Polymorphic for std_bad_weak_ptr {
    unsafe fn dynamic_cast<__D: 'static>(__p: *mut std_bad_weak_ptr) -> *mut __D {
        if __p.is_null() {
            return ::std::ptr::null_mut();
        }
        let __p = (base_ptr!(__p, __base) as *mut std_exception);
        let __f = (*__p).__vptr.get().__cast;
        __f(__p, ::std::any::TypeId::of::<__D>()) as *mut __D
    }
}
impl std_bad_weak_ptr {
    unsafe fn delete_virtual(__p: *mut std_bad_weak_ptr) {
        let __p = (base_ptr!(__p, __base) as *mut std_exception);
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl std_bad_weak_ptr {
    pub unsafe fn what(this: LvalueRef<Const<Self>>) -> *const libc::c_char {
        let this = (this.as_ptr() as *const std_bad_weak_ptr);
        return c"bad_weak_ptr".as_ptr();
    }
    pub unsafe fn constructor_2(this: *mut Self, _a0: LvalueRef<Const<std_bad_weak_ptr>>) {
        let _a0 = (_a0.as_ptr() as *const std_bad_weak_ptr);
        std_exception::constructor_2(&raw mut (*this).__base, LvalueRef::bind(&(*_a0).__base));
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&std_bad_weak_ptr::__VTABLE_0));
    }
    pub unsafe fn constructor_3(this: *mut Self, _a0: RvalueRef<std_bad_weak_ptr>) {
        let _a0 = (_a0.as_ptr() as *mut std_bad_weak_ptr);
        std_exception::constructor_2(&raw mut (*this).__base, LvalueRef::bind(&mut (*_a0).__base));
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&std_bad_weak_ptr::__VTABLE_0));
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        std_exception::constructor_1(&raw mut (*this).__base);
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&std_bad_weak_ptr::__VTABLE_0));
    }
}
#[repr(C)]
#[derive(TypeTraits, CppRecord, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
pub struct std___control_block {
    pub __vptr: VPtr<std___control_block_VTable>,
    pub uses: i64,
    pub weak_uses: i64,
}
pub struct std___control_block_VTable {
    pub __type: TypeInfo,
    pub __cast: unsafe fn(*mut std___control_block, ::std::any::TypeId) -> *mut (),
    pub __delete: unsafe fn(*mut std___control_block),
    pub dispose: unsafe fn(LvalueRef<std___control_block>),
    pub deleter: unsafe fn(
        LvalueRef<std___control_block>,
        LvalueRef<Const<std_type_info>>,
    ) -> *mut ::libc::c_void,
}
impl std___control_block {
    const __VTABLE_0: std___control_block_VTable = std___control_block_VTable {
        __type: TypeInfo::of::<std___control_block>(c"St15__control_block"),
        __cast: |__this, __type| unsafe {
            let __p = __this;
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<std___control_block>() {
                return __p.cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |_| pure_virtual_call(),
        dispose: |__this| pure_virtual_call(),
        deleter: |__this, __a0| unsafe {
            std___control_block::deleter(
                LvalueRef::bind((__this.as_ptr() as *mut std___control_block)),
                __a0,
            )
        },
    };
    pub unsafe fn dispose_virtual(this: LvalueRef<std___control_block>) {
        let __f = (*(this.as_ptr() as *mut std___control_block))
            .__vptr
            .get()
            .dispose;
        __f(this)
    }
    pub unsafe fn deleter_virtual(
        this: LvalueRef<std___control_block>,
        __a0: LvalueRef<Const<std_type_info>>,
    ) -> *mut ::libc::c_void {
        let __f = (*(this.as_ptr() as *mut std___control_block))
            .__vptr
            .get()
            .deleter;
        __f(this, __a0)
    }
}
impl Polymorphic for std___control_block {
    unsafe fn dynamic_cast<__D: 'static>(__p: *mut std___control_block) -> *mut __D {
        if __p.is_null() {
            return ::std::ptr::null_mut();
        }
        let __p = (__p as *mut std___control_block);
        let __f = (*__p).__vptr.get().__cast;
        __f(__p, ::std::any::TypeId::of::<__D>()) as *mut __D
    }
}
impl std___control_block {
    unsafe fn delete_virtual(__p: *mut std___control_block) {
        let __p = (__p as *mut std___control_block);
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl std___control_block {
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).__vptr).write(VPtr::new(&std___control_block::__VTABLE_0));
        (&raw mut (*this).uses).write(1_i64);
        (&raw mut (*this).weak_uses).write(1_i64);
    }
    pub unsafe fn deleter(
        this: LvalueRef<Self>,
        _a0: LvalueRef<Const<std_type_info>>,
    ) -> *mut ::libc::c_void {
        let this = (this.as_ptr() as *mut std___control_block);
        let _a0 = (_a0.as_ptr() as *const std_type_info);
        return std::ptr::null_mut();
    }
    pub unsafe fn acquire(mut block: *mut std___control_block) {
        if !((block).is_null()) {
            (*block).uses = (((*block).uses) + (1_i64));
        }
    }
    pub unsafe fn release(mut block: *mut std___control_block) {
        if !((block).is_null()) {
            (*block).uses = (((*block).uses) - (1_i64));
            if (((*block).uses) == (0_i64)) {
                std___control_block::dispose_virtual(LvalueRef::bind(&raw mut (*block)));
                std___control_block::release_weak(block);
            }
        }
    }
    pub unsafe fn acquire_weak(mut block: *mut std___control_block) {
        if !((block).is_null()) {
            (*block).weak_uses = (((*block).weak_uses) + (1_i64));
        }
    }
    pub unsafe fn release_weak(mut block: *mut std___control_block) {
        if !((block).is_null()) {
            (*block).weak_uses = (((*block).weak_uses) - (1_i64));
            if (((*block).weak_uses) == (0_i64)) {
                {
                    let __p = block;
                    if !__p.is_null() {
                        let __p = (__p as *mut std___control_block);
                        let __f = (*__p).__vptr.get().__delete;
                        __f(__p);
                    }
                };
            }
        }
    }
    pub unsafe fn constructor_3(this: *mut Self, _a0: LvalueRef<Const<std___control_block>>) {
        let _a0 = (_a0.as_ptr() as *const std___control_block);
        (&raw mut (*this).__vptr).write(VPtr::new(&std___control_block::__VTABLE_0));
        (&raw mut (*this).uses).write((*_a0).uses);
        (&raw mut (*this).weak_uses).write((*_a0).weak_uses);
    }
}
impl Destructible for std___control_block {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut std___control_block);
        (&raw mut (*this).__vptr).write(VPtr::new(&std___control_block::__VTABLE_0));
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
pub struct std___pointer_block_P_ {
    pub __base: std___control_block,
    pointer_: *mut P,
}
impl std___pointer_block_P_ {
    const __VTABLE_0: std___control_block_VTable = std___control_block_VTable {
        __type: TypeInfo::of::<std___pointer_block_P_>(c"St15__pointer_blockI1PE"),
        __cast: |__this, __type| unsafe {
            let __p = (derived_ptr!(__this, std___pointer_block_P_, __base)
                as *mut std___pointer_block_P_);
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<std___pointer_block_P_>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<std___control_block>() {
                return (base_ptr!(__p, __base) as *mut std___control_block).cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |__this| unsafe {
            let __p = (derived_ptr!(__this, std___pointer_block_P_, __base)
                as *mut std___pointer_block_P_);
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
            ::std::mem::drop(Box::from_raw(__p));
        },
        dispose: |__this| unsafe {
            std___pointer_block_P_::dispose(LvalueRef::bind(
                (derived_ptr!(
                    (__this.as_ptr() as *mut std___control_block),
                    std___pointer_block_P_,
                    __base
                ) as *mut std___pointer_block_P_),
            ))
        },
        deleter: |__this, __a0| unsafe {
            std___control_block::deleter(
                LvalueRef::bind((__this.as_ptr() as *mut std___control_block)),
                __a0,
            )
        },
    };
    pub unsafe fn dispose_virtual(this: LvalueRef<std___pointer_block_P_>) {
        std___control_block::dispose_virtual(LvalueRef::bind(
            (base_ptr!((this.as_ptr() as *mut std___pointer_block_P_), __base)
                as *mut std___control_block),
        ))
    }
}
impl Upcast<std___control_block> for std___pointer_block_P_ {
    unsafe fn upcast(__p: *mut std___pointer_block_P_) -> *mut std___control_block {
        (base_ptr!(__p, __base) as *mut std___control_block)
    }
}
impl Downcast<std___pointer_block_P_> for std___control_block {
    unsafe fn downcast(__p: *mut std___control_block) -> *mut std___pointer_block_P_ {
        (derived_ptr!(__p, std___pointer_block_P_, __base) as *mut std___pointer_block_P_)
    }
}
impl Polymorphic for std___pointer_block_P_ {
    unsafe fn dynamic_cast<__D: 'static>(__p: *mut std___pointer_block_P_) -> *mut __D {
        if __p.is_null() {
            return ::std::ptr::null_mut();
        }
        let __p = (base_ptr!(__p, __base) as *mut std___control_block);
        let __f = (*__p).__vptr.get().__cast;
        __f(__p, ::std::any::TypeId::of::<__D>()) as *mut __D
    }
}
impl std___pointer_block_P_ {
    unsafe fn delete_virtual(__p: *mut std___pointer_block_P_) {
        let __p = (base_ptr!(__p, __base) as *mut std___control_block);
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl std___pointer_block_P_ {
    pub unsafe fn constructor_1(this: *mut Self, mut p: *mut P) {
        std___control_block::constructor_1(&raw mut (*this).__base);
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&std___pointer_block_P_::__VTABLE_0));
        (&raw mut (*this).pointer_).write(p);
    }
    pub unsafe fn dispose(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut std___pointer_block_P_);
        {
            let __p = (*this).pointer_;
            if !__p.is_null() {
                let __p = (base_ptr!(__p, __base) as *mut Obs);
                let __f = (*__p).__vptr.get().__delete;
                __f(__p);
            }
        };
    }
    pub unsafe fn constructor_3(this: *mut Self, _a0: LvalueRef<Const<std___pointer_block_P_>>) {
        let _a0 = (_a0.as_ptr() as *const std___pointer_block_P_);
        std___control_block::constructor_3(
            &raw mut (*this).__base,
            LvalueRef::bind(&(*_a0).__base),
        );
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&std___pointer_block_P_::__VTABLE_0));
        (&raw mut (*this).pointer_).write((*_a0).pointer_);
    }
    pub unsafe fn constructor_4(this: *mut Self, _a0: RvalueRef<std___pointer_block_P_>) {
        let _a0 = (_a0.as_ptr() as *mut std___pointer_block_P_);
        std___control_block::constructor_3(
            &raw mut (*this).__base,
            LvalueRef::bind(&mut (*_a0).__base),
        );
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&std___pointer_block_P_::__VTABLE_0));
        (&raw mut (*this).pointer_).write((*_a0).pointer_);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[virtual_delete]
#[memberwise(copy_assign, move_assign)]
pub struct std___pointer_block_std_basic_string_char__ {
    pub __base: std___control_block,
    pointer_: *mut Vec<libc::c_char>,
}
impl std___pointer_block_std_basic_string_char__ {
    const __VTABLE_0: std___control_block_VTable = std___control_block_VTable {
        __type: TypeInfo::of::<std___pointer_block_std_basic_string_char__>(
            c"St15__pointer_blockINSt7__cxx1112basic_stringIcSt11char_traitsIcESaIcEEEE",
        ),
        __cast: |__this, __type| unsafe {
            let __p = (derived_ptr!(__this, std___pointer_block_std_basic_string_char__, __base)
                as *mut std___pointer_block_std_basic_string_char__);
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<std___pointer_block_std_basic_string_char__>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<std___control_block>() {
                return (base_ptr!(__p, __base) as *mut std___control_block).cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |__this| unsafe {
            let __p = (derived_ptr!(__this, std___pointer_block_std_basic_string_char__, __base)
                as *mut std___pointer_block_std_basic_string_char__);
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
            ::std::mem::drop(Box::from_raw(__p));
        },
        dispose: |__this| unsafe {
            std___pointer_block_std_basic_string_char__::dispose(LvalueRef::bind(
                (derived_ptr!(
                    (__this.as_ptr() as *mut std___control_block),
                    std___pointer_block_std_basic_string_char__,
                    __base
                ) as *mut std___pointer_block_std_basic_string_char__),
            ))
        },
        deleter: |__this, __a0| unsafe {
            std___control_block::deleter(
                LvalueRef::bind((__this.as_ptr() as *mut std___control_block)),
                __a0,
            )
        },
    };
    pub unsafe fn dispose_virtual(this: LvalueRef<std___pointer_block_std_basic_string_char__>) {
        std___control_block::dispose_virtual(LvalueRef::bind(
            (base_ptr!(
                (this.as_ptr() as *mut std___pointer_block_std_basic_string_char__),
                __base
            ) as *mut std___control_block),
        ))
    }
}
impl Upcast<std___control_block> for std___pointer_block_std_basic_string_char__ {
    unsafe fn upcast(
        __p: *mut std___pointer_block_std_basic_string_char__,
    ) -> *mut std___control_block {
        (base_ptr!(__p, __base) as *mut std___control_block)
    }
}
impl Downcast<std___pointer_block_std_basic_string_char__> for std___control_block {
    unsafe fn downcast(
        __p: *mut std___control_block,
    ) -> *mut std___pointer_block_std_basic_string_char__ {
        (derived_ptr!(__p, std___pointer_block_std_basic_string_char__, __base)
            as *mut std___pointer_block_std_basic_string_char__)
    }
}
impl Polymorphic for std___pointer_block_std_basic_string_char__ {
    unsafe fn dynamic_cast<__D: 'static>(
        __p: *mut std___pointer_block_std_basic_string_char__,
    ) -> *mut __D {
        if __p.is_null() {
            return ::std::ptr::null_mut();
        }
        let __p = (base_ptr!(__p, __base) as *mut std___control_block);
        let __f = (*__p).__vptr.get().__cast;
        __f(__p, ::std::any::TypeId::of::<__D>()) as *mut __D
    }
}
impl std___pointer_block_std_basic_string_char__ {
    unsafe fn delete_virtual(__p: *mut std___pointer_block_std_basic_string_char__) {
        let __p = (base_ptr!(__p, __base) as *mut std___control_block);
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl std___pointer_block_std_basic_string_char__ {
    pub unsafe fn constructor_1(this: *mut Self, mut p: *mut Vec<libc::c_char>) {
        std___control_block::constructor_1(&raw mut (*this).__base);
        (&raw mut (*this).__base.__vptr).write(VPtr::new(
            &std___pointer_block_std_basic_string_char__::__VTABLE_0,
        ));
        (&raw mut (*this).pointer_).write(p);
    }
    pub unsafe fn dispose(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut std___pointer_block_std_basic_string_char__);
        {
            let __p = (*this).pointer_;
            if !__p.is_null() {
                Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
                ::std::mem::drop(Box::from_raw(__p))
            }
        };
    }
    pub unsafe fn constructor_3(
        this: *mut Self,
        _a0: LvalueRef<Const<std___pointer_block_std_basic_string_char__>>,
    ) {
        let _a0 = (_a0.as_ptr() as *const std___pointer_block_std_basic_string_char__);
        std___control_block::constructor_3(
            &raw mut (*this).__base,
            LvalueRef::bind(&(*_a0).__base),
        );
        (&raw mut (*this).__base.__vptr).write(VPtr::new(
            &std___pointer_block_std_basic_string_char__::__VTABLE_0,
        ));
        (&raw mut (*this).pointer_).write((*_a0).pointer_);
    }
    pub unsafe fn constructor_4(
        this: *mut Self,
        _a0: RvalueRef<std___pointer_block_std_basic_string_char__>,
    ) {
        let _a0 = (_a0.as_ptr() as *mut std___pointer_block_std_basic_string_char__);
        std___control_block::constructor_3(
            &raw mut (*this).__base,
            LvalueRef::bind(&mut (*_a0).__base),
        );
        (&raw mut (*this).__base.__vptr).write(VPtr::new(
            &std___pointer_block_std_basic_string_char__::__VTABLE_0,
        ));
        (&raw mut (*this).pointer_).write((*_a0).pointer_);
    }
}
impl std_shared_ptr_Obs_ {}
impl std_shared_ptr_std_basic_string_char__ {}
impl std_shared_ptr_P_ {}
impl std_weak_ptr_Obs_ {}
pub unsafe fn make_shared_2(__return: *mut std_shared_ptr_P_, args: *const [libc::c_char; 2]) {
    let mut p: *mut P = {
        let __p: *mut P = Box::leak(Box::new(<P>::zero_init()));
        {
            temporary!(__tmp_4: Vec<libc::c_char> = ZeroInitialization::zero_init());
            P::constructor_1(
                __p,
                ParameterObject::bind(temporary!(
                    __tmp_4 = {
                        let mut __tmp_5 = { (*args).as_ptr() };
                        std::slice::from_raw_parts(
                            (__tmp_5),
                            (0..).take_while(|&i| *(__tmp_5).add(i) != 0).count() + 1,
                        )
                        .to_vec()
                    }
                )),
            )
        };
        __p
    };
    std_shared_ptr_P_::constructor_3_1(__return, p);
    return;
}
pub unsafe fn make_shared_3(
    __return: *mut std_shared_ptr_std_basic_string_char__,
    args: *const [libc::c_char; 3],
) {
    let mut p: *mut Vec<libc::c_char> = (Box::leak(Box::new({
        let mut __tmp_6 = { (*args).as_ptr() };
        std::slice::from_raw_parts(
            (__tmp_6),
            (0..).take_while(|&i| *(__tmp_6).add(i) != 0).count() + 1,
        )
        .to_vec()
    })) as *mut Vec<libc::c_char>);
    std_shared_ptr_std_basic_string_char__::constructor_3_1(__return, p);
    return;
}
#[repr(C)]
#[derive(TypeTraits, CppRecord)]
pub struct W {
    p: std_unique_ptr_W_I__std_default_delete_W_I__,
}
impl W {
    pub unsafe fn constructor_1(this: *mut Self, mut v: i32) {
        std_unique_ptr_W_I__std_default_delete_W_I__::constructor_3_1(
            &raw mut (*this).p,
            (Box::leak(Box::new(W_I { v: v })) as *mut W_I),
        );
    }
    pub unsafe fn constructor_2(this: *mut Self, _a0: RvalueRef<W>) {
        let _a0 = (_a0.as_ptr() as *mut W);
        std_unique_ptr_W_I__std_default_delete_W_I__::constructor_6(
            &raw mut (*this).p,
            RvalueRef::bind(&mut (*_a0).p),
        );
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, TriviallyDefaultConstructible, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
struct W_I {
    pub v: i32,
}
impl Destructible for W_I {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut W_I);
        libc::printf(c"~I%d ".as_ptr() as *const libc::c_char, ((*this).v));
    }
}
impl W {}
impl Destructible for W {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut W);
        Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).p));
    }
}
impl W {}
impl W {
    pub unsafe fn get(this: LvalueRef<Const<Self>>) -> i32 {
        let this = (this.as_ptr() as *const W);
        return if std_unique_ptr_W_I__std_default_delete_W_I__::to_bool(LvalueRef::bind(
            &raw const (*this).p,
        )) {
            (*std_unique_ptr_W_I__std_default_delete_W_I__::operator_arrow(LvalueRef::bind(
                &raw const (*this).p,
            )))
            .v
        } else {
            -1_i32
        };
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(move_assign)]
pub struct T {
    pub k: i32,
    pub l: std_unique_ptr_T__std_default_delete_T__,
    pub r: std_unique_ptr_T__std_default_delete_T__,
}
impl T {
    pub unsafe fn constructor_1(this: *mut Self, mut k: i32) {
        (&raw mut (*this).k).write(k);
        std_unique_ptr_T__std_default_delete_T__::constructor_1_1(&raw mut (*this).l);
        std_unique_ptr_T__std_default_delete_T__::constructor_1_1(&raw mut (*this).r);
    }
    pub unsafe fn constructor_4(this: *mut Self, _a0: RvalueRef<T>) {
        let _a0 = (_a0.as_ptr() as *mut T);
        (&raw mut (*this).k).write((*_a0).k);
        std_unique_ptr_T__std_default_delete_T__::constructor_6(
            &raw mut (*this).l,
            RvalueRef::bind(&mut (*_a0).l),
        );
        std_unique_ptr_T__std_default_delete_T__::constructor_6(
            &raw mut (*this).r,
            RvalueRef::bind(&mut (*_a0).r),
        );
    }
}
pub unsafe fn ins_4(t: LvalueRef<std_unique_ptr_T__std_default_delete_T__>, mut k: i32) {
    let t = (t.as_ptr() as *mut std_unique_ptr_T__std_default_delete_T__);
    if !(std_unique_ptr_T__std_default_delete_T__::to_bool(LvalueRef::bind(&raw const (*t)))) {
        {
            temporary!(__tmp_7: std_unique_ptr_T__std_default_delete_T__ = ZeroInitialization::zero_init());
            ({
                temporary!(
                    __tmp_7,
                    make_unique_0(&raw mut __tmp_7, LvalueRef::bind(&mut k),)
                );
                assign!((*t) = RvalueRef(__tmp_7))
            })
        };
    } else if ((k)
        < ((*std_unique_ptr_T__std_default_delete_T__::operator_arrow(LvalueRef::bind(
            &raw const (*t),
        )))
        .k))
    {
        ins_4(
            LvalueRef::bind(
                &mut (*std_unique_ptr_T__std_default_delete_T__::operator_arrow(LvalueRef::bind(
                    &raw const (*t),
                )))
                .l,
            ),
            k,
        );
    } else {
        ins_4(
            LvalueRef::bind(
                &mut (*std_unique_ptr_T__std_default_delete_T__::operator_arrow(LvalueRef::bind(
                    &raw const (*t),
                )))
                .r,
            ),
            k,
        );
    }
}
pub unsafe fn sum_5(mut t: *const T) -> i32 {
    return if !(t).is_null() {
        ((((*t).k)
            + (sum_5(
                (std_unique_ptr_T__std_default_delete_T__::get(LvalueRef::bind(&raw const (*t).l)))
                    .cast_const(),
            )))
            + (sum_5(
                (std_unique_ptr_T__std_default_delete_T__::get(LvalueRef::bind(&raw const (*t).r)))
                    .cast_const(),
            )))
    } else {
        0
    };
}
pub unsafe fn walk_6(t: LvalueRef<Const<std_unique_ptr_T__std_default_delete_T__>>) {
    let t = (t.as_ptr() as *const std_unique_ptr_T__std_default_delete_T__);
    if std_unique_ptr_T__std_default_delete_T__::to_bool(LvalueRef::bind(&raw const (*t))) {
        walk_6(LvalueRef::bind(
            &(*std_unique_ptr_T__std_default_delete_T__::operator_arrow(LvalueRef::bind(
                &raw const (*t),
            )))
            .l,
        ));
        libc::printf(
            c"%d ".as_ptr() as *const libc::c_char,
            ((*std_unique_ptr_T__std_default_delete_T__::operator_arrow(LvalueRef::bind(
                &raw const (*t),
            )))
            .k),
        );
        walk_6(LvalueRef::bind(
            &(*std_unique_ptr_T__std_default_delete_T__::operator_arrow(LvalueRef::bind(
                &raw const (*t),
            )))
            .r,
        ));
    }
}
#[repr(C)]
#[derive(TypeTraits, CppRecord, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
pub struct Obs {
    pub __vptr: VPtr<Obs_VTable>,
}
pub struct Obs_VTable {
    pub __type: TypeInfo,
    pub __cast: unsafe fn(*mut Obs, ::std::any::TypeId) -> *mut (),
    pub __delete: unsafe fn(*mut Obs),
    pub on: unsafe fn(LvalueRef<Obs>, i32),
}
impl Obs {
    const __VTABLE_0: Obs_VTable = Obs_VTable {
        __type: TypeInfo::of::<Obs>(c"3Obs"),
        __cast: |__this, __type| unsafe {
            let __p = __this;
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<Obs>() {
                return __p.cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |_| pure_virtual_call(),
        on: |__this, __a0| pure_virtual_call(),
    };
    pub unsafe fn on_virtual(this: LvalueRef<Obs>, __a0: i32) {
        let __f = (*(this.as_ptr() as *mut Obs)).__vptr.get().on;
        __f(this, __a0)
    }
}
impl Polymorphic for Obs {
    unsafe fn dynamic_cast<__D: 'static>(__p: *mut Obs) -> *mut __D {
        if __p.is_null() {
            return ::std::ptr::null_mut();
        }
        let __p = (__p as *mut Obs);
        let __f = (*__p).__vptr.get().__cast;
        __f(__p, ::std::any::TypeId::of::<__D>()) as *mut __D
    }
}
impl Obs {
    unsafe fn delete_virtual(__p: *mut Obs) {
        let __p = (__p as *mut Obs);
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl Obs {
    pub unsafe fn constructor_2(this: *mut Self, _a0: LvalueRef<Const<Obs>>) {
        let _a0 = (_a0.as_ptr() as *const Obs);
        (&raw mut (*this).__vptr).write(VPtr::new(&Obs::__VTABLE_0));
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).__vptr).write(VPtr::new(&Obs::__VTABLE_0));
    }
}
impl Destructible for Obs {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut Obs);
        (&raw mut (*this).__vptr).write(VPtr::new(&Obs::__VTABLE_0));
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
#[memberwise(copy_assign, move_assign)]
pub struct Sub {
    pub o: CxxVector<std_weak_ptr_Obs_>,
}
impl Sub {
    pub unsafe fn fire(this: LvalueRef<Self>, mut x: i32) {
        let this = (this.as_ptr() as *mut Sub);
        {
            let mut __begin1: RandomAccessIterator<std_weak_ptr_Obs_> = ((*this).o).begin();
            let mut __end1: RandomAccessIterator<std_weak_ptr_Obs_> = ((*this).o).end();
            'loop_: for _ in Iterator::new(
                (&mut __begin1).bind_lvalue(),
                (&mut __end1).bind_lvalue_const(),
            ) {
                let w: *mut std_weak_ptr_Obs_ = &mut (*((Indirection::indirection(
                    (&mut __begin1).bind_lvalue_const(),
                ))
                .as_ptr()
                    as *mut std_weak_ptr_Obs_));
                {
                    object!(s, (std_shared_ptr_Obs_), |s| std_weak_ptr_Obs_::lock(
                        LvalueRef::bind(&raw const (*w)),
                        s,
                    ));
                    if std_shared_ptr_Obs_::to_bool(LvalueRef::bind(&raw const s)) {
                        Obs::on_virtual(
                            LvalueRef::bind(
                                &raw mut (*std_shared_ptr_Obs_::operator_arrow(LvalueRef::bind(
                                    &raw const s,
                                ))),
                            ),
                            x,
                        );
                    } else {
                        libc::printf(c"gone ".as_ptr() as *const libc::c_char);
                    }
                }
            }
        }
    }
    pub unsafe fn constructor_2(this: *mut Self, _a0: LvalueRef<Const<Sub>>) {
        let _a0 = (_a0.as_ptr() as *const Sub);
        Constructor::construct((&raw mut (*this).o), ((&(*_a0).o).bind_lvalue_const(),));
    }
    pub unsafe fn constructor_3(this: *mut Self, _a0: RvalueRef<Sub>) {
        let _a0 = (_a0.as_ptr() as *mut Sub);
        Constructor::construct((&raw mut (*this).o), ((&mut (*_a0).o).bind_rvalue(),));
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        Constructor::construct((&raw mut (*this).o), ());
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
pub struct P {
    pub __base: Obs,
    pub n: Vec<libc::c_char>,
    pub t: i32,
}
impl P {
    const __VTABLE_0: Obs_VTable = Obs_VTable {
        __type: TypeInfo::of::<P>(c"1P"),
        __cast: |__this, __type| unsafe {
            let __p = (derived_ptr!(__this, P, __base) as *mut P);
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<P>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<Obs>() {
                return (base_ptr!(__p, __base) as *mut Obs).cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |__this| unsafe {
            let __p = (derived_ptr!(__this, P, __base) as *mut P);
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
            ::std::mem::drop(Box::from_raw(__p));
        },
        on: |__this, __a0| unsafe {
            P::on(
                LvalueRef::bind((derived_ptr!((__this.as_ptr() as *mut Obs), P, __base) as *mut P)),
                __a0,
            )
        },
    };
    pub unsafe fn on_virtual(this: LvalueRef<P>, __a0: i32) {
        Obs::on_virtual(
            LvalueRef::bind((base_ptr!((this.as_ptr() as *mut P), __base) as *mut Obs)),
            __a0,
        )
    }
}
impl Upcast<Obs> for P {
    unsafe fn upcast(__p: *mut P) -> *mut Obs {
        (base_ptr!(__p, __base) as *mut Obs)
    }
}
impl Downcast<P> for Obs {
    unsafe fn downcast(__p: *mut Obs) -> *mut P {
        (derived_ptr!(__p, P, __base) as *mut P)
    }
}
impl Polymorphic for P {
    unsafe fn dynamic_cast<__D: 'static>(__p: *mut P) -> *mut __D {
        if __p.is_null() {
            return ::std::ptr::null_mut();
        }
        let __p = (base_ptr!(__p, __base) as *mut Obs);
        let __f = (*__p).__vptr.get().__cast;
        __f(__p, ::std::any::TypeId::of::<__D>()) as *mut __D
    }
}
impl P {
    unsafe fn delete_virtual(__p: *mut P) {
        let __p = (base_ptr!(__p, __base) as *mut Obs);
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl P {
    pub unsafe fn constructor_1(this: *mut Self, n: ParameterObject<Vec<libc::c_char>>) {
        let n = (n.as_ptr() as *mut Vec<libc::c_char>);
        Obs::constructor_1(&raw mut (*this).__base);
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&P::__VTABLE_0));
        (&raw mut (*this).n).write((*n).clone());
        (&raw mut (*this).t).write(0);
    }
    pub unsafe fn on(this: LvalueRef<Self>, mut x: i32) {
        let this = (this.as_ptr() as *mut P);
        (*this).t += x;
        libc::printf(
            c"%s%d ".as_ptr() as *const libc::c_char,
            (((*this).n).as_ptr()),
            ((*this).t),
        );
    }
    pub unsafe fn constructor_3(this: *mut Self, _a0: LvalueRef<Const<P>>) {
        let _a0 = (_a0.as_ptr() as *const P);
        Obs::constructor_2(&raw mut (*this).__base, LvalueRef::bind(&(*_a0).__base));
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&P::__VTABLE_0));
        (&raw mut (*this).n).write(((*_a0).n).clone());
        (&raw mut (*this).t).write((*_a0).t);
    }
}
impl Destructible for P {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut P);
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&P::__VTABLE_0));
        libc::printf(
            c"~P%s ".as_ptr() as *const libc::c_char,
            (((*this).n).as_ptr()),
        );
        Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).n));
        Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
    }
    unsafe fn delete_object(this: *mut Self) {
        Self::delete_virtual(this)
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(move_assign)]
pub struct L {
    pub v: i32,
    pub next: std_unique_ptr_L__std_default_delete_L__,
}
impl L {
    pub unsafe fn constructor_3(this: *mut Self, _a0: RvalueRef<L>) {
        let _a0 = (_a0.as_ptr() as *mut L);
        (&raw mut (*this).v).write((*_a0).v);
        std_unique_ptr_L__std_default_delete_L__::constructor_6(
            &raw mut (*this).next,
            RvalueRef::bind(&mut (*_a0).next),
        );
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).v).write(0_i32);
        std_unique_ptr_L__std_default_delete_L__::constructor_1_1(&raw mut (*this).next);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct S {
    pub s: std_shared_ptr_std_basic_string_char__,
    pub n: i32,
}
impl S {
    pub unsafe fn constructor_2(this: *mut Self, _a0: LvalueRef<Const<S>>) {
        let _a0 = (_a0.as_ptr() as *const S);
        std_shared_ptr_std_basic_string_char__::constructor_9(
            &raw mut (*this).s,
            LvalueRef::bind(&(*_a0).s),
        );
        (&raw mut (*this).n).write((*_a0).n);
    }
    pub unsafe fn constructor_3(this: *mut Self, _a0: RvalueRef<S>) {
        let _a0 = (_a0.as_ptr() as *mut S);
        std_shared_ptr_std_basic_string_char__::constructor_11(
            &raw mut (*this).s,
            RvalueRef::bind(&mut (*_a0).s),
        );
        (&raw mut (*this).n).write((*_a0).n);
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
}
impl Default for S {
    fn default() -> Self {
        unsafe {
            S {
                s: <std_shared_ptr_std_basic_string_char__>::default(),
                n: 0_i32,
            }
        }
    }
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    {
        object!(a, W::constructor_1(3));
        object!(b, W::constructor_2(RvalueRef::bind(&mut a)));
        libc::printf(
            c"%d %d ".as_ptr() as *const libc::c_char,
            (W::get(LvalueRef::bind(&raw const a))),
            (W::get(LvalueRef::bind(&raw const b))),
        );
    }
    libc::printf(c"\n".as_ptr() as *const libc::c_char);
    {
        object!(
            t,
            std_unique_ptr_T__std_default_delete_T__::constructor_1_1()
        );
        {
            temporary!(__tmp_9: [ i32 ; 5] = ZeroInitialization::zero_init());
            temporary!(__tmp_8: CxxInitializerList<i32> = ZeroInitialization::zero_init());
            let __range1: *mut CxxInitializerList<i32> = temporary!(
                __tmp_8 = CxxInitializerList::new(
                    (temporary!(__tmp_9 = [5, 2, 8, 1, 9,]) as *const i32),
                    5
                )
            );
            let mut __begin1: *const i32 = (*__range1).begin();
            let mut __end1: *const i32 = (*__range1).end();
            'loop_: for _ in Iterator::new(
                (&mut __begin1).bind_lvalue(),
                (&mut __end1).bind_lvalue_const(),
            ) {
                let mut k: i32 = (*__begin1);
                ins_4(LvalueRef::bind(&mut t), k);
            }
        }
        walk_6(LvalueRef::bind(&t));
        libc::printf(
            c"%d ".as_ptr() as *const libc::c_char,
            (sum_5(
                (std_unique_ptr_T__std_default_delete_T__::get(LvalueRef::bind(&raw const t)))
                    .cast_const(),
            )),
        );
        object!(
            x,
            std_unique_ptr_T__std_default_delete_T__::constructor_6(RvalueRef::bind(
                &mut (*std_unique_ptr_T__std_default_delete_T__::operator_arrow(LvalueRef::bind(
                    &raw const t
                ),))
                .l
            ))
        );
        libc::printf(
            c"%d".as_ptr() as *const libc::c_char,
            (sum_5(
                (std_unique_ptr_T__std_default_delete_T__::get(LvalueRef::bind(&raw const t)))
                    .cast_const(),
            )),
        );
    }
    libc::printf(c"\n".as_ptr() as *const libc::c_char);
    {
        object!(s, Sub::constructor_1());
        object!(a, (std_shared_ptr_P_), |a| make_shared_2(
            a,
            &std::mem::transmute(*b"a\0"),
        ));
        {
            temporary!(__tmp_10: std_weak_ptr_Obs_ = ZeroInitialization::zero_init());
            CxxVector::push_back(
                (&mut s.o).bind_lvalue(),
                (temporary!(
                    __tmp_10,
                    std_weak_ptr_Obs_::constructor_4_1(&raw mut __tmp_10, LvalueRef::bind(&a))
                ))
                .bind_rvalue(),
            )
        };
        {
            object!(b, (std_shared_ptr_P_), |b| make_shared_2(
                b,
                &std::mem::transmute(*b"b\0"),
            ));
            {
                temporary!(__tmp_11: std_weak_ptr_Obs_ = ZeroInitialization::zero_init());
                CxxVector::push_back(
                    (&mut s.o).bind_lvalue(),
                    (temporary!(
                        __tmp_11,
                        std_weak_ptr_Obs_::constructor_4_1(&raw mut __tmp_11, LvalueRef::bind(&b))
                    ))
                    .bind_rvalue(),
                )
            };
            Sub::fire(LvalueRef::bind(&raw mut s), 1);
        }
        Sub::fire(LvalueRef::bind(&raw mut s), 2);
    }
    libc::printf(c"\n".as_ptr() as *const libc::c_char);
    {
        object!(
            h,
            std_unique_ptr_L__std_default_delete_L__::constructor_1_1()
        );
        {
            let mut i: i32 = 0;
            'loop_: while ((i) < (3)) {
                'for_body: {
                    object!(n, (std_unique_ptr_L__std_default_delete_L__), |n| {
                        make_unique_1(n)
                    });
                    (*std_unique_ptr_L__std_default_delete_L__::operator_arrow(LvalueRef::bind(
                        &raw const n,
                    )))
                    .v = i;
                    assign!(
                        (*std_unique_ptr_L__std_default_delete_L__::operator_arrow(
                            LvalueRef::bind(&raw const n),
                        ))
                        .next = RvalueRef(h)
                    );
                    assign!(h = RvalueRef(n));
                }
                i.postfix_inc();
            }
        }
        {
            let mut p: *mut L =
                std_unique_ptr_L__std_default_delete_L__::get(LvalueRef::bind(&raw const h));
            'loop_: while !(p).is_null() {
                'for_body: {
                    libc::printf(c"%d ".as_ptr() as *const libc::c_char, ((*p).v));
                }
                p = std_unique_ptr_L__std_default_delete_L__::get(LvalueRef::bind(
                    &raw const (*p).next,
                ));
            }
        }
        ({
            let _other: *mut std_unique_ptr_L__std_default_delete_L__ =
                &mut (*std_unique_ptr_L__std_default_delete_L__::operator_arrow(LvalueRef::bind(
                    &raw const h,
                )))
                .next;
            assign!(h = RvalueRef(*_other))
        });
        libc::printf(
            c"%d".as_ptr() as *const libc::c_char,
            ((*std_unique_ptr_L__std_default_delete_L__::operator_arrow(LvalueRef::bind(
                &raw const h,
            )))
            .v),
        );
    }
    libc::printf(c"\n".as_ptr() as *const libc::c_char);
    {
        object!(a, (S), |a| {
            make_shared_3(&raw mut (*a).s, &std::mem::transmute(*b"hi\0"));
            (&raw mut (*a).n).write(1);
        });
        object!(b, S::constructor_2(LvalueRef::bind(&a)));
        {
            let mut __tmp_12 = {
                std_shared_ptr_std_basic_string_char__::operator_arrow(LvalueRef::bind(
                    &raw const b.s,
                ))
            };
            let __s = ::std::slice::from_raw_parts((c"!".as_ptr()), libc::strlen((c"!".as_ptr())))
                .to_vec();
            (*__tmp_12).append_chars(&__s);
        };
        libc::printf(
            c"%s %ld ".as_ptr() as *const libc::c_char,
            ((*(std_shared_ptr_std_basic_string_char__::operator_arrow(LvalueRef::bind(
                &raw const a.s,
            )))
            .cast_const())
            .as_ptr()),
            (std_shared_ptr_std_basic_string_char__::use_count(LvalueRef::bind(&raw const a.s))),
        );
        {
            temporary!(__tmp_13: S = ZeroInitialization::zero_init());
            ({
                temporary!(__tmp_13, {
                    std_shared_ptr_std_basic_string_char__::constructor_2(
                        &raw mut (*&raw mut __tmp_13).s,
                        std::ptr::null_mut(),
                    );
                    (&raw mut (*&raw mut __tmp_13).n).write(2);
                });
                assign!(b = RvalueRef(__tmp_13))
            })
        };
        libc::printf(
            c"%ld".as_ptr() as *const libc::c_char,
            (std_shared_ptr_std_basic_string_char__::use_count(LvalueRef::bind(&raw const a.s))),
        );
    }
    libc::printf(c"\n".as_ptr() as *const libc::c_char);
    {
        let mut m: Map<Vec<libc::c_char>, (Vec<libc::c_char>, std_shared_ptr_P_)> = Map::new();
        let _dtor_m = DestroyGuard::new(&raw mut m);
        {
            temporary!(__tmp_14: std_shared_ptr_P_ = ZeroInitialization::zero_init());
            temporary!(__tmp_15: Vec<libc::c_char> = ZeroInitialization::zero_init());
            ({
                temporary!(
                    __tmp_14,
                    make_shared_2(&raw mut __tmp_14, &std::mem::transmute(*b"x\0"),)
                );
                assign!(
                    (*(m).subscript_move(
                        (temporary!(
                            __tmp_15 = std::slice::from_raw_parts(
                                (c"x".as_ptr()),
                                (0..).take_while(|&i| *(c"x".as_ptr()).add(i) != 0).count() + 1
                            )
                            .to_vec()
                        )),
                        || <std_shared_ptr_P_>::default_constructed()
                    )) = RvalueRef(__tmp_14)
                )
            })
        };
        {
            temporary!(__tmp_16: Vec<libc::c_char> = ZeroInitialization::zero_init());
            P::on_virtual(
                LvalueRef::bind(
                    &raw mut (*std_shared_ptr_P_::operator_arrow(LvalueRef::bind(
                        &raw const (*(m).subscript_move(
                            (temporary!(
                                __tmp_16 = std::slice::from_raw_parts(
                                    (c"x".as_ptr()),
                                    (0..).take_while(|&i| *(c"x".as_ptr()).add(i) != 0).count() + 1
                                )
                                .to_vec()
                            )),
                            || <std_shared_ptr_P_>::default_constructed(),
                        )),
                    ))),
                ),
                4,
            )
        };
        {
            temporary!(__tmp_17: std_shared_ptr_P_ = ZeroInitialization::zero_init());
            temporary!(__tmp_18: Vec<libc::c_char> = ZeroInitialization::zero_init());
            ({
                temporary!(
                    __tmp_17,
                    std_shared_ptr_P_::constructor_2(&raw mut __tmp_17, std::ptr::null_mut())
                );
                assign!(
                    (*(m).subscript_move(
                        (temporary!(
                            __tmp_18 = std::slice::from_raw_parts(
                                (c"x".as_ptr()),
                                (0..).take_while(|&i| *(c"x".as_ptr()).add(i) != 0).count() + 1
                            )
                            .to_vec()
                        )),
                        || <std_shared_ptr_P_>::default_constructed()
                    )) = RvalueRef(__tmp_17)
                )
            })
        };
        libc::printf(c"%zu".as_ptr() as *const libc::c_char, ((m).len()));
    }
    libc::printf(c"\n".as_ptr() as *const libc::c_char);
    0
}
impl Constructor<()> for std_shared_ptr_P_ {
    unsafe fn construct(__return: *mut Self, __args: ()) {
        let () = __args;
        __return.write(<Self>::default());
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)> for std_weak_ptr_Obs_ {
    unsafe fn construct(__return: *mut Self, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *const Self);
        std_weak_ptr_Obs_::constructor_2(__return, LvalueRef::bind(args));
    }
}
impl Constructor<(RvalueRef<Self>,)> for std_weak_ptr_Obs_ {
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *mut Self);
        std_weak_ptr_Obs_::constructor_5(__return, RvalueRef::bind(args));
    }
}
impl CopyAssignable for std_shared_ptr_Obs_ {
    unsafe fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        unreachable!("std_shared_ptr_Obs_::copy_assign is never defined")
    }
}
impl MoveAssignable for std_shared_ptr_Obs_ {
    unsafe fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!("std_shared_ptr_Obs_::move_assign is never defined")
    }
}
impl CopyAssignable for std_shared_ptr_P_ {
    unsafe fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        unreachable!("std_shared_ptr_P_::copy_assign is never defined")
    }
}
impl MoveAssignable for std_unique_ptr_W_I__std_default_delete_W_I__ {
    unsafe fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!("std_unique_ptr_W_I__std_default_delete_W_I__::move_assign is never defined")
    }
}
impl MoveAssignable for std_weak_ptr_Obs_ {
    unsafe fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!("std_weak_ptr_Obs_::move_assign is never defined")
    }
}
pub unsafe fn __cpp2rust_init_globals() {}
