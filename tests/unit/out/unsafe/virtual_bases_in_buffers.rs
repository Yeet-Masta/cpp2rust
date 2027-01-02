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
pub struct std_in_place_t {
    __empty: EmptyObject,
}
pub static mut in_place_0: std::cell::LazyCell<std_in_place_t> =
    std::cell::LazyCell::new(|| unsafe { <std_in_place_t>::default() });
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
pub struct std___any_tag_D_ {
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
impl std___any_holder_D_ {
    pub unsafe fn constructor_1_1(
        this: *mut Self,
        mut _a0: std___any_construct,
        args: RvalueRef<D>,
    ) {
        let args = args.as_ptr() as *mut D;
        std___any_value::constructor_1(&raw mut (*this).__base);
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&std___any_holder_D_::__VTABLE_0));
        D::constructor_3(&raw mut (*this).value, RvalueRef::bind(args));
    }
}
impl std___any_holder_D_ {
    pub unsafe fn constructor_1_2(
        this: *mut Self,
        mut _a0: std___any_construct,
        args: LvalueRef<Const<D>>,
    ) {
        let args = args.as_ptr() as *const D;
        std___any_value::constructor_1(&raw mut (*this).__base);
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&std___any_holder_D_::__VTABLE_0));
        D::constructor_2(&raw mut (*this).value, LvalueRef::bind(args));
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[virtual_delete]
#[memberwise(copy_assign, move_assign)]
pub struct std___any_holder_D_ {
    pub __base: std___any_value,
    pub value: D,
}
impl std___any_holder_D_ {
    const __VTABLE_0: std___any_value_VTable = std___any_value_VTable {
        __type: TypeInfo::of::<std___any_holder_D_>(c"St12__any_holderI1DE"),
        __cast: |__this, __type| unsafe {
            let __p = derived_ptr!(__this, std___any_holder_D_, __base) as *mut std___any_holder_D_;
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<std___any_holder_D_>() {
                return __p.cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |__this| unsafe {
            let __p = derived_ptr!(__this, std___any_holder_D_, __base) as *mut std___any_holder_D_;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
            ::std::mem::drop(Box::from_raw(__p));
        },
        __destroy: |__this| unsafe {
            let __p = derived_ptr!(__this, std___any_holder_D_, __base) as *mut std___any_holder_D_;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        clone: |__this| unsafe {
            std___any_holder_D_::clone(LvalueRef::bind(derived_ptr!(
                __this.as_ptr() as *const std___any_value,
                std___any_holder_D_,
                __base
            ) as *const std___any_holder_D_))
        },
        tag: |__this| unsafe {
            std___any_holder_D_::tag(LvalueRef::bind(derived_ptr!(
                __this.as_ptr() as *const std___any_value,
                std___any_holder_D_,
                __base
            ) as *const std___any_holder_D_))
        },
        type_: |__this| unsafe {
            std___any_holder_D_::type_(LvalueRef::bind(derived_ptr!(
                __this.as_ptr() as *const std___any_value,
                std___any_holder_D_,
                __base
            ) as *const std___any_holder_D_))
        },
    };
    pub unsafe fn clone_virtual(
        this: LvalueRef<Const<std___any_holder_D_>>,
    ) -> *mut std___any_value {
        std___any_value::clone_virtual(LvalueRef::bind(base_ptr!(
            this.as_ptr() as *const std___any_holder_D_,
            __base
        ) as *const std___any_value))
    }
    pub unsafe fn tag_virtual(this: LvalueRef<Const<std___any_holder_D_>>) -> *const libc::c_char {
        std___any_value::tag_virtual(LvalueRef::bind(base_ptr!(
            this.as_ptr() as *const std___any_holder_D_,
            __base
        ) as *const std___any_value))
    }
    pub unsafe fn type__virtual(
        this: LvalueRef<Const<std___any_holder_D_>>,
    ) -> LvalueRef<Const<std_type_info>> {
        std___any_value::type__virtual(LvalueRef::bind(base_ptr!(
            this.as_ptr() as *const std___any_holder_D_,
            __base
        ) as *const std___any_value))
    }
}
impl std___any_holder_D_ {
    unsafe fn delete_virtual(__p: *mut std___any_holder_D_) {
        let __p = base_ptr!(__p, __base) as *mut std___any_value;
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl std___any_holder_D_ {
    unsafe fn destroy_virtual(this: LvalueRef<std___any_holder_D_>) {
        let __p = this.as_ptr() as *mut std___any_holder_D_;
        let __p = base_ptr!(__p, __base) as *mut std___any_value;
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl std___any_holder_D_ {
    pub unsafe fn clone(this: LvalueRef<Const<Self>>) -> *mut std___any_value {
        let this = this.as_ptr() as *const std___any_holder_D_;
        return base_ptr!(
            {
                let __p: *mut std___any_holder_D_ =
                    Box::leak(Box::new(<std___any_holder_D_>::zero_init()));
                std___any_holder_D_::constructor_1_2(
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
        let this = this.as_ptr() as *const std___any_holder_D_;
        return &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut value_3))
            as *const libc::c_char;
    }
    pub unsafe fn type_(this: LvalueRef<Const<Self>>) -> LvalueRef<Const<std_type_info>> {
        let this = this.as_ptr() as *const std___any_holder_D_;
        return LvalueRef::bind((type_info_of_4(c"1D".as_ptr())).as_ptr() as *const std_type_info);
    }
    pub unsafe fn constructor_3(this: *mut Self, _a0: LvalueRef<Const<std___any_holder_D_>>) {
        let _a0 = _a0.as_ptr() as *const std___any_holder_D_;
        std___any_value::constructor_2(&raw mut (*this).__base, LvalueRef::bind(&(*_a0).__base));
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&std___any_holder_D_::__VTABLE_0));
        D::constructor_2(&raw mut (*this).value, LvalueRef::bind(&(*_a0).value));
    }
    pub unsafe fn constructor_4(this: *mut Self, _a0: RvalueRef<std___any_holder_D_>) {
        let _a0 = _a0.as_ptr() as *mut std___any_holder_D_;
        std___any_value::constructor_2(
            &raw mut (*this).__base,
            LvalueRef::bind(&mut (*_a0).__base),
        );
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&std___any_holder_D_::__VTABLE_0));
        D::constructor_3(&raw mut (*this).value, RvalueRef::bind(&mut (*_a0).value));
    }
}
impl std_any {
    pub unsafe fn constructor_4_1(this: *mut Self, value: RvalueRef<D>) {
        let value = value.as_ptr() as *mut D;
        (&raw mut (*this).value_).write(base_ptr!(
            {
                let __p: *mut std___any_holder_D_ =
                    Box::leak(Box::new(<std___any_holder_D_>::zero_init()));
                std___any_holder_D_::constructor_1_1(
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
    pub unsafe fn type_(this: LvalueRef<Const<Self>>) -> LvalueRef<Const<std_type_info>> {
        let this = this.as_ptr() as *const std_any;
        return LvalueRef::bind(if ((*this).value_).is_null() {
            (type_info_of_4(c"v".as_ptr())).as_ptr() as *const std_type_info
        } else {
            (std___any_value::type__virtual(LvalueRef::bind(
                &raw const (*((*this).value_).cast_const()),
            )))
            .as_ptr() as *const std_type_info
        });
    }
    pub unsafe fn __get_17_struct_D(this: LvalueRef<Const<Self>>) -> *mut D {
        let this = this.as_ptr() as *const std_any;
        {
            if (!(((*this).value_).is_null()))
                && ((std___any_value::tag_virtual(LvalueRef::bind(
                    &raw const (*((*this).value_).cast_const()),
                ))) == (&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut value_3))
                    as *const libc::c_char))
            {
                return &mut (*(derived_ptr!((*this).value_, std___any_holder_D_, __base)
                    as *mut std___any_holder_D_))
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
pub unsafe fn any_cast_5(mut any: *mut std_any) -> *mut D {
    return if (any).is_null() {
        std::ptr::null_mut()
    } else {
        std_any::__get_17_struct_D(LvalueRef::bind(&raw const (*(any).cast_const())))
    };
}
pub unsafe fn any_cast_6(any: LvalueRef<std_any>) -> LvalueRef<D> {
    let any = any.as_ptr() as *mut std_any;
    let mut value: *mut D = any_cast_5(any);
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
    __empty: EmptyObject,
}
impl std_nullopt_t {
    pub unsafe fn constructor_1(this: *mut Self, mut _a0: i32) {}
}
impl std_optional_D_ {
    pub unsafe fn constructor_9_1(this: *mut Self, mut _a0: std_in_place_t) {
        std_cpp2rust_optional_storage_D__false_::constructor_2_1(
            &raw mut (*this).__base,
            *std::cell::LazyCell::force_mut(&mut *&raw mut in_place_0),
        );
    }
}
static mut trivial__8: std::cell::LazyCell<bool> = std::cell::LazyCell::new(|| unsafe { false });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible)]
pub struct std_optional_D_ {
    pub __base: std_cpp2rust_optional_storage_D__false_,
}
impl std_optional_D_ {
    pub unsafe fn operator_arrow_23(this: LvalueRef<Self>) -> *mut D {
        let this = this.as_ptr() as *mut std_optional_D_;
        return &raw mut (*(&raw const (*this).__base.anon_7.value_)
            .cast_mut()
            .cast::<D>());
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_cpp2rust_optional_unusable_true_ {
    __empty: EmptyObject,
}
impl std_cpp2rust_optional_unusable_true_ {}
pub static mut cpp2rust_is_trivial_optional_9: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { (false) && (false) && (false) && (false) && (false) });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_cpp2rust_invoke_t {
    __empty: EmptyObject,
}
impl std_cpp2rust_optional_storage_D__false_ {
    pub unsafe fn constructor_2_1(this: *mut Self, mut _a0: std_in_place_t) {
        (&raw mut (*this).anon_7).write(unsafe { std::mem::zeroed() });
        D::constructor_1(
            (&raw const (*(&raw mut (*this).anon_7)).value_)
                .cast_mut()
                .cast::<D>(),
        );
        (&raw mut (*this).has_value_).write(true);
    }
}
#[repr(C)]
#[derive(TypeTraits, CppRecord, Destructible)]
pub union anon_7 {
    pub none_: libc::c_char,
    pub value_: ::std::mem::ManuallyDrop<D>,
}
impl Default for anon_7 {
    fn default() -> Self {
        unsafe { std::mem::zeroed() }
    }
}
#[repr(C)]
#[derive(TypeTraits, CppRecord)]
pub struct std_cpp2rust_optional_storage_D__false_ {
    pub anon_7: anon_7,
    pub has_value_: bool,
}
impl std_cpp2rust_optional_storage_D__false_ {}
impl Destructible for std_cpp2rust_optional_storage_D__false_ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std_cpp2rust_optional_storage_D__false_;
        if (*this).has_value_ {
            D::destroy_virtual(LvalueRef::bind(
                &raw mut (*(&raw const (*this).anon_7.value_).cast_mut().cast::<D>()),
            ));
        }
        Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).anon_7));
    }
}
impl std_optional_D_ {}
pub static mut variant_npos_15: std::cell::LazyCell<usize> =
    std::cell::LazyCell::new(|| unsafe { -1_i32 as usize });
impl std_variant_int__NV_ {
    pub unsafe fn constructor_4_1(this: *mut Self, value: RvalueRef<NV>) {
        let value = value.as_ptr() as *mut NV;
        std___cpp2rust_variant_storage_true__int__NV_::constructor_2_1(
            &raw mut (*this).__base,
            *std::cell::LazyCell::force_mut(&mut *&raw mut in_place_index_2),
            RvalueRef::bind(value),
        );
    }
}
static mut __trivial_16: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { (true) && (false) });
static mut __copies_19: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { (true) && (true) });
static mut __moves_22: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { (true) && (true) });
static mut __copy_assigns_25: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { (true) && ((true) && (true)) });
static mut __move_assigns_28: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { (true) && ((true) && (true)) });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, TriviallyDestructible)]
pub struct std_variant_int__NV_ {
    pub __base: std___cpp2rust_variant_storage_true__int__NV_,
}
impl std_variant_int__NV_ {
    pub unsafe fn valueless_by_exception(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.as_ptr() as *const std_variant_int__NV_;
        return ((*this).__base.__index as i32) == (((18446744073709551615 as usize) as u8) as i32);
    }
    pub unsafe fn index(this: LvalueRef<Const<Self>>) -> usize {
        let this = this.as_ptr() as *const std_variant_int__NV_;
        return if std_variant_int__NV_::valueless_by_exception(LvalueRef::bind(this)) {
            18446744073709551615 as usize
        } else {
            (*this).__base.__index as usize
        };
    }
}
pub static mut __cpp2rust_is_trivial_alternative_18: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { (false) && (false) && (false) && (false) && (true) });
pub static mut __cpp2rust_is_trivial_alternative_17: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { (true) && (true) && (true) && (true) && (true) });
impl std___cpp2rust_union_true__int__NV_ {
    pub unsafe fn construct_1(
        this: *mut Self,
        mut _a0: std_in_place_index_t_1_,
        args: RvalueRef<NV>,
    ) {
        let args = args.as_ptr() as *mut NV;
        this.write(unsafe { std::mem::zeroed() });
        std___cpp2rust_union_true__NV_::construct_1(
            (&raw const (*this).rest)
                .cast_mut()
                .cast::<std___cpp2rust_union_true__NV_>(),
            *std::cell::LazyCell::force_mut(&mut *&raw mut in_place_index_1),
            RvalueRef::bind(args),
        );
    }
}
#[repr(C)]
#[derive(TypeTraits, CppRecord, Destructible, TriviallyDestructible)]
pub union std___cpp2rust_union_true__int__NV_ {
    pub none: libc::c_char,
    pub first: i32,
    pub rest: ::std::mem::ManuallyDrop<std___cpp2rust_union_true__NV_>,
}
impl std___cpp2rust_union_true__int__NV_ {}
impl std___cpp2rust_union_true__NV_ {
    pub unsafe fn construct_1(
        this: *mut Self,
        mut _a0: std_in_place_index_t_0_,
        args: RvalueRef<NV>,
    ) {
        let args = args.as_ptr() as *mut NV;
        this.write(unsafe { std::mem::zeroed() });
        NV::constructor_3(
            (&raw const (*this).first).cast_mut().cast::<NV>(),
            RvalueRef::bind(args),
        );
    }
}
#[repr(C)]
#[derive(TypeTraits, CppRecord, Destructible, TriviallyDestructible)]
pub union std___cpp2rust_union_true__NV_ {
    pub none: libc::c_char,
    pub first: ::std::mem::ManuallyDrop<NV>,
    pub rest: std___cpp2rust_union_true_,
}
impl std___cpp2rust_union_true__NV_ {}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub union std___cpp2rust_union_true_ {
    __empty: u8,
}
pub unsafe fn __cpp2rust_alternative_41(
    all: LvalueRef<std___cpp2rust_union_true__int__NV_>,
) -> LvalueRef<NV> {
    let all = all.as_ptr() as *mut std___cpp2rust_union_true__int__NV_;
    {
        return LvalueRef::bind(
            (__cpp2rust_alternative_42(LvalueRef::bind(
                &mut (*(&raw const (*all).rest)
                    .cast_mut()
                    .cast::<std___cpp2rust_union_true__NV_>()),
            )))
            .as_ptr() as *mut NV,
        );
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_alternative_42(
    all: LvalueRef<std___cpp2rust_union_true__NV_>,
) -> LvalueRef<NV> {
    let all = all.as_ptr() as *mut std___cpp2rust_union_true__NV_;
    {
        return LvalueRef::bind(&mut (*(&raw const (*all).first).cast_mut().cast::<NV>()));
    }
    panic!("ub: non-void function does not return a value")
}
impl std___cpp2rust_variant_storage_true__int__NV_ {
    pub unsafe fn constructor_2_1(
        this: *mut Self,
        mut index: std_in_place_index_t_1_,
        args: RvalueRef<NV>,
    ) {
        let args = args.as_ptr() as *mut NV;
        std___cpp2rust_union_true__int__NV_::construct_1(
            &raw mut (*this).__all,
            index,
            RvalueRef::bind(args),
        );
        (&raw mut (*this).__index).write(1_u64 as u8);
    }
}
#[repr(C)]
#[derive(TypeTraits, CppRecord, Destructible, TriviallyDestructible)]
pub struct std___cpp2rust_variant_storage_true__int__NV_ {
    pub __all: std___cpp2rust_union_true__int__NV_,
    pub __index: u8,
}
impl std___cpp2rust_variant_storage_true__int__NV_ {}
impl std_variant_int__NV_ {}
pub unsafe fn get_43(v: LvalueRef<std_variant_int__NV_>) -> LvalueRef<NV> {
    let v = v.as_ptr() as *mut std_variant_int__NV_;
    if (std_variant_int__NV_::index(LvalueRef::bind(&raw const (*v)))) != (1_u64 as usize) {
        std::process::abort();
    }
    return LvalueRef::bind(
        (__cpp2rust_alternative_41(LvalueRef::bind(&mut (*v).__base.__all))).as_ptr() as *mut NV,
    );
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
pub struct V {
    pub __vptr: VPtr<V_VTable>,
    pub v: i32,
}
pub struct V_VTable {
    pub __type: TypeInfo,
    pub __cast: unsafe fn(*mut V, ::std::any::TypeId) -> *mut (),
    pub __delete: unsafe fn(*mut V),
    pub __destroy: unsafe fn(*mut V),
    pub id: unsafe fn(LvalueRef<V>) -> i32,
}
impl V {
    const __VTABLE_0: V_VTable = V_VTable {
        __type: TypeInfo::of::<V>(c"1V"),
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
        id: |__this| unsafe { V::id(LvalueRef::bind(__this.as_ptr() as *mut V)) },
    };
    pub unsafe fn id_virtual(this: LvalueRef<V>) -> i32 {
        let __f = (*(this.as_ptr() as *mut V)).__vptr.get().id;
        __f(this)
    }
}
impl V {
    unsafe fn delete_virtual(__p: *mut V) {
        let __p = __p as *mut V;
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl V {
    unsafe fn destroy_virtual(this: LvalueRef<V>) {
        let __p = this.as_ptr() as *mut V;
        let __p = __p as *mut V;
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl V {
    pub unsafe fn id(this: LvalueRef<Self>) -> i32 {
        let this = this.as_ptr() as *mut V;
        return 0;
    }
    pub unsafe fn constructor_2(this: *mut Self, _a0: LvalueRef<Const<V>>) {
        let _a0 = _a0.as_ptr() as *const V;
        (&raw mut (*this).__vptr).write(VPtr::new(&V::__VTABLE_0));
        (&raw mut (*this).v).write((*_a0).v);
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).__vptr).write(VPtr::new(&V::__VTABLE_0));
        (&raw mut (*this).v).write(1);
    }
}
impl Destructible for V {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut V;
        (&raw mut (*this).__vptr).write(VPtr::new(&V::__VTABLE_0));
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
pub struct A {
    #[not_assigned]
    pub __vbase_ptr: *mut V,
    pub __vbase: VirtualBase<V>,
    pub a: i32,
}
impl A {
    const __VTABLE_0: V_VTable = V_VTable {
        __type: TypeInfo::of::<A>(c"1A"),
        __cast: |__this, __type| unsafe {
            let __p = VirtualBase::<V>::owner(__this as *mut _) as *mut A;
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<A>() {
                return __p.cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |__this| unsafe {
            let __p = VirtualBase::<V>::owner(__this as *mut _) as *mut A;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
            ::std::mem::drop(Box::from_raw(__p));
        },
        __destroy: |__this| unsafe {
            let __p = VirtualBase::<V>::owner(__this as *mut _) as *mut A;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        id: |__this| unsafe {
            A::id(LvalueRef::bind(
                VirtualBase::<V>::owner((__this.as_ptr() as *mut V) as *mut _) as *mut A,
            ))
        },
    };
    pub unsafe fn id_virtual(this: LvalueRef<A>) -> i32 {
        V::id_virtual(LvalueRef::bind(
            virtual_base_ptr!(this.as_ptr() as *mut A, __vbase_ptr) as *mut V,
        ))
    }
}
impl A {
    unsafe fn delete_virtual(__p: *mut A) {
        let __p = virtual_base_ptr!(__p, __vbase_ptr) as *mut V;
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl A {
    unsafe fn destroy_virtual(this: LvalueRef<A>) {
        let __p = this.as_ptr() as *mut A;
        let __p = virtual_base_ptr!(__p, __vbase_ptr) as *mut V;
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl A {
    pub unsafe fn id(this: LvalueRef<Self>) -> i32 {
        let this = this.as_ptr() as *mut A;
        return 1;
    }
    pub unsafe fn constructor_2(this: *mut Self, _a0: LvalueRef<Const<A>>) {
        Self::constructor_2_base(this, true, _a0)
    }
    pub unsafe fn constructor_2_base(this: *mut Self, __complete: bool, _a0: LvalueRef<Const<A>>) {
        let _a0 = _a0.as_ptr() as *const A;
        (&raw mut (*this).__vbase_ptr).write(VirtualBase::init(
            &raw mut (*this).__vbase,
            __complete,
            (*this).__vbase_ptr,
        ));
        if __complete {
            V::constructor_2((*this).__vbase_ptr, LvalueRef::bind((*_a0).__vbase_ptr));
        }
        VirtualBase::set_owner((*this).__vbase_ptr, this);
        (&raw mut (*(*this).__vbase_ptr).__vptr).write(VPtr::new(&A::__VTABLE_0));
        (&raw mut (*this).a).write((*_a0).a);
    }
    pub unsafe fn constructor_3(this: *mut Self, _a0: RvalueRef<A>) {
        Self::constructor_3_base(this, true, _a0)
    }
    pub unsafe fn constructor_3_base(this: *mut Self, __complete: bool, _a0: RvalueRef<A>) {
        let _a0 = _a0.as_ptr() as *mut A;
        (&raw mut (*this).__vbase_ptr).write(VirtualBase::init(
            &raw mut (*this).__vbase,
            __complete,
            (*this).__vbase_ptr,
        ));
        if __complete {
            V::constructor_2((*this).__vbase_ptr, LvalueRef::bind((*_a0).__vbase_ptr));
        }
        VirtualBase::set_owner((*this).__vbase_ptr, this);
        (&raw mut (*(*this).__vbase_ptr).__vptr).write(VPtr::new(&A::__VTABLE_0));
        (&raw mut (*this).a).write((*_a0).a);
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        Self::constructor_1_base(this, true)
    }
    pub unsafe fn constructor_1_base(this: *mut Self, __complete: bool) {
        (&raw mut (*this).__vbase_ptr).write(VirtualBase::init(
            &raw mut (*this).__vbase,
            __complete,
            (*this).__vbase_ptr,
        ));
        if __complete {
            V::constructor_1((*this).__vbase_ptr);
        }
        VirtualBase::set_owner((*this).__vbase_ptr, this);
        (&raw mut (*(*this).__vbase_ptr).__vptr).write(VPtr::new(&A::__VTABLE_0));
        (&raw mut (*this).a).write(2);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[virtual_delete]
#[memberwise(copy_assign, move_assign)]
pub struct B {
    #[not_assigned]
    pub __vbase_ptr: *mut V,
    pub __vbase: VirtualBase<V>,
    pub b: i32,
}
impl B {
    const __VTABLE_0: V_VTable = V_VTable {
        __type: TypeInfo::of::<B>(c"1B"),
        __cast: |__this, __type| unsafe {
            let __p = VirtualBase::<V>::owner(__this as *mut _) as *mut B;
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<B>() {
                return __p.cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |__this| unsafe {
            let __p = VirtualBase::<V>::owner(__this as *mut _) as *mut B;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
            ::std::mem::drop(Box::from_raw(__p));
        },
        __destroy: |__this| unsafe {
            let __p = VirtualBase::<V>::owner(__this as *mut _) as *mut B;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        id: |__this| unsafe {
            V::id(LvalueRef::bind(virtual_base_ptr!(
                VirtualBase::<V>::owner((__this.as_ptr() as *mut V) as *mut _) as *mut B,
                __vbase_ptr
            ) as *mut V))
        },
    };
}
impl B {
    unsafe fn delete_virtual(__p: *mut B) {
        let __p = virtual_base_ptr!(__p, __vbase_ptr) as *mut V;
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl B {
    unsafe fn destroy_virtual(this: LvalueRef<B>) {
        let __p = this.as_ptr() as *mut B;
        let __p = virtual_base_ptr!(__p, __vbase_ptr) as *mut V;
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl B {
    pub unsafe fn constructor_2(this: *mut Self, _a0: LvalueRef<Const<B>>) {
        Self::constructor_2_base(this, true, _a0)
    }
    pub unsafe fn constructor_2_base(this: *mut Self, __complete: bool, _a0: LvalueRef<Const<B>>) {
        let _a0 = _a0.as_ptr() as *const B;
        (&raw mut (*this).__vbase_ptr).write(VirtualBase::init(
            &raw mut (*this).__vbase,
            __complete,
            (*this).__vbase_ptr,
        ));
        if __complete {
            V::constructor_2((*this).__vbase_ptr, LvalueRef::bind((*_a0).__vbase_ptr));
        }
        VirtualBase::set_owner((*this).__vbase_ptr, this);
        (&raw mut (*(*this).__vbase_ptr).__vptr).write(VPtr::new(&B::__VTABLE_0));
        (&raw mut (*this).b).write((*_a0).b);
    }
    pub unsafe fn constructor_3(this: *mut Self, _a0: RvalueRef<B>) {
        Self::constructor_3_base(this, true, _a0)
    }
    pub unsafe fn constructor_3_base(this: *mut Self, __complete: bool, _a0: RvalueRef<B>) {
        let _a0 = _a0.as_ptr() as *mut B;
        (&raw mut (*this).__vbase_ptr).write(VirtualBase::init(
            &raw mut (*this).__vbase,
            __complete,
            (*this).__vbase_ptr,
        ));
        if __complete {
            V::constructor_2((*this).__vbase_ptr, LvalueRef::bind((*_a0).__vbase_ptr));
        }
        VirtualBase::set_owner((*this).__vbase_ptr, this);
        (&raw mut (*(*this).__vbase_ptr).__vptr).write(VPtr::new(&B::__VTABLE_0));
        (&raw mut (*this).b).write((*_a0).b);
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        Self::constructor_1_base(this, true)
    }
    pub unsafe fn constructor_1_base(this: *mut Self, __complete: bool) {
        (&raw mut (*this).__vbase_ptr).write(VirtualBase::init(
            &raw mut (*this).__vbase,
            __complete,
            (*this).__vbase_ptr,
        ));
        if __complete {
            V::constructor_1((*this).__vbase_ptr);
        }
        VirtualBase::set_owner((*this).__vbase_ptr, this);
        (&raw mut (*(*this).__vbase_ptr).__vptr).write(VPtr::new(&B::__VTABLE_0));
        (&raw mut (*this).b).write(3);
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
    #[not_assigned]
    pub __vbase_ptr: *mut V,
    #[not_assigned]
    pub __vbase: VirtualBase<V>,
    pub __base: A,
    pub __base_1: B,
    pub d: i32,
}
impl D {
    const __VTABLE_0: V_VTable = V_VTable {
        __type: TypeInfo::of::<D>(c"1D"),
        __cast: |__this, __type| unsafe {
            let __p = VirtualBase::<V>::owner(__this as *mut _) as *mut D;
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<D>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<A>() {
                return (base_ptr!(__p, __base) as *mut A).cast();
            }
            if __type == ::std::any::TypeId::of::<B>() {
                return (base_ptr!(__p, __base_1) as *mut B).cast();
            }
            if __type == ::std::any::TypeId::of::<(A, D)>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<(A, B)>() {
                return (base_ptr!(__p, __base_1) as *mut B).cast();
            }
            if __type == ::std::any::TypeId::of::<(B, D)>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<(B, A)>() {
                return (base_ptr!(__p, __base) as *mut A).cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |__this| unsafe {
            let __p = VirtualBase::<V>::owner(__this as *mut _) as *mut D;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
            ::std::mem::drop(Box::from_raw(__p));
        },
        __destroy: |__this| unsafe {
            let __p = VirtualBase::<V>::owner(__this as *mut _) as *mut D;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        id: |__this| unsafe {
            D::id(LvalueRef::bind(
                VirtualBase::<V>::owner((__this.as_ptr() as *mut V) as *mut _) as *mut D,
            ))
        },
    };
    pub unsafe fn id_virtual(this: LvalueRef<D>) -> i32 {
        V::id_virtual(LvalueRef::bind(
            virtual_base_ptr!(this.as_ptr() as *mut D, __vbase_ptr) as *mut V,
        ))
    }
}
impl D {
    unsafe fn delete_virtual(__p: *mut D) {
        let __p = virtual_base_ptr!(__p, __vbase_ptr) as *mut V;
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl D {
    unsafe fn destroy_virtual(this: LvalueRef<D>) {
        let __p = this.as_ptr() as *mut D;
        let __p = virtual_base_ptr!(__p, __vbase_ptr) as *mut V;
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl D {
    pub unsafe fn id(this: LvalueRef<Self>) -> i32 {
        let this = this.as_ptr() as *mut D;
        return 2;
    }
    pub unsafe fn constructor_2(this: *mut Self, _a0: LvalueRef<Const<D>>) {
        Self::constructor_2_base(this, true, _a0)
    }
    pub unsafe fn constructor_2_base(this: *mut Self, __complete: bool, _a0: LvalueRef<Const<D>>) {
        let _a0 = _a0.as_ptr() as *const D;
        (&raw mut (*this).__vbase_ptr).write(VirtualBase::init(
            &raw mut (*this).__vbase,
            __complete,
            (*this).__vbase_ptr,
        ));
        if __complete {
            V::constructor_2((*this).__vbase_ptr, LvalueRef::bind((*_a0).__vbase_ptr));
        }
        (&raw mut (*(&raw mut (*this).__base)).__vbase_ptr).write((*this).__vbase_ptr);
        A::constructor_2_base(
            &raw mut (*this).__base,
            false,
            LvalueRef::bind(&(*_a0).__base),
        );
        (&raw mut (*(&raw mut (*this).__base_1)).__vbase_ptr).write((*this).__vbase_ptr);
        B::constructor_2_base(
            &raw mut (*this).__base_1,
            false,
            LvalueRef::bind(&(*_a0).__base_1),
        );
        VirtualBase::set_owner((*this).__vbase_ptr, this);
        (&raw mut (*(*this).__vbase_ptr).__vptr).write(VPtr::new(&D::__VTABLE_0));
        (&raw mut (*this).d).write((*_a0).d);
    }
    pub unsafe fn constructor_3(this: *mut Self, _a0: RvalueRef<D>) {
        Self::constructor_3_base(this, true, _a0)
    }
    pub unsafe fn constructor_3_base(this: *mut Self, __complete: bool, _a0: RvalueRef<D>) {
        let _a0 = _a0.as_ptr() as *mut D;
        (&raw mut (*this).__vbase_ptr).write(VirtualBase::init(
            &raw mut (*this).__vbase,
            __complete,
            (*this).__vbase_ptr,
        ));
        if __complete {
            V::constructor_2((*this).__vbase_ptr, LvalueRef::bind((*_a0).__vbase_ptr));
        }
        (&raw mut (*(&raw mut (*this).__base)).__vbase_ptr).write((*this).__vbase_ptr);
        A::constructor_3_base(
            &raw mut (*this).__base,
            false,
            RvalueRef::bind(&mut (*_a0).__base),
        );
        (&raw mut (*(&raw mut (*this).__base_1)).__vbase_ptr).write((*this).__vbase_ptr);
        B::constructor_3_base(
            &raw mut (*this).__base_1,
            false,
            RvalueRef::bind(&mut (*_a0).__base_1),
        );
        VirtualBase::set_owner((*this).__vbase_ptr, this);
        (&raw mut (*(*this).__vbase_ptr).__vptr).write(VPtr::new(&D::__VTABLE_0));
        (&raw mut (*this).d).write((*_a0).d);
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        Self::constructor_1_base(this, true)
    }
    pub unsafe fn constructor_1_base(this: *mut Self, __complete: bool) {
        (&raw mut (*this).__vbase_ptr).write(VirtualBase::init(
            &raw mut (*this).__vbase,
            __complete,
            (*this).__vbase_ptr,
        ));
        if __complete {
            V::constructor_1((*this).__vbase_ptr);
        }
        (&raw mut (*(&raw mut (*this).__base)).__vbase_ptr).write((*this).__vbase_ptr);
        A::constructor_1_base(&raw mut (*this).__base, false);
        (&raw mut (*(&raw mut (*this).__base_1)).__vbase_ptr).write((*this).__vbase_ptr);
        B::constructor_1_base(&raw mut (*this).__base_1, false);
        VirtualBase::set_owner((*this).__vbase_ptr, this);
        (&raw mut (*(*this).__vbase_ptr).__vptr).write(VPtr::new(&D::__VTABLE_0));
        (&raw mut (*this).d).write(4);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct Plain {
    pub p: i32,
}
impl Plain {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
}
impl Default for Plain {
    fn default() -> Self {
        unsafe { Plain { p: 7 } }
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, TriviallyDestructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct NV {
    #[not_assigned]
    pub __vbase_ptr: *mut Plain,
    pub __vbase: VirtualBase<Plain>,
    pub n: i32,
}
impl NV {
    pub unsafe fn constructor_1(this: *mut Self) {
        Self::constructor_1_base(this, true)
    }
    pub unsafe fn constructor_1_base(this: *mut Self, __complete: bool) {
        (&raw mut (*this).__vbase_ptr).write(VirtualBase::init(
            &raw mut (*this).__vbase,
            __complete,
            (*this).__vbase_ptr,
        ));
        if __complete {
            ((*this).__vbase_ptr).write(<Plain>::default());
        }
        (&raw mut (*this).n).write(8);
    }
    pub unsafe fn constructor_2(this: *mut Self, _a0: LvalueRef<Const<NV>>) {
        Self::constructor_2_base(this, true, _a0)
    }
    pub unsafe fn constructor_2_base(this: *mut Self, __complete: bool, _a0: LvalueRef<Const<NV>>) {
        let _a0 = _a0.as_ptr() as *const NV;
        (&raw mut (*this).__vbase_ptr).write(VirtualBase::init(
            &raw mut (*this).__vbase,
            __complete,
            (*this).__vbase_ptr,
        ));
        if __complete {
            ((*this).__vbase_ptr).write(*(*_a0).__vbase_ptr);
        }
        (&raw mut (*this).n).write((*_a0).n);
    }
    pub unsafe fn constructor_3(this: *mut Self, _a0: RvalueRef<NV>) {
        Self::constructor_3_base(this, true, _a0)
    }
    pub unsafe fn constructor_3_base(this: *mut Self, __complete: bool, _a0: RvalueRef<NV>) {
        let _a0 = _a0.as_ptr() as *mut NV;
        (&raw mut (*this).__vbase_ptr).write(VirtualBase::init(
            &raw mut (*this).__vbase,
            __complete,
            (*this).__vbase_ptr,
        ));
        if __complete {
            ((*this).__vbase_ptr).write(*(*_a0).__vbase_ptr);
        }
        (&raw mut (*this).n).write((*_a0).n);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct Holds {
    pub c: libc::c_char,
    pub d: D,
    pub nv: [NV; 2],
    pub e: libc::c_char,
}
impl Holds {
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).c).write('x' as libc::c_char);
        D::constructor_1(&raw mut (*this).d);
        for __tmp_0 in 0..2 {
            NV::constructor_1(&raw mut (*&raw mut (*this).nv)[__tmp_0]);
        }
        (&raw mut (*this).e).write('y' as libc::c_char);
    }
    pub unsafe fn constructor_2(this: *mut Self, _a0: LvalueRef<Const<Holds>>) {
        let _a0 = _a0.as_ptr() as *const Holds;
        (&raw mut (*this).c).write((*_a0).c);
        D::constructor_2(&raw mut (*this).d, LvalueRef::bind(&(*_a0).d));
        for __tmp_1 in 0..2 {
            NV::constructor_2(
                &raw mut (*&raw mut (*this).nv)[__tmp_1],
                LvalueRef::bind((*_a0).nv.as_ptr().offset((__tmp_1) as isize) as *const NV),
            );
        }
        (&raw mut (*this).e).write((*_a0).e);
    }
    pub unsafe fn constructor_3(this: *mut Self, _a0: RvalueRef<Holds>) {
        let _a0 = _a0.as_ptr() as *mut Holds;
        (&raw mut (*this).c).write((*_a0).c);
        D::constructor_3(&raw mut (*this).d, RvalueRef::bind(&mut (*_a0).d));
        for __tmp_2 in 0..2 {
            NV::constructor_3(
                &raw mut (*&raw mut (*this).nv)[__tmp_2],
                RvalueRef::bind(&mut (*_a0).nv[__tmp_2]),
            );
        }
        (&raw mut (*this).e).write((*_a0).e);
    }
}
#[repr(C, align(8))]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct Buf_D_ {
    pub mem: [u8; 192],
    pub guard: i32,
}
impl Buf_D_ {
    pub unsafe fn make(this: LvalueRef<Self>) -> *mut D {
        let this = this.as_ptr() as *mut Buf_D_;
        return {
            let __p: *mut D = ((*this).mem.as_mut_ptr() as *mut ::libc::c_void).cast();
            D::constructor_1(__p);
            __p
        };
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
}
impl Default for Buf_D_ {
    fn default() -> Self {
        unsafe {
            Buf_D_ {
                mem: [0_u8; 192],
                guard: 77,
            }
        }
    }
}
#[repr(C, align(8))]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct Buf_Holds_ {
    pub mem: [u8; 304],
    pub guard: i32,
}
impl Buf_Holds_ {
    pub unsafe fn make(this: LvalueRef<Self>) -> *mut Holds {
        let this = this.as_ptr() as *mut Buf_Holds_;
        return {
            let __p: *mut Holds = ((*this).mem.as_mut_ptr() as *mut ::libc::c_void).cast();
            Holds::constructor_1(__p);
            __p
        };
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
}
impl Default for Buf_Holds_ {
    fn default() -> Self {
        unsafe {
            Buf_Holds_ {
                mem: [0_u8; 304],
                guard: 77,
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
    let mut b: Buf_D_ = <Buf_D_>::default();
    let mut d: *mut D = Buf_D_::make(LvalueRef::bind(&raw mut b));
    libc::printf(
        c"%d %d %d %d %d %d\n".as_ptr() as *const libc::c_char,
        (*(*d).__vbase_ptr).v,
        (*d).__base.a,
        (*d).__base_1.b,
        (*d).d,
        D::id_virtual(LvalueRef::bind(&raw mut (*d))),
        b.guard,
    );
    let mut v: *mut V = virtual_base_ptr!(d, __vbase_ptr) as *mut V;
    libc::printf(
        c"%d\n".as_ptr() as *const libc::c_char,
        V::id_virtual(LvalueRef::bind(&raw mut (*v))),
    );
    V::destroy_virtual(LvalueRef::bind(&raw mut (*v)));
    let mut h: Buf_Holds_ = <Buf_Holds_>::default();
    let mut p: *mut Holds = Buf_Holds_::make(LvalueRef::bind(&raw mut h));
    libc::printf(
        c"%c %d %d %d %c %d\n".as_ptr() as *const libc::c_char,
        (*p).c as i32,
        (*(*p).d.__vbase_ptr).v,
        (*p).nv[(1) as usize].n,
        (*(*p).nv[(1) as usize].__vbase_ptr).p,
        (*p).e as i32,
        h.guard,
    );
    Destructible::destroy(ReferenceBinding::bind_lvalue(p));
    object!(
        o,
        std_optional_D_::constructor_9_1(*std::cell::LazyCell::force_mut(
            &mut *&raw mut in_place_0
        ))
    );
    libc::printf(
        c"%d\n".as_ptr() as *const libc::c_char,
        D::id_virtual(LvalueRef::bind(
            &raw mut (*std_optional_D_::operator_arrow_23(LvalueRef::bind(&raw mut o))),
        )),
    );
    object!(w, std_variant_int__NV_, |w| {
        temporary!(__tmp_3: NV = ZeroInitialization::zero_init());
        std_variant_int__NV_::constructor_4_1(
            w,
            RvalueRef::bind(temporary!(__tmp_3, NV::constructor_1(&raw mut __tmp_3))),
        )
    });
    libc::printf(
        c"%d\n".as_ptr() as *const libc::c_char,
        (*(*((get_43(LvalueRef::bind(&mut w))).as_ptr() as *mut NV)).__vbase_ptr).p,
    );
    object!(x, std_any, |x| {
        temporary!(__tmp_4: D = ZeroInitialization::zero_init());
        std_any::constructor_4_1(
            x,
            RvalueRef::bind(temporary!(__tmp_4, D::constructor_1(&raw mut __tmp_4))),
        )
    });
    libc::printf(
        c"%d\n".as_ptr() as *const libc::c_char,
        D::id_virtual(LvalueRef::bind(
            &raw mut (*((any_cast_6(LvalueRef::bind(&mut x))).as_ptr() as *mut D)),
        )),
    );
    object!(many, CxxVector<D>, |many| Constructor::construct(
        many,
        (3_usize,)
    ));
    {
        temporary!(__tmp_5: D = ZeroInitialization::zero_init());
        CxxVector::push_back(
            (&mut many).bind_lvalue(),
            (temporary!(__tmp_5, D::constructor_1(&raw mut __tmp_5))).bind_rvalue(),
        )
    };
    libc::printf(
        c"%d %d\n".as_ptr() as *const libc::c_char,
        (*(*(many).element(3_usize)).__vbase_ptr).v,
        D::id_virtual(LvalueRef::bind(&raw mut (*(many).element(2_usize)))),
    );
    let mut arr: [D; 3] = ZeroInitialization::zero_init();
    for __tmp_6 in 0..3 {
        D::constructor_1(&raw mut (*&raw mut arr)[__tmp_6]);
    }
    let _dtor_arr = DestroyGuard::new(&raw mut arr);
    libc::printf(
        c"%d\n".as_ptr() as *const libc::c_char,
        ((::std::mem::size_of::<[D; 3]>() as usize)
            .wrapping_div(::std::mem::size_of::<D>() as usize)) as i32,
    );
    let mut raw_: *mut ::libc::c_void = c_malloc(::std::mem::size_of::<NV>());
    let mut nv: *mut NV = {
        let __p: *mut NV = (raw_).cast();
        NV::constructor_1(__p);
        __p
    };
    libc::printf(
        c"%d\n".as_ptr() as *const libc::c_char,
        (*(*nv).__vbase_ptr).p,
    );
    c_free(raw_);
    0
}
pub unsafe fn type_info_of_4(mut name: *const libc::c_char) -> LvalueRef<Const<std_type_info>> {
    if (name).is_null() {
        std::process::abort();
    }
    {
        let mut node: *mut Node_44 = *std::cell::LazyCell::force_mut(&mut *&raw mut first_45);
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
    (*std::cell::LazyCell::force_mut(&mut *&raw mut first_45)) = {
        let __p: *mut Node_44 = Box::leak(Box::new(<Node_44>::zero_init()));
        {
            std_type_info::constructor_1(&raw mut (*__p).info, name);
            (&raw mut (*__p).next).write(*std::cell::LazyCell::force_mut(&mut *&raw mut first_45));
        };
        __p
    };
    return LvalueRef::bind(&(*(*std::cell::LazyCell::force_mut(&mut *&raw mut first_45))).info);
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct Node_44 {
    pub info: std_type_info,
    pub next: *mut Node_44,
}
static mut first_45: std::cell::LazyCell<*mut Node_44> =
    std::cell::LazyCell::new(|| unsafe { std::ptr::null_mut() });
impl Constructor<()> for D {
    unsafe fn construct(__return: *mut Self, __args: ()) {
        let () = __args;
        D::constructor_1(__return);
    }
}
impl Constructor<(RvalueRef<Self>,)> for D {
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_ptr() as *mut Self;
        D::constructor_3(__return, RvalueRef::bind(args));
    }
}
impl CopyAssignable for std_optional_D_ {
    unsafe fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        unreachable!("std_optional_D_::copy_assign is never defined")
    }
}
impl MoveAssignable for std_optional_D_ {
    unsafe fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!("std_optional_D_::move_assign is never defined")
    }
}
impl CopyAssignable for std_variant_int__NV_ {
    unsafe fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        unreachable!("std_variant_int__NV_::copy_assign is never defined")
    }
}
impl MoveAssignable for std_variant_int__NV_ {
    unsafe fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!("std_variant_int__NV_::move_assign is never defined")
    }
}
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const in_place_0);
    std::cell::LazyCell::force(&*&raw const in_place_index_1);
    std::cell::LazyCell::force(&*&raw const in_place_index_2);
    std::cell::LazyCell::force(&*&raw const value_3);
    std::cell::LazyCell::force(&*&raw const trivial__8);
    std::cell::LazyCell::force(&*&raw const cpp2rust_is_trivial_optional_9);
    std::cell::LazyCell::force(&*&raw const variant_npos_15);
    std::cell::LazyCell::force(&*&raw const __trivial_16);
    std::cell::LazyCell::force(&*&raw const __copies_19);
    std::cell::LazyCell::force(&*&raw const __moves_22);
    std::cell::LazyCell::force(&*&raw const __copy_assigns_25);
    std::cell::LazyCell::force(&*&raw const __move_assigns_28);
    std::cell::LazyCell::force(&*&raw const __cpp2rust_is_trivial_alternative_18);
    std::cell::LazyCell::force(&*&raw const __cpp2rust_is_trivial_alternative_17);
}
