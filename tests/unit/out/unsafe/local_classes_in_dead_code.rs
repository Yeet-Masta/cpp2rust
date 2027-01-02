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
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_type_info {
    name_: *const libc::c_char,
}
impl std_type_info {
    pub unsafe fn constructor_1(this: *mut Self, mut name: *const libc::c_char) {
        (&raw mut (*this).name_).write(name);
    }
    pub unsafe fn name(this: LvalueRef<Const<Self>>) -> *const libc::c_char {
        let this = this.as_ptr() as *const std_type_info;
        return (*this).name_;
    }
    pub unsafe fn before(
        this: LvalueRef<Const<Self>>,
        other: LvalueRef<Const<std_type_info>>,
    ) -> bool {
        let this = this.as_ptr() as *const std_type_info;
        let other = other.as_ptr() as *const std_type_info;
        return (std_type_info::__compare(LvalueRef::bind(this), LvalueRef::bind(other))) < (0);
    }
    pub unsafe fn hash_code(this: LvalueRef<Const<Self>>) -> usize {
        let this = this.as_ptr() as *const std_type_info;
        let mut hash: usize = 14695981039346656037_u64 as usize;
        {
            let mut c: *const libc::c_char = (*this).name_;
            'loop_: while ((*c) as i32) != (0) {
                'for_body: {
                    hash = (((hash) ^ (((*c) as u8) as usize)) as u64)
                        .wrapping_mul(1099511628211_u64 as u64) as usize;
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
        let this = this.as_ptr() as *const std_type_info;
        let other = other.as_ptr() as *const std_type_info;
        return (std_type_info::__compare(LvalueRef::bind(this), LvalueRef::bind(other))) == (0);
    }
    pub unsafe fn operator_ne(
        this: LvalueRef<Const<Self>>,
        other: LvalueRef<Const<std_type_info>>,
    ) -> bool {
        let this = this.as_ptr() as *const std_type_info;
        let other = other.as_ptr() as *const std_type_info;
        return (std_type_info::__compare(LvalueRef::bind(this), LvalueRef::bind(other))) != (0);
    }
    unsafe fn __compare(
        this: LvalueRef<Const<Self>>,
        other: LvalueRef<Const<std_type_info>>,
    ) -> i32 {
        let this = this.as_ptr() as *const std_type_info;
        let other = other.as_ptr() as *const std_type_info;
        let mut a: *const libc::c_char = (*this).name_;
        let mut b: *const libc::c_char = (*other).name_;
        'loop_: while (((*a) as i32) != (0)) && (((*a) as i32) == ((*b) as i32)) {
            a.prefix_inc();
            b.prefix_inc();
        }
        return (((*a) as u8) as i32) - (((*b) as u8) as i32);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[virtual_delete]
#[memberwise(copy_assign, move_assign)]
pub struct std_bad_typeid {
    pub __base: std_exception,
}
impl std_bad_typeid {
    const __VTABLE_0: std_exception_VTable = std_exception_VTable {
        __type: TypeInfo::of::<std_bad_typeid>(c"St10bad_typeid"),
        __cast: |__this, __type| unsafe {
            let __p = derived_ptr!(__this, std_bad_typeid, __base) as *mut std_bad_typeid;
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<std_bad_typeid>() {
                return __p.cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |__this| unsafe {
            let __p = derived_ptr!(__this, std_bad_typeid, __base) as *mut std_bad_typeid;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
            ::std::mem::drop(Box::from_raw(__p));
        },
        __destroy: |__this| unsafe {
            let __p = derived_ptr!(__this, std_bad_typeid, __base) as *mut std_bad_typeid;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        what: |__this| unsafe {
            std_bad_typeid::what(LvalueRef::bind(derived_ptr!(
                __this.as_ptr() as *const std_exception,
                std_bad_typeid,
                __base
            ) as *const std_bad_typeid))
        },
    };
    pub unsafe fn what_virtual(this: LvalueRef<Const<std_bad_typeid>>) -> *const libc::c_char {
        std_exception::what_virtual(LvalueRef::bind(base_ptr!(
            this.as_ptr() as *const std_bad_typeid,
            __base
        ) as *const std_exception))
    }
}
impl std_bad_typeid {
    unsafe fn delete_virtual(__p: *mut std_bad_typeid) {
        let __p = base_ptr!(__p, __base) as *mut std_exception;
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl std_bad_typeid {
    unsafe fn destroy_virtual(this: LvalueRef<std_bad_typeid>) {
        let __p = this.as_ptr() as *mut std_bad_typeid;
        let __p = base_ptr!(__p, __base) as *mut std_exception;
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl std_bad_typeid {
    pub unsafe fn what(this: LvalueRef<Const<Self>>) -> *const libc::c_char {
        let this = this.as_ptr() as *const std_bad_typeid;
        return c"std::bad_typeid".as_ptr();
    }
    pub unsafe fn constructor_2(this: *mut Self, _a0: LvalueRef<Const<std_bad_typeid>>) {
        let _a0 = _a0.as_ptr() as *const std_bad_typeid;
        std_exception::constructor_2(&raw mut (*this).__base, LvalueRef::bind(&(*_a0).__base));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&std_bad_typeid::__VTABLE_0));
    }
    pub unsafe fn constructor_3(this: *mut Self, _a0: RvalueRef<std_bad_typeid>) {
        let _a0 = _a0.as_ptr() as *mut std_bad_typeid;
        std_exception::constructor_2(&raw mut (*this).__base, LvalueRef::bind(&mut (*_a0).__base));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&std_bad_typeid::__VTABLE_0));
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        std_exception::constructor_1(&raw mut (*this).__base);
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&std_bad_typeid::__VTABLE_0));
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_in_place_type_t_ThrowOnCopy_ {
    __empty: EmptyObject,
}
pub static mut in_place_type_0: std::cell::LazyCell<std_in_place_type_t_ThrowOnCopy_> =
    std::cell::LazyCell::new(|| unsafe { <std_in_place_type_t_ThrowOnCopy_>::default() });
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
pub static mut in_place_index_1: std::cell::LazyCell<std_in_place_index_t_0_> =
    std::cell::LazyCell::new(|| unsafe { <std_in_place_index_t_0_>::default() });
pub static mut in_place_index_2: std::cell::LazyCell<std_in_place_index_t_1_> =
    std::cell::LazyCell::new(|| unsafe { <std_in_place_index_t_1_>::default() });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___any_construct {
    __empty: EmptyObject,
}
pub static mut value_3: std::cell::LazyCell<libc::c_char> =
    std::cell::LazyCell::new(|| unsafe { 0 as libc::c_char });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___any_tag_ThrowOnCopy_ {
    __empty: EmptyObject,
}
pub static mut value_4: std::cell::LazyCell<libc::c_char> =
    std::cell::LazyCell::new(|| unsafe { 0 as libc::c_char });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___any_tag_X_ {
    __empty: EmptyObject,
}
pub static mut value_5: std::cell::LazyCell<libc::c_char> =
    std::cell::LazyCell::new(|| unsafe { 0 as libc::c_char });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___any_tag_ThrowOnCopy__2 {
    __empty: EmptyObject,
}
pub static mut value_6: std::cell::LazyCell<libc::c_char> =
    std::cell::LazyCell::new(|| unsafe { 0 as libc::c_char });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___any_tag_ThrowOnCopy__3 {
    __empty: EmptyObject,
}
#[repr(C)]
#[derive(TypeTraits, CppRecord, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
pub struct std___any_value {
    pub __vptr: VPtr<std___any_value_VTable>,
}
pub struct std___any_value_VTable {
    pub __type: TypeInfo,
    pub __cast: unsafe fn(*mut std___any_value, ::std::any::TypeId) -> *mut (),
    pub __delete: unsafe fn(*mut std___any_value),
    pub __destroy: unsafe fn(*mut std___any_value),
    pub clone: unsafe fn(LvalueRef<Const<std___any_value>>) -> *mut std___any_value,
    pub tag: unsafe fn(LvalueRef<Const<std___any_value>>) -> *const libc::c_char,
    pub type_: unsafe fn(LvalueRef<Const<std___any_value>>) -> LvalueRef<Const<std_type_info>>,
}
impl std___any_value {
    const __VTABLE_0: std___any_value_VTable = std___any_value_VTable {
        __type: TypeInfo::of::<std___any_value>(c"St11__any_value"),
        __cast: |__this, __type| unsafe {
            let __p = __this;
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |_| pure_virtual_call(),
        __destroy: |_| pure_virtual_call(),
        clone: |__this| pure_virtual_call(),
        tag: |__this| pure_virtual_call(),
        type_: |__this| pure_virtual_call(),
    };
    pub unsafe fn clone_virtual(this: LvalueRef<Const<std___any_value>>) -> *mut std___any_value {
        let __f = (*(this.as_ptr() as *const std___any_value))
            .__vptr
            .get()
            .clone;
        __f(this)
    }
    pub unsafe fn tag_virtual(this: LvalueRef<Const<std___any_value>>) -> *const libc::c_char {
        let __f = (*(this.as_ptr() as *const std___any_value))
            .__vptr
            .get()
            .tag;
        __f(this)
    }
    pub unsafe fn type__virtual(
        this: LvalueRef<Const<std___any_value>>,
    ) -> LvalueRef<Const<std_type_info>> {
        let __f = (*(this.as_ptr() as *const std___any_value))
            .__vptr
            .get()
            .type_;
        __f(this)
    }
}
impl std___any_value {
    unsafe fn delete_virtual(__p: *mut std___any_value) {
        let __p = __p as *mut std___any_value;
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl std___any_value {
    unsafe fn destroy_virtual(this: LvalueRef<std___any_value>) {
        let __p = this.as_ptr() as *mut std___any_value;
        let __p = __p as *mut std___any_value;
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl std___any_value {
    pub unsafe fn constructor_2(this: *mut Self, _a0: LvalueRef<Const<std___any_value>>) {
        let _a0 = _a0.as_ptr() as *const std___any_value;
        (&raw mut (*this).__vptr).write(VPtr::new(&std___any_value::__VTABLE_0));
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).__vptr).write(VPtr::new(&std___any_value::__VTABLE_0));
    }
}
impl Destructible for std___any_value {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std___any_value;
        (&raw mut (*this).__vptr).write(VPtr::new(&std___any_value::__VTABLE_0));
    }
    unsafe fn delete_object(this: *mut Self) {
        Self::delete_virtual(this)
    }
}
impl std___any_holder_ThrowOnCopy_ {
    pub unsafe fn constructor_1_1(
        this: *mut Self,
        mut _a0: std___any_construct,
        args: LvalueRef<ThrowOnCopy_7>,
    ) {
        let args = args.as_ptr() as *mut ThrowOnCopy_7;
        std___any_value::constructor_1(&raw mut (*this).__base);
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
        (&raw mut (*this).__base.__vptr)
            .write(VPtr::new(&std___any_holder_ThrowOnCopy_::__VTABLE_0));
        ThrowOnCopy_7::constructor_2(&raw mut (*this).value, LvalueRef::bind(args));
    }
}
impl std___any_holder_ThrowOnCopy_ {
    pub unsafe fn constructor_1_2(
        this: *mut Self,
        mut _a0: std___any_construct,
        args: LvalueRef<Const<ThrowOnCopy_7>>,
    ) {
        let args = args.as_ptr() as *const ThrowOnCopy_7;
        std___any_value::constructor_1(&raw mut (*this).__base);
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
        (&raw mut (*this).__base.__vptr)
            .write(VPtr::new(&std___any_holder_ThrowOnCopy_::__VTABLE_0));
        ThrowOnCopy_7::constructor_2(&raw mut (*this).value, LvalueRef::bind(args));
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[virtual_delete]
#[memberwise(copy_assign, move_assign)]
pub struct std___any_holder_ThrowOnCopy_ {
    pub __base: std___any_value,
    pub value: ThrowOnCopy_7,
}
impl std___any_holder_ThrowOnCopy_ {
    const __VTABLE_0: std___any_value_VTable = std___any_value_VTable {__type: TypeInfo::of::<std___any_holder_ThrowOnCopy_>(c"St12__any_holderIZ3badISt3anySt7variantIJiS1_St10shared_ptrIiESt8functionIFivEEEEEbRT0_E11ThrowOnCopyE"),__cast: |__this, __type| unsafe { let __p =  derived_ptr!(__this, std___any_holder_ThrowOnCopy_, __base) as *mut std___any_holder_ThrowOnCopy_  ; if __type == ::std::any::TypeId::of::<()>() { return __p.cast(); }if __type == ::std::any::TypeId::of::<std___any_holder_ThrowOnCopy_>() { return __p.cast(); } ::core::ptr::null_mut() },__delete: |__this| unsafe { let __p =  derived_ptr!(__this, std___any_holder_ThrowOnCopy_, __base) as *mut std___any_holder_ThrowOnCopy_  ; Destructible::destroy(ReferenceBinding::bind_lvalue(__p)); ::std::mem::drop(Box::from_raw(__p)); },__destroy: |__this| unsafe { let __p =  derived_ptr!(__this, std___any_holder_ThrowOnCopy_, __base) as *mut std___any_holder_ThrowOnCopy_  ; Destructible::destroy(ReferenceBinding::bind_lvalue(__p)) },clone: |__this, | unsafe { std___any_holder_ThrowOnCopy_::clone(LvalueRef::bind( derived_ptr!( __this.as_ptr() as *const std___any_value  , std___any_holder_ThrowOnCopy_, __base) as *const std___any_holder_ThrowOnCopy_  ), ) },tag: |__this, | unsafe { std___any_holder_ThrowOnCopy_::tag(LvalueRef::bind( derived_ptr!( __this.as_ptr() as *const std___any_value  , std___any_holder_ThrowOnCopy_, __base) as *const std___any_holder_ThrowOnCopy_  ), ) },type_: |__this, | unsafe { std___any_holder_ThrowOnCopy_::type_(LvalueRef::bind( derived_ptr!( __this.as_ptr() as *const std___any_value  , std___any_holder_ThrowOnCopy_, __base) as *const std___any_holder_ThrowOnCopy_  ), ) },};
    pub unsafe fn clone_virtual(
        this: LvalueRef<Const<std___any_holder_ThrowOnCopy_>>,
    ) -> *mut std___any_value {
        std___any_value::clone_virtual(LvalueRef::bind(base_ptr!(
            this.as_ptr() as *const std___any_holder_ThrowOnCopy_,
            __base
        ) as *const std___any_value))
    }
    pub unsafe fn tag_virtual(
        this: LvalueRef<Const<std___any_holder_ThrowOnCopy_>>,
    ) -> *const libc::c_char {
        std___any_value::tag_virtual(LvalueRef::bind(base_ptr!(
            this.as_ptr() as *const std___any_holder_ThrowOnCopy_,
            __base
        ) as *const std___any_value))
    }
    pub unsafe fn type__virtual(
        this: LvalueRef<Const<std___any_holder_ThrowOnCopy_>>,
    ) -> LvalueRef<Const<std_type_info>> {
        std___any_value::type__virtual(LvalueRef::bind(base_ptr!(
            this.as_ptr() as *const std___any_holder_ThrowOnCopy_,
            __base
        ) as *const std___any_value))
    }
}
impl std___any_holder_ThrowOnCopy_ {
    unsafe fn delete_virtual(__p: *mut std___any_holder_ThrowOnCopy_) {
        let __p = base_ptr!(__p, __base) as *mut std___any_value;
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl std___any_holder_ThrowOnCopy_ {
    unsafe fn destroy_virtual(this: LvalueRef<std___any_holder_ThrowOnCopy_>) {
        let __p = this.as_ptr() as *mut std___any_holder_ThrowOnCopy_;
        let __p = base_ptr!(__p, __base) as *mut std___any_value;
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl std___any_holder_ThrowOnCopy_ {
    pub unsafe fn clone(this: LvalueRef<Const<Self>>) -> *mut std___any_value {
        let this = this.as_ptr() as *const std___any_holder_ThrowOnCopy_;
        return base_ptr!(
            {
                let __p: *mut std___any_holder_ThrowOnCopy_ =
                    Box::leak(Box::new(<std___any_holder_ThrowOnCopy_>::zero_init()));
                std___any_holder_ThrowOnCopy_::constructor_1_2(
                    __p,
                    <std___any_construct>::default(),
                    LvalueRef::bind(&(*this).value),
                );
                __p
            },
            __base
        ) as *mut std___any_value;
    }
    pub unsafe fn tag(this: LvalueRef<Const<Self>>) -> *const libc::c_char {
        let this = this.as_ptr() as *const std___any_holder_ThrowOnCopy_;
        return &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut value_3))
            as *const libc::c_char;
    }
    pub unsafe fn type_(this: LvalueRef<Const<Self>>) -> LvalueRef<Const<std_type_info>> {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.as_ptr() as *const std___any_holder_ThrowOnCopy_;
        return LvalueRef ::bind (  (type_info_of_8 ( c"Z3badISt3anySt7variantIJiS0_St10shared_ptrIiESt8functionIFivEEEEEbRT0_E11ThrowOnCopy" .as_ptr() , ) ).as_ptr() as *const std_type_info   ) ;
    }
    pub unsafe fn constructor_3(
        this: *mut Self,
        _a0: LvalueRef<Const<std___any_holder_ThrowOnCopy_>>,
    ) {
        let _a0 = _a0.as_ptr() as *const std___any_holder_ThrowOnCopy_;
        std___any_value::constructor_2(&raw mut (*this).__base, LvalueRef::bind(&(*_a0).__base));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
        (&raw mut (*this).__base.__vptr)
            .write(VPtr::new(&std___any_holder_ThrowOnCopy_::__VTABLE_0));
        ThrowOnCopy_7::constructor_2(&raw mut (*this).value, LvalueRef::bind(&(*_a0).value));
    }
    pub unsafe fn constructor_4(this: *mut Self, _a0: RvalueRef<std___any_holder_ThrowOnCopy_>) {
        let _a0 = _a0.as_ptr() as *mut std___any_holder_ThrowOnCopy_;
        std___any_value::constructor_2(
            &raw mut (*this).__base,
            LvalueRef::bind(&mut (*_a0).__base),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
        (&raw mut (*this).__base.__vptr)
            .write(VPtr::new(&std___any_holder_ThrowOnCopy_::__VTABLE_0));
        ThrowOnCopy_7::constructor_2(&raw mut (*this).value, LvalueRef::bind(&(*_a0).value));
    }
}
impl std___any_holder_X_ {
    pub unsafe fn constructor_1_1(
        this: *mut Self,
        mut _a0: std___any_construct,
        args: RvalueRef<X_9>,
    ) {
        let args = args.as_ptr() as *mut X_9;
        std___any_value::constructor_1(&raw mut (*this).__base);
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&std___any_holder_X_::__VTABLE_0));
        (&raw mut (*this).value).write(*args);
    }
}
impl std___any_holder_X_ {
    pub unsafe fn constructor_1_2(
        this: *mut Self,
        mut _a0: std___any_construct,
        args: LvalueRef<Const<X_9>>,
    ) {
        let args = args.as_ptr() as *const X_9;
        std___any_value::constructor_1(&raw mut (*this).__base);
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&std___any_holder_X_::__VTABLE_0));
        (&raw mut (*this).value).write(*args);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[virtual_delete]
#[memberwise(copy_assign, move_assign)]
pub struct std___any_holder_X_ {
    pub __base: std___any_value,
    pub value: X_9,
}
impl std___any_holder_X_ {
    const __VTABLE_0: std___any_value_VTable = std___any_value_VTable {__type: TypeInfo::of::<std___any_holder_X_>(c"St12__any_holderIZ3badISt3anySt7variantIJiS1_St10shared_ptrIiESt8functionIFivEEEEEbRT0_E1XE"),__cast: |__this, __type| unsafe { let __p =  derived_ptr!(__this, std___any_holder_X_, __base) as *mut std___any_holder_X_  ; if __type == ::std::any::TypeId::of::<()>() { return __p.cast(); }if __type == ::std::any::TypeId::of::<std___any_holder_X_>() { return __p.cast(); } ::core::ptr::null_mut() },__delete: |__this| unsafe { let __p =  derived_ptr!(__this, std___any_holder_X_, __base) as *mut std___any_holder_X_  ; Destructible::destroy(ReferenceBinding::bind_lvalue(__p)); ::std::mem::drop(Box::from_raw(__p)); },__destroy: |__this| unsafe { let __p =  derived_ptr!(__this, std___any_holder_X_, __base) as *mut std___any_holder_X_  ; Destructible::destroy(ReferenceBinding::bind_lvalue(__p)) },clone: |__this, | unsafe { std___any_holder_X_::clone(LvalueRef::bind( derived_ptr!( __this.as_ptr() as *const std___any_value  , std___any_holder_X_, __base) as *const std___any_holder_X_  ), ) },tag: |__this, | unsafe { std___any_holder_X_::tag(LvalueRef::bind( derived_ptr!( __this.as_ptr() as *const std___any_value  , std___any_holder_X_, __base) as *const std___any_holder_X_  ), ) },type_: |__this, | unsafe { std___any_holder_X_::type_(LvalueRef::bind( derived_ptr!( __this.as_ptr() as *const std___any_value  , std___any_holder_X_, __base) as *const std___any_holder_X_  ), ) },};
    pub unsafe fn clone_virtual(
        this: LvalueRef<Const<std___any_holder_X_>>,
    ) -> *mut std___any_value {
        std___any_value::clone_virtual(LvalueRef::bind(base_ptr!(
            this.as_ptr() as *const std___any_holder_X_,
            __base
        ) as *const std___any_value))
    }
    pub unsafe fn tag_virtual(this: LvalueRef<Const<std___any_holder_X_>>) -> *const libc::c_char {
        std___any_value::tag_virtual(LvalueRef::bind(base_ptr!(
            this.as_ptr() as *const std___any_holder_X_,
            __base
        ) as *const std___any_value))
    }
    pub unsafe fn type__virtual(
        this: LvalueRef<Const<std___any_holder_X_>>,
    ) -> LvalueRef<Const<std_type_info>> {
        std___any_value::type__virtual(LvalueRef::bind(base_ptr!(
            this.as_ptr() as *const std___any_holder_X_,
            __base
        ) as *const std___any_value))
    }
}
impl std___any_holder_X_ {
    unsafe fn delete_virtual(__p: *mut std___any_holder_X_) {
        let __p = base_ptr!(__p, __base) as *mut std___any_value;
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl std___any_holder_X_ {
    unsafe fn destroy_virtual(this: LvalueRef<std___any_holder_X_>) {
        let __p = this.as_ptr() as *mut std___any_holder_X_;
        let __p = base_ptr!(__p, __base) as *mut std___any_value;
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl std___any_holder_X_ {
    pub unsafe fn clone(this: LvalueRef<Const<Self>>) -> *mut std___any_value {
        let this = this.as_ptr() as *const std___any_holder_X_;
        return base_ptr!(
            {
                let __p: *mut std___any_holder_X_ =
                    Box::leak(Box::new(<std___any_holder_X_>::zero_init()));
                std___any_holder_X_::constructor_1_2(
                    __p,
                    <std___any_construct>::default(),
                    LvalueRef::bind(&(*this).value),
                );
                __p
            },
            __base
        ) as *mut std___any_value;
    }
    pub unsafe fn tag(this: LvalueRef<Const<Self>>) -> *const libc::c_char {
        let this = this.as_ptr() as *const std___any_holder_X_;
        return &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut value_4))
            as *const libc::c_char;
    }
    pub unsafe fn type_(this: LvalueRef<Const<Self>>) -> LvalueRef<Const<std_type_info>> {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.as_ptr() as *const std___any_holder_X_;
        return LvalueRef::bind(
            (type_info_of_8(
                c"Z3badISt3anySt7variantIJiS0_St10shared_ptrIiESt8functionIFivEEEEEbRT0_E1X"
                    .as_ptr(),
            ))
            .as_ptr() as *const std_type_info,
        );
    }
    pub unsafe fn constructor_3(this: *mut Self, _a0: LvalueRef<Const<std___any_holder_X_>>) {
        let _a0 = _a0.as_ptr() as *const std___any_holder_X_;
        std___any_value::constructor_2(&raw mut (*this).__base, LvalueRef::bind(&(*_a0).__base));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&std___any_holder_X_::__VTABLE_0));
        (&raw mut (*this).value).write((*_a0).value);
    }
    pub unsafe fn constructor_4(this: *mut Self, _a0: RvalueRef<std___any_holder_X_>) {
        let _a0 = _a0.as_ptr() as *mut std___any_holder_X_;
        std___any_value::constructor_2(
            &raw mut (*this).__base,
            LvalueRef::bind(&mut (*_a0).__base),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&std___any_holder_X_::__VTABLE_0));
        (&raw mut (*this).value).write((*_a0).value);
    }
}
impl std___any_holder_ThrowOnCopy__2 {
    pub unsafe fn constructor_1_1(
        this: *mut Self,
        mut _a0: std___any_construct,
        args: LvalueRef<ThrowOnCopy_10>,
    ) {
        let args = args.as_ptr() as *mut ThrowOnCopy_10;
        std___any_value::constructor_1(&raw mut (*this).__base);
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
        (&raw mut (*this).__base.__vptr)
            .write(VPtr::new(&std___any_holder_ThrowOnCopy__2::__VTABLE_0));
        ThrowOnCopy_10::constructor_2(&raw mut (*this).value, LvalueRef::bind(args));
    }
}
impl std___any_holder_ThrowOnCopy__2 {
    pub unsafe fn constructor_1_2(
        this: *mut Self,
        mut _a0: std___any_construct,
        args: LvalueRef<Const<ThrowOnCopy_10>>,
    ) {
        let args = args.as_ptr() as *const ThrowOnCopy_10;
        std___any_value::constructor_1(&raw mut (*this).__base);
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
        (&raw mut (*this).__base.__vptr)
            .write(VPtr::new(&std___any_holder_ThrowOnCopy__2::__VTABLE_0));
        ThrowOnCopy_10::constructor_2(&raw mut (*this).value, LvalueRef::bind(args));
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[virtual_delete]
#[memberwise(copy_assign, move_assign)]
pub struct std___any_holder_ThrowOnCopy__2 {
    pub __base: std___any_value,
    pub value: ThrowOnCopy_10,
}
impl std___any_holder_ThrowOnCopy__2 {
    const __VTABLE_0: std___any_value_VTable = std___any_value_VTable {__type: TypeInfo::of::<std___any_holder_ThrowOnCopy__2>(c"St12__any_holderIZ3badISt10shared_ptrIiESt7variantIJiSt3anyS2_St8functionIFivEEEEEbRT0_E11ThrowOnCopyE"),__cast: |__this, __type| unsafe { let __p =  derived_ptr!(__this, std___any_holder_ThrowOnCopy__2, __base) as *mut std___any_holder_ThrowOnCopy__2  ; if __type == ::std::any::TypeId::of::<()>() { return __p.cast(); }if __type == ::std::any::TypeId::of::<std___any_holder_ThrowOnCopy__2>() { return __p.cast(); } ::core::ptr::null_mut() },__delete: |__this| unsafe { let __p =  derived_ptr!(__this, std___any_holder_ThrowOnCopy__2, __base) as *mut std___any_holder_ThrowOnCopy__2  ; Destructible::destroy(ReferenceBinding::bind_lvalue(__p)); ::std::mem::drop(Box::from_raw(__p)); },__destroy: |__this| unsafe { let __p =  derived_ptr!(__this, std___any_holder_ThrowOnCopy__2, __base) as *mut std___any_holder_ThrowOnCopy__2  ; Destructible::destroy(ReferenceBinding::bind_lvalue(__p)) },clone: |__this, | unsafe { std___any_holder_ThrowOnCopy__2::clone(LvalueRef::bind( derived_ptr!( __this.as_ptr() as *const std___any_value  , std___any_holder_ThrowOnCopy__2, __base) as *const std___any_holder_ThrowOnCopy__2  ), ) },tag: |__this, | unsafe { std___any_holder_ThrowOnCopy__2::tag(LvalueRef::bind( derived_ptr!( __this.as_ptr() as *const std___any_value  , std___any_holder_ThrowOnCopy__2, __base) as *const std___any_holder_ThrowOnCopy__2  ), ) },type_: |__this, | unsafe { std___any_holder_ThrowOnCopy__2::type_(LvalueRef::bind( derived_ptr!( __this.as_ptr() as *const std___any_value  , std___any_holder_ThrowOnCopy__2, __base) as *const std___any_holder_ThrowOnCopy__2  ), ) },};
    pub unsafe fn clone_virtual(
        this: LvalueRef<Const<std___any_holder_ThrowOnCopy__2>>,
    ) -> *mut std___any_value {
        std___any_value::clone_virtual(LvalueRef::bind(base_ptr!(
            this.as_ptr() as *const std___any_holder_ThrowOnCopy__2,
            __base
        ) as *const std___any_value))
    }
    pub unsafe fn tag_virtual(
        this: LvalueRef<Const<std___any_holder_ThrowOnCopy__2>>,
    ) -> *const libc::c_char {
        std___any_value::tag_virtual(LvalueRef::bind(base_ptr!(
            this.as_ptr() as *const std___any_holder_ThrowOnCopy__2,
            __base
        ) as *const std___any_value))
    }
    pub unsafe fn type__virtual(
        this: LvalueRef<Const<std___any_holder_ThrowOnCopy__2>>,
    ) -> LvalueRef<Const<std_type_info>> {
        std___any_value::type__virtual(LvalueRef::bind(base_ptr!(
            this.as_ptr() as *const std___any_holder_ThrowOnCopy__2,
            __base
        ) as *const std___any_value))
    }
}
impl std___any_holder_ThrowOnCopy__2 {
    unsafe fn delete_virtual(__p: *mut std___any_holder_ThrowOnCopy__2) {
        let __p = base_ptr!(__p, __base) as *mut std___any_value;
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl std___any_holder_ThrowOnCopy__2 {
    unsafe fn destroy_virtual(this: LvalueRef<std___any_holder_ThrowOnCopy__2>) {
        let __p = this.as_ptr() as *mut std___any_holder_ThrowOnCopy__2;
        let __p = base_ptr!(__p, __base) as *mut std___any_value;
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl std___any_holder_ThrowOnCopy__2 {
    pub unsafe fn clone(this: LvalueRef<Const<Self>>) -> *mut std___any_value {
        let this = this.as_ptr() as *const std___any_holder_ThrowOnCopy__2;
        return base_ptr!(
            {
                let __p: *mut std___any_holder_ThrowOnCopy__2 =
                    Box::leak(Box::new(<std___any_holder_ThrowOnCopy__2>::zero_init()));
                std___any_holder_ThrowOnCopy__2::constructor_1_2(
                    __p,
                    <std___any_construct>::default(),
                    LvalueRef::bind(&(*this).value),
                );
                __p
            },
            __base
        ) as *mut std___any_value;
    }
    pub unsafe fn tag(this: LvalueRef<Const<Self>>) -> *const libc::c_char {
        let this = this.as_ptr() as *const std___any_holder_ThrowOnCopy__2;
        return &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut value_5))
            as *const libc::c_char;
    }
    pub unsafe fn type_(this: LvalueRef<Const<Self>>) -> LvalueRef<Const<std_type_info>> {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.as_ptr() as *const std___any_holder_ThrowOnCopy__2;
        return LvalueRef ::bind (  (type_info_of_8 ( c"Z3badISt10shared_ptrIiESt7variantIJiSt3anyS1_St8functionIFivEEEEEbRT0_E11ThrowOnCopy" .as_ptr() , ) ).as_ptr() as *const std_type_info   ) ;
    }
    pub unsafe fn constructor_3(
        this: *mut Self,
        _a0: LvalueRef<Const<std___any_holder_ThrowOnCopy__2>>,
    ) {
        let _a0 = _a0.as_ptr() as *const std___any_holder_ThrowOnCopy__2;
        std___any_value::constructor_2(&raw mut (*this).__base, LvalueRef::bind(&(*_a0).__base));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
        (&raw mut (*this).__base.__vptr)
            .write(VPtr::new(&std___any_holder_ThrowOnCopy__2::__VTABLE_0));
        ThrowOnCopy_10::constructor_2(&raw mut (*this).value, LvalueRef::bind(&(*_a0).value));
    }
    pub unsafe fn constructor_4(this: *mut Self, _a0: RvalueRef<std___any_holder_ThrowOnCopy__2>) {
        let _a0 = _a0.as_ptr() as *mut std___any_holder_ThrowOnCopy__2;
        std___any_value::constructor_2(
            &raw mut (*this).__base,
            LvalueRef::bind(&mut (*_a0).__base),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
        (&raw mut (*this).__base.__vptr)
            .write(VPtr::new(&std___any_holder_ThrowOnCopy__2::__VTABLE_0));
        ThrowOnCopy_10::constructor_2(&raw mut (*this).value, LvalueRef::bind(&(*_a0).value));
    }
}
impl std___any_holder_ThrowOnCopy__3 {
    pub unsafe fn constructor_1_1(
        this: *mut Self,
        mut _a0: std___any_construct,
        args: LvalueRef<ThrowOnCopy_11>,
    ) {
        let args = args.as_ptr() as *mut ThrowOnCopy_11;
        std___any_value::constructor_1(&raw mut (*this).__base);
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
        (&raw mut (*this).__base.__vptr)
            .write(VPtr::new(&std___any_holder_ThrowOnCopy__3::__VTABLE_0));
        ThrowOnCopy_11::constructor_2(&raw mut (*this).value, LvalueRef::bind(args));
    }
}
impl std___any_holder_ThrowOnCopy__3 {
    pub unsafe fn constructor_1_2(
        this: *mut Self,
        mut _a0: std___any_construct,
        args: LvalueRef<Const<ThrowOnCopy_11>>,
    ) {
        let args = args.as_ptr() as *const ThrowOnCopy_11;
        std___any_value::constructor_1(&raw mut (*this).__base);
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
        (&raw mut (*this).__base.__vptr)
            .write(VPtr::new(&std___any_holder_ThrowOnCopy__3::__VTABLE_0));
        ThrowOnCopy_11::constructor_2(&raw mut (*this).value, LvalueRef::bind(args));
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[virtual_delete]
#[memberwise(copy_assign, move_assign)]
pub struct std___any_holder_ThrowOnCopy__3 {
    pub __base: std___any_value,
    pub value: ThrowOnCopy_11,
}
impl std___any_holder_ThrowOnCopy__3 {
    const __VTABLE_0: std___any_value_VTable = std___any_value_VTable {__type: TypeInfo::of::<std___any_holder_ThrowOnCopy__3>(c"St12__any_holderIZ3badISt8functionIFivEESt7variantIJiSt3anySt10shared_ptrIiES3_EEEbRT0_E11ThrowOnCopyE"),__cast: |__this, __type| unsafe { let __p =  derived_ptr!(__this, std___any_holder_ThrowOnCopy__3, __base) as *mut std___any_holder_ThrowOnCopy__3  ; if __type == ::std::any::TypeId::of::<()>() { return __p.cast(); }if __type == ::std::any::TypeId::of::<std___any_holder_ThrowOnCopy__3>() { return __p.cast(); } ::core::ptr::null_mut() },__delete: |__this| unsafe { let __p =  derived_ptr!(__this, std___any_holder_ThrowOnCopy__3, __base) as *mut std___any_holder_ThrowOnCopy__3  ; Destructible::destroy(ReferenceBinding::bind_lvalue(__p)); ::std::mem::drop(Box::from_raw(__p)); },__destroy: |__this| unsafe { let __p =  derived_ptr!(__this, std___any_holder_ThrowOnCopy__3, __base) as *mut std___any_holder_ThrowOnCopy__3  ; Destructible::destroy(ReferenceBinding::bind_lvalue(__p)) },clone: |__this, | unsafe { std___any_holder_ThrowOnCopy__3::clone(LvalueRef::bind( derived_ptr!( __this.as_ptr() as *const std___any_value  , std___any_holder_ThrowOnCopy__3, __base) as *const std___any_holder_ThrowOnCopy__3  ), ) },tag: |__this, | unsafe { std___any_holder_ThrowOnCopy__3::tag(LvalueRef::bind( derived_ptr!( __this.as_ptr() as *const std___any_value  , std___any_holder_ThrowOnCopy__3, __base) as *const std___any_holder_ThrowOnCopy__3  ), ) },type_: |__this, | unsafe { std___any_holder_ThrowOnCopy__3::type_(LvalueRef::bind( derived_ptr!( __this.as_ptr() as *const std___any_value  , std___any_holder_ThrowOnCopy__3, __base) as *const std___any_holder_ThrowOnCopy__3  ), ) },};
    pub unsafe fn clone_virtual(
        this: LvalueRef<Const<std___any_holder_ThrowOnCopy__3>>,
    ) -> *mut std___any_value {
        std___any_value::clone_virtual(LvalueRef::bind(base_ptr!(
            this.as_ptr() as *const std___any_holder_ThrowOnCopy__3,
            __base
        ) as *const std___any_value))
    }
    pub unsafe fn tag_virtual(
        this: LvalueRef<Const<std___any_holder_ThrowOnCopy__3>>,
    ) -> *const libc::c_char {
        std___any_value::tag_virtual(LvalueRef::bind(base_ptr!(
            this.as_ptr() as *const std___any_holder_ThrowOnCopy__3,
            __base
        ) as *const std___any_value))
    }
    pub unsafe fn type__virtual(
        this: LvalueRef<Const<std___any_holder_ThrowOnCopy__3>>,
    ) -> LvalueRef<Const<std_type_info>> {
        std___any_value::type__virtual(LvalueRef::bind(base_ptr!(
            this.as_ptr() as *const std___any_holder_ThrowOnCopy__3,
            __base
        ) as *const std___any_value))
    }
}
impl std___any_holder_ThrowOnCopy__3 {
    unsafe fn delete_virtual(__p: *mut std___any_holder_ThrowOnCopy__3) {
        let __p = base_ptr!(__p, __base) as *mut std___any_value;
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl std___any_holder_ThrowOnCopy__3 {
    unsafe fn destroy_virtual(this: LvalueRef<std___any_holder_ThrowOnCopy__3>) {
        let __p = this.as_ptr() as *mut std___any_holder_ThrowOnCopy__3;
        let __p = base_ptr!(__p, __base) as *mut std___any_value;
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl std___any_holder_ThrowOnCopy__3 {
    pub unsafe fn clone(this: LvalueRef<Const<Self>>) -> *mut std___any_value {
        let this = this.as_ptr() as *const std___any_holder_ThrowOnCopy__3;
        return base_ptr!(
            {
                let __p: *mut std___any_holder_ThrowOnCopy__3 =
                    Box::leak(Box::new(<std___any_holder_ThrowOnCopy__3>::zero_init()));
                std___any_holder_ThrowOnCopy__3::constructor_1_2(
                    __p,
                    <std___any_construct>::default(),
                    LvalueRef::bind(&(*this).value),
                );
                __p
            },
            __base
        ) as *mut std___any_value;
    }
    pub unsafe fn tag(this: LvalueRef<Const<Self>>) -> *const libc::c_char {
        let this = this.as_ptr() as *const std___any_holder_ThrowOnCopy__3;
        return &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut value_6))
            as *const libc::c_char;
    }
    pub unsafe fn type_(this: LvalueRef<Const<Self>>) -> LvalueRef<Const<std_type_info>> {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.as_ptr() as *const std___any_holder_ThrowOnCopy__3;
        return LvalueRef ::bind (  (type_info_of_8 ( c"Z3badISt8functionIFivEESt7variantIJiSt3anySt10shared_ptrIiES2_EEEbRT0_E11ThrowOnCopy" .as_ptr() , ) ).as_ptr() as *const std_type_info   ) ;
    }
    pub unsafe fn constructor_3(
        this: *mut Self,
        _a0: LvalueRef<Const<std___any_holder_ThrowOnCopy__3>>,
    ) {
        let _a0 = _a0.as_ptr() as *const std___any_holder_ThrowOnCopy__3;
        std___any_value::constructor_2(&raw mut (*this).__base, LvalueRef::bind(&(*_a0).__base));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
        (&raw mut (*this).__base.__vptr)
            .write(VPtr::new(&std___any_holder_ThrowOnCopy__3::__VTABLE_0));
        ThrowOnCopy_11::constructor_2(&raw mut (*this).value, LvalueRef::bind(&(*_a0).value));
    }
    pub unsafe fn constructor_4(this: *mut Self, _a0: RvalueRef<std___any_holder_ThrowOnCopy__3>) {
        let _a0 = _a0.as_ptr() as *mut std___any_holder_ThrowOnCopy__3;
        std___any_value::constructor_2(
            &raw mut (*this).__base,
            LvalueRef::bind(&mut (*_a0).__base),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
        (&raw mut (*this).__base.__vptr)
            .write(VPtr::new(&std___any_holder_ThrowOnCopy__3::__VTABLE_0));
        ThrowOnCopy_11::constructor_2(&raw mut (*this).value, LvalueRef::bind(&(*_a0).value));
    }
}
impl std_any {
    pub unsafe fn constructor_4_1(this: *mut Self, value: LvalueRef<ThrowOnCopy_7>) {
        let value = value.as_ptr() as *mut ThrowOnCopy_7;
        (&raw mut (*this).value_).write(base_ptr!(
            {
                let __p: *mut std___any_holder_ThrowOnCopy_ =
                    Box::leak(Box::new(<std___any_holder_ThrowOnCopy_>::zero_init()));
                std___any_holder_ThrowOnCopy_::constructor_1_1(
                    __p,
                    <std___any_construct>::default(),
                    LvalueRef::bind(value),
                );
                __p
            },
            __base
        ) as *mut std___any_value);
    }
}
impl std_any {
    pub unsafe fn constructor_4_2(this: *mut Self, value: RvalueRef<X_9>) {
        let value = value.as_ptr() as *mut X_9;
        (&raw mut (*this).value_).write(base_ptr!(
            {
                let __p: *mut std___any_holder_X_ =
                    Box::leak(Box::new(<std___any_holder_X_>::zero_init()));
                std___any_holder_X_::constructor_1_1(
                    __p,
                    <std___any_construct>::default(),
                    RvalueRef::bind(value),
                );
                __p
            },
            __base
        ) as *mut std___any_value);
    }
}
impl std_any {
    pub unsafe fn constructor_4_3(this: *mut Self, value: LvalueRef<ThrowOnCopy_10>) {
        let value = value.as_ptr() as *mut ThrowOnCopy_10;
        (&raw mut (*this).value_).write(base_ptr!(
            {
                let __p: *mut std___any_holder_ThrowOnCopy__2 =
                    Box::leak(Box::new(<std___any_holder_ThrowOnCopy__2>::zero_init()));
                std___any_holder_ThrowOnCopy__2::constructor_1_1(
                    __p,
                    <std___any_construct>::default(),
                    LvalueRef::bind(value),
                );
                __p
            },
            __base
        ) as *mut std___any_value);
    }
}
impl std_any {
    pub unsafe fn constructor_4_4(this: *mut Self, value: LvalueRef<ThrowOnCopy_11>) {
        let value = value.as_ptr() as *mut ThrowOnCopy_11;
        (&raw mut (*this).value_).write(base_ptr!(
            {
                let __p: *mut std___any_holder_ThrowOnCopy__3 =
                    Box::leak(Box::new(<std___any_holder_ThrowOnCopy__3>::zero_init()));
                std___any_holder_ThrowOnCopy__3::constructor_1_1(
                    __p,
                    <std___any_construct>::default(),
                    LvalueRef::bind(value),
                );
                __p
            },
            __base
        ) as *mut std___any_value);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord)]
pub struct std_any {
    value_: *mut std___any_value,
}
impl std_any {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn constructor_2(this: *mut Self, other: LvalueRef<Const<std_any>>) {
        let other = other.as_ptr() as *const std_any;
        (&raw mut (*this).value_).write(if ((*other).value_).is_null() {
            std::ptr::null_mut()
        } else {
            std___any_value::clone_virtual(LvalueRef::bind(
                &raw const (*((*other).value_).cast_const()),
            ))
        });
    }
    pub unsafe fn constructor_3(this: *mut Self, other: RvalueRef<std_any>) {
        let other = other.as_ptr() as *mut std_any;
        (&raw mut (*this).value_).write((*other).value_);
        (*other).value_ = std::ptr::null_mut();
    }
    pub unsafe fn reset(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std_any;
        {
            let __p = (*this).value_;
            if !__p.is_null() {
                let __p = __p as *mut std___any_value;
                let __f = (*__p).__vptr.get().__delete;
                __f(__p);
            }
        };
        (*this).value_ = std::ptr::null_mut();
    }
    pub unsafe fn swap(this: LvalueRef<Self>, other: LvalueRef<std_any>) {
        let this = this.as_ptr() as *mut std_any;
        let other = other.as_ptr() as *mut std_any;
        let mut value: *mut std___any_value = (*this).value_;
        (*this).value_ = (*other).value_;
        (*other).value_ = value;
    }
    pub unsafe fn has_value(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.as_ptr() as *const std_any;
        return !(((*this).value_).is_null());
    }
    pub unsafe fn type_(this: LvalueRef<Const<Self>>) -> LvalueRef<Const<std_type_info>> {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.as_ptr() as *const std_any;
        return LvalueRef::bind(if ((*this).value_).is_null() {
            (type_info_of_8(c"v".as_ptr())).as_ptr() as *const std_type_info
        } else {
            (std___any_value::type__virtual(LvalueRef::bind(
                &raw const (*((*this).value_).cast_const()),
            )))
            .as_ptr() as *const std_type_info
        });
    }
}
impl Destructible for std_any {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std_any;
        std_any::reset(LvalueRef::bind(this));
    }
}
impl CopyAssignable for std_any {
    unsafe fn copy_assign(
        this: LvalueRef<Self>,
        other: LvalueRef<Const<std_any>>,
    ) -> LvalueRef<std_any> {
        let this = this.as_ptr() as *mut std_any;
        let other = other.as_ptr() as *const std_any;
        object!(copy, std_any::constructor_2(LvalueRef::bind(other)));
        std_any::swap(LvalueRef::bind(this), LvalueRef::bind(&mut copy));
        return LvalueRef::bind(&mut (*this));
    }
}
impl MoveAssignable for std_any {
    unsafe fn move_assign(this: LvalueRef<Self>, other: RvalueRef<std_any>) -> LvalueRef<std_any> {
        let this = this.as_ptr() as *mut std_any;
        let other = other.as_ptr() as *mut std_any;
        object!(moved, std_any::constructor_3(RvalueRef::bind(other)));
        std_any::swap(LvalueRef::bind(this), LvalueRef::bind(&mut moved));
        return LvalueRef::bind(&mut (*this));
    }
}
impl Default for std_any {
    fn default() -> Self {
        unsafe {
            std_any {
                value_: std::ptr::null_mut(),
            }
        }
    }
}
impl std_function_int____ {
    pub unsafe fn constructor_5_1(this: *mut Self, f: Option<unsafe fn() -> i32>) {
        (&raw mut (*this).callable_).write(std_function_int____::make_17_int__ref__void_(f));
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord)]
pub struct std_function_int____ {
    callable_: *mut std___cpp2rust_callable_base_int_,
}
impl std_function_int____ {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn constructor_3(this: *mut Self, other: LvalueRef<Const<std_function_int____>>) {
        let other = other.as_ptr() as *const std_function_int____;
        (&raw mut (*this).callable_).write(std::ptr::null_mut());
        if !(((*other).callable_).is_null()) {
            (*this).callable_ = std___cpp2rust_callable_base_int_::clone_virtual(LvalueRef::bind(
                &raw const (*((*other).callable_).cast_const()),
            ));
        }
    }
    pub unsafe fn constructor_4(this: *mut Self, other: RvalueRef<std_function_int____>) {
        let other = other.as_ptr() as *mut std_function_int____;
        (&raw mut (*this).callable_).write((*other).callable_);
        (*other).callable_ = std::ptr::null_mut();
    }
    pub unsafe fn target_15_void(this: LvalueRef<Self>) -> *mut ::libc::c_void {
        let this = this.as_ptr() as *mut std_function_int____;
        {}
        return std::ptr::null_mut();
    }
    pub unsafe fn target_15_int__void_(this: LvalueRef<Self>) -> Option<unsafe fn() -> i32> {
        let this = this.as_ptr() as *mut std_function_int____;
        {}
        return None;
    }
    pub unsafe fn target_15_int__ptr__void_(
        this: LvalueRef<Self>,
    ) -> *mut Option<unsafe fn() -> i32> {
        let this = this.as_ptr() as *mut std_function_int____;
        {
            {
                let mut found: *mut std___cpp2rust_callable_int__ptr_____int_ = {
                    let __p = (*this).callable_;
                    if __p.is_null() {
                        std::ptr::null_mut()
                    } else {
                        let __p = __p as *mut std___cpp2rust_callable_base_int_;
                        let __f = (*__p).__vptr.get().__cast;
                        __f(
                            __p,
                            ::std::any::TypeId::of::<std___cpp2rust_callable_int__ptr_____int_>(),
                        ) as *mut std___cpp2rust_callable_int__ptr_____int_
                    }
                };
                if !(found).is_null() {
                    return std___cpp2rust_callable_int__ptr_____int_::object(LvalueRef::bind(
                        &raw mut (*found),
                    ));
                }
            }
        }
        return std::ptr::null_mut();
    }
    unsafe fn make_17_int__ref__void_(
        f: Option<unsafe fn() -> i32>,
    ) -> *mut std___cpp2rust_callable_base_int_ {
        {}
        return {
            temporary!(__tmp_0: Option<unsafe fn() -> i32 > = ZeroInitialization::zero_init());
            base_ptr!(
                {
                    let __p: *mut std___cpp2rust_callable_int__ptr_____int_ = Box::leak(Box::new(
                        <std___cpp2rust_callable_int__ptr_____int_>::zero_init(),
                    ));
                    std___cpp2rust_callable_int__ptr_____int_::constructor_2(
                        __p,
                        RvalueRef::bind(temporary!(__tmp_0 = f)),
                    );
                    __p
                },
                __base
            ) as *mut std___cpp2rust_callable_base_int_
        };
    }
}
impl Destructible for std_function_int____ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std_function_int____;
        {
            let __p = (*this).callable_;
            if !__p.is_null() {
                let __p = __p as *mut std___cpp2rust_callable_base_int_;
                let __f = (*__p).__vptr.get().__delete;
                __f(__p);
            }
        };
    }
}
impl CopyAssignable for std_function_int____ {
    unsafe fn copy_assign(
        this: LvalueRef<Self>,
        other: LvalueRef<Const<std_function_int____>>,
    ) -> LvalueRef<std_function_int____> {
        let this = this.as_ptr() as *mut std_function_int____;
        let other = other.as_ptr() as *const std_function_int____;
        if ((this).cast_const()) != (other) {
            let mut callable: *mut std___cpp2rust_callable_base_int_ =
                if ((*other).callable_).is_null() {
                    std::ptr::null_mut()
                } else {
                    std___cpp2rust_callable_base_int_::clone_virtual(LvalueRef::bind(
                        &raw const (*((*other).callable_).cast_const()),
                    ))
                };
            {
                let __p = (*this).callable_;
                if !__p.is_null() {
                    let __p = __p as *mut std___cpp2rust_callable_base_int_;
                    let __f = (*__p).__vptr.get().__delete;
                    __f(__p);
                }
            };
            (*this).callable_ = callable;
        }
        return LvalueRef::bind(&mut (*this));
    }
}
impl MoveAssignable for std_function_int____ {
    unsafe fn move_assign(
        this: LvalueRef<Self>,
        other: RvalueRef<std_function_int____>,
    ) -> LvalueRef<std_function_int____> {
        let this = this.as_ptr() as *mut std_function_int____;
        let other = other.as_ptr() as *mut std_function_int____;
        if (this) != (other) {
            {
                let __p = (*this).callable_;
                if !__p.is_null() {
                    let __p = __p as *mut std___cpp2rust_callable_base_int_;
                    let __f = (*__p).__vptr.get().__delete;
                    __f(__p);
                }
            };
            (*this).callable_ = (*other).callable_;
            (*other).callable_ = std::ptr::null_mut();
        }
        return LvalueRef::bind(&mut (*this));
    }
}
impl Default for std_function_int____ {
    fn default() -> Self {
        unsafe {
            std_function_int____ {
                callable_: std::ptr::null_mut(),
            }
        }
    }
}
#[repr(C)]
#[derive(TypeTraits, CppRecord, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
pub struct std___cpp2rust_callable_base_int_ {
    pub __vptr: VPtr<std___cpp2rust_callable_base_int__VTable>,
}
pub struct std___cpp2rust_callable_base_int__VTable {
    pub __type: TypeInfo,
    pub __cast: unsafe fn(*mut std___cpp2rust_callable_base_int_, ::std::any::TypeId) -> *mut (),
    pub __delete: unsafe fn(*mut std___cpp2rust_callable_base_int_),
    pub __destroy: unsafe fn(*mut std___cpp2rust_callable_base_int_),
    pub call: unsafe fn(LvalueRef<std___cpp2rust_callable_base_int_>) -> i32,
    pub clone: unsafe fn(
        LvalueRef<Const<std___cpp2rust_callable_base_int_>>,
    ) -> *mut std___cpp2rust_callable_base_int_,
    pub type_: unsafe fn(
        LvalueRef<Const<std___cpp2rust_callable_base_int_>>,
    ) -> LvalueRef<Const<std_type_info>>,
}
impl std___cpp2rust_callable_base_int_ {
    const __VTABLE_0: std___cpp2rust_callable_base_int__VTable =
        std___cpp2rust_callable_base_int__VTable {
            __type: TypeInfo::of::<std___cpp2rust_callable_base_int_>(
                c"St24__cpp2rust_callable_baseIiJEE",
            ),
            __cast: |__this, __type| unsafe {
                let __p = __this;
                if __type == ::std::any::TypeId::of::<()>() {
                    return __p.cast();
                }
                ::core::ptr::null_mut()
            },
            __delete: |_| pure_virtual_call(),
            __destroy: |_| pure_virtual_call(),
            call: |__this| pure_virtual_call(),
            clone: |__this| pure_virtual_call(),
            type_: |__this| pure_virtual_call(),
        };
    pub unsafe fn call_virtual(this: LvalueRef<std___cpp2rust_callable_base_int_>) -> i32 {
        let __f = (*(this.as_ptr() as *mut std___cpp2rust_callable_base_int_))
            .__vptr
            .get()
            .call;
        __f(this)
    }
    pub unsafe fn clone_virtual(
        this: LvalueRef<Const<std___cpp2rust_callable_base_int_>>,
    ) -> *mut std___cpp2rust_callable_base_int_ {
        let __f = (*(this.as_ptr() as *const std___cpp2rust_callable_base_int_))
            .__vptr
            .get()
            .clone;
        __f(this)
    }
    pub unsafe fn type__virtual(
        this: LvalueRef<Const<std___cpp2rust_callable_base_int_>>,
    ) -> LvalueRef<Const<std_type_info>> {
        let __f = (*(this.as_ptr() as *const std___cpp2rust_callable_base_int_))
            .__vptr
            .get()
            .type_;
        __f(this)
    }
}
impl std___cpp2rust_callable_base_int_ {
    unsafe fn delete_virtual(__p: *mut std___cpp2rust_callable_base_int_) {
        let __p = __p as *mut std___cpp2rust_callable_base_int_;
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl std___cpp2rust_callable_base_int_ {
    unsafe fn destroy_virtual(this: LvalueRef<std___cpp2rust_callable_base_int_>) {
        let __p = this.as_ptr() as *mut std___cpp2rust_callable_base_int_;
        let __p = __p as *mut std___cpp2rust_callable_base_int_;
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl std___cpp2rust_callable_base_int_ {
    pub unsafe fn constructor_2(
        this: *mut Self,
        _a0: LvalueRef<Const<std___cpp2rust_callable_base_int_>>,
    ) {
        let _a0 = _a0.as_ptr() as *const std___cpp2rust_callable_base_int_;
        (&raw mut (*this).__vptr).write(VPtr::new(&std___cpp2rust_callable_base_int_::__VTABLE_0));
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).__vptr).write(VPtr::new(&std___cpp2rust_callable_base_int_::__VTABLE_0));
    }
}
impl Destructible for std___cpp2rust_callable_base_int_ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std___cpp2rust_callable_base_int_;
        (&raw mut (*this).__vptr).write(VPtr::new(&std___cpp2rust_callable_base_int_::__VTABLE_0));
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
pub struct std___cpp2rust_callable_int__ptr_____int_ {
    pub __base: std___cpp2rust_callable_base_int_,
    f_: Option<unsafe fn() -> i32>,
}
impl std___cpp2rust_callable_int__ptr_____int_ {
    const __VTABLE_0: std___cpp2rust_callable_base_int__VTable =
        std___cpp2rust_callable_base_int__VTable {
            __type: TypeInfo::of::<std___cpp2rust_callable_int__ptr_____int_>(
                c"St19__cpp2rust_callableIPFivEiJEE",
            ),
            __cast: |__this, __type| unsafe {
                let __p = derived_ptr!(__this, std___cpp2rust_callable_int__ptr_____int_, __base)
                    as *mut std___cpp2rust_callable_int__ptr_____int_;
                if __type == ::std::any::TypeId::of::<()>() {
                    return __p.cast();
                }
                if __type == ::std::any::TypeId::of::<std___cpp2rust_callable_int__ptr_____int_>() {
                    return __p.cast();
                }
                ::core::ptr::null_mut()
            },
            __delete: |__this| unsafe {
                let __p = derived_ptr!(__this, std___cpp2rust_callable_int__ptr_____int_, __base)
                    as *mut std___cpp2rust_callable_int__ptr_____int_;
                Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
                ::std::mem::drop(Box::from_raw(__p));
            },
            __destroy: |__this| unsafe {
                let __p = derived_ptr!(__this, std___cpp2rust_callable_int__ptr_____int_, __base)
                    as *mut std___cpp2rust_callable_int__ptr_____int_;
                Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
            },
            call: |__this| unsafe {
                std___cpp2rust_callable_int__ptr_____int_::call(LvalueRef::bind(derived_ptr!(
                    __this.as_ptr() as *mut std___cpp2rust_callable_base_int_,
                    std___cpp2rust_callable_int__ptr_____int_,
                    __base
                )
                    as *mut std___cpp2rust_callable_int__ptr_____int_))
            },
            clone: |__this| unsafe {
                std___cpp2rust_callable_int__ptr_____int_::clone(LvalueRef::bind(derived_ptr!(
                    __this.as_ptr() as *const std___cpp2rust_callable_base_int_,
                    std___cpp2rust_callable_int__ptr_____int_,
                    __base
                )
                    as *const std___cpp2rust_callable_int__ptr_____int_))
            },
            type_: |__this| unsafe {
                std___cpp2rust_callable_int__ptr_____int_::type_(LvalueRef::bind(derived_ptr!(
                    __this.as_ptr() as *const std___cpp2rust_callable_base_int_,
                    std___cpp2rust_callable_int__ptr_____int_,
                    __base
                )
                    as *const std___cpp2rust_callable_int__ptr_____int_))
            },
        };
    pub unsafe fn call_virtual(this: LvalueRef<std___cpp2rust_callable_int__ptr_____int_>) -> i32 {
        std___cpp2rust_callable_base_int_::call_virtual(LvalueRef::bind(base_ptr!(
            this.as_ptr() as *mut std___cpp2rust_callable_int__ptr_____int_,
            __base
        )
            as *mut std___cpp2rust_callable_base_int_))
    }
    pub unsafe fn clone_virtual(
        this: LvalueRef<Const<std___cpp2rust_callable_int__ptr_____int_>>,
    ) -> *mut std___cpp2rust_callable_base_int_ {
        std___cpp2rust_callable_base_int_::clone_virtual(LvalueRef::bind(base_ptr!(
            this.as_ptr() as *const std___cpp2rust_callable_int__ptr_____int_,
            __base
        )
            as *const std___cpp2rust_callable_base_int_))
    }
    pub unsafe fn type__virtual(
        this: LvalueRef<Const<std___cpp2rust_callable_int__ptr_____int_>>,
    ) -> LvalueRef<Const<std_type_info>> {
        std___cpp2rust_callable_base_int_::type__virtual(LvalueRef::bind(base_ptr!(
            this.as_ptr() as *const std___cpp2rust_callable_int__ptr_____int_,
            __base
        )
            as *const std___cpp2rust_callable_base_int_))
    }
}
impl std___cpp2rust_callable_int__ptr_____int_ {
    unsafe fn delete_virtual(__p: *mut std___cpp2rust_callable_int__ptr_____int_) {
        let __p = base_ptr!(__p, __base) as *mut std___cpp2rust_callable_base_int_;
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl std___cpp2rust_callable_int__ptr_____int_ {
    unsafe fn destroy_virtual(this: LvalueRef<std___cpp2rust_callable_int__ptr_____int_>) {
        let __p = this.as_ptr() as *mut std___cpp2rust_callable_int__ptr_____int_;
        let __p = base_ptr!(__p, __base) as *mut std___cpp2rust_callable_base_int_;
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl std___cpp2rust_callable_int__ptr_____int_ {
    pub unsafe fn constructor_1(this: *mut Self, f: LvalueRef<Const<Option<unsafe fn() -> i32>>>) {
        let f = f.as_ptr() as *const Option<unsafe fn() -> i32>;
        std___cpp2rust_callable_base_int_::constructor_1(&raw mut (*this).__base);
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
        (&raw mut (*this).__base.__vptr).write(VPtr::new(
            &std___cpp2rust_callable_int__ptr_____int_::__VTABLE_0,
        ));
        (&raw mut (*this).f_).write(*f);
    }
    pub unsafe fn constructor_2(this: *mut Self, f: RvalueRef<Option<unsafe fn() -> i32>>) {
        let f = f.as_ptr() as *mut Option<unsafe fn() -> i32>;
        std___cpp2rust_callable_base_int_::constructor_1(&raw mut (*this).__base);
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
        (&raw mut (*this).__base.__vptr).write(VPtr::new(
            &std___cpp2rust_callable_int__ptr_____int_::__VTABLE_0,
        ));
        (&raw mut (*this).f_).write(*f);
    }
    pub unsafe fn call(this: LvalueRef<Self>) -> i32 {
        let this = this.as_ptr() as *mut std___cpp2rust_callable_int__ptr_____int_;
        {
            return ((*this).f_).unwrap()();
        }
        panic!("ub: non-void function does not return a value")
    }
    pub unsafe fn clone(this: LvalueRef<Const<Self>>) -> *mut std___cpp2rust_callable_base_int_ {
        let this = this.as_ptr() as *const std___cpp2rust_callable_int__ptr_____int_;
        return base_ptr!(
            {
                let __p: *mut std___cpp2rust_callable_int__ptr_____int_ = Box::leak(Box::new(
                    <std___cpp2rust_callable_int__ptr_____int_>::zero_init(),
                ));
                std___cpp2rust_callable_int__ptr_____int_::constructor_1(
                    __p,
                    LvalueRef::bind(&((*this).f_)),
                );
                __p
            },
            __base
        ) as *mut std___cpp2rust_callable_base_int_;
    }
    pub unsafe fn type_(this: LvalueRef<Const<Self>>) -> LvalueRef<Const<std_type_info>> {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.as_ptr() as *const std___cpp2rust_callable_int__ptr_____int_;
        return LvalueRef::bind(
            (type_info_of_8(c"PFivE".as_ptr())).as_ptr() as *const std_type_info
        );
    }
    pub unsafe fn object(this: LvalueRef<Self>) -> *mut Option<unsafe fn() -> i32> {
        let this = this.as_ptr() as *mut std___cpp2rust_callable_int__ptr_____int_;
        return &mut ((*this).f_) as *mut Option<unsafe fn() -> i32>;
    }
    pub unsafe fn constructor_4(
        this: *mut Self,
        _a0: LvalueRef<Const<std___cpp2rust_callable_int__ptr_____int_>>,
    ) {
        let _a0 = _a0.as_ptr() as *const std___cpp2rust_callable_int__ptr_____int_;
        std___cpp2rust_callable_base_int_::constructor_2(
            &raw mut (*this).__base,
            LvalueRef::bind(&(*_a0).__base),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
        (&raw mut (*this).__base.__vptr).write(VPtr::new(
            &std___cpp2rust_callable_int__ptr_____int_::__VTABLE_0,
        ));
        (&raw mut (*this).f_).write((*_a0).f_);
    }
    pub unsafe fn constructor_5(
        this: *mut Self,
        _a0: RvalueRef<std___cpp2rust_callable_int__ptr_____int_>,
    ) {
        let _a0 = _a0.as_ptr() as *mut std___cpp2rust_callable_int__ptr_____int_;
        std___cpp2rust_callable_base_int_::constructor_2(
            &raw mut (*this).__base,
            LvalueRef::bind(&mut (*_a0).__base),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
        (&raw mut (*this).__base.__vptr).write(VPtr::new(
            &std___cpp2rust_callable_int__ptr_____int_::__VTABLE_0,
        ));
        (&raw mut (*this).f_).write((*_a0).f_);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord)]
pub struct std_shared_ptr_int_ {
    pointer_: *mut i32,
    block_: *mut std___control_block,
}
impl std_shared_ptr_int_ {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn constructor_9(this: *mut Self, other: LvalueRef<Const<std_shared_ptr_int_>>) {
        let other = other.as_ptr() as *const std_shared_ptr_int_;
        (&raw mut (*this).pointer_).write((*other).pointer_);
        (&raw mut (*this).block_).write((*other).block_);
        std___control_block::acquire((*this).block_);
    }
    pub unsafe fn constructor_11(this: *mut Self, other: RvalueRef<std_shared_ptr_int_>) {
        let other = other.as_ptr() as *mut std_shared_ptr_int_;
        (&raw mut (*this).pointer_).write((*other).pointer_);
        (&raw mut (*this).block_).write((*other).block_);
        (*other).pointer_ = std::ptr::null_mut();
        (*other).block_ = std::ptr::null_mut();
    }
    pub unsafe fn swap(this: LvalueRef<Self>, other: LvalueRef<std_shared_ptr_int_>) {
        let this = this.as_ptr() as *mut std_shared_ptr_int_;
        let other = other.as_ptr() as *mut std_shared_ptr_int_;
        swap(
            (&mut (*this).pointer_).bind_lvalue(),
            (&mut (*other).pointer_).bind_lvalue(),
        );
        swap(
            (&mut (*this).block_).bind_lvalue(),
            (&mut (*other).block_).bind_lvalue(),
        );
    }
}
impl Destructible for std_shared_ptr_int_ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std_shared_ptr_int_;
        std___control_block::release((*this).block_);
    }
}
impl CopyAssignable for std_shared_ptr_int_ {
    unsafe fn copy_assign(
        this: LvalueRef<Self>,
        other: LvalueRef<Const<std_shared_ptr_int_>>,
    ) -> LvalueRef<std_shared_ptr_int_> {
        let this = this.as_ptr() as *mut std_shared_ptr_int_;
        let other = other.as_ptr() as *const std_shared_ptr_int_;
        {
            temporary!(__tmp_1: std_shared_ptr_int_ = ZeroInitialization::zero_init());
            std_shared_ptr_int_::swap(
                LvalueRef::bind(
                    &mut (*(temporary!(
                        __tmp_1,
                        std_shared_ptr_int_::constructor_9(
                            &raw mut __tmp_1,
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
impl MoveAssignable for std_shared_ptr_int_ {
    unsafe fn move_assign(
        this: LvalueRef<Self>,
        other: RvalueRef<std_shared_ptr_int_>,
    ) -> LvalueRef<std_shared_ptr_int_> {
        let this = this.as_ptr() as *mut std_shared_ptr_int_;
        let other = other.as_ptr() as *mut std_shared_ptr_int_;
        {
            temporary!(__tmp_2: std_shared_ptr_int_ = ZeroInitialization::zero_init());
            std_shared_ptr_int_::swap(
                LvalueRef::bind(
                    &mut (*(temporary!(
                        __tmp_2,
                        std_shared_ptr_int_::constructor_11(
                            &raw mut __tmp_2,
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
impl Default for std_shared_ptr_int_ {
    fn default() -> Self {
        unsafe {
            std_shared_ptr_int_ {
                pointer_: std::ptr::null_mut(),
                block_: std::ptr::null_mut(),
            }
        }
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
    pub __destroy: unsafe fn(*mut std___control_block),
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
            ::core::ptr::null_mut()
        },
        __delete: |_| pure_virtual_call(),
        __destroy: |_| pure_virtual_call(),
        dispose: |__this| pure_virtual_call(),
        deleter: |__this, __a0| unsafe {
            std___control_block::deleter(
                LvalueRef::bind(__this.as_ptr() as *mut std___control_block),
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
impl std___control_block {
    unsafe fn delete_virtual(__p: *mut std___control_block) {
        let __p = __p as *mut std___control_block;
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl std___control_block {
    unsafe fn destroy_virtual(this: LvalueRef<std___control_block>) {
        let __p = this.as_ptr() as *mut std___control_block;
        let __p = __p as *mut std___control_block;
        let __f = (*__p).__vptr.get().__destroy;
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
        let this = this.as_ptr() as *mut std___control_block;
        let _a0 = _a0.as_ptr() as *const std_type_info;
        return std::ptr::null_mut();
    }
    pub unsafe fn acquire(mut block: *mut std___control_block) {
        if !((block).is_null()) {
            {
                let __p = &mut (*block).uses as *mut i64;
                let __a = 1_i64;
                ::libcc2rs::atomic_update_unsafe(__p, |__v: i64| __v.wrapping_add(__a));
            };
        }
    }
    pub unsafe fn acquire_used(mut block: *mut std___control_block) -> bool {
        if (block).is_null() {
            return false;
        }
        let mut uses: i64 = ::libcc2rs::atomic_load_unsafe(&mut (*block).uses as *mut i64);
        'loop_: while (uses) != (0_i64) {
            if ::libcc2rs::atomic_compare_exchange_unsafe(
                &mut (*block).uses as *mut i64,
                &mut uses as *mut i64,
                (uses) + (1_i64),
            ) {
                return true;
            }
        }
        return false;
    }
    pub unsafe fn release(mut block: *mut std___control_block) {
        if !((block).is_null()) {
            if ({
                let __p = &mut (*block).uses as *mut i64;
                let __a = 1_i64;
                ::libcc2rs::atomic_update_unsafe(__p, |__v: i64| __v.wrapping_sub(__a)).1
            }) == (0_i64)
            {
                std___control_block::dispose_virtual(LvalueRef::bind(&raw mut (*block)));
                std___control_block::release_weak(block);
            }
        }
    }
    pub unsafe fn acquire_weak(mut block: *mut std___control_block) {
        if !((block).is_null()) {
            {
                let __p = &mut (*block).weak_uses as *mut i64;
                let __a = 1_i64;
                ::libcc2rs::atomic_update_unsafe(__p, |__v: i64| __v.wrapping_add(__a));
            };
        }
    }
    pub unsafe fn release_weak(mut block: *mut std___control_block) {
        if !((block).is_null()) {
            if ({
                let __p = &mut (*block).weak_uses as *mut i64;
                let __a = 1_i64;
                ::libcc2rs::atomic_update_unsafe(__p, |__v: i64| __v.wrapping_sub(__a)).1
            }) == (0_i64)
            {
                {
                    let __p = block;
                    if !__p.is_null() {
                        let __p = __p as *mut std___control_block;
                        let __f = (*__p).__vptr.get().__delete;
                        __f(__p);
                    }
                };
            }
        }
    }
    pub unsafe fn constructor_3(this: *mut Self, _a0: LvalueRef<Const<std___control_block>>) {
        let _a0 = _a0.as_ptr() as *const std___control_block;
        (&raw mut (*this).__vptr).write(VPtr::new(&std___control_block::__VTABLE_0));
        (&raw mut (*this).uses).write((*_a0).uses);
        (&raw mut (*this).weak_uses).write((*_a0).weak_uses);
    }
}
impl Destructible for std___control_block {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std___control_block;
        (&raw mut (*this).__vptr).write(VPtr::new(&std___control_block::__VTABLE_0));
    }
    unsafe fn delete_object(this: *mut Self) {
        Self::delete_virtual(this)
    }
}
pub unsafe fn __cpp2rust_construct_12(object: LvalueRef<std_any>, args: RvalueRef<std_any>) {
    let object = object.as_ptr() as *mut std_any;
    let args = args.as_ptr() as *mut std_any;
    {
        let __p: *mut std_any = ((object) as *mut ::libc::c_void).cast();
        std_any::constructor_3(__p, RvalueRef::bind(args));
        __p
    };
}
pub unsafe fn __cpp2rust_construct_13(
    object: LvalueRef<std_shared_ptr_int_>,
    args: RvalueRef<std_shared_ptr_int_>,
) {
    let object = object.as_ptr() as *mut std_shared_ptr_int_;
    let args = args.as_ptr() as *mut std_shared_ptr_int_;
    {
        let __p: *mut std_shared_ptr_int_ = ((object) as *mut ::libc::c_void).cast();
        std_shared_ptr_int_::constructor_11(__p, RvalueRef::bind(args));
        __p
    };
}
pub unsafe fn __cpp2rust_construct_14(
    object: LvalueRef<std_function_int____>,
    args: RvalueRef<std_function_int____>,
) {
    let object = object.as_ptr() as *mut std_function_int____;
    let args = args.as_ptr() as *mut std_function_int____;
    {
        let __p: *mut std_function_int____ = ((object) as *mut ::libc::c_void).cast();
        std_function_int____::constructor_4(__p, RvalueRef::bind(args));
        __p
    };
}
pub unsafe fn __cpp2rust_construct_15(
    object: LvalueRef<ThrowOnCopy_16>,
    args: RvalueRef<ThrowOnCopy_16>,
) {
    let object = object.as_ptr() as *mut ThrowOnCopy_16;
    let args = args.as_ptr() as *mut ThrowOnCopy_16;
    {
        let __p: *mut ThrowOnCopy_16 = ((object) as *mut ::libc::c_void).cast();
        ThrowOnCopy_16::constructor_3(__p, RvalueRef::bind(args));
        __p
    };
}
pub unsafe fn __cpp2rust_construct_17(object: LvalueRef<i32>, args: LvalueRef<Const<i32>>) {
    let object = object.as_ptr() as *mut i32;
    let args = args.as_ptr() as *const i32;
    {
        let __p: *mut i32 = ((object) as *mut ::libc::c_void).cast();
        (__p).write(*args);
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
pub static mut variant_npos_18: std::cell::LazyCell<usize> =
    std::cell::LazyCell::new(|| unsafe { -1_i32 as usize });
impl std_variant_int__std_any__std_shared_ptr_int___std_function_int_____ {
    pub unsafe fn constructor_4_1(this: *mut Self, value: RvalueRef<i32>) {
        let value = value.as_ptr() as *mut i32;
        std___cpp2rust_variant_storage_false__int__std_any__std_shared_ptr_int___std_function_int_____::constructor_2_1(&raw mut (*this).__base,  *std::cell::LazyCell::force_mut(&mut *&raw mut in_place_index_1)  , RvalueRef::bind(value )) ;
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
    }
}
static mut __trivial_19: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { (true) && ((false) && ((false) && (false))) });
static mut __copies_24: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { (true) && ((true) && ((true) && (true))) });
static mut __moves_29: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { (true) && ((true) && ((true) && (true))) });
static mut __copy_assigns_34: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { (true) && ((true) && ((true) && ((true) && (true)))) });
static mut __move_assigns_39: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { (true) && ((true) && ((true) && ((true) && (true)))) });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible)]
pub struct std_variant_int__std_any__std_shared_ptr_int___std_function_int_____ { pub __base : std___cpp2rust_variant_storage_false__int__std_any__std_shared_ptr_int___std_function_int_____ , }
impl std_variant_int__std_any__std_shared_ptr_int___std_function_int_____ {
    pub unsafe fn valueless_by_exception(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.as_ptr()
            as *const std_variant_int__std_any__std_shared_ptr_int___std_function_int_____;
        return ((*this).__base.__index as i32) == (((18446744073709551615 as usize) as u8) as i32);
    }
    pub unsafe fn index(this: LvalueRef<Const<Self>>) -> usize {
        let this = this.as_ptr()
            as *const std_variant_int__std_any__std_shared_ptr_int___std_function_int_____;
        return if std_variant_int__std_any__std_shared_ptr_int___std_function_int_____::valueless_by_exception ( LvalueRef::bind(this ) , ) {  18446744073709551615 as usize   } else {   ( * this ) . __base . __index as usize   } ;
    }
    pub unsafe fn emplace_12_1_struct_ThrowOnCopy_ref_0(
        this: LvalueRef<Self>,
        args: LvalueRef<ThrowOnCopy_7>,
    ) -> LvalueRef<std_any> {
        let this = this.as_ptr()
            as *mut std_variant_int__std_any__std_shared_ptr_int___std_function_int_____;
        let args = args.as_ptr() as *mut ThrowOnCopy_7;
        {
            object!(value, std_any::constructor_4_1(LvalueRef::bind(args)));
            std___cpp2rust_variant_storage_false__int__std_any__std_shared_ptr_int___std_function_int_____::__reset ( LvalueRef::bind(&raw mut ( * this ) . __base ) , ) ;
            std_variant_int__std_any__std_shared_ptr_int___std_function_int_____::__construct_19_1_class_std_any ( LvalueRef::bind(this ) , RvalueRef ::bind ( & mut value ) , ) ;
        }
        return LvalueRef::bind(
            (__cpp2rust_alternative_44(LvalueRef::bind(&mut (*this).__base.__all))).as_ptr()
                as *mut std_any,
        );
    }
    pub unsafe fn emplace_12_1_struct_X_0(
        this: LvalueRef<Self>,
        args: RvalueRef<X_9>,
    ) -> LvalueRef<std_any> {
        let this = this.as_ptr()
            as *mut std_variant_int__std_any__std_shared_ptr_int___std_function_int_____;
        let args = args.as_ptr() as *mut X_9;
        {
            object!(value, std_any::constructor_4_2(RvalueRef::bind(args)));
            std___cpp2rust_variant_storage_false__int__std_any__std_shared_ptr_int___std_function_int_____::__reset ( LvalueRef::bind(&raw mut ( * this ) . __base ) , ) ;
            std_variant_int__std_any__std_shared_ptr_int___std_function_int_____::__construct_19_1_class_std_any ( LvalueRef::bind(this ) , RvalueRef ::bind ( & mut value ) , ) ;
        }
        return LvalueRef::bind(
            (__cpp2rust_alternative_44(LvalueRef::bind(&mut (*this).__base.__all))).as_ptr()
                as *mut std_any,
        );
    }
    pub unsafe fn emplace_12_1_struct_ThrowOnCopy_ref_0_2(
        this: LvalueRef<Self>,
        args: LvalueRef<ThrowOnCopy_10>,
    ) -> LvalueRef<std_any> {
        let this = this.as_ptr()
            as *mut std_variant_int__std_any__std_shared_ptr_int___std_function_int_____;
        let args = args.as_ptr() as *mut ThrowOnCopy_10;
        {
            object!(value, std_any::constructor_4_3(LvalueRef::bind(args)));
            std___cpp2rust_variant_storage_false__int__std_any__std_shared_ptr_int___std_function_int_____::__reset ( LvalueRef::bind(&raw mut ( * this ) . __base ) , ) ;
            std_variant_int__std_any__std_shared_ptr_int___std_function_int_____::__construct_19_1_class_std_any ( LvalueRef::bind(this ) , RvalueRef ::bind ( & mut value ) , ) ;
        }
        return LvalueRef::bind(
            (__cpp2rust_alternative_44(LvalueRef::bind(&mut (*this).__base.__all))).as_ptr()
                as *mut std_any,
        );
    }
    pub unsafe fn emplace_12_2_struct_X_0(
        this: LvalueRef<Self>,
        args: RvalueRef<X_45>,
    ) -> LvalueRef<std_shared_ptr_int_> {
        let this = this.as_ptr()
            as *mut std_variant_int__std_any__std_shared_ptr_int___std_function_int_____;
        let args = args.as_ptr() as *mut X_45;
        {
            object!(value, std_shared_ptr_int_, |value| {
                X_45::to_std_shared_ptr_int_(LvalueRef::bind(&raw const (*args)), value)
            });
            std___cpp2rust_variant_storage_false__int__std_any__std_shared_ptr_int___std_function_int_____::__reset ( LvalueRef::bind(&raw mut ( * this ) . __base ) , ) ;
            std_variant_int__std_any__std_shared_ptr_int___std_function_int_____::__construct_19_2_class_std_shared_ptr_int_ ( LvalueRef::bind(this ) , RvalueRef ::bind ( & mut value ) , ) ;
        }
        return LvalueRef::bind(
            (__cpp2rust_alternative_46(LvalueRef::bind(&mut (*this).__base.__all))).as_ptr()
                as *mut std_shared_ptr_int_,
        );
    }
    pub unsafe fn emplace_12_1_struct_ThrowOnCopy_ref_0_3(
        this: LvalueRef<Self>,
        args: LvalueRef<ThrowOnCopy_11>,
    ) -> LvalueRef<std_any> {
        let this = this.as_ptr()
            as *mut std_variant_int__std_any__std_shared_ptr_int___std_function_int_____;
        let args = args.as_ptr() as *mut ThrowOnCopy_11;
        {
            object!(value, std_any::constructor_4_4(LvalueRef::bind(args)));
            std___cpp2rust_variant_storage_false__int__std_any__std_shared_ptr_int___std_function_int_____::__reset ( LvalueRef::bind(&raw mut ( * this ) . __base ) , ) ;
            std_variant_int__std_any__std_shared_ptr_int___std_function_int_____::__construct_19_1_class_std_any ( LvalueRef::bind(this ) , RvalueRef ::bind ( & mut value ) , ) ;
        }
        return LvalueRef::bind(
            (__cpp2rust_alternative_44(LvalueRef::bind(&mut (*this).__base.__all))).as_ptr()
                as *mut std_any,
        );
    }
    pub unsafe fn emplace_12_3_struct_X_0(
        this: LvalueRef<Self>,
        args: RvalueRef<X_47>,
    ) -> LvalueRef<std_function_int____> {
        let this = this.as_ptr()
            as *mut std_variant_int__std_any__std_shared_ptr_int___std_function_int_____;
        let args = args.as_ptr() as *mut X_47;
        {
            object!(value, std_function_int____, |value| {
                X_47::to_std_function_int____(LvalueRef::bind(&raw const (*args)), value)
            });
            std___cpp2rust_variant_storage_false__int__std_any__std_shared_ptr_int___std_function_int_____::__reset ( LvalueRef::bind(&raw mut ( * this ) . __base ) , ) ;
            std_variant_int__std_any__std_shared_ptr_int___std_function_int_____::__construct_19_3_class_std_function_int__void__ ( LvalueRef::bind(this ) , RvalueRef ::bind ( & mut value ) , ) ;
        }
        return LvalueRef::bind(
            (__cpp2rust_alternative_48(LvalueRef::bind(&mut (*this).__base.__all))).as_ptr()
                as *mut std_function_int____,
        );
    }
    pub unsafe fn emplace_14_class_std_any_struct_ThrowOnCopy_ref_0(
        this: LvalueRef<Self>,
        args: LvalueRef<ThrowOnCopy_7>,
    ) -> LvalueRef<std_any> {
        let this = this.as_ptr()
            as *mut std_variant_int__std_any__std_shared_ptr_int___std_function_int_____;
        let args = args.as_ptr() as *mut ThrowOnCopy_7;
        return LvalueRef ::bind (  (std_variant_int__std_any__std_shared_ptr_int___std_function_int_____::emplace_12_1_struct_ThrowOnCopy_ref_0 ( LvalueRef::bind(this ) , LvalueRef ::bind ( args ) , ) ).as_ptr() as *mut std_any   ) ;
    }
    pub unsafe fn emplace_14_class_std_any_struct_X_0(
        this: LvalueRef<Self>,
        args: RvalueRef<X_9>,
    ) -> LvalueRef<std_any> {
        let this = this.as_ptr()
            as *mut std_variant_int__std_any__std_shared_ptr_int___std_function_int_____;
        let args = args.as_ptr() as *mut X_9;
        return LvalueRef ::bind (  (std_variant_int__std_any__std_shared_ptr_int___std_function_int_____::emplace_12_1_struct_X_0 ( LvalueRef::bind(this ) , RvalueRef ::bind ( args ) , ) ).as_ptr() as *mut std_any   ) ;
    }
    pub unsafe fn emplace_14_class_std_any_struct_ThrowOnCopy_ref_0_2(
        this: LvalueRef<Self>,
        args: LvalueRef<ThrowOnCopy_10>,
    ) -> LvalueRef<std_any> {
        let this = this.as_ptr()
            as *mut std_variant_int__std_any__std_shared_ptr_int___std_function_int_____;
        let args = args.as_ptr() as *mut ThrowOnCopy_10;
        return LvalueRef ::bind (  (std_variant_int__std_any__std_shared_ptr_int___std_function_int_____::emplace_12_1_struct_ThrowOnCopy_ref_0_2 ( LvalueRef::bind(this ) , LvalueRef ::bind ( args ) , ) ).as_ptr() as *mut std_any   ) ;
    }
    pub unsafe fn emplace_14_class_std_shared_ptr_int__struct_X_0(
        this: LvalueRef<Self>,
        args: RvalueRef<X_45>,
    ) -> LvalueRef<std_shared_ptr_int_> {
        let this = this.as_ptr()
            as *mut std_variant_int__std_any__std_shared_ptr_int___std_function_int_____;
        let args = args.as_ptr() as *mut X_45;
        return LvalueRef ::bind (  (std_variant_int__std_any__std_shared_ptr_int___std_function_int_____::emplace_12_2_struct_X_0 ( LvalueRef::bind(this ) , RvalueRef ::bind ( args ) , ) ).as_ptr() as *mut std_shared_ptr_int_   ) ;
    }
    pub unsafe fn emplace_14_class_std_any_struct_ThrowOnCopy_ref_0_3(
        this: LvalueRef<Self>,
        args: LvalueRef<ThrowOnCopy_11>,
    ) -> LvalueRef<std_any> {
        let this = this.as_ptr()
            as *mut std_variant_int__std_any__std_shared_ptr_int___std_function_int_____;
        let args = args.as_ptr() as *mut ThrowOnCopy_11;
        return LvalueRef ::bind (  (std_variant_int__std_any__std_shared_ptr_int___std_function_int_____::emplace_12_1_struct_ThrowOnCopy_ref_0_3 ( LvalueRef::bind(this ) , LvalueRef ::bind ( args ) , ) ).as_ptr() as *mut std_any   ) ;
    }
    pub unsafe fn emplace_14_class_std_function_int__void___struct_X_0(
        this: LvalueRef<Self>,
        args: RvalueRef<X_47>,
    ) -> LvalueRef<std_function_int____> {
        let this = this.as_ptr()
            as *mut std_variant_int__std_any__std_shared_ptr_int___std_function_int_____;
        let args = args.as_ptr() as *mut X_47;
        return LvalueRef ::bind (  (std_variant_int__std_any__std_shared_ptr_int___std_function_int_____::emplace_12_3_struct_X_0 ( LvalueRef::bind(this ) , RvalueRef ::bind ( args ) , ) ).as_ptr() as *mut std_function_int____   ) ;
    }
    unsafe fn __construct_19_1_class_std_any(this: LvalueRef<Self>, args: RvalueRef<std_any>) {
        let this = this.as_ptr()
            as *mut std_variant_int__std_any__std_shared_ptr_int___std_function_int_____;
        let args = args.as_ptr() as *mut std_any;
        __cpp2rust_construct_12(
            LvalueRef::bind(
                (__cpp2rust_alternative_44(LvalueRef::bind(&mut (*this).__base.__all))).as_ptr()
                    as *mut std_any,
            ),
            RvalueRef::bind(args),
        );
        (*this).__base.__index = 1_u64 as u8;
    }
    unsafe fn __construct_19_2_class_std_shared_ptr_int_(
        this: LvalueRef<Self>,
        args: RvalueRef<std_shared_ptr_int_>,
    ) {
        let this = this.as_ptr()
            as *mut std_variant_int__std_any__std_shared_ptr_int___std_function_int_____;
        let args = args.as_ptr() as *mut std_shared_ptr_int_;
        __cpp2rust_construct_13(
            LvalueRef::bind(
                (__cpp2rust_alternative_46(LvalueRef::bind(&mut (*this).__base.__all))).as_ptr()
                    as *mut std_shared_ptr_int_,
            ),
            RvalueRef::bind(args),
        );
        (*this).__base.__index = 2_u64 as u8;
    }
    unsafe fn __construct_19_3_class_std_function_int__void__(
        this: LvalueRef<Self>,
        args: RvalueRef<std_function_int____>,
    ) {
        let this = this.as_ptr()
            as *mut std_variant_int__std_any__std_shared_ptr_int___std_function_int_____;
        let args = args.as_ptr() as *mut std_function_int____;
        __cpp2rust_construct_14(
            LvalueRef::bind(
                (__cpp2rust_alternative_48(LvalueRef::bind(&mut (*this).__base.__all))).as_ptr()
                    as *mut std_function_int____,
            ),
            RvalueRef::bind(args),
        );
        (*this).__base.__index = 3_u64 as u8;
    }
}
impl std_variant_int__ThrowOnCopy_ {
    pub unsafe fn constructor_4_1(this: *mut Self, value: RvalueRef<i32>) {
        let value = value.as_ptr() as *mut i32;
        std___cpp2rust_variant_storage_true__int__ThrowOnCopy_::constructor_2_1(
            &raw mut (*this).__base,
            *std::cell::LazyCell::force_mut(&mut *&raw mut in_place_index_1),
            RvalueRef::bind(value),
        );
    }
}
impl std_variant_int__ThrowOnCopy_ {
    pub unsafe fn constructor_5_2(this: *mut Self, mut _a0: std_in_place_type_t_ThrowOnCopy_) {
        std___cpp2rust_variant_storage_true__int__ThrowOnCopy_::constructor_2_2(
            &raw mut (*this).__base,
            *std::cell::LazyCell::force_mut(&mut *&raw mut in_place_index_2),
        );
    }
}
static mut __trivial_49: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { (true) && (false) });
static mut __copies_51: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { (true) && (true) });
static mut __moves_53: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { (true) && (true) });
static mut __copy_assigns_55: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { (true) && ((true) && (true)) });
static mut __move_assigns_57: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { (true) && ((true) && (true)) });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, TriviallyDestructible)]
pub struct std_variant_int__ThrowOnCopy_ {
    pub __base: std___cpp2rust_variant_storage_true__int__ThrowOnCopy_,
}
impl std_variant_int__ThrowOnCopy_ {
    pub unsafe fn valueless_by_exception(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.as_ptr() as *const std_variant_int__ThrowOnCopy_;
        return ((*this).__base.__index as i32) == (((18446744073709551615 as usize) as u8) as i32);
    }
    pub unsafe fn index(this: LvalueRef<Const<Self>>) -> usize {
        let this = this.as_ptr() as *const std_variant_int__ThrowOnCopy_;
        return if std_variant_int__ThrowOnCopy_::valueless_by_exception(LvalueRef::bind(this)) {
            18446744073709551615 as usize
        } else {
            (*this).__base.__index as usize
        };
    }
    pub unsafe fn operator_assign_11_struct_ThrowOnCopy_ref_0_1_0(
        this: LvalueRef<Self>,
        value: LvalueRef<ThrowOnCopy_16>,
    ) -> LvalueRef<std_variant_int__ThrowOnCopy_> {
        let this = this.as_ptr() as *mut std_variant_int__ThrowOnCopy_;
        let value = value.as_ptr() as *mut ThrowOnCopy_16;
        if ((*this).__base.__index as u64) == (1_u64) {
            assign!(
                (*((__cpp2rust_alternative_59(LvalueRef::bind(&mut (*this).__base.__all),)).as_ptr()
                    as *mut ThrowOnCopy_16)) = *value
            );
        } else {
            {
                temporary!(__tmp_3: ThrowOnCopy_16 = ZeroInitialization::zero_init());
                {
                    let __object = this;
                    temporary!(
                        __tmp_3,
                        ThrowOnCopy_16::constructor_2(&raw mut __tmp_3, LvalueRef::bind(value))
                    );
                    std_variant_int__ThrowOnCopy_::emplace_12_1_struct_ThrowOnCopy_0(
                        LvalueRef::bind(__object),
                        RvalueRef::bind(&mut __tmp_3),
                    )
                }
            };
        }
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn emplace_12_0_const_int_ref_0(
        this: LvalueRef<Self>,
        args: LvalueRef<Const<i32>>,
    ) -> LvalueRef<i32> {
        let this = this.as_ptr() as *mut std_variant_int__ThrowOnCopy_;
        let args = args.as_ptr() as *const i32;
        {
            std___cpp2rust_variant_storage_true__int__ThrowOnCopy_::__reset(LvalueRef::bind(
                &raw mut (*this).__base,
            ));
            std_variant_int__ThrowOnCopy_::__construct_19_0_const_int_ref(
                LvalueRef::bind(this),
                LvalueRef::bind(args),
            );
        }
        return LvalueRef::bind(
            (__cpp2rust_alternative_60(LvalueRef::bind(&mut (*this).__base.__all))).as_ptr()
                as *mut i32,
        );
    }
    pub unsafe fn emplace_12_1_struct_ThrowOnCopy_0(
        this: LvalueRef<Self>,
        args: RvalueRef<ThrowOnCopy_16>,
    ) -> LvalueRef<ThrowOnCopy_16> {
        let this = this.as_ptr() as *mut std_variant_int__ThrowOnCopy_;
        let args = args.as_ptr() as *mut ThrowOnCopy_16;
        {
            std___cpp2rust_variant_storage_true__int__ThrowOnCopy_::__reset(LvalueRef::bind(
                &raw mut (*this).__base,
            ));
            std_variant_int__ThrowOnCopy_::__construct_19_1_struct_ThrowOnCopy(
                LvalueRef::bind(this),
                RvalueRef::bind(args),
            );
        }
        return LvalueRef::bind(
            (__cpp2rust_alternative_59(LvalueRef::bind(&mut (*this).__base.__all))).as_ptr()
                as *mut ThrowOnCopy_16,
        );
    }
    unsafe fn __construct_19_1_struct_ThrowOnCopy(
        this: LvalueRef<Self>,
        args: RvalueRef<ThrowOnCopy_16>,
    ) {
        let this = this.as_ptr() as *mut std_variant_int__ThrowOnCopy_;
        let args = args.as_ptr() as *mut ThrowOnCopy_16;
        __cpp2rust_construct_15(
            LvalueRef::bind(
                (__cpp2rust_alternative_59(LvalueRef::bind(&mut (*this).__base.__all))).as_ptr()
                    as *mut ThrowOnCopy_16,
            ),
            RvalueRef::bind(args),
        );
        (*this).__base.__index = 1_u64 as u8;
    }
    unsafe fn __construct_19_0_const_int_ref(this: LvalueRef<Self>, args: LvalueRef<Const<i32>>) {
        let this = this.as_ptr() as *mut std_variant_int__ThrowOnCopy_;
        let args = args.as_ptr() as *const i32;
        __cpp2rust_construct_17(
            LvalueRef::bind(
                (__cpp2rust_alternative_60(LvalueRef::bind(&mut (*this).__base.__all))).as_ptr()
                    as *mut i32,
            ),
            LvalueRef::bind(args),
        );
        (*this).__base.__index = 0_u64 as u8;
    }
    unsafe fn __emplace_copy_22_0(
        this: LvalueRef<Self>,
        other: LvalueRef<Const<std_variant_int__ThrowOnCopy_>>,
    ) {
        let this = this.as_ptr() as *mut std_variant_int__ThrowOnCopy_;
        let other = other.as_ptr() as *const std_variant_int__ThrowOnCopy_;
        {
            if ((*other).__base.__index as u64) != (0_u64) {
                std_variant_int__ThrowOnCopy_::__emplace_copy_22_1(
                    LvalueRef::bind(this),
                    LvalueRef::bind(other),
                );
            } else {
                std_variant_int__ThrowOnCopy_::emplace_12_0_const_int_ref_0(
                    LvalueRef::bind(this),
                    LvalueRef::bind(
                        (__cpp2rust_alternative_61(LvalueRef::bind(&(*other).__base.__all)))
                            .as_ptr() as *const i32,
                    ),
                );
            }
        }
    }
    unsafe fn __emplace_copy_22_1(
        this: LvalueRef<Self>,
        other: LvalueRef<Const<std_variant_int__ThrowOnCopy_>>,
    ) {
        let this = this.as_ptr() as *mut std_variant_int__ThrowOnCopy_;
        let other = other.as_ptr() as *const std_variant_int__ThrowOnCopy_;
        {
            if ((*other).__base.__index as u64) != (1_u64) {
                std_variant_int__ThrowOnCopy_::__emplace_copy_22_2(
                    LvalueRef::bind(this),
                    LvalueRef::bind(other),
                );
            } else {
                {
                    temporary!(__tmp_4: ThrowOnCopy_16 = ZeroInitialization::zero_init());
                    {
                        let __object = this;
                        temporary!(
                            __tmp_4,
                            ThrowOnCopy_16::constructor_2(
                                &raw mut __tmp_4,
                                LvalueRef::bind(
                                    (__cpp2rust_alternative_62(LvalueRef::bind(
                                        &(*other).__base.__all
                                    ),))
                                    .as_ptr()
                                        as *const ThrowOnCopy_16
                                )
                            )
                        );
                        std_variant_int__ThrowOnCopy_::emplace_12_1_struct_ThrowOnCopy_0(
                            LvalueRef::bind(__object),
                            RvalueRef::bind(&mut __tmp_4),
                        )
                    }
                };
            }
        }
    }
    unsafe fn __emplace_copy_22_2(
        this: LvalueRef<Self>,
        other: LvalueRef<Const<std_variant_int__ThrowOnCopy_>>,
    ) {
        let this = this.as_ptr() as *mut std_variant_int__ThrowOnCopy_;
        let other = other.as_ptr() as *const std_variant_int__ThrowOnCopy_;
        {
            std___cpp2rust_variant_storage_true__int__ThrowOnCopy_::__reset(LvalueRef::bind(
                &raw mut (*this).__base,
            ));
        }
    }
    unsafe fn __assign_23_0(
        this: LvalueRef<Self>,
        other: LvalueRef<Const<std_variant_int__ThrowOnCopy_>>,
    ) {
        let this = this.as_ptr() as *mut std_variant_int__ThrowOnCopy_;
        let other = other.as_ptr() as *const std_variant_int__ThrowOnCopy_;
        {
            if ((*this).__base.__index as u64) == (0_u64) {
                (*((__cpp2rust_alternative_60(LvalueRef::bind(&mut (*this).__base.__all))).as_ptr()
                    as *mut i32)) =
                    *((__cpp2rust_alternative_61(LvalueRef::bind(&(*other).__base.__all))).as_ptr()
                        as *const i32);
            } else {
                std_variant_int__ThrowOnCopy_::__assign_23_1(
                    LvalueRef::bind(this),
                    LvalueRef::bind(other),
                );
            }
        }
    }
    unsafe fn __assign_23_1(
        this: LvalueRef<Self>,
        other: LvalueRef<Const<std_variant_int__ThrowOnCopy_>>,
    ) {
        let this = this.as_ptr() as *mut std_variant_int__ThrowOnCopy_;
        let other = other.as_ptr() as *const std_variant_int__ThrowOnCopy_;
        {
            if ((*this).__base.__index as u64) == (1_u64) {
                {
                    let _arg0: *const ThrowOnCopy_16 =
                        (__cpp2rust_alternative_62(LvalueRef::bind(&(*other).__base.__all)))
                            .as_ptr() as *const ThrowOnCopy_16;
                    assign!(
                        (*((__cpp2rust_alternative_59(LvalueRef::bind(&mut (*this).__base.__all),))
                            .as_ptr() as *mut ThrowOnCopy_16)) = *_arg0
                    )
                };
            } else {
                std_variant_int__ThrowOnCopy_::__assign_23_2(
                    LvalueRef::bind(this),
                    LvalueRef::bind(other),
                );
            }
        }
    }
    unsafe fn __assign_23_2(
        this: LvalueRef<Self>,
        other: LvalueRef<Const<std_variant_int__ThrowOnCopy_>>,
    ) {
        let this = this.as_ptr() as *mut std_variant_int__ThrowOnCopy_;
        let other = other.as_ptr() as *const std_variant_int__ThrowOnCopy_;
        {}
    }
}
impl CopyAssignable for std_variant_int__ThrowOnCopy_ {
    unsafe fn copy_assign(
        this: LvalueRef<Self>,
        other: LvalueRef<Const<std_variant_int__ThrowOnCopy_>>,
    ) -> LvalueRef<std_variant_int__ThrowOnCopy_> {
        let this = this.as_ptr() as *mut std_variant_int__ThrowOnCopy_;
        let other = other.as_ptr() as *const std_variant_int__ThrowOnCopy_;
        if ((*this).__base.__index as i32) == ((*other).__base.__index as i32) {
            std_variant_int__ThrowOnCopy_::__assign_23_0(
                LvalueRef::bind(this),
                LvalueRef::bind(other),
            );
        } else {
            std_variant_int__ThrowOnCopy_::__emplace_copy_22_0(
                LvalueRef::bind(this),
                LvalueRef::bind(other),
            );
        }
        return LvalueRef::bind(&mut (*this));
    }
}
pub unsafe fn __cpp2rust_index_among_63() -> usize {
    {
        return (1_usize).wrapping_add(__cpp2rust_index_among_64() as usize);
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_index_among_64() -> usize {
    {
        return 0_usize;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_index_among_65() -> usize {
    {
        return (1_usize).wrapping_add(__cpp2rust_index_among_66() as usize);
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_index_among_66() -> usize {
    {
        return 0_usize;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_index_among_67() -> usize {
    {
        return (1_usize).wrapping_add(__cpp2rust_index_among_68() as usize);
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_index_among_68() -> usize {
    {
        return (1_usize).wrapping_add(__cpp2rust_index_among_69() as usize);
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_index_among_69() -> usize {
    {
        return 0_usize;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_index_among_70() -> usize {
    {
        return (1_usize).wrapping_add(__cpp2rust_index_among_71() as usize);
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_index_among_71() -> usize {
    {
        return (1_usize).wrapping_add(__cpp2rust_index_among_72() as usize);
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_index_among_72() -> usize {
    {
        return (1_usize).wrapping_add(__cpp2rust_index_among_73() as usize);
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_index_among_73() -> usize {
    {
        return 0_usize;
    }
    panic!("ub: non-void function does not return a value")
}
pub static mut __cpp2rust_moves_into_variant_74: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { true });
pub static mut __cpp2rust_moves_into_variant_76: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { true });
pub static mut __cpp2rust_moves_into_variant_78: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { true });
pub static mut __cpp2rust_moves_into_variant_80: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { false });
pub static mut __cpp2rust_moves_into_variant_82: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { false });
pub static mut __cpp2rust_is_made_first_83: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe {
        (false)
            || ((((false) && ((::std::mem::size_of::<std_any>()) <= (256_usize))) || (true))
                && (true)
                && (((true) && (true))
                    && (((true) && (true)) && (((true) && (true)) && ((true) && (true))))))
    });
pub static mut __cpp2rust_is_made_first_87: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe {
        (false)
            || ((((false) && ((::std::mem::size_of::<std_shared_ptr_int_>()) <= (256_usize)))
                || (true))
                && (true)
                && (((true) && (true))
                    && (((true) && (true)) && (((true) && (true)) && ((true) && (true))))))
    });
pub static mut __cpp2rust_is_made_first_91: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe {
        (false)
            || ((((false) && ((::std::mem::size_of::<std_function_int____>()) <= (256_usize)))
                || (true))
                && (true)
                && (((true) && (true))
                    && (((true) && (true)) && (((true) && (true)) && ((true) && (true))))))
    });
pub static mut __cpp2rust_is_made_first_95: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe {
        (false)
            || ((((false) && ((::std::mem::size_of::<ThrowOnCopy_16>()) <= (256_usize)))
                || (false))
                && (true)
                && (((true) && (true)) && ((true) && (true))))
    });
pub static mut __cpp2rust_is_made_first_99: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe {
        (true)
            || ((((true) && ((::std::mem::size_of::<i32>()) <= (256_usize))) || (false))
                && (true)
                && (((true) && (true)) && ((true) && (true))))
    });
pub static mut __cpp2rust_is_trivial_alternative_23: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { (false) && (false) && (false) && (false) && (false) });
pub static mut __cpp2rust_is_trivial_alternative_22: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { (false) && (false) && (false) && (false) && (false) });
pub static mut __cpp2rust_is_trivial_alternative_21: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { (false) && (false) && (false) && (false) && (false) });
pub static mut __cpp2rust_is_trivial_alternative_20: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { (true) && (true) && (true) && (true) && (true) });
pub static mut __cpp2rust_is_trivial_alternative_50: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { (false) && (false) && (false) && (false) && (true) });
impl std___cpp2rust_union_false__int__std_any__std_shared_ptr_int___std_function_int_____ {
    pub unsafe fn construct_1(
        this: *mut Self,
        mut _a0: std_in_place_index_t_0_,
        args: RvalueRef<i32>,
    ) {
        let args = args.as_ptr() as *mut i32;
        this.write(
            std___cpp2rust_union_false__int__std_any__std_shared_ptr_int___std_function_int_____ {
                first: (*args),
            },
        );
    }
}
#[repr(C)]
#[derive(TypeTraits, CppRecord)]
pub union std___cpp2rust_union_false__int__std_any__std_shared_ptr_int___std_function_int_____ {
    pub none: libc::c_char,
    pub first: i32,
    pub rest: ::std::mem::ManuallyDrop<
        std___cpp2rust_union_false__std_any__std_shared_ptr_int___std_function_int_____,
    >,
}
impl std___cpp2rust_union_false__int__std_any__std_shared_ptr_int___std_function_int_____ {}
impl Destructible
    for std___cpp2rust_union_false__int__std_any__std_shared_ptr_int___std_function_int_____
{
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this =  this.as_ptr() as *mut std___cpp2rust_union_false__int__std_any__std_shared_ptr_int___std_function_int_____  ;
    }
}
#[repr(C)]
#[derive(TypeTraits, CppRecord)]
pub union std___cpp2rust_union_false__std_any__std_shared_ptr_int___std_function_int_____ {
    pub none: libc::c_char,
    pub first: ::std::mem::ManuallyDrop<std_any>,
    pub rest: ::std::mem::ManuallyDrop<
        std___cpp2rust_union_false__std_shared_ptr_int___std_function_int_____,
    >,
}
impl std___cpp2rust_union_false__std_any__std_shared_ptr_int___std_function_int_____ {}
#[repr(C)]
#[derive(TypeTraits, CppRecord)]
pub union std___cpp2rust_union_false__std_shared_ptr_int___std_function_int_____ {
    pub none: libc::c_char,
    pub first: ::std::mem::ManuallyDrop<std_shared_ptr_int_>,
    pub rest: ::std::mem::ManuallyDrop<std___cpp2rust_union_false__std_function_int_____>,
}
impl std___cpp2rust_union_false__std_shared_ptr_int___std_function_int_____ {}
#[repr(C)]
#[derive(TypeTraits, CppRecord)]
pub union std___cpp2rust_union_false__std_function_int_____ {
    pub none: libc::c_char,
    pub first: ::std::mem::ManuallyDrop<std_function_int____>,
    pub rest: std___cpp2rust_union_false_,
}
impl std___cpp2rust_union_false__std_function_int_____ {}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub union std___cpp2rust_union_false_ {
    __empty: u8,
}
impl std___cpp2rust_union_true__int__ThrowOnCopy_ {
    pub unsafe fn construct_1(
        this: *mut Self,
        mut _a0: std_in_place_index_t_0_,
        args: RvalueRef<i32>,
    ) {
        let args = args.as_ptr() as *mut i32;
        this.write(std___cpp2rust_union_true__int__ThrowOnCopy_ { first: (*args) });
    }
}
impl std___cpp2rust_union_true__int__ThrowOnCopy_ {
    pub unsafe fn construct_2(this: *mut Self, mut _a0: std_in_place_index_t_1_) {
        this.write(unsafe { std::mem::zeroed() });
        std___cpp2rust_union_true__ThrowOnCopy_::construct_1(
            (&raw const (*this).rest)
                .cast_mut()
                .cast::<std___cpp2rust_union_true__ThrowOnCopy_>(),
            *std::cell::LazyCell::force_mut(&mut *&raw mut in_place_index_1),
        );
    }
}
#[repr(C)]
#[derive(TypeTraits, CppRecord, Destructible, TriviallyDestructible)]
pub union std___cpp2rust_union_true__int__ThrowOnCopy_ {
    pub none: libc::c_char,
    pub first: i32,
    pub rest: ::std::mem::ManuallyDrop<std___cpp2rust_union_true__ThrowOnCopy_>,
}
impl std___cpp2rust_union_true__int__ThrowOnCopy_ {}
impl std___cpp2rust_union_true__ThrowOnCopy_ {
    pub unsafe fn construct_1(this: *mut Self, mut _a0: std_in_place_index_t_0_) {
        this.write(std___cpp2rust_union_true__ThrowOnCopy_ {
            first: ::std::mem::ManuallyDrop::new(<ThrowOnCopy_16>::default()),
        });
    }
}
#[repr(C)]
#[derive(TypeTraits, CppRecord, Destructible, TriviallyDestructible)]
pub union std___cpp2rust_union_true__ThrowOnCopy_ {
    pub none: libc::c_char,
    pub first: ::std::mem::ManuallyDrop<ThrowOnCopy_16>,
    pub rest: std___cpp2rust_union_true_,
}
impl std___cpp2rust_union_true__ThrowOnCopy_ {}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub union std___cpp2rust_union_true_ {
    __empty: u8,
}
pub unsafe fn __cpp2rust_alternative_60(
    all: LvalueRef<std___cpp2rust_union_true__int__ThrowOnCopy_>,
) -> LvalueRef<i32> {
    let all = all.as_ptr() as *mut std___cpp2rust_union_true__int__ThrowOnCopy_;
    {
        return LvalueRef::bind(&mut (*all).first);
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_alternative_128(
    all: LvalueRef<
        std___cpp2rust_union_false__int__std_any__std_shared_ptr_int___std_function_int_____,
    >,
) -> LvalueRef<i32> {
    let all =  all.as_ptr() as *mut std___cpp2rust_union_false__int__std_any__std_shared_ptr_int___std_function_int_____  ;
    {
        return LvalueRef::bind(&mut (*all).first);
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_alternative_44(
    all: LvalueRef<
        std___cpp2rust_union_false__int__std_any__std_shared_ptr_int___std_function_int_____,
    >,
) -> LvalueRef<std_any> {
    let all =  all.as_ptr() as *mut std___cpp2rust_union_false__int__std_any__std_shared_ptr_int___std_function_int_____  ;
    {
        return LvalueRef ::bind (  (__cpp2rust_alternative_129 ( LvalueRef ::bind ( & mut (*(&raw const ( * all ) . rest ).cast_mut().cast::<std___cpp2rust_union_false__std_any__std_shared_ptr_int___std_function_int_____ >()) ) , ) ).as_ptr() as *mut std_any   ) ;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_alternative_129(
    all: LvalueRef<std___cpp2rust_union_false__std_any__std_shared_ptr_int___std_function_int_____>,
) -> LvalueRef<std_any> {
    let all = all.as_ptr()
        as *mut std___cpp2rust_union_false__std_any__std_shared_ptr_int___std_function_int_____;
    {
        return LvalueRef::bind(&mut (*(&raw const (*all).first).cast_mut().cast::<std_any>()));
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_alternative_46(
    all: LvalueRef<
        std___cpp2rust_union_false__int__std_any__std_shared_ptr_int___std_function_int_____,
    >,
) -> LvalueRef<std_shared_ptr_int_> {
    let all =  all.as_ptr() as *mut std___cpp2rust_union_false__int__std_any__std_shared_ptr_int___std_function_int_____  ;
    {
        return LvalueRef ::bind (  (__cpp2rust_alternative_130 ( LvalueRef ::bind ( & mut (*(&raw const ( * all ) . rest ).cast_mut().cast::<std___cpp2rust_union_false__std_any__std_shared_ptr_int___std_function_int_____ >()) ) , ) ).as_ptr() as *mut std_shared_ptr_int_   ) ;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_alternative_130(
    all: LvalueRef<std___cpp2rust_union_false__std_any__std_shared_ptr_int___std_function_int_____>,
) -> LvalueRef<std_shared_ptr_int_> {
    let all = all.as_ptr()
        as *mut std___cpp2rust_union_false__std_any__std_shared_ptr_int___std_function_int_____;
    {
        return LvalueRef::bind(
            (__cpp2rust_alternative_131(LvalueRef::bind(
                &mut (*(&raw const (*all).rest)
                    .cast_mut()
                    .cast::<std___cpp2rust_union_false__std_shared_ptr_int___std_function_int_____>(
                )),
            )))
            .as_ptr() as *mut std_shared_ptr_int_,
        );
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_alternative_131(
    all: LvalueRef<std___cpp2rust_union_false__std_shared_ptr_int___std_function_int_____>,
) -> LvalueRef<std_shared_ptr_int_> {
    let all =
        all.as_ptr() as *mut std___cpp2rust_union_false__std_shared_ptr_int___std_function_int_____;
    {
        return LvalueRef::bind(
            &mut (*(&raw const (*all).first)
                .cast_mut()
                .cast::<std_shared_ptr_int_>()),
        );
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_alternative_48(
    all: LvalueRef<
        std___cpp2rust_union_false__int__std_any__std_shared_ptr_int___std_function_int_____,
    >,
) -> LvalueRef<std_function_int____> {
    let all =  all.as_ptr() as *mut std___cpp2rust_union_false__int__std_any__std_shared_ptr_int___std_function_int_____  ;
    {
        return LvalueRef ::bind (  (__cpp2rust_alternative_132 ( LvalueRef ::bind ( & mut (*(&raw const ( * all ) . rest ).cast_mut().cast::<std___cpp2rust_union_false__std_any__std_shared_ptr_int___std_function_int_____ >()) ) , ) ).as_ptr() as *mut std_function_int____   ) ;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_alternative_132(
    all: LvalueRef<std___cpp2rust_union_false__std_any__std_shared_ptr_int___std_function_int_____>,
) -> LvalueRef<std_function_int____> {
    let all = all.as_ptr()
        as *mut std___cpp2rust_union_false__std_any__std_shared_ptr_int___std_function_int_____;
    {
        return LvalueRef::bind(
            (__cpp2rust_alternative_133(LvalueRef::bind(
                &mut (*(&raw const (*all).rest)
                    .cast_mut()
                    .cast::<std___cpp2rust_union_false__std_shared_ptr_int___std_function_int_____>(
                )),
            )))
            .as_ptr() as *mut std_function_int____,
        );
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_alternative_133(
    all: LvalueRef<std___cpp2rust_union_false__std_shared_ptr_int___std_function_int_____>,
) -> LvalueRef<std_function_int____> {
    let all =
        all.as_ptr() as *mut std___cpp2rust_union_false__std_shared_ptr_int___std_function_int_____;
    {
        return LvalueRef::bind(
            (__cpp2rust_alternative_134(LvalueRef::bind(
                &mut (*(&raw const (*all).rest)
                    .cast_mut()
                    .cast::<std___cpp2rust_union_false__std_function_int_____>()),
            )))
            .as_ptr() as *mut std_function_int____,
        );
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_alternative_134(
    all: LvalueRef<std___cpp2rust_union_false__std_function_int_____>,
) -> LvalueRef<std_function_int____> {
    let all = all.as_ptr() as *mut std___cpp2rust_union_false__std_function_int_____;
    {
        return LvalueRef::bind(
            &mut (*(&raw const (*all).first)
                .cast_mut()
                .cast::<std_function_int____>()),
        );
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_alternative_61(
    all: LvalueRef<Const<std___cpp2rust_union_true__int__ThrowOnCopy_>>,
) -> LvalueRef<Const<i32>> {
    let all = all.as_ptr() as *const std___cpp2rust_union_true__int__ThrowOnCopy_;
    {
        return LvalueRef::bind(&(*all).first);
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_alternative_59(
    all: LvalueRef<std___cpp2rust_union_true__int__ThrowOnCopy_>,
) -> LvalueRef<ThrowOnCopy_16> {
    let all = all.as_ptr() as *mut std___cpp2rust_union_true__int__ThrowOnCopy_;
    {
        return LvalueRef::bind(
            (__cpp2rust_alternative_135(LvalueRef::bind(
                &mut (*(&raw const (*all).rest)
                    .cast_mut()
                    .cast::<std___cpp2rust_union_true__ThrowOnCopy_>()),
            )))
            .as_ptr() as *mut ThrowOnCopy_16,
        );
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_alternative_135(
    all: LvalueRef<std___cpp2rust_union_true__ThrowOnCopy_>,
) -> LvalueRef<ThrowOnCopy_16> {
    let all = all.as_ptr() as *mut std___cpp2rust_union_true__ThrowOnCopy_;
    {
        return LvalueRef::bind(
            &mut (*(&raw const (*all).first)
                .cast_mut()
                .cast::<ThrowOnCopy_16>()),
        );
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_alternative_62(
    all: LvalueRef<Const<std___cpp2rust_union_true__int__ThrowOnCopy_>>,
) -> LvalueRef<Const<ThrowOnCopy_16>> {
    let all = all.as_ptr() as *const std___cpp2rust_union_true__int__ThrowOnCopy_;
    {
        return LvalueRef::bind(
            (__cpp2rust_alternative_136(LvalueRef::bind(
                &(*(&raw const (*all).rest)
                    .cast_mut()
                    .cast::<std___cpp2rust_union_true__ThrowOnCopy_>()),
            )))
            .as_ptr() as *const ThrowOnCopy_16,
        );
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_alternative_136(
    all: LvalueRef<Const<std___cpp2rust_union_true__ThrowOnCopy_>>,
) -> LvalueRef<Const<ThrowOnCopy_16>> {
    let all = all.as_ptr() as *const std___cpp2rust_union_true__ThrowOnCopy_;
    {
        return LvalueRef::bind(
            &(*(&raw const (*all).first)
                .cast_mut()
                .cast::<ThrowOnCopy_16>()),
        );
    }
    panic!("ub: non-void function does not return a value")
}
impl
    std___cpp2rust_variant_storage_false__int__std_any__std_shared_ptr_int___std_function_int_____
{
    pub unsafe fn constructor_2_1(
        this: *mut Self,
        mut index: std_in_place_index_t_0_,
        args: RvalueRef<i32>,
    ) {
        let args = args.as_ptr() as *mut i32;
        std___cpp2rust_union_false__int__std_any__std_shared_ptr_int___std_function_int_____::construct_1(&raw mut (*this).__all, index , RvalueRef::bind(args )) ;
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__all));
            }
        });
        (&raw mut (*this).__index).write(0_u64 as u8);
    }
}
#[repr(C)]
#[derive(TypeTraits, CppRecord)]
pub struct std___cpp2rust_variant_storage_false__int__std_any__std_shared_ptr_int___std_function_int_____
{
    pub __all: std___cpp2rust_union_false__int__std_any__std_shared_ptr_int___std_function_int_____,
    pub __index: u8,
}
impl
    std___cpp2rust_variant_storage_false__int__std_any__std_shared_ptr_int___std_function_int_____
{
    pub unsafe fn __reset(this: LvalueRef<Self>) {
        let this =  this.as_ptr() as *mut std___cpp2rust_variant_storage_false__int__std_any__std_shared_ptr_int___std_function_int_____  ;
        std___cpp2rust_variant_storage_false__int__std_any__std_shared_ptr_int___std_function_int_____::__destroy_7_0 ( LvalueRef::bind(this ) , ) ;
    }
    pub unsafe fn __destroy_7_0(this: LvalueRef<Self>) {
        let this =  this.as_ptr() as *mut std___cpp2rust_variant_storage_false__int__std_any__std_shared_ptr_int___std_function_int_____  ;
        {
            if ((*this).__index as u64) == (0_u64) {
                (*this).__index = (18446744073709551615 as usize) as u8;
                _ = (__cpp2rust_alternative_128(LvalueRef::bind(&mut (*this).__all))).as_ptr()
                    as *mut i32;
            } else {
                std___cpp2rust_variant_storage_false__int__std_any__std_shared_ptr_int___std_function_int_____::__destroy_7_1 ( LvalueRef::bind(this ) , ) ;
            }
        }
    }
    pub unsafe fn __destroy_7_1(this: LvalueRef<Self>) {
        let this =  this.as_ptr() as *mut std___cpp2rust_variant_storage_false__int__std_any__std_shared_ptr_int___std_function_int_____  ;
        {
            if ((*this).__index as u64) == (1_u64) {
                (*this).__index = (18446744073709551615 as usize) as u8;
                <std_any as Destructible>::destroy(LvalueRef::bind(
                    &raw mut (*((__cpp2rust_alternative_44(LvalueRef::bind(&mut (*this).__all)))
                        .as_ptr() as *mut std_any)),
                ));
            } else {
                std___cpp2rust_variant_storage_false__int__std_any__std_shared_ptr_int___std_function_int_____::__destroy_7_2 ( LvalueRef::bind(this ) , ) ;
            }
        }
    }
    pub unsafe fn __destroy_7_2(this: LvalueRef<Self>) {
        let this =  this.as_ptr() as *mut std___cpp2rust_variant_storage_false__int__std_any__std_shared_ptr_int___std_function_int_____  ;
        {
            if ((*this).__index as u64) == (2_u64) {
                (*this).__index = (18446744073709551615 as usize) as u8;
                <std_shared_ptr_int_ as Destructible>::destroy(LvalueRef::bind(
                    &raw mut (*((__cpp2rust_alternative_46(LvalueRef::bind(&mut (*this).__all)))
                        .as_ptr() as *mut std_shared_ptr_int_)),
                ));
            } else {
                std___cpp2rust_variant_storage_false__int__std_any__std_shared_ptr_int___std_function_int_____::__destroy_7_3 ( LvalueRef::bind(this ) , ) ;
            }
        }
    }
    pub unsafe fn __destroy_7_3(this: LvalueRef<Self>) {
        let this =  this.as_ptr() as *mut std___cpp2rust_variant_storage_false__int__std_any__std_shared_ptr_int___std_function_int_____  ;
        {
            if ((*this).__index as u64) == (3_u64) {
                (*this).__index = (18446744073709551615 as usize) as u8;
                <std_function_int____ as Destructible>::destroy(LvalueRef::bind(
                    &raw mut (*((__cpp2rust_alternative_48(LvalueRef::bind(&mut (*this).__all)))
                        .as_ptr() as *mut std_function_int____)),
                ));
            } else {
                std___cpp2rust_variant_storage_false__int__std_any__std_shared_ptr_int___std_function_int_____::__destroy_7_4 ( LvalueRef::bind(this ) , ) ;
            }
        }
    }
    pub unsafe fn __destroy_7_4(this: LvalueRef<Self>) {
        let this =  this.as_ptr() as *mut std___cpp2rust_variant_storage_false__int__std_any__std_shared_ptr_int___std_function_int_____  ;
        {}
    }
}
impl Destructible for std___cpp2rust_variant_storage_false__int__std_any__std_shared_ptr_int___std_function_int_____ { unsafe fn destroy ( this: LvalueRef<Self> , ) { let _noexcept = ::libcc2rs::NoExcept::new(); let this =  this.as_ptr() as *mut std___cpp2rust_variant_storage_false__int__std_any__std_shared_ptr_int___std_function_int_____  ; std___cpp2rust_variant_storage_false__int__std_any__std_shared_ptr_int___std_function_int_____::__reset ( LvalueRef::bind(this ) , ) ;
Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__all));
} }
impl std___cpp2rust_variant_storage_true__int__ThrowOnCopy_ {
    pub unsafe fn constructor_2_2(this: *mut Self, mut index: std_in_place_index_t_1_) {
        std___cpp2rust_union_true__int__ThrowOnCopy_::construct_2(&raw mut (*this).__all, index);
        (&raw mut (*this).__index).write(1_u64 as u8);
    }
}
impl std___cpp2rust_variant_storage_true__int__ThrowOnCopy_ {
    pub unsafe fn constructor_2_1(
        this: *mut Self,
        mut index: std_in_place_index_t_0_,
        args: RvalueRef<i32>,
    ) {
        let args = args.as_ptr() as *mut i32;
        std___cpp2rust_union_true__int__ThrowOnCopy_::construct_1(
            &raw mut (*this).__all,
            index,
            RvalueRef::bind(args),
        );
        (&raw mut (*this).__index).write(0_u64 as u8);
    }
}
#[repr(C)]
#[derive(TypeTraits, CppRecord, Destructible, TriviallyDestructible)]
pub struct std___cpp2rust_variant_storage_true__int__ThrowOnCopy_ {
    pub __all: std___cpp2rust_union_true__int__ThrowOnCopy_,
    pub __index: u8,
}
impl std___cpp2rust_variant_storage_true__int__ThrowOnCopy_ {
    pub unsafe fn __reset(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std___cpp2rust_variant_storage_true__int__ThrowOnCopy_;
        (*this).__index = (18446744073709551615 as usize) as u8;
    }
}
impl std_variant_int__std_any__std_shared_ptr_int___std_function_int_____ {}
impl std_variant_int__ThrowOnCopy_ {}
impl std_variant_int__ThrowOnCopy_ {}
pub unsafe fn get_137(v: LvalueRef<std_variant_int__ThrowOnCopy_>) -> LvalueRef<i32> {
    let v = v.as_ptr() as *mut std_variant_int__ThrowOnCopy_;
    if (std_variant_int__ThrowOnCopy_::index(LvalueRef::bind(&raw const (*v)))) != (0_u64 as usize)
    {
        throwing___throw_bad_variant_access_138();
    }
    return LvalueRef::bind(
        (__cpp2rust_alternative_60(LvalueRef::bind(&mut (*v).__base.__all))).as_ptr() as *mut i32,
    );
}
pub unsafe fn bad_139(
    v: LvalueRef<std_variant_int__std_any__std_shared_ptr_int___std_function_int_____>,
) -> bool {
    let v = v.as_ptr() as *mut std_variant_int__std_any__std_shared_ptr_int___std_function_int_____;
    match ::libcc2rs::catch::<()>(&["i"], || unsafe {
        {
            let mut t: ThrowOnCopy_7 = <ThrowOnCopy_7>::default();
            std_variant_int__std_any__std_shared_ptr_int___std_function_int_____::emplace_14_class_std_any_struct_ThrowOnCopy_ref_0 ( LvalueRef::bind(&raw mut ( * v ) ) , LvalueRef ::bind ( & mut t ) , ) ;
        };
        ::libcc2rs::Flow::Next
    }) {
        Ok(::libcc2rs::Flow::Next) => {}
        Err(__caught) => {
            if let Some(__thrown) = __caught.get::<*mut i32>("i") {
                return std_variant_int__std_any__std_shared_ptr_int___std_function_int_____::valueless_by_exception ( LvalueRef::bind(&raw const ( * v ) ) , ) ;
            } else {
                unreachable!()
            }
        }
        _ => unreachable!(),
    };
    return false;
}
pub unsafe fn bad_140(
    v: LvalueRef<std_variant_int__std_any__std_shared_ptr_int___std_function_int_____>,
) -> bool {
    let v = v.as_ptr() as *mut std_variant_int__std_any__std_shared_ptr_int___std_function_int_____;
    match ::libcc2rs::catch::<()>(&["i"], || unsafe {
        {
            {
                temporary!(__tmp_5: X_45 = ZeroInitialization::zero_init());
                {
                    temporary!(__tmp_5 = <X_45>::default());
                    std_variant_int__std_any__std_shared_ptr_int___std_function_int_____::emplace_14_class_std_shared_ptr_int__struct_X_0 ( LvalueRef::bind(&raw mut ( * v ) ) , RvalueRef ::bind ( & mut __tmp_5 ) , )
                }
            };
        };
        ::libcc2rs::Flow::Next
    }) {
        Ok(::libcc2rs::Flow::Next) => {}
        Err(__caught) => {
            if let Some(__thrown) = __caught.get::<*mut i32>("i") {
                return std_variant_int__std_any__std_shared_ptr_int___std_function_int_____::valueless_by_exception ( LvalueRef::bind(&raw const ( * v ) ) , ) ;
            } else {
                unreachable!()
            }
        }
        _ => unreachable!(),
    };
    return false;
}
pub unsafe fn bad_141(
    v: LvalueRef<std_variant_int__std_any__std_shared_ptr_int___std_function_int_____>,
) -> bool {
    let v = v.as_ptr() as *mut std_variant_int__std_any__std_shared_ptr_int___std_function_int_____;
    match ::libcc2rs::catch::<()>(&["i"], || unsafe {
        {
            {
                temporary!(__tmp_6: X_47 = ZeroInitialization::zero_init());
                {
                    temporary!(__tmp_6 = <X_47>::default());
                    std_variant_int__std_any__std_shared_ptr_int___std_function_int_____::emplace_14_class_std_function_int__void___struct_X_0 ( LvalueRef::bind(&raw mut ( * v ) ) , RvalueRef ::bind ( & mut __tmp_6 ) , )
                }
            };
        };
        ::libcc2rs::Flow::Next
    }) {
        Ok(::libcc2rs::Flow::Next) => {}
        Err(__caught) => {
            if let Some(__thrown) = __caught.get::<*mut i32>("i") {
                return std_variant_int__std_any__std_shared_ptr_int___std_function_int_____::valueless_by_exception ( LvalueRef::bind(&raw const ( * v ) ) , ) ;
            } else {
                unreachable!()
            }
        }
        _ => unreachable!(),
    };
    return false;
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct X_9 {
    __empty: EmptyObject,
}
impl X_9 {
    pub unsafe fn to_std_any(this: LvalueRef<Const<Self>>, __return: *mut std_any) {
        let this = this.as_ptr() as *const X_9;
        ::libcc2rs::throw_unsafe(
            Box::leak(Box::new(1)) as *mut i32,
            "int",
            [("i", |__p| Box::new(__p))],
        );
        panic!("ub: non-void function does not return a value")
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, TriviallyDestructible, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
pub struct ThrowOnCopy_7 {
    __empty: EmptyObject,
}
impl ThrowOnCopy_7 {
    pub unsafe fn constructor_1(this: *mut Self) {
        _ = <Self as Default>::default();
    }
    pub unsafe fn constructor_2(this: *mut Self, _a0: LvalueRef<Const<ThrowOnCopy_7>>) {
        let _a0 = _a0.as_ptr() as *const ThrowOnCopy_7;
        ::libcc2rs::throw_unsafe(
            Box::leak(Box::new(1)) as *mut i32,
            "int",
            [("i", |__p| Box::new(__p))],
        );
    }
}
impl Default for ThrowOnCopy_7 {
    fn default() -> Self {
        unsafe {
            ThrowOnCopy_7 {
                __empty: EmptyObject::new(),
            }
        }
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct X_45 {
    __empty: EmptyObject,
}
impl X_45 {
    pub unsafe fn to_std_shared_ptr_int_(
        this: LvalueRef<Const<Self>>,
        __return: *mut std_shared_ptr_int_,
    ) {
        let this = this.as_ptr() as *const X_45;
        ::libcc2rs::throw_unsafe(
            Box::leak(Box::new(1)) as *mut i32,
            "int",
            [("i", |__p| Box::new(__p))],
        );
        panic!("ub: non-void function does not return a value")
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, TriviallyDestructible, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
pub struct ThrowOnCopy_10 {
    __empty: EmptyObject,
}
impl ThrowOnCopy_10 {
    pub unsafe fn constructor_1(this: *mut Self) {
        _ = <Self as Default>::default();
    }
    pub unsafe fn constructor_2(this: *mut Self, _a0: LvalueRef<Const<ThrowOnCopy_10>>) {
        let _a0 = _a0.as_ptr() as *const ThrowOnCopy_10;
        ::libcc2rs::throw_unsafe(
            Box::leak(Box::new(1)) as *mut i32,
            "int",
            [("i", |__p| Box::new(__p))],
        );
    }
}
impl Default for ThrowOnCopy_10 {
    fn default() -> Self {
        unsafe {
            ThrowOnCopy_10 {
                __empty: EmptyObject::new(),
            }
        }
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct X_47 {
    __empty: EmptyObject,
}
impl X_47 {
    pub unsafe fn to_std_function_int____(
        this: LvalueRef<Const<Self>>,
        __return: *mut std_function_int____,
    ) {
        let this = this.as_ptr() as *const X_47;
        ::libcc2rs::throw_unsafe(
            Box::leak(Box::new(1)) as *mut i32,
            "int",
            [("i", |__p| Box::new(__p))],
        );
        panic!("ub: non-void function does not return a value")
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, TriviallyDestructible, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
pub struct ThrowOnCopy_11 {
    __empty: EmptyObject,
}
impl ThrowOnCopy_11 {
    pub unsafe fn constructor_1(this: *mut Self) {
        _ = <Self as Default>::default();
    }
    pub unsafe fn constructor_2(this: *mut Self, _a0: LvalueRef<Const<ThrowOnCopy_11>>) {
        let _a0 = _a0.as_ptr() as *const ThrowOnCopy_11;
        ::libcc2rs::throw_unsafe(
            Box::leak(Box::new(1)) as *mut i32,
            "int",
            [("i", |__p| Box::new(__p))],
        );
    }
}
impl Default for ThrowOnCopy_11 {
    fn default() -> Self {
        unsafe {
            ThrowOnCopy_11 {
                __empty: EmptyObject::new(),
            }
        }
    }
}
pub unsafe fn plain_142() -> i32 {
    return 3;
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
        std_variant_int__std_any__std_shared_ptr_int___std_function_int_____,
        |v| {
            temporary!(__tmp_7: i32 = ZeroInitialization::zero_init());
            std_variant_int__std_any__std_shared_ptr_int___std_function_int_____::constructor_4_1(
                v,
                RvalueRef::bind(temporary!(__tmp_7 = 3)),
            )
        }
    );
    libc::printf(
        c"%d ".as_ptr() as *const libc::c_char,
        bad_139(LvalueRef::bind(&mut v)) as i32,
    );
    libc::printf(
        c"%d ".as_ptr() as *const libc::c_char,
        bad_140(LvalueRef::bind(&mut v)) as i32,
    );
    libc::printf(
        c"%d %zu\n".as_ptr() as *const libc::c_char,
        bad_141(LvalueRef::bind(&mut v)) as i32,
        std_variant_int__std_any__std_shared_ptr_int___std_function_int_____::index(
            LvalueRef::bind(&raw const v),
        ),
    );
    object!(
        v1,
        std_variant_int__ThrowOnCopy_::constructor_5_2(*std::cell::LazyCell::force_mut(
            &mut *&raw mut in_place_type_0
        ))
    );
    object!(v2, std_variant_int__ThrowOnCopy_, |v2| {
        temporary!(__tmp_8: i32 = ZeroInitialization::zero_init());
        std_variant_int__ThrowOnCopy_::constructor_4_1(v2, RvalueRef::bind(temporary!(__tmp_8 = 2)))
    });
    match ::libcc2rs::catch::<()>(&["i"], || unsafe {
        assign!(v2 = v1);
        ::libcc2rs::Flow::Next
    }) {
        Ok(::libcc2rs::Flow::Next) => {}
        Err(__caught) => {
            if let Some(__thrown) = __caught.get::<*mut i32>("i") {
                libc::printf(
                    c"%zu %d\n".as_ptr() as *const libc::c_char,
                    std_variant_int__ThrowOnCopy_::index(LvalueRef::bind(&raw const v2)),
                    *((get_137(LvalueRef::bind(&mut v2))).as_ptr() as *mut i32),
                );
            } else {
                unreachable!()
            }
        }
        _ => unreachable!(),
    };
    match ::libcc2rs::catch::<()>(&["i"], || unsafe {
        let mut toc: ThrowOnCopy_16 = <ThrowOnCopy_16>::default();
        std_variant_int__ThrowOnCopy_::operator_assign_11_struct_ThrowOnCopy_ref_0_1_0(
            LvalueRef::bind(&raw mut v2),
            LvalueRef::bind(&mut toc),
        );
        ::libcc2rs::Flow::Next
    }) {
        Ok(::libcc2rs::Flow::Next) => {}
        Err(__caught) => {
            if let Some(__thrown) = __caught.get::<*mut i32>("i") {
                libc::printf(
                    c"%zu %d\n".as_ptr() as *const libc::c_char,
                    std_variant_int__ThrowOnCopy_::index(LvalueRef::bind(&raw const v2)),
                    *((get_137(LvalueRef::bind(&mut v2))).as_ptr() as *mut i32),
                );
            } else {
                unreachable!()
            }
        }
        _ => unreachable!(),
    };
    object!(
        f,
        std_function_int____::constructor_5_1(Some(plain_142 as unsafe fn() -> i32))
    );
    libc::printf(
        c"%d %d %d\n".as_ptr() as *const libc::c_char,
        ((std_function_int____::target_15_void(LvalueRef::bind(&raw mut f))).is_null()) as i32,
        ((std_function_int____::target_15_int__void_(LvalueRef::bind(&raw mut f))).is_none())
            as i32,
        (*std_function_int____::target_15_int__ptr__void_(LvalueRef::bind(&raw mut f))).unwrap()(),
    );
    0
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, TriviallyDestructible, MoveAssignable)]
pub struct ThrowOnCopy_16 {
    __empty: EmptyObject,
}
impl ThrowOnCopy_16 {
    pub unsafe fn constructor_1(this: *mut Self) {
        _ = <Self as Default>::default();
    }
    pub unsafe fn constructor_2(this: *mut Self, _a0: LvalueRef<Const<ThrowOnCopy_16>>) {
        let _a0 = _a0.as_ptr() as *const ThrowOnCopy_16;
        ::libcc2rs::throw_unsafe(
            Box::leak(Box::new(1)) as *mut i32,
            "int",
            [("i", |__p| Box::new(__p))],
        );
    }
    pub unsafe fn constructor_3(this: *mut Self, _a0: RvalueRef<ThrowOnCopy_16>) {
        let _a0 = _a0.as_ptr() as *mut ThrowOnCopy_16;
    }
}
impl CopyAssignable for ThrowOnCopy_16 {
    unsafe fn copy_assign(
        this: LvalueRef<Self>,
        _a0: LvalueRef<Const<ThrowOnCopy_16>>,
    ) -> LvalueRef<ThrowOnCopy_16> {
        let this = this.as_ptr() as *mut ThrowOnCopy_16;
        let _a0 = _a0.as_ptr() as *const ThrowOnCopy_16;
        ::libcc2rs::throw_unsafe(
            Box::leak(Box::new(c"no".as_ptr())) as *mut *const libc::c_char,
            "const char *",
            [
                ("PKc", |__p| Box::new(__p)),
                ("PKv", |__p| {
                    Box::new(Box::into_raw(Box::new((*__p) as *const ::libc::c_void)))
                }),
            ],
        );
        panic!("ub: non-void function does not return a value")
    }
}
impl Default for ThrowOnCopy_16 {
    fn default() -> Self {
        unsafe {
            ThrowOnCopy_16 {
                __empty: EmptyObject::new(),
            }
        }
    }
}
pub unsafe fn type_info_of_8(mut name: *const libc::c_char) -> LvalueRef<Const<std_type_info>> {
    if (name).is_null() {
        throwing___throw_bad_typeid_145();
    }
    {
        let mut node: *mut Node_143 = *std::cell::LazyCell::force_mut(&mut *&raw mut first_144);
        'loop_: while !((node).is_null()) {
            'for_body: {
                if (libc::strcmp(
                    std_type_info::name(LvalueRef::bind(&raw const (*node).info)),
                    name,
                )) == (0)
                {
                    return LvalueRef::bind(&(*node).info);
                }
            }
            node = (*node).next;
        }
    }
    (*std::cell::LazyCell::force_mut(&mut *&raw mut first_144)) = {
        let __p: *mut Node_143 = Box::leak(Box::new(<Node_143>::zero_init()));
        {
            std_type_info::constructor_1(&raw mut (*__p).info, name);
            (&raw mut (*__p).next).write(*std::cell::LazyCell::force_mut(&mut *&raw mut first_144));
        };
        __p
    };
    return LvalueRef::bind(&(*(*std::cell::LazyCell::force_mut(&mut *&raw mut first_144))).info);
}
pub unsafe fn throwing___throw_bad_typeid_145() {
    ::libcc2rs::throw_unsafe(
        {
            let __p: *mut std_bad_typeid = Box::leak(Box::new(<std_bad_typeid>::zero_init()));
            std_bad_typeid::constructor_1(__p);
            __p
        },
        "std::bad_typeid",
        [
            ("St10bad_typeid", |__p| Box::new(__p)),
            ("St9exception", |__p| {
                Box::new(base_ptr!(__p, __base) as *mut std_exception)
            }),
        ],
    );
}
pub unsafe fn throwing___throw_bad_variant_access_138() {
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
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct Node_143 {
    pub info: std_type_info,
    pub next: *mut Node_143,
}
static mut first_144: std::cell::LazyCell<*mut Node_143> =
    std::cell::LazyCell::new(|| unsafe { std::ptr::null_mut() });
impl Destructible
    for std___cpp2rust_union_false__std_any__std_shared_ptr_int___std_function_int_____
{
    unsafe fn destroy(this: LvalueRef<Self>) {
        unreachable!(
            "std___cpp2rust_union_false__std_any__std_shared_ptr_int___std_function_int_____::destroy is never defined"
        )
    }
}
impl Destructible for std___cpp2rust_union_false__std_function_int_____ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        unreachable!("std___cpp2rust_union_false__std_function_int_____::destroy is never defined")
    }
}
impl Destructible for std___cpp2rust_union_false__std_shared_ptr_int___std_function_int_____ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        unreachable!(
            "std___cpp2rust_union_false__std_shared_ptr_int___std_function_int_____::destroy is never defined"
        )
    }
}
impl MoveAssignable for std_variant_int__ThrowOnCopy_ {
    unsafe fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!("std_variant_int__ThrowOnCopy_::move_assign is never defined")
    }
}
impl CopyAssignable for std_variant_int__std_any__std_shared_ptr_int___std_function_int_____ {
    unsafe fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        unreachable!(
            "std_variant_int__std_any__std_shared_ptr_int___std_function_int_____::copy_assign is never defined"
        )
    }
}
impl MoveAssignable for std_variant_int__std_any__std_shared_ptr_int___std_function_int_____ {
    unsafe fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!(
            "std_variant_int__std_any__std_shared_ptr_int___std_function_int_____::move_assign is never defined"
        )
    }
}
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const in_place_type_0);
    std::cell::LazyCell::force(&*&raw const in_place_index_1);
    std::cell::LazyCell::force(&*&raw const in_place_index_2);
    std::cell::LazyCell::force(&*&raw const value_3);
    std::cell::LazyCell::force(&*&raw const value_4);
    std::cell::LazyCell::force(&*&raw const value_5);
    std::cell::LazyCell::force(&*&raw const value_6);
    std::cell::LazyCell::force(&*&raw const variant_npos_18);
    std::cell::LazyCell::force(&*&raw const __trivial_19);
    std::cell::LazyCell::force(&*&raw const __copies_24);
    std::cell::LazyCell::force(&*&raw const __moves_29);
    std::cell::LazyCell::force(&*&raw const __copy_assigns_34);
    std::cell::LazyCell::force(&*&raw const __move_assigns_39);
    std::cell::LazyCell::force(&*&raw const __trivial_49);
    std::cell::LazyCell::force(&*&raw const __copies_51);
    std::cell::LazyCell::force(&*&raw const __moves_53);
    std::cell::LazyCell::force(&*&raw const __copy_assigns_55);
    std::cell::LazyCell::force(&*&raw const __move_assigns_57);
    std::cell::LazyCell::force(&*&raw const __cpp2rust_moves_into_variant_74);
    std::cell::LazyCell::force(&*&raw const __cpp2rust_moves_into_variant_76);
    std::cell::LazyCell::force(&*&raw const __cpp2rust_moves_into_variant_78);
    std::cell::LazyCell::force(&*&raw const __cpp2rust_moves_into_variant_80);
    std::cell::LazyCell::force(&*&raw const __cpp2rust_moves_into_variant_82);
    std::cell::LazyCell::force(&*&raw const __cpp2rust_is_made_first_83);
    std::cell::LazyCell::force(&*&raw const __cpp2rust_is_made_first_87);
    std::cell::LazyCell::force(&*&raw const __cpp2rust_is_made_first_91);
    std::cell::LazyCell::force(&*&raw const __cpp2rust_is_made_first_95);
    std::cell::LazyCell::force(&*&raw const __cpp2rust_is_made_first_99);
    std::cell::LazyCell::force(&*&raw const __cpp2rust_is_trivial_alternative_23);
    std::cell::LazyCell::force(&*&raw const __cpp2rust_is_trivial_alternative_22);
    std::cell::LazyCell::force(&*&raw const __cpp2rust_is_trivial_alternative_21);
    std::cell::LazyCell::force(&*&raw const __cpp2rust_is_trivial_alternative_20);
    std::cell::LazyCell::force(&*&raw const __cpp2rust_is_trivial_alternative_50);
}
