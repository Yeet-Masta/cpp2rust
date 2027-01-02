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
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___any_construct {
    __empty: EmptyObject,
}
pub static mut value_0: std::cell::LazyCell<libc::c_char> =
    std::cell::LazyCell::new(|| unsafe { 0 as libc::c_char });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___any_tag_int_ {
    __empty: EmptyObject,
}
pub static mut value_1: std::cell::LazyCell<libc::c_char> =
    std::cell::LazyCell::new(|| unsafe { 0 as libc::c_char });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___any_tag_std_basic_string_char__ {
    __empty: EmptyObject,
}
pub static mut value_2: std::cell::LazyCell<libc::c_char> =
    std::cell::LazyCell::new(|| unsafe { 0 as libc::c_char });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___any_tag_long_ {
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
impl std___any_holder_int_ {
    pub unsafe fn constructor_1_1(
        this: *mut Self,
        mut _a0: std___any_construct,
        args: RvalueRef<i32>,
    ) {
        let args = args.as_ptr() as *mut i32;
        std___any_value::constructor_1(&raw mut (*this).__base);
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&std___any_holder_int_::__VTABLE_0));
        (&raw mut (*this).value).write(*args);
    }
}
impl std___any_holder_int_ {
    pub unsafe fn constructor_1_2(
        this: *mut Self,
        mut _a0: std___any_construct,
        args: LvalueRef<Const<i32>>,
    ) {
        let args = args.as_ptr() as *const i32;
        std___any_value::constructor_1(&raw mut (*this).__base);
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&std___any_holder_int_::__VTABLE_0));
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
pub struct std___any_holder_int_ {
    pub __base: std___any_value,
    pub value: i32,
}
impl std___any_holder_int_ {
    const __VTABLE_0: std___any_value_VTable = std___any_value_VTable {
        __type: TypeInfo::of::<std___any_holder_int_>(c"St12__any_holderIiE"),
        __cast: |__this, __type| unsafe {
            let __p =
                derived_ptr!(__this, std___any_holder_int_, __base) as *mut std___any_holder_int_;
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<std___any_holder_int_>() {
                return __p.cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |__this| unsafe {
            let __p =
                derived_ptr!(__this, std___any_holder_int_, __base) as *mut std___any_holder_int_;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
            ::std::mem::drop(Box::from_raw(__p));
        },
        __destroy: |__this| unsafe {
            let __p =
                derived_ptr!(__this, std___any_holder_int_, __base) as *mut std___any_holder_int_;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        clone: |__this| unsafe {
            std___any_holder_int_::clone(LvalueRef::bind(derived_ptr!(
                __this.as_ptr() as *const std___any_value,
                std___any_holder_int_,
                __base
            )
                as *const std___any_holder_int_))
        },
        tag: |__this| unsafe {
            std___any_holder_int_::tag(LvalueRef::bind(derived_ptr!(
                __this.as_ptr() as *const std___any_value,
                std___any_holder_int_,
                __base
            )
                as *const std___any_holder_int_))
        },
    };
    pub unsafe fn clone_virtual(
        this: LvalueRef<Const<std___any_holder_int_>>,
    ) -> *mut std___any_value {
        std___any_value::clone_virtual(LvalueRef::bind(base_ptr!(
            this.as_ptr() as *const std___any_holder_int_,
            __base
        ) as *const std___any_value))
    }
    pub unsafe fn tag_virtual(
        this: LvalueRef<Const<std___any_holder_int_>>,
    ) -> *const libc::c_char {
        std___any_value::tag_virtual(LvalueRef::bind(base_ptr!(
            this.as_ptr() as *const std___any_holder_int_,
            __base
        ) as *const std___any_value))
    }
}
impl std___any_holder_int_ {
    unsafe fn delete_virtual(__p: *mut std___any_holder_int_) {
        let __p = base_ptr!(__p, __base) as *mut std___any_value;
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl std___any_holder_int_ {
    unsafe fn destroy_virtual(this: LvalueRef<std___any_holder_int_>) {
        let __p = this.as_ptr() as *mut std___any_holder_int_;
        let __p = base_ptr!(__p, __base) as *mut std___any_value;
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl std___any_holder_int_ {
    pub unsafe fn clone(this: LvalueRef<Const<Self>>) -> *mut std___any_value {
        let this = this.as_ptr() as *const std___any_holder_int_;
        return base_ptr!(
            {
                let __p: *mut std___any_holder_int_ =
                    Box::leak(Box::new(<std___any_holder_int_>::zero_init()));
                std___any_holder_int_::constructor_1_2(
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
        let this = this.as_ptr() as *const std___any_holder_int_;
        return &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut value_0))
            as *const libc::c_char;
    }
    pub unsafe fn constructor_3(this: *mut Self, _a0: LvalueRef<Const<std___any_holder_int_>>) {
        let _a0 = _a0.as_ptr() as *const std___any_holder_int_;
        std___any_value::constructor_2(&raw mut (*this).__base, LvalueRef::bind(&(*_a0).__base));
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&std___any_holder_int_::__VTABLE_0));
        (&raw mut (*this).value).write((*_a0).value);
    }
    pub unsafe fn constructor_4(this: *mut Self, _a0: RvalueRef<std___any_holder_int_>) {
        let _a0 = _a0.as_ptr() as *mut std___any_holder_int_;
        std___any_value::constructor_2(
            &raw mut (*this).__base,
            LvalueRef::bind(&mut (*_a0).__base),
        );
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&std___any_holder_int_::__VTABLE_0));
        (&raw mut (*this).value).write((*_a0).value);
    }
}
impl std___any_holder_std_basic_string_char__ {
    pub unsafe fn constructor_1_1(
        this: *mut Self,
        mut _a0: std___any_construct,
        args: RvalueRef<Vec<libc::c_char>>,
    ) {
        let args = args.as_ptr() as *mut Vec<libc::c_char>;
        std___any_value::constructor_1(&raw mut (*this).__base);
        (&raw mut (*this).__base.__vptr).write(VPtr::new(
            &std___any_holder_std_basic_string_char__::__VTABLE_0,
        ));
        (&raw mut (*this).value).write(std::mem::replace(&mut (*args), vec![0]));
    }
}
impl std___any_holder_std_basic_string_char__ {
    pub unsafe fn constructor_1_2(
        this: *mut Self,
        mut _a0: std___any_construct,
        args: LvalueRef<Const<Vec<libc::c_char>>>,
    ) {
        let args = args.as_ptr() as *const Vec<libc::c_char>;
        std___any_value::constructor_1(&raw mut (*this).__base);
        (&raw mut (*this).__base.__vptr).write(VPtr::new(
            &std___any_holder_std_basic_string_char__::__VTABLE_0,
        ));
        (&raw mut (*this).value).write((*args).clone());
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[virtual_delete]
#[memberwise(copy_assign, move_assign)]
pub struct std___any_holder_std_basic_string_char__ {
    pub __base: std___any_value,
    pub value: Vec<libc::c_char>,
}
impl std___any_holder_std_basic_string_char__ {
    const __VTABLE_0: std___any_value_VTable = std___any_value_VTable {
        __type: TypeInfo::of::<std___any_holder_std_basic_string_char__>(
            c"St12__any_holderINSt7__cxx1112basic_stringIcSt11char_traitsIcESaIcEEEE",
        ),
        __cast: |__this, __type| unsafe {
            let __p = derived_ptr!(__this, std___any_holder_std_basic_string_char__, __base)
                as *mut std___any_holder_std_basic_string_char__;
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<std___any_holder_std_basic_string_char__>() {
                return __p.cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |__this| unsafe {
            let __p = derived_ptr!(__this, std___any_holder_std_basic_string_char__, __base)
                as *mut std___any_holder_std_basic_string_char__;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
            ::std::mem::drop(Box::from_raw(__p));
        },
        __destroy: |__this| unsafe {
            let __p = derived_ptr!(__this, std___any_holder_std_basic_string_char__, __base)
                as *mut std___any_holder_std_basic_string_char__;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        clone: |__this| unsafe {
            std___any_holder_std_basic_string_char__::clone(LvalueRef::bind(derived_ptr!(
                __this.as_ptr() as *const std___any_value,
                std___any_holder_std_basic_string_char__,
                __base
            )
                as *const std___any_holder_std_basic_string_char__))
        },
        tag: |__this| unsafe {
            std___any_holder_std_basic_string_char__::tag(LvalueRef::bind(derived_ptr!(
                __this.as_ptr() as *const std___any_value,
                std___any_holder_std_basic_string_char__,
                __base
            )
                as *const std___any_holder_std_basic_string_char__))
        },
    };
    pub unsafe fn clone_virtual(
        this: LvalueRef<Const<std___any_holder_std_basic_string_char__>>,
    ) -> *mut std___any_value {
        std___any_value::clone_virtual(LvalueRef::bind(base_ptr!(
            this.as_ptr() as *const std___any_holder_std_basic_string_char__,
            __base
        ) as *const std___any_value))
    }
    pub unsafe fn tag_virtual(
        this: LvalueRef<Const<std___any_holder_std_basic_string_char__>>,
    ) -> *const libc::c_char {
        std___any_value::tag_virtual(LvalueRef::bind(base_ptr!(
            this.as_ptr() as *const std___any_holder_std_basic_string_char__,
            __base
        ) as *const std___any_value))
    }
}
impl std___any_holder_std_basic_string_char__ {
    unsafe fn delete_virtual(__p: *mut std___any_holder_std_basic_string_char__) {
        let __p = base_ptr!(__p, __base) as *mut std___any_value;
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl std___any_holder_std_basic_string_char__ {
    unsafe fn destroy_virtual(this: LvalueRef<std___any_holder_std_basic_string_char__>) {
        let __p = this.as_ptr() as *mut std___any_holder_std_basic_string_char__;
        let __p = base_ptr!(__p, __base) as *mut std___any_value;
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl std___any_holder_std_basic_string_char__ {
    pub unsafe fn clone(this: LvalueRef<Const<Self>>) -> *mut std___any_value {
        let this = this.as_ptr() as *const std___any_holder_std_basic_string_char__;
        return base_ptr!(
            {
                let __p: *mut std___any_holder_std_basic_string_char__ = Box::leak(Box::new(
                    <std___any_holder_std_basic_string_char__>::zero_init(),
                ));
                std___any_holder_std_basic_string_char__::constructor_1_2(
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
        let this = this.as_ptr() as *const std___any_holder_std_basic_string_char__;
        return &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut value_1))
            as *const libc::c_char;
    }
    pub unsafe fn constructor_3(
        this: *mut Self,
        _a0: LvalueRef<Const<std___any_holder_std_basic_string_char__>>,
    ) {
        let _a0 = _a0.as_ptr() as *const std___any_holder_std_basic_string_char__;
        std___any_value::constructor_2(&raw mut (*this).__base, LvalueRef::bind(&(*_a0).__base));
        (&raw mut (*this).__base.__vptr).write(VPtr::new(
            &std___any_holder_std_basic_string_char__::__VTABLE_0,
        ));
        (&raw mut (*this).value).write(((*_a0).value).clone());
    }
    pub unsafe fn constructor_4(
        this: *mut Self,
        _a0: RvalueRef<std___any_holder_std_basic_string_char__>,
    ) {
        let _a0 = _a0.as_ptr() as *mut std___any_holder_std_basic_string_char__;
        std___any_value::constructor_2(
            &raw mut (*this).__base,
            LvalueRef::bind(&mut (*_a0).__base),
        );
        (&raw mut (*this).__base.__vptr).write(VPtr::new(
            &std___any_holder_std_basic_string_char__::__VTABLE_0,
        ));
        (&raw mut (*this).value).write(std::mem::replace(&mut (*_a0).value, vec![0]));
    }
}
impl std___any_holder_long_ {
    pub unsafe fn constructor_1_1(
        this: *mut Self,
        mut _a0: std___any_construct,
        args: LvalueRef<Const<i64>>,
    ) {
        let args = args.as_ptr() as *const i64;
        std___any_value::constructor_1(&raw mut (*this).__base);
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&std___any_holder_long_::__VTABLE_0));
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
pub struct std___any_holder_long_ {
    pub __base: std___any_value,
    pub value: i64,
}
impl std___any_holder_long_ {
    const __VTABLE_0: std___any_value_VTable = std___any_value_VTable {
        __type: TypeInfo::of::<std___any_holder_long_>(c"St12__any_holderIlE"),
        __cast: |__this, __type| unsafe {
            let __p =
                derived_ptr!(__this, std___any_holder_long_, __base) as *mut std___any_holder_long_;
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<std___any_holder_long_>() {
                return __p.cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |__this| unsafe {
            let __p =
                derived_ptr!(__this, std___any_holder_long_, __base) as *mut std___any_holder_long_;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
            ::std::mem::drop(Box::from_raw(__p));
        },
        __destroy: |__this| unsafe {
            let __p =
                derived_ptr!(__this, std___any_holder_long_, __base) as *mut std___any_holder_long_;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        clone: |__this| unsafe {
            std___any_holder_long_::clone(LvalueRef::bind(derived_ptr!(
                __this.as_ptr() as *const std___any_value,
                std___any_holder_long_,
                __base
            )
                as *const std___any_holder_long_))
        },
        tag: |__this| unsafe {
            std___any_holder_long_::tag(LvalueRef::bind(derived_ptr!(
                __this.as_ptr() as *const std___any_value,
                std___any_holder_long_,
                __base
            )
                as *const std___any_holder_long_))
        },
    };
    pub unsafe fn clone_virtual(
        this: LvalueRef<Const<std___any_holder_long_>>,
    ) -> *mut std___any_value {
        std___any_value::clone_virtual(LvalueRef::bind(base_ptr!(
            this.as_ptr() as *const std___any_holder_long_,
            __base
        ) as *const std___any_value))
    }
    pub unsafe fn tag_virtual(
        this: LvalueRef<Const<std___any_holder_long_>>,
    ) -> *const libc::c_char {
        std___any_value::tag_virtual(LvalueRef::bind(base_ptr!(
            this.as_ptr() as *const std___any_holder_long_,
            __base
        ) as *const std___any_value))
    }
}
impl std___any_holder_long_ {
    unsafe fn delete_virtual(__p: *mut std___any_holder_long_) {
        let __p = base_ptr!(__p, __base) as *mut std___any_value;
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl std___any_holder_long_ {
    unsafe fn destroy_virtual(this: LvalueRef<std___any_holder_long_>) {
        let __p = this.as_ptr() as *mut std___any_holder_long_;
        let __p = base_ptr!(__p, __base) as *mut std___any_value;
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl std___any_holder_long_ {
    pub unsafe fn clone(this: LvalueRef<Const<Self>>) -> *mut std___any_value {
        let this = this.as_ptr() as *const std___any_holder_long_;
        return base_ptr!(
            {
                let __p: *mut std___any_holder_long_ =
                    Box::leak(Box::new(<std___any_holder_long_>::zero_init()));
                std___any_holder_long_::constructor_1_1(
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
        let this = this.as_ptr() as *const std___any_holder_long_;
        return &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut value_2))
            as *const libc::c_char;
    }
    pub unsafe fn constructor_3(this: *mut Self, _a0: LvalueRef<Const<std___any_holder_long_>>) {
        let _a0 = _a0.as_ptr() as *const std___any_holder_long_;
        std___any_value::constructor_2(&raw mut (*this).__base, LvalueRef::bind(&(*_a0).__base));
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&std___any_holder_long_::__VTABLE_0));
        (&raw mut (*this).value).write((*_a0).value);
    }
    pub unsafe fn constructor_4(this: *mut Self, _a0: RvalueRef<std___any_holder_long_>) {
        let _a0 = _a0.as_ptr() as *mut std___any_holder_long_;
        std___any_value::constructor_2(
            &raw mut (*this).__base,
            LvalueRef::bind(&mut (*_a0).__base),
        );
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&std___any_holder_long_::__VTABLE_0));
        (&raw mut (*this).value).write((*_a0).value);
    }
}
impl std_any {
    pub unsafe fn constructor_4_1(this: *mut Self, value: RvalueRef<i32>) {
        let value = value.as_ptr() as *mut i32;
        (&raw mut (*this).value_).write(base_ptr!(
            {
                let __p: *mut std___any_holder_int_ =
                    Box::leak(Box::new(<std___any_holder_int_>::zero_init()));
                std___any_holder_int_::constructor_1_1(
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
    pub unsafe fn constructor_4_2(this: *mut Self, value: RvalueRef<Vec<libc::c_char>>) {
        let value = value.as_ptr() as *mut Vec<libc::c_char>;
        (&raw mut (*this).value_).write(base_ptr!(
            {
                let __p: *mut std___any_holder_std_basic_string_char__ = Box::leak(Box::new(
                    <std___any_holder_std_basic_string_char__>::zero_init(),
                ));
                std___any_holder_std_basic_string_char__::constructor_1_1(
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
    pub unsafe fn __get_16_int(this: LvalueRef<Const<Self>>) -> *mut i32 {
        let this = this.as_ptr() as *const std_any;
        {
            if (!(((*this).value_).is_null()))
                && ((std___any_value::tag_virtual(LvalueRef::bind(
                    &raw const (*((*this).value_).cast_const()),
                ))) == (&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut value_0))
                    as *const libc::c_char))
            {
                return &mut (*(derived_ptr!((*this).value_, std___any_holder_int_, __base)
                    as *mut std___any_holder_int_))
                    .value;
            }
        }
        return std::ptr::null_mut();
    }
    pub unsafe fn __get_16_class_std_basic_string_char_(
        this: LvalueRef<Const<Self>>,
    ) -> *mut Vec<libc::c_char> {
        let this = this.as_ptr() as *const std_any;
        {
            if (!(((*this).value_).is_null()))
                && ((std___any_value::tag_virtual(LvalueRef::bind(
                    &raw const (*((*this).value_).cast_const()),
                ))) == (&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut value_1))
                    as *const libc::c_char))
            {
                return &mut (*(derived_ptr!(
                    (*this).value_,
                    std___any_holder_std_basic_string_char__,
                    __base
                )
                    as *mut std___any_holder_std_basic_string_char__))
                    .value;
            }
        }
        return std::ptr::null_mut();
    }
    pub unsafe fn __get_16_long(this: LvalueRef<Const<Self>>) -> *mut i64 {
        let this = this.as_ptr() as *const std_any;
        {
            if (!(((*this).value_).is_null()))
                && ((std___any_value::tag_virtual(LvalueRef::bind(
                    &raw const (*((*this).value_).cast_const()),
                ))) == (&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut value_2))
                    as *const libc::c_char))
            {
                return &mut (*(derived_ptr!((*this).value_, std___any_holder_long_, __base)
                    as *mut std___any_holder_long_))
                    .value;
            }
        }
        return std::ptr::null_mut();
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
pub unsafe fn any_cast_4(mut any: *mut std_any) -> *mut i32 {
    return if (any).is_null() {
        std::ptr::null_mut()
    } else {
        std_any::__get_16_int(LvalueRef::bind(&raw const (*(any).cast_const())))
    };
}
pub unsafe fn any_cast_5(mut any: *mut std_any) -> *mut i64 {
    return if (any).is_null() {
        std::ptr::null_mut()
    } else {
        std_any::__get_16_long(LvalueRef::bind(&raw const (*(any).cast_const())))
    };
}
pub unsafe fn any_cast_6(mut any: *mut std_any) -> *mut Vec<libc::c_char> {
    return if (any).is_null() {
        std::ptr::null_mut()
    } else {
        std_any::__get_16_class_std_basic_string_char_(LvalueRef::bind(
            &raw const (*(any).cast_const()),
        ))
    };
}
pub unsafe fn any_cast_7(any: LvalueRef<std_any>) -> LvalueRef<Vec<libc::c_char>> {
    let any = any.as_ptr() as *mut std_any;
    let mut value: *mut Vec<libc::c_char> = any_cast_6(any);
    if (value).is_null() {
        std::process::abort();
    }
    return LvalueRef::bind(&mut (*value));
}
impl std_function_int__int__ {
    pub unsafe fn constructor_5_1(this: *mut Self, f: RvalueRef<FnPtr<fn(i32) -> i32>>) {
        let f = f.as_ptr() as *mut FnPtr<fn(i32) -> i32>;
        (&raw mut (*this).callable_).write(
            std_function_int__int__::make_17_class__lambda_at_no_exceptions_no_rtti_cpp_23_31_(
                RvalueRef::bind(f),
            ),
        );
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord)]
pub struct std_function_int__int__ {
    callable_: *mut std___cpp2rust_callable_base_int__int_,
}
impl std_function_int__int__ {
    pub unsafe fn operator_call(this: LvalueRef<Const<Self>>, mut args: i32) -> i32 {
        let this = this.as_ptr() as *const std_function_int__int__;
        if ((*this).callable_).is_null() {
            std::process::abort();
        }
        return std___cpp2rust_callable_base_int__int_::call_virtual(
            LvalueRef::bind(&raw mut (*(*this).callable_)),
            args,
        );
    }
    unsafe fn make_17_class__lambda_at_no_exceptions_no_rtti_cpp_23_31_(
        f: RvalueRef<FnPtr<fn(i32) -> i32>>,
    ) -> *mut std___cpp2rust_callable_base_int__int_ {
        let f = f.as_ptr() as *mut FnPtr<fn(i32) -> i32>;
        {}
        return base_ptr!(
            {
                let __p: *mut std___cpp2rust_callable__lambda_at_no_exceptions_no_rtti_cpp_23_31___int__int_  = Box::leak(Box::new(<std___cpp2rust_callable__lambda_at_no_exceptions_no_rtti_cpp_23_31___int__int_ >::zero_init()));
                std___cpp2rust_callable__lambda_at_no_exceptions_no_rtti_cpp_23_31___int__int_::constructor_2(__p, RvalueRef::bind(f )) ;
                __p
            },
            __base
        ) as *mut std___cpp2rust_callable_base_int__int_;
    }
}
impl Destructible for std_function_int__int__ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std_function_int__int__;
        {
            let __p = (*this).callable_;
            if !__p.is_null() {
                let __p = __p as *mut std___cpp2rust_callable_base_int__int_;
                let __f = (*__p).__vptr.get().__delete;
                __f(__p);
            }
        };
    }
}
#[repr(C)]
#[derive(TypeTraits, CppRecord, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
pub struct std___cpp2rust_callable_base_int__int_ {
    pub __vptr: VPtr<std___cpp2rust_callable_base_int__int__VTable>,
}
pub struct std___cpp2rust_callable_base_int__int__VTable {
    pub __type: TypeInfo,
    pub __cast:
        unsafe fn(*mut std___cpp2rust_callable_base_int__int_, ::std::any::TypeId) -> *mut (),
    pub __delete: unsafe fn(*mut std___cpp2rust_callable_base_int__int_),
    pub __destroy: unsafe fn(*mut std___cpp2rust_callable_base_int__int_),
    pub call: unsafe fn(LvalueRef<std___cpp2rust_callable_base_int__int_>, i32) -> i32,
    pub clone: unsafe fn(
        LvalueRef<Const<std___cpp2rust_callable_base_int__int_>>,
    ) -> *mut std___cpp2rust_callable_base_int__int_,
    pub type_: unsafe fn(
        LvalueRef<Const<std___cpp2rust_callable_base_int__int_>>,
    ) -> LvalueRef<Const<std_type_info>>,
}
impl std___cpp2rust_callable_base_int__int_ {
    const __VTABLE_0: std___cpp2rust_callable_base_int__int__VTable =
        std___cpp2rust_callable_base_int__int__VTable {
            __type: TypeInfo::of::<std___cpp2rust_callable_base_int__int_>(
                c"St24__cpp2rust_callable_baseIiJiEE",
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
            call: |__this, __a0| pure_virtual_call(),
            clone: |__this| pure_virtual_call(),
            type_: |__this| pure_virtual_call(),
        };
    pub unsafe fn call_virtual(
        this: LvalueRef<std___cpp2rust_callable_base_int__int_>,
        __a0: i32,
    ) -> i32 {
        let __f = (*(this.as_ptr() as *mut std___cpp2rust_callable_base_int__int_))
            .__vptr
            .get()
            .call;
        __f(this, __a0)
    }
    pub unsafe fn clone_virtual(
        this: LvalueRef<Const<std___cpp2rust_callable_base_int__int_>>,
    ) -> *mut std___cpp2rust_callable_base_int__int_ {
        let __f = (*(this.as_ptr() as *const std___cpp2rust_callable_base_int__int_))
            .__vptr
            .get()
            .clone;
        __f(this)
    }
    pub unsafe fn type__virtual(
        this: LvalueRef<Const<std___cpp2rust_callable_base_int__int_>>,
    ) -> LvalueRef<Const<std_type_info>> {
        let __f = (*(this.as_ptr() as *const std___cpp2rust_callable_base_int__int_))
            .__vptr
            .get()
            .type_;
        __f(this)
    }
}
impl std___cpp2rust_callable_base_int__int_ {
    unsafe fn delete_virtual(__p: *mut std___cpp2rust_callable_base_int__int_) {
        let __p = __p as *mut std___cpp2rust_callable_base_int__int_;
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl std___cpp2rust_callable_base_int__int_ {
    unsafe fn destroy_virtual(this: LvalueRef<std___cpp2rust_callable_base_int__int_>) {
        let __p = this.as_ptr() as *mut std___cpp2rust_callable_base_int__int_;
        let __p = __p as *mut std___cpp2rust_callable_base_int__int_;
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl std___cpp2rust_callable_base_int__int_ {
    pub unsafe fn constructor_2(
        this: *mut Self,
        _a0: LvalueRef<Const<std___cpp2rust_callable_base_int__int_>>,
    ) {
        let _a0 = _a0.as_ptr() as *const std___cpp2rust_callable_base_int__int_;
        (&raw mut (*this).__vptr).write(VPtr::new(
            &std___cpp2rust_callable_base_int__int_::__VTABLE_0,
        ));
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).__vptr).write(VPtr::new(
            &std___cpp2rust_callable_base_int__int_::__VTABLE_0,
        ));
    }
}
impl Destructible for std___cpp2rust_callable_base_int__int_ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std___cpp2rust_callable_base_int__int_;
        (&raw mut (*this).__vptr).write(VPtr::new(
            &std___cpp2rust_callable_base_int__int_::__VTABLE_0,
        ));
    }
    unsafe fn delete_object(this: *mut Self) {
        Self::delete_virtual(this)
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible)]
#[virtual_delete]
pub struct std___cpp2rust_callable__lambda_at_no_exceptions_no_rtti_cpp_23_31___int__int_ {
    pub __base: std___cpp2rust_callable_base_int__int_,
    f_: FnPtr<fn(i32) -> i32>,
}
impl std___cpp2rust_callable__lambda_at_no_exceptions_no_rtti_cpp_23_31___int__int_ {
    const __VTABLE_0: std___cpp2rust_callable_base_int__int__VTable =
        std___cpp2rust_callable_base_int__int__VTable {
            __type: TypeInfo::of::<
                std___cpp2rust_callable__lambda_at_no_exceptions_no_rtti_cpp_23_31___int__int_,
            >(c"St19__cpp2rust_callableIZ4mainE3$_0iJiEE"),
            __cast: |__this, __type| unsafe {
                let __p =  derived_ptr!(__this, std___cpp2rust_callable__lambda_at_no_exceptions_no_rtti_cpp_23_31___int__int_, __base) as *mut std___cpp2rust_callable__lambda_at_no_exceptions_no_rtti_cpp_23_31___int__int_  ;
                if __type == ::std::any::TypeId::of::<()>() {
                    return __p.cast();
                }
                if __type == ::std::any::TypeId::of::<std___cpp2rust_callable__lambda_at_no_exceptions_no_rtti_cpp_23_31___int__int_>() { return __p.cast(); }
                ::core::ptr::null_mut()
            },
            __delete: |__this| unsafe {
                let __p =  derived_ptr!(__this, std___cpp2rust_callable__lambda_at_no_exceptions_no_rtti_cpp_23_31___int__int_, __base) as *mut std___cpp2rust_callable__lambda_at_no_exceptions_no_rtti_cpp_23_31___int__int_  ;
                Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
                ::std::mem::drop(Box::from_raw(__p));
            },
            __destroy: |__this| unsafe {
                let __p =  derived_ptr!(__this, std___cpp2rust_callable__lambda_at_no_exceptions_no_rtti_cpp_23_31___int__int_, __base) as *mut std___cpp2rust_callable__lambda_at_no_exceptions_no_rtti_cpp_23_31___int__int_  ;
                Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
            },
            call: |__this, __a0| unsafe {
                std___cpp2rust_callable__lambda_at_no_exceptions_no_rtti_cpp_23_31___int__int_::call(LvalueRef::bind( derived_ptr!( __this.as_ptr() as *mut std___cpp2rust_callable_base_int__int_  , std___cpp2rust_callable__lambda_at_no_exceptions_no_rtti_cpp_23_31___int__int_, __base) as *mut std___cpp2rust_callable__lambda_at_no_exceptions_no_rtti_cpp_23_31___int__int_  ), __a0,)
            },
            clone: |__this| unsafe {
                std___cpp2rust_callable__lambda_at_no_exceptions_no_rtti_cpp_23_31___int__int_::clone(LvalueRef::bind( derived_ptr!( __this.as_ptr() as *const std___cpp2rust_callable_base_int__int_  , std___cpp2rust_callable__lambda_at_no_exceptions_no_rtti_cpp_23_31___int__int_, __base) as *const std___cpp2rust_callable__lambda_at_no_exceptions_no_rtti_cpp_23_31___int__int_  ), )
            },
            type_: |__this| unsafe {
                std___cpp2rust_callable__lambda_at_no_exceptions_no_rtti_cpp_23_31___int__int_::type_(LvalueRef::bind( derived_ptr!( __this.as_ptr() as *const std___cpp2rust_callable_base_int__int_  , std___cpp2rust_callable__lambda_at_no_exceptions_no_rtti_cpp_23_31___int__int_, __base) as *const std___cpp2rust_callable__lambda_at_no_exceptions_no_rtti_cpp_23_31___int__int_  ), )
            },
        };
    pub unsafe fn call_virtual(
        this: LvalueRef<
            std___cpp2rust_callable__lambda_at_no_exceptions_no_rtti_cpp_23_31___int__int_,
        >,
        __a0: i32,
    ) -> i32 {
        std___cpp2rust_callable_base_int__int_::call_virtual(LvalueRef::bind( base_ptr!( this.as_ptr() as *mut std___cpp2rust_callable__lambda_at_no_exceptions_no_rtti_cpp_23_31___int__int_  , __base) as *mut std___cpp2rust_callable_base_int__int_  ), __a0,)
    }
    pub unsafe fn clone_virtual(
        this: LvalueRef<
            Const<std___cpp2rust_callable__lambda_at_no_exceptions_no_rtti_cpp_23_31___int__int_>,
        >,
    ) -> *mut std___cpp2rust_callable_base_int__int_ {
        std___cpp2rust_callable_base_int__int_::clone_virtual(LvalueRef::bind( base_ptr!( this.as_ptr() as *const std___cpp2rust_callable__lambda_at_no_exceptions_no_rtti_cpp_23_31___int__int_  , __base) as *const std___cpp2rust_callable_base_int__int_  ), )
    }
    pub unsafe fn type__virtual(
        this: LvalueRef<
            Const<std___cpp2rust_callable__lambda_at_no_exceptions_no_rtti_cpp_23_31___int__int_>,
        >,
    ) -> LvalueRef<Const<std_type_info>> {
        std___cpp2rust_callable_base_int__int_::type__virtual(LvalueRef::bind( base_ptr!( this.as_ptr() as *const std___cpp2rust_callable__lambda_at_no_exceptions_no_rtti_cpp_23_31___int__int_  , __base) as *const std___cpp2rust_callable_base_int__int_  ), )
    }
}
impl std___cpp2rust_callable__lambda_at_no_exceptions_no_rtti_cpp_23_31___int__int_ {
    unsafe fn delete_virtual(
        __p: *mut std___cpp2rust_callable__lambda_at_no_exceptions_no_rtti_cpp_23_31___int__int_,
    ) {
        let __p = base_ptr!(__p, __base) as *mut std___cpp2rust_callable_base_int__int_;
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl std___cpp2rust_callable__lambda_at_no_exceptions_no_rtti_cpp_23_31___int__int_ {
    unsafe fn destroy_virtual(
        this: LvalueRef<
            std___cpp2rust_callable__lambda_at_no_exceptions_no_rtti_cpp_23_31___int__int_,
        >,
    ) {
        let __p = this.as_ptr()
            as *mut std___cpp2rust_callable__lambda_at_no_exceptions_no_rtti_cpp_23_31___int__int_;
        let __p = base_ptr!(__p, __base) as *mut std___cpp2rust_callable_base_int__int_;
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl std___cpp2rust_callable__lambda_at_no_exceptions_no_rtti_cpp_23_31___int__int_ {
    pub unsafe fn constructor_1(this: *mut Self, f: LvalueRef<Const<FnPtr<fn(i32) -> i32>>>) {
        let f = f.as_ptr() as *const FnPtr<fn(i32) -> i32>;
        std___cpp2rust_callable_base_int__int_::constructor_1(&raw mut (*this).__base);
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&std___cpp2rust_callable__lambda_at_no_exceptions_no_rtti_cpp_23_31___int__int_::__VTABLE_0));
        (&raw mut (*this).f_).write((*f).copy_from());
    }
    pub unsafe fn constructor_2(this: *mut Self, f: RvalueRef<FnPtr<fn(i32) -> i32>>) {
        let f = f.as_ptr() as *mut FnPtr<fn(i32) -> i32>;
        std___cpp2rust_callable_base_int__int_::constructor_1(&raw mut (*this).__base);
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&std___cpp2rust_callable__lambda_at_no_exceptions_no_rtti_cpp_23_31___int__int_::__VTABLE_0));
        (&raw mut (*this).f_).write((*f).move_from());
    }
    pub unsafe fn call(this: LvalueRef<Self>, mut args: i32) -> i32 {
        let this = this.as_ptr()
            as *mut std___cpp2rust_callable__lambda_at_no_exceptions_no_rtti_cpp_23_31___int__int_;
        {
            return (*this).f_.call(args);
        }
        panic!("ub: non-void function does not return a value")
    }
    pub unsafe fn clone(
        this: LvalueRef<Const<Self>>,
    ) -> *mut std___cpp2rust_callable_base_int__int_ {
        let this =  this.as_ptr() as *const std___cpp2rust_callable__lambda_at_no_exceptions_no_rtti_cpp_23_31___int__int_  ;
        return base_ptr!(
            {
                let __p: *mut std___cpp2rust_callable__lambda_at_no_exceptions_no_rtti_cpp_23_31___int__int_  = Box::leak(Box::new(<std___cpp2rust_callable__lambda_at_no_exceptions_no_rtti_cpp_23_31___int__int_ >::zero_init()));
                std___cpp2rust_callable__lambda_at_no_exceptions_no_rtti_cpp_23_31___int__int_::constructor_1(__p, LvalueRef::bind(& ( * this ) . f_ )) ;
                __p
            },
            __base
        ) as *mut std___cpp2rust_callable_base_int__int_;
    }
    pub unsafe fn type_(this: LvalueRef<Const<Self>>) -> LvalueRef<Const<std_type_info>> {
        let this =  this.as_ptr() as *const std___cpp2rust_callable__lambda_at_no_exceptions_no_rtti_cpp_23_31___int__int_  ;
        return LvalueRef::bind(
            (type_info_of_8(c"Z4mainE3$_0".as_ptr())).as_ptr() as *const std_type_info
        );
    }
    pub unsafe fn constructor_4(
        this: *mut Self,
        _a0: LvalueRef<
            Const<std___cpp2rust_callable__lambda_at_no_exceptions_no_rtti_cpp_23_31___int__int_>,
        >,
    ) {
        let _a0 =  _a0.as_ptr() as *const std___cpp2rust_callable__lambda_at_no_exceptions_no_rtti_cpp_23_31___int__int_  ;
        std___cpp2rust_callable_base_int__int_::constructor_2(
            &raw mut (*this).__base,
            LvalueRef::bind(&(*_a0).__base),
        );
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&std___cpp2rust_callable__lambda_at_no_exceptions_no_rtti_cpp_23_31___int__int_::__VTABLE_0));
        (&raw mut (*this).f_).write((*_a0).f_.copy_from());
    }
    pub unsafe fn constructor_5(
        this: *mut Self,
        _a0: RvalueRef<
            std___cpp2rust_callable__lambda_at_no_exceptions_no_rtti_cpp_23_31___int__int_,
        >,
    ) {
        let _a0 = _a0.as_ptr()
            as *mut std___cpp2rust_callable__lambda_at_no_exceptions_no_rtti_cpp_23_31___int__int_;
        std___cpp2rust_callable_base_int__int_::constructor_2(
            &raw mut (*this).__base,
            LvalueRef::bind(&mut (*_a0).__base),
        );
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&std___cpp2rust_callable__lambda_at_no_exceptions_no_rtti_cpp_23_31___int__int_::__VTABLE_0));
        (&raw mut (*this).f_).write((*_a0).f_.move_from());
    }
}
impl std_shared_ptr_B_ {
    pub unsafe fn constructor_12_1(this: *mut Self, other: RvalueRef<std_shared_ptr_D_>) {
        let other = other.as_ptr() as *mut std_shared_ptr_D_;
        (&raw mut (*this).pointer_).write(base_ptr!((*other).pointer_, __base) as *mut B);
        (&raw mut (*this).block_).write((*other).block_);
        (*other).pointer_ = std::ptr::null_mut();
        (*other).block_ = std::ptr::null_mut();
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord)]
pub struct std_shared_ptr_B_ {
    pointer_: *mut B,
    block_: *mut std___control_block,
}
impl std_shared_ptr_B_ {
    pub unsafe fn get(this: LvalueRef<Const<Self>>) -> *mut B {
        let this = this.as_ptr() as *const std_shared_ptr_B_;
        return (*this).pointer_;
    }
    pub unsafe fn operator_arrow(this: LvalueRef<Const<Self>>) -> *mut B {
        let this = this.as_ptr() as *const std_shared_ptr_B_;
        return (*this).pointer_;
    }
}
impl Destructible for std_shared_ptr_B_ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std_shared_ptr_B_;
        std___control_block::release((*this).block_);
    }
}
impl std_shared_ptr_D_ {
    pub unsafe fn constructor_3_1(this: *mut Self, mut p: *mut D) {
        (&raw mut (*this).pointer_).write(p);
        (&raw mut (*this).block_).write(std_shared_ptr_D_::__new_block_39_struct_D(p, FalseType));
        std_shared_ptr_D_::__share_this_43_struct_D(LvalueRef::bind(this), p);
    }
}
impl std_shared_ptr_D_ {
    pub unsafe fn constructor_8_2(
        this: *mut Self,
        other: LvalueRef<Const<std_shared_ptr_B_>>,
        mut p: *mut D,
    ) {
        let other = other.as_ptr() as *const std_shared_ptr_B_;
        (&raw mut (*this).pointer_).write(p);
        (&raw mut (*this).block_).write((*other).block_);
        std___control_block::acquire((*this).block_);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord)]
pub struct std_shared_ptr_D_ {
    pointer_: *mut D,
    block_: *mut std___control_block,
}
impl std_shared_ptr_D_ {
    pub unsafe fn operator_arrow(this: LvalueRef<Const<Self>>) -> *mut D {
        let this = this.as_ptr() as *const std_shared_ptr_D_;
        return (*this).pointer_;
    }
    unsafe fn __new_block_39_struct_D(
        mut p: *mut D,
        mut _a1: FalseType,
    ) -> *mut std___control_block {
        const _: () = assert!(true, "!is_void<U>::value");;
        const _: () = assert!((::std::mem::size_of::<D>()) > (0_usize), "sizeof(U) > 0");;
        match ::libcc2rs::catch::<*mut std___control_block>(&["..."], || unsafe {
            return ::libcc2rs::Flow::Return(base_ptr!(
                {
                    let __p: *mut std___pointer_block_D_ =
                        Box::leak(Box::new(<std___pointer_block_D_>::zero_init()));
                    std___pointer_block_D_::constructor_1(__p, p);
                    __p
                },
                __base
            ) as *mut std___control_block);
            ::libcc2rs::Flow::Next
        }) {
            Ok(::libcc2rs::Flow::Next) => {}
            Ok(::libcc2rs::Flow::Return(__value)) => {
                return __value;
            }
            Err(__caught) => {
                {
                    let __p = p;
                    if !__p.is_null() {
                        let __p = base_ptr!(__p, __base) as *mut B;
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
    unsafe fn __share_42_struct_D_struct_std_integral_constant__Bool__false_(
        this: LvalueRef<Self>,
        mut _a0: *mut D,
        mut _a1: FalseType,
        mut _a2: i64,
    ) {
        let this = this.as_ptr() as *mut std_shared_ptr_D_;
    }
    unsafe fn __share_this_43_struct_D(this: LvalueRef<Self>, mut p: *mut D) {
        let this = this.as_ptr() as *mut std_shared_ptr_D_;
        std_shared_ptr_D_::__share_42_struct_D_struct_std_integral_constant__Bool__false_(
            LvalueRef::bind(this),
            p,
            FalseType,
            0_i64,
        );
    }
}
impl Destructible for std_shared_ptr_D_ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std_shared_ptr_D_;
        std___control_block::release((*this).block_);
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
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[virtual_delete]
#[memberwise(copy_assign, move_assign)]
pub struct std___pointer_block_D_ {
    pub __base: std___control_block,
    pointer_: *mut D,
}
impl std___pointer_block_D_ {
    const __VTABLE_0: std___control_block_VTable = std___control_block_VTable {
        __type: TypeInfo::of::<std___pointer_block_D_>(c"St15__pointer_blockI1DE"),
        __cast: |__this, __type| unsafe {
            let __p =
                derived_ptr!(__this, std___pointer_block_D_, __base) as *mut std___pointer_block_D_;
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<std___pointer_block_D_>() {
                return __p.cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |__this| unsafe {
            let __p =
                derived_ptr!(__this, std___pointer_block_D_, __base) as *mut std___pointer_block_D_;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
            ::std::mem::drop(Box::from_raw(__p));
        },
        __destroy: |__this| unsafe {
            let __p =
                derived_ptr!(__this, std___pointer_block_D_, __base) as *mut std___pointer_block_D_;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        dispose: |__this| unsafe {
            std___pointer_block_D_::dispose(LvalueRef::bind(derived_ptr!(
                __this.as_ptr() as *mut std___control_block,
                std___pointer_block_D_,
                __base
            )
                as *mut std___pointer_block_D_))
        },
        deleter: |__this, __a0| unsafe {
            std___control_block::deleter(
                LvalueRef::bind(__this.as_ptr() as *mut std___control_block),
                __a0,
            )
        },
    };
    pub unsafe fn dispose_virtual(this: LvalueRef<std___pointer_block_D_>) {
        std___control_block::dispose_virtual(LvalueRef::bind(base_ptr!(
            this.as_ptr() as *mut std___pointer_block_D_,
            __base
        ) as *mut std___control_block))
    }
}
impl std___pointer_block_D_ {
    unsafe fn delete_virtual(__p: *mut std___pointer_block_D_) {
        let __p = base_ptr!(__p, __base) as *mut std___control_block;
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl std___pointer_block_D_ {
    unsafe fn destroy_virtual(this: LvalueRef<std___pointer_block_D_>) {
        let __p = this.as_ptr() as *mut std___pointer_block_D_;
        let __p = base_ptr!(__p, __base) as *mut std___control_block;
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl std___pointer_block_D_ {
    pub unsafe fn constructor_1(this: *mut Self, mut p: *mut D) {
        std___control_block::constructor_1(&raw mut (*this).__base);
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&std___pointer_block_D_::__VTABLE_0));
        (&raw mut (*this).pointer_).write(p);
    }
    pub unsafe fn dispose(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std___pointer_block_D_;
        {
            let __p = (*this).pointer_;
            if !__p.is_null() {
                let __p = base_ptr!(__p, __base) as *mut B;
                let __f = (*__p).__vptr.get().__delete;
                __f(__p);
            }
        };
    }
    pub unsafe fn constructor_3(this: *mut Self, _a0: LvalueRef<Const<std___pointer_block_D_>>) {
        let _a0 = _a0.as_ptr() as *const std___pointer_block_D_;
        std___control_block::constructor_3(
            &raw mut (*this).__base,
            LvalueRef::bind(&(*_a0).__base),
        );
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&std___pointer_block_D_::__VTABLE_0));
        (&raw mut (*this).pointer_).write((*_a0).pointer_);
    }
    pub unsafe fn constructor_4(this: *mut Self, _a0: RvalueRef<std___pointer_block_D_>) {
        let _a0 = _a0.as_ptr() as *mut std___pointer_block_D_;
        std___control_block::constructor_3(
            &raw mut (*this).__base,
            LvalueRef::bind(&mut (*_a0).__base),
        );
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&std___pointer_block_D_::__VTABLE_0));
        (&raw mut (*this).pointer_).write((*_a0).pointer_);
    }
}
impl std_shared_ptr_B_ {}
impl std_shared_ptr_D_ {}
impl std_shared_ptr_D_ {}
pub unsafe fn make_shared_9(__return: *mut std_shared_ptr_D_) {
    let mut p: *mut D = {
        let __p: *mut D = Box::leak(Box::new(<D>::zero_init()));
        D::constructor_1(__p);
        __p
    };
    std_shared_ptr_D_::constructor_3_1(__return, p);
    return;
}
pub unsafe fn static_pointer_cast_10(
    __return: *mut std_shared_ptr_D_,
    p: LvalueRef<Const<std_shared_ptr_B_>>,
) {
    let p = p.as_ptr() as *const std_shared_ptr_B_;
    std_shared_ptr_D_::constructor_8_2(
        __return,
        LvalueRef::bind(p),
        derived_ptr!(
            std_shared_ptr_B_::get(LvalueRef::bind(&raw const (*p)),),
            D,
            __base
        ) as *mut D,
    );
    return;
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
pub struct B {
    pub __vptr: VPtr<B_VTable>,
}
pub struct B_VTable {
    pub __type: TypeInfo,
    pub __cast: unsafe fn(*mut B, ::std::any::TypeId) -> *mut (),
    pub __delete: unsafe fn(*mut B),
    pub __destroy: unsafe fn(*mut B),
    pub f: unsafe fn(LvalueRef<Const<B>>) -> i32,
}
impl B {
    const __VTABLE_0: B_VTable = B_VTable {
        __type: TypeInfo::of::<B>(c"1B"),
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
        f: |__this| unsafe { B::f(LvalueRef::bind(__this.as_ptr() as *const B)) },
    };
    pub unsafe fn f_virtual(this: LvalueRef<Const<B>>) -> i32 {
        let __f = (*(this.as_ptr() as *const B)).__vptr.get().f;
        __f(this)
    }
}
impl B {
    unsafe fn delete_virtual(__p: *mut B) {
        let __p = __p as *mut B;
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl B {
    unsafe fn destroy_virtual(this: LvalueRef<B>) {
        let __p = this.as_ptr() as *mut B;
        let __p = __p as *mut B;
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl B {
    pub unsafe fn f(this: LvalueRef<Const<Self>>) -> i32 {
        let this = this.as_ptr() as *const B;
        return 1;
    }
    pub unsafe fn constructor_2(this: *mut Self, _a0: LvalueRef<Const<B>>) {
        let _a0 = _a0.as_ptr() as *const B;
        (&raw mut (*this).__vptr).write(VPtr::new(&B::__VTABLE_0));
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).__vptr).write(VPtr::new(&B::__VTABLE_0));
    }
}
impl Destructible for B {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut B;
        (&raw mut (*this).__vptr).write(VPtr::new(&B::__VTABLE_0));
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
pub struct D {
    pub __base: B,
}
impl D {
    const __VTABLE_0: B_VTable = B_VTable {
        __type: TypeInfo::of::<D>(c"1D"),
        __cast: |__this, __type| unsafe {
            let __p = derived_ptr!(__this, D, __base) as *mut D;
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<D>() {
                return __p.cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |__this| unsafe {
            let __p = derived_ptr!(__this, D, __base) as *mut D;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
            ::std::mem::drop(Box::from_raw(__p));
        },
        __destroy: |__this| unsafe {
            let __p = derived_ptr!(__this, D, __base) as *mut D;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        f: |__this| unsafe {
            D::f(LvalueRef::bind(
                derived_ptr!(__this.as_ptr() as *const B, D, __base) as *const D,
            ))
        },
    };
    pub unsafe fn f_virtual(this: LvalueRef<Const<D>>) -> i32 {
        B::f_virtual(LvalueRef::bind(
            base_ptr!(this.as_ptr() as *const D, __base) as *const B,
        ))
    }
}
impl D {
    unsafe fn delete_virtual(__p: *mut D) {
        let __p = base_ptr!(__p, __base) as *mut B;
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl D {
    unsafe fn destroy_virtual(this: LvalueRef<D>) {
        let __p = this.as_ptr() as *mut D;
        let __p = base_ptr!(__p, __base) as *mut B;
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl D {
    pub unsafe fn f(this: LvalueRef<Const<Self>>) -> i32 {
        let this = this.as_ptr() as *const D;
        return 2;
    }
    pub unsafe fn constructor_2(this: *mut Self, _a0: LvalueRef<Const<D>>) {
        let _a0 = _a0.as_ptr() as *const D;
        B::constructor_2(&raw mut (*this).__base, LvalueRef::bind(&(*_a0).__base));
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&D::__VTABLE_0));
    }
    pub unsafe fn constructor_3(this: *mut Self, _a0: RvalueRef<D>) {
        let _a0 = _a0.as_ptr() as *mut D;
        B::constructor_2(&raw mut (*this).__base, LvalueRef::bind(&mut (*_a0).__base));
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&D::__VTABLE_0));
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        B::constructor_1(&raw mut (*this).__base);
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&D::__VTABLE_0));
    }
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    object!(a, std_any, |a| {
        temporary!(__tmp_0: i32 = ZeroInitialization::zero_init());
        std_any::constructor_4_1(a, RvalueRef::bind(temporary!(__tmp_0 = 5)))
    });
    object!(b, std_any, |b| {
        temporary!(__tmp_1: Vec<libc::c_char> = ZeroInitialization::zero_init());
        std_any::constructor_4_2(
            b,
            RvalueRef::bind(temporary!(
                __tmp_1 = std::slice::from_raw_parts(
                    c"text".as_ptr(),
                    (0..)
                        .take_while(|&i| *(c"text".as_ptr()).add(i) != 0)
                        .count()
                        + 1
                )
                .to_vec()
            )),
        )
    });
    {
        match (match ({
            let mut __tmp_4 = { *any_cast_4(&mut a as *mut std_any) };
            {
                (*libcc2rs::cout_unsafe()).put(__tmp_4);
                &raw mut (*libcc2rs::cout_unsafe())
            }
        } as *mut Stream,)
        {
            (__tmp_3,) => {
                (*__tmp_3).put_str(&string_bytes(
                    &(*((any_cast_7(LvalueRef::bind(&mut b))).as_ptr() as *mut Vec<libc::c_char>)),
                ));
                &raw mut (*__tmp_3)
            }
        } as *mut Stream,)
        {
            (__tmp_2,) => {
                (*__tmp_2).put((any_cast_5(&mut a as *mut std_any)).is_null());
            }
        };
        {
            (*libcc2rs::cout_unsafe()).put('\n' as libc::c_char);
        }
    };
    object!(f, std_function_int__int__, |f| {
        temporary!(__tmp_5: FnPtr<fn(i32 ,) -> i32 > = ZeroInitialization::zero_init());
        std_function_int__int__::constructor_5_1(
            f,
            RvalueRef::bind(temporary!(
                __tmp_5 = FnPtr::<fn(i32) -> i32>::new(|mut i: i32| -> i32 {
                    unsafe {
                        return (i) + (1);
                    }
                })
            )),
        )
    });
    {
        {
            let mut __tmp_6 =
                { std_function_int__int__::operator_call(LvalueRef::bind(&raw const f), 1) };
            (*libcc2rs::cout_unsafe()).put(__tmp_6);
        };
        {
            (*libcc2rs::cout_unsafe()).put('\n' as libc::c_char);
        }
    };
    object!(p, std_shared_ptr_B_, |p| {
        temporary!(__tmp_7: std_shared_ptr_D_ = ZeroInitialization::zero_init());
        std_shared_ptr_B_::constructor_12_1(
            p,
            RvalueRef::bind(temporary!(__tmp_7, make_shared_9(&raw mut __tmp_7,))),
        )
    });
    {
        temporary!(__tmp_10: std_shared_ptr_D_ = ZeroInitialization::zero_init());
        {
            match ({
                let mut __tmp_9 = {
                    B::f_virtual(LvalueRef::bind(
                        &raw const (*(std_shared_ptr_B_::operator_arrow(LvalueRef::bind(
                            &raw const p,
                        )))
                        .cast_const()),
                    ))
                };
                {
                    (*libcc2rs::cout_unsafe()).put(__tmp_9);
                    &raw mut (*libcc2rs::cout_unsafe())
                }
            } as *mut Stream,)
            {
                (__tmp_8,) => {
                    (*__tmp_8).put(D::f_virtual(LvalueRef::bind(
                        &raw const (*(std_shared_ptr_D_::operator_arrow(LvalueRef::bind(
                            &(*(temporary!(
                                __tmp_10,
                                static_pointer_cast_10(&raw mut __tmp_10, LvalueRef::bind(&p),)
                            ))),
                        )))
                        .cast_const()),
                    )));
                }
            };
            {
                (*libcc2rs::cout_unsafe()).put('\n' as libc::c_char);
            }
        }
    };
    object!(v, CxxVector<i32>, |v| Constructor::construct(
        v,
        (3_usize, (&mut (4)).bind_lvalue_const())
    ));
    {
        {
            let mut __tmp_11 = { *(v).at(2_usize) };
            (*libcc2rs::cout_unsafe()).put(__tmp_11);
        };
        {
            (*libcc2rs::cout_unsafe()).put('\n' as libc::c_char);
        }
    };
    0
}
pub unsafe fn allocator_allocate_11(
    self_: LvalueRef<CxxAllocator<i32>>,
    mut n: usize,
    mut _a2: *const ::libc::c_void,
) -> *mut i32 {
    let self_ = self_.as_ptr() as *mut CxxAllocator<i32>;
    return <CxxAllocator<i32> as Cpp17Allocator>::allocate((self_).bind_lvalue(), n);
}
pub unsafe fn allocator_max_size_12(_a0: LvalueRef<Const<CxxAllocator<i32>>>) -> usize {
    let _a0 = _a0.as_ptr() as *const CxxAllocator<i32>;
    return (((-1_i32 as usize) as usize).wrapping_div(2_usize) as u64)
        .wrapping_div(::std::mem::size_of::<i32>() as u64) as usize;
}
pub unsafe fn allocator_construct_13(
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
pub unsafe fn allocator_construct_14(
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
pub unsafe fn allocator_destroy_15(_a0: LvalueRef<CxxAllocator<i32>>, mut object: *mut i32) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<i32>;
}
pub unsafe fn type_info_of_8(mut name: *const libc::c_char) -> LvalueRef<Const<std_type_info>> {
    if (name).is_null() {
        std::process::abort();
    }
    {
        let mut node: *mut Node_16 = *std::cell::LazyCell::force_mut(&mut *&raw mut first_17);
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
    (*std::cell::LazyCell::force_mut(&mut *&raw mut first_17)) = {
        let __p: *mut Node_16 = Box::leak(Box::new(<Node_16>::zero_init()));
        {
            std_type_info::constructor_1(&raw mut (*__p).info, name);
            (&raw mut (*__p).next).write(*std::cell::LazyCell::force_mut(&mut *&raw mut first_17));
        };
        __p
    };
    return LvalueRef::bind(&(*(*std::cell::LazyCell::force_mut(&mut *&raw mut first_17))).info);
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct Node_16 {
    pub info: std_type_info,
    pub next: *mut Node_16,
}
static mut first_17: std::cell::LazyCell<*mut Node_16> =
    std::cell::LazyCell::new(|| unsafe { std::ptr::null_mut() });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_is_array_D_ {
    __empty: EmptyObject,
}
impl CopyAssignable for std_function_int__int__ {
    unsafe fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        unreachable!("std_function_int__int__::copy_assign is never defined")
    }
}
impl MoveAssignable for std_function_int__int__ {
    unsafe fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!("std_function_int__int__::move_assign is never defined")
    }
}
impl CopyAssignable for std_shared_ptr_B_ {
    unsafe fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        unreachable!("std_shared_ptr_B_::copy_assign is never defined")
    }
}
impl MoveAssignable for std_shared_ptr_B_ {
    unsafe fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!("std_shared_ptr_B_::move_assign is never defined")
    }
}
impl CopyAssignable for std_shared_ptr_D_ {
    unsafe fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        unreachable!("std_shared_ptr_D_::copy_assign is never defined")
    }
}
impl MoveAssignable for std_shared_ptr_D_ {
    unsafe fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!("std_shared_ptr_D_::move_assign is never defined")
    }
}
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const value_0);
    std::cell::LazyCell::force(&*&raw const value_1);
    std::cell::LazyCell::force(&*&raw const value_2);
}
