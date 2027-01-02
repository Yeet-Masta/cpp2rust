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
impl std_shared_ptr_Value_ {
    pub unsafe fn constructor_13_1(
        this: *mut Self,
        other: RvalueRef<std_shared_ptr_Standard_int__>,
    ) {
        let other = other.as_ptr() as *mut std_shared_ptr_Standard_int__;
        (&raw mut (*this).pointer_).write(base_ptr!((*other).pointer_, __base) as *mut Value_);
        (&raw mut (*this).block_).write((*other).block_);
        (*other).pointer_ = std::ptr::null_mut();
        (*other).block_ = std::ptr::null_mut();
    }
}
impl std_shared_ptr_Value_ {
    pub unsafe fn constructor_14_2(this: *mut Self, other: LvalueRef<Const<std_weak_ptr_Value_>>) {
        let other = other.as_ptr() as *const std_weak_ptr_Value_;
        (&raw mut (*this).pointer_).write((*other).pointer_);
        (&raw mut (*this).block_).write((*other).block_);
        if !(std___control_block::acquire_used((*this).block_)) {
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
                        Box::new(base_ptr!(__p, __base) as *mut std_exception)
                    }),
                ],
            );
        }
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(CppRecord)]
pub struct std_shared_ptr_Value_ {
    pointer_: *mut Value_,
    block_: *mut std___control_block,
}
impl std_shared_ptr_Value_ {
    pub unsafe fn operator_arrow(this: LvalueRef<Const<Self>>) -> *mut Value_ {
        let this = this.as_ptr() as *const std_shared_ptr_Value_;
        return (*this).pointer_;
    }
    pub unsafe fn use_count(this: LvalueRef<Const<Self>>) -> i64 {
        let this = this.as_ptr() as *const std_shared_ptr_Value_;
        return if ((*this).block_).is_null() {
            0_i64
        } else {
            ::libcc2rs::atomic_load_unsafe(&mut (*(*this).block_).uses as *mut i64)
        };
    }
}
impl Destructible for std_shared_ptr_Value_ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std_shared_ptr_Value_;
        std___control_block::release((*this).block_);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(CppRecord)]
