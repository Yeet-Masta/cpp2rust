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
pub struct std_in_place_type_t_std_tuple_int__int__ {
    __empty: EmptyObject,
}
pub static mut in_place_type_0: std::cell::LazyCell<std_in_place_type_t_std_tuple_int__int__> =
    std::cell::LazyCell::new(|| unsafe { <std_in_place_type_t_std_tuple_int__int__>::default() });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___any_construct {
    __empty: EmptyObject,
}
pub static mut value_1: std::cell::LazyCell<libc::c_char> =
    std::cell::LazyCell::new(|| unsafe { 0 as libc::c_char });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___any_tag_combined_ {
    __empty: EmptyObject,
}
pub static mut value_2: std::cell::LazyCell<libc::c_char> =
    std::cell::LazyCell::new(|| unsafe { 0 as libc::c_char });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___any_tag_std_tuple_int__int__ {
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
impl std___any_holder_combined_ {
    pub unsafe fn constructor_1_1(
        this: *mut Self,
        mut _a0: std___any_construct,
        args_1: LvalueRef<CxxInitializerList<i32>>,
        args_2: RvalueRef<i32>,
        args_3: RvalueRef<i32>,
    ) {
        let args_1 = args_1.as_ptr() as *mut CxxInitializerList<i32>;
        let args_2 = args_2.as_ptr() as *mut i32;
        let args_3 = args_3.as_ptr() as *mut i32;
        std___any_value::constructor_1(&raw mut (*this).__base);
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&std___any_holder_combined_::__VTABLE_0));
        {
            temporary!(__tmp_0: CxxInitializerList<i32> = ZeroInitialization::zero_init());
            combined::constructor_1_1(
                &raw mut (*this).value,
                ParameterObject::bind(temporary!(__tmp_0 = (*args_1).clone())),
                RvalueRef::bind(args_2),
                RvalueRef::bind(args_3),
            )
        };
    }
}
impl std___any_holder_combined_ {
    pub unsafe fn constructor_1_2(
        this: *mut Self,
        mut _a0: std___any_construct,
        args: LvalueRef<Const<combined>>,
    ) {
        let args = args.as_ptr() as *const combined;
        std___any_value::constructor_1(&raw mut (*this).__base);
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&std___any_holder_combined_::__VTABLE_0));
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
pub struct std___any_holder_combined_ {
    pub __base: std___any_value,
    pub value: combined,
}
impl std___any_holder_combined_ {
    const __VTABLE_0: std___any_value_VTable = std___any_value_VTable {
        __type: TypeInfo::of::<std___any_holder_combined_>(c"St12__any_holderI8combinedE"),
        __cast: |__this, __type| unsafe {
            let __p = derived_ptr!(__this, std___any_holder_combined_, __base)
                as *mut std___any_holder_combined_;
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<std___any_holder_combined_>() {
                return __p.cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |__this| unsafe {
            let __p = derived_ptr!(__this, std___any_holder_combined_, __base)
                as *mut std___any_holder_combined_;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
            ::std::mem::drop(Box::from_raw(__p));
        },
        __destroy: |__this| unsafe {
            let __p = derived_ptr!(__this, std___any_holder_combined_, __base)
                as *mut std___any_holder_combined_;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        clone: |__this| unsafe {
            std___any_holder_combined_::clone(LvalueRef::bind(derived_ptr!(
                __this.as_ptr() as *const std___any_value,
                std___any_holder_combined_,
                __base
            )
                as *const std___any_holder_combined_))
        },
        tag: |__this| unsafe {
            std___any_holder_combined_::tag(LvalueRef::bind(derived_ptr!(
                __this.as_ptr() as *const std___any_value,
                std___any_holder_combined_,
                __base
            )
                as *const std___any_holder_combined_))
        },
        type_: |__this| unsafe {
            std___any_holder_combined_::type_(LvalueRef::bind(derived_ptr!(
                __this.as_ptr() as *const std___any_value,
                std___any_holder_combined_,
                __base
            )
                as *const std___any_holder_combined_))
        },
    };
    pub unsafe fn clone_virtual(
        this: LvalueRef<Const<std___any_holder_combined_>>,
    ) -> *mut std___any_value {
        std___any_value::clone_virtual(LvalueRef::bind(base_ptr!(
            this.as_ptr() as *const std___any_holder_combined_,
            __base
        ) as *const std___any_value))
    }
    pub unsafe fn tag_virtual(
        this: LvalueRef<Const<std___any_holder_combined_>>,
    ) -> *const libc::c_char {
        std___any_value::tag_virtual(LvalueRef::bind(base_ptr!(
            this.as_ptr() as *const std___any_holder_combined_,
            __base
        ) as *const std___any_value))
    }
    pub unsafe fn type__virtual(
        this: LvalueRef<Const<std___any_holder_combined_>>,
    ) -> LvalueRef<Const<std_type_info>> {
        std___any_value::type__virtual(LvalueRef::bind(base_ptr!(
            this.as_ptr() as *const std___any_holder_combined_,
            __base
        ) as *const std___any_value))
    }
}
impl std___any_holder_combined_ {
    unsafe fn delete_virtual(__p: *mut std___any_holder_combined_) {
        let __p = base_ptr!(__p, __base) as *mut std___any_value;
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl std___any_holder_combined_ {
    unsafe fn destroy_virtual(this: LvalueRef<std___any_holder_combined_>) {
        let __p = this.as_ptr() as *mut std___any_holder_combined_;
        let __p = base_ptr!(__p, __base) as *mut std___any_value;
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl std___any_holder_combined_ {
    pub unsafe fn clone(this: LvalueRef<Const<Self>>) -> *mut std___any_value {
        let this = this.as_ptr() as *const std___any_holder_combined_;
        return base_ptr!(
            {
                let __p: *mut std___any_holder_combined_ =
                    Box::leak(Box::new(<std___any_holder_combined_>::zero_init()));
                std___any_holder_combined_::constructor_1_2(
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
        let this = this.as_ptr() as *const std___any_holder_combined_;
        return &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut value_1))
            as *const libc::c_char;
    }
    pub unsafe fn type_(this: LvalueRef<Const<Self>>) -> LvalueRef<Const<std_type_info>> {
        let this = this.as_ptr() as *const std___any_holder_combined_;
        return LvalueRef::bind(
            (type_info_of_3(c"8combined".as_ptr())).as_ptr() as *const std_type_info
        );
    }
    pub unsafe fn constructor_3(
        this: *mut Self,
        _a0: LvalueRef<Const<std___any_holder_combined_>>,
    ) {
        let _a0 = _a0.as_ptr() as *const std___any_holder_combined_;
        std___any_value::constructor_2(&raw mut (*this).__base, LvalueRef::bind(&(*_a0).__base));
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&std___any_holder_combined_::__VTABLE_0));
        (&raw mut (*this).value).write((*_a0).value.clone());
    }
    pub unsafe fn constructor_4(this: *mut Self, _a0: RvalueRef<std___any_holder_combined_>) {
        let _a0 = _a0.as_ptr() as *mut std___any_holder_combined_;
        std___any_value::constructor_2(
            &raw mut (*this).__base,
            LvalueRef::bind(&mut (*_a0).__base),
        );
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&std___any_holder_combined_::__VTABLE_0));
        combined::constructor_4(&raw mut (*this).value, RvalueRef::bind(&mut (*_a0).value));
    }
}
impl std___any_holder_std_tuple_int__int__ {
    pub unsafe fn constructor_1_1(
        this: *mut Self,
        mut _a0: std___any_construct,
        args_1: RvalueRef<i32>,
        args_2: RvalueRef<i32>,
    ) {
        let args_1 = args_1.as_ptr() as *mut i32;
        let args_2 = args_2.as_ptr() as *mut i32;
        std___any_value::constructor_1(&raw mut (*this).__base);
        (&raw mut (*this).__base.__vptr).write(VPtr::new(
            &std___any_holder_std_tuple_int__int__::__VTABLE_0,
        ));
        std_tuple_int__int_::constructor_3_1(
            &raw mut (*this).value,
            RvalueRef::bind(args_1),
            RvalueRef::bind(args_2),
        );
    }
}
impl std___any_holder_std_tuple_int__int__ {
    pub unsafe fn constructor_1_2(
        this: *mut Self,
        mut _a0: std___any_construct,
        args: LvalueRef<Const<std_tuple_int__int_>>,
    ) {
        let args = args.as_ptr() as *const std_tuple_int__int_;
        std___any_value::constructor_1(&raw mut (*this).__base);
        (&raw mut (*this).__base.__vptr).write(VPtr::new(
            &std___any_holder_std_tuple_int__int__::__VTABLE_0,
        ));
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
pub struct std___any_holder_std_tuple_int__int__ {
    pub __base: std___any_value,
    pub value: std_tuple_int__int_,
}
impl std___any_holder_std_tuple_int__int__ {
    const __VTABLE_0: std___any_value_VTable = std___any_value_VTable {
        __type: TypeInfo::of::<std___any_holder_std_tuple_int__int__>(
            c"St12__any_holderISt5tupleIJiiEEE",
        ),
        __cast: |__this, __type| unsafe {
            let __p = derived_ptr!(__this, std___any_holder_std_tuple_int__int__, __base)
                as *mut std___any_holder_std_tuple_int__int__;
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<std___any_holder_std_tuple_int__int__>() {
                return __p.cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |__this| unsafe {
            let __p = derived_ptr!(__this, std___any_holder_std_tuple_int__int__, __base)
                as *mut std___any_holder_std_tuple_int__int__;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
            ::std::mem::drop(Box::from_raw(__p));
        },
        __destroy: |__this| unsafe {
            let __p = derived_ptr!(__this, std___any_holder_std_tuple_int__int__, __base)
                as *mut std___any_holder_std_tuple_int__int__;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        clone: |__this| unsafe {
            std___any_holder_std_tuple_int__int__::clone(LvalueRef::bind(derived_ptr!(
                __this.as_ptr() as *const std___any_value,
                std___any_holder_std_tuple_int__int__,
                __base
            )
                as *const std___any_holder_std_tuple_int__int__))
        },
        tag: |__this| unsafe {
            std___any_holder_std_tuple_int__int__::tag(LvalueRef::bind(derived_ptr!(
                __this.as_ptr() as *const std___any_value,
                std___any_holder_std_tuple_int__int__,
                __base
            )
                as *const std___any_holder_std_tuple_int__int__))
        },
        type_: |__this| unsafe {
            std___any_holder_std_tuple_int__int__::type_(LvalueRef::bind(derived_ptr!(
                __this.as_ptr() as *const std___any_value,
                std___any_holder_std_tuple_int__int__,
                __base
            )
                as *const std___any_holder_std_tuple_int__int__))
        },
    };
    pub unsafe fn clone_virtual(
        this: LvalueRef<Const<std___any_holder_std_tuple_int__int__>>,
    ) -> *mut std___any_value {
        std___any_value::clone_virtual(LvalueRef::bind(base_ptr!(
            this.as_ptr() as *const std___any_holder_std_tuple_int__int__,
            __base
        ) as *const std___any_value))
    }
    pub unsafe fn tag_virtual(
        this: LvalueRef<Const<std___any_holder_std_tuple_int__int__>>,
    ) -> *const libc::c_char {
        std___any_value::tag_virtual(LvalueRef::bind(base_ptr!(
            this.as_ptr() as *const std___any_holder_std_tuple_int__int__,
            __base
        ) as *const std___any_value))
    }
    pub unsafe fn type__virtual(
        this: LvalueRef<Const<std___any_holder_std_tuple_int__int__>>,
    ) -> LvalueRef<Const<std_type_info>> {
        std___any_value::type__virtual(LvalueRef::bind(base_ptr!(
            this.as_ptr() as *const std___any_holder_std_tuple_int__int__,
            __base
        ) as *const std___any_value))
    }
}
impl std___any_holder_std_tuple_int__int__ {
    unsafe fn delete_virtual(__p: *mut std___any_holder_std_tuple_int__int__) {
        let __p = base_ptr!(__p, __base) as *mut std___any_value;
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl std___any_holder_std_tuple_int__int__ {
    unsafe fn destroy_virtual(this: LvalueRef<std___any_holder_std_tuple_int__int__>) {
        let __p = this.as_ptr() as *mut std___any_holder_std_tuple_int__int__;
        let __p = base_ptr!(__p, __base) as *mut std___any_value;
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl std___any_holder_std_tuple_int__int__ {
    pub unsafe fn clone(this: LvalueRef<Const<Self>>) -> *mut std___any_value {
        let this = this.as_ptr() as *const std___any_holder_std_tuple_int__int__;
        return base_ptr!(
            {
                let __p: *mut std___any_holder_std_tuple_int__int__ = Box::leak(Box::new(
                    <std___any_holder_std_tuple_int__int__>::zero_init(),
                ));
                std___any_holder_std_tuple_int__int__::constructor_1_2(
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
        let this = this.as_ptr() as *const std___any_holder_std_tuple_int__int__;
        return &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut value_2))
            as *const libc::c_char;
    }
    pub unsafe fn type_(this: LvalueRef<Const<Self>>) -> LvalueRef<Const<std_type_info>> {
        let this = this.as_ptr() as *const std___any_holder_std_tuple_int__int__;
        return LvalueRef::bind(
            (type_info_of_3(c"St5tupleIJiiEE".as_ptr())).as_ptr() as *const std_type_info
        );
    }
    pub unsafe fn constructor_3(
        this: *mut Self,
        _a0: LvalueRef<Const<std___any_holder_std_tuple_int__int__>>,
    ) {
        let _a0 = _a0.as_ptr() as *const std___any_holder_std_tuple_int__int__;
        std___any_value::constructor_2(&raw mut (*this).__base, LvalueRef::bind(&(*_a0).__base));
        (&raw mut (*this).__base.__vptr).write(VPtr::new(
            &std___any_holder_std_tuple_int__int__::__VTABLE_0,
        ));
        (&raw mut (*this).value).write((*_a0).value);
    }
    pub unsafe fn constructor_4(
        this: *mut Self,
        _a0: RvalueRef<std___any_holder_std_tuple_int__int__>,
    ) {
        let _a0 = _a0.as_ptr() as *mut std___any_holder_std_tuple_int__int__;
        std___any_value::constructor_2(
            &raw mut (*this).__base,
            LvalueRef::bind(&mut (*_a0).__base),
        );
        (&raw mut (*this).__base.__vptr).write(VPtr::new(
            &std___any_holder_std_tuple_int__int__::__VTABLE_0,
        ));
        (&raw mut (*this).value).write((*_a0).value);
    }
}
impl std_any {
    pub unsafe fn constructor_5_1(
        this: *mut Self,
        mut _a0: std_in_place_type_t_std_tuple_int__int__,
        args_1: RvalueRef<i32>,
        args_2: RvalueRef<i32>,
    ) {
        let args_1 = args_1.as_ptr() as *mut i32;
        let args_2 = args_2.as_ptr() as *mut i32;
        (&raw mut (*this).value_).write(base_ptr!(
            {
                let __p: *mut std___any_holder_std_tuple_int__int__ = Box::leak(Box::new(
                    <std___any_holder_std_tuple_int__int__>::zero_init(),
                ));
                std___any_holder_std_tuple_int__int__::constructor_1_1(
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
            (type_info_of_3(c"v".as_ptr())).as_ptr() as *const std_type_info
        } else {
            (std___any_value::type__virtual(LvalueRef::bind(
                &raw const (*((*this).value_).cast_const()),
            )))
            .as_ptr() as *const std_type_info
        });
    }
    pub unsafe fn emplace_12_struct_combined_int_int_int_void(
        this: LvalueRef<Self>,
        list: ParameterObject<CxxInitializerList<i32>>,
        args_1: RvalueRef<i32>,
        args_2: RvalueRef<i32>,
    ) -> LvalueRef<combined> {
        let list = list.as_ptr() as *mut CxxInitializerList<i32>;
        let this = this.as_ptr() as *mut std_any;
        let args_1 = args_1.as_ptr() as *mut i32;
        let args_2 = args_2.as_ptr() as *mut i32;
        std_any::reset(LvalueRef::bind(this));
        let mut holder: *mut std___any_holder_combined_ = {
            let __p: *mut std___any_holder_combined_ =
                Box::leak(Box::new(<std___any_holder_combined_>::zero_init()));
            std___any_holder_combined_::constructor_1_1(
                __p,
                <std___any_construct>::default(),
                LvalueRef::bind(list),
                RvalueRef::bind(args_1),
                RvalueRef::bind(args_2),
            );
            __p
        };
        (*this).value_ = base_ptr!(holder, __base) as *mut std___any_value;
        return LvalueRef::bind(&mut (*holder).value);
    }
    pub unsafe fn __get_17_struct_combined(this: LvalueRef<Const<Self>>) -> *mut combined {
        let this = this.as_ptr() as *const std_any;
        {
            if (!(((*this).value_).is_null()))
                && ((std___any_value::tag_virtual(LvalueRef::bind(
                    &raw const (*((*this).value_).cast_const()),
                ))) == (&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut value_1))
                    as *const libc::c_char))
            {
                return &mut (*(derived_ptr!((*this).value_, std___any_holder_combined_, __base)
                    as *mut std___any_holder_combined_))
                    .value;
            }
        }
        return std::ptr::null_mut();
    }
    pub unsafe fn __get_17_class_std_tuple_int__int_(
        this: LvalueRef<Const<Self>>,
    ) -> *mut std_tuple_int__int_ {
        let this = this.as_ptr() as *const std_any;
        {
            if (!(((*this).value_).is_null()))
                && ((std___any_value::tag_virtual(LvalueRef::bind(
                    &raw const (*((*this).value_).cast_const()),
                ))) == (&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut value_2))
                    as *const libc::c_char))
            {
                return &mut (*(derived_ptr!(
                    (*this).value_,
                    std___any_holder_std_tuple_int__int__,
                    __base
                ) as *mut std___any_holder_std_tuple_int__int__))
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
pub unsafe fn make_any_4(__return: *mut std_any, args_0: RvalueRef<i32>, args_1: RvalueRef<i32>) {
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
pub unsafe fn any_cast_5(mut any: *mut std_any) -> *mut combined {
    return if (any).is_null() {
        std::ptr::null_mut()
    } else {
        std_any::__get_17_struct_combined(LvalueRef::bind(&raw const (*(any).cast_const())))
    };
}
pub unsafe fn any_cast_6(mut any: *mut std_any) -> *mut std_tuple_int__int_ {
    return if (any).is_null() {
        std::ptr::null_mut()
    } else {
        std_any::__get_17_class_std_tuple_int__int_(LvalueRef::bind(
            &raw const (*(any).cast_const()),
        ))
    };
}
pub unsafe fn any_cast_7(any: LvalueRef<std_any>) -> LvalueRef<combined> {
    let any = any.as_ptr() as *mut std_any;
    let mut value: *mut combined = any_cast_5(any);
    if (value).is_null() {
        std::process::abort();
    }
    return LvalueRef::bind(&mut (*value));
}
pub unsafe fn any_cast_8(any: LvalueRef<std_any>) -> std_tuple_int__int_ {
    let any = any.as_ptr() as *mut std_any;
    let mut value: *mut std_tuple_int__int_ = any_cast_6(any);
    if (value).is_null() {
        std::process::abort();
    }
    return *value;
}
pub type std_errc = i32;
pub const std_errc_address_family_not_supported: std_errc = 97;
pub const std_errc_address_in_use: std_errc = 98;
pub const std_errc_address_not_available: std_errc = 99;
pub const std_errc_already_connected: std_errc = 106;
pub const std_errc_argument_list_too_long: std_errc = 7;
pub const std_errc_argument_out_of_domain: std_errc = 33;
pub const std_errc_bad_address: std_errc = 14;
pub const std_errc_bad_file_descriptor: std_errc = 9;
pub const std_errc_bad_message: std_errc = 74;
pub const std_errc_broken_pipe: std_errc = 32;
pub const std_errc_connection_aborted: std_errc = 103;
pub const std_errc_connection_already_in_progress: std_errc = 114;
pub const std_errc_connection_refused: std_errc = 111;
pub const std_errc_connection_reset: std_errc = 104;
pub const std_errc_cross_device_link: std_errc = 18;
pub const std_errc_destination_address_required: std_errc = 89;
pub const std_errc_device_or_resource_busy: std_errc = 16;
pub const std_errc_directory_not_empty: std_errc = 39;
pub const std_errc_executable_format_error: std_errc = 8;
pub const std_errc_file_exists: std_errc = 17;
pub const std_errc_file_too_large: std_errc = 27;
pub const std_errc_filename_too_long: std_errc = 36;
pub const std_errc_function_not_supported: std_errc = 38;
pub const std_errc_host_unreachable: std_errc = 113;
pub const std_errc_identifier_removed: std_errc = 43;
pub const std_errc_illegal_byte_sequence: std_errc = 84;
pub const std_errc_inappropriate_io_control_operation: std_errc = 25;
pub const std_errc_interrupted: std_errc = 4;
pub const std_errc_invalid_argument: std_errc = 22;
pub const std_errc_invalid_seek: std_errc = 29;
pub const std_errc_io_error: std_errc = 5;
pub const std_errc_is_a_directory: std_errc = 21;
pub const std_errc_message_size: std_errc = 90;
pub const std_errc_network_down: std_errc = 100;
pub const std_errc_network_reset: std_errc = 102;
pub const std_errc_network_unreachable: std_errc = 101;
pub const std_errc_no_buffer_space: std_errc = 105;
pub const std_errc_no_child_process: std_errc = 10;
pub const std_errc_no_link: std_errc = 67;
pub const std_errc_no_lock_available: std_errc = 37;
pub const std_errc_no_message_available: std_errc = 61;
pub const std_errc_no_message: std_errc = 42;
pub const std_errc_no_protocol_option: std_errc = 92;
pub const std_errc_no_space_on_device: std_errc = 28;
pub const std_errc_no_stream_resources: std_errc = 63;
pub const std_errc_no_such_device_or_address: std_errc = 6;
pub const std_errc_no_such_device: std_errc = 19;
pub const std_errc_no_such_file_or_directory: std_errc = 2;
pub const std_errc_no_such_process: std_errc = 3;
pub const std_errc_not_a_directory: std_errc = 20;
pub const std_errc_not_a_socket: std_errc = 88;
pub const std_errc_not_a_stream: std_errc = 60;
pub const std_errc_not_connected: std_errc = 107;
pub const std_errc_not_enough_memory: std_errc = 12;
pub const std_errc_not_supported: std_errc = 95;
pub const std_errc_operation_canceled: std_errc = 125;
pub const std_errc_operation_in_progress: std_errc = 115;
pub const std_errc_operation_not_permitted: std_errc = 1;
pub const std_errc_operation_not_supported: std_errc = 95;
pub const std_errc_operation_would_block: std_errc = 11;
pub const std_errc_owner_dead: std_errc = 130;
pub const std_errc_permission_denied: std_errc = 13;
pub const std_errc_protocol_error: std_errc = 71;
pub const std_errc_protocol_not_supported: std_errc = 93;
pub const std_errc_read_only_file_system: std_errc = 30;
pub const std_errc_resource_deadlock_would_occur: std_errc = 35;
pub const std_errc_resource_unavailable_try_again: std_errc = 11;
pub const std_errc_result_out_of_range: std_errc = 34;
pub const std_errc_state_not_recoverable: std_errc = 131;
pub const std_errc_stream_timeout: std_errc = 62;
pub const std_errc_text_file_busy: std_errc = 26;
pub const std_errc_timed_out: std_errc = 110;
pub const std_errc_too_many_files_open_in_system: std_errc = 23;
pub const std_errc_too_many_files_open: std_errc = 24;
pub const std_errc_too_many_links: std_errc = 31;
pub const std_errc_too_many_symbolic_link_levels: std_errc = 40;
pub const std_errc_value_too_large: std_errc = 75;
pub const std_errc_wrong_protocol_type: std_errc = 91;
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_to_chars_result {
    pub ptr: *mut libc::c_char,
    pub ec: std_errc,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_from_chars_result {
    pub ptr: *const libc::c_char,
    pub ec: std_errc,
}
pub type std_chars_format = i32;
pub const std_chars_format_scientific: std_chars_format = 1;
pub const std_chars_format_fixed: std_chars_format = 2;
pub const std_chars_format_hex: std_chars_format = 4;
pub const std_chars_format_general: std_chars_format = 3;
pub unsafe fn to_chars_9(
    mut first: *mut libc::c_char,
    mut last: *mut libc::c_char,
    mut value: i32,
    mut base: i32,
) -> std_to_chars_result {
    let mut digits: [libc::c_char; 33] = [0 as libc::c_char; 33];
    let mut size: i32 = 0;
    let mut negative: bool = (value) < (0);
    let mut __do_while = true;
    'loop_: while __do_while || ((value) != (0)) {
        __do_while = false;
        let mut digit: i32 = (value) % (base);
        if (digit) < (0) {
            digit = -digit;
        }
        digits[(size.postfix_inc()) as usize] = if (digit) < (10) {
            (('0' as libc::c_char) as i32) + (digit)
        } else {
            ((('a' as libc::c_char) as i32) + (digit)) - (10)
        } as libc::c_char;
        value = ((value) / (base)) as i32;
    }
    if negative {
        digits[(size.postfix_inc()) as usize] = '-' as libc::c_char;
    }
    if (((last as usize).wrapping_sub(first as usize).cast_signed()
        / ::std::mem::size_of::<libc::c_char>().cast_signed()) as i64)
        < (size as i64)
    {
        return std_to_chars_result {
            ptr: last,
            ec: std_errc_value_too_large,
        };
    }
    'loop_: while (size) > (0) {
        (*first.postfix_inc()) = digits[(*size.prefix_dec()) as usize];
    }
    return std_to_chars_result {
        ptr: first,
        ec: 0_i32,
    };
}
pub unsafe fn __charconv_digit_10(mut c: libc::c_char, mut base: i32) -> i32 {
    let mut digit: i32 = if ((c as i32) >= (('0' as libc::c_char) as i32))
        && ((c as i32) <= (('9' as libc::c_char) as i32))
    {
        (c as i32) - (('0' as libc::c_char) as i32)
    } else {
        if ((c as i32) >= (('a' as libc::c_char) as i32))
            && ((c as i32) <= (('z' as libc::c_char) as i32))
        {
            ((c as i32) - (('a' as libc::c_char) as i32)) + (10)
        } else {
            if ((c as i32) >= (('A' as libc::c_char) as i32))
                && ((c as i32) <= (('Z' as libc::c_char) as i32))
            {
                ((c as i32) - (('A' as libc::c_char) as i32)) + (10)
            } else {
                base
            }
        }
    };
    return if (digit) < (base) { digit } else { -1_i32 };
}
pub unsafe fn __charconv_parse_11(
    mut s: *const libc::c_char,
    mut end: *mut *mut libc::c_char,
    mut _a2: f64,
) -> f64 {
    return libc::strtod(s, end);
}
pub unsafe fn __charconv_print_12(
    mut s: *mut libc::c_char,
    mut n: usize,
    mut format: libc::c_char,
    mut precision: i32,
    mut value: f64,
) -> i32 {
    let spec: [libc::c_char; 5] = [
        '%' as libc::c_char,
        '.' as libc::c_char,
        '*' as libc::c_char,
        format,
        '\0' as libc::c_char,
    ];
    return libc::snprintf(
        s as *mut libc::c_char,
        n as usize,
        spec.as_ptr() as *const libc::c_char,
        precision,
        value,
    );
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___charconv_decimal {
    pub digits: [libc::c_char; 40],
    pub size: i32,
    pub exponent: i32,
}
pub unsafe fn __charconv_next_13(mut text: *mut libc::c_char) -> bool {
    let mut p: *mut libc::c_char = text;
    'loop_: while ((*p) as i32) != (('e' as libc::c_char) as i32) {
        p.prefix_inc();
    }
    'loop_: while (p) != (text) {
        p.prefix_dec();
        if ((*p) as i32) == (('.' as libc::c_char) as i32) {
            continue 'loop_;
        }
        if ((*p) as i32) != (('9' as libc::c_char) as i32) {
            (*p).prefix_inc();
            return true;
        }
        (*p) = '0' as libc::c_char;
    }
    return false;
}
pub unsafe fn __charconv_shortest_14(mut value: f64) -> std___charconv_decimal {
    let mut result: std___charconv_decimal = <std___charconv_decimal>::default();
    let mut text: [libc::c_char; 64] = [0 as libc::c_char; 64];
    let mut exponent: i32 = 0;
    let mut power: bool = ({
        let (__result, __out) = libcc2rs::math::frexp(value);
        *(&mut exponent as *mut i32) = __out;
        __result
    }) == (0.5_f64);
    {
        let mut precision: i32 = 0;
        'loop_: while true {
            'for_body: {
                {
                    let _s: *mut libc::c_char = text.as_mut_ptr();
                    let _n: usize = ::std::mem::size_of::<[libc::c_char; 64]>();
                    __charconv_print_12(_s, _n, 'e' as libc::c_char, precision, value as f64)
                };
                if ((precision) >= (36))
                    || ((__charconv_parse_11(
                        (text.as_mut_ptr()).cast_const(),
                        std::ptr::null_mut(),
                        0_f64,
                    )) == (value))
                {
                    break 'loop_;
                }
                if (power)
                    && (__charconv_next_13(text.as_mut_ptr()))
                    && ((__charconv_parse_11(
                        (text.as_mut_ptr()).cast_const(),
                        std::ptr::null_mut(),
                        0_f64,
                    )) == (value))
                {
                    break 'loop_;
                }
            }
            precision.prefix_inc();
        }
    }
    let mut p: *const libc::c_char = (text.as_mut_ptr()).cast_const();
    'loop_: while ((*p) as i32) != (('e' as libc::c_char) as i32) {
        'for_body: {
            if (((*p) as i32) >= (('0' as libc::c_char) as i32))
                && (((*p) as i32) <= (('9' as libc::c_char) as i32))
            {
                result.digits[(result.size.postfix_inc()) as usize] = *p;
            }
        }
        p.prefix_inc();
    }
    result.exponent = (libc::atoi(p.offset((1) as isize))) + (1);
    'loop_: while ((result.size) > (1))
        && ((result.digits[((result.size) - (1)) as usize] as i32)
            == (('0' as libc::c_char) as i32))
    {
        result.size.prefix_dec();
    }
    return result;
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___charconv_output {
    pub first: *mut libc::c_char,
    pub last: *mut libc::c_char,
    pub failed: bool,
}
impl std___charconv_output {
    pub unsafe fn put_1(this: LvalueRef<Self>, mut c: libc::c_char) {
        let this = this.as_ptr() as *mut std___charconv_output;
        if ((*this).first) == ((*this).last) {
            (*this).failed = true;
        } else {
            (*(*this).first.postfix_inc()) = c;
        }
    }
    pub unsafe fn put_2(this: LvalueRef<Self>, mut s: *const libc::c_char) {
        let this = this.as_ptr() as *mut std___charconv_output;
        'loop_: while ((*s) as i32) != (('\0' as libc::c_char) as i32) {
            'for_body: {
                std___charconv_output::put_1(LvalueRef::bind(this), *s);
            }
            s.prefix_inc();
        }
    }
    pub unsafe fn result(this: LvalueRef<Const<Self>>) -> std_to_chars_result {
        let this = this.as_ptr() as *const std___charconv_output;
        return std_to_chars_result {
            ptr: if (*this).failed {
                (*this).last
            } else {
                (*this).first
            },
            ec: if (*this).failed {
                std_errc_value_too_large
            } else {
                0_i32
            },
        };
    }
}
pub unsafe fn __charconv_put_special_15(
    out: LvalueRef<std___charconv_output>,
    value: LvalueRef<f32>,
) -> bool {
    let out = out.as_ptr() as *mut std___charconv_output;
    let value = value.as_ptr() as *mut f32;
    if (*value).is_sign_negative() {
        std___charconv_output::put_1(LvalueRef::bind(&raw mut (*out)), '-' as libc::c_char);
        (*value) = -(*value);
    }
    if (*value).is_nan() {
        std___charconv_output::put_2(LvalueRef::bind(&raw mut (*out)), c"nan".as_ptr());
        return true;
    }
    if (*value).is_infinite() {
        std___charconv_output::put_2(LvalueRef::bind(&raw mut (*out)), c"inf".as_ptr());
        return true;
    }
    return false;
}
pub unsafe fn __charconv_put_special_16(
    out: LvalueRef<std___charconv_output>,
    value: LvalueRef<f64>,
) -> bool {
    let out = out.as_ptr() as *mut std___charconv_output;
    let value = value.as_ptr() as *mut f64;
    if (*value).is_sign_negative() {
        std___charconv_output::put_1(LvalueRef::bind(&raw mut (*out)), '-' as libc::c_char);
        (*value) = -(*value);
    }
    if (*value).is_nan() {
        std___charconv_output::put_2(LvalueRef::bind(&raw mut (*out)), c"nan".as_ptr());
        return true;
    }
    if (*value).is_infinite() {
        std___charconv_output::put_2(LvalueRef::bind(&raw mut (*out)), c"inf".as_ptr());
        return true;
    }
    return false;
}
pub unsafe fn __charconv_put_exponent_17(
    out: LvalueRef<std___charconv_output>,
    mut letter: libc::c_char,
    mut exponent: i32,
    mut min_digits: i32,
) {
    let out = out.as_ptr() as *mut std___charconv_output;
    std___charconv_output::put_1(LvalueRef::bind(&raw mut (*out)), letter);
    std___charconv_output::put_1(
        LvalueRef::bind(&raw mut (*out)),
        if (exponent) < (0) {
            '-' as libc::c_char
        } else {
            '+' as libc::c_char
        },
    );
    let mut digits: [libc::c_char; 8] = [0 as libc::c_char; 8];
    let mut end: *mut libc::c_char = ({
        let _first: *mut libc::c_char = digits.as_mut_ptr();
        let _last: *mut libc::c_char = digits
            .as_mut_ptr()
            .offset((::std::mem::size_of::<[libc::c_char; 8]>()) as isize);
        to_chars_9(
            _first,
            _last,
            if (exponent) < (0) {
                -exponent
            } else {
                exponent
            },
            10,
        )
    })
    .ptr;
    if (((end as usize)
        .wrapping_sub(digits.as_mut_ptr() as usize)
        .cast_signed()
        / ::std::mem::size_of::<libc::c_char>().cast_signed()) as i64)
        < (min_digits as i64)
    {
        std___charconv_output::put_1(LvalueRef::bind(&raw mut (*out)), '0' as libc::c_char);
    }
    {
        let mut p: *const libc::c_char = (digits.as_mut_ptr()).cast_const();
        'loop_: while (p) != ((end).cast_const()) {
            'for_body: {
                std___charconv_output::put_1(LvalueRef::bind(&raw mut (*out)), *p);
            }
            p.prefix_inc();
        }
    }
}
pub unsafe fn __charconv_put_hex_18(
    out: LvalueRef<std___charconv_output>,
    mut value: f32,
    mut precision: i32,
) {
    let out = out.as_ptr() as *mut std___charconv_output;
    let mut scale: i32 = 0;
    if ((precision) < (0)) && ((value) != (0_f32)) && ((value) < (f32::MIN_POSITIVE)) {
        scale = 200;
        value = libcc2rs::math::scalbnf(value, scale);
    }
    let mut text: [libc::c_char; 64] = [0 as libc::c_char; 64];
    let mut format: *const libc::c_char = if false {
        c"%La".as_ptr()
    } else {
        c"%a".as_ptr()
    };
    let mut p: *const libc::c_char = (text.as_mut_ptr()).cast_const();
    let mut exponent: i32 = 0;
    if (precision) > (40) {
        precision = 40;
    }
    if (precision) < (0) {
        libc::snprintf(
            text.as_mut_ptr() as *mut libc::c_char,
            ::std::mem::size_of::<[libc::c_char; 64]>() as usize,
            format as *const libc::c_char,
            value as f64,
        );
    } else {
        {
            let _s: *mut libc::c_char = text.as_mut_ptr();
            let _n: usize = ::std::mem::size_of::<[libc::c_char; 64]>();
            __charconv_print_12(_s, _n, 'a' as libc::c_char, precision, value as f64)
        };
    }
    if (true) && ((precision) >= (0)) && ((value) != (0_f32)) && ((value) < (f32::MIN_POSITIVE)) {
        let mut bits: u32 = (libcc2rs::math::scalbnf(value, (126) + (24))) as u32;
        if (precision) < (6) {
            let mut unit: u32 = (1_u32) << ((4) * ((6) - (precision)));
            let mut rest: u32 = (bits).wrapping_rem(unit);
            bits = (bits).wrapping_sub(rest);
            if ((rest) > ((unit).wrapping_div(2_u32)))
                || (((rest) == ((unit).wrapping_div(2_u32)))
                    && ((((bits).wrapping_div(unit)).wrapping_rem(2_u32)) == (1_u32)))
            {
                bits = (bits).wrapping_add(unit);
            }
        }
        std___charconv_output::put_1(
            LvalueRef::bind(&raw mut (*out)),
            ((('0' as libc::c_char) as u32).wrapping_add((bits) >> (24))) as libc::c_char,
        );
        if (precision) > (0) {
            std___charconv_output::put_1(LvalueRef::bind(&raw mut (*out)), '.' as libc::c_char);
        }
        {
            let mut i: i32 = 0;
            'loop_: while (i) < (precision) {
                'for_body: {
                    bits = ((bits) & (16777215_u32)) << (4);
                    std___charconv_output::put_1(
                        LvalueRef::bind(&raw mut (*out)),
                        *c"0123456789abcdef"
                            .as_ptr()
                            .offset(((bits) >> (24)) as isize),
                    );
                }
                i.prefix_inc();
            }
        }
        __charconv_put_exponent_17(LvalueRef::bind(out), 'p' as libc::c_char, -126_i32, 1);
        return;
    }
    p = (p).wrapping_add((2 as i32) as usize);
    'loop_: while ((*p) as i32) != (('p' as libc::c_char) as i32) {
        'for_body: {
            std___charconv_output::put_1(LvalueRef::bind(&raw mut (*out)), *p);
        }
        p.prefix_inc();
    }
    exponent = (libc::atoi(p.offset((1) as isize))) - (scale);
    __charconv_put_exponent_17(LvalueRef::bind(out), 'p' as libc::c_char, exponent, 1);
}
pub unsafe fn __charconv_put_hex_19(
    out: LvalueRef<std___charconv_output>,
    mut value: f64,
    mut precision: i32,
) {
    let out = out.as_ptr() as *mut std___charconv_output;
    let mut scale: i32 = 0;
    if ((precision) < (0)) && ((value) != (0_f64)) && ((value) < (f64::MIN_POSITIVE)) {
        scale = 200;
        value = libcc2rs::math::scalbn(value, scale);
    }
    let mut text: [libc::c_char; 64] = [0 as libc::c_char; 64];
    let mut format: *const libc::c_char = if false {
        c"%La".as_ptr()
    } else {
        c"%a".as_ptr()
    };
    let mut p: *const libc::c_char = (text.as_mut_ptr()).cast_const();
    let mut exponent: i32 = 0;
    if (precision) > (40) {
        precision = 40;
    }
    if (precision) < (0) {
        libc::snprintf(
            text.as_mut_ptr() as *mut libc::c_char,
            ::std::mem::size_of::<[libc::c_char; 64]>() as usize,
            format as *const libc::c_char,
            value as f64,
        );
    } else {
        {
            let _s: *mut libc::c_char = text.as_mut_ptr();
            let _n: usize = ::std::mem::size_of::<[libc::c_char; 64]>();
            __charconv_print_12(_s, _n, 'a' as libc::c_char, precision, value as f64)
        };
    }
    {}
    p = (p).wrapping_add((2 as i32) as usize);
    'loop_: while ((*p) as i32) != (('p' as libc::c_char) as i32) {
        'for_body: {
            std___charconv_output::put_1(LvalueRef::bind(&raw mut (*out)), *p);
        }
        p.prefix_inc();
    }
    exponent = (libc::atoi(p.offset((1) as isize))) - (scale);
    __charconv_put_exponent_17(LvalueRef::bind(out), 'p' as libc::c_char, exponent, 1);
}
pub unsafe fn __charconv_to_chars_20(
    mut first: *mut libc::c_char,
    mut last: *mut libc::c_char,
    mut value: f64,
    mut format: std_chars_format,
    mut plain: bool,
) -> std_to_chars_result {
    let mut out: std___charconv_output = std___charconv_output {
        first: first,
        last: last,
        failed: false,
    };
    if __charconv_put_special_16(LvalueRef::bind(&mut out), LvalueRef::bind(&mut value)) {
        return std___charconv_output::result(LvalueRef::bind(&raw const out));
    }
    if (format) == (std_chars_format_hex) {
        __charconv_put_hex_19(LvalueRef::bind(&mut out), value, -1_i32);
        return std___charconv_output::result(LvalueRef::bind(&raw const out));
    }
    let mut decimal: std___charconv_decimal = __charconv_shortest_14(value);
    let mut exponent: i32 = if (value) == (0_f64) {
        0
    } else {
        (decimal.exponent) - (1)
    };
    let mut scientific: bool = (format) == (std_chars_format_scientific);
    if (plain) || ((format) == (0_i32)) {
        let mut point: i32 = ((decimal.size) > (1)) as i32;
        let mut with_exponent: i32 = ((decimal.size) + (point))
            + (if ((exponent) >= (100)) || ((exponent) <= (-100_i32)) {
                5
            } else {
                4
            });
        let mut without: i32 = if (exponent) < (0) {
            ((decimal.size) + (1)) - (exponent)
        } else {
            if ((exponent) + (1)) >= (decimal.size) {
                (exponent) + (1)
            } else {
                (decimal.size) + (1)
            }
        };
        scientific = (with_exponent) < (without);
    } else if (format) == (std_chars_format_general) {
        scientific = ((exponent) < (-4_i32)) || ((exponent) >= (6));
    }
    if scientific {
        std___charconv_output::put_1(LvalueRef::bind(&raw mut out), decimal.digits[(0) as usize]);
        if (decimal.size) > (1) {
            std___charconv_output::put_1(LvalueRef::bind(&raw mut out), '.' as libc::c_char);
            {
                let mut i: i32 = 1;
                'loop_: while (i) < (decimal.size) {
                    'for_body: {
                        std___charconv_output::put_1(
                            LvalueRef::bind(&raw mut out),
                            decimal.digits[(i) as usize],
                        );
                    }
                    i.prefix_inc();
                }
            }
        }
        __charconv_put_exponent_17(LvalueRef::bind(&mut out), 'e' as libc::c_char, exponent, 2);
    } else if (exponent) < (0) {
        std___charconv_output::put_2(LvalueRef::bind(&raw mut out), c"0.".as_ptr());
        {
            let mut i: i32 = -1_i32;
            'loop_: while (i) > (exponent) {
                'for_body: {
                    std___charconv_output::put_1(
                        LvalueRef::bind(&raw mut out),
                        '0' as libc::c_char,
                    );
                }
                i.prefix_dec();
            }
        }
        {
            let mut i: i32 = 0;
            'loop_: while (i) < (decimal.size) {
                'for_body: {
                    std___charconv_output::put_1(
                        LvalueRef::bind(&raw mut out),
                        decimal.digits[(i) as usize],
                    );
                }
                i.prefix_inc();
            }
        }
    } else if ((exponent) + (1)) > (decimal.size) {
        let mut size: i32 = __charconv_print_12(
            std::ptr::null_mut(),
            0_usize,
            'f' as libc::c_char,
            0,
            value as f64,
        );
        let mut text: *mut libc::c_char = Box::leak(
            (0..(((size) + (1)) as usize))
                .map(|_| (0 as libc::c_char))
                .collect::<Box<[libc::c_char]>>(),
        )
        .as_mut_ptr();
        __charconv_print_12(
            text,
            ((size) + (1)) as usize,
            'f' as libc::c_char,
            0,
            value as f64,
        );
        std___charconv_output::put_2(LvalueRef::bind(&raw mut out), (text).cast_const());
        {
            let __p = text;
            if !__p.is_null() {
                ::std::mem::drop(Box::from_raw(::std::slice::from_raw_parts_mut(
                    __p,
                    libcc2rs::malloc_usable_size(__p as *mut ::libc::c_void)
                        / ::std::mem::size_of::<libc::c_char>(),
                )))
            }
        };
    } else {
        {
            let mut i: i32 = 0;
            'loop_: while (i) < (decimal.size) {
                'for_body: {
                    if (i) == ((exponent) + (1)) {
                        std___charconv_output::put_1(
                            LvalueRef::bind(&raw mut out),
                            '.' as libc::c_char,
                        );
                    }
                    std___charconv_output::put_1(
                        LvalueRef::bind(&raw mut out),
                        decimal.digits[(i) as usize],
                    );
                }
                i.prefix_inc();
            }
        }
    }
    return std___charconv_output::result(LvalueRef::bind(&raw const out));
}
pub unsafe fn __charconv_to_chars_21(
    mut first: *mut libc::c_char,
    mut last: *mut libc::c_char,
    mut value: f32,
    mut format: std_chars_format,
    mut precision: i32,
) -> std_to_chars_result {
    let mut out: std___charconv_output = std___charconv_output {
        first: first,
        last: last,
        failed: false,
    };
    if __charconv_put_special_15(LvalueRef::bind(&mut out), LvalueRef::bind(&mut value)) {
        return std___charconv_output::result(LvalueRef::bind(&raw const out));
    }
    if (format) == (std_chars_format_hex) {
        __charconv_put_hex_18(LvalueRef::bind(&mut out), value, precision);
        return std___charconv_output::result(LvalueRef::bind(&raw const out));
    }
    if (precision) < (0) {
        precision = 6;
    };
    let mut letter: libc::c_char = if (format) == (std_chars_format_scientific) {
        'e' as libc::c_char
    } else {
        if (format) == (std_chars_format_fixed) {
            'f' as libc::c_char
        } else {
            'g' as libc::c_char
        }
    };
    let mut zeros: i32 = 0;
    if (precision) > (1100) {
        zeros = if (letter as i32) == (('g' as libc::c_char) as i32) {
            0
        } else {
            (precision) - (1100)
        };
        precision = 1100;
    }
    let mut size: i32 = __charconv_print_12(
        std::ptr::null_mut(),
        0_usize,
        letter,
        precision,
        value as f64,
    );
    let mut text: *mut libc::c_char = Box::leak(
        (0..(((size) + (1)) as usize))
            .map(|_| (0 as libc::c_char))
            .collect::<Box<[libc::c_char]>>(),
    )
    .as_mut_ptr();
    __charconv_print_12(
        text,
        ((size) + (1)) as usize,
        letter,
        precision,
        value as f64,
    );
    let mut p: *const libc::c_char = (text).cast_const();
    'loop_: while (((*p) as i32) != (('\0' as libc::c_char) as i32))
        && (((zeros) == (0)) || (((*p) as i32) != (('e' as libc::c_char) as i32)))
    {
        'for_body: {
            std___charconv_output::put_1(LvalueRef::bind(&raw mut out), *p);
        }
        p.prefix_inc();
    }
    'loop_: while ((zeros) > (0)) && (!(out.failed)) {
        'for_body: {
            std___charconv_output::put_1(LvalueRef::bind(&raw mut out), '0' as libc::c_char);
        }
        zeros.prefix_dec();
    }
    std___charconv_output::put_2(LvalueRef::bind(&raw mut out), p);
    {
        let __p = text;
        if !__p.is_null() {
            ::std::mem::drop(Box::from_raw(::std::slice::from_raw_parts_mut(
                __p,
                libcc2rs::malloc_usable_size(__p as *mut ::libc::c_void)
                    / ::std::mem::size_of::<libc::c_char>(),
            )))
        }
    };
    return std___charconv_output::result(LvalueRef::bind(&raw const out));
}
pub unsafe fn __charconv_to_chars_22(
    mut first: *mut libc::c_char,
    mut last: *mut libc::c_char,
    mut value: f64,
    mut format: std_chars_format,
    mut precision: i32,
) -> std_to_chars_result {
    let mut out: std___charconv_output = std___charconv_output {
        first: first,
        last: last,
        failed: false,
    };
    if __charconv_put_special_16(LvalueRef::bind(&mut out), LvalueRef::bind(&mut value)) {
        return std___charconv_output::result(LvalueRef::bind(&raw const out));
    }
    if (format) == (std_chars_format_hex) {
        __charconv_put_hex_19(LvalueRef::bind(&mut out), value, precision);
        return std___charconv_output::result(LvalueRef::bind(&raw const out));
    }
    if (precision) < (0) {
        precision = 6;
    };
    let mut letter: libc::c_char = if (format) == (std_chars_format_scientific) {
        'e' as libc::c_char
    } else {
        if (format) == (std_chars_format_fixed) {
            'f' as libc::c_char
        } else {
            'g' as libc::c_char
        }
    };
    let mut zeros: i32 = 0;
    if (precision) > (1100) {
        zeros = if (letter as i32) == (('g' as libc::c_char) as i32) {
            0
        } else {
            (precision) - (1100)
        };
        precision = 1100;
    }
    let mut size: i32 = __charconv_print_12(
        std::ptr::null_mut(),
        0_usize,
        letter,
        precision,
        value as f64,
    );
    let mut text: *mut libc::c_char = Box::leak(
        (0..(((size) + (1)) as usize))
            .map(|_| (0 as libc::c_char))
            .collect::<Box<[libc::c_char]>>(),
    )
    .as_mut_ptr();
    __charconv_print_12(
        text,
        ((size) + (1)) as usize,
        letter,
        precision,
        value as f64,
    );
    let mut p: *const libc::c_char = (text).cast_const();
    'loop_: while (((*p) as i32) != (('\0' as libc::c_char) as i32))
        && (((zeros) == (0)) || (((*p) as i32) != (('e' as libc::c_char) as i32)))
    {
        'for_body: {
            std___charconv_output::put_1(LvalueRef::bind(&raw mut out), *p);
        }
        p.prefix_inc();
    }
    'loop_: while ((zeros) > (0)) && (!(out.failed)) {
        'for_body: {
            std___charconv_output::put_1(LvalueRef::bind(&raw mut out), '0' as libc::c_char);
        }
        zeros.prefix_dec();
    }
    std___charconv_output::put_2(LvalueRef::bind(&raw mut out), p);
    {
        let __p = text;
        if !__p.is_null() {
            ::std::mem::drop(Box::from_raw(::std::slice::from_raw_parts_mut(
                __p,
                libcc2rs::malloc_usable_size(__p as *mut ::libc::c_void)
                    / ::std::mem::size_of::<libc::c_char>(),
            )))
        }
    };
    return std___charconv_output::result(LvalueRef::bind(&raw const out));
}
pub unsafe fn to_chars_23(
    mut first: *mut libc::c_char,
    mut last: *mut libc::c_char,
    mut value: f32,
    mut format: std_chars_format,
    mut precision: i32,
) -> std_to_chars_result {
    return __charconv_to_chars_21(first, last, value, format, precision);
}
pub unsafe fn to_chars_24(
    mut first: *mut libc::c_char,
    mut last: *mut libc::c_char,
    mut value: f64,
    mut format: std_chars_format,
) -> std_to_chars_result {
    return __charconv_to_chars_20(first, last, value, format, false);
}
pub unsafe fn to_chars_25(
    mut first: *mut libc::c_char,
    mut last: *mut libc::c_char,
    mut value: f64,
    mut format: std_chars_format,
    mut precision: i32,
) -> std_to_chars_result {
    return __charconv_to_chars_22(first, last, value, format, precision);
}
pub unsafe fn __charconv_skip_26(
    mut first: *const libc::c_char,
    mut last: *const libc::c_char,
    mut word: *const libc::c_char,
) -> *const libc::c_char {
    'loop_: while ((*word) as i32) != (('\0' as libc::c_char) as i32) {
        'for_body: {
            if ((first) == (last)) || ((((*first) as i32) | (32)) != ((*word) as i32)) {
                return std::ptr::null();
            }
        }
        {
            word.prefix_inc();
            first.prefix_inc()
        };
    }
    return first;
}
pub unsafe fn __charconv_find_end_27(
    mut first: *const libc::c_char,
    mut last: *const libc::c_char,
    mut format: std_chars_format,
) -> *const libc::c_char {
    let mut p: *const libc::c_char = first;
    if ((p) != (last)) && (((*p) as i32) == (('-' as libc::c_char) as i32)) {
        p.prefix_inc();
    }
    {
        let mut infinity: *const libc::c_char = __charconv_skip_26(p, last, c"inf".as_ptr());
        if !(infinity).is_null() {
            let mut rest: *const libc::c_char =
                __charconv_skip_26(infinity, last, c"inity".as_ptr());
            return if !(rest).is_null() { rest } else { infinity };
        }
    }
    {
        let mut nan: *const libc::c_char = __charconv_skip_26(p, last, c"nan".as_ptr());
        if !(nan).is_null() {
            if ((nan) != (last)) && (((*nan) as i32) == (('(' as libc::c_char) as i32)) {
                p = nan.offset((1) as isize);
                'loop_: while (p) != (last) {
                    'for_body: {
                        if ((*p) as i32) == ((')' as libc::c_char) as i32) {
                            return p.offset((1) as isize);
                        }
                        if (((*p) as i32) != (('_' as libc::c_char) as i32))
                            && ((__charconv_digit_10(*p, 36)) < (0))
                        {
                            break 'loop_;
                        }
                    }
                    p.prefix_inc();
                }
            }
            return nan;
        }
    }
    let mut base: i32 = if (format) == (std_chars_format_hex) {
        16
    } else {
        10
    };
    let mut digits: i32 = 0;
    {
        let mut point: bool = false;
        'loop_: while (p) != (last) {
            'for_body: {
                if (((*p) as i32) == (('.' as libc::c_char) as i32)) && (!(point)) {
                    point = true;
                } else if (__charconv_digit_10(*p, base)) >= (0) {
                    digits.prefix_inc();
                } else {
                    break 'loop_;
                }
            }
            p.prefix_inc();
        }
    }
    if (digits) == (0) {
        return first;
    }
    if (format) == (std_chars_format_fixed) {
        return p;
    }
    let mut end: *const libc::c_char = if (format) == (std_chars_format_scientific) {
        first
    } else {
        p
    };
    if ((p) != (last))
        && ((((*p) as i32) | (32))
            == ((if (base) == (16) {
                'p' as libc::c_char
            } else {
                'e' as libc::c_char
            }) as i32))
    {
        p.prefix_inc();
        if ((p) != (last))
            && ((((*p) as i32) == (('+' as libc::c_char) as i32))
                || (((*p) as i32) == (('-' as libc::c_char) as i32)))
        {
            p.prefix_inc();
        }
        'loop_: while ((p) != (last))
            && (((*p) as i32) >= (('0' as libc::c_char) as i32))
            && (((*p) as i32) <= (('9' as libc::c_char) as i32))
        {
            'for_body: {
                end = p.offset((1) as isize);
            }
            p.prefix_inc();
        }
    }
    return end;
}
pub unsafe fn __charconv_from_chars_28(
    mut first: *const libc::c_char,
    mut last: *const libc::c_char,
    value: LvalueRef<f64>,
    mut format: std_chars_format,
) -> std_from_chars_result {
    let value = value.as_ptr() as *mut f64;
    let mut end: *const libc::c_char = __charconv_find_end_27(first, last, format);
    if (end) == (first) {
        return std_from_chars_result {
            ptr: first,
            ec: std_errc_invalid_argument,
        };
    }
    let mut text: *mut libc::c_char = Box::leak(
        (0..(((((end as usize).wrapping_sub(first as usize).cast_signed()
            / ::std::mem::size_of::<libc::c_char>().cast_signed()) as i64)
            + (3_i64)) as usize))
            .map(|_| (0 as libc::c_char))
            .collect::<Box<[libc::c_char]>>(),
    )
    .as_mut_ptr();
    let mut size: i32 = 0;
    let mut p: *const libc::c_char = first;
    if ((*p) as i32) == (('-' as libc::c_char) as i32) {
        (*text.offset((size.postfix_inc()) as isize)) = *p.postfix_inc();
    }
    if ((format) == (std_chars_format_hex))
        && ((((*p) as i32) == (('.' as libc::c_char) as i32))
            || ((__charconv_digit_10(*p, 16)) >= (0)))
    {
        (*text.offset((size.postfix_inc()) as isize)) = '0' as libc::c_char;
        (*text.offset((size.postfix_inc()) as isize)) = 'x' as libc::c_char;
    }
    'loop_: while (p) != (end) {
        (*text.offset((size.postfix_inc()) as isize)) = *p.postfix_inc();
    }
    (*text.offset((size) as isize)) = '\0' as libc::c_char;
    let mut saved: i32 = *libcc2rs::cpp2rust_errno_unsafe();
    (*libcc2rs::cpp2rust_errno_unsafe()) = 0;
    let mut rounding: i32 = libcc2rs::fegetround();
    if (rounding) != (0) {
        libcc2rs::fesetround(0);
    }
    let mut result: f64 = __charconv_parse_11((text).cast_const(), std::ptr::null_mut(), 0_f64);
    if (rounding) != (0) {
        libcc2rs::fesetround(rounding);
    }
    let mut out_of_range: bool = ((*libcc2rs::cpp2rust_errno_unsafe()) == (libc::ERANGE))
        && (((result).is_infinite()) || ((result) == (0_f64)));
    (*libcc2rs::cpp2rust_errno_unsafe()) = saved;
    {
        let __p = text;
        if !__p.is_null() {
            ::std::mem::drop(Box::from_raw(::std::slice::from_raw_parts_mut(
                __p,
                libcc2rs::malloc_usable_size(__p as *mut ::libc::c_void)
                    / ::std::mem::size_of::<libc::c_char>(),
            )))
        }
    };
    if out_of_range {
        return std_from_chars_result {
            ptr: end,
            ec: std_errc_result_out_of_range,
        };
    }
    (*value) = result;
    return std_from_chars_result {
        ptr: end,
        ec: 0_i32,
    };
}
pub unsafe fn from_chars_29(
    mut first: *const libc::c_char,
    mut last: *const libc::c_char,
    value: LvalueRef<f64>,
    mut format: std_chars_format,
) -> std_from_chars_result {
    let value = value.as_ptr() as *mut f64;
    return __charconv_from_chars_28(first, last, LvalueRef::bind(value), format);
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_allocator_arg_t {
    __empty: EmptyObject,
}
impl std___cpp2rust_tuple_elements_0__int__int_ {
    pub unsafe fn constructor_2_1(
        this: *mut Self,
        mut tag: std___cpp2rust_elements_tag,
        first: RvalueRef<i32>,
        rest: RvalueRef<i32>,
    ) {
        let first = first.as_ptr() as *mut i32;
        let rest = rest.as_ptr() as *mut i32;
        std___cpp2rust_tuple_elements_1__int_::constructor_2_1(
            &raw mut (*this).__base,
            tag,
            RvalueRef::bind(rest),
        );
        (&raw mut (*this).element).write(*first);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_tuple_elements_0__int__int_ {
    pub __base: std___cpp2rust_tuple_elements_1__int_,
    pub element: i32,
}
impl std___cpp2rust_tuple_elements_0__int__int_ {}
impl std___cpp2rust_tuple_elements_1__int_ {
    pub unsafe fn constructor_2_1(
        this: *mut Self,
        mut _a0: std___cpp2rust_elements_tag,
        first: RvalueRef<i32>,
    ) {
        let first = first.as_ptr() as *mut i32;
        _ = <std___cpp2rust_tuple_elements_2_>::default();
        (&raw mut (*this).element).write(*first);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_tuple_elements_1__int_ {
    pub __base: EmptyBase<std___cpp2rust_tuple_elements_2_>,
    pub element: i32,
}
impl std___cpp2rust_tuple_elements_1__int_ {}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_tuple_elements_2_ {
    __empty: EmptyObject,
}
impl std___cpp2rust_tuple_elements_2_ {
    pub unsafe fn constructor_1(this: *mut Self) {
        _ = <Self as Default>::default();
    }
}
impl Default for std___cpp2rust_tuple_elements_2_ {
    fn default() -> Self {
        unsafe {
            std___cpp2rust_tuple_elements_2_ {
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
pub struct std___cpp2rust_elements_tag {
    __empty: EmptyObject,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___cpp2rust_indices_0__1_ {
    __empty: EmptyObject,
}
pub unsafe fn __cpp2rust_element_30(
    elements: LvalueRef<std___cpp2rust_tuple_elements_1__int_>,
) -> LvalueRef<i32> {
    let elements = elements.as_ptr() as *mut std___cpp2rust_tuple_elements_1__int_;
    return LvalueRef::bind(&mut (*elements).element);
}
pub unsafe fn __cpp2rust_element_31(
    elements: LvalueRef<std___cpp2rust_tuple_elements_0__int__int_>,
) -> LvalueRef<i32> {
    let elements = elements.as_ptr() as *mut std___cpp2rust_tuple_elements_0__int__int_;
    return LvalueRef::bind(&mut (*elements).element);
}
pub unsafe fn __cpp2rust_element_32(
    elements: LvalueRef<Const<std___cpp2rust_tuple_elements_1__int_>>,
) -> LvalueRef<Const<i32>> {
    let elements = elements.as_ptr() as *const std___cpp2rust_tuple_elements_1__int_;
    return LvalueRef::bind(&(*elements).element);
}
pub unsafe fn __cpp2rust_element_33(
    elements: LvalueRef<Const<std___cpp2rust_tuple_elements_0__int__int_>>,
) -> LvalueRef<Const<i32>> {
    let elements = elements.as_ptr() as *const std___cpp2rust_tuple_elements_0__int__int_;
    return LvalueRef::bind(&(*elements).element);
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___cpp2rust_convert_tag {
    __empty: EmptyObject,
}
impl std_tuple_int__int_ {
    pub unsafe fn constructor_3_1(
        this: *mut Self,
        values_0: RvalueRef<i32>,
        values_1: RvalueRef<i32>,
    ) {
        let values_0 = values_0.as_ptr() as *mut i32;
        let values_1 = values_1.as_ptr() as *mut i32;
        std___cpp2rust_tuple_elements_0__int__int_::constructor_2_1(
            &raw mut (*this).__elements,
            <std___cpp2rust_elements_tag>::default(),
            RvalueRef::bind(values_0),
            RvalueRef::bind(values_1),
        );
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_tuple_int__int__unusable {
    __empty: EmptyObject,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Destructible, TriviallyDestructible)]
pub struct std_tuple_int__int_ {
    pub __elements: std___cpp2rust_tuple_elements_0__int__int_,
}
impl std_tuple_int__int_ {
    unsafe fn __assign_28_int_int_0_1(
        this: LvalueRef<Self>,
        other: LvalueRef<Const<std_tuple_int__int_>>,
        mut _a1: std___cpp2rust_indices_0__1_,
    ) {
        let this = this.as_ptr() as *mut std_tuple_int__int_;
        let other = other.as_ptr() as *const std_tuple_int__int_;
        {
            (*((__cpp2rust_element_31(LvalueRef::bind(&mut (*this).__elements))).as_ptr()
                as *mut i32)) = *((__cpp2rust_element_33(LvalueRef::bind(&(*other).__elements)))
                .as_ptr() as *const i32);
            (*((__cpp2rust_element_30(LvalueRef::bind(&mut (*this).__elements.__base))).as_ptr()
                as *mut i32)) =
                *((__cpp2rust_element_32(LvalueRef::bind(&(*other).__elements.__base))).as_ptr()
                    as *const i32)
        };
    }
    unsafe fn __assign_moved_30_int_int_0_1(
        this: LvalueRef<Self>,
        other: LvalueRef<std_tuple_int__int_>,
        mut _a1: std___cpp2rust_indices_0__1_,
    ) {
        let this = this.as_ptr() as *mut std_tuple_int__int_;
        let other = other.as_ptr() as *mut std_tuple_int__int_;
        {
            (*((__cpp2rust_element_31(LvalueRef::bind(&mut (*this).__elements))).as_ptr()
                as *mut i32)) = *((__cpp2rust_element_31(LvalueRef::bind(&mut (*other).__elements)))
                .as_ptr() as *mut i32);
            (*((__cpp2rust_element_30(LvalueRef::bind(&mut (*this).__elements.__base))).as_ptr()
                as *mut i32)) =
                *((__cpp2rust_element_30(LvalueRef::bind(&mut (*other).__elements.__base))).as_ptr()
                    as *mut i32)
        };
    }
}
impl CopyAssignable for std_tuple_int__int_ {
    unsafe fn copy_assign(
        this: LvalueRef<Self>,
        other: LvalueRef<Const<std_tuple_int__int_>>,
    ) -> LvalueRef<std_tuple_int__int_> {
        let this = this.as_ptr() as *mut std_tuple_int__int_;
        let other = other.as_ptr() as *const std_tuple_int__int_;
        std_tuple_int__int_::__assign_28_int_int_0_1(
            LvalueRef::bind(this),
            LvalueRef::bind(other),
            <std___cpp2rust_indices_0__1_>::default(),
        );
        return LvalueRef::bind(&mut (*this));
    }
}
impl MoveAssignable for std_tuple_int__int_ {
    unsafe fn move_assign(
        this: LvalueRef<Self>,
        other: RvalueRef<std_tuple_int__int_>,
    ) -> LvalueRef<std_tuple_int__int_> {
        let this = this.as_ptr() as *mut std_tuple_int__int_;
        let other = other.as_ptr() as *mut std_tuple_int__int_;
        std_tuple_int__int_::__assign_moved_30_int_int_0_1(
            LvalueRef::bind(this),
            LvalueRef::bind(other),
            <std___cpp2rust_indices_0__1_>::default(),
        );
        return LvalueRef::bind(&mut (*this));
    }
}
pub unsafe fn get_34(t: LvalueRef<std_tuple_int__int_>) -> LvalueRef<i32> {
    let t = t.as_ptr() as *mut std_tuple_int__int_;
    return LvalueRef::bind(
        (__cpp2rust_element_30(LvalueRef::bind(&mut (*t).__elements.__base))).as_ptr() as *mut i32,
    );
}
pub unsafe fn get_35(t: RvalueRef<std_tuple_int__int_>) -> RvalueRef<i32> {
    let t = t.as_ptr() as *mut std_tuple_int__int_;
    return RvalueRef::bind(
        (__cpp2rust_element_31(LvalueRef::bind(&mut (*t).__elements))).as_ptr() as *mut i32,
    );
}
#[repr(C)]
#[derive(TypeTraits, CppRecord, Destructible)]
#[virtual_delete]
pub struct std_error_category {
    pub __vptr: VPtr<std_error_category_VTable>,
}
pub struct std_error_category_VTable {
    pub __type: TypeInfo,
    pub __cast: unsafe fn(*mut std_error_category, ::std::any::TypeId) -> *mut (),
    pub __delete: unsafe fn(*mut std_error_category),
    pub __destroy: unsafe fn(*mut std_error_category),
    pub name: unsafe fn(LvalueRef<Const<std_error_category>>) -> *const libc::c_char,
    pub message: unsafe fn(LvalueRef<Const<std_error_category>>, *mut Vec<libc::c_char>, i32),
    pub default_error_condition:
        unsafe fn(LvalueRef<Const<std_error_category>>, i32) -> std_error_condition,
    pub equivalent_8: unsafe fn(
        LvalueRef<Const<std_error_category>>,
        i32,
        LvalueRef<Const<std_error_condition>>,
    ) -> bool,
    pub equivalent_9: unsafe fn(
        LvalueRef<Const<std_error_category>>,
        LvalueRef<Const<std_error_code>>,
        i32,
    ) -> bool,
}
impl std_error_category {
    const __VTABLE_0: std_error_category_VTable = std_error_category_VTable {
        __type: TypeInfo::of::<std_error_category>(c"St14error_category"),
        __cast: |__this, __type| unsafe {
            let __p = __this;
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |_| pure_virtual_call(),
        __destroy: |_| pure_virtual_call(),
        name: |__this| pure_virtual_call(),
        message: |__this, __a0, __a1| pure_virtual_call(),
        default_error_condition: |__this, __a0| unsafe {
            std_error_category::default_error_condition(
                LvalueRef::bind(__this.as_ptr() as *const std_error_category),
                __a0,
            )
        },
        equivalent_8: |__this, __a0, __a1| unsafe {
            std_error_category::equivalent_8(
                LvalueRef::bind(__this.as_ptr() as *const std_error_category),
                __a0,
                __a1,
            )
        },
        equivalent_9: |__this, __a0, __a1| unsafe {
            std_error_category::equivalent_9(
                LvalueRef::bind(__this.as_ptr() as *const std_error_category),
                __a0,
                __a1,
            )
        },
    };
    pub unsafe fn name_virtual(this: LvalueRef<Const<std_error_category>>) -> *const libc::c_char {
        let __f = (*(this.as_ptr() as *const std_error_category))
            .__vptr
            .get()
            .name;
        __f(this)
    }
    pub unsafe fn message_virtual(
        this: LvalueRef<Const<std_error_category>>,
        __a0: *mut Vec<libc::c_char>,
        __a1: i32,
    ) {
        let __f = (*(this.as_ptr() as *const std_error_category))
            .__vptr
            .get()
            .message;
        __f(this, __a0, __a1)
    }
    pub unsafe fn default_error_condition_virtual(
        this: LvalueRef<Const<std_error_category>>,
        __a0: i32,
    ) -> std_error_condition {
        let __f = (*(this.as_ptr() as *const std_error_category))
            .__vptr
            .get()
            .default_error_condition;
        __f(this, __a0)
    }
    pub unsafe fn equivalent_8_virtual(
        this: LvalueRef<Const<std_error_category>>,
        __a0: i32,
        __a1: LvalueRef<Const<std_error_condition>>,
    ) -> bool {
        let __f = (*(this.as_ptr() as *const std_error_category))
            .__vptr
            .get()
            .equivalent_8;
        __f(this, __a0, __a1)
    }
    pub unsafe fn equivalent_9_virtual(
        this: LvalueRef<Const<std_error_category>>,
        __a0: LvalueRef<Const<std_error_code>>,
        __a1: i32,
    ) -> bool {
        let __f = (*(this.as_ptr() as *const std_error_category))
            .__vptr
            .get()
            .equivalent_9;
        __f(this, __a0, __a1)
    }
}
impl std_error_category {
    unsafe fn delete_virtual(__p: *mut std_error_category) {
        let __p = __p as *mut std_error_category;
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl std_error_category {
    unsafe fn destroy_virtual(this: LvalueRef<std_error_category>) {
        let __p = this.as_ptr() as *mut std_error_category;
        let __p = __p as *mut std_error_category;
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl std_error_category {
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).__vptr).write(VPtr::new(&std_error_category::__VTABLE_0));
    }
    pub unsafe fn operator_eq(
        this: LvalueRef<Const<Self>>,
        other: LvalueRef<Const<std_error_category>>,
    ) -> bool {
        let this = this.as_ptr() as *const std_error_category;
        let other = other.as_ptr() as *const std_error_category;
        return (this) == (other);
    }
    pub unsafe fn operator_ne(
        this: LvalueRef<Const<Self>>,
        other: LvalueRef<Const<std_error_category>>,
    ) -> bool {
        let this = this.as_ptr() as *const std_error_category;
        let other = other.as_ptr() as *const std_error_category;
        return (this) != (other);
    }
    pub unsafe fn operator_lt(
        this: LvalueRef<Const<Self>>,
        other: LvalueRef<Const<std_error_category>>,
    ) -> bool {
        let this = this.as_ptr() as *const std_error_category;
        let other = other.as_ptr() as *const std_error_category;
        return (this) < (other);
    }
}
impl std_error_condition {
    pub unsafe fn constructor_3_1(this: *mut Self, mut e: std_errc) {
        this.write({
            temporary!(__tmp_1: std_error_condition = ZeroInitialization::zero_init());
            *(temporary!(__tmp_1 = make_error_condition_36(e,)))
        });
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_error_condition {
    value_: i32,
    category_: *const std_error_category,
}
impl std_error_condition {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn constructor_2(
        this: *mut Self,
        mut value: i32,
        category: LvalueRef<Const<std_error_category>>,
    ) {
        let category = category.as_ptr() as *const std_error_category;
        (&raw mut (*this).value_).write(value);
        (&raw mut (*this).category_).write(category);
    }
    pub unsafe fn assign(
        this: LvalueRef<Self>,
        mut value: i32,
        category: LvalueRef<Const<std_error_category>>,
    ) {
        let this = this.as_ptr() as *mut std_error_condition;
        let category = category.as_ptr() as *const std_error_category;
        (*this).value_ = value;
        (*this).category_ = category;
    }
    pub unsafe fn clear(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std_error_condition;
        std_error_condition::assign(
            LvalueRef::bind(this),
            0,
            LvalueRef::bind((generic_category_37()).as_ptr() as *const std_error_category),
        );
    }
    pub unsafe fn value(this: LvalueRef<Const<Self>>) -> i32 {
        let this = this.as_ptr() as *const std_error_condition;
        return (*this).value_;
    }
    pub unsafe fn category(this: LvalueRef<Const<Self>>) -> LvalueRef<Const<std_error_category>> {
        let this = this.as_ptr() as *const std_error_condition;
        return LvalueRef::bind(&(*(*this).category_));
    }
    pub unsafe fn message(this: LvalueRef<Const<Self>>, __return: *mut Vec<libc::c_char>) {
        let this = this.as_ptr() as *const std_error_condition;
        {
            let _arg0: i32 = (*this).value_;
            std_error_category::message_virtual(
                LvalueRef::bind(&raw const (*(*this).category_)),
                __return,
                _arg0,
            )
        };
        return;
    }
    pub unsafe fn to_bool(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.as_ptr() as *const std_error_condition;
        return ((*this).value_) != (0);
    }
}
impl Default for std_error_condition {
    fn default() -> Self {
        unsafe {
            std_error_condition {
                value_: 0,
                category_: ((generic_category_37()).as_ptr() as *const std_error_category),
            }
        }
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_error_code {
    value_: i32,
    category_: *const std_error_category,
}
impl std_error_code {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn constructor_2(
        this: *mut Self,
        mut value: i32,
        category: LvalueRef<Const<std_error_category>>,
    ) {
        let category = category.as_ptr() as *const std_error_category;
        (&raw mut (*this).value_).write(value);
        (&raw mut (*this).category_).write(category);
    }
    pub unsafe fn assign(
        this: LvalueRef<Self>,
        mut value: i32,
        category: LvalueRef<Const<std_error_category>>,
    ) {
        let this = this.as_ptr() as *mut std_error_code;
        let category = category.as_ptr() as *const std_error_category;
        (*this).value_ = value;
        (*this).category_ = category;
    }
    pub unsafe fn clear(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std_error_code;
        std_error_code::assign(
            LvalueRef::bind(this),
            0,
            LvalueRef::bind((system_category_38()).as_ptr() as *const std_error_category),
        );
    }
    pub unsafe fn value(this: LvalueRef<Const<Self>>) -> i32 {
        let this = this.as_ptr() as *const std_error_code;
        return (*this).value_;
    }
    pub unsafe fn category(this: LvalueRef<Const<Self>>) -> LvalueRef<Const<std_error_category>> {
        let this = this.as_ptr() as *const std_error_code;
        return LvalueRef::bind(&(*(*this).category_));
    }
    pub unsafe fn default_error_condition(this: LvalueRef<Const<Self>>) -> std_error_condition {
        let this = this.as_ptr() as *const std_error_code;
        return {
            let _code: i32 = (*this).value_;
            std_error_category::default_error_condition_virtual(
                LvalueRef::bind(&raw const (*(*this).category_)),
                _code,
            )
        };
    }
    pub unsafe fn message(this: LvalueRef<Const<Self>>, __return: *mut Vec<libc::c_char>) {
        let this = this.as_ptr() as *const std_error_code;
        {
            let _arg0: i32 = (*this).value_;
            std_error_category::message_virtual(
                LvalueRef::bind(&raw const (*(*this).category_)),
                __return,
                _arg0,
            )
        };
        return;
    }
    pub unsafe fn to_bool(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.as_ptr() as *const std_error_code;
        return ((*this).value_) != (0);
    }
}
impl Default for std_error_code {
    fn default() -> Self {
        unsafe {
            std_error_code {
                value_: 0,
                category_: ((system_category_38()).as_ptr() as *const std_error_category),
            }
        }
    }
}
pub unsafe fn make_error_condition_36(mut e: std_errc) -> std_error_condition {
    return {
        let mut __v: std_error_condition = ZeroInitialization::zero_init();
        std_error_condition::constructor_2(
            &raw mut __v,
            e as i32,
            LvalueRef::bind((generic_category_37()).as_ptr() as *const std_error_category),
        );
        __v
    };
}
pub unsafe fn operator_eq_39(
    a: LvalueRef<Const<std_error_condition>>,
    b: LvalueRef<Const<std_error_condition>>,
) -> bool {
    let a = a.as_ptr() as *const std_error_condition;
    let b = b.as_ptr() as *const std_error_condition;
    return ({
        let __object = &raw const (*((std_error_condition::category(LvalueRef::bind(
            &raw const (*a),
        )))
        .as_ptr() as *const std_error_category));
        let _other: *const std_error_category =
            (std_error_condition::category(LvalueRef::bind(&raw const (*b)))).as_ptr()
                as *const std_error_category;
        std_error_category::operator_eq(LvalueRef::bind(__object), LvalueRef::bind(_other))
    }) && ((std_error_condition::value(LvalueRef::bind(&raw const (*a))))
        == (std_error_condition::value(LvalueRef::bind(&raw const (*b)))));
}
impl std_error_category {
    pub unsafe fn default_error_condition(
        this: LvalueRef<Const<Self>>,
        mut code: i32,
    ) -> std_error_condition {
        let this = this.as_ptr() as *const std_error_category;
        return {
            let mut __v: std_error_condition = ZeroInitialization::zero_init();
            std_error_condition::constructor_2(&raw mut __v, code, LvalueRef::bind(&(*this)));
            __v
        };
    }
}
impl std_error_category {
    pub unsafe fn equivalent_8(
        this: LvalueRef<Const<Self>>,
        mut code: i32,
        condition: LvalueRef<Const<std_error_condition>>,
    ) -> bool {
        let this = this.as_ptr() as *const std_error_category;
        let condition = condition.as_ptr() as *const std_error_condition;
        return {
            temporary!(__tmp_2: std_error_condition = ZeroInitialization::zero_init());
            {
                temporary!(
                    __tmp_2 = std_error_category::default_error_condition_virtual(
                        LvalueRef::bind(this),
                        code,
                    )
                );
                operator_eq_39(LvalueRef::bind(&mut __tmp_2), LvalueRef::bind(condition))
            }
        };
    }
}
impl std_error_category {
    pub unsafe fn equivalent_9(
        this: LvalueRef<Const<Self>>,
        code: LvalueRef<Const<std_error_code>>,
        mut condition: i32,
    ) -> bool {
        let this = this.as_ptr() as *const std_error_category;
        let code = code.as_ptr() as *const std_error_code;
        return (std_error_category::operator_eq(
            LvalueRef::bind(&raw const (*this)),
            LvalueRef::bind(
                (std_error_code::category(LvalueRef::bind(&raw const (*code)))).as_ptr()
                    as *const std_error_category,
            ),
        )) && ((std_error_code::value(LvalueRef::bind(&raw const (*code)))) == (condition));
    }
}
#[repr(C)]
#[derive(TypeTraits, CppRecord, Destructible)]
#[virtual_delete]
pub struct std___cpp2rust_generic_category {
    pub __base: std_error_category,
}
impl std___cpp2rust_generic_category {
    const __VTABLE_0: std_error_category_VTable = std_error_category_VTable {
        __type: TypeInfo::of::<std___cpp2rust_generic_category>(c"St27__cpp2rust_generic_category"),
        __cast: |__this, __type| unsafe {
            let __p = derived_ptr!(__this, std___cpp2rust_generic_category, __base)
                as *mut std___cpp2rust_generic_category;
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<std___cpp2rust_generic_category>() {
                return __p.cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |__this| unsafe {
            let __p = derived_ptr!(__this, std___cpp2rust_generic_category, __base)
                as *mut std___cpp2rust_generic_category;
            ::std::mem::drop(Box::from_raw(__p));
        },
        __destroy: |__this| unsafe {
            let __p = derived_ptr!(__this, std___cpp2rust_generic_category, __base)
                as *mut std___cpp2rust_generic_category;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        name: |__this| unsafe {
            std___cpp2rust_generic_category::name(LvalueRef::bind(derived_ptr!(
                __this.as_ptr() as *const std_error_category,
                std___cpp2rust_generic_category,
                __base
            )
                as *const std___cpp2rust_generic_category))
        },
        message: |__this, __a0, __a1| unsafe {
            std___cpp2rust_generic_category::message(
                LvalueRef::bind(derived_ptr!(
                    __this.as_ptr() as *const std_error_category,
                    std___cpp2rust_generic_category,
                    __base
                ) as *const std___cpp2rust_generic_category),
                __a0,
                __a1,
            )
        },
        default_error_condition: |__this, __a0| unsafe {
            std_error_category::default_error_condition(
                LvalueRef::bind(__this.as_ptr() as *const std_error_category),
                __a0,
            )
        },
        equivalent_8: |__this, __a0, __a1| unsafe {
            std_error_category::equivalent_8(
                LvalueRef::bind(__this.as_ptr() as *const std_error_category),
                __a0,
                __a1,
            )
        },
        equivalent_9: |__this, __a0, __a1| unsafe {
            std_error_category::equivalent_9(
                LvalueRef::bind(__this.as_ptr() as *const std_error_category),
                __a0,
                __a1,
            )
        },
    };
    pub unsafe fn name_virtual(
        this: LvalueRef<Const<std___cpp2rust_generic_category>>,
    ) -> *const libc::c_char {
        std_error_category::name_virtual(LvalueRef::bind(base_ptr!(
            this.as_ptr() as *const std___cpp2rust_generic_category,
            __base
        ) as *const std_error_category))
    }
    pub unsafe fn message_virtual(
        this: LvalueRef<Const<std___cpp2rust_generic_category>>,
        __a0: *mut Vec<libc::c_char>,
        __a1: i32,
    ) {
        std_error_category::message_virtual(
            LvalueRef::bind(base_ptr!(
                this.as_ptr() as *const std___cpp2rust_generic_category,
                __base
            ) as *const std_error_category),
            __a0,
            __a1,
        )
    }
}
impl std___cpp2rust_generic_category {
    unsafe fn delete_virtual(__p: *mut std___cpp2rust_generic_category) {
        let __p = base_ptr!(__p, __base) as *mut std_error_category;
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl std___cpp2rust_generic_category {
    unsafe fn destroy_virtual(this: LvalueRef<std___cpp2rust_generic_category>) {
        let __p = this.as_ptr() as *mut std___cpp2rust_generic_category;
        let __p = base_ptr!(__p, __base) as *mut std_error_category;
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl std___cpp2rust_generic_category {
    pub unsafe fn name(this: LvalueRef<Const<Self>>) -> *const libc::c_char {
        let this = this.as_ptr() as *const std___cpp2rust_generic_category;
        return c"generic".as_ptr();
    }
    pub unsafe fn message(
        this: LvalueRef<Const<Self>>,
        __return: *mut Vec<libc::c_char>,
        mut code: i32,
    ) {
        let this = this.as_ptr() as *const std___cpp2rust_generic_category;
        __return.write({
            let mut __tmp_3 = { (libc::strerror(code)).cast_const() };
            std::slice::from_raw_parts(
                __tmp_3,
                (0..).take_while(|&i| *(__tmp_3).add(i) != 0).count() + 1,
            )
            .to_vec()
        });
        return;
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        std_error_category::constructor_1(&raw mut (*this).__base);
        (&raw mut (*this).__base.__vptr)
            .write(VPtr::new(&std___cpp2rust_generic_category::__VTABLE_0));
    }
}
#[repr(C)]
#[derive(TypeTraits, CppRecord, Destructible)]
#[virtual_delete]
pub struct std___cpp2rust_system_category {
    pub __base: std_error_category,
}
impl std___cpp2rust_system_category {
    const __VTABLE_0: std_error_category_VTable = std_error_category_VTable {
        __type: TypeInfo::of::<std___cpp2rust_system_category>(c"St26__cpp2rust_system_category"),
        __cast: |__this, __type| unsafe {
            let __p = derived_ptr!(__this, std___cpp2rust_system_category, __base)
                as *mut std___cpp2rust_system_category;
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<std___cpp2rust_system_category>() {
                return __p.cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |__this| unsafe {
            let __p = derived_ptr!(__this, std___cpp2rust_system_category, __base)
                as *mut std___cpp2rust_system_category;
            ::std::mem::drop(Box::from_raw(__p));
        },
        __destroy: |__this| unsafe {
            let __p = derived_ptr!(__this, std___cpp2rust_system_category, __base)
                as *mut std___cpp2rust_system_category;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        name: |__this| unsafe {
            std___cpp2rust_system_category::name(LvalueRef::bind(derived_ptr!(
                __this.as_ptr() as *const std_error_category,
                std___cpp2rust_system_category,
                __base
            )
                as *const std___cpp2rust_system_category))
        },
        message: |__this, __a0, __a1| unsafe {
            std___cpp2rust_system_category::message(
                LvalueRef::bind(derived_ptr!(
                    __this.as_ptr() as *const std_error_category,
                    std___cpp2rust_system_category,
                    __base
                ) as *const std___cpp2rust_system_category),
                __a0,
                __a1,
            )
        },
        default_error_condition: |__this, __a0| unsafe {
            std___cpp2rust_system_category::default_error_condition(
                LvalueRef::bind(derived_ptr!(
                    __this.as_ptr() as *const std_error_category,
                    std___cpp2rust_system_category,
                    __base
                ) as *const std___cpp2rust_system_category),
                __a0,
            )
        },
        equivalent_8: |__this, __a0, __a1| unsafe {
            std_error_category::equivalent_8(
                LvalueRef::bind(__this.as_ptr() as *const std_error_category),
                __a0,
                __a1,
            )
        },
        equivalent_9: |__this, __a0, __a1| unsafe {
            std_error_category::equivalent_9(
                LvalueRef::bind(__this.as_ptr() as *const std_error_category),
                __a0,
                __a1,
            )
        },
    };
    pub unsafe fn name_virtual(
        this: LvalueRef<Const<std___cpp2rust_system_category>>,
    ) -> *const libc::c_char {
        std_error_category::name_virtual(LvalueRef::bind(base_ptr!(
            this.as_ptr() as *const std___cpp2rust_system_category,
            __base
        ) as *const std_error_category))
    }
    pub unsafe fn message_virtual(
        this: LvalueRef<Const<std___cpp2rust_system_category>>,
        __a0: *mut Vec<libc::c_char>,
        __a1: i32,
    ) {
        std_error_category::message_virtual(
            LvalueRef::bind(base_ptr!(
                this.as_ptr() as *const std___cpp2rust_system_category,
                __base
            ) as *const std_error_category),
            __a0,
            __a1,
        )
    }
    pub unsafe fn default_error_condition_virtual(
        this: LvalueRef<Const<std___cpp2rust_system_category>>,
        __a0: i32,
    ) -> std_error_condition {
        std_error_category::default_error_condition_virtual(
            LvalueRef::bind(base_ptr!(
                this.as_ptr() as *const std___cpp2rust_system_category,
                __base
            ) as *const std_error_category),
            __a0,
        )
    }
}
impl std___cpp2rust_system_category {
    unsafe fn delete_virtual(__p: *mut std___cpp2rust_system_category) {
        let __p = base_ptr!(__p, __base) as *mut std_error_category;
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl std___cpp2rust_system_category {
    unsafe fn destroy_virtual(this: LvalueRef<std___cpp2rust_system_category>) {
        let __p = this.as_ptr() as *mut std___cpp2rust_system_category;
        let __p = base_ptr!(__p, __base) as *mut std_error_category;
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl std___cpp2rust_system_category {
    pub unsafe fn name(this: LvalueRef<Const<Self>>) -> *const libc::c_char {
        let this = this.as_ptr() as *const std___cpp2rust_system_category;
        return c"system".as_ptr();
    }
    pub unsafe fn message(
        this: LvalueRef<Const<Self>>,
        __return: *mut Vec<libc::c_char>,
        mut code: i32,
    ) {
        let this = this.as_ptr() as *const std___cpp2rust_system_category;
        __return.write({
            let mut __tmp_4 = { (libc::strerror(code)).cast_const() };
            std::slice::from_raw_parts(
                __tmp_4,
                (0..).take_while(|&i| *(__tmp_4).add(i) != 0).count() + 1,
            )
            .to_vec()
        });
        return;
    }
    pub unsafe fn default_error_condition(
        this: LvalueRef<Const<Self>>,
        mut code: i32,
    ) -> std_error_condition {
        let this = this.as_ptr() as *const std___cpp2rust_system_category;
        let mut known: bool = ((code) >= (0))
            && ((code) <= (libc::EHWPOISON))
            && ((code) != (41))
            && ((code) != (58));
        if known {
            return {
                let mut __v: std_error_condition = ZeroInitialization::zero_init();
                std_error_condition::constructor_2(
                    &raw mut __v,
                    code,
                    LvalueRef::bind((generic_category_37()).as_ptr() as *const std_error_category),
                );
                __v
            };
        }
        return {
            let mut __v: std_error_condition = ZeroInitialization::zero_init();
            std_error_condition::constructor_2(
                &raw mut __v,
                code,
                LvalueRef::bind(&(*this).__base),
            );
            __v
        };
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        std_error_category::constructor_1(&raw mut (*this).__base);
        (&raw mut (*this).__base.__vptr)
            .write(VPtr::new(&std___cpp2rust_system_category::__VTABLE_0));
    }
}
pub unsafe fn generic_category_37() -> LvalueRef<Const<std_error_category>> {
    std::cell::LazyCell::force(&*&raw const category_40);
    return LvalueRef::bind(&(*std::cell::LazyCell::force_mut(&mut *&raw mut category_40)).__base);
}
pub unsafe fn system_category_38() -> LvalueRef<Const<std_error_category>> {
    std::cell::LazyCell::force(&*&raw const category_41);
    return LvalueRef::bind(&(*std::cell::LazyCell::force_mut(&mut *&raw mut category_41)).__base);
}
static mut category_40: std::cell::LazyCell<std___cpp2rust_generic_category> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let __static: std___cpp2rust_generic_category = {
                let mut __v: std___cpp2rust_generic_category = ZeroInitialization::zero_init();
                std___cpp2rust_generic_category::constructor_1(&raw mut __v);
                __v
            };
            libcc2rs::register_static_destructor(|| {
                Destructible::destroy(ReferenceBinding::bind_lvalue(
                    std::cell::LazyCell::force_mut(&mut *&raw mut category_40),
                ))
            });
            __static
        }
    });
static mut category_41: std::cell::LazyCell<std___cpp2rust_system_category> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let __static: std___cpp2rust_system_category = {
                let mut __v: std___cpp2rust_system_category = ZeroInitialization::zero_init();
                std___cpp2rust_system_category::constructor_1(&raw mut __v);
                __v
            };
            libcc2rs::register_static_destructor(|| {
                Destructible::destroy(ReferenceBinding::bind_lvalue(
                    std::cell::LazyCell::force_mut(&mut *&raw mut category_41),
                ))
            });
            __static
        }
    });
impl combined {
    pub unsafe fn constructor_1_1(
        this: *mut Self,
        il: ParameterObject<CxxInitializerList<i32>>,
        args_1: RvalueRef<i32>,
        args_2: RvalueRef<i32>,
    ) {
        let il = il.as_ptr() as *mut CxxInitializerList<i32>;
        let args_1 = args_1.as_ptr() as *mut i32;
        let args_2 = args_2.as_ptr() as *mut i32;
        Constructor::construct(
            &raw mut (*this).v,
            ((&mut ((*il).clone())).bind_parameter_object(),),
        );
        std_tuple_int__int_::constructor_3_1(
            &raw mut (*this).t,
            RvalueRef::bind(args_1),
            RvalueRef::bind(args_2),
        );
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct combined {
    pub v: CxxVector<i32>,
    pub t: std_tuple_int__int_,
}
impl combined {
    pub unsafe fn constructor_4(this: *mut Self, _a0: RvalueRef<combined>) {
        let _a0 = _a0.as_ptr() as *mut combined;
        Constructor::construct(&raw mut (*this).v, ((&mut (*_a0).v).bind_rvalue(),));
        (&raw mut (*this).t).write((*_a0).t);
    }
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    object!(v, CxxVector<bool>, |v| Constructor::construct(
        v,
        (
            (&mut (CxxInitializerList::new(&mut ([true, false,]) as *const bool, 2)))
                .bind_parameter_object(),
        )
    ));
    let mut b: bool = true;
    _Bit_reference_std_swap_42((v).element(1_usize), LvalueRef::bind(&mut b));
    {
        match ({
            let mut __tmp_6 = { *((v).element(0_usize)) };
            {
                (*libcc2rs::cout_unsafe()).put(__tmp_6);
                &raw mut (*libcc2rs::cout_unsafe())
            }
        } as *mut Stream,)
        {
            (__tmp_5,) => {
                (*__tmp_5).put(*((v).element(1_usize)));
            }
        };
        {
            (*libcc2rs::cout_unsafe()).put(b);
        }
    };
    _Bit_reference_std_swap_43(LvalueRef::bind(&mut b), (v).element(0_usize));
    {
        {
            match ({
                let mut __tmp_8 = { *((v).element(0_usize)) };
                {
                    (*libcc2rs::cout_unsafe()).put(__tmp_8);
                    &raw mut (*libcc2rs::cout_unsafe())
                }
            } as *mut Stream,)
            {
                (__tmp_7,) => {
                    (*__tmp_7).put(*((v).element(1_usize)));
                }
            };
            {
                (*libcc2rs::cout_unsafe()).put(b);
            }
        };
        {
            (*libcc2rs::cout_unsafe()).put('\n' as libc::c_char);
        }
    };
    let mut a: std_any = <std_any>::default();
    let _dtor_a = DestroyGuard::new(&raw mut a);
    {
        temporary!(__tmp_10: [ i32 ; 3] = ZeroInitialization::zero_init());
        temporary!(__tmp_9: CxxInitializerList<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_11: i32 = ZeroInitialization::zero_init());
        temporary!(__tmp_12: i32 = ZeroInitialization::zero_init());
        {
            temporary!(
                __tmp_9 =
                    CxxInitializerList::new(temporary!(__tmp_10 = [1, 2, 3,]) as *const i32, 3)
            );
            temporary!(__tmp_11 = 4);
            temporary!(__tmp_12 = 5);
            std_any::emplace_12_struct_combined_int_int_int_void(
                LvalueRef::bind(&raw mut a),
                ParameterObject::bind(&mut __tmp_9),
                RvalueRef::bind(&mut __tmp_11),
                RvalueRef::bind(&mut __tmp_12),
            )
        }
    };
    let c: *mut combined = (any_cast_7(LvalueRef::bind(&mut a))).as_ptr() as *mut combined;
    {
        match ({
            (*libcc2rs::cout_unsafe()).put((((*c).v).size()) as u64);
            &raw mut (*libcc2rs::cout_unsafe())
        } as *mut Stream,)
        {
            (__tmp_13,) => {
                (*__tmp_13).put(*((get_34(LvalueRef::bind(&mut (*c).t))).as_ptr() as *mut i32));
            }
        };
        {
            (*libcc2rs::cout_unsafe()).put('\n' as libc::c_char);
        }
    };
    object!(d, std_any, |d| {
        temporary!(__tmp_14: i32 = ZeroInitialization::zero_init());
        temporary!(__tmp_15: i32 = ZeroInitialization::zero_init());
        {
            temporary!(__tmp_14 = 6);
            temporary!(__tmp_15 = 7);
            make_any_4(
                d,
                RvalueRef::bind(&mut __tmp_14),
                RvalueRef::bind(&mut __tmp_15),
            )
        }
    });
    {
        temporary!(__tmp_17: std_tuple_int__int_ = ZeroInitialization::zero_init());
        {
            {
                let mut __tmp_16 = {
                    *(({
                        temporary!(__tmp_17 = any_cast_8(LvalueRef::bind(&mut d),));
                        get_35(RvalueRef::bind(&mut __tmp_17))
                    })
                    .as_ptr() as *mut i32)
                };
                (*libcc2rs::cout_unsafe()).put(__tmp_16);
            };
            {
                (*libcc2rs::cout_unsafe()).put('\n' as libc::c_char);
            }
        }
    };
    let cat: *const std_error_category =
        (system_category_38()).as_ptr() as *const std_error_category;
    {
        temporary!(__tmp_20: std_error_condition = ZeroInitialization::zero_init());
        temporary!(__tmp_21: std_error_condition = ZeroInitialization::zero_init());
        temporary!(__tmp_22: std_error_condition = ZeroInitialization::zero_init());
        {
            match ({
                let mut __tmp_19 = {
                    {
                        let __object =
                            &raw const (*((std_error_condition::category(LvalueRef::bind(
                                &(*(temporary!(
                                    __tmp_20 = std_error_category::default_error_condition_virtual(
                                        LvalueRef::bind(&raw const (*cat)),
                                        -1_i32,
                                    )
                                ))),
                            )))
                            .as_ptr()
                                as *const std_error_category));
                        let _other: *const std_error_category = cat;
                        std_error_category::operator_eq(
                            LvalueRef::bind(__object),
                            LvalueRef::bind(_other),
                        )
                    }
                };
                {
                    (*libcc2rs::cout_unsafe()).put(__tmp_19);
                    &raw mut (*libcc2rs::cout_unsafe())
                }
            } as *mut Stream,)
            {
                (__tmp_18,) => {
                    (*__tmp_18).put({
                        temporary!(
                            __tmp_21 = std_error_category::default_error_condition_virtual(
                                LvalueRef::bind(&raw const (*cat)),
                                libc::EDOM,
                            )
                        );
                        temporary!(
                            __tmp_22,
                            std_error_condition::constructor_3_1(
                                &raw mut __tmp_22,
                                std_errc_argument_out_of_domain
                            )
                        );
                        operator_eq_39(
                            LvalueRef::bind(&mut __tmp_21),
                            LvalueRef::bind(&mut __tmp_22),
                        )
                    });
                }
            };
            {
                (*libcc2rs::cout_unsafe()).put('\n' as libc::c_char);
            }
        }
    };
    let mut text: [libc::c_char; 64] = [0 as libc::c_char; 64];
    {
        temporary!(__tmp_24: [ std_chars_format ; 2] = ZeroInitialization::zero_init());
        temporary!(__tmp_23: CxxInitializerList<std_chars_format> = ZeroInitialization::zero_init());
        let __range1: *mut CxxInitializerList<std_chars_format> = temporary!(
            __tmp_23 = CxxInitializerList::new(
                temporary!(__tmp_24 = [0_i32, std_chars_format_hex,]) as *const std_chars_format,
                2
            )
        );
        let mut __begin1: *const std_chars_format = (*__range1).begin();
        let mut __end1: *const std_chars_format = (*__range1).end();
        'loop_: for _ in Iterator::new(
            (&mut __begin1).bind_lvalue(),
            (&mut __end1).bind_lvalue_const(),
        ) {
            let mut f: std_chars_format = *__begin1;
            let mut r: std_to_chars_result = {
                let _first: *mut libc::c_char = text.as_mut_ptr();
                let _last: *mut libc::c_char = text.as_mut_ptr().offset((64) as isize);
                to_chars_24(_first, _last, 1e+05_f64, f)
            };
            {
                temporary!(__tmp_26: CxxAllocator<libc::c_char> = ZeroInitialization::zero_init());
                temporary!(__tmp_25: Vec<libc::c_char> = ZeroInitialization::zero_init());
                {
                    {
                        (*libcc2rs::cout_unsafe()).put_str(&string_bytes(
                            &(*temporary!(__tmp_25, {
                                temporary!(__tmp_26 = CxxAllocator::zero_init());
                                basic_string_construct_44(
                                    &raw mut __tmp_25,
                                    text.as_mut_ptr(),
                                    r.ptr,
                                    LvalueRef::bind(&mut __tmp_26),
                                )
                            })),
                        ));
                    };
                    {
                        (*libcc2rs::cout_unsafe()).put(' ' as libc::c_char);
                    }
                }
            };
            r = {
                let _first: *mut libc::c_char = text.as_mut_ptr();
                let _last: *mut libc::c_char = text.as_mut_ptr().offset((64) as isize);
                to_chars_25(_first, _last, 1.0625_f64, f, -2_i32)
            };
            {
                temporary!(__tmp_28: CxxAllocator<libc::c_char> = ZeroInitialization::zero_init());
                temporary!(__tmp_27: Vec<libc::c_char> = ZeroInitialization::zero_init());
                {
                    {
                        (*libcc2rs::cout_unsafe()).put_str(&string_bytes(
                            &(*temporary!(__tmp_27, {
                                temporary!(__tmp_28 = CxxAllocator::zero_init());
                                basic_string_construct_44(
                                    &raw mut __tmp_27,
                                    text.as_mut_ptr(),
                                    r.ptr,
                                    LvalueRef::bind(&mut __tmp_28),
                                )
                            })),
                        ));
                    };
                    {
                        (*libcc2rs::cout_unsafe()).put(' ' as libc::c_char);
                    }
                }
            };
            r = {
                let _first: *mut libc::c_char = text.as_mut_ptr();
                let _last: *mut libc::c_char = text.as_mut_ptr().offset((64) as isize);
                to_chars_23(_first, _last, 1.4e-40_f32, std_chars_format_hex, 3)
            };
            {
                temporary!(__tmp_30: CxxAllocator<libc::c_char> = ZeroInitialization::zero_init());
                temporary!(__tmp_29: Vec<libc::c_char> = ZeroInitialization::zero_init());
                {
                    {
                        (*libcc2rs::cout_unsafe()).put_str(&string_bytes(
                            &(*temporary!(__tmp_29, {
                                temporary!(__tmp_30 = CxxAllocator::zero_init());
                                basic_string_construct_44(
                                    &raw mut __tmp_29,
                                    text.as_mut_ptr(),
                                    r.ptr,
                                    LvalueRef::bind(&mut __tmp_30),
                                )
                            })),
                        ));
                    };
                    {
                        (*libcc2rs::cout_unsafe()).put('\n' as libc::c_char);
                    }
                }
            };
        }
    }
    libcc2rs::fesetround(2048);
    let mut x: f64 = 0_f64;
    let mut number: *const libc::c_char = c"0.1".as_ptr();
    {
        let _first: *const libc::c_char = number;
        let _last: *const libc::c_char = number.offset((3) as isize);
        from_chars_29(
            _first,
            _last,
            LvalueRef::bind(&mut x),
            std_chars_format_general,
        )
    };
    {
        (*libcc2rs::cout_unsafe()).put((libcc2rs::fegetround()) == (2048));
    };
    libcc2rs::fesetround(0);
    {
        {
            (*libcc2rs::cout_unsafe()).put((x) == (0.1_f64));
        };
        {
            (*libcc2rs::cout_unsafe()).put('\n' as libc::c_char);
        }
    };
    0
}
pub unsafe fn allocator_allocate_45(
    self_: LvalueRef<CxxAllocator<i32>>,
    mut n: usize,
    mut _a2: *const ::libc::c_void,
) -> *mut i32 {
    let self_ = self_.as_ptr() as *mut CxxAllocator<i32>;
    return <CxxAllocator<i32> as Cpp17Allocator>::allocate((self_).bind_lvalue(), n);
}
pub unsafe fn allocator_allocate_46(
    self_: LvalueRef<CxxAllocator<bool>>,
    mut n: usize,
    mut _a2: *const ::libc::c_void,
) -> *mut bool {
    let self_ = self_.as_ptr() as *mut CxxAllocator<bool>;
    return <CxxAllocator<bool> as Cpp17Allocator>::allocate((self_).bind_lvalue(), n);
}
pub unsafe fn allocator_max_size_47(_a0: LvalueRef<Const<CxxAllocator<i32>>>) -> usize {
    let _a0 = _a0.as_ptr() as *const CxxAllocator<i32>;
    return (((-1_i32 as usize) as usize).wrapping_div(2_usize) as u64)
        .wrapping_div(::std::mem::size_of::<i32>() as u64) as usize;
}
pub unsafe fn allocator_max_size_48(_a0: LvalueRef<Const<CxxAllocator<bool>>>) -> usize {
    let _a0 = _a0.as_ptr() as *const CxxAllocator<bool>;
    return (((-1_i32 as usize) as usize).wrapping_div(2_usize) as u64)
        .wrapping_div(::std::mem::size_of::<bool>() as u64) as usize;
}
pub unsafe fn allocator_construct_49(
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
pub unsafe fn allocator_construct_50(
    _a0: LvalueRef<CxxAllocator<bool>>,
    mut object: *mut bool,
    args: LvalueRef<Const<bool>>,
) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<bool>;
    let args = args.as_ptr() as *const bool;
    {
        let __p: *mut bool = (object as *mut ::libc::c_void).cast();
        (__p).write(*args);
        __p
    };
}
pub unsafe fn allocator_construct_51(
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
pub unsafe fn allocator_construct_52(
    _a0: LvalueRef<CxxAllocator<bool>>,
    mut object: *mut bool,
    args: RvalueRef<bool>,
) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<bool>;
    let args = args.as_ptr() as *mut bool;
    {
        let __p: *mut bool = (object as *mut ::libc::c_void).cast();
        (__p).write(*args);
        __p
    };
}
pub unsafe fn allocator_destroy_53(_a0: LvalueRef<CxxAllocator<i32>>, mut object: *mut i32) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<i32>;
}
pub unsafe fn allocator_destroy_54(_a0: LvalueRef<CxxAllocator<bool>>, mut object: *mut bool) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<bool>;
}
pub unsafe fn type_info_of_3(mut name: *const libc::c_char) -> LvalueRef<Const<std_type_info>> {
    if (name).is_null() {
        std::process::abort();
    }
    {
        let mut node: *mut Node_55 = *std::cell::LazyCell::force_mut(&mut *&raw mut first_56);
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
    (*std::cell::LazyCell::force_mut(&mut *&raw mut first_56)) = {
        let __p: *mut Node_55 = Box::leak(Box::new(<Node_55>::zero_init()));
        {
            std_type_info::constructor_1(&raw mut (*__p).info, name);
            (&raw mut (*__p).next).write(*std::cell::LazyCell::force_mut(&mut *&raw mut first_56));
        };
        __p
    };
    return LvalueRef::bind(&(*(*std::cell::LazyCell::force_mut(&mut *&raw mut first_56))).info);
}
pub unsafe fn allocator_operator_EqualEqual_57(
    _a0: LvalueRef<Const<CxxAllocator<i32>>>,
    _a1: LvalueRef<Const<CxxAllocator<i32>>>,
) -> bool {
    let _a0 = _a0.as_ptr() as *const CxxAllocator<i32>;
    let _a1 = _a1.as_ptr() as *const CxxAllocator<i32>;
    return true;
}
pub unsafe fn basic_string_construct_44(
    __return: *mut Vec<libc::c_char>,
    mut first: *mut libc::c_char,
    mut last: *mut libc::c_char,
    _a2: LvalueRef<Const<CxxAllocator<libc::c_char>>>,
) {
    let _a2 = _a2.as_ptr() as *const CxxAllocator<libc::c_char>;
    let mut string: Vec<libc::c_char> = vec![0];
    let _dtor_string = DestroyGuard::new(&raw mut string);
    'loop_: while (first) != (last) {
        'for_body: {
            {
                let mut __tmp_31 = { *first };
                (string).pop();
                (string).push(__tmp_31);
                (string).push(0)
            };
        }
        first.prefix_inc();
    }
    __return.write(std::mem::replace(&mut string, vec![0]));
    return;
}
pub unsafe fn _Bit_reference_std_swap_42(mut a: *mut bool, b: LvalueRef<bool>) {
    let b = b.as_ptr() as *mut bool;
    let mut old: bool = *(a);
    {
        *(a) = *b;
        a
    };
    (*b) = old;
}
pub unsafe fn _Bit_reference_std_swap_43(a: LvalueRef<bool>, mut b: *mut bool) {
    let a = a.as_ptr() as *mut bool;
    let mut old: bool = *a;
    (*a) = *(b);
    {
        *(b) = old;
        b
    };
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct Node_55 {
    pub info: std_type_info,
    pub next: *mut Node_55,
}
static mut first_56: std::cell::LazyCell<*mut Node_55> =
    std::cell::LazyCell::new(|| unsafe { std::ptr::null_mut() });
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const in_place_type_0);
    std::cell::LazyCell::force(&*&raw const value_1);
    std::cell::LazyCell::force(&*&raw const value_2);
}
