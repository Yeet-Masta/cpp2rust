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
    pub __destroy: unsafe fn(*mut std_exception),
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
            ::core::ptr::null_mut()
        },
        __delete: |__this| unsafe {
            let __p = __this;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
            ::std::mem::drop(Box::from_raw(__p));
        },
        __destroy: |__this| unsafe {
            let __p = __this;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        what: |__this| unsafe {
            std_exception::what(LvalueRef::bind(__this.as_ptr() as *const std_exception))
        },
    };
    pub unsafe fn what_virtual(this: LvalueRef<Const<std_exception>>) -> *const libc::c_char {
        let __f = (*(this.as_ptr() as *const std_exception)).__vptr.get().what;
        __f(this)
    }
}
impl std_exception {
    unsafe fn delete_virtual(__p: *mut std_exception) {
        let __p = __p as *mut std_exception;
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl std_exception {
    unsafe fn destroy_virtual(this: LvalueRef<std_exception>) {
        let __p = this.as_ptr() as *mut std_exception;
        let __p = __p as *mut std_exception;
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl std_exception {
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).__vptr).write(VPtr::new(&std_exception::__VTABLE_0));
    }
    pub unsafe fn constructor_2(this: *mut Self, _a0: LvalueRef<Const<std_exception>>) {
        let _a0 = _a0.as_ptr() as *const std_exception;
        (&raw mut (*this).__vptr).write(VPtr::new(&std_exception::__VTABLE_0));
    }
    pub unsafe fn what(this: LvalueRef<Const<Self>>) -> *const libc::c_char {
        let this = this.as_ptr() as *const std_exception;
        return c"std::exception".as_ptr();
    }
}
impl Destructible for std_exception {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std_exception;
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
#[derive(CppRecord, Destructible, Memberwise)]
#[virtual_delete]
#[memberwise(copy_assign, move_assign)]
pub struct std_bad_alloc {
    pub __base: std_exception,
}
impl std_bad_alloc {
    const __VTABLE_0: std_exception_VTable = std_exception_VTable {
        __type: TypeInfo::of::<std_bad_alloc>(c"St9bad_alloc"),
        __cast: |__this, __type| unsafe {
            let __p = derived_ptr!(__this, std_bad_alloc, __base) as *mut std_bad_alloc;
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<std_bad_alloc>() {
                return __p.cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |__this| unsafe {
            let __p = derived_ptr!(__this, std_bad_alloc, __base) as *mut std_bad_alloc;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
            ::std::mem::drop(Box::from_raw(__p));
        },
        __destroy: |__this| unsafe {
            let __p = derived_ptr!(__this, std_bad_alloc, __base) as *mut std_bad_alloc;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        what: |__this| unsafe {
            std_bad_alloc::what(LvalueRef::bind(derived_ptr!(
                __this.as_ptr() as *const std_exception,
                std_bad_alloc,
                __base
            ) as *const std_bad_alloc))
        },
    };
    pub unsafe fn what_virtual(this: LvalueRef<Const<std_bad_alloc>>) -> *const libc::c_char {
        std_exception::what_virtual(LvalueRef::bind(base_ptr!(
            this.as_ptr() as *const std_bad_alloc,
            __base
        ) as *const std_exception))
    }
}
impl std_bad_alloc {
    unsafe fn delete_virtual(__p: *mut std_bad_alloc) {
        let __p = base_ptr!(__p, __base) as *mut std_exception;
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl std_bad_alloc {
    unsafe fn destroy_virtual(this: LvalueRef<std_bad_alloc>) {
        let __p = this.as_ptr() as *mut std_bad_alloc;
        let __p = base_ptr!(__p, __base) as *mut std_exception;
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl std_bad_alloc {
    pub unsafe fn what(this: LvalueRef<Const<Self>>) -> *const libc::c_char {
        let this = this.as_ptr() as *const std_bad_alloc;
        return c"std::bad_alloc".as_ptr();
    }
    pub unsafe fn constructor_2(this: *mut Self, _a0: LvalueRef<Const<std_bad_alloc>>) {
        let _a0 = _a0.as_ptr() as *const std_bad_alloc;
        std_exception::constructor_2(&raw mut (*this).__base, LvalueRef::bind(&(*_a0).__base));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&std_bad_alloc::__VTABLE_0));
    }
    pub unsafe fn constructor_3(this: *mut Self, _a0: RvalueRef<std_bad_alloc>) {
        let _a0 = _a0.as_ptr() as *mut std_bad_alloc;
        std_exception::constructor_2(&raw mut (*this).__base, LvalueRef::bind(&mut (*_a0).__base));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&std_bad_alloc::__VTABLE_0));
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        std_exception::constructor_1(&raw mut (*this).__base);
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&std_bad_alloc::__VTABLE_0));
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[virtual_delete]
#[memberwise(copy_assign, move_assign)]
pub struct std_bad_array_new_length {
    pub __base: std_bad_alloc,
}
impl std_bad_array_new_length {
    const __VTABLE_0: std_exception_VTable = std_exception_VTable {
        __type: TypeInfo::of::<std_bad_array_new_length>(c"St20bad_array_new_length"),
        __cast: |__this, __type| unsafe {
            let __p = derived_ptr!(__this, std_bad_array_new_length, __base.__base)
                as *mut std_bad_array_new_length;
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<std_bad_array_new_length>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<std_bad_alloc>() {
                return (base_ptr!(__p, __base) as *mut std_bad_alloc).cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |__this| unsafe {
            let __p = derived_ptr!(__this, std_bad_array_new_length, __base.__base)
                as *mut std_bad_array_new_length;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
            ::std::mem::drop(Box::from_raw(__p));
        },
        __destroy: |__this| unsafe {
            let __p = derived_ptr!(__this, std_bad_array_new_length, __base.__base)
                as *mut std_bad_array_new_length;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        what: |__this| unsafe {
            std_bad_array_new_length::what(LvalueRef::bind(derived_ptr!(
                __this.as_ptr() as *const std_exception,
                std_bad_array_new_length,
                __base.__base
            )
                as *const std_bad_array_new_length))
        },
    };
    pub unsafe fn what_virtual(
        this: LvalueRef<Const<std_bad_array_new_length>>,
    ) -> *const libc::c_char {
        std_exception::what_virtual(LvalueRef::bind(base_ptr!(
            this.as_ptr() as *const std_bad_array_new_length,
            __base.__base
        ) as *const std_exception))
    }
}
impl std_bad_array_new_length {
    unsafe fn delete_virtual(__p: *mut std_bad_array_new_length) {
        let __p = base_ptr!(__p, __base.__base) as *mut std_exception;
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl std_bad_array_new_length {
    unsafe fn destroy_virtual(this: LvalueRef<std_bad_array_new_length>) {
        let __p = this.as_ptr() as *mut std_bad_array_new_length;
        let __p = base_ptr!(__p, __base.__base) as *mut std_exception;
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl std_bad_array_new_length {
    pub unsafe fn what(this: LvalueRef<Const<Self>>) -> *const libc::c_char {
        let this = this.as_ptr() as *const std_bad_array_new_length;
        return c"std::bad_array_new_length".as_ptr();
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        std_bad_alloc::constructor_1(&raw mut (*this).__base);
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
        (&raw mut (*this).__base.__base.__vptr)
            .write(VPtr::new(&std_bad_array_new_length::__VTABLE_0));
    }
    pub unsafe fn constructor_2(this: *mut Self, _a0: LvalueRef<Const<std_bad_array_new_length>>) {
        let _a0 = _a0.as_ptr() as *const std_bad_array_new_length;
        std_bad_alloc::constructor_2(&raw mut (*this).__base, LvalueRef::bind(&(*_a0).__base));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
        (&raw mut (*this).__base.__base.__vptr)
            .write(VPtr::new(&std_bad_array_new_length::__VTABLE_0));
    }
    pub unsafe fn constructor_3(this: *mut Self, _a0: RvalueRef<std_bad_array_new_length>) {
        let _a0 = _a0.as_ptr() as *mut std_bad_array_new_length;
        std_bad_alloc::constructor_3(&raw mut (*this).__base, RvalueRef::bind(&mut (*_a0).__base));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
        (&raw mut (*this).__base.__base.__vptr)
            .write(VPtr::new(&std_bad_array_new_length::__VTABLE_0));
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_in_place_index_t_0_ {
    __empty: EmptyObject,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_in_place_index_t_1_ {
    __empty: EmptyObject,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_in_place_index_t_3_ {
    __empty: EmptyObject,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_in_place_index_t_2_ {
    __empty: EmptyObject,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_in_place_index_t_4_ {
    __empty: EmptyObject,
}
pub static mut in_place_index_0: std::cell::LazyCell<std_in_place_index_t_0_> =
    std::cell::LazyCell::new(|| unsafe { <std_in_place_index_t_0_>::default() });
pub static mut in_place_index_1: std::cell::LazyCell<std_in_place_index_t_1_> =
    std::cell::LazyCell::new(|| unsafe { <std_in_place_index_t_1_>::default() });
pub static mut in_place_index_2: std::cell::LazyCell<std_in_place_index_t_3_> =
    std::cell::LazyCell::new(|| unsafe { <std_in_place_index_t_3_>::default() });
pub static mut in_place_index_3: std::cell::LazyCell<std_in_place_index_t_2_> =
    std::cell::LazyCell::new(|| unsafe { <std_in_place_index_t_2_>::default() });
pub static mut in_place_index_4: std::cell::LazyCell<std_in_place_index_t_4_> =
    std::cell::LazyCell::new(|| unsafe { <std_in_place_index_t_4_>::default() });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_default_delete_int_ {
    __empty: EmptyObject,
}
impl std_default_delete_int_ {
    pub unsafe fn operator_call(this: LvalueRef<Const<Self>>, mut p: *mut i32) {
        let this = this.as_ptr() as *const std_default_delete_int_;
        const _: () = assert!(true, "!is_void<T>::value");;
        const _: () = assert!((::std::mem::size_of::<i32>()) > (0_usize), "sizeof(T) > 0");;
        {
            let __p = p;
            if !__p.is_null() {
                ::std::mem::drop(Box::from_raw(__p))
            }
        };
    }
}
impl std___unique_ptr_data_int_ptr__std_default_delete_int___true_ {
    pub unsafe fn constructor_4_1(
        this: *mut Self,
        mut p: *mut i32,
        _a1: LvalueRef<std___unique_ptr_data_int_ptr__std_default_delete_int___true_>,
        mut _a2: TrueType,
    ) {
        let _a1 =
            _a1.as_ptr() as *mut std___unique_ptr_data_int_ptr__std_default_delete_int___true_;
        (&raw mut (*this).pointer_).write(p);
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
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn constructor_2(this: *mut Self, mut p: *mut i32) {
        (&raw mut (*this).pointer_).write(p);
    }
    pub unsafe fn __destroy(this: LvalueRef<Self>, mut p: *mut i32) {
        let this =
            this.as_ptr() as *mut std___unique_ptr_data_int_ptr__std_default_delete_int___true_;
        let mut deleter: std_default_delete_int_ = <std_default_delete_int_>::default();
        std_default_delete_int_::operator_call(LvalueRef::bind(&raw const deleter), p);
    }
    pub unsafe fn __reset(this: LvalueRef<Self>, mut p: *mut i32) {
        let this =
            this.as_ptr() as *mut std___unique_ptr_data_int_ptr__std_default_delete_int___true_;
        let mut old: *mut i32 = (*this).pointer_;
        (*this).pointer_ = p;
        if !((old).is_null()) {
            std___unique_ptr_data_int_ptr__std_default_delete_int___true_::__destroy(
                LvalueRef::bind(this),
                old,
            );
        }
    }
    pub unsafe fn __assign_8_int_ptr_struct_std_default_delete_int__1(
        this: LvalueRef<Self>,
        mut p: *mut i32,
        _a1: LvalueRef<std___unique_ptr_data_int_ptr__std_default_delete_int___true_>,
    ) {
        let this =
            this.as_ptr() as *mut std___unique_ptr_data_int_ptr__std_default_delete_int___true_;
        let _a1 =
            _a1.as_ptr() as *mut std___unique_ptr_data_int_ptr__std_default_delete_int___true_;
        std___unique_ptr_data_int_ptr__std_default_delete_int___true_::__reset(
            LvalueRef::bind(this),
            p,
        );
    }
}
impl Default for std___unique_ptr_data_int_ptr__std_default_delete_int___true_ {
    fn default() -> Self {
        unsafe {
            std___unique_ptr_data_int_ptr__std_default_delete_int___true_ {
                pointer_: std::ptr::null_mut(),
            }
        }
    }
}
impl std_unique_ptr_int__std_default_delete_int__ {
    pub unsafe fn construct_1(this: *mut Self) {
        (&raw mut (*this).data_)
            .write(<std___unique_ptr_data_int_ptr__std_default_delete_int___true_>::default());
    }
}
impl std_unique_ptr_int__std_default_delete_int__ {
    pub unsafe fn constructor_3_2(this: *mut Self, mut p: *mut i32) {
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
    pub unsafe fn constructor_6(
        this: *mut Self,
        other: RvalueRef<std_unique_ptr_int__std_default_delete_int__>,
    ) {
        let other = other.as_ptr() as *mut std_unique_ptr_int__std_default_delete_int__;
        std___unique_ptr_data_int_ptr__std_default_delete_int___true_::constructor_4_1(
            &raw mut (*this).data_,
            std_unique_ptr_int__std_default_delete_int__::release(LvalueRef::bind(
                &raw mut (*other),
            )),
            LvalueRef::bind(&mut (*other).data_),
            TrueType,
        );
    }
    pub unsafe fn operator_deref(this: LvalueRef<Const<Self>>) -> LvalueRef<i32> {
        let this = this.as_ptr() as *const std_unique_ptr_int__std_default_delete_int__;
        return LvalueRef::bind(&mut (*(*this).data_.pointer_));
    }
    pub unsafe fn to_bool(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.as_ptr() as *const std_unique_ptr_int__std_default_delete_int__;
        return !(((*this).data_.pointer_).is_null());
    }
    pub unsafe fn release(this: LvalueRef<Self>) -> *mut i32 {
        let this = this.as_ptr() as *mut std_unique_ptr_int__std_default_delete_int__;
        let mut p: *mut i32 = (*this).data_.pointer_;
        (*this).data_.pointer_ = std::ptr::null_mut();
        return p;
    }
}
impl Destructible for std_unique_ptr_int__std_default_delete_int__ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.as_ptr() as *mut std_unique_ptr_int__std_default_delete_int__;
        if !(((*this).data_.pointer_).is_null()) {
            {
                let _p: *mut i32 = (*this).data_.pointer_;
                std___unique_ptr_data_int_ptr__std_default_delete_int___true_::__destroy(
                    LvalueRef::bind(&raw mut (*this).data_),
                    _p,
                )
            };
        }
        (*this).data_.pointer_ = std::ptr::null_mut();
    }
}
impl MoveAssignable for std_unique_ptr_int__std_default_delete_int__ {
    unsafe fn move_assign(
        this: LvalueRef<Self>,
        other: RvalueRef<std_unique_ptr_int__std_default_delete_int__>,
    ) -> LvalueRef<std_unique_ptr_int__std_default_delete_int__> {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.as_ptr() as *mut std_unique_ptr_int__std_default_delete_int__;
        let other = other.as_ptr() as *mut std_unique_ptr_int__std_default_delete_int__;
        {
            let __object = &raw mut (*this).data_;
            let _p: *mut i32 = std_unique_ptr_int__std_default_delete_int__::release(
                LvalueRef::bind(&raw mut (*other)),
            );
            let _arg1: *mut std___unique_ptr_data_int_ptr__std_default_delete_int___true_ =
                &mut (*other).data_;
            std___unique_ptr_data_int_ptr__std_default_delete_int___true_::__assign_8_int_ptr_struct_std_default_delete_int__1 ( LvalueRef::bind(__object) , _p , LvalueRef ::bind ( _arg1 ) , )
        };
        return LvalueRef::bind(&mut (*this));
    }
}
pub unsafe fn operator_eq_5(
    p: LvalueRef<Const<std_unique_ptr_int__std_default_delete_int__>>,
    mut _a1: *mut ::libc::c_void,
) -> bool {
    let p = p.as_ptr() as *const std_unique_ptr_int__std_default_delete_int__;
    return !(std_unique_ptr_int__std_default_delete_int__::to_bool(LvalueRef::bind(
        &raw const (*p),
    )));
}
pub unsafe fn make_unique_6(
    __return: *mut std_unique_ptr_int__std_default_delete_int__,
    args: RvalueRef<i32>,
) {
    let args = args.as_ptr() as *mut i32;
    std_unique_ptr_int__std_default_delete_int__::constructor_3_2(
        __return,
        Box::leak(Box::new(*args)) as *mut i32,
    );
    return;
}
pub unsafe fn __invoke_7(f: RvalueRef<FnPtr<Generic>>, args: LvalueRef<Const<i32>>) {
    let f = f.as_ptr() as *mut FnPtr<Generic>;
    let args = args.as_ptr() as *const i32;
    {
        (*f).spec::<fn(LvalueRef<Const<i32>>)>(0)
            .call(LvalueRef::bind(args));
        return;
    }
}
pub unsafe fn __invoke_8(f: RvalueRef<FnPtr<Generic>>, args: LvalueRef<Const<f64>>) {
    let f = f.as_ptr() as *mut FnPtr<Generic>;
    let args = args.as_ptr() as *const f64;
    {
        (*f).spec::<fn(LvalueRef<Const<f64>>)>(1)
            .call(LvalueRef::bind(args));
        return;
    }
}
pub unsafe fn __invoke_9(f: RvalueRef<FnPtr<Generic>>, args: LvalueRef<Const<Vec<libc::c_char>>>) {
    let f = f.as_ptr() as *mut FnPtr<Generic>;
    let args = args.as_ptr() as *const Vec<libc::c_char>;
    {
        (*f).spec::<fn(LvalueRef<Const<Vec<libc::c_char>>>)>(2)
            .call(LvalueRef::bind(args));
        return;
    }
}
pub unsafe fn __invoke_10(f: RvalueRef<FnPtr<Generic>>, args: LvalueRef<Const<B>>) {
    let f = f.as_ptr() as *mut FnPtr<Generic>;
    let args = args.as_ptr() as *const B;
    {
        (*f).spec::<fn(LvalueRef<Const<B>>)>(3)
            .call(LvalueRef::bind(args));
        return;
    }
}
pub unsafe fn __invoke_11(f: RvalueRef<FnPtr<Generic>>, args: LvalueRef<Const<A>>) {
    let f = f.as_ptr() as *mut FnPtr<Generic>;
    let args = args.as_ptr() as *const A;
    {
        (*f).spec::<fn(LvalueRef<Const<A>>)>(4)
            .call(LvalueRef::bind(args));
        return;
    }
}
pub unsafe fn __cpp2rust_construct_12(object: LvalueRef<A>, args: RvalueRef<A>) {
    let object = object.as_ptr() as *mut A;
    let args = args.as_ptr() as *mut A;
    {
        let __p: *mut A = ((object) as *mut ::libc::c_void).cast();
        A::constructor_3(__p, RvalueRef::bind(args));
        __p
    };
}
pub unsafe fn __cpp2rust_construct_13(object: LvalueRef<i32>, args: LvalueRef<Const<i32>>) {
    let object = object.as_ptr() as *mut i32;
    let args = args.as_ptr() as *const i32;
    {
        let __p: *mut i32 = ((object) as *mut ::libc::c_void).cast();
        (__p).write(*args);
        __p
    };
}
pub unsafe fn __cpp2rust_construct_14(object: LvalueRef<A>, args: LvalueRef<Const<A>>) {
    let object = object.as_ptr() as *mut A;
    let args = args.as_ptr() as *const A;
    {
        let __p: *mut A = ((object) as *mut ::libc::c_void).cast();
        (__p).write((*args).clone());
        __p
    };
}
pub unsafe fn __cpp2rust_construct_15(object: LvalueRef<B>, args: LvalueRef<Const<B>>) {
    let object = object.as_ptr() as *mut B;
    let args = args.as_ptr() as *const B;
    {
        let __p: *mut B = ((object) as *mut ::libc::c_void).cast();
        (__p).write((*args).clone());
        __p
    };
}
pub unsafe fn __cpp2rust_construct_16(
    object: LvalueRef<Vec<libc::c_char>>,
    args: LvalueRef<Const<Vec<libc::c_char>>>,
) {
    let object = object.as_ptr() as *mut Vec<libc::c_char>;
    let args = args.as_ptr() as *const Vec<libc::c_char>;
    {
        let __p: *mut Vec<libc::c_char> = ((object) as *mut ::libc::c_void).cast();
        (__p).write((*args).clone());
        __p
    };
}
pub unsafe fn __cpp2rust_construct_17(object: LvalueRef<f64>, args: LvalueRef<Const<f64>>) {
    let object = object.as_ptr() as *mut f64;
    let args = args.as_ptr() as *const f64;
    {
        let __p: *mut f64 = ((object) as *mut ::libc::c_void).cast();
        (__p).write(*args);
        __p
    };
}
pub unsafe fn __cpp2rust_construct_18(object: LvalueRef<B>, args: RvalueRef<B>) {
    let object = object.as_ptr() as *mut B;
    let args = args.as_ptr() as *mut B;
    {
        let __p: *mut B = ((object) as *mut ::libc::c_void).cast();
        B::constructor_3(__p, RvalueRef::bind(args));
        __p
    };
}
pub unsafe fn __cpp2rust_construct_19(
    object: LvalueRef<Vec<libc::c_char>>,
    args: RvalueRef<Vec<libc::c_char>>,
) {
    let object = object.as_ptr() as *mut Vec<libc::c_char>;
    let args = args.as_ptr() as *mut Vec<libc::c_char>;
    {
        let __p: *mut Vec<libc::c_char> = ((object) as *mut ::libc::c_void).cast();
        (__p).write(std::mem::replace(&mut (*args), vec![0]));
        __p
    };
}
pub unsafe fn __cpp2rust_construct_20(object: LvalueRef<f64>, args: RvalueRef<f64>) {
    let object = object.as_ptr() as *mut f64;
    let args = args.as_ptr() as *mut f64;
    {
        let __p: *mut f64 = ((object) as *mut ::libc::c_void).cast();
        (__p).write(*args);
        __p
    };
}
pub unsafe fn __cpp2rust_construct_21(object: LvalueRef<i32>, args: RvalueRef<i32>) {
    let object = object.as_ptr() as *mut i32;
    let args = args.as_ptr() as *mut i32;
    {
        let __p: *mut i32 = ((object) as *mut ::libc::c_void).cast();
        (__p).write(*args);
        __p
    };
}
pub unsafe fn __cpp2rust_construct_22(object: LvalueRef<T>, args: RvalueRef<i32>) {
    let object = object.as_ptr() as *mut T;
    let args = args.as_ptr() as *mut i32;
    {
        let __p: *mut T = ((object) as *mut ::libc::c_void).cast();
        T::constructor_1(__p, *args);
        __p
    };
}
pub unsafe fn __cpp2rust_construct_23(
    object: LvalueRef<std_unique_ptr_int__std_default_delete_int__>,
    args: RvalueRef<std_unique_ptr_int__std_default_delete_int__>,
) {
    let object = object.as_ptr() as *mut std_unique_ptr_int__std_default_delete_int__;
    let args = args.as_ptr() as *mut std_unique_ptr_int__std_default_delete_int__;
    {
        let __p: *mut std_unique_ptr_int__std_default_delete_int__ =
            ((object) as *mut ::libc::c_void).cast();
        std_unique_ptr_int__std_default_delete_int__::constructor_6(__p, RvalueRef::bind(args));
        __p
    };
}
pub unsafe fn __cpp2rust_construct_24(
    object: LvalueRef<std_monostate>,
    args: RvalueRef<std_monostate>,
) {
    let object = object.as_ptr() as *mut std_monostate;
    let args = args.as_ptr() as *mut std_monostate;
    {
        let __p: *mut std_monostate = ((object) as *mut ::libc::c_void).cast();
        (__p).write(*args);
        __p
    };
}
pub unsafe fn __cpp2rust_construct_25(object: LvalueRef<T>, args: RvalueRef<T>) {
    let object = object.as_ptr() as *mut T;
    let args = args.as_ptr() as *mut T;
    {
        let __p: *mut T = ((object) as *mut ::libc::c_void).cast();
        T::constructor_2(__p, LvalueRef::bind(args));
        __p
    };
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[virtual_delete]
#[memberwise(copy_assign, move_assign)]
pub struct std_bad_variant_access {
    pub __base: std_exception,
}
impl std_bad_variant_access {
    const __VTABLE_0: std_exception_VTable = std_exception_VTable {
        __type: TypeInfo::of::<std_bad_variant_access>(c"St18bad_variant_access"),
        __cast: |__this, __type| unsafe {
            let __p =
                derived_ptr!(__this, std_bad_variant_access, __base) as *mut std_bad_variant_access;
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<std_bad_variant_access>() {
                return __p.cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |__this| unsafe {
            let __p =
                derived_ptr!(__this, std_bad_variant_access, __base) as *mut std_bad_variant_access;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
            ::std::mem::drop(Box::from_raw(__p));
        },
        __destroy: |__this| unsafe {
            let __p =
                derived_ptr!(__this, std_bad_variant_access, __base) as *mut std_bad_variant_access;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        what: |__this| unsafe {
            std_bad_variant_access::what(LvalueRef::bind(derived_ptr!(
                __this.as_ptr() as *const std_exception,
                std_bad_variant_access,
                __base
            )
                as *const std_bad_variant_access))
        },
    };
    pub unsafe fn what_virtual(
        this: LvalueRef<Const<std_bad_variant_access>>,
    ) -> *const libc::c_char {
        std_exception::what_virtual(LvalueRef::bind(base_ptr!(
            this.as_ptr() as *const std_bad_variant_access,
            __base
        ) as *const std_exception))
    }
}
impl std_bad_variant_access {
    unsafe fn delete_virtual(__p: *mut std_bad_variant_access) {
        let __p = base_ptr!(__p, __base) as *mut std_exception;
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl std_bad_variant_access {
    unsafe fn destroy_virtual(this: LvalueRef<std_bad_variant_access>) {
        let __p = this.as_ptr() as *mut std_bad_variant_access;
        let __p = base_ptr!(__p, __base) as *mut std_exception;
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl std_bad_variant_access {
    pub unsafe fn what(this: LvalueRef<Const<Self>>) -> *const libc::c_char {
        let this = this.as_ptr() as *const std_bad_variant_access;
        return c"std::get: wrong index for variant".as_ptr();
    }
    pub unsafe fn constructor_2(this: *mut Self, _a0: LvalueRef<Const<std_bad_variant_access>>) {
        let _a0 = _a0.as_ptr() as *const std_bad_variant_access;
        std_exception::constructor_2(&raw mut (*this).__base, LvalueRef::bind(&(*_a0).__base));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&std_bad_variant_access::__VTABLE_0));
    }
    pub unsafe fn constructor_3(this: *mut Self, _a0: RvalueRef<std_bad_variant_access>) {
        let _a0 = _a0.as_ptr() as *mut std_bad_variant_access;
        std_exception::constructor_2(&raw mut (*this).__base, LvalueRef::bind(&mut (*_a0).__base));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&std_bad_variant_access::__VTABLE_0));
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        std_exception::constructor_1(&raw mut (*this).__base);
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&std_bad_variant_access::__VTABLE_0));
    }
}
pub static mut variant_npos_26: std::cell::LazyCell<usize> =
    std::cell::LazyCell::new(|| unsafe { -1_i32 as usize });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_monostate {
    __empty: EmptyObject,
}
impl std_variant_int__A__B__std_basic_string_char___double_ {
    pub unsafe fn construct_1(this: *mut Self) {
        std___cpp2rust_variant_storage_false__int__A__B__std_basic_string_char___double_::constructor_2_1(&raw mut (*this).__base,  *std::cell::LazyCell::force_mut(&mut *&raw mut in_place_index_0)  ) ;
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
    }
}
impl std_variant_int__A__B__std_basic_string_char___double_ {
    pub unsafe fn constructor_4_2(this: *mut Self, value: RvalueRef<A>) {
        let value = value.as_ptr() as *mut A;
        std___cpp2rust_variant_storage_false__int__A__B__std_basic_string_char___double_::constructor_2_2(&raw mut (*this).__base,  *std::cell::LazyCell::force_mut(&mut *&raw mut in_place_index_1)  , RvalueRef::bind(value )) ;
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
    }
}
impl std_variant_int__A__B__std_basic_string_char___double_ {
    pub unsafe fn constructor_4_3(this: *mut Self, value: RvalueRef<B>) {
        let value = value.as_ptr() as *mut B;
        std___cpp2rust_variant_storage_false__int__A__B__std_basic_string_char___double_::constructor_2_3(&raw mut (*this).__base,  *std::cell::LazyCell::force_mut(&mut *&raw mut in_place_index_3)  , RvalueRef::bind(value )) ;
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
    }
}
impl std_variant_int__A__B__std_basic_string_char___double_ {
    pub unsafe fn constructor_4_4(this: *mut Self, value: RvalueRef<f64>) {
        let value = value.as_ptr() as *mut f64;
        std___cpp2rust_variant_storage_false__int__A__B__std_basic_string_char___double_::constructor_2_4(&raw mut (*this).__base,  *std::cell::LazyCell::force_mut(&mut *&raw mut in_place_index_4)  , RvalueRef::bind(value )) ;
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
    }
}
impl std_variant_int__A__B__std_basic_string_char___double_ {
    pub unsafe fn constructor_4_5(this: *mut Self, value: RvalueRef<i32>) {
        let value = value.as_ptr() as *mut i32;
        std___cpp2rust_variant_storage_false__int__A__B__std_basic_string_char___double_::constructor_2_5(&raw mut (*this).__base,  *std::cell::LazyCell::force_mut(&mut *&raw mut in_place_index_0)  , RvalueRef::bind(value )) ;
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
    }
}
impl std_variant_int__A__B__std_basic_string_char___double_ {
    pub unsafe fn constructor_4_6(this: *mut Self, value: RvalueRef<Vec<libc::c_char>>) {
        let value = value.as_ptr() as *mut Vec<libc::c_char>;
        std___cpp2rust_variant_storage_false__int__A__B__std_basic_string_char___double_::constructor_2_6(&raw mut (*this).__base,  *std::cell::LazyCell::force_mut(&mut *&raw mut in_place_index_2)  , RvalueRef::bind(value )) ;
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
    }
}
static mut __trivial_28: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { (true) && ((false) && ((false) && ((false) && (true)))) });
static mut __copies_34: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { (true) && ((true) && ((true) && ((true) && (true)))) });
static mut __moves_40: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { (true) && ((true) && ((true) && ((true) && (true)))) });
static mut __copy_assigns_46: std::cell::LazyCell<bool> = std::cell::LazyCell::new(|| unsafe {
    (true) && ((true) && ((true) && ((true) && ((true) && (true)))))
});
static mut __move_assigns_52: std::cell::LazyCell<bool> = std::cell::LazyCell::new(|| unsafe {
    (true) && ((true) && ((true) && ((true) && ((true) && (true)))))
});
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible)]
pub struct std_variant_int__A__B__std_basic_string_char___double_ {
    pub __base: std___cpp2rust_variant_storage_false__int__A__B__std_basic_string_char___double_,
}
impl std_variant_int__A__B__std_basic_string_char___double_ {
    pub unsafe fn constructor_2(
        this: *mut Self,
        other: LvalueRef<Const<std_variant_int__A__B__std_basic_string_char___double_>>,
    ) {
        let other = other.as_ptr() as *const std_variant_int__A__B__std_basic_string_char___double_;
        std___cpp2rust_variant_storage_false__int__A__B__std_basic_string_char___double_::constructor_1(&raw mut (*this).__base) ;
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
        std_variant_int__A__B__std_basic_string_char___double_::__copy_20_0(
            LvalueRef::bind(this),
            LvalueRef::bind(other),
        );
    }
    pub unsafe fn constructor_3(
        this: *mut Self,
        other: RvalueRef<std_variant_int__A__B__std_basic_string_char___double_>,
    ) {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let other = other.as_ptr() as *mut std_variant_int__A__B__std_basic_string_char___double_;
        std___cpp2rust_variant_storage_false__int__A__B__std_basic_string_char___double_::constructor_1(&raw mut (*this).__base) ;
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
        std_variant_int__A__B__std_basic_string_char___double_::__move_21_0(
            LvalueRef::bind(this),
            LvalueRef::bind(other),
        );
    }
    pub unsafe fn valueless_by_exception(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.as_ptr() as *const std_variant_int__A__B__std_basic_string_char___double_;
        return ((*this).__base.__index as i32) == (((18446744073709551615 as usize) as u8) as i32);
    }
    pub unsafe fn index(this: LvalueRef<Const<Self>>) -> usize {
        let this = this.as_ptr() as *const std_variant_int__A__B__std_basic_string_char___double_;
        return if std_variant_int__A__B__std_basic_string_char___double_::valueless_by_exception(
            LvalueRef::bind(this),
        ) {
            18446744073709551615 as usize
        } else {
            (*this).__base.__index as usize
        };
    }
    pub unsafe fn swap(
        this: LvalueRef<Self>,
        other: LvalueRef<std_variant_int__A__B__std_basic_string_char___double_>,
    ) {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.as_ptr() as *mut std_variant_int__A__B__std_basic_string_char___double_;
        let other = other.as_ptr() as *mut std_variant_int__A__B__std_basic_string_char___double_;
        if ((*this).__base.__index as i32) == ((*other).__base.__index as i32) {
            std_variant_int__A__B__std_basic_string_char___double_::__swap_25_0(
                LvalueRef::bind(this),
                LvalueRef::bind(other),
            );
        } else {
            object!(
                moved,
                std_variant_int__A__B__std_basic_string_char___double_::constructor_3(
                    RvalueRef::bind(other)
                )
            );
            std___cpp2rust_variant_storage_false__int__A__B__std_basic_string_char___double_::__reset ( LvalueRef::bind(&raw mut ( * other ) . __base ) , ) ;
            std_variant_int__A__B__std_basic_string_char___double_::__move_21_0(
                LvalueRef::bind(&raw mut (*other)),
                LvalueRef::bind(&mut (*this)),
            );
            std___cpp2rust_variant_storage_false__int__A__B__std_basic_string_char___double_::__reset ( LvalueRef::bind(&raw mut ( * this ) . __base ) , ) ;
            std_variant_int__A__B__std_basic_string_char___double_::__move_21_0(
                LvalueRef::bind(this),
                LvalueRef::bind(&mut moved),
            );
        }
    }
    pub unsafe fn operator_assign_11_struct_A_0_1_0(
        this: LvalueRef<Self>,
        value: RvalueRef<A>,
    ) -> LvalueRef<std_variant_int__A__B__std_basic_string_char___double_> {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.as_ptr() as *mut std_variant_int__A__B__std_basic_string_char___double_;
        let value = value.as_ptr() as *mut A;
        if ((*this).__base.__index as u64) == (1_u64) {
            assign!(
                (*((__cpp2rust_alternative_58(LvalueRef::bind(&mut (*this).__base.__all),)).as_ptr()
                    as *mut A)) = RvalueRef(*value)
            );
        } else {
            std_variant_int__A__B__std_basic_string_char___double_::emplace_12_1_struct_A_0(
                LvalueRef::bind(this),
                RvalueRef::bind(value),
            );
        }
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn operator_assign_11_struct_B_0_2_0(
        this: LvalueRef<Self>,
        value: RvalueRef<B>,
    ) -> LvalueRef<std_variant_int__A__B__std_basic_string_char___double_> {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.as_ptr() as *mut std_variant_int__A__B__std_basic_string_char___double_;
        let value = value.as_ptr() as *mut B;
        if ((*this).__base.__index as u64) == (2_u64) {
            assign!(
                (*((__cpp2rust_alternative_59(LvalueRef::bind(&mut (*this).__base.__all),)).as_ptr()
                    as *mut B)) = RvalueRef(*value)
            );
        } else {
            std_variant_int__A__B__std_basic_string_char___double_::emplace_12_2_struct_B_0(
                LvalueRef::bind(this),
                RvalueRef::bind(value),
            );
        }
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn operator_assign_11_const_char__ref_arr4arr_0_3_0(
        this: LvalueRef<Self>,
        value: *const [libc::c_char; 4],
    ) -> LvalueRef<std_variant_int__A__B__std_basic_string_char___double_> {
        let this = this.as_ptr() as *mut std_variant_int__A__B__std_basic_string_char___double_;
        if ((*this).__base.__index as u64) == (3_u64) {
            match (
                ((__cpp2rust_alternative_60(LvalueRef::bind(&mut (*this).__base.__all))).as_ptr()
                    as *mut Vec<libc::c_char>) as *mut Vec<libc::c_char>,
                { (*value).as_ptr() },
            ) {
                (__tmp_0, mut __tmp_1) => {
                    let mut __s =
                        ::std::slice::from_raw_parts(__tmp_1, libc::strlen(__tmp_1)).to_vec();
                    __s.push(0);
                    (*__tmp_0) = __s;
                }
            };
        } else {
            {
                temporary!(__tmp_2: Vec<libc::c_char> = ZeroInitialization::zero_init());
                {
                    temporary!(
                        __tmp_2 = {
                            let mut __tmp_3 = { (*value).as_ptr() };
                            std::slice::from_raw_parts(
                                __tmp_3,
                                (0..).take_while(|&i| *(__tmp_3).add(i) != 0).count() + 1,
                            )
                            .to_vec()
                        }
                    );
                    std_variant_int__A__B__std_basic_string_char___double_::emplace_12_3_class_std_basic_string_char__0 ( LvalueRef::bind(this ) , RvalueRef ::bind ( & mut __tmp_2 ) , )
                }
            };
        }
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn operator_assign_11_double_0_4_0(
        this: LvalueRef<Self>,
        value: RvalueRef<f64>,
    ) -> LvalueRef<std_variant_int__A__B__std_basic_string_char___double_> {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.as_ptr() as *mut std_variant_int__A__B__std_basic_string_char___double_;
        let value = value.as_ptr() as *mut f64;
        if ((*this).__base.__index as u64) == (4_u64) {
            (*((__cpp2rust_alternative_61(LvalueRef::bind(&mut (*this).__base.__all))).as_ptr()
                as *mut f64)) = *value;
        } else {
            std_variant_int__A__B__std_basic_string_char___double_::emplace_12_4_double_0(
                LvalueRef::bind(this),
                RvalueRef::bind(value),
            );
        }
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn emplace_12_1_struct_A_0(
        this: LvalueRef<Self>,
        args: RvalueRef<A>,
    ) -> LvalueRef<A> {
        let this = this.as_ptr() as *mut std_variant_int__A__B__std_basic_string_char___double_;
        let args = args.as_ptr() as *mut A;
        {
            std___cpp2rust_variant_storage_false__int__A__B__std_basic_string_char___double_::__reset ( LvalueRef::bind(&raw mut ( * this ) . __base ) , ) ;
            std_variant_int__A__B__std_basic_string_char___double_::__construct_19_1_struct_A(
                LvalueRef::bind(this),
                RvalueRef::bind(args),
            );
        }
        return LvalueRef::bind(
            (__cpp2rust_alternative_58(LvalueRef::bind(&mut (*this).__base.__all))).as_ptr()
                as *mut A,
        );
    }
    pub unsafe fn emplace_12_2_struct_B_0(
        this: LvalueRef<Self>,
        args: RvalueRef<B>,
    ) -> LvalueRef<B> {
        let this = this.as_ptr() as *mut std_variant_int__A__B__std_basic_string_char___double_;
        let args = args.as_ptr() as *mut B;
        {
            std___cpp2rust_variant_storage_false__int__A__B__std_basic_string_char___double_::__reset ( LvalueRef::bind(&raw mut ( * this ) . __base ) , ) ;
            std_variant_int__A__B__std_basic_string_char___double_::__construct_19_2_struct_B(
                LvalueRef::bind(this),
                RvalueRef::bind(args),
            );
        }
        return LvalueRef::bind(
            (__cpp2rust_alternative_59(LvalueRef::bind(&mut (*this).__base.__all))).as_ptr()
                as *mut B,
        );
    }
    pub unsafe fn emplace_12_3_class_std_basic_string_char__0(
        this: LvalueRef<Self>,
        args: RvalueRef<Vec<libc::c_char>>,
    ) -> LvalueRef<Vec<libc::c_char>> {
        let this = this.as_ptr() as *mut std_variant_int__A__B__std_basic_string_char___double_;
        let args = args.as_ptr() as *mut Vec<libc::c_char>;
        {
            std___cpp2rust_variant_storage_false__int__A__B__std_basic_string_char___double_::__reset ( LvalueRef::bind(&raw mut ( * this ) . __base ) , ) ;
            std_variant_int__A__B__std_basic_string_char___double_::__construct_19_3_class_std_basic_string_char_ ( LvalueRef::bind(this ) , RvalueRef ::bind ( args ) , ) ;
        }
        return LvalueRef::bind(
            (__cpp2rust_alternative_60(LvalueRef::bind(&mut (*this).__base.__all))).as_ptr()
                as *mut Vec<libc::c_char>,
        );
    }
    pub unsafe fn emplace_12_0_const_int_ref_0(
        this: LvalueRef<Self>,
        args: LvalueRef<Const<i32>>,
    ) -> LvalueRef<i32> {
        let this = this.as_ptr() as *mut std_variant_int__A__B__std_basic_string_char___double_;
        let args = args.as_ptr() as *const i32;
        {
            std___cpp2rust_variant_storage_false__int__A__B__std_basic_string_char___double_::__reset ( LvalueRef::bind(&raw mut ( * this ) . __base ) , ) ;
            std_variant_int__A__B__std_basic_string_char___double_::__construct_19_0_const_int_ref(
                LvalueRef::bind(this),
                LvalueRef::bind(args),
            );
        }
        return LvalueRef::bind(
            (__cpp2rust_alternative_62(LvalueRef::bind(&mut (*this).__base.__all))).as_ptr()
                as *mut i32,
        );
    }
    pub unsafe fn emplace_12_4_const_double_ref_0(
        this: LvalueRef<Self>,
        args: LvalueRef<Const<f64>>,
    ) -> LvalueRef<f64> {
        let this = this.as_ptr() as *mut std_variant_int__A__B__std_basic_string_char___double_;
        let args = args.as_ptr() as *const f64;
        {
            std___cpp2rust_variant_storage_false__int__A__B__std_basic_string_char___double_::__reset ( LvalueRef::bind(&raw mut ( * this ) . __base ) , ) ;
            std_variant_int__A__B__std_basic_string_char___double_::__construct_19_4_const_double_ref ( LvalueRef::bind(this ) , LvalueRef ::bind ( args ) , ) ;
        }
        return LvalueRef::bind(
            (__cpp2rust_alternative_61(LvalueRef::bind(&mut (*this).__base.__all))).as_ptr()
                as *mut f64,
        );
    }
    pub unsafe fn emplace_12_4_double_0(
        this: LvalueRef<Self>,
        args: RvalueRef<f64>,
    ) -> LvalueRef<f64> {
        let this = this.as_ptr() as *mut std_variant_int__A__B__std_basic_string_char___double_;
        let args = args.as_ptr() as *mut f64;
        {
            std___cpp2rust_variant_storage_false__int__A__B__std_basic_string_char___double_::__reset ( LvalueRef::bind(&raw mut ( * this ) . __base ) , ) ;
            std_variant_int__A__B__std_basic_string_char___double_::__construct_19_4_double(
                LvalueRef::bind(this),
                RvalueRef::bind(args),
            );
        }
        return LvalueRef::bind(
            (__cpp2rust_alternative_61(LvalueRef::bind(&mut (*this).__base.__all))).as_ptr()
                as *mut f64,
        );
    }
    unsafe fn __construct_19_1_struct_A(this: LvalueRef<Self>, args: RvalueRef<A>) {
        let this = this.as_ptr() as *mut std_variant_int__A__B__std_basic_string_char___double_;
        let args = args.as_ptr() as *mut A;
        __cpp2rust_construct_12(
            LvalueRef::bind(
                (__cpp2rust_alternative_58(LvalueRef::bind(&mut (*this).__base.__all))).as_ptr()
                    as *mut A,
            ),
            RvalueRef::bind(args),
        );
        (*this).__base.__index = 1_u64 as u8;
    }
    unsafe fn __construct_19_0_const_int_ref(this: LvalueRef<Self>, args: LvalueRef<Const<i32>>) {
        let this = this.as_ptr() as *mut std_variant_int__A__B__std_basic_string_char___double_;
        let args = args.as_ptr() as *const i32;
        __cpp2rust_construct_13(
            LvalueRef::bind(
                (__cpp2rust_alternative_62(LvalueRef::bind(&mut (*this).__base.__all))).as_ptr()
                    as *mut i32,
            ),
            LvalueRef::bind(args),
        );
        (*this).__base.__index = 0_u64 as u8;
    }
    unsafe fn __construct_19_1_const_struct_A_ref(
        this: LvalueRef<Self>,
        args: LvalueRef<Const<A>>,
    ) {
        let this = this.as_ptr() as *mut std_variant_int__A__B__std_basic_string_char___double_;
        let args = args.as_ptr() as *const A;
        __cpp2rust_construct_14(
            LvalueRef::bind(
                (__cpp2rust_alternative_58(LvalueRef::bind(&mut (*this).__base.__all))).as_ptr()
                    as *mut A,
            ),
            LvalueRef::bind(args),
        );
        (*this).__base.__index = 1_u64 as u8;
    }
    unsafe fn __construct_19_2_const_struct_B_ref(
        this: LvalueRef<Self>,
        args: LvalueRef<Const<B>>,
    ) {
        let this = this.as_ptr() as *mut std_variant_int__A__B__std_basic_string_char___double_;
        let args = args.as_ptr() as *const B;
        __cpp2rust_construct_15(
            LvalueRef::bind(
                (__cpp2rust_alternative_59(LvalueRef::bind(&mut (*this).__base.__all))).as_ptr()
                    as *mut B,
            ),
            LvalueRef::bind(args),
        );
        (*this).__base.__index = 2_u64 as u8;
    }
    unsafe fn __construct_19_3_const_class_std_basic_string_char__ref(
        this: LvalueRef<Self>,
        args: LvalueRef<Const<Vec<libc::c_char>>>,
    ) {
        let this = this.as_ptr() as *mut std_variant_int__A__B__std_basic_string_char___double_;
        let args = args.as_ptr() as *const Vec<libc::c_char>;
        __cpp2rust_construct_16(
            LvalueRef::bind(
                (__cpp2rust_alternative_60(LvalueRef::bind(&mut (*this).__base.__all))).as_ptr()
                    as *mut Vec<libc::c_char>,
            ),
            LvalueRef::bind(args),
        );
        (*this).__base.__index = 3_u64 as u8;
    }
    unsafe fn __construct_19_4_const_double_ref(
        this: LvalueRef<Self>,
        args: LvalueRef<Const<f64>>,
    ) {
        let this = this.as_ptr() as *mut std_variant_int__A__B__std_basic_string_char___double_;
        let args = args.as_ptr() as *const f64;
        __cpp2rust_construct_17(
            LvalueRef::bind(
                (__cpp2rust_alternative_61(LvalueRef::bind(&mut (*this).__base.__all))).as_ptr()
                    as *mut f64,
            ),
            LvalueRef::bind(args),
        );
        (*this).__base.__index = 4_u64 as u8;
    }
    unsafe fn __construct_19_2_struct_B(this: LvalueRef<Self>, args: RvalueRef<B>) {
        let this = this.as_ptr() as *mut std_variant_int__A__B__std_basic_string_char___double_;
        let args = args.as_ptr() as *mut B;
        __cpp2rust_construct_18(
            LvalueRef::bind(
                (__cpp2rust_alternative_59(LvalueRef::bind(&mut (*this).__base.__all))).as_ptr()
                    as *mut B,
            ),
            RvalueRef::bind(args),
        );
        (*this).__base.__index = 2_u64 as u8;
    }
    unsafe fn __construct_19_3_class_std_basic_string_char_(
        this: LvalueRef<Self>,
        args: RvalueRef<Vec<libc::c_char>>,
    ) {
        let this = this.as_ptr() as *mut std_variant_int__A__B__std_basic_string_char___double_;
        let args = args.as_ptr() as *mut Vec<libc::c_char>;
        __cpp2rust_construct_19(
            LvalueRef::bind(
                (__cpp2rust_alternative_60(LvalueRef::bind(&mut (*this).__base.__all))).as_ptr()
                    as *mut Vec<libc::c_char>,
            ),
            RvalueRef::bind(args),
        );
        (*this).__base.__index = 3_u64 as u8;
    }
    unsafe fn __construct_19_4_double(this: LvalueRef<Self>, args: RvalueRef<f64>) {
        let this = this.as_ptr() as *mut std_variant_int__A__B__std_basic_string_char___double_;
        let args = args.as_ptr() as *mut f64;
        __cpp2rust_construct_20(
            LvalueRef::bind(
                (__cpp2rust_alternative_61(LvalueRef::bind(&mut (*this).__base.__all))).as_ptr()
                    as *mut f64,
            ),
            RvalueRef::bind(args),
        );
        (*this).__base.__index = 4_u64 as u8;
    }
    unsafe fn __construct_19_0_int(this: LvalueRef<Self>, args: RvalueRef<i32>) {
        let this = this.as_ptr() as *mut std_variant_int__A__B__std_basic_string_char___double_;
        let args = args.as_ptr() as *mut i32;
        __cpp2rust_construct_21(
            LvalueRef::bind(
                (__cpp2rust_alternative_62(LvalueRef::bind(&mut (*this).__base.__all))).as_ptr()
                    as *mut i32,
            ),
            RvalueRef::bind(args),
        );
        (*this).__base.__index = 0_u64 as u8;
    }
    unsafe fn __copy_20_0(
        this: LvalueRef<Self>,
        other: LvalueRef<Const<std_variant_int__A__B__std_basic_string_char___double_>>,
    ) {
        let this = this.as_ptr() as *mut std_variant_int__A__B__std_basic_string_char___double_;
        let other = other.as_ptr() as *const std_variant_int__A__B__std_basic_string_char___double_;
        {
            if ((*other).__base.__index as u64) == (0_u64) {
                std_variant_int__A__B__std_basic_string_char___double_::__construct_19_0_const_int_ref ( LvalueRef::bind(this ) , LvalueRef ::bind (  (__cpp2rust_alternative_63 ( LvalueRef ::bind ( & ( * other ) . __base . __all ) , ) ).as_ptr() as *const i32   ) , ) ;
            } else {
                std_variant_int__A__B__std_basic_string_char___double_::__copy_20_1(
                    LvalueRef::bind(this),
                    LvalueRef::bind(other),
                );
            }
        }
    }
    unsafe fn __copy_20_1(
        this: LvalueRef<Self>,
        other: LvalueRef<Const<std_variant_int__A__B__std_basic_string_char___double_>>,
    ) {
        let this = this.as_ptr() as *mut std_variant_int__A__B__std_basic_string_char___double_;
        let other = other.as_ptr() as *const std_variant_int__A__B__std_basic_string_char___double_;
        {
            if ((*other).__base.__index as u64) == (1_u64) {
                std_variant_int__A__B__std_basic_string_char___double_::__construct_19_1_const_struct_A_ref ( LvalueRef::bind(this ) , LvalueRef ::bind (  (__cpp2rust_alternative_64 ( LvalueRef ::bind ( & ( * other ) . __base . __all ) , ) ).as_ptr() as *const A   ) , ) ;
            } else {
                std_variant_int__A__B__std_basic_string_char___double_::__copy_20_2(
                    LvalueRef::bind(this),
                    LvalueRef::bind(other),
                );
            }
        }
    }
    unsafe fn __copy_20_2(
        this: LvalueRef<Self>,
        other: LvalueRef<Const<std_variant_int__A__B__std_basic_string_char___double_>>,
    ) {
        let this = this.as_ptr() as *mut std_variant_int__A__B__std_basic_string_char___double_;
        let other = other.as_ptr() as *const std_variant_int__A__B__std_basic_string_char___double_;
        {
            if ((*other).__base.__index as u64) == (2_u64) {
                std_variant_int__A__B__std_basic_string_char___double_::__construct_19_2_const_struct_B_ref ( LvalueRef::bind(this ) , LvalueRef ::bind (  (__cpp2rust_alternative_65 ( LvalueRef ::bind ( & ( * other ) . __base . __all ) , ) ).as_ptr() as *const B   ) , ) ;
            } else {
                std_variant_int__A__B__std_basic_string_char___double_::__copy_20_3(
                    LvalueRef::bind(this),
                    LvalueRef::bind(other),
                );
            }
        }
    }
    unsafe fn __copy_20_3(
        this: LvalueRef<Self>,
        other: LvalueRef<Const<std_variant_int__A__B__std_basic_string_char___double_>>,
    ) {
        let this = this.as_ptr() as *mut std_variant_int__A__B__std_basic_string_char___double_;
        let other = other.as_ptr() as *const std_variant_int__A__B__std_basic_string_char___double_;
        {
            if ((*other).__base.__index as u64) == (3_u64) {
                std_variant_int__A__B__std_basic_string_char___double_::__construct_19_3_const_class_std_basic_string_char__ref ( LvalueRef::bind(this ) , LvalueRef ::bind (  (__cpp2rust_alternative_66 ( LvalueRef ::bind ( & ( * other ) . __base . __all ) , ) ).as_ptr() as *const Vec<libc::c_char>   ) , ) ;
            } else {
                std_variant_int__A__B__std_basic_string_char___double_::__copy_20_4(
                    LvalueRef::bind(this),
                    LvalueRef::bind(other),
                );
            }
        }
    }
    unsafe fn __copy_20_4(
        this: LvalueRef<Self>,
        other: LvalueRef<Const<std_variant_int__A__B__std_basic_string_char___double_>>,
    ) {
        let this = this.as_ptr() as *mut std_variant_int__A__B__std_basic_string_char___double_;
        let other = other.as_ptr() as *const std_variant_int__A__B__std_basic_string_char___double_;
        {
            if ((*other).__base.__index as u64) == (4_u64) {
                std_variant_int__A__B__std_basic_string_char___double_::__construct_19_4_const_double_ref ( LvalueRef::bind(this ) , LvalueRef ::bind (  (__cpp2rust_alternative_67 ( LvalueRef ::bind ( & ( * other ) . __base . __all ) , ) ).as_ptr() as *const f64   ) , ) ;
            } else {
                std_variant_int__A__B__std_basic_string_char___double_::__copy_20_5(
                    LvalueRef::bind(this),
                    LvalueRef::bind(other),
                );
            }
        }
    }
    unsafe fn __copy_20_5(
        this: LvalueRef<Self>,
        other: LvalueRef<Const<std_variant_int__A__B__std_basic_string_char___double_>>,
    ) {
        let this = this.as_ptr() as *mut std_variant_int__A__B__std_basic_string_char___double_;
        let other = other.as_ptr() as *const std_variant_int__A__B__std_basic_string_char___double_;
        {}
    }
    unsafe fn __move_21_0(
        this: LvalueRef<Self>,
        other: LvalueRef<std_variant_int__A__B__std_basic_string_char___double_>,
    ) {
        let this = this.as_ptr() as *mut std_variant_int__A__B__std_basic_string_char___double_;
        let other = other.as_ptr() as *mut std_variant_int__A__B__std_basic_string_char___double_;
        {
            if ((*other).__base.__index as u64) == (0_u64) {
                std_variant_int__A__B__std_basic_string_char___double_::__construct_19_0_int(
                    LvalueRef::bind(this),
                    RvalueRef::bind(
                        (__cpp2rust_alternative_62(LvalueRef::bind(&mut (*other).__base.__all)))
                            .as_ptr() as *mut i32,
                    ),
                );
            } else {
                std_variant_int__A__B__std_basic_string_char___double_::__move_21_1(
                    LvalueRef::bind(this),
                    LvalueRef::bind(other),
                );
            }
        }
    }
    unsafe fn __move_21_1(
        this: LvalueRef<Self>,
        other: LvalueRef<std_variant_int__A__B__std_basic_string_char___double_>,
    ) {
        let this = this.as_ptr() as *mut std_variant_int__A__B__std_basic_string_char___double_;
        let other = other.as_ptr() as *mut std_variant_int__A__B__std_basic_string_char___double_;
        {
            if ((*other).__base.__index as u64) == (1_u64) {
                std_variant_int__A__B__std_basic_string_char___double_::__construct_19_1_struct_A(
                    LvalueRef::bind(this),
                    RvalueRef::bind(
                        (__cpp2rust_alternative_58(LvalueRef::bind(&mut (*other).__base.__all)))
                            .as_ptr() as *mut A,
                    ),
                );
            } else {
                std_variant_int__A__B__std_basic_string_char___double_::__move_21_2(
                    LvalueRef::bind(this),
                    LvalueRef::bind(other),
                );
            }
        }
    }
    unsafe fn __move_21_2(
        this: LvalueRef<Self>,
        other: LvalueRef<std_variant_int__A__B__std_basic_string_char___double_>,
    ) {
        let this = this.as_ptr() as *mut std_variant_int__A__B__std_basic_string_char___double_;
        let other = other.as_ptr() as *mut std_variant_int__A__B__std_basic_string_char___double_;
        {
            if ((*other).__base.__index as u64) == (2_u64) {
                std_variant_int__A__B__std_basic_string_char___double_::__construct_19_2_struct_B(
                    LvalueRef::bind(this),
                    RvalueRef::bind(
                        (__cpp2rust_alternative_59(LvalueRef::bind(&mut (*other).__base.__all)))
                            .as_ptr() as *mut B,
                    ),
                );
            } else {
                std_variant_int__A__B__std_basic_string_char___double_::__move_21_3(
                    LvalueRef::bind(this),
                    LvalueRef::bind(other),
                );
            }
        }
    }
    unsafe fn __move_21_3(
        this: LvalueRef<Self>,
        other: LvalueRef<std_variant_int__A__B__std_basic_string_char___double_>,
    ) {
        let this = this.as_ptr() as *mut std_variant_int__A__B__std_basic_string_char___double_;
        let other = other.as_ptr() as *mut std_variant_int__A__B__std_basic_string_char___double_;
        {
            if ((*other).__base.__index as u64) == (3_u64) {
                std_variant_int__A__B__std_basic_string_char___double_::__construct_19_3_class_std_basic_string_char_ ( LvalueRef::bind(this ) , RvalueRef ::bind (  (__cpp2rust_alternative_60 ( LvalueRef ::bind ( & mut ( * other ) . __base . __all ) , ) ).as_ptr() as *mut Vec<libc::c_char>   ) , ) ;
            } else {
                std_variant_int__A__B__std_basic_string_char___double_::__move_21_4(
                    LvalueRef::bind(this),
                    LvalueRef::bind(other),
                );
            }
        }
    }
    unsafe fn __move_21_4(
        this: LvalueRef<Self>,
        other: LvalueRef<std_variant_int__A__B__std_basic_string_char___double_>,
    ) {
        let this = this.as_ptr() as *mut std_variant_int__A__B__std_basic_string_char___double_;
        let other = other.as_ptr() as *mut std_variant_int__A__B__std_basic_string_char___double_;
        {
            if ((*other).__base.__index as u64) == (4_u64) {
                std_variant_int__A__B__std_basic_string_char___double_::__construct_19_4_double(
                    LvalueRef::bind(this),
                    RvalueRef::bind(
                        (__cpp2rust_alternative_61(LvalueRef::bind(&mut (*other).__base.__all)))
                            .as_ptr() as *mut f64,
                    ),
                );
            } else {
                std_variant_int__A__B__std_basic_string_char___double_::__move_21_5(
                    LvalueRef::bind(this),
                    LvalueRef::bind(other),
                );
            }
        }
    }
    unsafe fn __move_21_5(
        this: LvalueRef<Self>,
        other: LvalueRef<std_variant_int__A__B__std_basic_string_char___double_>,
    ) {
        let this = this.as_ptr() as *mut std_variant_int__A__B__std_basic_string_char___double_;
        let other = other.as_ptr() as *mut std_variant_int__A__B__std_basic_string_char___double_;
        {}
    }
    unsafe fn __emplace_copy_22_0(
        this: LvalueRef<Self>,
        other: LvalueRef<Const<std_variant_int__A__B__std_basic_string_char___double_>>,
    ) {
        let this = this.as_ptr() as *mut std_variant_int__A__B__std_basic_string_char___double_;
        let other = other.as_ptr() as *const std_variant_int__A__B__std_basic_string_char___double_;
        {
            if ((*other).__base.__index as u64) != (0_u64) {
                std_variant_int__A__B__std_basic_string_char___double_::__emplace_copy_22_1(
                    LvalueRef::bind(this),
                    LvalueRef::bind(other),
                );
            } else {
                std_variant_int__A__B__std_basic_string_char___double_::emplace_12_0_const_int_ref_0 ( LvalueRef::bind(this ) , LvalueRef ::bind (  (__cpp2rust_alternative_63 ( LvalueRef ::bind ( & ( * other ) . __base . __all ) , ) ).as_ptr() as *const i32   ) , ) ;
            }
        }
    }
    unsafe fn __emplace_copy_22_1(
        this: LvalueRef<Self>,
        other: LvalueRef<Const<std_variant_int__A__B__std_basic_string_char___double_>>,
    ) {
        let this = this.as_ptr() as *mut std_variant_int__A__B__std_basic_string_char___double_;
        let other = other.as_ptr() as *const std_variant_int__A__B__std_basic_string_char___double_;
        {
            if ((*other).__base.__index as u64) != (1_u64) {
                std_variant_int__A__B__std_basic_string_char___double_::__emplace_copy_22_2(
                    LvalueRef::bind(this),
                    LvalueRef::bind(other),
                );
            } else {
                {
                    temporary!(__tmp_4: A = ZeroInitialization::zero_init());
                    {
                        let __object = this;
                        temporary!(
                            __tmp_4 = (*((__cpp2rust_alternative_64(LvalueRef::bind(
                                &(*other).__base.__all
                            ),))
                            .as_ptr() as *const A))
                                .clone()
                        );
                        std_variant_int__A__B__std_basic_string_char___double_::emplace_12_1_struct_A_0 ( LvalueRef::bind(__object) , RvalueRef ::bind ( & mut __tmp_4 ) , )
                    }
                };
            }
        }
    }
    unsafe fn __emplace_copy_22_2(
        this: LvalueRef<Self>,
        other: LvalueRef<Const<std_variant_int__A__B__std_basic_string_char___double_>>,
    ) {
        let this = this.as_ptr() as *mut std_variant_int__A__B__std_basic_string_char___double_;
        let other = other.as_ptr() as *const std_variant_int__A__B__std_basic_string_char___double_;
        {
            if ((*other).__base.__index as u64) != (2_u64) {
                std_variant_int__A__B__std_basic_string_char___double_::__emplace_copy_22_3(
                    LvalueRef::bind(this),
                    LvalueRef::bind(other),
                );
            } else {
                {
                    temporary!(__tmp_5: B = ZeroInitialization::zero_init());
                    {
                        let __object = this;
                        temporary!(
                            __tmp_5 = (*((__cpp2rust_alternative_65(LvalueRef::bind(
                                &(*other).__base.__all
                            ),))
                            .as_ptr() as *const B))
                                .clone()
                        );
                        std_variant_int__A__B__std_basic_string_char___double_::emplace_12_2_struct_B_0 ( LvalueRef::bind(__object) , RvalueRef ::bind ( & mut __tmp_5 ) , )
                    }
                };
            }
        }
    }
    unsafe fn __emplace_copy_22_3(
        this: LvalueRef<Self>,
        other: LvalueRef<Const<std_variant_int__A__B__std_basic_string_char___double_>>,
    ) {
        let this = this.as_ptr() as *mut std_variant_int__A__B__std_basic_string_char___double_;
        let other = other.as_ptr() as *const std_variant_int__A__B__std_basic_string_char___double_;
        {
            if ((*other).__base.__index as u64) != (3_u64) {
                std_variant_int__A__B__std_basic_string_char___double_::__emplace_copy_22_4(
                    LvalueRef::bind(this),
                    LvalueRef::bind(other),
                );
            } else {
                {
                    temporary!(__tmp_6: Vec<libc::c_char> = ZeroInitialization::zero_init());
                    {
                        let __object = this;
                        temporary!(
                            __tmp_6 = (*((__cpp2rust_alternative_66(LvalueRef::bind(
                                &(*other).__base.__all
                            ),))
                            .as_ptr()
                                as *const Vec<libc::c_char>))
                                .clone()
                        );
                        std_variant_int__A__B__std_basic_string_char___double_::emplace_12_3_class_std_basic_string_char__0 ( LvalueRef::bind(__object) , RvalueRef ::bind ( & mut __tmp_6 ) , )
                    }
                };
            }
        }
    }
    unsafe fn __emplace_copy_22_4(
        this: LvalueRef<Self>,
        other: LvalueRef<Const<std_variant_int__A__B__std_basic_string_char___double_>>,
    ) {
        let this = this.as_ptr() as *mut std_variant_int__A__B__std_basic_string_char___double_;
        let other = other.as_ptr() as *const std_variant_int__A__B__std_basic_string_char___double_;
        {
            if ((*other).__base.__index as u64) != (4_u64) {
                std_variant_int__A__B__std_basic_string_char___double_::__emplace_copy_22_5(
                    LvalueRef::bind(this),
                    LvalueRef::bind(other),
                );
            } else {
                std_variant_int__A__B__std_basic_string_char___double_::emplace_12_4_const_double_ref_0 ( LvalueRef::bind(this ) , LvalueRef ::bind (  (__cpp2rust_alternative_67 ( LvalueRef ::bind ( & ( * other ) . __base . __all ) , ) ).as_ptr() as *const f64   ) , ) ;
            }
        }
    }
    unsafe fn __emplace_copy_22_5(
        this: LvalueRef<Self>,
        other: LvalueRef<Const<std_variant_int__A__B__std_basic_string_char___double_>>,
    ) {
        let this = this.as_ptr() as *mut std_variant_int__A__B__std_basic_string_char___double_;
        let other = other.as_ptr() as *const std_variant_int__A__B__std_basic_string_char___double_;
        {
            std___cpp2rust_variant_storage_false__int__A__B__std_basic_string_char___double_::__reset ( LvalueRef::bind(&raw mut ( * this ) . __base ) , ) ;
        }
    }
    unsafe fn __assign_23_0(
        this: LvalueRef<Self>,
        other: LvalueRef<Const<std_variant_int__A__B__std_basic_string_char___double_>>,
    ) {
        let this = this.as_ptr() as *mut std_variant_int__A__B__std_basic_string_char___double_;
        let other = other.as_ptr() as *const std_variant_int__A__B__std_basic_string_char___double_;
        {
            if ((*this).__base.__index as u64) == (0_u64) {
                (*((__cpp2rust_alternative_62(LvalueRef::bind(&mut (*this).__base.__all))).as_ptr()
                    as *mut i32)) =
                    *((__cpp2rust_alternative_63(LvalueRef::bind(&(*other).__base.__all))).as_ptr()
                        as *const i32);
            } else {
                std_variant_int__A__B__std_basic_string_char___double_::__assign_23_1(
                    LvalueRef::bind(this),
                    LvalueRef::bind(other),
                );
            }
        }
    }
    unsafe fn __assign_23_1(
        this: LvalueRef<Self>,
        other: LvalueRef<Const<std_variant_int__A__B__std_basic_string_char___double_>>,
    ) {
        let this = this.as_ptr() as *mut std_variant_int__A__B__std_basic_string_char___double_;
        let other = other.as_ptr() as *const std_variant_int__A__B__std_basic_string_char___double_;
        {
            if ((*this).__base.__index as u64) == (1_u64) {
                {
                    let _arg0: *const A =
                        (__cpp2rust_alternative_64(LvalueRef::bind(&(*other).__base.__all)))
                            .as_ptr() as *const A;
                    assign!(
                        (*((__cpp2rust_alternative_58(LvalueRef::bind(&mut (*this).__base.__all),))
                            .as_ptr() as *mut A)) = *_arg0
                    )
                };
            } else {
                std_variant_int__A__B__std_basic_string_char___double_::__assign_23_2(
                    LvalueRef::bind(this),
                    LvalueRef::bind(other),
                );
            }
        }
    }
    unsafe fn __assign_23_2(
        this: LvalueRef<Self>,
        other: LvalueRef<Const<std_variant_int__A__B__std_basic_string_char___double_>>,
    ) {
        let this = this.as_ptr() as *mut std_variant_int__A__B__std_basic_string_char___double_;
        let other = other.as_ptr() as *const std_variant_int__A__B__std_basic_string_char___double_;
        {
            if ((*this).__base.__index as u64) == (2_u64) {
                {
                    let _arg0: *const B =
                        (__cpp2rust_alternative_65(LvalueRef::bind(&(*other).__base.__all)))
                            .as_ptr() as *const B;
                    assign!(
                        (*((__cpp2rust_alternative_59(LvalueRef::bind(&mut (*this).__base.__all),))
                            .as_ptr() as *mut B)) = *_arg0
                    )
                };
            } else {
                std_variant_int__A__B__std_basic_string_char___double_::__assign_23_3(
                    LvalueRef::bind(this),
                    LvalueRef::bind(other),
                );
            }
        }
    }
    unsafe fn __assign_23_3(
        this: LvalueRef<Self>,
        other: LvalueRef<Const<std_variant_int__A__B__std_basic_string_char___double_>>,
    ) {
        let this = this.as_ptr() as *mut std_variant_int__A__B__std_basic_string_char___double_;
        let other = other.as_ptr() as *const std_variant_int__A__B__std_basic_string_char___double_;
        {
            if ((*this).__base.__index as u64) == (3_u64) {
                match (
                    ((__cpp2rust_alternative_60(LvalueRef::bind(&mut (*this).__base.__all)))
                        .as_ptr() as *mut Vec<libc::c_char>)
                        as *mut Vec<libc::c_char>,
                    ((__cpp2rust_alternative_66(LvalueRef::bind(&(*other).__base.__all))).as_ptr()
                        as *const Vec<libc::c_char>)
                        as *const Vec<libc::c_char>,
                ) {
                    (__tmp_7, __tmp_8) => {
                        (*__tmp_7) = (*__tmp_8).clone();
                    }
                };
            } else {
                std_variant_int__A__B__std_basic_string_char___double_::__assign_23_4(
                    LvalueRef::bind(this),
                    LvalueRef::bind(other),
                );
            }
        }
    }
    unsafe fn __assign_23_4(
        this: LvalueRef<Self>,
        other: LvalueRef<Const<std_variant_int__A__B__std_basic_string_char___double_>>,
    ) {
        let this = this.as_ptr() as *mut std_variant_int__A__B__std_basic_string_char___double_;
        let other = other.as_ptr() as *const std_variant_int__A__B__std_basic_string_char___double_;
        {
            if ((*this).__base.__index as u64) == (4_u64) {
                (*((__cpp2rust_alternative_61(LvalueRef::bind(&mut (*this).__base.__all))).as_ptr()
                    as *mut f64)) =
                    *((__cpp2rust_alternative_67(LvalueRef::bind(&(*other).__base.__all))).as_ptr()
                        as *const f64);
            } else {
                std_variant_int__A__B__std_basic_string_char___double_::__assign_23_5(
                    LvalueRef::bind(this),
                    LvalueRef::bind(other),
                );
            }
        }
    }
    unsafe fn __assign_23_5(
        this: LvalueRef<Self>,
        other: LvalueRef<Const<std_variant_int__A__B__std_basic_string_char___double_>>,
    ) {
        let this = this.as_ptr() as *mut std_variant_int__A__B__std_basic_string_char___double_;
        let other = other.as_ptr() as *const std_variant_int__A__B__std_basic_string_char___double_;
        {}
    }
    unsafe fn __assign_moved_24_0(
        this: LvalueRef<Self>,
        other: LvalueRef<std_variant_int__A__B__std_basic_string_char___double_>,
    ) {
        let this = this.as_ptr() as *mut std_variant_int__A__B__std_basic_string_char___double_;
        let other = other.as_ptr() as *mut std_variant_int__A__B__std_basic_string_char___double_;
        {
            if ((*this).__base.__index as u64) == (0_u64) {
                (*((__cpp2rust_alternative_62(LvalueRef::bind(&mut (*this).__base.__all))).as_ptr()
                    as *mut i32)) =
                    *((__cpp2rust_alternative_62(LvalueRef::bind(&mut (*other).__base.__all)))
                        .as_ptr() as *mut i32);
            } else {
                std_variant_int__A__B__std_basic_string_char___double_::__assign_moved_24_1(
                    LvalueRef::bind(this),
                    LvalueRef::bind(other),
                );
            }
        }
    }
    unsafe fn __assign_moved_24_1(
        this: LvalueRef<Self>,
        other: LvalueRef<std_variant_int__A__B__std_basic_string_char___double_>,
    ) {
        let this = this.as_ptr() as *mut std_variant_int__A__B__std_basic_string_char___double_;
        let other = other.as_ptr() as *mut std_variant_int__A__B__std_basic_string_char___double_;
        {
            if ((*this).__base.__index as u64) == (1_u64) {
                {
                    let _arg0: *mut A =
                        (__cpp2rust_alternative_58(LvalueRef::bind(&mut (*other).__base.__all)))
                            .as_ptr() as *mut A;
                    assign!(
                        (*((__cpp2rust_alternative_58(LvalueRef::bind(&mut (*this).__base.__all),))
                            .as_ptr() as *mut A)) = RvalueRef(*_arg0)
                    )
                };
            } else {
                std_variant_int__A__B__std_basic_string_char___double_::__assign_moved_24_2(
                    LvalueRef::bind(this),
                    LvalueRef::bind(other),
                );
            }
        }
    }
    unsafe fn __assign_moved_24_2(
        this: LvalueRef<Self>,
        other: LvalueRef<std_variant_int__A__B__std_basic_string_char___double_>,
    ) {
        let this = this.as_ptr() as *mut std_variant_int__A__B__std_basic_string_char___double_;
        let other = other.as_ptr() as *mut std_variant_int__A__B__std_basic_string_char___double_;
        {
            if ((*this).__base.__index as u64) == (2_u64) {
                {
                    let _arg0: *mut B =
                        (__cpp2rust_alternative_59(LvalueRef::bind(&mut (*other).__base.__all)))
                            .as_ptr() as *mut B;
                    assign!(
                        (*((__cpp2rust_alternative_59(LvalueRef::bind(&mut (*this).__base.__all),))
                            .as_ptr() as *mut B)) = RvalueRef(*_arg0)
                    )
                };
            } else {
                std_variant_int__A__B__std_basic_string_char___double_::__assign_moved_24_3(
                    LvalueRef::bind(this),
                    LvalueRef::bind(other),
                );
            }
        }
    }
    unsafe fn __assign_moved_24_3(
        this: LvalueRef<Self>,
        other: LvalueRef<std_variant_int__A__B__std_basic_string_char___double_>,
    ) {
        let this = this.as_ptr() as *mut std_variant_int__A__B__std_basic_string_char___double_;
        let other = other.as_ptr() as *mut std_variant_int__A__B__std_basic_string_char___double_;
        {
            if ((*this).__base.__index as u64) == (3_u64) {
                match (
                    ((__cpp2rust_alternative_60(LvalueRef::bind(&mut (*this).__base.__all)))
                        .as_ptr() as *mut Vec<libc::c_char>)
                        as *mut Vec<libc::c_char>,
                    ((__cpp2rust_alternative_60(LvalueRef::bind(&mut (*other).__base.__all)))
                        .as_ptr() as *mut Vec<libc::c_char>)
                        as *mut Vec<libc::c_char>,
                ) {
                    (__tmp_9, __tmp_10) => {
                        (*__tmp_9) = std::mem::replace(&mut (*__tmp_10), vec![0]);
                    }
                };
            } else {
                std_variant_int__A__B__std_basic_string_char___double_::__assign_moved_24_4(
                    LvalueRef::bind(this),
                    LvalueRef::bind(other),
                );
            }
        }
    }
    unsafe fn __assign_moved_24_4(
        this: LvalueRef<Self>,
        other: LvalueRef<std_variant_int__A__B__std_basic_string_char___double_>,
    ) {
        let this = this.as_ptr() as *mut std_variant_int__A__B__std_basic_string_char___double_;
        let other = other.as_ptr() as *mut std_variant_int__A__B__std_basic_string_char___double_;
        {
            if ((*this).__base.__index as u64) == (4_u64) {
                (*((__cpp2rust_alternative_61(LvalueRef::bind(&mut (*this).__base.__all))).as_ptr()
                    as *mut f64)) =
                    *((__cpp2rust_alternative_61(LvalueRef::bind(&mut (*other).__base.__all)))
                        .as_ptr() as *mut f64);
            } else {
                std_variant_int__A__B__std_basic_string_char___double_::__assign_moved_24_5(
                    LvalueRef::bind(this),
                    LvalueRef::bind(other),
                );
            }
        }
    }
    unsafe fn __assign_moved_24_5(
        this: LvalueRef<Self>,
        other: LvalueRef<std_variant_int__A__B__std_basic_string_char___double_>,
    ) {
        let this = this.as_ptr() as *mut std_variant_int__A__B__std_basic_string_char___double_;
        let other = other.as_ptr() as *mut std_variant_int__A__B__std_basic_string_char___double_;
        {}
    }
    unsafe fn __swap_25_0(
        this: LvalueRef<Self>,
        other: LvalueRef<std_variant_int__A__B__std_basic_string_char___double_>,
    ) {
        let this = this.as_ptr() as *mut std_variant_int__A__B__std_basic_string_char___double_;
        let other = other.as_ptr() as *mut std_variant_int__A__B__std_basic_string_char___double_;
        {
            if ((*this).__base.__index as u64) == (0_u64) {
                swap(
                    ((__cpp2rust_alternative_62(LvalueRef::bind(&mut (*this).__base.__all)))
                        .as_ptr() as *mut i32)
                        .bind_lvalue(),
                    ((__cpp2rust_alternative_62(LvalueRef::bind(&mut (*other).__base.__all)))
                        .as_ptr() as *mut i32)
                        .bind_lvalue(),
                );
            } else {
                std_variant_int__A__B__std_basic_string_char___double_::__swap_25_1(
                    LvalueRef::bind(this),
                    LvalueRef::bind(other),
                );
            }
        }
    }
    unsafe fn __swap_25_1(
        this: LvalueRef<Self>,
        other: LvalueRef<std_variant_int__A__B__std_basic_string_char___double_>,
    ) {
        let this = this.as_ptr() as *mut std_variant_int__A__B__std_basic_string_char___double_;
        let other = other.as_ptr() as *mut std_variant_int__A__B__std_basic_string_char___double_;
        {
            if ((*this).__base.__index as u64) == (1_u64) {
                swap(
                    ((__cpp2rust_alternative_58(LvalueRef::bind(&mut (*this).__base.__all)))
                        .as_ptr() as *mut A)
                        .bind_lvalue(),
                    ((__cpp2rust_alternative_58(LvalueRef::bind(&mut (*other).__base.__all)))
                        .as_ptr() as *mut A)
                        .bind_lvalue(),
                );
            } else {
                std_variant_int__A__B__std_basic_string_char___double_::__swap_25_2(
                    LvalueRef::bind(this),
                    LvalueRef::bind(other),
                );
            }
        }
    }
    unsafe fn __swap_25_2(
        this: LvalueRef<Self>,
        other: LvalueRef<std_variant_int__A__B__std_basic_string_char___double_>,
    ) {
        let this = this.as_ptr() as *mut std_variant_int__A__B__std_basic_string_char___double_;
        let other = other.as_ptr() as *mut std_variant_int__A__B__std_basic_string_char___double_;
        {
            if ((*this).__base.__index as u64) == (2_u64) {
                swap(
                    ((__cpp2rust_alternative_59(LvalueRef::bind(&mut (*this).__base.__all)))
                        .as_ptr() as *mut B)
                        .bind_lvalue(),
                    ((__cpp2rust_alternative_59(LvalueRef::bind(&mut (*other).__base.__all)))
                        .as_ptr() as *mut B)
                        .bind_lvalue(),
                );
            } else {
                std_variant_int__A__B__std_basic_string_char___double_::__swap_25_3(
                    LvalueRef::bind(this),
                    LvalueRef::bind(other),
                );
            }
        }
    }
    unsafe fn __swap_25_3(
        this: LvalueRef<Self>,
        other: LvalueRef<std_variant_int__A__B__std_basic_string_char___double_>,
    ) {
        let this = this.as_ptr() as *mut std_variant_int__A__B__std_basic_string_char___double_;
        let other = other.as_ptr() as *mut std_variant_int__A__B__std_basic_string_char___double_;
        {
            if ((*this).__base.__index as u64) == (3_u64) {
                swap(
                    ((__cpp2rust_alternative_60(LvalueRef::bind(&mut (*this).__base.__all)))
                        .as_ptr() as *mut Vec<libc::c_char>)
                        .bind_lvalue(),
                    ((__cpp2rust_alternative_60(LvalueRef::bind(&mut (*other).__base.__all)))
                        .as_ptr() as *mut Vec<libc::c_char>)
                        .bind_lvalue(),
                );
            } else {
                std_variant_int__A__B__std_basic_string_char___double_::__swap_25_4(
                    LvalueRef::bind(this),
                    LvalueRef::bind(other),
                );
            }
        }
    }
    unsafe fn __swap_25_4(
        this: LvalueRef<Self>,
        other: LvalueRef<std_variant_int__A__B__std_basic_string_char___double_>,
    ) {
        let this = this.as_ptr() as *mut std_variant_int__A__B__std_basic_string_char___double_;
        let other = other.as_ptr() as *mut std_variant_int__A__B__std_basic_string_char___double_;
        {
            if ((*this).__base.__index as u64) == (4_u64) {
                swap(
                    ((__cpp2rust_alternative_61(LvalueRef::bind(&mut (*this).__base.__all)))
                        .as_ptr() as *mut f64)
                        .bind_lvalue(),
                    ((__cpp2rust_alternative_61(LvalueRef::bind(&mut (*other).__base.__all)))
                        .as_ptr() as *mut f64)
                        .bind_lvalue(),
                );
            } else {
                std_variant_int__A__B__std_basic_string_char___double_::__swap_25_5(
                    LvalueRef::bind(this),
                    LvalueRef::bind(other),
                );
            }
        }
    }
    unsafe fn __swap_25_5(
        this: LvalueRef<Self>,
        other: LvalueRef<std_variant_int__A__B__std_basic_string_char___double_>,
    ) {
        let this = this.as_ptr() as *mut std_variant_int__A__B__std_basic_string_char___double_;
        let other = other.as_ptr() as *mut std_variant_int__A__B__std_basic_string_char___double_;
        {}
    }
}
impl CopyAssignable for std_variant_int__A__B__std_basic_string_char___double_ {
    unsafe fn copy_assign(
        this: LvalueRef<Self>,
        other: LvalueRef<Const<std_variant_int__A__B__std_basic_string_char___double_>>,
    ) -> LvalueRef<std_variant_int__A__B__std_basic_string_char___double_> {
        let this = this.as_ptr() as *mut std_variant_int__A__B__std_basic_string_char___double_;
        let other = other.as_ptr() as *const std_variant_int__A__B__std_basic_string_char___double_;
        if ((*this).__base.__index as i32) == ((*other).__base.__index as i32) {
            std_variant_int__A__B__std_basic_string_char___double_::__assign_23_0(
                LvalueRef::bind(this),
                LvalueRef::bind(other),
            );
        } else {
            std_variant_int__A__B__std_basic_string_char___double_::__emplace_copy_22_0(
                LvalueRef::bind(this),
                LvalueRef::bind(other),
            );
        }
        return LvalueRef::bind(&mut (*this));
    }
}
impl MoveAssignable for std_variant_int__A__B__std_basic_string_char___double_ {
    unsafe fn move_assign(
        this: LvalueRef<Self>,
        other: RvalueRef<std_variant_int__A__B__std_basic_string_char___double_>,
    ) -> LvalueRef<std_variant_int__A__B__std_basic_string_char___double_> {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.as_ptr() as *mut std_variant_int__A__B__std_basic_string_char___double_;
        let other = other.as_ptr() as *mut std_variant_int__A__B__std_basic_string_char___double_;
        if ((*this).__base.__index as i32) == ((*other).__base.__index as i32) {
            std_variant_int__A__B__std_basic_string_char___double_::__assign_moved_24_0(
                LvalueRef::bind(this),
                LvalueRef::bind(other),
            );
        } else {
            std___cpp2rust_variant_storage_false__int__A__B__std_basic_string_char___double_::__reset ( LvalueRef::bind(&raw mut ( * this ) . __base ) , ) ;
            std_variant_int__A__B__std_basic_string_char___double_::__move_21_0(
                LvalueRef::bind(this),
                LvalueRef::bind(other),
            );
        }
        return LvalueRef::bind(&mut (*this));
    }
}
impl std_variant_std_monostate__T__std_unique_ptr_int__std_default_delete_int___ {
    pub unsafe fn construct_1(this: *mut Self) {
        std___cpp2rust_variant_storage_false__std_monostate__T__std_unique_ptr_int__std_default_delete_int___::constructor_2_1(&raw mut (*this).__base,  *std::cell::LazyCell::force_mut(&mut *&raw mut in_place_index_0)  ) ;
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
    }
}
static mut __trivial_68: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { (true) && ((false) && (false)) });
static mut __copies_72: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { (true) && ((true) && (false)) });
static mut __moves_76: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { (true) && ((true) && (true)) });
static mut __copy_assigns_80: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { (false) && ((true) && ((true) && (false))) });
static mut __move_assigns_84: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { (true) && ((true) && ((true) && (true))) });
#[repr(C)]
#[derive(TypeTraits, CppRecord, Destructible)]
pub struct std_variant_std_monostate__T__std_unique_ptr_int__std_default_delete_int___ { pub __base : std___cpp2rust_variant_storage_false__std_monostate__T__std_unique_ptr_int__std_default_delete_int___ , }
impl std_variant_std_monostate__T__std_unique_ptr_int__std_default_delete_int___ {
    pub unsafe fn constructor_3(
        this: *mut Self,
        other: RvalueRef<
            std_variant_std_monostate__T__std_unique_ptr_int__std_default_delete_int___,
        >,
    ) {
        let other = other.as_ptr()
            as *mut std_variant_std_monostate__T__std_unique_ptr_int__std_default_delete_int___;
        std___cpp2rust_variant_storage_false__std_monostate__T__std_unique_ptr_int__std_default_delete_int___::constructor_1(&raw mut (*this).__base) ;
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
        std_variant_std_monostate__T__std_unique_ptr_int__std_default_delete_int___::__move_21_0(
            LvalueRef::bind(this),
            LvalueRef::bind(other),
        );
    }
    pub unsafe fn valueless_by_exception(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.as_ptr()
            as *const std_variant_std_monostate__T__std_unique_ptr_int__std_default_delete_int___;
        return ((*this).__base.__index as i32) == (((18446744073709551615 as usize) as u8) as i32);
    }
    pub unsafe fn index(this: LvalueRef<Const<Self>>) -> usize {
        let this = this.as_ptr()
            as *const std_variant_std_monostate__T__std_unique_ptr_int__std_default_delete_int___;
        return if std_variant_std_monostate__T__std_unique_ptr_int__std_default_delete_int___::valueless_by_exception ( LvalueRef::bind(this ) , ) {  18446744073709551615 as usize   } else {   ( * this ) . __base . __index as usize   } ;
    }
    pub unsafe fn operator_assign_11_class_std_unique_ptr_int__0_2_0(
        this: LvalueRef<Self>,
        value: RvalueRef<std_unique_ptr_int__std_default_delete_int__>,
    ) -> LvalueRef<std_variant_std_monostate__T__std_unique_ptr_int__std_default_delete_int___>
    {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.as_ptr()
            as *mut std_variant_std_monostate__T__std_unique_ptr_int__std_default_delete_int___;
        let value = value.as_ptr() as *mut std_unique_ptr_int__std_default_delete_int__;
        if ((*this).__base.__index as u64) == (2_u64) {
            assign!(
                (*((__cpp2rust_alternative_88(LvalueRef::bind(&mut (*this).__base.__all),)).as_ptr()
                    as *mut std_unique_ptr_int__std_default_delete_int__)) = RvalueRef(*value)
            );
        } else {
            std_variant_std_monostate__T__std_unique_ptr_int__std_default_delete_int___::emplace_12_2_class_std_unique_ptr_int__0 ( LvalueRef::bind(this ) , RvalueRef ::bind ( value ) , ) ;
        }
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn emplace_12_1_int_0(this: LvalueRef<Self>, args: RvalueRef<i32>) -> LvalueRef<T> {
        let this = this.as_ptr()
            as *mut std_variant_std_monostate__T__std_unique_ptr_int__std_default_delete_int___;
        let args = args.as_ptr() as *mut i32;
        {
            std___cpp2rust_variant_storage_false__std_monostate__T__std_unique_ptr_int__std_default_delete_int___::__reset ( LvalueRef::bind(&raw mut ( * this ) . __base ) , ) ;
            std_variant_std_monostate__T__std_unique_ptr_int__std_default_delete_int___::__construct_19_1_int ( LvalueRef::bind(this ) , RvalueRef ::bind ( args ) , ) ;
        }
        return LvalueRef::bind(
            (__cpp2rust_alternative_89(LvalueRef::bind(&mut (*this).__base.__all))).as_ptr()
                as *mut T,
        );
    }
    pub unsafe fn emplace_12_2_class_std_unique_ptr_int__0(
        this: LvalueRef<Self>,
        args: RvalueRef<std_unique_ptr_int__std_default_delete_int__>,
    ) -> LvalueRef<std_unique_ptr_int__std_default_delete_int__> {
        let this = this.as_ptr()
            as *mut std_variant_std_monostate__T__std_unique_ptr_int__std_default_delete_int___;
        let args = args.as_ptr() as *mut std_unique_ptr_int__std_default_delete_int__;
        {
            std___cpp2rust_variant_storage_false__std_monostate__T__std_unique_ptr_int__std_default_delete_int___::__reset ( LvalueRef::bind(&raw mut ( * this ) . __base ) , ) ;
            std_variant_std_monostate__T__std_unique_ptr_int__std_default_delete_int___::__construct_19_2_class_std_unique_ptr_int_ ( LvalueRef::bind(this ) , RvalueRef ::bind ( args ) , ) ;
        }
        return LvalueRef::bind(
            (__cpp2rust_alternative_88(LvalueRef::bind(&mut (*this).__base.__all))).as_ptr()
                as *mut std_unique_ptr_int__std_default_delete_int__,
        );
    }
    unsafe fn __construct_19_1_int(this: LvalueRef<Self>, args: RvalueRef<i32>) {
        let this = this.as_ptr()
            as *mut std_variant_std_monostate__T__std_unique_ptr_int__std_default_delete_int___;
        let args = args.as_ptr() as *mut i32;
        __cpp2rust_construct_22(
            LvalueRef::bind(
                (__cpp2rust_alternative_89(LvalueRef::bind(&mut (*this).__base.__all))).as_ptr()
                    as *mut T,
            ),
            RvalueRef::bind(args),
        );
        (*this).__base.__index = 1_u64 as u8;
    }
    unsafe fn __construct_19_2_class_std_unique_ptr_int_(
        this: LvalueRef<Self>,
        args: RvalueRef<std_unique_ptr_int__std_default_delete_int__>,
    ) {
        let this = this.as_ptr()
            as *mut std_variant_std_monostate__T__std_unique_ptr_int__std_default_delete_int___;
        let args = args.as_ptr() as *mut std_unique_ptr_int__std_default_delete_int__;
        __cpp2rust_construct_23(
            LvalueRef::bind(
                (__cpp2rust_alternative_88(LvalueRef::bind(&mut (*this).__base.__all))).as_ptr()
                    as *mut std_unique_ptr_int__std_default_delete_int__,
            ),
            RvalueRef::bind(args),
        );
        (*this).__base.__index = 2_u64 as u8;
    }
    unsafe fn __construct_19_0_struct_std_monostate(
        this: LvalueRef<Self>,
        args: RvalueRef<std_monostate>,
    ) {
        let this = this.as_ptr()
            as *mut std_variant_std_monostate__T__std_unique_ptr_int__std_default_delete_int___;
        let args = args.as_ptr() as *mut std_monostate;
        __cpp2rust_construct_24(
            LvalueRef::bind(
                (__cpp2rust_alternative_90(LvalueRef::bind(&mut (*this).__base.__all))).as_ptr()
                    as *mut std_monostate,
            ),
            RvalueRef::bind(args),
        );
        (*this).__base.__index = 0_u64 as u8;
    }
    unsafe fn __construct_19_1_struct_T(this: LvalueRef<Self>, args: RvalueRef<T>) {
        let this = this.as_ptr()
            as *mut std_variant_std_monostate__T__std_unique_ptr_int__std_default_delete_int___;
        let args = args.as_ptr() as *mut T;
        __cpp2rust_construct_25(
            LvalueRef::bind(
                (__cpp2rust_alternative_89(LvalueRef::bind(&mut (*this).__base.__all))).as_ptr()
                    as *mut T,
            ),
            RvalueRef::bind(args),
        );
        (*this).__base.__index = 1_u64 as u8;
    }
    unsafe fn __move_21_0(
        this: LvalueRef<Self>,
        other: LvalueRef<
            std_variant_std_monostate__T__std_unique_ptr_int__std_default_delete_int___,
        >,
    ) {
        let this = this.as_ptr()
            as *mut std_variant_std_monostate__T__std_unique_ptr_int__std_default_delete_int___;
        let other = other.as_ptr()
            as *mut std_variant_std_monostate__T__std_unique_ptr_int__std_default_delete_int___;
        {
            if ((*other).__base.__index as u64) == (0_u64) {
                std_variant_std_monostate__T__std_unique_ptr_int__std_default_delete_int___::__construct_19_0_struct_std_monostate ( LvalueRef::bind(this ) , RvalueRef ::bind (  (__cpp2rust_alternative_90 ( LvalueRef ::bind ( & mut ( * other ) . __base . __all ) , ) ).as_ptr() as *mut std_monostate   ) , ) ;
            } else {
                std_variant_std_monostate__T__std_unique_ptr_int__std_default_delete_int___::__move_21_1 ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
            }
        }
    }
    unsafe fn __move_21_1(
        this: LvalueRef<Self>,
        other: LvalueRef<
            std_variant_std_monostate__T__std_unique_ptr_int__std_default_delete_int___,
        >,
    ) {
        let this = this.as_ptr()
            as *mut std_variant_std_monostate__T__std_unique_ptr_int__std_default_delete_int___;
        let other = other.as_ptr()
            as *mut std_variant_std_monostate__T__std_unique_ptr_int__std_default_delete_int___;
        {
            if ((*other).__base.__index as u64) == (1_u64) {
                std_variant_std_monostate__T__std_unique_ptr_int__std_default_delete_int___::__construct_19_1_struct_T ( LvalueRef::bind(this ) , RvalueRef ::bind (  (__cpp2rust_alternative_89 ( LvalueRef ::bind ( & mut ( * other ) . __base . __all ) , ) ).as_ptr() as *mut T   ) , ) ;
            } else {
                std_variant_std_monostate__T__std_unique_ptr_int__std_default_delete_int___::__move_21_2 ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
            }
        }
    }
    unsafe fn __move_21_2(
        this: LvalueRef<Self>,
        other: LvalueRef<
            std_variant_std_monostate__T__std_unique_ptr_int__std_default_delete_int___,
        >,
    ) {
        let this = this.as_ptr()
            as *mut std_variant_std_monostate__T__std_unique_ptr_int__std_default_delete_int___;
        let other = other.as_ptr()
            as *mut std_variant_std_monostate__T__std_unique_ptr_int__std_default_delete_int___;
        {
            if ((*other).__base.__index as u64) == (2_u64) {
                std_variant_std_monostate__T__std_unique_ptr_int__std_default_delete_int___::__construct_19_2_class_std_unique_ptr_int_ ( LvalueRef::bind(this ) , RvalueRef ::bind (  (__cpp2rust_alternative_88 ( LvalueRef ::bind ( & mut ( * other ) . __base . __all ) , ) ).as_ptr() as *mut std_unique_ptr_int__std_default_delete_int__   ) , ) ;
            } else {
                std_variant_std_monostate__T__std_unique_ptr_int__std_default_delete_int___::__move_21_3 ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
            }
        }
    }
    unsafe fn __move_21_3(
        this: LvalueRef<Self>,
        other: LvalueRef<
            std_variant_std_monostate__T__std_unique_ptr_int__std_default_delete_int___,
        >,
    ) {
        let this = this.as_ptr()
            as *mut std_variant_std_monostate__T__std_unique_ptr_int__std_default_delete_int___;
        let other = other.as_ptr()
            as *mut std_variant_std_monostate__T__std_unique_ptr_int__std_default_delete_int___;
        {}
    }
}
static mut __trivial_91: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { (true) && (true) });
static mut __copies_93: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { (true) && (true) });
static mut __moves_95: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { (true) && (true) });
static mut __copy_assigns_97: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { (true) && ((true) && (true)) });
static mut __move_assigns_99: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { (true) && ((true) && (true)) });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_variant_int__char_ {
    pub __base: std___cpp2rust_variant_storage_true__int__char_,
}
impl std_variant_int__char_ {}
pub static mut variant_size_v_101: std::cell::LazyCell<usize> =
    std::cell::LazyCell::new(|| unsafe { (5 as u64) as usize });
pub unsafe fn __cpp2rust_index_among_103() -> usize {
    {
        return (1_usize).wrapping_add(__cpp2rust_index_among_104() as usize);
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_index_among_104() -> usize {
    {
        return 0_usize;
    }
    panic!("ub: non-void function does not return a value")
}
pub static mut __cpp2rust_moves_into_variant_105: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { false });
pub static mut __cpp2rust_moves_into_variant_107: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { false });
pub static mut __cpp2rust_moves_into_variant_108: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { true });
pub static mut __cpp2rust_moves_into_variant_110: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { false });
pub static mut __cpp2rust_moves_into_variant_111: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { false });
pub static mut __cpp2rust_moves_into_variant_112: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { false });
pub static mut __cpp2rust_moves_into_variant_113: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { true });
pub static mut __cpp2rust_is_made_first_115: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe {
        (false)
            || ((((false) && ((::std::mem::size_of::<A>()) <= (256_usize))) || (false))
                && (true)
                && (((true) && (true))
                    && (((true) && (true))
                        && (((true) && (true)) && (((true) && (true)) && ((true) && (true)))))))
    });
pub static mut __cpp2rust_is_made_first_119: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe {
        (false)
            || ((((false) && ((::std::mem::size_of::<B>()) <= (256_usize))) || (false))
                && (true)
                && (((true) && (true))
                    && (((true) && (true))
                        && (((true) && (true)) && (((true) && (true)) && ((true) && (true)))))))
    });
pub static mut __cpp2rust_is_made_first_123: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe {
        (false)
            || ((((false) && ((::std::mem::size_of::<Vec<libc::c_char>>()) <= (256_usize)))
                || (true))
                && (true)
                && (((true) && (true))
                    && (((true) && (true))
                        && (((true) && (true)) && (((true) && (true)) && ((true) && (true)))))))
    });
pub static mut __cpp2rust_is_made_first_127: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe {
        (true)
            || ((((true) && ((::std::mem::size_of::<f64>()) <= (256_usize))) || (false))
                && (true)
                && (((true) && (true))
                    && (((true) && (true))
                        && (((true) && (true)) && (((true) && (true)) && ((true) && (true)))))))
    });
pub static mut __cpp2rust_is_made_first_131: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe {
        (true)
            || ((((true) && ((::std::mem::size_of::<i32>()) <= (256_usize))) || (false))
                && (true)
                && (((true) && (true))
                    && (((true) && (true))
                        && (((true) && (true)) && (((true) && (true)) && ((true) && (true)))))))
    });