pub struct std_shared_ptr_const_Value_ {
    pointer_: *const Value_,
    block_: *mut std___control_block,
}
impl std_shared_ptr_const_Value_ {}
impl std_shared_ptr_Standard_int__ {
    pub unsafe fn constructor_3_1(this: *mut Self, mut p: *mut Standard_int_) {
        (&raw mut (*this).pointer_).write(p);
        (&raw mut (*this).block_).write(
            std_shared_ptr_Standard_int__::__new_block_40_struct_Standard_int_(p, FalseType),
        );
        std_shared_ptr_Standard_int__::__share_this_44_struct_Standard_int_(
            LvalueRef::bind(this),
            p,
        );
    }
}
impl std_shared_ptr_Standard_int__ {
    pub unsafe fn constructor_8_2(
        this: *mut Self,
        other: LvalueRef<Const<std_shared_ptr_Standard_int__>>,
        mut p: *mut Standard_int_,
    ) {
        let other = other.as_ptr() as *const std_shared_ptr_Standard_int__;
        (&raw mut (*this).pointer_).write(p);
        (&raw mut (*this).block_).write((*other).block_);
        std___control_block::acquire((*this).block_);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(CppRecord)]
pub struct std_shared_ptr_Standard_int__ {
    pointer_: *mut Standard_int_,
    block_: *mut std___control_block,
}
impl std_shared_ptr_Standard_int__ {
    unsafe fn __new_block_40_struct_Standard_int_(
        mut p: *mut Standard_int_,
        mut _a1: FalseType,
    ) -> *mut std___control_block {
        const _: () = assert!(true, "!is_void<U>::value");;
        const _: () = assert!(
            (::std::mem::size_of::<Standard_int_>()) > (0_usize),
            "sizeof(U) > 0"
        );;
        match ::libcc2rs::catch::<*mut std___control_block>(&["..."], || unsafe {
            return ::libcc2rs::Flow::Return(base_ptr!(
                {
                    let __p: *mut std___pointer_block_Standard_int__ =
                        Box::leak(Box::new(<std___pointer_block_Standard_int__>::zero_init()));
                    std___pointer_block_Standard_int__::constructor_1(__p, p);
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
                        let __p = base_ptr!(__p, __base) as *mut Value_;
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
    unsafe fn __share_42_struct_Standard_int__class_std_enable_shared_from_this_struct_Value_(
        this: LvalueRef<Self>,
        mut p: *mut Standard_int_,
        mut _a1: FalseType,
        mut _a2: i32,
    ) {
        let this = this.as_ptr() as *mut std_shared_ptr_Standard_int__;
        let mut base: *const std_enable_shared_from_this_Value_ = __shared_from_this_base_0(
            base_ptr!(p, __base.__base) as *const std_enable_shared_from_this_Value_,
        );
        if !((base).is_null()) {
            {
                temporary!(__tmp_0: std_shared_ptr_Standard_int__ = ZeroInitialization::zero_init());
                {
                    let __object = &raw const (*base);
                    temporary!(
                        __tmp_0,
                        std_shared_ptr_Standard_int__::constructor_8_2(
                            &raw mut __tmp_0,
                            LvalueRef::bind(&(*this)),
                            p
                        )
                    );
                    std_enable_shared_from_this_Value_::__share_5_struct_Standard_int_(
                        LvalueRef::bind(__object),
                        LvalueRef::bind(&mut __tmp_0),
                    )
                }
            };
        }
    }
    unsafe fn __share_this_44_struct_Standard_int_(
        this: LvalueRef<Self>,
        mut p: *mut Standard_int_,
    ) {
        let this = this.as_ptr() as *mut std_shared_ptr_Standard_int__;
        std_shared_ptr_Standard_int__::__share_42_struct_Standard_int__class_std_enable_shared_from_this_struct_Value_ ( LvalueRef::bind(this ) , p , FalseType , 0 , ) ;
    }
}
impl Destructible for std_shared_ptr_Standard_int__ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std_shared_ptr_Standard_int__;
        std___control_block::release((*this).block_);
    }
}
impl std_weak_ptr_Value_ {
    pub unsafe fn constructor_4_1(
        this: *mut Self,
        other: LvalueRef<Const<std_shared_ptr_Standard_int__>>,
    ) {
        let other = other.as_ptr() as *const std_shared_ptr_Standard_int__;
        (&raw mut (*this).pointer_).write(base_ptr!((*other).pointer_, __base) as *mut Value_);
        (&raw mut (*this).block_).write((*other).block_);
        std___control_block::acquire_weak((*this).block_);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord)]
pub struct std_weak_ptr_Value_ {
    pointer_: *mut Value_,
    block_: *mut std___control_block,
}
impl std_weak_ptr_Value_ {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn swap(this: LvalueRef<Self>, other: LvalueRef<std_weak_ptr_Value_>) {
        let this = this.as_ptr() as *mut std_weak_ptr_Value_;
        let other = other.as_ptr() as *mut std_weak_ptr_Value_;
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
        let this = this.as_ptr() as *const std_weak_ptr_Value_;
        return if ((*this).block_).is_null() {
            0_i64
        } else {
            ::libcc2rs::atomic_load_unsafe(&mut (*(*this).block_).uses as *mut i64)
        };
    }
    pub unsafe fn expired(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.as_ptr() as *const std_weak_ptr_Value_;
        return (std_weak_ptr_Value_::use_count(LvalueRef::bind(this))) == (0_i64);
    }
    pub unsafe fn operator_assign_10_struct_Standard_int__void(
        this: LvalueRef<Self>,
        other: LvalueRef<Const<std_shared_ptr_Standard_int__>>,
    ) -> LvalueRef<std_weak_ptr_Value_> {
        let this = this.as_ptr() as *mut std_weak_ptr_Value_;
        let other = other.as_ptr() as *const std_shared_ptr_Standard_int__;
        {
            temporary!(__tmp_1: std_weak_ptr_Value_ = ZeroInitialization::zero_init());
            std_weak_ptr_Value_::swap(
                LvalueRef::bind(
                    &mut (*(temporary!(
                        __tmp_1,
                        std_weak_ptr_Value_::constructor_4_1(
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
impl Destructible for std_weak_ptr_Value_ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std_weak_ptr_Value_;
        std___control_block::release_weak((*this).block_);
    }
}
impl Default for std_weak_ptr_Value_ {
    fn default() -> Self {
        unsafe {
            std_weak_ptr_Value_ {
                pointer_: std::ptr::null_mut(),
                block_: std::ptr::null_mut(),
            }
        }
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord)]
pub struct std_weak_ptr_const_Value_ {
    pointer_: *const Value_,
    block_: *mut std___control_block,
}
impl std_weak_ptr_const_Value_ {}
pub unsafe fn __shared_from_this_base_0(
    mut base: *const std_enable_shared_from_this_Value_,
) -> *const std_enable_shared_from_this_Value_ {
    return base;
}
#[repr(C)]
#[derive(TypeTraits, CppRecord, MoveAssignable)]
pub struct std_enable_shared_from_this_Value_ {
    weak_this_: std_weak_ptr_Value_,
}
impl std_enable_shared_from_this_Value_ {
    pub unsafe fn shared_from_this_1(this: LvalueRef<Self>, __return: *mut std_shared_ptr_Value_) {
        let this = this.as_ptr() as *mut std_enable_shared_from_this_Value_;
        std_shared_ptr_Value_::constructor_14_2(__return, LvalueRef::bind(&(*this).weak_this_));
        return;
    }
    unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    unsafe fn constructor_2(
        this: *mut Self,
        _a0: LvalueRef<Const<std_enable_shared_from_this_Value_>>,
    ) {
        let _a0 = _a0.as_ptr() as *const std_enable_shared_from_this_Value_;
        (&raw mut (*this).weak_this_).write(<std_weak_ptr_Value_>::default());
    }
    pub unsafe fn __share_5_struct_Standard_int_(
        this: LvalueRef<Const<Self>>,
        p: LvalueRef<Const<std_shared_ptr_Standard_int__>>,
    ) {
        let this = this.as_ptr() as *const std_enable_shared_from_this_Value_;
        let p = p.as_ptr() as *const std_shared_ptr_Standard_int__;
        if std_weak_ptr_Value_::expired(LvalueRef::bind(
            &raw const (*(&raw const (*this).weak_this_).cast_mut()),
        )) {
            std_weak_ptr_Value_::operator_assign_10_struct_Standard_int__void(
                LvalueRef::bind(&raw mut (*(&raw const (*this).weak_this_).cast_mut())),
                LvalueRef::bind(p),
            );
        }
    }
}
impl CopyAssignable for std_enable_shared_from_this_Value_ {
    unsafe fn copy_assign(
        this: LvalueRef<Self>,
        _a0: LvalueRef<Const<std_enable_shared_from_this_Value_>>,
    ) -> LvalueRef<std_enable_shared_from_this_Value_> {
        let this = this.as_ptr() as *mut std_enable_shared_from_this_Value_;
        let _a0 = _a0.as_ptr() as *const std_enable_shared_from_this_Value_;
        return LvalueRef::bind(&mut (*this));
    }
}
impl Destructible for std_enable_shared_from_this_Value_ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std_enable_shared_from_this_Value_;
        Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).weak_this_));
    }
}
impl Default for std_enable_shared_from_this_Value_ {
    fn default() -> Self {
        unsafe {
            std_enable_shared_from_this_Value_ {
                weak_this_: <std_weak_ptr_Value_>::default(),
            }
        }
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
            let __p = derived_ptr!(__this, std_bad_weak_ptr, __base) as *mut std_bad_weak_ptr;
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<std_bad_weak_ptr>() {
                return __p.cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |__this| unsafe {
            let __p = derived_ptr!(__this, std_bad_weak_ptr, __base) as *mut std_bad_weak_ptr;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
            ::std::mem::drop(Box::from_raw(__p));
        },
        __destroy: |__this| unsafe {
            let __p = derived_ptr!(__this, std_bad_weak_ptr, __base) as *mut std_bad_weak_ptr;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        what: |__this| unsafe {
            std_bad_weak_ptr::what(LvalueRef::bind(derived_ptr!(
                __this.as_ptr() as *const std_exception,
                std_bad_weak_ptr,
                __base
            ) as *const std_bad_weak_ptr))
        },
    };
    pub unsafe fn what_virtual(this: LvalueRef<Const<std_bad_weak_ptr>>) -> *const libc::c_char {
        std_exception::what_virtual(LvalueRef::bind(base_ptr!(
            this.as_ptr() as *const std_bad_weak_ptr,
            __base
        ) as *const std_exception))
    }
}
impl std_bad_weak_ptr {
    unsafe fn delete_virtual(__p: *mut std_bad_weak_ptr) {
        let __p = base_ptr!(__p, __base) as *mut std_exception;
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl std_bad_weak_ptr {
    unsafe fn destroy_virtual(this: LvalueRef<std_bad_weak_ptr>) {
        let __p = this.as_ptr() as *mut std_bad_weak_ptr;
        let __p = base_ptr!(__p, __base) as *mut std_exception;
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl std_bad_weak_ptr {
    pub unsafe fn what(this: LvalueRef<Const<Self>>) -> *const libc::c_char {
        let this = this.as_ptr() as *const std_bad_weak_ptr;
        return c"bad_weak_ptr".as_ptr();
    }
    pub unsafe fn constructor_2(this: *mut Self, _a0: LvalueRef<Const<std_bad_weak_ptr>>) {
        let _a0 = _a0.as_ptr() as *const std_bad_weak_ptr;
        std_exception::constructor_2(&raw mut (*this).__base, LvalueRef::bind(&(*_a0).__base));
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&std_bad_weak_ptr::__VTABLE_0));
    }
    pub unsafe fn constructor_3(this: *mut Self, _a0: RvalueRef<std_bad_weak_ptr>) {
        let _a0 = _a0.as_ptr() as *mut std_bad_weak_ptr;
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
pub struct std___pointer_block_Standard_int__ {
    pub __base: std___control_block,
    pointer_: *mut Standard_int_,
}
impl std___pointer_block_Standard_int__ {
    const __VTABLE_0: std___control_block_VTable = std___control_block_VTable {
        __type: TypeInfo::of::<std___pointer_block_Standard_int__>(
            c"St15__pointer_blockI8StandardIiEE",
        ),
        __cast: |__this, __type| unsafe {
            let __p = derived_ptr!(__this, std___pointer_block_Standard_int__, __base)
                as *mut std___pointer_block_Standard_int__;
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<std___pointer_block_Standard_int__>() {
                return __p.cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |__this| unsafe {
            let __p = derived_ptr!(__this, std___pointer_block_Standard_int__, __base)
                as *mut std___pointer_block_Standard_int__;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
            ::std::mem::drop(Box::from_raw(__p));
        },
        __destroy: |__this| unsafe {
            let __p = derived_ptr!(__this, std___pointer_block_Standard_int__, __base)
                as *mut std___pointer_block_Standard_int__;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        dispose: |__this| unsafe {
            std___pointer_block_Standard_int__::dispose(LvalueRef::bind(derived_ptr!(
                __this.as_ptr() as *mut std___control_block,
                std___pointer_block_Standard_int__,
                __base
            )
                as *mut std___pointer_block_Standard_int__))
        },
        deleter: |__this, __a0| unsafe {
            std___control_block::deleter(
                LvalueRef::bind(__this.as_ptr() as *mut std___control_block),
                __a0,
            )
        },
    };
    pub unsafe fn dispose_virtual(this: LvalueRef<std___pointer_block_Standard_int__>) {
        std___control_block::dispose_virtual(LvalueRef::bind(base_ptr!(
            this.as_ptr() as *mut std___pointer_block_Standard_int__,
            __base
        ) as *mut std___control_block))
    }
}
impl std___pointer_block_Standard_int__ {
    unsafe fn delete_virtual(__p: *mut std___pointer_block_Standard_int__) {
        let __p = base_ptr!(__p, __base) as *mut std___control_block;
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl std___pointer_block_Standard_int__ {
    unsafe fn destroy_virtual(this: LvalueRef<std___pointer_block_Standard_int__>) {
        let __p = this.as_ptr() as *mut std___pointer_block_Standard_int__;
        let __p = base_ptr!(__p, __base) as *mut std___control_block;
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl std___pointer_block_Standard_int__ {
    pub unsafe fn constructor_1(this: *mut Self, mut p: *mut Standard_int_) {
        std___control_block::constructor_1(&raw mut (*this).__base);
        (&raw mut (*this).__base.__vptr)
            .write(VPtr::new(&std___pointer_block_Standard_int__::__VTABLE_0));
        (&raw mut (*this).pointer_).write(p);
    }
    pub unsafe fn dispose(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std___pointer_block_Standard_int__;
        {
            let __p = (*this).pointer_;
            if !__p.is_null() {
                let __p = base_ptr!(__p, __base) as *mut Value_;
                let __f = (*__p).__vptr.get().__delete;
                __f(__p);
            }
        };
    }
    pub unsafe fn constructor_3(
        this: *mut Self,
        _a0: LvalueRef<Const<std___pointer_block_Standard_int__>>,
    ) {
        let _a0 = _a0.as_ptr() as *const std___pointer_block_Standard_int__;
        std___control_block::constructor_3(
            &raw mut (*this).__base,
            LvalueRef::bind(&(*_a0).__base),
        );
        (&raw mut (*this).__base.__vptr)
            .write(VPtr::new(&std___pointer_block_Standard_int__::__VTABLE_0));
        (&raw mut (*this).pointer_).write((*_a0).pointer_);
    }
    pub unsafe fn constructor_4(
        this: *mut Self,
        _a0: RvalueRef<std___pointer_block_Standard_int__>,
    ) {
        let _a0 = _a0.as_ptr() as *mut std___pointer_block_Standard_int__;
        std___control_block::constructor_3(
            &raw mut (*this).__base,
            LvalueRef::bind(&mut (*_a0).__base),
        );
        (&raw mut (*this).__base.__vptr)
            .write(VPtr::new(&std___pointer_block_Standard_int__::__VTABLE_0));
        (&raw mut (*this).pointer_).write((*_a0).pointer_);
    }
}
impl std_shared_ptr_Value_ {}
impl std_shared_ptr_Value_ {}
impl std_shared_ptr_Standard_int__ {}
impl std_shared_ptr_Standard_int__ {}
impl std_weak_ptr_Value_ {}
pub unsafe fn make_shared_1(__return: *mut std_shared_ptr_Standard_int__, args: RvalueRef<i32>) {
    let args = args.as_ptr() as *mut i32;
    let mut p: *mut Standard_int_ = {
        let __p: *mut Standard_int_ = Box::leak(Box::new(<Standard_int_>::zero_init()));
        Standard_int_::constructor_2(__p, *args);
        __p
    };
    std_shared_ptr_Standard_int__::constructor_3_1(__return, p);
    return;
}
pub unsafe fn make_shared_2(
    __return: *mut std_shared_ptr_Standard_int__,
    args: LvalueRef<Const<Standard_int_>>,
) {
    let args = args.as_ptr() as *const Standard_int_;
    let mut p: *mut Standard_int_ = {
        let __p: *mut Standard_int_ = Box::leak(Box::new(<Standard_int_>::zero_init()));
        Standard_int_::constructor_3(__p, LvalueRef::bind(args));
        __p
    };
    std_shared_ptr_Standard_int__::constructor_3_1(__return, p);
    return;
}
#[repr(C)]
#[derive(TypeTraits, CppRecord, Destructible, Memberwise, MoveAssignable)]
#[virtual_delete]
#[memberwise(copy_assign)]
pub struct Value_ {
    pub __base: std_enable_shared_from_this_Value_,
    pub __vptr: VPtr<Value__VTable>,
}
pub struct Value__VTable {
    pub __type: TypeInfo,
    pub __cast: unsafe fn(*mut Value_, ::std::any::TypeId) -> *mut (),
    pub __delete: unsafe fn(*mut Value_),
    pub __destroy: unsafe fn(*mut Value_),
    pub clone: unsafe fn(LvalueRef<Const<Value_>>, *mut std_shared_ptr_Value_),
    pub get: unsafe fn(LvalueRef<Const<Value_>>) -> i32,
}
impl Value_ {
    const __VTABLE_0: Value__VTable = Value__VTable {
        __type: TypeInfo::of::<Value_>(c"5Value"),
        __cast: |__this, __type| unsafe {
            let __p = __this;
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |_| pure_virtual_call(),
        __destroy: |_| pure_virtual_call(),
        clone: |__this, __a0| pure_virtual_call(),
        get: |__this| pure_virtual_call(),
    };
    pub unsafe fn clone_virtual(this: LvalueRef<Const<Value_>>, __a0: *mut std_shared_ptr_Value_) {
        let __f = (*(this.as_ptr() as *const Value_)).__vptr.get().clone;
        __f(this, __a0)
    }
    pub unsafe fn get_virtual(this: LvalueRef<Const<Value_>>) -> i32 {
        let __f = (*(this.as_ptr() as *const Value_)).__vptr.get().get;
        __f(this)
    }
}
impl Value_ {
    unsafe fn delete_virtual(__p: *mut Value_) {
        let __p = __p as *mut Value_;
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl Value_ {
    unsafe fn destroy_virtual(this: LvalueRef<Value_>) {
        let __p = this.as_ptr() as *mut Value_;
        let __p = __p as *mut Value_;
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl Value_ {
    pub unsafe fn constructor_2(this: *mut Self, _a0: LvalueRef<Const<Value_>>) {
        let _a0 = _a0.as_ptr() as *const Value_;
        std_enable_shared_from_this_Value_::constructor_2(
            &raw mut (*this).__base,
            LvalueRef::bind(&(*_a0).__base),
        );
        (&raw mut (*this).__vptr).write(VPtr::new(&Value_::__VTABLE_0));
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).__base).write(<std_enable_shared_from_this_Value_>::default());
        (&raw mut (*this).__vptr).write(VPtr::new(&Value_::__VTABLE_0));
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise, MoveAssignable)]
#[virtual_delete]
#[memberwise(copy_assign)]
pub struct Standard_int_ {
    pub __base: Value_,
    pub value: i32,
}
impl Standard_int_ {
    const __VTABLE_0: Value__VTable = Value__VTable {
        __type: TypeInfo::of::<Standard_int_>(c"8StandardIiE"),
        __cast: |__this, __type| unsafe {
            let __p = derived_ptr!(__this, Standard_int_, __base) as *mut Standard_int_;
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<Standard_int_>() {
                return __p.cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |__this| unsafe {
            let __p = derived_ptr!(__this, Standard_int_, __base) as *mut Standard_int_;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
            ::std::mem::drop(Box::from_raw(__p));
        },
        __destroy: |__this| unsafe {
            let __p = derived_ptr!(__this, Standard_int_, __base) as *mut Standard_int_;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        clone: |__this, __a0| unsafe {
            Standard_int_::clone(
                LvalueRef::bind(derived_ptr!(
                    __this.as_ptr() as *const Value_,
                    Standard_int_,
                    __base
                ) as *const Standard_int_),
                __a0,
            )
        },
        get: |__this| unsafe {
            Standard_int_::get(LvalueRef::bind(derived_ptr!(
                __this.as_ptr() as *const Value_,
                Standard_int_,
                __base
            ) as *const Standard_int_))
        },
    };
    pub unsafe fn clone_virtual(
        this: LvalueRef<Const<Standard_int_>>,
        __a0: *mut std_shared_ptr_Value_,
    ) {
        Value_::clone_virtual(
            LvalueRef::bind(
                base_ptr!(this.as_ptr() as *const Standard_int_, __base) as *const Value_
            ),
            __a0,
        )
    }
    pub unsafe fn get_virtual(this: LvalueRef<Const<Standard_int_>>) -> i32 {
        Value_::get_virtual(LvalueRef::bind(
            base_ptr!(this.as_ptr() as *const Standard_int_, __base) as *const Value_,
        ))
    }
}
impl Standard_int_ {
    unsafe fn delete_virtual(__p: *mut Standard_int_) {
        let __p = base_ptr!(__p, __base) as *mut Value_;
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl Standard_int_ {
    unsafe fn destroy_virtual(this: LvalueRef<Standard_int_>) {
        let __p = this.as_ptr() as *mut Standard_int_;
        let __p = base_ptr!(__p, __base) as *mut Value_;
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl Standard_int_ {
    pub unsafe fn constructor_1(this: *mut Self) {
        Value_::constructor_1(&raw mut (*this).__base);
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&Standard_int_::__VTABLE_0));
        (&raw mut (*this).value).write(0_i32);
    }
    pub unsafe fn constructor_2(this: *mut Self, mut v: i32) {
        Value_::constructor_1(&raw mut (*this).__base);
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&Standard_int_::__VTABLE_0));
        (&raw mut (*this).value).write(v);
    }
    pub unsafe fn constructor_3(this: *mut Self, other: LvalueRef<Const<Standard_int_>>) {
        let other = other.as_ptr() as *const Standard_int_;
        Value_::constructor_1(&raw mut (*this).__base);
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&Standard_int_::__VTABLE_0));
        (&raw mut (*this).value).write(0_i32);
        (*this).value = ((*other).value) + (1);
    }
    pub unsafe fn clone(this: LvalueRef<Const<Self>>, __return: *mut std_shared_ptr_Value_) {
        let this = this.as_ptr() as *const Standard_int_;
        {
            temporary!(__tmp_2: std_shared_ptr_Standard_int__ = ZeroInitialization::zero_init());
            std_shared_ptr_Value_::constructor_13_1(
                __return,
                RvalueRef::bind(temporary!(
                    __tmp_2,
                    make_shared_2(&raw mut __tmp_2, LvalueRef::bind(&(*this)),)
                )),
            )
        };
        return;
    }
    pub unsafe fn get(this: LvalueRef<Const<Self>>) -> i32 {
        let this = this.as_ptr() as *const Standard_int_;
        return (*this).value;
    }
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    object!(a, std_shared_ptr_Value_, |a| {
        temporary!(__tmp_4: i32 = ZeroInitialization::zero_init());
        temporary!(__tmp_3: std_shared_ptr_Standard_int__ = ZeroInitialization::zero_init());
        std_shared_ptr_Value_::constructor_13_1(
            a,
            RvalueRef::bind(temporary!(__tmp_3, {
                temporary!(__tmp_4 = 4);
                make_shared_1(&raw mut __tmp_3, RvalueRef::bind(&mut __tmp_4))
            })),
        )
    });
    object!(b, std_shared_ptr_Value_, |b| Value_::clone_virtual(
        LvalueRef::bind(
            &raw const (*(std_shared_ptr_Value_::operator_arrow(LvalueRef::bind(&raw const a),))
                .cast_const())
        ),
        b,
    ));
    object!(c, std_shared_ptr_Value_, |c| {
        std_enable_shared_from_this_Value_::shared_from_this_1(
            LvalueRef::bind(
                &raw mut (*std_shared_ptr_Value_::operator_arrow(LvalueRef::bind(&raw const b)))
                    .__base,
            ),
            c,
        )
    });
    libc::printf(
        c"%d %d %ld\n".as_ptr() as *const libc::c_char,
        Value_::get_virtual(LvalueRef::bind(
            &raw const (*(std_shared_ptr_Value_::operator_arrow(LvalueRef::bind(&raw const a)))
                .cast_const()),
        )),
        Value_::get_virtual(LvalueRef::bind(
            &raw const (*(std_shared_ptr_Value_::operator_arrow(LvalueRef::bind(&raw const c)))
                .cast_const()),
        )),
        std_shared_ptr_Value_::use_count(LvalueRef::bind(&raw const b)),
    );
    0
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_is_array_Standard_int__ {
    __empty: EmptyObject,
}
impl CopyAssignable for std_shared_ptr_Standard_int__ {
    unsafe fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        unreachable!("std_shared_ptr_Standard_int__::copy_assign is never defined")
    }
}
impl MoveAssignable for std_shared_ptr_Standard_int__ {
    unsafe fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!("std_shared_ptr_Standard_int__::move_assign is never defined")
    }
}
impl CopyAssignable for std_shared_ptr_Value_ {
    unsafe fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        unreachable!("std_shared_ptr_Value_::copy_assign is never defined")
    }
}
impl MoveAssignable for std_shared_ptr_Value_ {
    unsafe fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!("std_shared_ptr_Value_::move_assign is never defined")
    }
}
impl CopyAssignable for std_shared_ptr_const_Value_ {
    unsafe fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        unreachable!("std_shared_ptr_const_Value_::copy_assign is never defined")
    }
}
impl Destructible for std_shared_ptr_const_Value_ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        unreachable!("std_shared_ptr_const_Value_::destroy is never defined")
    }
}
impl MoveAssignable for std_shared_ptr_const_Value_ {
    unsafe fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!("std_shared_ptr_const_Value_::move_assign is never defined")
    }
}
impl CopyAssignable for std_weak_ptr_Value_ {
    unsafe fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        unreachable!("std_weak_ptr_Value_::copy_assign is never defined")
    }
}
impl MoveAssignable for std_weak_ptr_Value_ {
    unsafe fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!("std_weak_ptr_Value_::move_assign is never defined")
    }
}
impl CopyAssignable for std_weak_ptr_const_Value_ {
    unsafe fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        unreachable!("std_weak_ptr_const_Value_::copy_assign is never defined")
    }
}
impl Destructible for std_weak_ptr_const_Value_ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        unreachable!("std_weak_ptr_const_Value_::destroy is never defined")
    }
}
impl MoveAssignable for std_weak_ptr_const_Value_ {
    unsafe fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!("std_weak_ptr_const_Value_::move_assign is never defined")
    }
}
pub unsafe fn __cpp2rust_init_globals() {}
