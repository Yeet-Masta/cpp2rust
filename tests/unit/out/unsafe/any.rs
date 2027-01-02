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
pub struct std_in_place_type_t_Point_ {
    __empty: EmptyObject,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_in_place_type_t_int_ {
    __empty: EmptyObject,
}
pub static mut in_place_type_0: std::cell::LazyCell<std_in_place_type_t_Point_> =
    std::cell::LazyCell::new(|| unsafe { <std_in_place_type_t_Point_>::default() });
pub static mut in_place_type_1: std::cell::LazyCell<std_in_place_type_t_int_> =
    std::cell::LazyCell::new(|| unsafe { <std_in_place_type_t_int_>::default() });
pub static mut in_place_index_2: std::cell::LazyCell<std_in_place_index_t_0_> =
    std::cell::LazyCell::new(|| unsafe { <std_in_place_index_t_0_>::default() });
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
pub struct std___any_tag_Point_ {
    __empty: EmptyObject,
}
pub static mut value_4: std::cell::LazyCell<libc::c_char> =
    std::cell::LazyCell::new(|| unsafe { 0 as libc::c_char });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___any_tag_int_ {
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
impl std___any_holder_Point_ {
    pub unsafe fn constructor_1_1(
        this: *mut Self,
        mut _a0: std___any_construct,
        args_1: RvalueRef<i32>,
        args_2: RvalueRef<i32>,
    ) {
        let args_1 = args_1.as_ptr() as *mut i32;
        let args_2 = args_2.as_ptr() as *mut i32;
        std___any_value::constructor_1(&raw mut (*this).__base);
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&std___any_holder_Point_::__VTABLE_0));
        Point::constructor_1(&raw mut (*this).value, *args_1, *args_2);
    }
}
impl std___any_holder_Point_ {
    pub unsafe fn constructor_1_2(
        this: *mut Self,
        mut _a0: std___any_construct,
        args: LvalueRef<Const<Point>>,
    ) {
        let args = args.as_ptr() as *const Point;
        std___any_value::constructor_1(&raw mut (*this).__base);
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&std___any_holder_Point_::__VTABLE_0));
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
pub struct std___any_holder_Point_ {
    pub __base: std___any_value,
    pub value: Point,
}
impl std___any_holder_Point_ {
    const __VTABLE_0: std___any_value_VTable = std___any_value_VTable {
        __type: TypeInfo::of::<std___any_holder_Point_>(c"St12__any_holderI5PointE"),
        __cast: |__this, __type| unsafe {
            let __p = derived_ptr!(__this, std___any_holder_Point_, __base)
                as *mut std___any_holder_Point_;
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<std___any_holder_Point_>() {
                return __p.cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |__this| unsafe {
            let __p = derived_ptr!(__this, std___any_holder_Point_, __base)
                as *mut std___any_holder_Point_;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
            ::std::mem::drop(Box::from_raw(__p));
        },
        __destroy: |__this| unsafe {
            let __p = derived_ptr!(__this, std___any_holder_Point_, __base)
                as *mut std___any_holder_Point_;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        clone: |__this| unsafe {
            std___any_holder_Point_::clone(LvalueRef::bind(derived_ptr!(
                __this.as_ptr() as *const std___any_value,
                std___any_holder_Point_,
                __base
            )
                as *const std___any_holder_Point_))
        },
        tag: |__this| unsafe {
            std___any_holder_Point_::tag(LvalueRef::bind(derived_ptr!(
                __this.as_ptr() as *const std___any_value,
                std___any_holder_Point_,
                __base
            )
                as *const std___any_holder_Point_))
        },
        type_: |__this| unsafe {
            std___any_holder_Point_::type_(LvalueRef::bind(derived_ptr!(
                __this.as_ptr() as *const std___any_value,
                std___any_holder_Point_,
                __base
            )
                as *const std___any_holder_Point_))
        },
    };
    pub unsafe fn clone_virtual(
        this: LvalueRef<Const<std___any_holder_Point_>>,
    ) -> *mut std___any_value {
        std___any_value::clone_virtual(LvalueRef::bind(base_ptr!(
            this.as_ptr() as *const std___any_holder_Point_,
            __base
        ) as *const std___any_value))
    }
    pub unsafe fn tag_virtual(
        this: LvalueRef<Const<std___any_holder_Point_>>,
    ) -> *const libc::c_char {
        std___any_value::tag_virtual(LvalueRef::bind(base_ptr!(
            this.as_ptr() as *const std___any_holder_Point_,
            __base
        ) as *const std___any_value))
    }
    pub unsafe fn type__virtual(
        this: LvalueRef<Const<std___any_holder_Point_>>,
    ) -> LvalueRef<Const<std_type_info>> {
        std___any_value::type__virtual(LvalueRef::bind(base_ptr!(
            this.as_ptr() as *const std___any_holder_Point_,
            __base
        ) as *const std___any_value))
    }
}
impl std___any_holder_Point_ {
    unsafe fn delete_virtual(__p: *mut std___any_holder_Point_) {
        let __p = base_ptr!(__p, __base) as *mut std___any_value;
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl std___any_holder_Point_ {
    unsafe fn destroy_virtual(this: LvalueRef<std___any_holder_Point_>) {
        let __p = this.as_ptr() as *mut std___any_holder_Point_;
        let __p = base_ptr!(__p, __base) as *mut std___any_value;
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl std___any_holder_Point_ {
    pub unsafe fn clone(this: LvalueRef<Const<Self>>) -> *mut std___any_value {
        let this = this.as_ptr() as *const std___any_holder_Point_;
        return base_ptr!(
            {
                let __p: *mut std___any_holder_Point_ =
                    Box::leak(Box::new(<std___any_holder_Point_>::zero_init()));
                std___any_holder_Point_::constructor_1_2(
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
        let this = this.as_ptr() as *const std___any_holder_Point_;
        return &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut value_3))
            as *const libc::c_char;
    }
    pub unsafe fn type_(this: LvalueRef<Const<Self>>) -> LvalueRef<Const<std_type_info>> {
        let this = this.as_ptr() as *const std___any_holder_Point_;
        return LvalueRef::bind(
            (type_info_of_5(c"5Point".as_ptr())).as_ptr() as *const std_type_info
        );
    }
    pub unsafe fn constructor_3(this: *mut Self, _a0: LvalueRef<Const<std___any_holder_Point_>>) {
        let _a0 = _a0.as_ptr() as *const std___any_holder_Point_;
        std___any_value::constructor_2(&raw mut (*this).__base, LvalueRef::bind(&(*_a0).__base));
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&std___any_holder_Point_::__VTABLE_0));
        (&raw mut (*this).value).write((*_a0).value);
    }
    pub unsafe fn constructor_4(this: *mut Self, _a0: RvalueRef<std___any_holder_Point_>) {
        let _a0 = _a0.as_ptr() as *mut std___any_holder_Point_;
        std___any_value::constructor_2(
            &raw mut (*this).__base,
            LvalueRef::bind(&mut (*_a0).__base),
        );
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&std___any_holder_Point_::__VTABLE_0));
        (&raw mut (*this).value).write((*_a0).value);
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
        type_: |__this| unsafe {
            std___any_holder_int_::type_(LvalueRef::bind(derived_ptr!(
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
    pub unsafe fn type__virtual(
        this: LvalueRef<Const<std___any_holder_int_>>,
    ) -> LvalueRef<Const<std_type_info>> {
        std___any_value::type__virtual(LvalueRef::bind(base_ptr!(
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
        return &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut value_4))
            as *const libc::c_char;
    }
    pub unsafe fn type_(this: LvalueRef<Const<Self>>) -> LvalueRef<Const<std_type_info>> {
        let this = this.as_ptr() as *const std___any_holder_int_;
        return LvalueRef::bind((type_info_of_5(c"i".as_ptr())).as_ptr() as *const std_type_info);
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
impl std_any {
    pub unsafe fn constructor_5_1(
        this: *mut Self,
        mut _a0: std_in_place_type_t_Point_,
        args_1: RvalueRef<i32>,
        args_2: RvalueRef<i32>,
    ) {
        let args_1 = args_1.as_ptr() as *mut i32;
        let args_2 = args_2.as_ptr() as *mut i32;
        (&raw mut (*this).value_).write(base_ptr!(
            {
                let __p: *mut std___any_holder_Point_ =
                    Box::leak(Box::new(<std___any_holder_Point_>::zero_init()));
                std___any_holder_Point_::constructor_1_1(
                    __p,
                    <std___any_construct>::default(),
                    RvalueRef::bind(args_1),
                    RvalueRef::bind(args_2),
                );
                __p
            },
            __base
        ) as *mut std___any_value);
    }
}
impl std_any {
    pub unsafe fn constructor_5_2(
        this: *mut Self,
        mut _a0: std_in_place_type_t_int_,
        args: RvalueRef<i32>,
    ) {
        let args = args.as_ptr() as *mut i32;
        (&raw mut (*this).value_).write(base_ptr!(
            {
                let __p: *mut std___any_holder_int_ =
                    Box::leak(Box::new(<std___any_holder_int_>::zero_init()));
                std___any_holder_int_::constructor_1_1(
                    __p,
                    <std___any_construct>::default(),
                    RvalueRef::bind(args),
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
        let this = this.as_ptr() as *const std_any;
        return LvalueRef::bind(if ((*this).value_).is_null() {
            (type_info_of_5(c"v".as_ptr())).as_ptr() as *const std_type_info
        } else {
            (std___any_value::type__virtual(LvalueRef::bind(
                &raw const (*((*this).value_).cast_const()),
            )))
            .as_ptr() as *const std_type_info
        });
    }
    pub unsafe fn emplace_11_struct_Point_int_int_void(
        this: LvalueRef<Self>,
        args_0: RvalueRef<i32>,
        args_1: RvalueRef<i32>,
    ) -> LvalueRef<Point> {
        let this = this.as_ptr() as *mut std_any;
        let args_0 = args_0.as_ptr() as *mut i32;
        let args_1 = args_1.as_ptr() as *mut i32;
        std_any::reset(LvalueRef::bind(this));
        let mut holder: *mut std___any_holder_Point_ = {
            let __p: *mut std___any_holder_Point_ =
                Box::leak(Box::new(<std___any_holder_Point_>::zero_init()));
            std___any_holder_Point_::constructor_1_1(
                __p,
                <std___any_construct>::default(),
                RvalueRef::bind(args_0),
                RvalueRef::bind(args_1),
            );
            __p
        };
        (*this).value_ = base_ptr!(holder, __base) as *mut std___any_value;
        return LvalueRef::bind(&mut (*holder).value);
    }
    pub unsafe fn __get_17_struct_Point(this: LvalueRef<Const<Self>>) -> *mut Point {
        let this = this.as_ptr() as *const std_any;
        {
            if (!(((*this).value_).is_null()))
                && ((std___any_value::tag_virtual(LvalueRef::bind(
                    &raw const (*((*this).value_).cast_const()),
                ))) == (&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut value_3))
                    as *const libc::c_char))
            {
                return &mut (*(derived_ptr!((*this).value_, std___any_holder_Point_, __base)
                    as *mut std___any_holder_Point_))
                    .value;
            }
        }
        return std::ptr::null_mut();
    }
    pub unsafe fn __get_17_int(this: LvalueRef<Const<Self>>) -> *mut i32 {
        let this = this.as_ptr() as *const std_any;
        {
            if (!(((*this).value_).is_null()))
                && ((std___any_value::tag_virtual(LvalueRef::bind(
                    &raw const (*((*this).value_).cast_const()),
                ))) == (&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut value_4))
                    as *const libc::c_char))
            {
                return &mut (*(derived_ptr!((*this).value_, std___any_holder_int_, __base)
                    as *mut std___any_holder_int_))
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
pub unsafe fn make_any_6(__return: *mut std_any, args_0: RvalueRef<i32>, args_1: RvalueRef<i32>) {
    let args_0 = args_0.as_ptr() as *mut i32;
    let args_1 = args_1.as_ptr() as *mut i32;
    std_any::constructor_5_1(
        __return,
        *std::cell::LazyCell::force_mut(&mut *&raw mut in_place_type_0),
        RvalueRef::bind(args_0),
        RvalueRef::bind(args_1),
    );
    return;
}
pub unsafe fn make_any_7(__return: *mut std_any, args: RvalueRef<i32>) {
    let args = args.as_ptr() as *mut i32;
    std_any::constructor_5_2(
        __return,
        *std::cell::LazyCell::force_mut(&mut *&raw mut in_place_type_1),
        RvalueRef::bind(args),
    );
    return;
}
pub unsafe fn any_cast_8(mut any: *mut std_any) -> *mut Point {
    return if (any).is_null() {
        std::ptr::null_mut()
    } else {
        std_any::__get_17_struct_Point(LvalueRef::bind(&raw const (*(any).cast_const())))
    };
}
pub unsafe fn any_cast_9(mut any: *mut std_any) -> *mut i32 {
    return if (any).is_null() {
        std::ptr::null_mut()
    } else {
        std_any::__get_17_int(LvalueRef::bind(&raw const (*(any).cast_const())))
    };
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct Point {
    pub x: i32,
    pub y: i32,
}
impl Point {
    pub unsafe fn constructor_1(this: *mut Self, mut x: i32, mut y: i32) {
        (&raw mut (*this).x).write(x);
        (&raw mut (*this).y).write(y);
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
        temporary!(__tmp_1: i32 = ZeroInitialization::zero_init());
        {
            temporary!(__tmp_0 = 3);
            temporary!(__tmp_1 = 4);
            make_any_6(
                a,
                RvalueRef::bind(&mut __tmp_0),
                RvalueRef::bind(&mut __tmp_1),
            )
        }
    });
    assert!(std_any::has_value(LvalueRef::bind(&raw const a),));
    let mut p: *mut Point = any_cast_8(&mut a as *mut std_any);
    assert!(!((p).is_null()));
    assert!(((*p).x) == (3));
    assert!(((*p).y) == (4));
    assert!((any_cast_9(&mut a as *mut std_any,)).is_null());
    let q: *mut Point = {
        temporary!(__tmp_2: i32 = ZeroInitialization::zero_init());
        temporary!(__tmp_3: i32 = ZeroInitialization::zero_init());
        ({
            temporary!(__tmp_2 = 5);
            temporary!(__tmp_3 = 6);
            std_any::emplace_11_struct_Point_int_int_void(
                LvalueRef::bind(&raw mut a),
                RvalueRef::bind(&mut __tmp_2),
                RvalueRef::bind(&mut __tmp_3),
            )
        })
        .as_ptr() as *mut Point
    };
    assert!(((*q).x) == (5));
    assert!(((*any_cast_8(&mut a as *mut std_any,)).y) == (6));
    object!(b, std_any, |b| {
        temporary!(__tmp_4: i32 = ZeroInitialization::zero_init());
        {
            temporary!(__tmp_4 = 7);
            make_any_7(b, RvalueRef::bind(&mut __tmp_4))
        }
    });
    assert!((*any_cast_9(&mut b as *mut std_any,)) == (7));
    std_any::reset(LvalueRef::bind(&raw mut b));
    assert!(!(std_any::has_value(LvalueRef::bind(&raw const b),)));
    assert!((any_cast_9(&mut b as *mut std_any,)).is_null());
    let mut n: *mut std_any = std::ptr::null_mut();
    assert!((any_cast_9(n,)).is_null());
    return 0;
}
pub static mut disable_sized_range_10: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { false });
pub unsafe fn type_info_of_5(mut name: *const libc::c_char) -> LvalueRef<Const<std_type_info>> {
    if (name).is_null() {
        std::process::abort();
    }
    {
        let mut node: *mut Node_11 = *std::cell::LazyCell::force_mut(&mut *&raw mut first_12);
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
    (*std::cell::LazyCell::force_mut(&mut *&raw mut first_12)) = {
        let __p: *mut Node_11 = Box::leak(Box::new(<Node_11>::zero_init()));
        {
            std_type_info::constructor_1(&raw mut (*__p).info, name);
            (&raw mut (*__p).next).write(*std::cell::LazyCell::force_mut(&mut *&raw mut first_12));
        };
        __p
    };
    return LvalueRef::bind(&(*(*std::cell::LazyCell::force_mut(&mut *&raw mut first_12))).info);
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct Node_11 {
    pub info: std_type_info,
    pub next: *mut Node_11,
}
static mut first_12: std::cell::LazyCell<*mut Node_11> =
    std::cell::LazyCell::new(|| unsafe { std::ptr::null_mut() });
#[derive(Clone, Copy, Default, VaArg, CppRecord, Destructible, TriviallyDestructible)]
pub struct std_in_place_index_t_0_;
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const in_place_type_0);
    std::cell::LazyCell::force(&*&raw const in_place_type_1);
    std::cell::LazyCell::force(&*&raw const in_place_index_2);
    std::cell::LazyCell::force(&*&raw const value_3);
    std::cell::LazyCell::force(&*&raw const value_4);
    std::cell::LazyCell::force(&*&raw const disable_sized_range_10);
}