pub static mut __cpp2rust_is_made_first_135: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe {
        (false)
            || ((((false) && ((::std::mem::size_of::<T>()) <= (256_usize))) || (false))
                && (false)
                && (((true) && (true)) && (((true) && (true)) && ((true) && (true)))))
    });
pub static mut __cpp2rust_is_made_first_139: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe {
        (false)
            || ((((false)
                && ((::std::mem::size_of::<std_unique_ptr_int__std_default_delete_int__>())
                    <= (256_usize)))
                || (true))
                && (true)
                && (((true) && (true)) && (((true) && (true)) && ((true) && (true)))))
    });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_unusable {
    __empty: EmptyObject,
}
impl std___cpp2rust_unusable {}
pub static mut __cpp2rust_is_trivial_alternative_33: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { (true) && (true) && (true) && (true) && (true) });
pub static mut __cpp2rust_is_trivial_alternative_32: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { (false) && (false) && (false) && (false) && (false) });
pub static mut __cpp2rust_is_trivial_alternative_31: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { (false) && (false) && (false) && (false) && (false) });
pub static mut __cpp2rust_is_trivial_alternative_30: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { (false) && (false) && (false) && (false) && (false) });
pub static mut __cpp2rust_is_trivial_alternative_29: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { (true) && (true) && (true) && (true) && (true) });
pub static mut __cpp2rust_is_trivial_alternative_71: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { (false) && (false) && (false) && (false) && (false) });
pub static mut __cpp2rust_is_trivial_alternative_70: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { (false) && (false) && (true) && (true) && (true) });
pub static mut __cpp2rust_is_trivial_alternative_69: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { (true) && (true) && (true) && (true) && (true) });
pub static mut __cpp2rust_is_trivial_alternative_92: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { (true) && (true) && (true) && (true) && (true) });
impl std___cpp2rust_union_false__int__A__B__std_basic_string_char___double_ {
    pub unsafe fn construct_1(this: *mut Self, mut _a0: std_in_place_index_t_0_) {
        this.write(
            std___cpp2rust_union_false__int__A__B__std_basic_string_char___double_ { first: 0_i32 },
        );
    }
}
impl std___cpp2rust_union_false__int__A__B__std_basic_string_char___double_ {
    pub unsafe fn construct_2(
        this: *mut Self,
        mut _a0: std_in_place_index_t_0_,
        args: RvalueRef<i32>,
    ) {
        let args = args.as_ptr() as *mut i32;
        this.write(
            std___cpp2rust_union_false__int__A__B__std_basic_string_char___double_ {
                first: (*args),
            },
        );
    }
}
impl std___cpp2rust_union_false__int__A__B__std_basic_string_char___double_ {
    pub unsafe fn construct_3(
        this: *mut Self,
        mut _a0: std_in_place_index_t_1_,
        args: RvalueRef<A>,
    ) {
        let args = args.as_ptr() as *mut A;
        this.write(unsafe { std::mem::zeroed() });
        std___cpp2rust_union_false__A__B__std_basic_string_char___double_::construct_1(
            (&raw const (*this).rest)
                .cast_mut()
                .cast::<std___cpp2rust_union_false__A__B__std_basic_string_char___double_>(),
            *std::cell::LazyCell::force_mut(&mut *&raw mut in_place_index_0),
            RvalueRef::bind(args),
        );
    }
}
impl std___cpp2rust_union_false__int__A__B__std_basic_string_char___double_ {
    pub unsafe fn construct_4(
        this: *mut Self,
        mut _a0: std_in_place_index_t_3_,
        args: RvalueRef<Vec<libc::c_char>>,
    ) {
        let args = args.as_ptr() as *mut Vec<libc::c_char>;
        this.write(unsafe { std::mem::zeroed() });
        std___cpp2rust_union_false__A__B__std_basic_string_char___double_::construct_2(
            (&raw const (*this).rest)
                .cast_mut()
                .cast::<std___cpp2rust_union_false__A__B__std_basic_string_char___double_>(),
            *std::cell::LazyCell::force_mut(&mut *&raw mut in_place_index_3),
            RvalueRef::bind(args),
        );
    }
}
impl std___cpp2rust_union_false__int__A__B__std_basic_string_char___double_ {
    pub unsafe fn construct_5(
        this: *mut Self,
        mut _a0: std_in_place_index_t_2_,
        args: RvalueRef<B>,
    ) {
        let args = args.as_ptr() as *mut B;
        this.write(unsafe { std::mem::zeroed() });
        std___cpp2rust_union_false__A__B__std_basic_string_char___double_::construct_3(
            (&raw const (*this).rest)
                .cast_mut()
                .cast::<std___cpp2rust_union_false__A__B__std_basic_string_char___double_>(),
            *std::cell::LazyCell::force_mut(&mut *&raw mut in_place_index_1),
            RvalueRef::bind(args),
        );
    }
}
impl std___cpp2rust_union_false__int__A__B__std_basic_string_char___double_ {
    pub unsafe fn construct_6(
        this: *mut Self,
        mut _a0: std_in_place_index_t_4_,
        args: RvalueRef<f64>,
    ) {
        let args = args.as_ptr() as *mut f64;
        this.write(unsafe { std::mem::zeroed() });
        std___cpp2rust_union_false__A__B__std_basic_string_char___double_::construct_4(
            (&raw const (*this).rest)
                .cast_mut()
                .cast::<std___cpp2rust_union_false__A__B__std_basic_string_char___double_>(),
            *std::cell::LazyCell::force_mut(&mut *&raw mut in_place_index_2),
            RvalueRef::bind(args),
        );
    }
}
#[repr(C)]
#[derive(TypeTraits, CppRecord)]
pub union std___cpp2rust_union_false__int__A__B__std_basic_string_char___double_ {
    pub none: libc::c_char,
    pub first: i32,
    pub rest:
        ::std::mem::ManuallyDrop<std___cpp2rust_union_false__A__B__std_basic_string_char___double_>,
}
impl std___cpp2rust_union_false__int__A__B__std_basic_string_char___double_ {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(
            std___cpp2rust_union_false__int__A__B__std_basic_string_char___double_ {
                none: (0 as libc::c_char),
            },
        );
    }
}
impl Destructible for std___cpp2rust_union_false__int__A__B__std_basic_string_char___double_ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = this.as_ptr()
            as *mut std___cpp2rust_union_false__int__A__B__std_basic_string_char___double_;
    }
}
impl std___cpp2rust_union_false__A__B__std_basic_string_char___double_ {
    pub unsafe fn construct_1(
        this: *mut Self,
        mut _a0: std_in_place_index_t_0_,
        args: RvalueRef<A>,
    ) {
        let args = args.as_ptr() as *mut A;
        this.write(unsafe { std::mem::zeroed() });
        A::constructor_3(
            (&raw const (*this).first).cast_mut().cast::<A>(),
            RvalueRef::bind(args),
        );
    }
}
impl std___cpp2rust_union_false__A__B__std_basic_string_char___double_ {
    pub unsafe fn construct_2(
        this: *mut Self,
        mut _a0: std_in_place_index_t_2_,
        args: RvalueRef<Vec<libc::c_char>>,
    ) {
        let args = args.as_ptr() as *mut Vec<libc::c_char>;
        this.write(unsafe { std::mem::zeroed() });
        std___cpp2rust_union_false__B__std_basic_string_char___double_::construct_1(
            (&raw const (*this).rest)
                .cast_mut()
                .cast::<std___cpp2rust_union_false__B__std_basic_string_char___double_>(),
            *std::cell::LazyCell::force_mut(&mut *&raw mut in_place_index_1),
            RvalueRef::bind(args),
        );
    }
}
impl std___cpp2rust_union_false__A__B__std_basic_string_char___double_ {
    pub unsafe fn construct_3(
        this: *mut Self,
        mut _a0: std_in_place_index_t_1_,
        args: RvalueRef<B>,
    ) {
        let args = args.as_ptr() as *mut B;
        this.write(unsafe { std::mem::zeroed() });
        std___cpp2rust_union_false__B__std_basic_string_char___double_::construct_2(
            (&raw const (*this).rest)
                .cast_mut()
                .cast::<std___cpp2rust_union_false__B__std_basic_string_char___double_>(),
            *std::cell::LazyCell::force_mut(&mut *&raw mut in_place_index_0),
            RvalueRef::bind(args),
        );
    }
}
impl std___cpp2rust_union_false__A__B__std_basic_string_char___double_ {
    pub unsafe fn construct_4(
        this: *mut Self,
        mut _a0: std_in_place_index_t_3_,
        args: RvalueRef<f64>,
    ) {
        let args = args.as_ptr() as *mut f64;
        this.write(unsafe { std::mem::zeroed() });
        std___cpp2rust_union_false__B__std_basic_string_char___double_::construct_3(
            (&raw const (*this).rest)
                .cast_mut()
                .cast::<std___cpp2rust_union_false__B__std_basic_string_char___double_>(),
            *std::cell::LazyCell::force_mut(&mut *&raw mut in_place_index_3),
            RvalueRef::bind(args),
        );
    }
}
#[repr(C)]
#[derive(TypeTraits, CppRecord)]
pub union std___cpp2rust_union_false__A__B__std_basic_string_char___double_ {
    pub none: libc::c_char,
    pub first: ::std::mem::ManuallyDrop<A>,
    pub rest:
        ::std::mem::ManuallyDrop<std___cpp2rust_union_false__B__std_basic_string_char___double_>,
}
impl std___cpp2rust_union_false__A__B__std_basic_string_char___double_ {}
impl Destructible for std___cpp2rust_union_false__A__B__std_basic_string_char___double_ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this =
            this.as_ptr() as *mut std___cpp2rust_union_false__A__B__std_basic_string_char___double_;
    }
}
impl std___cpp2rust_union_false__B__std_basic_string_char___double_ {
    pub unsafe fn construct_2(
        this: *mut Self,
        mut _a0: std_in_place_index_t_0_,
        args: RvalueRef<B>,
    ) {
        let args = args.as_ptr() as *mut B;
        this.write(unsafe { std::mem::zeroed() });
        B::constructor_3(
            (&raw const (*this).first).cast_mut().cast::<B>(),
            RvalueRef::bind(args),
        );
    }
}
impl std___cpp2rust_union_false__B__std_basic_string_char___double_ {
    pub unsafe fn construct_1(
        this: *mut Self,
        mut _a0: std_in_place_index_t_1_,
        args: RvalueRef<Vec<libc::c_char>>,
    ) {
        let args = args.as_ptr() as *mut Vec<libc::c_char>;
        this.write(unsafe { std::mem::zeroed() });
        std___cpp2rust_union_false__std_basic_string_char___double_::construct_1(
            (&raw const (*this).rest)
                .cast_mut()
                .cast::<std___cpp2rust_union_false__std_basic_string_char___double_>(),
            *std::cell::LazyCell::force_mut(&mut *&raw mut in_place_index_0),
            RvalueRef::bind(args),
        );
    }
}
impl std___cpp2rust_union_false__B__std_basic_string_char___double_ {
    pub unsafe fn construct_3(
        this: *mut Self,
        mut _a0: std_in_place_index_t_2_,
        args: RvalueRef<f64>,
    ) {
        let args = args.as_ptr() as *mut f64;
        this.write(unsafe { std::mem::zeroed() });
        std___cpp2rust_union_false__std_basic_string_char___double_::construct_2(
            (&raw const (*this).rest)
                .cast_mut()
                .cast::<std___cpp2rust_union_false__std_basic_string_char___double_>(),
            *std::cell::LazyCell::force_mut(&mut *&raw mut in_place_index_1),
            RvalueRef::bind(args),
        );
    }
}
#[repr(C)]
#[derive(TypeTraits, CppRecord)]
pub union std___cpp2rust_union_false__B__std_basic_string_char___double_ {
    pub none: libc::c_char,
    pub first: ::std::mem::ManuallyDrop<B>,
    pub rest: ::std::mem::ManuallyDrop<std___cpp2rust_union_false__std_basic_string_char___double_>,
}
impl std___cpp2rust_union_false__B__std_basic_string_char___double_ {}
impl Destructible for std___cpp2rust_union_false__B__std_basic_string_char___double_ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this =
            this.as_ptr() as *mut std___cpp2rust_union_false__B__std_basic_string_char___double_;
    }
}
impl std___cpp2rust_union_false__std_basic_string_char___double_ {
    pub unsafe fn construct_1(
        this: *mut Self,
        mut _a0: std_in_place_index_t_0_,
        args: RvalueRef<Vec<libc::c_char>>,
    ) {
        let args = args.as_ptr() as *mut Vec<libc::c_char>;
        this.write(
            std___cpp2rust_union_false__std_basic_string_char___double_ {
                first: ::std::mem::ManuallyDrop::new(std::mem::replace(&mut (*args), vec![0])),
            },
        );
    }
}
impl std___cpp2rust_union_false__std_basic_string_char___double_ {
    pub unsafe fn construct_2(
        this: *mut Self,
        mut _a0: std_in_place_index_t_1_,
        args: RvalueRef<f64>,
    ) {
        let args = args.as_ptr() as *mut f64;
        this.write(unsafe { std::mem::zeroed() });
        std___cpp2rust_union_false__double_::construct_1(
            (&raw const (*this).rest)
                .cast_mut()
                .cast::<std___cpp2rust_union_false__double_>(),
            *std::cell::LazyCell::force_mut(&mut *&raw mut in_place_index_0),
            RvalueRef::bind(args),
        );
    }
}
#[repr(C)]
#[derive(TypeTraits, CppRecord)]
pub union std___cpp2rust_union_false__std_basic_string_char___double_ {
    pub none: libc::c_char,
    pub first: ::std::mem::ManuallyDrop<Vec<libc::c_char>>,
    pub rest: ::std::mem::ManuallyDrop<std___cpp2rust_union_false__double_>,
}
impl std___cpp2rust_union_false__std_basic_string_char___double_ {}
impl Destructible for std___cpp2rust_union_false__std_basic_string_char___double_ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this =
            this.as_ptr() as *mut std___cpp2rust_union_false__std_basic_string_char___double_;
    }
}
impl std___cpp2rust_union_false__double_ {
    pub unsafe fn construct_1(
        this: *mut Self,
        mut _a0: std_in_place_index_t_0_,
        args: RvalueRef<f64>,
    ) {
        let args = args.as_ptr() as *mut f64;
        this.write(std___cpp2rust_union_false__double_ { first: (*args) });
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
pub union std___cpp2rust_union_false__double_ {
    pub none: libc::c_char,
    pub first: f64,
    pub rest: std___cpp2rust_union_false_,
}
impl std___cpp2rust_union_false__double_ {}
impl Destructible for std___cpp2rust_union_false__double_ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std___cpp2rust_union_false__double_;
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub union std___cpp2rust_union_false_ {
    __empty: u8,
}
impl std___cpp2rust_union_false__std_monostate__T__std_unique_ptr_int__std_default_delete_int___ {
    pub unsafe fn construct_1(this: *mut Self, mut _a0: std_in_place_index_t_0_) {
        this.write(std___cpp2rust_union_false__std_monostate__T__std_unique_ptr_int__std_default_delete_int___ { first : <std_monostate >::default() } );
    }
}
#[repr(C)]
#[derive(TypeTraits, CppRecord)]
pub union std___cpp2rust_union_false__std_monostate__T__std_unique_ptr_int__std_default_delete_int___
{
    pub none: libc::c_char,
    pub first: std_monostate,
    pub rest: ::std::mem::ManuallyDrop<
        std___cpp2rust_union_false__T__std_unique_ptr_int__std_default_delete_int___,
    >,
}
impl std___cpp2rust_union_false__std_monostate__T__std_unique_ptr_int__std_default_delete_int___ {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(std___cpp2rust_union_false__std_monostate__T__std_unique_ptr_int__std_default_delete_int___ { none : (0 as libc::c_char) } );
    }
}
impl Destructible
    for std___cpp2rust_union_false__std_monostate__T__std_unique_ptr_int__std_default_delete_int___
{
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this =  this.as_ptr() as *mut std___cpp2rust_union_false__std_monostate__T__std_unique_ptr_int__std_default_delete_int___  ;
    }
}
#[repr(C)]
#[derive(TypeTraits, CppRecord)]
pub union std___cpp2rust_union_false__T__std_unique_ptr_int__std_default_delete_int___ {
    pub none: libc::c_char,
    pub first: ::std::mem::ManuallyDrop<T>,
    pub rest: ::std::mem::ManuallyDrop<
        std___cpp2rust_union_false__std_unique_ptr_int__std_default_delete_int___,
    >,
}
impl std___cpp2rust_union_false__T__std_unique_ptr_int__std_default_delete_int___ {}
#[repr(C)]
#[derive(TypeTraits, CppRecord)]
pub union std___cpp2rust_union_false__std_unique_ptr_int__std_default_delete_int___ {
    pub none: libc::c_char,
    pub first: ::std::mem::ManuallyDrop<std_unique_ptr_int__std_default_delete_int__>,
    pub rest: std___cpp2rust_union_false_,
}
impl std___cpp2rust_union_false__std_unique_ptr_int__std_default_delete_int___ {}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub union std___cpp2rust_union_true__int__char_ {
    pub none: libc::c_char,
    pub first: i32,
    pub rest: std___cpp2rust_union_true__char_,
}
impl std___cpp2rust_union_true__int__char_ {}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub union std___cpp2rust_union_true__char_ {
    pub none: libc::c_char,
    pub first: libc::c_char,
    pub rest: std___cpp2rust_union_true_,
}
impl std___cpp2rust_union_true__char_ {}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub union std___cpp2rust_union_true_ {
    __empty: u8,
}
pub unsafe fn __cpp2rust_alternative_67(
    all: LvalueRef<Const<std___cpp2rust_union_false__int__A__B__std_basic_string_char___double_>>,
) -> LvalueRef<Const<f64>> {
    let all = all.as_ptr()
        as *const std___cpp2rust_union_false__int__A__B__std_basic_string_char___double_;
    {
        return LvalueRef::bind(
            (__cpp2rust_alternative_188(LvalueRef::bind(
                &(*(&raw const (*all).rest)
                    .cast_mut()
                    .cast::<std___cpp2rust_union_false__A__B__std_basic_string_char___double_>()),
            )))
            .as_ptr() as *const f64,
        );
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_alternative_188(
    all: LvalueRef<Const<std___cpp2rust_union_false__A__B__std_basic_string_char___double_>>,
) -> LvalueRef<Const<f64>> {
    let all =
        all.as_ptr() as *const std___cpp2rust_union_false__A__B__std_basic_string_char___double_;
    {
        return LvalueRef::bind(
            (__cpp2rust_alternative_189(LvalueRef::bind(
                &(*(&raw const (*all).rest)
                    .cast_mut()
                    .cast::<std___cpp2rust_union_false__B__std_basic_string_char___double_>()),
            )))
            .as_ptr() as *const f64,
        );
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_alternative_189(
    all: LvalueRef<Const<std___cpp2rust_union_false__B__std_basic_string_char___double_>>,
) -> LvalueRef<Const<f64>> {
    let all = all.as_ptr() as *const std___cpp2rust_union_false__B__std_basic_string_char___double_;
    {
        return LvalueRef::bind(
            (__cpp2rust_alternative_190(LvalueRef::bind(
                &(*(&raw const (*all).rest)
                    .cast_mut()
                    .cast::<std___cpp2rust_union_false__std_basic_string_char___double_>()),
            )))
            .as_ptr() as *const f64,
        );
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_alternative_190(
    all: LvalueRef<Const<std___cpp2rust_union_false__std_basic_string_char___double_>>,
) -> LvalueRef<Const<f64>> {
    let all = all.as_ptr() as *const std___cpp2rust_union_false__std_basic_string_char___double_;
    {
        return LvalueRef::bind(
            (__cpp2rust_alternative_191(LvalueRef::bind(
                &(*(&raw const (*all).rest)
                    .cast_mut()
                    .cast::<std___cpp2rust_union_false__double_>()),
            )))
            .as_ptr() as *const f64,
        );
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_alternative_191(
    all: LvalueRef<Const<std___cpp2rust_union_false__double_>>,
) -> LvalueRef<Const<f64>> {
    let all = all.as_ptr() as *const std___cpp2rust_union_false__double_;
    {
        return LvalueRef::bind(&(*all).first);
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_alternative_66(
    all: LvalueRef<Const<std___cpp2rust_union_false__int__A__B__std_basic_string_char___double_>>,
) -> LvalueRef<Const<Vec<libc::c_char>>> {
    let all = all.as_ptr()
        as *const std___cpp2rust_union_false__int__A__B__std_basic_string_char___double_;
    {
        return LvalueRef::bind(
            (__cpp2rust_alternative_192(LvalueRef::bind(
                &(*(&raw const (*all).rest)
                    .cast_mut()
                    .cast::<std___cpp2rust_union_false__A__B__std_basic_string_char___double_>()),
            )))
            .as_ptr() as *const Vec<libc::c_char>,
        );
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_alternative_192(
    all: LvalueRef<Const<std___cpp2rust_union_false__A__B__std_basic_string_char___double_>>,
) -> LvalueRef<Const<Vec<libc::c_char>>> {
    let all =
        all.as_ptr() as *const std___cpp2rust_union_false__A__B__std_basic_string_char___double_;
    {
        return LvalueRef::bind(
            (__cpp2rust_alternative_193(LvalueRef::bind(
                &(*(&raw const (*all).rest)
                    .cast_mut()
                    .cast::<std___cpp2rust_union_false__B__std_basic_string_char___double_>()),
            )))
            .as_ptr() as *const Vec<libc::c_char>,
        );
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_alternative_193(
    all: LvalueRef<Const<std___cpp2rust_union_false__B__std_basic_string_char___double_>>,
) -> LvalueRef<Const<Vec<libc::c_char>>> {
    let all = all.as_ptr() as *const std___cpp2rust_union_false__B__std_basic_string_char___double_;
    {
        return LvalueRef::bind(
            (__cpp2rust_alternative_194(LvalueRef::bind(
                &(*(&raw const (*all).rest)
                    .cast_mut()
                    .cast::<std___cpp2rust_union_false__std_basic_string_char___double_>()),
            )))
            .as_ptr() as *const Vec<libc::c_char>,
        );
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_alternative_194(
    all: LvalueRef<Const<std___cpp2rust_union_false__std_basic_string_char___double_>>,
) -> LvalueRef<Const<Vec<libc::c_char>>> {
    let all = all.as_ptr() as *const std___cpp2rust_union_false__std_basic_string_char___double_;
    {
        return LvalueRef::bind(
            &(*(&raw const (*all).first)
                .cast_mut()
                .cast::<Vec<libc::c_char>>()),
        );
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_alternative_65(
    all: LvalueRef<Const<std___cpp2rust_union_false__int__A__B__std_basic_string_char___double_>>,
) -> LvalueRef<Const<B>> {
    let all = all.as_ptr()
        as *const std___cpp2rust_union_false__int__A__B__std_basic_string_char___double_;
    {
        return LvalueRef::bind(
            (__cpp2rust_alternative_195(LvalueRef::bind(
                &(*(&raw const (*all).rest)
                    .cast_mut()
                    .cast::<std___cpp2rust_union_false__A__B__std_basic_string_char___double_>()),
            )))
            .as_ptr() as *const B,
        );
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_alternative_195(
    all: LvalueRef<Const<std___cpp2rust_union_false__A__B__std_basic_string_char___double_>>,
) -> LvalueRef<Const<B>> {
    let all =
        all.as_ptr() as *const std___cpp2rust_union_false__A__B__std_basic_string_char___double_;
    {
        return LvalueRef::bind(
            (__cpp2rust_alternative_196(LvalueRef::bind(
                &(*(&raw const (*all).rest)
                    .cast_mut()
                    .cast::<std___cpp2rust_union_false__B__std_basic_string_char___double_>()),
            )))
            .as_ptr() as *const B,
        );
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_alternative_196(
    all: LvalueRef<Const<std___cpp2rust_union_false__B__std_basic_string_char___double_>>,
) -> LvalueRef<Const<B>> {
    let all = all.as_ptr() as *const std___cpp2rust_union_false__B__std_basic_string_char___double_;
    {
        return LvalueRef::bind(&(*(&raw const (*all).first).cast_mut().cast::<B>()));
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_alternative_64(
    all: LvalueRef<Const<std___cpp2rust_union_false__int__A__B__std_basic_string_char___double_>>,
) -> LvalueRef<Const<A>> {
    let all = all.as_ptr()
        as *const std___cpp2rust_union_false__int__A__B__std_basic_string_char___double_;
    {
        return LvalueRef::bind(
            (__cpp2rust_alternative_197(LvalueRef::bind(
                &(*(&raw const (*all).rest)
                    .cast_mut()
                    .cast::<std___cpp2rust_union_false__A__B__std_basic_string_char___double_>()),
            )))
            .as_ptr() as *const A,
        );
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_alternative_197(
    all: LvalueRef<Const<std___cpp2rust_union_false__A__B__std_basic_string_char___double_>>,
) -> LvalueRef<Const<A>> {
    let all =
        all.as_ptr() as *const std___cpp2rust_union_false__A__B__std_basic_string_char___double_;
    {
        return LvalueRef::bind(&(*(&raw const (*all).first).cast_mut().cast::<A>()));
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_alternative_63(
    all: LvalueRef<Const<std___cpp2rust_union_false__int__A__B__std_basic_string_char___double_>>,
) -> LvalueRef<Const<i32>> {
    let all = all.as_ptr()
        as *const std___cpp2rust_union_false__int__A__B__std_basic_string_char___double_;
    {
        return LvalueRef::bind(&(*all).first);
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_alternative_58(
    all: LvalueRef<std___cpp2rust_union_false__int__A__B__std_basic_string_char___double_>,
) -> LvalueRef<A> {
    let all =
        all.as_ptr() as *mut std___cpp2rust_union_false__int__A__B__std_basic_string_char___double_;
    {
        return LvalueRef::bind(
            (__cpp2rust_alternative_198(LvalueRef::bind(
                &mut (*(&raw const (*all).rest)
                    .cast_mut()
                    .cast::<std___cpp2rust_union_false__A__B__std_basic_string_char___double_>(
                )),
            )))
            .as_ptr() as *mut A,
        );
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_alternative_198(
    all: LvalueRef<std___cpp2rust_union_false__A__B__std_basic_string_char___double_>,
) -> LvalueRef<A> {
    let all =
        all.as_ptr() as *mut std___cpp2rust_union_false__A__B__std_basic_string_char___double_;
    {
        return LvalueRef::bind(&mut (*(&raw const (*all).first).cast_mut().cast::<A>()));
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_alternative_88(
    all: LvalueRef<
        std___cpp2rust_union_false__std_monostate__T__std_unique_ptr_int__std_default_delete_int___,
    >,
) -> LvalueRef<std_unique_ptr_int__std_default_delete_int__> {
    let all =  all.as_ptr() as *mut std___cpp2rust_union_false__std_monostate__T__std_unique_ptr_int__std_default_delete_int___  ;
    {
        return LvalueRef ::bind (  (__cpp2rust_alternative_199 ( LvalueRef ::bind ( & mut (*(&raw const ( * all ) . rest ).cast_mut().cast::<std___cpp2rust_union_false__T__std_unique_ptr_int__std_default_delete_int___ >()) ) , ) ).as_ptr() as *mut std_unique_ptr_int__std_default_delete_int__   ) ;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_alternative_199(
    all: LvalueRef<std___cpp2rust_union_false__T__std_unique_ptr_int__std_default_delete_int___>,
) -> LvalueRef<std_unique_ptr_int__std_default_delete_int__> {
    let all = all.as_ptr()
        as *mut std___cpp2rust_union_false__T__std_unique_ptr_int__std_default_delete_int___;
    {
        return LvalueRef ::bind (  (__cpp2rust_alternative_200 ( LvalueRef ::bind ( & mut (*(&raw const ( * all ) . rest ).cast_mut().cast::<std___cpp2rust_union_false__std_unique_ptr_int__std_default_delete_int___ >()) ) , ) ).as_ptr() as *mut std_unique_ptr_int__std_default_delete_int__   ) ;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_alternative_200(
    all: LvalueRef<std___cpp2rust_union_false__std_unique_ptr_int__std_default_delete_int___>,
) -> LvalueRef<std_unique_ptr_int__std_default_delete_int__> {
    let all = all.as_ptr()
        as *mut std___cpp2rust_union_false__std_unique_ptr_int__std_default_delete_int___;
    {
        return LvalueRef::bind(
            &mut (*(&raw const (*all).first)
                .cast_mut()
                .cast::<std_unique_ptr_int__std_default_delete_int__>()),
        );
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_alternative_62(
    all: LvalueRef<std___cpp2rust_union_false__int__A__B__std_basic_string_char___double_>,
) -> LvalueRef<i32> {
    let all =
        all.as_ptr() as *mut std___cpp2rust_union_false__int__A__B__std_basic_string_char___double_;
    {
        return LvalueRef::bind(&mut (*all).first);
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_alternative_59(
    all: LvalueRef<std___cpp2rust_union_false__int__A__B__std_basic_string_char___double_>,
) -> LvalueRef<B> {
    let all =
        all.as_ptr() as *mut std___cpp2rust_union_false__int__A__B__std_basic_string_char___double_;
    {
        return LvalueRef::bind(
            (__cpp2rust_alternative_201(LvalueRef::bind(
                &mut (*(&raw const (*all).rest)
                    .cast_mut()
                    .cast::<std___cpp2rust_union_false__A__B__std_basic_string_char___double_>(
                )),
            )))
            .as_ptr() as *mut B,
        );
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_alternative_201(
    all: LvalueRef<std___cpp2rust_union_false__A__B__std_basic_string_char___double_>,
) -> LvalueRef<B> {
    let all =
        all.as_ptr() as *mut std___cpp2rust_union_false__A__B__std_basic_string_char___double_;
    {
        return LvalueRef::bind(
            (__cpp2rust_alternative_202(LvalueRef::bind(
                &mut (*(&raw const (*all).rest)
                    .cast_mut()
                    .cast::<std___cpp2rust_union_false__B__std_basic_string_char___double_>()),
            )))
            .as_ptr() as *mut B,
        );
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_alternative_202(
    all: LvalueRef<std___cpp2rust_union_false__B__std_basic_string_char___double_>,
) -> LvalueRef<B> {
    let all = all.as_ptr() as *mut std___cpp2rust_union_false__B__std_basic_string_char___double_;
    {
        return LvalueRef::bind(&mut (*(&raw const (*all).first).cast_mut().cast::<B>()));
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_alternative_60(
    all: LvalueRef<std___cpp2rust_union_false__int__A__B__std_basic_string_char___double_>,
) -> LvalueRef<Vec<libc::c_char>> {
    let all =
        all.as_ptr() as *mut std___cpp2rust_union_false__int__A__B__std_basic_string_char___double_;
    {
        return LvalueRef::bind(
            (__cpp2rust_alternative_203(LvalueRef::bind(
                &mut (*(&raw const (*all).rest)
                    .cast_mut()
                    .cast::<std___cpp2rust_union_false__A__B__std_basic_string_char___double_>(
                )),
            )))
            .as_ptr() as *mut Vec<libc::c_char>,
        );
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_alternative_203(
    all: LvalueRef<std___cpp2rust_union_false__A__B__std_basic_string_char___double_>,
) -> LvalueRef<Vec<libc::c_char>> {
    let all =
        all.as_ptr() as *mut std___cpp2rust_union_false__A__B__std_basic_string_char___double_;
    {
        return LvalueRef::bind(
            (__cpp2rust_alternative_204(LvalueRef::bind(
                &mut (*(&raw const (*all).rest)
                    .cast_mut()
                    .cast::<std___cpp2rust_union_false__B__std_basic_string_char___double_>()),
            )))
            .as_ptr() as *mut Vec<libc::c_char>,
        );
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_alternative_204(
    all: LvalueRef<std___cpp2rust_union_false__B__std_basic_string_char___double_>,
) -> LvalueRef<Vec<libc::c_char>> {
    let all = all.as_ptr() as *mut std___cpp2rust_union_false__B__std_basic_string_char___double_;
    {
        return LvalueRef::bind(
            (__cpp2rust_alternative_205(LvalueRef::bind(
                &mut (*(&raw const (*all).rest)
                    .cast_mut()
                    .cast::<std___cpp2rust_union_false__std_basic_string_char___double_>()),
            )))
            .as_ptr() as *mut Vec<libc::c_char>,
        );
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_alternative_205(
    all: LvalueRef<std___cpp2rust_union_false__std_basic_string_char___double_>,
) -> LvalueRef<Vec<libc::c_char>> {
    let all = all.as_ptr() as *mut std___cpp2rust_union_false__std_basic_string_char___double_;
    {
        return LvalueRef::bind(
            &mut (*(&raw const (*all).first)
                .cast_mut()
                .cast::<Vec<libc::c_char>>()),
        );
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_alternative_61(
    all: LvalueRef<std___cpp2rust_union_false__int__A__B__std_basic_string_char___double_>,
) -> LvalueRef<f64> {
    let all =
        all.as_ptr() as *mut std___cpp2rust_union_false__int__A__B__std_basic_string_char___double_;
    {
        return LvalueRef::bind(
            (__cpp2rust_alternative_206(LvalueRef::bind(
                &mut (*(&raw const (*all).rest)
                    .cast_mut()
                    .cast::<std___cpp2rust_union_false__A__B__std_basic_string_char___double_>(
                )),
            )))
            .as_ptr() as *mut f64,
        );
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_alternative_206(
    all: LvalueRef<std___cpp2rust_union_false__A__B__std_basic_string_char___double_>,
) -> LvalueRef<f64> {
    let all =
        all.as_ptr() as *mut std___cpp2rust_union_false__A__B__std_basic_string_char___double_;
    {
        return LvalueRef::bind(
            (__cpp2rust_alternative_207(LvalueRef::bind(
                &mut (*(&raw const (*all).rest)
                    .cast_mut()
                    .cast::<std___cpp2rust_union_false__B__std_basic_string_char___double_>()),
            )))
            .as_ptr() as *mut f64,
        );
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_alternative_207(
    all: LvalueRef<std___cpp2rust_union_false__B__std_basic_string_char___double_>,
) -> LvalueRef<f64> {
    let all = all.as_ptr() as *mut std___cpp2rust_union_false__B__std_basic_string_char___double_;
    {
        return LvalueRef::bind(
            (__cpp2rust_alternative_208(LvalueRef::bind(
                &mut (*(&raw const (*all).rest)
                    .cast_mut()
                    .cast::<std___cpp2rust_union_false__std_basic_string_char___double_>()),
            )))
            .as_ptr() as *mut f64,
        );
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_alternative_208(
    all: LvalueRef<std___cpp2rust_union_false__std_basic_string_char___double_>,
) -> LvalueRef<f64> {
    let all = all.as_ptr() as *mut std___cpp2rust_union_false__std_basic_string_char___double_;
    {
        return LvalueRef::bind(
            (__cpp2rust_alternative_209(LvalueRef::bind(
                &mut (*(&raw const (*all).rest)
                    .cast_mut()
                    .cast::<std___cpp2rust_union_false__double_>()),
            )))
            .as_ptr() as *mut f64,
        );
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_alternative_209(
    all: LvalueRef<std___cpp2rust_union_false__double_>,
) -> LvalueRef<f64> {
    let all = all.as_ptr() as *mut std___cpp2rust_union_false__double_;
    {
        return LvalueRef::bind(&mut (*all).first);
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_alternative_90(
    all: LvalueRef<
        std___cpp2rust_union_false__std_monostate__T__std_unique_ptr_int__std_default_delete_int___,
    >,
) -> LvalueRef<std_monostate> {
    let all =  all.as_ptr() as *mut std___cpp2rust_union_false__std_monostate__T__std_unique_ptr_int__std_default_delete_int___  ;
    {
        return LvalueRef::bind(&mut (*all).first);
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_alternative_89(
    all: LvalueRef<
        std___cpp2rust_union_false__std_monostate__T__std_unique_ptr_int__std_default_delete_int___,
    >,
) -> LvalueRef<T> {
    let all =  all.as_ptr() as *mut std___cpp2rust_union_false__std_monostate__T__std_unique_ptr_int__std_default_delete_int___  ;
    {
        return LvalueRef ::bind (  (__cpp2rust_alternative_210 ( LvalueRef ::bind ( & mut (*(&raw const ( * all ) . rest ).cast_mut().cast::<std___cpp2rust_union_false__T__std_unique_ptr_int__std_default_delete_int___ >()) ) , ) ).as_ptr() as *mut T   ) ;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_alternative_210(
    all: LvalueRef<std___cpp2rust_union_false__T__std_unique_ptr_int__std_default_delete_int___>,
) -> LvalueRef<T> {
    let all = all.as_ptr()
        as *mut std___cpp2rust_union_false__T__std_unique_ptr_int__std_default_delete_int___;
    {
        return LvalueRef::bind(&mut (*(&raw const (*all).first).cast_mut().cast::<T>()));
    }
    panic!("ub: non-void function does not return a value")
}
impl std___cpp2rust_variant_storage_false__int__A__B__std_basic_string_char___double_ {
    pub unsafe fn constructor_2_1(this: *mut Self, mut index: std_in_place_index_t_0_) {
        std___cpp2rust_union_false__int__A__B__std_basic_string_char___double_::construct_1(
            &raw mut (*this).__all,
            index,
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__all));
            }
        });
        (&raw mut (*this).__index).write(0_u64 as u8);
    }
}
impl std___cpp2rust_variant_storage_false__int__A__B__std_basic_string_char___double_ {
    pub unsafe fn constructor_2_5(
        this: *mut Self,
        mut index: std_in_place_index_t_0_,
        args: RvalueRef<i32>,
    ) {
        let args = args.as_ptr() as *mut i32;
        std___cpp2rust_union_false__int__A__B__std_basic_string_char___double_::construct_2(
            &raw mut (*this).__all,
            index,
            RvalueRef::bind(args),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__all));
            }
        });
        (&raw mut (*this).__index).write(0_u64 as u8);
    }
}
impl std___cpp2rust_variant_storage_false__int__A__B__std_basic_string_char___double_ {
    pub unsafe fn constructor_2_2(
        this: *mut Self,
        mut index: std_in_place_index_t_1_,
        args: RvalueRef<A>,
    ) {
        let args = args.as_ptr() as *mut A;
        std___cpp2rust_union_false__int__A__B__std_basic_string_char___double_::construct_3(
            &raw mut (*this).__all,
            index,
            RvalueRef::bind(args),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__all));
            }
        });
        (&raw mut (*this).__index).write(1_u64 as u8);
    }
}
impl std___cpp2rust_variant_storage_false__int__A__B__std_basic_string_char___double_ {
    pub unsafe fn constructor_2_6(
        this: *mut Self,
        mut index: std_in_place_index_t_3_,
        args: RvalueRef<Vec<libc::c_char>>,
    ) {
        let args = args.as_ptr() as *mut Vec<libc::c_char>;
        std___cpp2rust_union_false__int__A__B__std_basic_string_char___double_::construct_4(
            &raw mut (*this).__all,
            index,
            RvalueRef::bind(args),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__all));
            }
        });
        (&raw mut (*this).__index).write(3_u64 as u8);
    }
}
impl std___cpp2rust_variant_storage_false__int__A__B__std_basic_string_char___double_ {
    pub unsafe fn constructor_2_3(
        this: *mut Self,
        mut index: std_in_place_index_t_2_,
        args: RvalueRef<B>,
    ) {
        let args = args.as_ptr() as *mut B;
        std___cpp2rust_union_false__int__A__B__std_basic_string_char___double_::construct_5(
            &raw mut (*this).__all,
            index,
            RvalueRef::bind(args),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__all));
            }
        });
        (&raw mut (*this).__index).write(2_u64 as u8);
    }
}
impl std___cpp2rust_variant_storage_false__int__A__B__std_basic_string_char___double_ {
    pub unsafe fn constructor_2_4(
        this: *mut Self,
        mut index: std_in_place_index_t_4_,
        args: RvalueRef<f64>,
    ) {
        let args = args.as_ptr() as *mut f64;
        std___cpp2rust_union_false__int__A__B__std_basic_string_char___double_::construct_6(
            &raw mut (*this).__all,
            index,
            RvalueRef::bind(args),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__all));
            }
        });
        (&raw mut (*this).__index).write(4_u64 as u8);
    }
}
#[repr(C)]
#[derive(TypeTraits, CppRecord)]
pub struct std___cpp2rust_variant_storage_false__int__A__B__std_basic_string_char___double_ {
    pub __all: std___cpp2rust_union_false__int__A__B__std_basic_string_char___double_,
    pub __index: u8,
}
impl std___cpp2rust_variant_storage_false__int__A__B__std_basic_string_char___double_ {
    pub unsafe fn constructor_1(this: *mut Self) {
        std___cpp2rust_union_false__int__A__B__std_basic_string_char___double_::constructor_1(
            &raw mut (*this).__all,
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__all));
            }
        });
        (&raw mut (*this).__index).write((18446744073709551615 as usize) as u8);
    }
    pub unsafe fn __reset(this: LvalueRef<Self>) {
        let this =  this.as_ptr() as *mut std___cpp2rust_variant_storage_false__int__A__B__std_basic_string_char___double_  ;
        std___cpp2rust_variant_storage_false__int__A__B__std_basic_string_char___double_::__destroy_7_0 ( LvalueRef::bind(this ) , ) ;
    }
    pub unsafe fn __destroy_7_0(this: LvalueRef<Self>) {
        let this =  this.as_ptr() as *mut std___cpp2rust_variant_storage_false__int__A__B__std_basic_string_char___double_  ;
        {
            if ((*this).__index as u64) == (0_u64) {
                (*this).__index = (18446744073709551615 as usize) as u8;
                _ = (__cpp2rust_alternative_62(LvalueRef::bind(&mut (*this).__all))).as_ptr()
                    as *mut i32;
            } else {
                std___cpp2rust_variant_storage_false__int__A__B__std_basic_string_char___double_::__destroy_7_1 ( LvalueRef::bind(this ) , ) ;
            }
        }
    }
    pub unsafe fn __destroy_7_1(this: LvalueRef<Self>) {
        let this =  this.as_ptr() as *mut std___cpp2rust_variant_storage_false__int__A__B__std_basic_string_char___double_  ;
        {
            if ((*this).__index as u64) == (1_u64) {
                (*this).__index = (18446744073709551615 as usize) as u8;
                Destructible::destroy(ReferenceBinding::bind_lvalue(
                    (__cpp2rust_alternative_58(LvalueRef::bind(&mut (*this).__all))).as_ptr()
                        as *mut A,
                ));
            } else {
                std___cpp2rust_variant_storage_false__int__A__B__std_basic_string_char___double_::__destroy_7_2 ( LvalueRef::bind(this ) , ) ;
            }
        }
    }
    pub unsafe fn __destroy_7_2(this: LvalueRef<Self>) {
        let this =  this.as_ptr() as *mut std___cpp2rust_variant_storage_false__int__A__B__std_basic_string_char___double_  ;
        {
            if ((*this).__index as u64) == (2_u64) {
                (*this).__index = (18446744073709551615 as usize) as u8;
                Destructible::destroy(ReferenceBinding::bind_lvalue(
                    (__cpp2rust_alternative_59(LvalueRef::bind(&mut (*this).__all))).as_ptr()
                        as *mut B,
                ));
            } else {
                std___cpp2rust_variant_storage_false__int__A__B__std_basic_string_char___double_::__destroy_7_3 ( LvalueRef::bind(this ) , ) ;
            }
        }
    }
    pub unsafe fn __destroy_7_3(this: LvalueRef<Self>) {
        let this =  this.as_ptr() as *mut std___cpp2rust_variant_storage_false__int__A__B__std_basic_string_char___double_  ;
        {
            if ((*this).__index as u64) == (3_u64) {
                (*this).__index = (18446744073709551615 as usize) as u8;
                Destructible::destroy(ReferenceBinding::bind_lvalue(
                    (__cpp2rust_alternative_60(LvalueRef::bind(&mut (*this).__all))).as_ptr()
                        as *mut Vec<libc::c_char>,
                ));
            } else {
                std___cpp2rust_variant_storage_false__int__A__B__std_basic_string_char___double_::__destroy_7_4 ( LvalueRef::bind(this ) , ) ;
            }
        }
    }
    pub unsafe fn __destroy_7_4(this: LvalueRef<Self>) {
        let this =  this.as_ptr() as *mut std___cpp2rust_variant_storage_false__int__A__B__std_basic_string_char___double_  ;
        {
            if ((*this).__index as u64) == (4_u64) {
                (*this).__index = (18446744073709551615 as usize) as u8;
                _ = (__cpp2rust_alternative_61(LvalueRef::bind(&mut (*this).__all))).as_ptr()
                    as *mut f64;
            } else {
                std___cpp2rust_variant_storage_false__int__A__B__std_basic_string_char___double_::__destroy_7_5 ( LvalueRef::bind(this ) , ) ;
            }
        }
    }
    pub unsafe fn __destroy_7_5(this: LvalueRef<Self>) {
        let this =  this.as_ptr() as *mut std___cpp2rust_variant_storage_false__int__A__B__std_basic_string_char___double_  ;
        {}
    }
}
impl Destructible
    for std___cpp2rust_variant_storage_false__int__A__B__std_basic_string_char___double_
{
    unsafe fn destroy(this: LvalueRef<Self>) {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this =  this.as_ptr() as *mut std___cpp2rust_variant_storage_false__int__A__B__std_basic_string_char___double_  ;
        std___cpp2rust_variant_storage_false__int__A__B__std_basic_string_char___double_::__reset(
            LvalueRef::bind(this),
        );
        Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__all));
    }
}
impl std___cpp2rust_variant_storage_false__std_monostate__T__std_unique_ptr_int__std_default_delete_int___ { pub unsafe fn constructor_2_1(this: *mut Self, mut index: std_in_place_index_t_0_ , ) { std___cpp2rust_union_false__std_monostate__T__std_unique_ptr_int__std_default_delete_int___::construct_1(&raw mut (*this).__all, index ) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__all));
 } }); (&raw mut (*this).__index).write(  0_u64 as u8   ); } }
#[repr(C)]
#[derive(TypeTraits, CppRecord)]
pub struct std___cpp2rust_variant_storage_false__std_monostate__T__std_unique_ptr_int__std_default_delete_int___
{
    pub __all:
        std___cpp2rust_union_false__std_monostate__T__std_unique_ptr_int__std_default_delete_int___,
    pub __index: u8,
}
impl std___cpp2rust_variant_storage_false__std_monostate__T__std_unique_ptr_int__std_default_delete_int___ { pub unsafe fn constructor_1(this: *mut Self, ) { std___cpp2rust_union_false__std_monostate__T__std_unique_ptr_int__std_default_delete_int___::constructor_1(&raw mut (*this).__all) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__all));
 } }); (&raw mut (*this).__index).write(  (18446744073709551615 as usize ) as u8   ); } pub unsafe fn __reset ( this: LvalueRef<Self> , ) { let this =  this.as_ptr() as *mut std___cpp2rust_variant_storage_false__std_monostate__T__std_unique_ptr_int__std_default_delete_int___  ; std___cpp2rust_variant_storage_false__std_monostate__T__std_unique_ptr_int__std_default_delete_int___::__destroy_7_0 ( LvalueRef::bind(this ) , ) ;
} pub unsafe fn __destroy_7_0 ( this: LvalueRef<Self> , ) { let this =  this.as_ptr() as *mut std___cpp2rust_variant_storage_false__std_monostate__T__std_unique_ptr_int__std_default_delete_int___  ; { if   (   ( * this ) . __index as u64   ) == ( 0_u64 )   { ;
;
( * this ) . __index =   (18446744073709551615 as usize ) as u8   ;
_ =  (__cpp2rust_alternative_90 ( LvalueRef ::bind ( & mut ( * this ) . __all ) , ) ).as_ptr() as *mut std_monostate   ;
} else { std___cpp2rust_variant_storage_false__std_monostate__T__std_unique_ptr_int__std_default_delete_int___::__destroy_7_1 ( LvalueRef::bind(this ) , ) ;
} } } pub unsafe fn __destroy_7_1 ( this: LvalueRef<Self> , ) { let this =  this.as_ptr() as *mut std___cpp2rust_variant_storage_false__std_monostate__T__std_unique_ptr_int__std_default_delete_int___  ; { if   (   ( * this ) . __index as u64   ) == ( 1_u64 )   { ;
;
( * this ) . __index =   (18446744073709551615 as usize ) as u8   ;
_ =  (__cpp2rust_alternative_89 ( LvalueRef ::bind ( & mut ( * this ) . __all ) , ) ).as_ptr() as *mut T   ;
} else { std___cpp2rust_variant_storage_false__std_monostate__T__std_unique_ptr_int__std_default_delete_int___::__destroy_7_2 ( LvalueRef::bind(this ) , ) ;
} } } pub unsafe fn __destroy_7_2 ( this: LvalueRef<Self> , ) { let this =  this.as_ptr() as *mut std___cpp2rust_variant_storage_false__std_monostate__T__std_unique_ptr_int__std_default_delete_int___  ; { if   (   ( * this ) . __index as u64   ) == ( 2_u64 )   { ;
;
( * this ) . __index =   (18446744073709551615 as usize ) as u8   ;
<std_unique_ptr_int__std_default_delete_int__ as Destructible>::destroy ( LvalueRef::bind(&raw mut ( * ((__cpp2rust_alternative_88 ( LvalueRef ::bind ( & mut ( * this ) . __all ) , ) ).as_ptr() as *mut std_unique_ptr_int__std_default_delete_int__ ) ) ) , ) ;
} else { std___cpp2rust_variant_storage_false__std_monostate__T__std_unique_ptr_int__std_default_delete_int___::__destroy_7_3 ( LvalueRef::bind(this ) , ) ;
} } } pub unsafe fn __destroy_7_3 ( this: LvalueRef<Self> , ) { let this =  this.as_ptr() as *mut std___cpp2rust_variant_storage_false__std_monostate__T__std_unique_ptr_int__std_default_delete_int___  ; { } } }
impl Destructible for std___cpp2rust_variant_storage_false__std_monostate__T__std_unique_ptr_int__std_default_delete_int___ { unsafe fn destroy ( this: LvalueRef<Self> , ) { let _noexcept = ::libcc2rs::NoExcept::new(); let this =  this.as_ptr() as *mut std___cpp2rust_variant_storage_false__std_monostate__T__std_unique_ptr_int__std_default_delete_int___  ; std___cpp2rust_variant_storage_false__std_monostate__T__std_unique_ptr_int__std_default_delete_int___::__reset ( LvalueRef::bind(this ) , ) ;
Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__all));
} }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_variant_storage_true__int__char_ {
    pub __all: std___cpp2rust_union_true__int__char_,
    pub __index: u8,
}
impl std___cpp2rust_variant_storage_true__int__char_ {}
impl std_variant_int__A__B__std_basic_string_char___double_ {}
impl std_variant_int__A__B__std_basic_string_char___double_ {}
impl std_variant_int__A__B__std_basic_string_char___double_ {}
impl std_variant_int__A__B__std_basic_string_char___double_ {}
impl std_variant_int__A__B__std_basic_string_char___double_ {}
impl std_variant_int__A__B__std_basic_string_char___double_ {}
impl std_variant_std_monostate__T__std_unique_ptr_int__std_default_delete_int___ {}
pub unsafe fn get_211(
    v: LvalueRef<std_variant_int__A__B__std_basic_string_char___double_>,
) -> LvalueRef<A> {
    let v = v.as_ptr() as *mut std_variant_int__A__B__std_basic_string_char___double_;
    if (std_variant_int__A__B__std_basic_string_char___double_::index(LvalueRef::bind(
        &raw const (*v),
    ))) != (1_u64 as usize)
    {
        throwing___throw_bad_variant_access_212();
    }
    return LvalueRef::bind(
        (__cpp2rust_alternative_58(LvalueRef::bind(&mut (*v).__base.__all))).as_ptr() as *mut A,
    );
}
pub unsafe fn get_213(
    v: LvalueRef<std_variant_std_monostate__T__std_unique_ptr_int__std_default_delete_int___>,
) -> LvalueRef<std_unique_ptr_int__std_default_delete_int__> {
    let v = v.as_ptr()
        as *mut std_variant_std_monostate__T__std_unique_ptr_int__std_default_delete_int___;
    if (std_variant_std_monostate__T__std_unique_ptr_int__std_default_delete_int___::index(
        LvalueRef::bind(&raw const (*v)),
    )) != (2_u64 as usize)
    {
        throwing___throw_bad_variant_access_212();
    }
    return LvalueRef::bind(
        (__cpp2rust_alternative_88(LvalueRef::bind(&mut (*v).__base.__all))).as_ptr()
            as *mut std_unique_ptr_int__std_default_delete_int__,
    );
}
pub unsafe fn get_214(
    v: LvalueRef<Const<std_variant_int__A__B__std_basic_string_char___double_>>,
) -> LvalueRef<Const<i32>> {
    let v = v.as_ptr() as *const std_variant_int__A__B__std_basic_string_char___double_;
    if (std_variant_int__A__B__std_basic_string_char___double_::index(LvalueRef::bind(
        &raw const (*v),
    ))) != (0_u64 as usize)
    {
        throwing___throw_bad_variant_access_212();
    }
    return LvalueRef::bind(
        (__cpp2rust_alternative_63(LvalueRef::bind(&(*v).__base.__all))).as_ptr() as *const i32,
    );
}
pub unsafe fn get_215(
    v: LvalueRef<Const<std_variant_int__A__B__std_basic_string_char___double_>>,
) -> LvalueRef<Const<f64>> {
    let v = v.as_ptr() as *const std_variant_int__A__B__std_basic_string_char___double_;
    if (std_variant_int__A__B__std_basic_string_char___double_::index(LvalueRef::bind(
        &raw const (*v),
    ))) != (4_u64 as usize)
    {
        throwing___throw_bad_variant_access_212();
    }
    return LvalueRef::bind(
        (__cpp2rust_alternative_67(LvalueRef::bind(&(*v).__base.__all))).as_ptr() as *const f64,
    );
}
pub unsafe fn get_216(
    v: LvalueRef<Const<std_variant_int__A__B__std_basic_string_char___double_>>,
) -> LvalueRef<Const<Vec<libc::c_char>>> {
    let v = v.as_ptr() as *const std_variant_int__A__B__std_basic_string_char___double_;
    if (std_variant_int__A__B__std_basic_string_char___double_::index(LvalueRef::bind(
        &raw const (*v),
    ))) != (3_u64 as usize)
    {
        throwing___throw_bad_variant_access_212();
    }
    return LvalueRef::bind(
        (__cpp2rust_alternative_66(LvalueRef::bind(&(*v).__base.__all))).as_ptr()
            as *const Vec<libc::c_char>,
    );
}
pub unsafe fn get_217(
    v: LvalueRef<Const<std_variant_int__A__B__std_basic_string_char___double_>>,
) -> LvalueRef<Const<B>> {
    let v = v.as_ptr() as *const std_variant_int__A__B__std_basic_string_char___double_;
    if (std_variant_int__A__B__std_basic_string_char___double_::index(LvalueRef::bind(
        &raw const (*v),
    ))) != (2_u64 as usize)
    {
        throwing___throw_bad_variant_access_212();
    }
    return LvalueRef::bind(
        (__cpp2rust_alternative_65(LvalueRef::bind(&(*v).__base.__all))).as_ptr() as *const B,
    );
}
pub unsafe fn get_218(
    v: LvalueRef<Const<std_variant_int__A__B__std_basic_string_char___double_>>,
) -> LvalueRef<Const<A>> {
    let v = v.as_ptr() as *const std_variant_int__A__B__std_basic_string_char___double_;
    if (std_variant_int__A__B__std_basic_string_char___double_::index(LvalueRef::bind(
        &raw const (*v),
    ))) != (1_u64 as usize)
    {
        throwing___throw_bad_variant_access_212();
    }
    return LvalueRef::bind(
        (__cpp2rust_alternative_64(LvalueRef::bind(&(*v).__base.__all))).as_ptr() as *const A,
    );
}
pub unsafe fn get_219(
    v: LvalueRef<std_variant_int__A__B__std_basic_string_char___double_>,
) -> LvalueRef<A> {
    let v = v.as_ptr() as *mut std_variant_int__A__B__std_basic_string_char___double_;
    return LvalueRef::bind((get_211(LvalueRef::bind(v))).as_ptr() as *mut A);
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___cpp2rust_visitor_void__1_ {
    __empty: EmptyObject,
}
impl std___cpp2rust_visitor_void__1_ {
    pub unsafe fn visit_1_class__lambda_at_variant_of_objects_cpp_29_7__const_class_std_variant_int__struct_A__struct_B__class_std_basic_string_char___double__ref(
        f: RvalueRef<FnPtr<Generic>>,
        v: LvalueRef<Const<std_variant_int__A__B__std_basic_string_char___double_>>,
    ) {
        let f = f.as_ptr() as *mut FnPtr<Generic>;
        let v = v.as_ptr() as *const std_variant_int__A__B__std_basic_string_char___double_;
        std___cpp2rust_visitor_void__1_::visit_from_2_0_class__lambda_at_variant_of_objects_cpp_29_7__const_class_std_variant_int__struct_A__struct_B__class_std_basic_string_char___double__ref ( RvalueRef ::bind ( f ) , LvalueRef ::bind ( v ) , ) ;
        return;
    }
    pub unsafe fn visit_from_2_0_class__lambda_at_variant_of_objects_cpp_29_7__const_class_std_variant_int__struct_A__struct_B__class_std_basic_string_char___double__ref(
        f: RvalueRef<FnPtr<Generic>>,
        v: LvalueRef<Const<std_variant_int__A__B__std_basic_string_char___double_>>,
    ) {
        let f = f.as_ptr() as *mut FnPtr<Generic>;
        let v = v.as_ptr() as *const std_variant_int__A__B__std_basic_string_char___double_;
        {
            if (std_variant_int__A__B__std_basic_string_char___double_::index(LvalueRef::bind(
                &raw const (*v),
            ))) != (0_u64 as usize)
            {
                std___cpp2rust_visitor_void__1_::visit_from_2_1_class__lambda_at_variant_of_objects_cpp_29_7__const_class_std_variant_int__struct_A__struct_B__class_std_basic_string_char___double__ref ( RvalueRef ::bind ( f ) , LvalueRef ::bind ( v ) , ) ;
                return;
            }
        }
        std___cpp2rust_visitor_void__0_::visit_1_class__lambda_at_variant_of_objects_cpp_29_7__const_int_ref ( RvalueRef ::bind ( f ) , LvalueRef ::bind (  (get_214 ( LvalueRef ::bind ( v ) , ) ).as_ptr() as *const i32   ) , ) ;
        return;
    }
    pub unsafe fn visit_from_2_1_class__lambda_at_variant_of_objects_cpp_29_7__const_class_std_variant_int__struct_A__struct_B__class_std_basic_string_char___double__ref(
        f: RvalueRef<FnPtr<Generic>>,
        v: LvalueRef<Const<std_variant_int__A__B__std_basic_string_char___double_>>,
    ) {
        let f = f.as_ptr() as *mut FnPtr<Generic>;
        let v = v.as_ptr() as *const std_variant_int__A__B__std_basic_string_char___double_;
        {
            if (std_variant_int__A__B__std_basic_string_char___double_::index(LvalueRef::bind(
                &raw const (*v),
            ))) != (1_u64 as usize)
            {
                std___cpp2rust_visitor_void__1_::visit_from_2_2_class__lambda_at_variant_of_objects_cpp_29_7__const_class_std_variant_int__struct_A__struct_B__class_std_basic_string_char___double__ref ( RvalueRef ::bind ( f ) , LvalueRef ::bind ( v ) , ) ;
                return;
            }
        }
        std___cpp2rust_visitor_void__0_::visit_1_class__lambda_at_variant_of_objects_cpp_29_7__const_struct_A_ref ( RvalueRef ::bind ( f ) , LvalueRef ::bind (  (get_218 ( LvalueRef ::bind ( v ) , ) ).as_ptr() as *const A   ) , ) ;
        return;
    }
    pub unsafe fn visit_from_2_2_class__lambda_at_variant_of_objects_cpp_29_7__const_class_std_variant_int__struct_A__struct_B__class_std_basic_string_char___double__ref(
        f: RvalueRef<FnPtr<Generic>>,
        v: LvalueRef<Const<std_variant_int__A__B__std_basic_string_char___double_>>,
    ) {
        let f = f.as_ptr() as *mut FnPtr<Generic>;
        let v = v.as_ptr() as *const std_variant_int__A__B__std_basic_string_char___double_;
        {
            if (std_variant_int__A__B__std_basic_string_char___double_::index(LvalueRef::bind(
                &raw const (*v),
            ))) != (2_u64 as usize)
            {
                std___cpp2rust_visitor_void__1_::visit_from_2_3_class__lambda_at_variant_of_objects_cpp_29_7__const_class_std_variant_int__struct_A__struct_B__class_std_basic_string_char___double__ref ( RvalueRef ::bind ( f ) , LvalueRef ::bind ( v ) , ) ;
                return;
            }
        }
        std___cpp2rust_visitor_void__0_::visit_1_class__lambda_at_variant_of_objects_cpp_29_7__const_struct_B_ref ( RvalueRef ::bind ( f ) , LvalueRef ::bind (  (get_217 ( LvalueRef ::bind ( v ) , ) ).as_ptr() as *const B   ) , ) ;
        return;
    }
    pub unsafe fn visit_from_2_3_class__lambda_at_variant_of_objects_cpp_29_7__const_class_std_variant_int__struct_A__struct_B__class_std_basic_string_char___double__ref(
        f: RvalueRef<FnPtr<Generic>>,
        v: LvalueRef<Const<std_variant_int__A__B__std_basic_string_char___double_>>,
    ) {
        let f = f.as_ptr() as *mut FnPtr<Generic>;
        let v = v.as_ptr() as *const std_variant_int__A__B__std_basic_string_char___double_;
        {
            if (std_variant_int__A__B__std_basic_string_char___double_::index(LvalueRef::bind(
                &raw const (*v),
            ))) != (3_u64 as usize)
            {
                std___cpp2rust_visitor_void__1_::visit_from_2_4_class__lambda_at_variant_of_objects_cpp_29_7__const_class_std_variant_int__struct_A__struct_B__class_std_basic_string_char___double__ref ( RvalueRef ::bind ( f ) , LvalueRef ::bind ( v ) , ) ;
                return;
            }
        }
        std___cpp2rust_visitor_void__0_::visit_1_class__lambda_at_variant_of_objects_cpp_29_7__const_class_std_basic_string_char__ref ( RvalueRef ::bind ( f ) , LvalueRef ::bind (  (get_216 ( LvalueRef ::bind ( v ) , ) ).as_ptr() as *const Vec<libc::c_char>   ) , ) ;
        return;
    }
    pub unsafe fn visit_from_2_4_class__lambda_at_variant_of_objects_cpp_29_7__const_class_std_variant_int__struct_A__struct_B__class_std_basic_string_char___double__ref(
        f: RvalueRef<FnPtr<Generic>>,
        v: LvalueRef<Const<std_variant_int__A__B__std_basic_string_char___double_>>,
    ) {
        let f = f.as_ptr() as *mut FnPtr<Generic>;
        let v = v.as_ptr() as *const std_variant_int__A__B__std_basic_string_char___double_;
        {}
        std___cpp2rust_visitor_void__0_::visit_1_class__lambda_at_variant_of_objects_cpp_29_7__const_double_ref ( RvalueRef ::bind ( f ) , LvalueRef ::bind (  (get_215 ( LvalueRef ::bind ( v ) , ) ).as_ptr() as *const f64   ) , ) ;
        return;
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___cpp2rust_visitor_void__0_ {
    __empty: EmptyObject,
}
impl std___cpp2rust_visitor_void__0_ {
    pub unsafe fn visit_1_class__lambda_at_variant_of_objects_cpp_29_7__const_double_ref(
        f: RvalueRef<FnPtr<Generic>>,
        args: LvalueRef<Const<f64>>,
    ) {
        let f = f.as_ptr() as *mut FnPtr<Generic>;
        let args = args.as_ptr() as *const f64;
        {
            __invoke_8(RvalueRef::bind(f), LvalueRef::bind(args));
        }
    }
    pub unsafe fn visit_1_class__lambda_at_variant_of_objects_cpp_29_7__const_class_std_basic_string_char__ref(
        f: RvalueRef<FnPtr<Generic>>,
        args: LvalueRef<Const<Vec<libc::c_char>>>,
    ) {
        let f = f.as_ptr() as *mut FnPtr<Generic>;
        let args = args.as_ptr() as *const Vec<libc::c_char>;
        {
            __invoke_9(RvalueRef::bind(f), LvalueRef::bind(args));
        }
    }
    pub unsafe fn visit_1_class__lambda_at_variant_of_objects_cpp_29_7__const_struct_B_ref(
        f: RvalueRef<FnPtr<Generic>>,
        args: LvalueRef<Const<B>>,
    ) {
        let f = f.as_ptr() as *mut FnPtr<Generic>;
        let args = args.as_ptr() as *const B;
        {
            __invoke_10(RvalueRef::bind(f), LvalueRef::bind(args));
        }
    }
    pub unsafe fn visit_1_class__lambda_at_variant_of_objects_cpp_29_7__const_struct_A_ref(
        f: RvalueRef<FnPtr<Generic>>,
        args: LvalueRef<Const<A>>,
    ) {
        let f = f.as_ptr() as *mut FnPtr<Generic>;
        let args = args.as_ptr() as *const A;
        {
            __invoke_11(RvalueRef::bind(f), LvalueRef::bind(args));
        }
    }
    pub unsafe fn visit_1_class__lambda_at_variant_of_objects_cpp_29_7__const_int_ref(
        f: RvalueRef<FnPtr<Generic>>,
        args: LvalueRef<Const<i32>>,
    ) {
        let f = f.as_ptr() as *mut FnPtr<Generic>;
        let args = args.as_ptr() as *const i32;
        {
            __invoke_7(RvalueRef::bind(f), LvalueRef::bind(args));
        }
    }
}
pub unsafe fn visit_220(
    f: RvalueRef<FnPtr<Generic>>,
    variants: LvalueRef<Const<std_variant_int__A__B__std_basic_string_char___double_>>,
) {
    let f = f.as_ptr() as *mut FnPtr<Generic>;
    let variants =
        variants.as_ptr() as *const std_variant_int__A__B__std_basic_string_char___double_;
    if (std_variant_int__A__B__std_basic_string_char___double_::valueless_by_exception(
        LvalueRef::bind(&raw const (*variants)),
    )) || (false)
    {
        throwing___throw_bad_variant_access_212();
    }
    std___cpp2rust_visitor_void__1_::visit_1_class__lambda_at_variant_of_objects_cpp_29_7__const_class_std_variant_int__struct_A__struct_B__class_std_basic_string_char___double__ref ( RvalueRef ::bind ( f ) , LvalueRef ::bind ( variants ) , ) ;
    return;
}
pub unsafe fn swap_221(
    a: LvalueRef<std_variant_int__A__B__std_basic_string_char___double_>,
    b: LvalueRef<std_variant_int__A__B__std_basic_string_char___double_>,
) {
    let a = a.as_ptr() as *mut std_variant_int__A__B__std_basic_string_char___double_;
    let b = b.as_ptr() as *mut std_variant_int__A__B__std_basic_string_char___double_;
    std_variant_int__A__B__std_basic_string_char___double_::swap(
        LvalueRef::bind(&raw mut (*a)),
        LvalueRef::bind(b),
    );
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct A {
    pub s: Vec<libc::c_char>,
    pub k: i32,
}
impl A {
    pub unsafe fn constructor_3(this: *mut Self, _a0: RvalueRef<A>) {
        let _a0 = _a0.as_ptr() as *mut A;
        (&raw mut (*this).s).write(std::mem::replace(&mut (*_a0).s, vec![0]));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).s));
            }
        });
        (&raw mut (*this).k).write((*_a0).k);
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).s).write(vec![0]);
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).s));
            }
        });
        (&raw mut (*this).k).write(0_i32);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct B {
    pub s: Vec<libc::c_char>,
    pub v: CxxVector<i32>,
}
impl B {
    pub unsafe fn constructor_3(this: *mut Self, _a0: RvalueRef<B>) {
        let _a0 = _a0.as_ptr() as *mut B;
        (&raw mut (*this).s).write(std::mem::replace(&mut (*_a0).s, vec![0]));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).s));
            }
        });
        Constructor::construct(&raw mut (*this).v, ((&mut (*_a0).v).bind_rvalue(),));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).v));
            }
        });
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).s).write(vec![0]);
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).s));
            }
        });
        Constructor::construct(&raw mut (*this).v, ());
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).v));
            }
        });
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, TriviallyDestructible, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
pub struct T {
    __empty: EmptyObject,
}
impl T {
    pub unsafe fn constructor_1(this: *mut Self, mut i: i32) {
        if i != 0 {
            ::libcc2rs::throw_unsafe(
                Box::leak(Box::new(i)) as *mut i32,
                "int",
                [("i", |__p| Box::new(__p))],
            );
        }
    }
    pub unsafe fn constructor_2(this: *mut Self, _a0: LvalueRef<Const<T>>) {
        let _a0 = _a0.as_ptr() as *const T;
        ::libcc2rs::throw_unsafe(
            Box::leak(Box::new(2)) as *mut i32,
            "int",
            [("i", |__p| Box::new(__p))],
        );
    }
}
pub unsafe fn show_222(
    v: LvalueRef<Const<std_variant_int__A__B__std_basic_string_char___double_>>,
) {
    let v = v.as_ptr() as *const std_variant_int__A__B__std_basic_string_char___double_;
    {
        temporary!(__tmp_11: FnPtr<Generic> = ZeroInitialization::zero_init());
        {
            temporary!(
                __tmp_11 = lambda!(
                    Generic,
                    {},
                    |x: LvalueRef<Const<i32>>| {
                        let x = x.as_ptr() as *const i32;
                        {
                            {
                                {
                                    libc::printf(
                                        c"n %g\n".as_ptr() as *const libc::c_char,
                                        (*x) as f64,
                                    );
                                }
                            }
                        }
                    },
                    |x: LvalueRef<Const<f64>>| {
                        let x = x.as_ptr() as *const f64;
                        {
                            {
                                {
                                    libc::printf(c"n %g\n".as_ptr() as *const libc::c_char, *x);
                                }
                            }
                        }
                    },
                    |x: LvalueRef<Const<Vec<libc::c_char>>>| {
                        let x = x.as_ptr() as *const Vec<libc::c_char>;
                        {
                            {
                                {
                                    libc::printf(
                                        c"s %s\n".as_ptr() as *const libc::c_char,
                                        (*x).as_ptr(),
                                    );
                                }
                            }
                        }
                    },
                    |x: LvalueRef<Const<B>>| {
                        let x = x.as_ptr() as *const B;
                        {
                            {
                                libc::printf(
                                    c"B %s %zu\n".as_ptr() as *const libc::c_char,
                                    ((*x).s).as_ptr(),
                                    ((*x).v).size(),
                                );
                            }
                        }
                    },
                    |x: LvalueRef<Const<A>>| {
                        let x = x.as_ptr() as *const A;
                        {
                            libc::printf(
                                c"A %s %d\n".as_ptr() as *const libc::c_char,
                                ((*x).s).as_ptr(),
                                (*x).k,
                            );
                        }
                    }
                )
            );
            visit_220(RvalueRef::bind(&mut __tmp_11), LvalueRef::bind(v))
        }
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
        std_variant_int__A__B__std_basic_string_char___double_::construct_1()
    );
    show_222(LvalueRef::bind(&v));
    {
        temporary!(__tmp_12: A = ZeroInitialization::zero_init());
        {
            temporary!(
                __tmp_12 = A {
                    s: std::slice::from_raw_parts(
                        c"a".as_ptr(),
                        (0..).take_while(|&i| *(c"a".as_ptr()).add(i) != 0).count() + 1
                    )
                    .to_vec(),
                    k: 1,
                }
            );
            std_variant_int__A__B__std_basic_string_char___double_ :: operator_assign_11_struct_A_0_1_0 ( LvalueRef::bind(&raw mut v ) , RvalueRef ::bind ( & mut __tmp_12 ) , )
        }
    };
    show_222(LvalueRef::bind(&v));
    object!(
        w,
        std_variant_int__A__B__std_basic_string_char___double_::constructor_2(LvalueRef::bind(&v))
    );
    match (
        &mut (*((get_219(LvalueRef::bind(&mut w))).as_ptr() as *mut A)).s as *mut Vec<libc::c_char>,
    ) {
        (__tmp_13,) => {
            let __s =
                ::std::slice::from_raw_parts(c"b".as_ptr(), libc::strlen(c"b".as_ptr())).to_vec();
            (*__tmp_13).append_chars(&__s);
        }
    };
    show_222(LvalueRef::bind(&w));
    show_222(LvalueRef::bind(&v));
    {
        temporary!(__tmp_14: B = ZeroInitialization::zero_init());
        {
            temporary!(__tmp_14, {
                (&raw mut (*&raw mut __tmp_14).s).write(
                    std::slice::from_raw_parts(
                        c"bb".as_ptr(),
                        (0..).take_while(|&i| *(c"bb".as_ptr()).add(i) != 0).count() + 1,
                    )
                    .to_vec(),
                );
                let _unwind = ::libcc2rs::UnwindGuard::new({
                    let __field = &raw mut (*&raw mut __tmp_14).s;
                    move || {
                        Destructible::destroy(ReferenceBinding::bind_lvalue(__field.add(0)));
                    }
                });
                Constructor::construct(
                    &raw mut (*&raw mut __tmp_14).v,
                    (
                        (&mut (CxxInitializerList::new(&mut ([1, 2]) as *const i32, 2)))
                            .bind_parameter_object(),
                    ),
                );
                let _unwind = ::libcc2rs::UnwindGuard::new({
                    let __field = &raw mut (*&raw mut __tmp_14).v;
                    move || {
                        Destructible::destroy(ReferenceBinding::bind_lvalue(__field.add(0)));
                    }
                });
            });
            std_variant_int__A__B__std_basic_string_char___double_ :: operator_assign_11_struct_B_0_2_0 ( LvalueRef::bind(&raw mut v ) , RvalueRef ::bind ( & mut __tmp_14 ) , )
        }
    };
    show_222(LvalueRef::bind(&v));
    swap_221(LvalueRef::bind(&mut v), LvalueRef::bind(&mut w));
    show_222(LvalueRef::bind(&v));
    show_222(LvalueRef::bind(&w));
    std_variant_int__A__B__std_basic_string_char___double_ :: operator_assign_11_const_char__ref_arr4arr_0_3_0 ( LvalueRef::bind(&raw mut w ) , & std::mem::transmute(*b"str\0") , ) ;
    show_222(LvalueRef::bind(&w));
    assign!(w = v);
    show_222(LvalueRef::bind(&w));
    {
        temporary!(__tmp_15: f64 = ZeroInitialization::zero_init());
        {
            temporary!(__tmp_15 = 2.5_f64);
            std_variant_int__A__B__std_basic_string_char___double_::operator_assign_11_double_0_4_0(
                LvalueRef::bind(&raw mut v),
                RvalueRef::bind(&mut __tmp_15),
            )
        }
    };
    show_222(LvalueRef::bind(&v));
    std_variant_int__A__B__std_basic_string_char___double_::swap(
        LvalueRef::bind(&raw mut v),
        LvalueRef::bind(&mut w),
    );
    show_222(LvalueRef::bind(&v));
    show_222(LvalueRef::bind(&w));
    object!(
        all,
        CxxVector<std_variant_int__A__B__std_basic_string_char___double_>,
        |all| {
            temporary!(__tmp_17: i32 = ZeroInitialization::zero_init());
            temporary!(__tmp_18: A = ZeroInitialization::zero_init());
            temporary!(__tmp_19: Vec<libc::c_char> = ZeroInitialization::zero_init());
            temporary!(__tmp_20: B = ZeroInitialization::zero_init());
            temporary!(__tmp_21: f64 = ZeroInitialization::zero_init());
            temporary!(__tmp_16: [ std_variant_int__A__B__std_basic_string_char___double_ ; 5] = ZeroInitialization::zero_init());
            Constructor::construct(
                all,
                ((&mut (CxxInitializerList::new(
                    temporary!(__tmp_16, {
                        let mut _elements = ::libcc2rs::ElementsGuard::new({
                            let __first = &raw mut (*&raw mut __tmp_16)[0];
                            move |__i| {
                                Destructible::destroy(ReferenceBinding::bind_lvalue(
                                    __first.add(__i),
                                ));
                            }
                        });
                        std_variant_int__A__B__std_basic_string_char___double_::constructor_4_5(
                            &raw mut (*&raw mut __tmp_16)[0],
                            RvalueRef::bind(temporary!(__tmp_17 = 1)),
                        );
                        _elements.constructed();
                        std_variant_int__A__B__std_basic_string_char___double_::constructor_4_2(
                            &raw mut (*&raw mut __tmp_16)[1],
                            RvalueRef::bind(temporary!(
                                __tmp_18 = A {
                                    s: std::slice::from_raw_parts(
                                        c"x".as_ptr(),
                                        (0..).take_while(|&i| *(c"x".as_ptr()).add(i) != 0).count()
                                            + 1
                                    )
                                    .to_vec(),
                                    k: 2,
                                }
                            )),
                        );
                        _elements.constructed();
                        std_variant_int__A__B__std_basic_string_char___double_::constructor_4_6(
                            &raw mut (*&raw mut __tmp_16)[2],
                            RvalueRef::bind(temporary!(
                                __tmp_19 = std::slice::from_raw_parts(
                                    c"y".as_ptr(),
                                    (0..).take_while(|&i| *(c"y".as_ptr()).add(i) != 0).count() + 1
                                )
                                .to_vec()
                            )),
                        );
                        _elements.constructed();
                        std_variant_int__A__B__std_basic_string_char___double_::constructor_4_3(
                            &raw mut (*&raw mut __tmp_16)[3],
                            RvalueRef::bind(temporary!(__tmp_20, {
                                (&raw mut (*&raw mut __tmp_20).s).write(
                                    std::slice::from_raw_parts(
                                        c"z".as_ptr(),
                                        (0..).take_while(|&i| *(c"z".as_ptr()).add(i) != 0).count()
                                            + 1,
                                    )
                                    .to_vec(),
                                );
                                let _unwind = ::libcc2rs::UnwindGuard::new({
                                    let __field = &raw mut (*&raw mut __tmp_20).s;
                                    move || {
                                        Destructible::destroy(ReferenceBinding::bind_lvalue(
                                            __field.add(0),
                                        ));
                                    }
                                });
                                Constructor::construct(&raw mut (*&raw mut __tmp_20).v, ());
                                let _unwind = ::libcc2rs::UnwindGuard::new({
                                    let __field = &raw mut (*&raw mut __tmp_20).v;
                                    move || {
                                        Destructible::destroy(ReferenceBinding::bind_lvalue(
                                            __field.add(0),
                                        ));
                                    }
                                });
                            })),
                        );
                        _elements.constructed();
                        std_variant_int__A__B__std_basic_string_char___double_::constructor_4_4(
                            &raw mut (*&raw mut __tmp_16)[4],
                            RvalueRef::bind(temporary!(__tmp_21 = 3_f64)),
                        );
                        _elements.constructed();
                    })
                        as *const std_variant_int__A__B__std_basic_string_char___double_,
                    5,
                )))
                    .bind_parameter_object(),),
            )
        }
    );
    {
        let mut __begin1: RandomAccessIterator<
            std_variant_int__A__B__std_basic_string_char___double_,
        > = (all).begin();
        let mut __end1: RandomAccessIterator<
            std_variant_int__A__B__std_basic_string_char___double_,
        > = (all).end();
        'loop_: for _ in Iterator::new(
            (&mut __begin1).bind_lvalue(),
            (&mut __end1).bind_lvalue_const(),
        ) {
            let x: *mut std_variant_int__A__B__std_basic_string_char___double_ =
                &mut (*((Indirection::indirection((&mut __begin1).bind_lvalue_const())).as_ptr()
                    as *mut std_variant_int__A__B__std_basic_string_char___double_));
            show_222(LvalueRef::bind(x));
        }
    }
    {
        temporary!(__tmp_23: RandomAccessIterator<std_variant_int__A__B__std_basic_string_char___double_> = ZeroInitialization::zero_init());
        temporary!(__tmp_22: RandomAccessIterator<std_variant_int__A__B__std_basic_string_char___double_> = ZeroInitialization::zero_init());
        CxxVector::erase(
            (&mut all).bind_lvalue(),
            (temporary!(
                __tmp_22,
                Constructor::construct(
                    &raw mut __tmp_22,
                    ((temporary!(
                        __tmp_23,
                        Addition::addition(
                            &raw mut __tmp_23,
                            (&mut ((all).begin())).bind_lvalue_const(),
                            (&(1_isize)).bind_lvalue_const()
                        )
                    ))
                    .bind_lvalue_const(),)
                )
            ))
            .bind_parameter_object(),
        )
    };
    {
        let mut __begin1: RandomAccessIterator<
            std_variant_int__A__B__std_basic_string_char___double_,
        > = (all).begin();
        let mut __end1: RandomAccessIterator<
            std_variant_int__A__B__std_basic_string_char___double_,
        > = (all).end();
        'loop_: for _ in Iterator::new(
            (&mut __begin1).bind_lvalue(),
            (&mut __end1).bind_lvalue_const(),
        ) {
            let x: *mut std_variant_int__A__B__std_basic_string_char___double_ =
                &mut (*((Indirection::indirection((&mut __begin1).bind_lvalue_const())).as_ptr()
                    as *mut std_variant_int__A__B__std_basic_string_char___double_));
            show_222(LvalueRef::bind(x));
        }
    }
    object!(
        t,
        std_variant_std_monostate__T__std_unique_ptr_int__std_default_delete_int___::construct_1()
    );
    match ::libcc2rs::catch::<()>(&["i"], || unsafe {
        {
            temporary!(__tmp_24: i32 = ZeroInitialization::zero_init());
            {
                temporary!(__tmp_24 = 3);
                std_variant_std_monostate__T__std_unique_ptr_int__std_default_delete_int___::emplace_12_1_int_0 ( LvalueRef::bind(&raw mut t ) , RvalueRef ::bind ( & mut __tmp_24 ) , )
            }
        };
        ::libcc2rs::Flow::Next
    }) {
        Ok(::libcc2rs::Flow::Next) => {}
        Err(__caught) => {
            if let Some(__thrown) = __caught.get::<*mut i32>("i") {
                let mut i: i32 = *__thrown;
                libc:: printf ( c"%d %d %zu\n" .as_ptr() as *const libc::c_char ,   i   ,     std_variant_std_monostate__T__std_unique_ptr_int__std_default_delete_int___::valueless_by_exception ( LvalueRef::bind(&raw const t ) , ) as i32     ,   std_variant_std_monostate__T__std_unique_ptr_int__std_default_delete_int___::index ( LvalueRef::bind(&raw const t ) , )   , ) ;
            } else {
                unreachable!()
            }
        }
        _ => unreachable!(),
    };
    {
        temporary!(__tmp_26: i32 = ZeroInitialization::zero_init());
        temporary!(__tmp_25: std_unique_ptr_int__std_default_delete_int__ = ZeroInitialization::zero_init());
        {
            temporary!(__tmp_25, {
                temporary!(__tmp_26 = 4);
                make_unique_6(&raw mut __tmp_25, RvalueRef::bind(&mut __tmp_26))
            });
            std_variant_std_monostate__T__std_unique_ptr_int__std_default_delete_int___ :: operator_assign_11_class_std_unique_ptr_int__0_2_0 ( LvalueRef::bind(&raw mut t ) , RvalueRef ::bind ( & mut __tmp_25 ) , )
        }
    };
    libc::printf(
        c"%d\n".as_ptr() as *const libc::c_char,
        *((std_unique_ptr_int__std_default_delete_int__::operator_deref(LvalueRef::bind(
            &raw const (*((get_213(LvalueRef::bind(&mut t))).as_ptr()
                as *mut std_unique_ptr_int__std_default_delete_int__)),
        )))
        .as_ptr() as *mut i32),
    );
    object!(
        u,
        std_variant_std_monostate__T__std_unique_ptr_int__std_default_delete_int___::constructor_3(
            RvalueRef::bind(&mut t)
        )
    );
    libc::printf(
        c"%zu %d\n".as_ptr() as *const libc::c_char,
        std_variant_std_monostate__T__std_unique_ptr_int__std_default_delete_int___::index(
            LvalueRef::bind(&raw const u),
        ),
        ({
            let _p: *const std_unique_ptr_int__std_default_delete_int__ =
                (get_213(LvalueRef::bind(&mut t))).as_ptr()
                    as *mut std_unique_ptr_int__std_default_delete_int__;
            operator_eq_5(LvalueRef::bind(_p), std::ptr::null_mut())
        }) as i32,
    );
    const _: () = assert!(
        true,
        "sizeof(std::variant<int, char>) == 8 &&\n                std::is_trivially_copyable_v<std::variant<int, char>>"
    );;
    0
}
pub unsafe fn allocator_max_size_223(_a0: LvalueRef<Const<CxxAllocator<i32>>>) -> usize {
    let _a0 = _a0.as_ptr() as *const CxxAllocator<i32>;
    return (((-1_i32 as usize) as usize).wrapping_div(2_usize) as u64)
        .wrapping_div(::std::mem::size_of::<i32>() as u64) as usize;
}
pub unsafe fn allocator_max_size_224(
    _a0: LvalueRef<Const<CxxAllocator<std_variant_int__A__B__std_basic_string_char___double_>>>,
) -> usize {
    let _a0 =
        _a0.as_ptr() as *const CxxAllocator<std_variant_int__A__B__std_basic_string_char___double_>;
    return (((-1_i32 as usize) as usize).wrapping_div(2_usize) as u64).wrapping_div(
        ::std::mem::size_of::<std_variant_int__A__B__std_basic_string_char___double_>() as u64,
    ) as usize;
}
pub unsafe fn allocator_construct_225(
    _a0: LvalueRef<CxxAllocator<i32>>,
    mut object: *mut i32,
    args: LvalueRef<Const<i32>>,
) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<i32>;
    let args = args.as_ptr() as *const i32;
    {
        let __p: *mut i32 = (object as *mut ::libc::c_void).cast();
        (__p).write(*args);
        __p
    };
}
pub unsafe fn allocator_construct_226(
    _a0: LvalueRef<CxxAllocator<std_variant_int__A__B__std_basic_string_char___double_>>,
    mut object: *mut std_variant_int__A__B__std_basic_string_char___double_,
    args: LvalueRef<Const<std_variant_int__A__B__std_basic_string_char___double_>>,
) {
    let _a0 =
        _a0.as_ptr() as *mut CxxAllocator<std_variant_int__A__B__std_basic_string_char___double_>;
    let args = args.as_ptr() as *const std_variant_int__A__B__std_basic_string_char___double_;
    {
        let __p: *mut std_variant_int__A__B__std_basic_string_char___double_ =
            (object as *mut ::libc::c_void).cast();
        std_variant_int__A__B__std_basic_string_char___double_::constructor_2(
            __p,
            LvalueRef::bind(args),
        );
        __p
    };
}
pub unsafe fn allocator_construct_227(
    _a0: LvalueRef<CxxAllocator<i32>>,
    mut object: *mut i32,
    args: RvalueRef<i32>,
) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<i32>;
    let args = args.as_ptr() as *mut i32;
    {
        let __p: *mut i32 = (object as *mut ::libc::c_void).cast();
        (__p).write(*args);
        __p
    };
}
pub unsafe fn allocator_construct_228(
    _a0: LvalueRef<CxxAllocator<std_variant_int__A__B__std_basic_string_char___double_>>,
    mut object: *mut std_variant_int__A__B__std_basic_string_char___double_,
    args: RvalueRef<std_variant_int__A__B__std_basic_string_char___double_>,
) {
    let _a0 =
        _a0.as_ptr() as *mut CxxAllocator<std_variant_int__A__B__std_basic_string_char___double_>;
    let args = args.as_ptr() as *mut std_variant_int__A__B__std_basic_string_char___double_;
    {
        let __p: *mut std_variant_int__A__B__std_basic_string_char___double_ =
            (object as *mut ::libc::c_void).cast();
        std_variant_int__A__B__std_basic_string_char___double_::constructor_3(
            __p,
            RvalueRef::bind(args),
        );
        __p
    };
}
pub unsafe fn allocator_destroy_229(_a0: LvalueRef<CxxAllocator<i32>>, mut object: *mut i32) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<i32>;
}
pub unsafe fn allocator_destroy_230(
    _a0: LvalueRef<CxxAllocator<std_variant_int__A__B__std_basic_string_char___double_>>,
    mut object: *mut std_variant_int__A__B__std_basic_string_char___double_,
) {
    let _a0 =
        _a0.as_ptr() as *mut CxxAllocator<std_variant_int__A__B__std_basic_string_char___double_>;
    Destructible::destroy(ReferenceBinding::bind_lvalue(object));
}
pub unsafe fn throwing_allocator_allocate_231(
    self_: LvalueRef<CxxAllocator<i32>>,
    mut n: usize,
    mut _a2: *const ::libc::c_void,
) -> *mut i32 {
    let self_ = self_.as_ptr() as *mut CxxAllocator<i32>;
    if (n)
        > ((9223372036854775807_usize as u64).wrapping_div(::std::mem::size_of::<i32>() as u64)
            as usize)
    {
        ::libcc2rs::throw_unsafe(
            {
                let __p: *mut std_bad_array_new_length =
                    Box::leak(Box::new(<std_bad_array_new_length>::zero_init()));
                std_bad_array_new_length::constructor_1(__p);
                __p
            },
            "std::bad_array_new_length",
            [
                ("St20bad_array_new_length", |__p| Box::new(__p)),
                ("St9bad_alloc", |__p| {
                    Box::new(base_ptr!(__p, __base) as *mut std_bad_alloc)
                }),
                ("St9exception", |__p| {
                    Box::new(base_ptr!(__p, __base.__base) as *mut std_exception)
                }),
            ],
        );
    }
    if (n)
        > ((((1_usize) << (47)) as u64).wrapping_div(::std::mem::size_of::<i32>() as u64) as usize)
    {
        throwing___throw_bad_alloc_232();
    }
    return <CxxAllocator<i32> as Cpp17Allocator>::allocate((self_).bind_lvalue(), n);
}
pub unsafe fn throwing_allocator_allocate_233(
    self_: LvalueRef<CxxAllocator<std_variant_int__A__B__std_basic_string_char___double_>>,
    mut n: usize,
    mut _a2: *const ::libc::c_void,
) -> *mut std_variant_int__A__B__std_basic_string_char___double_ {
    let self_ =
        self_.as_ptr() as *mut CxxAllocator<std_variant_int__A__B__std_basic_string_char___double_>;
    if (n)
        > ((9223372036854775807_usize as u64).wrapping_div(::std::mem::size_of::<
            std_variant_int__A__B__std_basic_string_char___double_,
        >() as u64) as usize)
    {
        ::libcc2rs::throw_unsafe(
            {
                let __p: *mut std_bad_array_new_length =
                    Box::leak(Box::new(<std_bad_array_new_length>::zero_init()));
                std_bad_array_new_length::constructor_1(__p);
                __p
            },
            "std::bad_array_new_length",
            [
                ("St20bad_array_new_length", |__p| Box::new(__p)),
                ("St9bad_alloc", |__p| {
                    Box::new(base_ptr!(__p, __base) as *mut std_bad_alloc)
                }),
                ("St9exception", |__p| {
                    Box::new(base_ptr!(__p, __base.__base) as *mut std_exception)
                }),
            ],
        );
    }
    if (n)
        > ((((1_usize) << (47)) as u64).wrapping_div(::std::mem::size_of::<
            std_variant_int__A__B__std_basic_string_char___double_,
        >() as u64) as usize)
    {
        throwing___throw_bad_alloc_232();
    }
    return <CxxAllocator<std_variant_int__A__B__std_basic_string_char___double_ > as Cpp17Allocator>::allocate((self_ ).bind_lvalue(),  n  ) ;
}
pub unsafe fn throwing___throw_bad_alloc_232() {
    ::libcc2rs::throw_unsafe(
        {
            let __p: *mut std_bad_alloc = Box::leak(Box::new(<std_bad_alloc>::zero_init()));
            std_bad_alloc::constructor_1(__p);
            __p
        },
        "std::bad_alloc",
        [
            ("St9bad_alloc", |__p| Box::new(__p)),
            ("St9exception", |__p| {
                Box::new(base_ptr!(__p, __base) as *mut std_exception)
            }),
        ],
    );
}
pub unsafe fn throwing___throw_bad_variant_access_212() {
    ::libcc2rs::throw_unsafe(
        {
            let __p: *mut std_bad_variant_access =
                Box::leak(Box::new(<std_bad_variant_access>::zero_init()));
            std_bad_variant_access::constructor_1(__p);
            __p
        },
        "std::bad_variant_access",
        [
            ("St18bad_variant_access", |__p| Box::new(__p)),
            ("St9exception", |__p| {
                Box::new(base_ptr!(__p, __base) as *mut std_exception)
            }),
        ],
    );
}
pub unsafe fn allocator_operator_EqualEqual_234(
    _a0: LvalueRef<Const<CxxAllocator<i32>>>,
    _a1: LvalueRef<Const<CxxAllocator<i32>>>,
) -> bool {
    let _a0 = _a0.as_ptr() as *const CxxAllocator<i32>;
    let _a1 = _a1.as_ptr() as *const CxxAllocator<i32>;
    return true;
}
impl Constructor<(RvalueRef<Self>,)> for A {
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_ptr() as *mut Self;
        A::constructor_3(__return, RvalueRef::bind(args));
    }
}
impl Constructor<(RvalueRef<Self>,)> for B {
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_ptr() as *mut Self;
        B::constructor_3(__return, RvalueRef::bind(args));
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)>
    for std_variant_int__A__B__std_basic_string_char___double_
{
    unsafe fn construct(__return: *mut Self, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.as_ptr() as *const Self;
        std_variant_int__A__B__std_basic_string_char___double_::constructor_2(
            __return,
            LvalueRef::bind(args),
        );
    }
}
impl Constructor<(RvalueRef<Self>,)> for std_variant_int__A__B__std_basic_string_char___double_ {
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_ptr() as *mut Self;
        std_variant_int__A__B__std_basic_string_char___double_::constructor_3(
            __return,
            RvalueRef::bind(args),
        );
    }
}
impl Destructible for std___cpp2rust_union_false__T__std_unique_ptr_int__std_default_delete_int___ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        unreachable!(
            "std___cpp2rust_union_false__T__std_unique_ptr_int__std_default_delete_int___::destroy is never defined"
        )
    }
}
impl Destructible for std___cpp2rust_union_false__std_unique_ptr_int__std_default_delete_int___ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        unreachable!(
            "std___cpp2rust_union_false__std_unique_ptr_int__std_default_delete_int___::destroy is never defined"
        )
    }
}
impl MoveAssignable
    for std_variant_std_monostate__T__std_unique_ptr_int__std_default_delete_int___
{
    unsafe fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!(
            "std_variant_std_monostate__T__std_unique_ptr_int__std_default_delete_int___::move_assign is never defined"
        )
    }
}
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const in_place_index_0);
    std::cell::LazyCell::force(&*&raw const in_place_index_1);
    std::cell::LazyCell::force(&*&raw const in_place_index_2);
    std::cell::LazyCell::force(&*&raw const in_place_index_3);
    std::cell::LazyCell::force(&*&raw const in_place_index_4);
    std::cell::LazyCell::force(&*&raw const variant_npos_26);
    std::cell::LazyCell::force(&*&raw const __trivial_28);
    std::cell::LazyCell::force(&*&raw const __copies_34);
    std::cell::LazyCell::force(&*&raw const __moves_40);
    std::cell::LazyCell::force(&*&raw const __copy_assigns_46);
    std::cell::LazyCell::force(&*&raw const __move_assigns_52);
    std::cell::LazyCell::force(&*&raw const __trivial_68);
    std::cell::LazyCell::force(&*&raw const __copies_72);
    std::cell::LazyCell::force(&*&raw const __moves_76);
    std::cell::LazyCell::force(&*&raw const __copy_assigns_80);
    std::cell::LazyCell::force(&*&raw const __move_assigns_84);
    std::cell::LazyCell::force(&*&raw const __trivial_91);
    std::cell::LazyCell::force(&*&raw const __copies_93);
    std::cell::LazyCell::force(&*&raw const __moves_95);
    std::cell::LazyCell::force(&*&raw const __copy_assigns_97);
    std::cell::LazyCell::force(&*&raw const __move_assigns_99);
    std::cell::LazyCell::force(&*&raw const variant_size_v_101);
    std::cell::LazyCell::force(&*&raw const __cpp2rust_moves_into_variant_105);
    std::cell::LazyCell::force(&*&raw const __cpp2rust_moves_into_variant_107);
    std::cell::LazyCell::force(&*&raw const __cpp2rust_moves_into_variant_108);
    std::cell::LazyCell::force(&*&raw const __cpp2rust_moves_into_variant_110);
    std::cell::LazyCell::force(&*&raw const __cpp2rust_moves_into_variant_111);
    std::cell::LazyCell::force(&*&raw const __cpp2rust_moves_into_variant_112);
    std::cell::LazyCell::force(&*&raw const __cpp2rust_moves_into_variant_113);
    std::cell::LazyCell::force(&*&raw const __cpp2rust_is_made_first_115);
    std::cell::LazyCell::force(&*&raw const __cpp2rust_is_made_first_119);
    std::cell::LazyCell::force(&*&raw const __cpp2rust_is_made_first_123);
    std::cell::LazyCell::force(&*&raw const __cpp2rust_is_made_first_127);
    std::cell::LazyCell::force(&*&raw const __cpp2rust_is_made_first_131);
    std::cell::LazyCell::force(&*&raw const __cpp2rust_is_made_first_135);
    std::cell::LazyCell::force(&*&raw const __cpp2rust_is_made_first_139);
    std::cell::LazyCell::force(&*&raw const __cpp2rust_is_trivial_alternative_33);
    std::cell::LazyCell::force(&*&raw const __cpp2rust_is_trivial_alternative_32);
    std::cell::LazyCell::force(&*&raw const __cpp2rust_is_trivial_alternative_31);
    std::cell::LazyCell::force(&*&raw const __cpp2rust_is_trivial_alternative_30);
    std::cell::LazyCell::force(&*&raw const __cpp2rust_is_trivial_alternative_29);
    std::cell::LazyCell::force(&*&raw const __cpp2rust_is_trivial_alternative_71);
    std::cell::LazyCell::force(&*&raw const __cpp2rust_is_trivial_alternative_70);
    std::cell::LazyCell::force(&*&raw const __cpp2rust_is_trivial_alternative_69);
    std::cell::LazyCell::force(&*&raw const __cpp2rust_is_trivial_alternative_92);
}
