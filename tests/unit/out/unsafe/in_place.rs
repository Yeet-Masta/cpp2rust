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
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___any_construct {
    __empty: u8,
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
            if __type == ::std::any::TypeId::of::<std___any_value>() {
                return __p.cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |_| pure_virtual_call(),
        __destroy: |_| pure_virtual_call(),
        clone: |__this| pure_virtual_call(),
        type_: |__this| pure_virtual_call(),
    };
    pub unsafe fn clone_virtual(this: LvalueRef<Const<std___any_value>>) -> *mut std___any_value {
        let __f = (*(this.as_ptr() as *const std___any_value))
            .__vptr
            .get()
            .clone;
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
impl Polymorphic for std___any_value {
    unsafe fn dynamic_cast<__D: 'static>(__p: *mut std___any_value) -> *mut __D {
        if __p.is_null() {
            return ::std::ptr::null_mut();
        }
        let __p = (__p as *mut std___any_value);
        let __f = (*__p).__vptr.get().__cast;
        __f(__p, ::std::any::TypeId::of::<__D>()) as *mut __D
    }
}
impl std___any_value {
    unsafe fn delete_virtual(__p: *mut std___any_value) {
        let __p = (__p as *mut std___any_value);
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl std___any_value {
    unsafe fn destroy_virtual(this: LvalueRef<std___any_value>) {
        let __p = (this.as_ptr() as *mut std___any_value);
        let __p = (__p as *mut std___any_value);
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl std___any_value {
    pub unsafe fn constructor_2(this: *mut Self, _a0: LvalueRef<Const<std___any_value>>) {
        let _a0 = (_a0.as_ptr() as *const std___any_value);
        (&raw mut (*this).__vptr).write(VPtr::new(&std___any_value::__VTABLE_0));
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).__vptr).write(VPtr::new(&std___any_value::__VTABLE_0));
    }
}
impl Destructible for std___any_value {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut std___any_value);
        (&raw mut (*this).__vptr).write(VPtr::new(&std___any_value::__VTABLE_0));
    }
    unsafe fn delete_object(this: *mut Self) {
        Self::delete_virtual(this)
    }
}
impl std___any_holder_P_ {
    pub unsafe fn constructor_1_1(
        this: *mut Self,
        mut _a0: std___any_construct,
        args_1: RvalueRef<i32>,
        args_2: RvalueRef<i32>,
    ) {
        let args_1 = (args_1.as_ptr() as *mut i32);
        let args_2 = (args_2.as_ptr() as *mut i32);
        std___any_value::constructor_1(&raw mut (*this).__base);
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&std___any_holder_P_::__VTABLE_0));
        P::constructor_1(&raw mut (*this).value, (*args_1), (*args_2));
    }
}
impl std___any_holder_P_ {
    pub unsafe fn constructor_1_2(
        this: *mut Self,
        mut _a0: std___any_construct,
        args: LvalueRef<Const<P>>,
    ) {
        let args = (args.as_ptr() as *const P);
        std___any_value::constructor_1(&raw mut (*this).__base);
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&std___any_holder_P_::__VTABLE_0));
        (&raw mut (*this).value).write((*args));
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[virtual_delete]
#[memberwise(copy_assign, move_assign)]
pub struct std___any_holder_P_ {
    pub __base: std___any_value,
    pub value: P,
}
impl std___any_holder_P_ {
    const __VTABLE_0: std___any_value_VTable = std___any_value_VTable {
        __type: TypeInfo::of::<std___any_holder_P_>(c"St12__any_holderI1PE"),
        __cast: |__this, __type| unsafe {
            let __p =
                (derived_ptr!(__this, std___any_holder_P_, __base) as *mut std___any_holder_P_);
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<std___any_holder_P_>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<std___any_value>() {
                return (base_ptr!(__p, __base) as *mut std___any_value).cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |__this| unsafe {
            let __p =
                (derived_ptr!(__this, std___any_holder_P_, __base) as *mut std___any_holder_P_);
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
            ::std::mem::drop(Box::from_raw(__p));
        },
        __destroy: |__this| unsafe {
            let __p =
                (derived_ptr!(__this, std___any_holder_P_, __base) as *mut std___any_holder_P_);
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        clone: |__this| unsafe {
            std___any_holder_P_::clone(LvalueRef::bind(
                (derived_ptr!(
                    (__this.as_ptr() as *const std___any_value),
                    std___any_holder_P_,
                    __base
                ) as *const std___any_holder_P_),
            ))
        },
        type_: |__this| unsafe {
            std___any_holder_P_::type_(LvalueRef::bind(
                (derived_ptr!(
                    (__this.as_ptr() as *const std___any_value),
                    std___any_holder_P_,
                    __base
                ) as *const std___any_holder_P_),
            ))
        },
    };
    pub unsafe fn clone_virtual(
        this: LvalueRef<Const<std___any_holder_P_>>,
    ) -> *mut std___any_value {
        std___any_value::clone_virtual(LvalueRef::bind(
            (base_ptr!((this.as_ptr() as *const std___any_holder_P_), __base)
                as *const std___any_value),
        ))
    }
    pub unsafe fn type__virtual(
        this: LvalueRef<Const<std___any_holder_P_>>,
    ) -> LvalueRef<Const<std_type_info>> {
        std___any_value::type__virtual(LvalueRef::bind(
            (base_ptr!((this.as_ptr() as *const std___any_holder_P_), __base)
                as *const std___any_value),
        ))
    }
}
impl Upcast<std___any_value> for std___any_holder_P_ {
    unsafe fn upcast(__p: *mut std___any_holder_P_) -> *mut std___any_value {
        (base_ptr!(__p, __base) as *mut std___any_value)
    }
}
impl Downcast<std___any_holder_P_> for std___any_value {
    unsafe fn downcast(__p: *mut std___any_value) -> *mut std___any_holder_P_ {
        (derived_ptr!(__p, std___any_holder_P_, __base) as *mut std___any_holder_P_)
    }
}
impl Polymorphic for std___any_holder_P_ {
    unsafe fn dynamic_cast<__D: 'static>(__p: *mut std___any_holder_P_) -> *mut __D {
        if __p.is_null() {
            return ::std::ptr::null_mut();
        }
        let __p = (base_ptr!(__p, __base) as *mut std___any_value);
        let __f = (*__p).__vptr.get().__cast;
        __f(__p, ::std::any::TypeId::of::<__D>()) as *mut __D
    }
}
impl std___any_holder_P_ {
    unsafe fn delete_virtual(__p: *mut std___any_holder_P_) {
        let __p = (base_ptr!(__p, __base) as *mut std___any_value);
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl std___any_holder_P_ {
    unsafe fn destroy_virtual(this: LvalueRef<std___any_holder_P_>) {
        let __p = (this.as_ptr() as *mut std___any_holder_P_);
        let __p = (base_ptr!(__p, __base) as *mut std___any_value);
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl std___any_holder_P_ {
    pub unsafe fn clone(this: LvalueRef<Const<Self>>) -> *mut std___any_value {
        let this = (this.as_ptr() as *const std___any_holder_P_);
        return (base_ptr!(
            {
                let __p: *mut std___any_holder_P_ =
                    Box::leak(Box::new(<std___any_holder_P_>::zero_init()));
                std___any_holder_P_::constructor_1_2(
                    __p,
                    <std___any_construct>::default(),
                    LvalueRef::bind(&(*this).value),
                );
                __p
            },
            __base
        ) as *mut std___any_value);
    }
    pub unsafe fn type_(this: LvalueRef<Const<Self>>) -> LvalueRef<Const<std_type_info>> {
        let this = (this.as_ptr() as *const std___any_holder_P_);
        return LvalueRef::bind(
            ((type_info_of_0(c"1P".as_ptr())).as_ptr() as *const std_type_info),
        );
    }
    pub unsafe fn constructor_3(this: *mut Self, _a0: LvalueRef<Const<std___any_holder_P_>>) {
        let _a0 = (_a0.as_ptr() as *const std___any_holder_P_);
        std___any_value::constructor_2(&raw mut (*this).__base, LvalueRef::bind(&(*_a0).__base));
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&std___any_holder_P_::__VTABLE_0));
        (&raw mut (*this).value).write((*_a0).value);
    }
    pub unsafe fn constructor_4(this: *mut Self, _a0: RvalueRef<std___any_holder_P_>) {
        let _a0 = (_a0.as_ptr() as *mut std___any_holder_P_);
        std___any_value::constructor_2(
            &raw mut (*this).__base,
            LvalueRef::bind(&mut (*_a0).__base),
        );
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&std___any_holder_P_::__VTABLE_0));
        (&raw mut (*this).value).write((*_a0).value);
    }
}
impl std_any {
    pub unsafe fn constructor_5_1(
        this: *mut Self,
        mut _a0: Tag<P>,
        args_1: RvalueRef<i32>,
        args_2: RvalueRef<i32>,
    ) {
        let args_1 = (args_1.as_ptr() as *mut i32);
        let args_2 = (args_2.as_ptr() as *mut i32);
        (&raw mut (*this).value_).write(
            (base_ptr!(
                {
                    let __p: *mut std___any_holder_P_ =
                        Box::leak(Box::new(<std___any_holder_P_>::zero_init()));
                    std___any_holder_P_::constructor_1_1(
                        __p,
                        <std___any_construct>::default(),
                        RvalueRef::bind(args_1),
                        RvalueRef::bind(args_2),
                    );
                    __p
                },
                __base
            ) as *mut std___any_value),
        );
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
        let other = (other.as_ptr() as *const std_any);
        (&raw mut (*this).value_).write(if ((*other).value_).is_null() {
            std::ptr::null_mut()
        } else {
            std___any_value::clone_virtual(LvalueRef::bind(
                &raw const (*((*other).value_).cast_const()),
            ))
        });
    }
    pub unsafe fn constructor_3(this: *mut Self, other: RvalueRef<std_any>) {
        let other = (other.as_ptr() as *mut std_any);
        (&raw mut (*this).value_).write((*other).value_);
        (*other).value_ = std::ptr::null_mut();
    }
    pub unsafe fn reset(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut std_any);
        {
            let __p = (*this).value_;
            if !__p.is_null() {
                let __p = (__p as *mut std___any_value);
                let __f = (*__p).__vptr.get().__delete;
                __f(__p);
            }
        };
        (*this).value_ = std::ptr::null_mut();
    }
    pub unsafe fn swap(this: LvalueRef<Self>, other: LvalueRef<std_any>) {
        let this = (this.as_ptr() as *mut std_any);
        let other = (other.as_ptr() as *mut std_any);
        let mut value: *mut std___any_value = (*this).value_;
        (*this).value_ = (*other).value_;
        (*other).value_ = value;
    }
    pub unsafe fn has_value(this: LvalueRef<Const<Self>>) -> bool {
        let this = (this.as_ptr() as *const std_any);
        return !(((*this).value_).is_null());
    }
    pub unsafe fn type_(this: LvalueRef<Const<Self>>) -> LvalueRef<Const<std_type_info>> {
        let this = (this.as_ptr() as *const std_any);
        return LvalueRef::bind(if ((*this).value_).is_null() {
            ((type_info_of_0(c"v".as_ptr())).as_ptr() as *const std_type_info)
        } else {
            ((std___any_value::type__virtual(LvalueRef::bind(
                &raw const (*((*this).value_).cast_const()),
            )))
            .as_ptr() as *const std_type_info)
        });
    }
    pub unsafe fn __get_17_struct_P(this: LvalueRef<Const<Self>>) -> *mut P {
        let this = (this.as_ptr() as *const std_any);
        let mut holder: *mut std___any_holder_P_ = {
            let __p = (*this).value_;
            if __p.is_null() {
                std::ptr::null_mut()
            } else {
                let __p = (__p as *mut std___any_value);
                let __f = (*__p).__vptr.get().__cast;
                (__f(__p, ::std::any::TypeId::of::<std___any_holder_P_>())
                    as *mut std___any_holder_P_)
            }
        };
        return if (holder).is_null() {
            std::ptr::null_mut()
        } else {
            (&mut (*holder).value as *mut P)
        };
    }
}
impl Destructible for std_any {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut std_any);
        std_any::reset(LvalueRef::bind(this));
    }
}
impl CopyAssignable for std_any {
    unsafe fn copy_assign(
        this: LvalueRef<Self>,
        other: LvalueRef<Const<std_any>>,
    ) -> LvalueRef<std_any> {
        let this = (this.as_ptr() as *mut std_any);
        let other = (other.as_ptr() as *const std_any);
        object!(copy, std_any::constructor_2(LvalueRef::bind(other)));
        std_any::swap(LvalueRef::bind(this), LvalueRef::bind(&mut copy));
        return LvalueRef::bind(&mut (*this));
    }
}
impl MoveAssignable for std_any {
    unsafe fn move_assign(this: LvalueRef<Self>, other: RvalueRef<std_any>) -> LvalueRef<std_any> {
        let this = (this.as_ptr() as *mut std_any);
        let other = (other.as_ptr() as *mut std_any);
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
pub unsafe fn make_any_1(__return: *mut std_any, args_0: RvalueRef<i32>, args_1: RvalueRef<i32>) {
    let args_0 = (args_0.as_ptr() as *mut i32);
    let args_1 = (args_1.as_ptr() as *mut i32);
    std_any::constructor_5_1(
        __return,
        Tag::new(),
        RvalueRef::bind(args_0),
        RvalueRef::bind(args_1),
    );
    return;
}
pub unsafe fn any_cast_2(mut any: *mut std_any) -> *mut P {
    return if (any).is_null() {
        std::ptr::null_mut()
    } else {
        std_any::__get_17_struct_P(LvalueRef::bind(&raw const (*(any).cast_const())))
    };
}
pub unsafe fn any_cast_3(any: LvalueRef<std_any>) -> LvalueRef<P> {
    let any = (any.as_ptr() as *mut std_any);
    let mut value: *mut P = any_cast_2((any));
    if (value).is_null() {
        std::process::abort();
    }
    return LvalueRef::bind(&mut (*value));
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_nullopt_t {
    __empty: u8,
}
impl std_nullopt_t {
    pub unsafe fn constructor_1(this: *mut Self, mut _a0: i32) {
        (&raw mut (*this).__empty).write(0);
    }
}
impl std_optional_P_ {
    pub unsafe fn constructor_9_1(
        this: *mut Self,
        mut _a0: Tag<()>,
        args_1: RvalueRef<i32>,
        args_2: RvalueRef<i32>,
    ) {
        let args_1 = (args_1.as_ptr() as *mut i32);
        let args_2 = (args_2.as_ptr() as *mut i32);
        (&raw mut (*this).value_).write({
            let __p: *mut P = Box::leak(Box::new(<P>::zero_init()));
            P::constructor_1(__p, (*args_1), (*args_2));
            __p
        });
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord)]
pub struct std_optional_P_ {
    value_: *mut P,
}
impl std_optional_P_ {
    pub unsafe fn operator_arrow_24(this: LvalueRef<Self>) -> *mut P {
        let this = (this.as_ptr() as *mut std_optional_P_);
        return (*this).value_;
    }
}
impl Destructible for std_optional_P_ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut std_optional_P_);
        {
            let __p = (*this).value_;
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
pub struct std_cpp2rust_optional_unusable {
    __empty: u8,
}
impl std_cpp2rust_optional_unusable {}
impl std_optional_P_ {}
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
pub static mut variant_npos_4: libcc2rs::LazyStatic<usize> =
    libcc2rs::LazyStatic::new(|| unsafe { (-1_i32 as usize) });
impl std_variant_int__P_ {
    pub unsafe fn constructor_5_1(
        this: *mut Self,
        mut _a0: Tag<P>,
        args_1: RvalueRef<i32>,
        args_2: RvalueRef<i32>,
    ) {
        let args_1 = (args_1.as_ptr() as *mut i32);
        let args_2 = (args_2.as_ptr() as *mut i32);
        (&raw mut (*this).__all).write(<std___cpp2rust_alternatives_0__int__P_>::default());
        (&raw mut (*this).index_).write(__cpp2rust_index_among_5());
        (*((__cpp2rust_alternative_6(LvalueRef::bind(&mut (*this).__all.__base))).as_ptr()
            as *mut *mut P)) = {
            let __p: *mut P = Box::leak(Box::new(<P>::zero_init()));
            P::constructor_1(__p, (*args_1), (*args_2));
            __p
        };
    }
}
impl std_variant_int__P_ {
    pub unsafe fn constructor_7_2(
        this: *mut Self,
        mut _a0: Tag<()>,
        args_1: RvalueRef<i32>,
        args_2: RvalueRef<i32>,
    ) {
        let args_1 = (args_1.as_ptr() as *mut i32);
        let args_2 = (args_2.as_ptr() as *mut i32);
        (&raw mut (*this).__all).write(<std___cpp2rust_alternatives_0__int__P_>::default());
        (&raw mut (*this).index_).write((1_u64 as usize));
        (*((__cpp2rust_alternative_6(LvalueRef::bind(&mut (*this).__all.__base))).as_ptr()
            as *mut *mut P)) = {
            let __p: *mut P = Box::leak(Box::new(<P>::zero_init()));
            P::constructor_1(__p, (*args_1), (*args_2));
            __p
        };
    }
}
static mut __copies_7: libcc2rs::LazyStatic<bool> =
    libcc2rs::LazyStatic::new(|| unsafe { (true) && (true) });
static mut __moves_10: libcc2rs::LazyStatic<bool> =
    libcc2rs::LazyStatic::new(|| unsafe { (true) && (true) });
static mut __copy_assigns_13: libcc2rs::LazyStatic<bool> =
    libcc2rs::LazyStatic::new(|| unsafe { (true) && ((true) && (true)) });
static mut __move_assigns_16: libcc2rs::LazyStatic<bool> =
    libcc2rs::LazyStatic::new(|| unsafe { (true) && ((true) && (true)) });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord)]
pub struct std_variant_int__P_ {
    pub __all: std___cpp2rust_alternatives_0__int__P_,
    index_: usize,
}
impl std_variant_int__P_ {
    pub unsafe fn index(this: LvalueRef<Const<Self>>) -> usize {
        let this = (this.as_ptr() as *const std_variant_int__P_);
        return (*this).index_;
    }
    unsafe fn __destroy_20_0(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut std_variant_int__P_);
        {
            if (((*this).index_) == (0_u64 as usize)) {
                (*this).index_ = (18446744073709551615 as usize);
                {
                    let __p = (*((__cpp2rust_alternative_19(LvalueRef::bind(&mut (*this).__all)))
                        .as_ptr() as *mut *mut i32));
                    if !__p.is_null() {
                        ::std::mem::drop(Box::from_raw(__p))
                    }
                };
                (*((__cpp2rust_alternative_19(LvalueRef::bind(&mut (*this).__all))).as_ptr()
                    as *mut *mut i32)) = std::ptr::null_mut();
            } else {
                std_variant_int__P_::__destroy_20_1(LvalueRef::bind(this));
            }
        }
    }
    unsafe fn __destroy_20_1(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut std_variant_int__P_);
        {
            if (((*this).index_) == (1_u64 as usize)) {
                (*this).index_ = (18446744073709551615 as usize);
                {
                    let __p =
                        (*((__cpp2rust_alternative_6(LvalueRef::bind(&mut (*this).__all.__base)))
                            .as_ptr() as *mut *mut P));
                    if !__p.is_null() {
                        ::std::mem::drop(Box::from_raw(__p))
                    }
                };
                (*((__cpp2rust_alternative_6(LvalueRef::bind(&mut (*this).__all.__base))).as_ptr()
                    as *mut *mut P)) = std::ptr::null_mut();
            } else {
                std_variant_int__P_::__destroy_20_2(LvalueRef::bind(this));
            }
        }
    }
    unsafe fn __destroy_20_2(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut std_variant_int__P_);
        {}
    }
}
impl Destructible for std_variant_int__P_ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut std_variant_int__P_);
        std_variant_int__P_::__destroy_20_0(LvalueRef::bind(this));
    }
}
pub static mut __cpp2rust_count_20: libcc2rs::LazyStatic<usize> =
    libcc2rs::LazyStatic::new(|| unsafe {
        ((false as usize) as usize)
            .wrapping_add((((true as usize) as usize).wrapping_add(0_usize) as usize))
    });
pub unsafe fn __cpp2rust_index_among_5() -> usize {
    {
        return (1_usize).wrapping_add((__cpp2rust_index_among_23() as usize));
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_index_among_23() -> usize {
    {
        return 0_usize;
    }
    panic!("ub: non-void function does not return a value")
}
#[repr(C)]
#[derive(TypeTraits, CppRecord, Destructible, TriviallyDestructible)]
pub struct std___cpp2rust_alternatives_0__int__P_ {
    pub __base: std___cpp2rust_alternatives_1__P_,
    pub value: *mut i32,
}
impl Upcast<std___cpp2rust_alternatives_1__P_> for std___cpp2rust_alternatives_0__int__P_ {
    unsafe fn upcast(
        __p: *mut std___cpp2rust_alternatives_0__int__P_,
    ) -> *mut std___cpp2rust_alternatives_1__P_ {
        (base_ptr!(__p, __base) as *mut std___cpp2rust_alternatives_1__P_)
    }
}
impl Downcast<std___cpp2rust_alternatives_0__int__P_> for std___cpp2rust_alternatives_1__P_ {
    unsafe fn downcast(
        __p: *mut std___cpp2rust_alternatives_1__P_,
    ) -> *mut std___cpp2rust_alternatives_0__int__P_ {
        (derived_ptr!(__p, std___cpp2rust_alternatives_0__int__P_, __base)
            as *mut std___cpp2rust_alternatives_0__int__P_)
    }
}
impl Upcast<std___cpp2rust_alternatives_2_> for std___cpp2rust_alternatives_0__int__P_ {
    unsafe fn upcast(
        __p: *mut std___cpp2rust_alternatives_0__int__P_,
    ) -> *mut std___cpp2rust_alternatives_2_ {
        (base_ptr!(__p, __base.__base) as *mut std___cpp2rust_alternatives_2_)
    }
}
impl Downcast<std___cpp2rust_alternatives_0__int__P_> for std___cpp2rust_alternatives_2_ {
    unsafe fn downcast(
        __p: *mut std___cpp2rust_alternatives_2_,
    ) -> *mut std___cpp2rust_alternatives_0__int__P_ {
        (derived_ptr!(__p, std___cpp2rust_alternatives_0__int__P_, __base.__base)
            as *mut std___cpp2rust_alternatives_0__int__P_)
    }
}
impl std___cpp2rust_alternatives_0__int__P_ {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
}
impl Default for std___cpp2rust_alternatives_0__int__P_ {
    fn default() -> Self {
        unsafe {
            std___cpp2rust_alternatives_0__int__P_ {
                __base: <std___cpp2rust_alternatives_1__P_>::default(),
                value: std::ptr::null_mut(),
            }
        }
    }
}
#[repr(C)]
#[derive(TypeTraits, CppRecord, Destructible, TriviallyDestructible)]
pub struct std___cpp2rust_alternatives_1__P_ {
    pub __base: std___cpp2rust_alternatives_2_,
    pub value: *mut P,
}
impl Upcast<std___cpp2rust_alternatives_2_> for std___cpp2rust_alternatives_1__P_ {
    unsafe fn upcast(
        __p: *mut std___cpp2rust_alternatives_1__P_,
    ) -> *mut std___cpp2rust_alternatives_2_ {
        (base_ptr!(__p, __base) as *mut std___cpp2rust_alternatives_2_)
    }
}
impl Downcast<std___cpp2rust_alternatives_1__P_> for std___cpp2rust_alternatives_2_ {
    unsafe fn downcast(
        __p: *mut std___cpp2rust_alternatives_2_,
    ) -> *mut std___cpp2rust_alternatives_1__P_ {
        (derived_ptr!(__p, std___cpp2rust_alternatives_1__P_, __base)
            as *mut std___cpp2rust_alternatives_1__P_)
    }
}
impl std___cpp2rust_alternatives_1__P_ {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
}
impl Default for std___cpp2rust_alternatives_1__P_ {
    fn default() -> Self {
        unsafe {
            std___cpp2rust_alternatives_1__P_ {
                __base: <std___cpp2rust_alternatives_2_>::default(),
                value: std::ptr::null_mut(),
            }
        }
    }
}
#[repr(C)]
#[derive(TypeTraits, CppRecord, Destructible, TriviallyDestructible)]
pub struct std___cpp2rust_alternatives_2_ {
    __empty: u8,
}
impl std___cpp2rust_alternatives_2_ {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
}
impl Default for std___cpp2rust_alternatives_2_ {
    fn default() -> Self {
        unsafe { std___cpp2rust_alternatives_2_ { __empty: 0 } }
    }
}
pub unsafe fn __cpp2rust_alternative_6(
    all: LvalueRef<std___cpp2rust_alternatives_1__P_>,
) -> LvalueRef<*mut P> {
    let all = (all.as_ptr() as *mut std___cpp2rust_alternatives_1__P_);
    return LvalueRef::bind(&mut (*all).value);
}
pub unsafe fn __cpp2rust_alternative_19(
    all: LvalueRef<std___cpp2rust_alternatives_0__int__P_>,
) -> LvalueRef<*mut i32> {
    let all = (all.as_ptr() as *mut std___cpp2rust_alternatives_0__int__P_);
    return LvalueRef::bind(&mut (*all).value);
}
impl std_variant_int__P_ {}
impl std_variant_int__P_ {}
pub unsafe fn get_24(v: LvalueRef<std_variant_int__P_>) -> LvalueRef<P> {
    let v = (v.as_ptr() as *mut std_variant_int__P_);
    if ((std_variant_int__P_::index(LvalueRef::bind(&raw const (*v)))) != (1_u64 as usize)) {
        std::process::abort();
    }
    return LvalueRef::bind(
        &mut (*(*((__cpp2rust_alternative_6(LvalueRef::bind(&mut (*v).__all.__base))).as_ptr()
            as *mut *mut P))),
    );
}
pub unsafe fn get_25(v: LvalueRef<std_variant_int__P_>) -> LvalueRef<P> {
    let v = (v.as_ptr() as *mut std_variant_int__P_);
    return LvalueRef::bind(((get_24(LvalueRef::bind(v))).as_ptr() as *mut P));
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct P {
    pub x: i32,
    pub y: i32,
}
impl P {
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
    object!(o, (std_optional_P_), |o| {
        temporary!(__tmp_0: i32 = ZeroInitialization::zero_init());
        temporary!(__tmp_1: i32 = ZeroInitialization::zero_init());
        std_optional_P_::constructor_9_1(
            o,
            Tag::new(),
            RvalueRef::bind(temporary!(__tmp_0 = 1)),
            RvalueRef::bind(temporary!(__tmp_1 = 2)),
        )
    });
    object!(v, (std_variant_int__P_), |v| {
        temporary!(__tmp_2: i32 = ZeroInitialization::zero_init());
        temporary!(__tmp_3: i32 = ZeroInitialization::zero_init());
        std_variant_int__P_::constructor_5_1(
            v,
            Tag::new(),
            RvalueRef::bind(temporary!(__tmp_2 = 3)),
            RvalueRef::bind(temporary!(__tmp_3 = 4)),
        )
    });
    object!(w, (std_variant_int__P_), |w| {
        temporary!(__tmp_4: i32 = ZeroInitialization::zero_init());
        temporary!(__tmp_5: i32 = ZeroInitialization::zero_init());
        std_variant_int__P_::constructor_7_2(
            w,
            Tag::new(),
            RvalueRef::bind(temporary!(__tmp_4 = 5)),
            RvalueRef::bind(temporary!(__tmp_5 = 6)),
        )
    });
    object!(a, (std_any), |a| {
        temporary!(__tmp_6: i32 = ZeroInitialization::zero_init());
        temporary!(__tmp_7: i32 = ZeroInitialization::zero_init());
        std_any::constructor_5_1(
            a,
            Tag::new(),
            RvalueRef::bind(temporary!(__tmp_6 = 7)),
            RvalueRef::bind(temporary!(__tmp_7 = 8)),
        )
    });
    object!(b, (std_any), |b| {
        temporary!(__tmp_8: i32 = ZeroInitialization::zero_init());
        temporary!(__tmp_9: i32 = ZeroInitialization::zero_init());
        ({
            temporary!(__tmp_8 = 9);
            temporary!(__tmp_9 = 10);
            make_any_1(
                b,
                RvalueRef::bind(&mut __tmp_8),
                RvalueRef::bind(&mut __tmp_9),
            )
        })
    });
    libc::printf(
        c"%d %d %d %d %d\n".as_ptr() as *const libc::c_char,
        ((*std_optional_P_::operator_arrow_24(LvalueRef::bind(&raw mut o))).x),
        ((*((get_25(LvalueRef::bind(&mut v))).as_ptr() as *mut P)).y),
        ((*((get_24(LvalueRef::bind(&mut w))).as_ptr() as *mut P)).x),
        ((*((any_cast_3(LvalueRef::bind(&mut a))).as_ptr() as *mut P)).y),
        ((*any_cast_2((&mut b as *mut std_any))).x),
    );
    0
}
pub unsafe fn type_info_of_0(mut name: *const libc::c_char) -> LvalueRef<Const<std_type_info>> {
    if (name).is_null() {
        std::process::abort();
    }
    {
        let mut node: *mut Node_26 = (*libcc2rs::LazyStatic::get(&raw mut first_27));
        'loop_: while !((node).is_null()) {
            'for_body: {
                if ((libc::strcmp(
                    (std_type_info::name(LvalueRef::bind(&raw const (*node).info))),
                    (name),
                )) == (0))
                {
                    return LvalueRef::bind(&(*node).info);
                }
            }
            node = (*node).next;
        }
    }
    (*libcc2rs::LazyStatic::get(&raw mut first_27)) = {
        let __p: *mut Node_26 = Box::leak(Box::new(<Node_26>::zero_init()));
        {
            std_type_info::constructor_1(&raw mut (*__p).info, name);
            (&raw mut (*__p).next).write((*libcc2rs::LazyStatic::get(&raw mut first_27)));
        };
        __p
    };
    return LvalueRef::bind(&(*(*libcc2rs::LazyStatic::get(&raw mut first_27))).info);
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct Node_26 {
    pub info: std_type_info,
    pub next: *mut Node_26,
}
static mut first_27: libcc2rs::LazyStatic<*mut Node_26> =
    libcc2rs::LazyStatic::new(|| unsafe { std::ptr::null_mut() });
impl CopyAssignable for std_optional_P_ {
    unsafe fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        unreachable!("std_optional_P_::copy_assign is never defined")
    }
}
impl MoveAssignable for std_optional_P_ {
    unsafe fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!("std_optional_P_::move_assign is never defined")
    }
}
impl CopyAssignable for std_variant_int__P_ {
    unsafe fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        unreachable!("std_variant_int__P_::copy_assign is never defined")
    }
}
impl MoveAssignable for std_variant_int__P_ {
    unsafe fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!("std_variant_int__P_::move_assign is never defined")
    }
}
pub unsafe fn __cpp2rust_init_globals() {
    libcc2rs::LazyStatic::get(&raw mut variant_npos_4);
    libcc2rs::LazyStatic::get(&raw mut __copies_7);
    libcc2rs::LazyStatic::get(&raw mut __moves_10);
    libcc2rs::LazyStatic::get(&raw mut __copy_assigns_13);
    libcc2rs::LazyStatic::get(&raw mut __move_assigns_16);
    libcc2rs::LazyStatic::get(&raw mut __cpp2rust_count_20);
}
