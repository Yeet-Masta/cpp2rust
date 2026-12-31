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
impl std_shared_ptr_Io_ {
    pub unsafe fn constructor_12_1(this: *mut Self, other: RvalueRef<std_shared_ptr_InOut_>) {
        let other = (other.as_ptr() as *mut std_shared_ptr_InOut_);
        (&raw mut (*this).pointer_)
            .write((virtual_base_ptr!((*other).pointer_, __vbase_ptr) as *mut Io));
        (&raw mut (*this).block_).write((*other).block_);
        (*other).pointer_ = std::ptr::null_mut();
        (*other).block_ = std::ptr::null_mut();
    }
}
impl std_shared_ptr_Io_ {
    pub unsafe fn constructor_12_2(this: *mut Self, other: RvalueRef<std_shared_ptr_In_>) {
        let other = (other.as_ptr() as *mut std_shared_ptr_In_);
        (&raw mut (*this).pointer_)
            .write((virtual_base_ptr!((*other).pointer_, __vbase_ptr) as *mut Io));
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
pub struct std_shared_ptr_Io_ {
    pointer_: *mut Io,
    block_: *mut std___control_block,
}
impl std_shared_ptr_Io_ {
    pub unsafe fn constructor_11(this: *mut Self, other: RvalueRef<std_shared_ptr_Io_>) {
        let other = (other.as_ptr() as *mut std_shared_ptr_Io_);
        (&raw mut (*this).pointer_).write((*other).pointer_);
        (&raw mut (*this).block_).write((*other).block_);
        (*other).pointer_ = std::ptr::null_mut();
        (*other).block_ = std::ptr::null_mut();
    }
    pub unsafe fn get(this: LvalueRef<Const<Self>>) -> *mut Io {
        let this = (this.as_ptr() as *const std_shared_ptr_Io_);
        return (*this).pointer_;
    }
}
impl Destructible for std_shared_ptr_Io_ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut std_shared_ptr_Io_);
        std___control_block::release((*this).block_);
    }
}
impl std_shared_ptr_InOut_ {
    pub unsafe fn constructor_3_1(this: *mut Self, mut p: *mut InOut) {
        (&raw mut (*this).pointer_).write(p);
        (&raw mut (*this).block_).write(std_shared_ptr_InOut_::__new_block_39_struct_InOut(
            p, FalseType,
        ));
        std_shared_ptr_InOut_::__share_this_43_struct_InOut(LvalueRef::bind(this), p);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord)]
pub struct std_shared_ptr_InOut_ {
    pointer_: *mut InOut,
    block_: *mut std___control_block,
}
impl std_shared_ptr_InOut_ {
    unsafe fn __new_block_39_struct_InOut(
        mut p: *mut InOut,
        mut _a1: FalseType,
    ) -> *mut std___control_block {
        const _: () = assert!(true, "!is_void<U>::value");;
        const _: () = assert!(
            ((::std::mem::size_of::<InOut>()) > (0_usize)),
            "sizeof(U) > 0"
        );;
        match ::libcc2rs::catch::<*mut std___control_block>(&["..."], || unsafe {
            return ::libcc2rs::Flow::Return(
                (base_ptr!(
                    {
                        let __p: *mut std___pointer_block_InOut_ =
                            Box::leak(Box::new(<std___pointer_block_InOut_>::zero_init()));
                        std___pointer_block_InOut_::constructor_1(__p, p);
                        __p
                    },
                    __base
                ) as *mut std___control_block),
            );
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
                        let __p = (virtual_base_ptr!(__p, __vbase_ptr) as *mut Io);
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
    unsafe fn __share_42_struct_InOut_struct_std_integral_constant__Bool__false_(
        this: LvalueRef<Self>,
        mut _a0: *mut InOut,
        mut _a1: FalseType,
        mut _a2: i64,
    ) {
        let this = (this.as_ptr() as *mut std_shared_ptr_InOut_);
    }
    unsafe fn __share_this_43_struct_InOut(this: LvalueRef<Self>, mut p: *mut InOut) {
        let this = (this.as_ptr() as *mut std_shared_ptr_InOut_);
        std_shared_ptr_InOut_::__share_42_struct_InOut_struct_std_integral_constant__Bool__false_(
            LvalueRef::bind(this),
            p,
            FalseType,
            0_i64,
        );
    }
}
impl Destructible for std_shared_ptr_InOut_ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut std_shared_ptr_InOut_);
        std___control_block::release((*this).block_);
    }
}
impl std_shared_ptr_In_ {
    pub unsafe fn constructor_3_1(this: *mut Self, mut p: *mut In) {
        (&raw mut (*this).pointer_).write(p);
        (&raw mut (*this).block_).write(std_shared_ptr_In_::__new_block_39_struct_In(p, FalseType));
        std_shared_ptr_In_::__share_this_43_struct_In(LvalueRef::bind(this), p);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord)]
pub struct std_shared_ptr_In_ {
    pointer_: *mut In,
    block_: *mut std___control_block,
}
impl std_shared_ptr_In_ {
    unsafe fn __new_block_39_struct_In(
        mut p: *mut In,
        mut _a1: FalseType,
    ) -> *mut std___control_block {
        const _: () = assert!(true, "!is_void<U>::value");;
        const _: () = assert!(((::std::mem::size_of::<In>()) > (0_usize)), "sizeof(U) > 0");;
        match ::libcc2rs::catch::<*mut std___control_block>(&["..."], || unsafe {
            return ::libcc2rs::Flow::Return(
                (base_ptr!(
                    {
                        let __p: *mut std___pointer_block_In_ =
                            Box::leak(Box::new(<std___pointer_block_In_>::zero_init()));
                        std___pointer_block_In_::constructor_1(__p, p);
                        __p
                    },
                    __base
                ) as *mut std___control_block),
            );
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
                        let __p = (virtual_base_ptr!(__p, __vbase_ptr) as *mut Io);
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
    unsafe fn __share_42_struct_In_struct_std_integral_constant__Bool__false_(
        this: LvalueRef<Self>,
        mut _a0: *mut In,
        mut _a1: FalseType,
        mut _a2: i64,
    ) {
        let this = (this.as_ptr() as *mut std_shared_ptr_In_);
    }
    unsafe fn __share_this_43_struct_In(this: LvalueRef<Self>, mut p: *mut In) {
        let this = (this.as_ptr() as *mut std_shared_ptr_In_);
        std_shared_ptr_In_::__share_42_struct_In_struct_std_integral_constant__Bool__false_(
            LvalueRef::bind(this),
            p,
            FalseType,
            0_i64,
        );
    }
}
impl Destructible for std_shared_ptr_In_ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut std_shared_ptr_In_);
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
            if __type == ::std::any::TypeId::of::<std___control_block>() {
                return __p.cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |_| pure_virtual_call(),
        __destroy: |_| pure_virtual_call(),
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
    unsafe fn destroy_virtual(this: LvalueRef<std___control_block>) {
        let __p = (this.as_ptr() as *mut std___control_block);
        let __p = (__p as *mut std___control_block);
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
pub struct std___pointer_block_InOut_ {
    pub __base: std___control_block,
    pointer_: *mut InOut,
}
impl std___pointer_block_InOut_ {
    const __VTABLE_0: std___control_block_VTable = std___control_block_VTable {
        __type: TypeInfo::of::<std___pointer_block_InOut_>(c"St15__pointer_blockI5InOutE"),
        __cast: |__this, __type| unsafe {
            let __p = (derived_ptr!(__this, std___pointer_block_InOut_, __base)
                as *mut std___pointer_block_InOut_);
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<std___pointer_block_InOut_>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<std___control_block>() {
                return (base_ptr!(__p, __base) as *mut std___control_block).cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |__this| unsafe {
            let __p = (derived_ptr!(__this, std___pointer_block_InOut_, __base)
                as *mut std___pointer_block_InOut_);
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
            ::std::mem::drop(Box::from_raw(__p));
        },
        __destroy: |__this| unsafe {
            let __p = (derived_ptr!(__this, std___pointer_block_InOut_, __base)
                as *mut std___pointer_block_InOut_);
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        dispose: |__this| unsafe {
            std___pointer_block_InOut_::dispose(LvalueRef::bind(
                (derived_ptr!(
                    (__this.as_ptr() as *mut std___control_block),
                    std___pointer_block_InOut_,
                    __base
                ) as *mut std___pointer_block_InOut_),
            ))
        },
        deleter: |__this, __a0| unsafe {
            std___control_block::deleter(
                LvalueRef::bind((__this.as_ptr() as *mut std___control_block)),
                __a0,
            )
        },
    };
    pub unsafe fn dispose_virtual(this: LvalueRef<std___pointer_block_InOut_>) {
        std___control_block::dispose_virtual(LvalueRef::bind(
            (base_ptr!((this.as_ptr() as *mut std___pointer_block_InOut_), __base)
                as *mut std___control_block),
        ))
    }
}
impl Upcast<std___control_block> for std___pointer_block_InOut_ {
    unsafe fn upcast(__p: *mut std___pointer_block_InOut_) -> *mut std___control_block {
        (base_ptr!(__p, __base) as *mut std___control_block)
    }
}
impl Downcast<std___pointer_block_InOut_> for std___control_block {
    unsafe fn downcast(__p: *mut std___control_block) -> *mut std___pointer_block_InOut_ {
        (derived_ptr!(__p, std___pointer_block_InOut_, __base) as *mut std___pointer_block_InOut_)
    }
}
impl Polymorphic for std___pointer_block_InOut_ {
    unsafe fn dynamic_cast<__D: 'static>(__p: *mut std___pointer_block_InOut_) -> *mut __D {
        if __p.is_null() {
            return ::std::ptr::null_mut();
        }
        let __p = (base_ptr!(__p, __base) as *mut std___control_block);
        let __f = (*__p).__vptr.get().__cast;
        __f(__p, ::std::any::TypeId::of::<__D>()) as *mut __D
    }
}
impl std___pointer_block_InOut_ {
    unsafe fn delete_virtual(__p: *mut std___pointer_block_InOut_) {
        let __p = (base_ptr!(__p, __base) as *mut std___control_block);
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl std___pointer_block_InOut_ {
    unsafe fn destroy_virtual(this: LvalueRef<std___pointer_block_InOut_>) {
        let __p = (this.as_ptr() as *mut std___pointer_block_InOut_);
        let __p = (base_ptr!(__p, __base) as *mut std___control_block);
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl std___pointer_block_InOut_ {
    pub unsafe fn constructor_1(this: *mut Self, mut p: *mut InOut) {
        std___control_block::constructor_1(&raw mut (*this).__base);
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&std___pointer_block_InOut_::__VTABLE_0));
        (&raw mut (*this).pointer_).write(p);
    }
    pub unsafe fn dispose(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut std___pointer_block_InOut_);
        {
            let __p = (*this).pointer_;
            if !__p.is_null() {
                let __p = (virtual_base_ptr!(__p, __vbase_ptr) as *mut Io);
                let __f = (*__p).__vptr.get().__delete;
                __f(__p);
            }
        };
    }
    pub unsafe fn constructor_3(
        this: *mut Self,
        _a0: LvalueRef<Const<std___pointer_block_InOut_>>,
    ) {
        let _a0 = (_a0.as_ptr() as *const std___pointer_block_InOut_);
        std___control_block::constructor_3(
            &raw mut (*this).__base,
            LvalueRef::bind(&(*_a0).__base),
        );
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&std___pointer_block_InOut_::__VTABLE_0));
        (&raw mut (*this).pointer_).write((*_a0).pointer_);
    }
    pub unsafe fn constructor_4(this: *mut Self, _a0: RvalueRef<std___pointer_block_InOut_>) {
        let _a0 = (_a0.as_ptr() as *mut std___pointer_block_InOut_);
        std___control_block::constructor_3(
            &raw mut (*this).__base,
            LvalueRef::bind(&mut (*_a0).__base),
        );
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&std___pointer_block_InOut_::__VTABLE_0));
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
pub struct std___pointer_block_In_ {
    pub __base: std___control_block,
    pointer_: *mut In,
}
impl std___pointer_block_In_ {
    const __VTABLE_0: std___control_block_VTable = std___control_block_VTable {
        __type: TypeInfo::of::<std___pointer_block_In_>(c"St15__pointer_blockI2InE"),
        __cast: |__this, __type| unsafe {
            let __p = (derived_ptr!(__this, std___pointer_block_In_, __base)
                as *mut std___pointer_block_In_);
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<std___pointer_block_In_>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<std___control_block>() {
                return (base_ptr!(__p, __base) as *mut std___control_block).cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |__this| unsafe {
            let __p = (derived_ptr!(__this, std___pointer_block_In_, __base)
                as *mut std___pointer_block_In_);
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
            ::std::mem::drop(Box::from_raw(__p));
        },
        __destroy: |__this| unsafe {
            let __p = (derived_ptr!(__this, std___pointer_block_In_, __base)
                as *mut std___pointer_block_In_);
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        dispose: |__this| unsafe {
            std___pointer_block_In_::dispose(LvalueRef::bind(
                (derived_ptr!(
                    (__this.as_ptr() as *mut std___control_block),
                    std___pointer_block_In_,
                    __base
                ) as *mut std___pointer_block_In_),
            ))
        },
        deleter: |__this, __a0| unsafe {
            std___control_block::deleter(
                LvalueRef::bind((__this.as_ptr() as *mut std___control_block)),
                __a0,
            )
        },
    };
    pub unsafe fn dispose_virtual(this: LvalueRef<std___pointer_block_In_>) {
        std___control_block::dispose_virtual(LvalueRef::bind(
            (base_ptr!((this.as_ptr() as *mut std___pointer_block_In_), __base)
                as *mut std___control_block),
        ))
    }
}
impl Upcast<std___control_block> for std___pointer_block_In_ {
    unsafe fn upcast(__p: *mut std___pointer_block_In_) -> *mut std___control_block {
        (base_ptr!(__p, __base) as *mut std___control_block)
    }
}
impl Downcast<std___pointer_block_In_> for std___control_block {
    unsafe fn downcast(__p: *mut std___control_block) -> *mut std___pointer_block_In_ {
        (derived_ptr!(__p, std___pointer_block_In_, __base) as *mut std___pointer_block_In_)
    }
}
impl Polymorphic for std___pointer_block_In_ {
    unsafe fn dynamic_cast<__D: 'static>(__p: *mut std___pointer_block_In_) -> *mut __D {
        if __p.is_null() {
            return ::std::ptr::null_mut();
        }
        let __p = (base_ptr!(__p, __base) as *mut std___control_block);
        let __f = (*__p).__vptr.get().__cast;
        __f(__p, ::std::any::TypeId::of::<__D>()) as *mut __D
    }
}
impl std___pointer_block_In_ {
    unsafe fn delete_virtual(__p: *mut std___pointer_block_In_) {
        let __p = (base_ptr!(__p, __base) as *mut std___control_block);
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl std___pointer_block_In_ {
    unsafe fn destroy_virtual(this: LvalueRef<std___pointer_block_In_>) {
        let __p = (this.as_ptr() as *mut std___pointer_block_In_);
        let __p = (base_ptr!(__p, __base) as *mut std___control_block);
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl std___pointer_block_In_ {
    pub unsafe fn constructor_1(this: *mut Self, mut p: *mut In) {
        std___control_block::constructor_1(&raw mut (*this).__base);
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&std___pointer_block_In_::__VTABLE_0));
        (&raw mut (*this).pointer_).write(p);
    }
    pub unsafe fn dispose(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut std___pointer_block_In_);
        {
            let __p = (*this).pointer_;
            if !__p.is_null() {
                let __p = (virtual_base_ptr!(__p, __vbase_ptr) as *mut Io);
                let __f = (*__p).__vptr.get().__delete;
                __f(__p);
            }
        };
    }
    pub unsafe fn constructor_3(this: *mut Self, _a0: LvalueRef<Const<std___pointer_block_In_>>) {
        let _a0 = (_a0.as_ptr() as *const std___pointer_block_In_);
        std___control_block::constructor_3(
            &raw mut (*this).__base,
            LvalueRef::bind(&(*_a0).__base),
        );
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&std___pointer_block_In_::__VTABLE_0));
        (&raw mut (*this).pointer_).write((*_a0).pointer_);
    }
    pub unsafe fn constructor_4(this: *mut Self, _a0: RvalueRef<std___pointer_block_In_>) {
        let _a0 = (_a0.as_ptr() as *mut std___pointer_block_In_);
        std___control_block::constructor_3(
            &raw mut (*this).__base,
            LvalueRef::bind(&mut (*_a0).__base),
        );
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&std___pointer_block_In_::__VTABLE_0));
        (&raw mut (*this).pointer_).write((*_a0).pointer_);
    }
}
impl std_shared_ptr_Io_ {}
impl std_shared_ptr_Io_ {}
impl std_shared_ptr_InOut_ {}
impl std_shared_ptr_In_ {}
pub unsafe fn make_shared_0(__return: *mut std_shared_ptr_InOut_) {
    let mut p: *mut InOut = {
        let __p: *mut InOut = Box::leak(Box::new(<InOut>::zero_init()));
        InOut::constructor_1(__p);
        __p
    };
    std_shared_ptr_InOut_::constructor_3_1(__return, p);
    return;
}
pub unsafe fn make_shared_1(__return: *mut std_shared_ptr_In_) {
    let mut p: *mut In = {
        let __p: *mut In = Box::leak(Box::new(<In>::zero_init()));
        In::constructor_1(__p);
        __p
    };
    std_shared_ptr_In_::constructor_3_1(__return, p);
    return;
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct Z {
    pub z: i32,
}
impl Z {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
}
impl Default for Z {
    fn default() -> Self {
        unsafe { Z { z: 9 } }
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, TriviallyDestructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct A {
    #[not_assigned]
    pub __vbase_ptr: *mut Z,
    pub __vbase: VirtualBase<Z>,
    pub a: i32,
}
impl Upcast<Z> for A {
    unsafe fn upcast(__p: *mut A) -> *mut Z {
        (virtual_base_ptr!(__p, __vbase_ptr) as *mut Z)
    }
}
impl A {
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
            ((*this).__vbase_ptr).write(<Z>::default());
        }
        (&raw mut (*this).a).write(1);
    }
    pub unsafe fn constructor_2(this: *mut Self, _a0: LvalueRef<Const<A>>) {
        Self::constructor_2_base(this, true, _a0)
    }
    pub unsafe fn constructor_2_base(this: *mut Self, __complete: bool, _a0: LvalueRef<Const<A>>) {
        let _a0 = (_a0.as_ptr() as *const A);
        (&raw mut (*this).__vbase_ptr).write(VirtualBase::init(
            &raw mut (*this).__vbase,
            __complete,
            (*this).__vbase_ptr,
        ));
        if __complete {
            ((*this).__vbase_ptr).write((*(*_a0).__vbase_ptr));
        }
        (&raw mut (*this).a).write((*_a0).a);
    }
    pub unsafe fn constructor_3(this: *mut Self, _a0: RvalueRef<A>) {
        Self::constructor_3_base(this, true, _a0)
    }
    pub unsafe fn constructor_3_base(this: *mut Self, __complete: bool, _a0: RvalueRef<A>) {
        let _a0 = (_a0.as_ptr() as *mut A);
        (&raw mut (*this).__vbase_ptr).write(VirtualBase::init(
            &raw mut (*this).__vbase,
            __complete,
            (*this).__vbase_ptr,
        ));
        if __complete {
            ((*this).__vbase_ptr).write((*(*_a0).__vbase_ptr));
        }
        (&raw mut (*this).a).write((*_a0).a);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, TriviallyDestructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct B {
    #[not_assigned]
    pub __vbase_ptr: *mut Z,
    pub __vbase: VirtualBase<Z>,
    #[not_assigned]
    pub __vbase_ptr_1: *mut A,
    pub __vbase_1: VirtualBase<A>,
    pub b: i32,
}
impl Upcast<Z> for B {
    unsafe fn upcast(__p: *mut B) -> *mut Z {
        (virtual_base_ptr!(__p, __vbase_ptr) as *mut Z)
    }
}
impl Upcast<A> for B {
    unsafe fn upcast(__p: *mut B) -> *mut A {
        (virtual_base_ptr!(__p, __vbase_ptr_1) as *mut A)
    }
}
impl B {
    pub unsafe fn self_(this: LvalueRef<Self>) -> LvalueRef<A> {
        let this = (this.as_ptr() as *mut B);
        return LvalueRef::bind(&mut (*(*this).__vbase_ptr_1));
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
        (&raw mut (*this).__vbase_ptr_1).write(VirtualBase::init(
            &raw mut (*this).__vbase_1,
            __complete,
            (*this).__vbase_ptr_1,
        ));
        if __complete {
            ((*this).__vbase_ptr).write(<Z>::default());
        }
        if __complete {
            (&raw mut (*((*this).__vbase_ptr_1)).__vbase_ptr).write((*this).__vbase_ptr);
            A::constructor_1_base((*this).__vbase_ptr_1, false);
        }
        (&raw mut (*this).b).write(2);
    }
    pub unsafe fn constructor_2(this: *mut Self, _a0: LvalueRef<Const<B>>) {
        Self::constructor_2_base(this, true, _a0)
    }
    pub unsafe fn constructor_2_base(this: *mut Self, __complete: bool, _a0: LvalueRef<Const<B>>) {
        let _a0 = (_a0.as_ptr() as *const B);
        (&raw mut (*this).__vbase_ptr).write(VirtualBase::init(
            &raw mut (*this).__vbase,
            __complete,
            (*this).__vbase_ptr,
        ));
        (&raw mut (*this).__vbase_ptr_1).write(VirtualBase::init(
            &raw mut (*this).__vbase_1,
            __complete,
            (*this).__vbase_ptr_1,
        ));
        if __complete {
            ((*this).__vbase_ptr).write((*(*_a0).__vbase_ptr));
        }
        if __complete {
            (&raw mut (*((*this).__vbase_ptr_1)).__vbase_ptr).write((*this).__vbase_ptr);
            A::constructor_2_base(
                (*this).__vbase_ptr_1,
                false,
                LvalueRef::bind((*_a0).__vbase_ptr_1),
            );
        }
        (&raw mut (*this).b).write((*_a0).b);
    }
    pub unsafe fn constructor_3(this: *mut Self, _a0: RvalueRef<B>) {
        Self::constructor_3_base(this, true, _a0)
    }
    pub unsafe fn constructor_3_base(this: *mut Self, __complete: bool, _a0: RvalueRef<B>) {
        let _a0 = (_a0.as_ptr() as *mut B);
        (&raw mut (*this).__vbase_ptr).write(VirtualBase::init(
            &raw mut (*this).__vbase,
            __complete,
            (*this).__vbase_ptr,
        ));
        (&raw mut (*this).__vbase_ptr_1).write(VirtualBase::init(
            &raw mut (*this).__vbase_1,
            __complete,
            (*this).__vbase_ptr_1,
        ));
        if __complete {
            ((*this).__vbase_ptr).write((*(*_a0).__vbase_ptr));
        }
        if __complete {
            (&raw mut (*((*this).__vbase_ptr_1)).__vbase_ptr).write((*this).__vbase_ptr);
            A::constructor_3_base(
                (*this).__vbase_ptr_1,
                false,
                RvalueRef::bind((*_a0).__vbase_ptr_1),
            );
        }
        (&raw mut (*this).b).write((*_a0).b);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, TriviallyDestructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct C {
    #[not_assigned]
    pub __vbase_ptr: *mut Z,
    #[not_assigned]
    pub __vbase: VirtualBase<Z>,
    pub __base: A,
    pub c: i32,
}
impl Upcast<Z> for C {
    unsafe fn upcast(__p: *mut C) -> *mut Z {
        (virtual_base_ptr!(__p, __vbase_ptr) as *mut Z)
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
impl C {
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
            ((*this).__vbase_ptr).write(<Z>::default());
        }
        (&raw mut (*(&raw mut (*this).__base)).__vbase_ptr).write((*this).__vbase_ptr);
        A::constructor_1_base(&raw mut (*this).__base, false);
        (&raw mut (*this).c).write(3);
    }
    pub unsafe fn constructor_2(this: *mut Self, _a0: LvalueRef<Const<C>>) {
        Self::constructor_2_base(this, true, _a0)
    }
    pub unsafe fn constructor_2_base(this: *mut Self, __complete: bool, _a0: LvalueRef<Const<C>>) {
        let _a0 = (_a0.as_ptr() as *const C);
        (&raw mut (*this).__vbase_ptr).write(VirtualBase::init(
            &raw mut (*this).__vbase,
            __complete,
            (*this).__vbase_ptr,
        ));
        if __complete {
            ((*this).__vbase_ptr).write((*(*_a0).__vbase_ptr));
        }
        (&raw mut (*(&raw mut (*this).__base)).__vbase_ptr).write((*this).__vbase_ptr);
        A::constructor_2_base(
            &raw mut (*this).__base,
            false,
            LvalueRef::bind(&(*_a0).__base),
        );
        (&raw mut (*this).c).write((*_a0).c);
    }
    pub unsafe fn constructor_3(this: *mut Self, _a0: RvalueRef<C>) {
        Self::constructor_3_base(this, true, _a0)
    }
    pub unsafe fn constructor_3_base(this: *mut Self, __complete: bool, _a0: RvalueRef<C>) {
        let _a0 = (_a0.as_ptr() as *mut C);
        (&raw mut (*this).__vbase_ptr).write(VirtualBase::init(
            &raw mut (*this).__vbase,
            __complete,
            (*this).__vbase_ptr,
        ));
        if __complete {
            ((*this).__vbase_ptr).write((*(*_a0).__vbase_ptr));
        }
        (&raw mut (*(&raw mut (*this).__base)).__vbase_ptr).write((*this).__vbase_ptr);
        A::constructor_3_base(
            &raw mut (*this).__base,
            false,
            RvalueRef::bind(&mut (*_a0).__base),
        );
        (&raw mut (*this).c).write((*_a0).c);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, TriviallyDestructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct D {
    #[not_assigned]
    pub __vbase_ptr: *mut Z,
    #[not_assigned]
    pub __vbase: VirtualBase<Z>,
    #[not_assigned]
    pub __vbase_ptr_1: *mut A,
    #[not_assigned]
    pub __vbase_1: VirtualBase<A>,
    pub __base: B,
    pub m: C,
    pub d: i32,
    pub end: i32,
}
impl Upcast<Z> for D {
    unsafe fn upcast(__p: *mut D) -> *mut Z {
        (virtual_base_ptr!(__p, __vbase_ptr) as *mut Z)
    }
}
impl Upcast<A> for D {
    unsafe fn upcast(__p: *mut D) -> *mut A {
        (virtual_base_ptr!(__p, __vbase_ptr_1) as *mut A)
    }
}
impl Upcast<B> for D {
    unsafe fn upcast(__p: *mut D) -> *mut B {
        (base_ptr!(__p, __base) as *mut B)
    }
}
impl Downcast<D> for B {
    unsafe fn downcast(__p: *mut B) -> *mut D {
        (derived_ptr!(__p, D, __base) as *mut D)
    }
}
impl D {
    pub unsafe fn constructor_1(this: *mut Self) {
        Self::constructor_1_base(this, true)
    }
    pub unsafe fn constructor_1_base(this: *mut Self, __complete: bool) {
        (&raw mut (*this).__vbase_ptr).write(VirtualBase::init(
            &raw mut (*this).__vbase,
            __complete,
            (*this).__vbase_ptr,
        ));
        (&raw mut (*this).__vbase_ptr_1).write(VirtualBase::init(
            &raw mut (*this).__vbase_1,
            __complete,
            (*this).__vbase_ptr_1,
        ));
        if __complete {
            ((*this).__vbase_ptr).write(<Z>::default());
        }
        if __complete {
            (&raw mut (*((*this).__vbase_ptr_1)).__vbase_ptr).write((*this).__vbase_ptr);
            A::constructor_1_base((*this).__vbase_ptr_1, false);
        }
        (&raw mut (*(&raw mut (*this).__base)).__vbase_ptr).write((*this).__vbase_ptr);
        (&raw mut (*(&raw mut (*this).__base)).__vbase_ptr_1).write((*this).__vbase_ptr_1);
        B::constructor_1_base(&raw mut (*this).__base, false);
        C::constructor_1(&raw mut (*this).m);
        (&raw mut (*this).d).write(4);
        (&raw mut (*this).end).write(77);
    }
    pub unsafe fn constructor_2(this: *mut Self, mut q: i32) {
        Self::constructor_2_base(this, true, q)
    }
    pub unsafe fn constructor_2_base(this: *mut Self, __complete: bool, mut q: i32) {
        D::constructor_1_base(this, __complete);
        (*(*this).__vbase_ptr).z = q;
    }
    pub unsafe fn constructor_4(this: *mut Self, _a0: LvalueRef<Const<D>>) {
        Self::constructor_4_base(this, true, _a0)
    }
    pub unsafe fn constructor_4_base(this: *mut Self, __complete: bool, _a0: LvalueRef<Const<D>>) {
        let _a0 = (_a0.as_ptr() as *const D);
        (&raw mut (*this).__vbase_ptr).write(VirtualBase::init(
            &raw mut (*this).__vbase,
            __complete,
            (*this).__vbase_ptr,
        ));
        (&raw mut (*this).__vbase_ptr_1).write(VirtualBase::init(
            &raw mut (*this).__vbase_1,
            __complete,
            (*this).__vbase_ptr_1,
        ));
        if __complete {
            ((*this).__vbase_ptr).write((*(*_a0).__vbase_ptr));
        }
        if __complete {
            (&raw mut (*((*this).__vbase_ptr_1)).__vbase_ptr).write((*this).__vbase_ptr);
            A::constructor_2_base(
                (*this).__vbase_ptr_1,
                false,
                LvalueRef::bind((*_a0).__vbase_ptr_1),
            );
        }
        (&raw mut (*(&raw mut (*this).__base)).__vbase_ptr).write((*this).__vbase_ptr);
        (&raw mut (*(&raw mut (*this).__base)).__vbase_ptr_1).write((*this).__vbase_ptr_1);
        B::constructor_2_base(
            &raw mut (*this).__base,
            false,
            LvalueRef::bind(&(*_a0).__base),
        );
        C::constructor_2(&raw mut (*this).m, LvalueRef::bind(&(*_a0).m));
        (&raw mut (*this).d).write((*_a0).d);
        (&raw mut (*this).end).write((*_a0).end);
    }
    pub unsafe fn constructor_5(this: *mut Self, _a0: RvalueRef<D>) {
        Self::constructor_5_base(this, true, _a0)
    }
    pub unsafe fn constructor_5_base(this: *mut Self, __complete: bool, _a0: RvalueRef<D>) {
        let _a0 = (_a0.as_ptr() as *mut D);
        (&raw mut (*this).__vbase_ptr).write(VirtualBase::init(
            &raw mut (*this).__vbase,
            __complete,
            (*this).__vbase_ptr,
        ));
        (&raw mut (*this).__vbase_ptr_1).write(VirtualBase::init(
            &raw mut (*this).__vbase_1,
            __complete,
            (*this).__vbase_ptr_1,
        ));
        if __complete {
            ((*this).__vbase_ptr).write((*(*_a0).__vbase_ptr));
        }
        if __complete {
            (&raw mut (*((*this).__vbase_ptr_1)).__vbase_ptr).write((*this).__vbase_ptr);
            A::constructor_3_base(
                (*this).__vbase_ptr_1,
                false,
                RvalueRef::bind((*_a0).__vbase_ptr_1),
            );
        }
        (&raw mut (*(&raw mut (*this).__base)).__vbase_ptr).write((*this).__vbase_ptr);
        (&raw mut (*(&raw mut (*this).__base)).__vbase_ptr_1).write((*this).__vbase_ptr_1);
        B::constructor_3_base(
            &raw mut (*this).__base,
            false,
            RvalueRef::bind(&mut (*_a0).__base),
        );
        C::constructor_3(&raw mut (*this).m, RvalueRef::bind(&mut (*_a0).m));
        (&raw mut (*this).d).write((*_a0).d);
        (&raw mut (*this).end).write((*_a0).end);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
pub struct Io {
    pub __vptr: VPtr<Io_VTable>,
    pub state: i32,
}
pub struct Io_VTable {
    pub __type: TypeInfo,
    pub __cast: unsafe fn(*mut Io, ::std::any::TypeId) -> *mut (),
    pub __delete: unsafe fn(*mut Io),
    pub __destroy: unsafe fn(*mut Io),
}
impl Io {
    const __VTABLE_0: Io_VTable = Io_VTable {
        __type: TypeInfo::of::<Io>(c"2Io"),
        __cast: |__this, __type| unsafe {
            let __p = __this;
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<Io>() {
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
    };
}
impl Polymorphic for Io {
    unsafe fn dynamic_cast<__D: 'static>(__p: *mut Io) -> *mut __D {
        if __p.is_null() {
            return ::std::ptr::null_mut();
        }
        let __p = (__p as *mut Io);
        let __f = (*__p).__vptr.get().__cast;
        __f(__p, ::std::any::TypeId::of::<__D>()) as *mut __D
    }
}
impl Io {
    unsafe fn delete_virtual(__p: *mut Io) {
        let __p = (__p as *mut Io);
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl Io {
    unsafe fn destroy_virtual(this: LvalueRef<Io>) {
        let __p = (this.as_ptr() as *mut Io);
        let __p = (__p as *mut Io);
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl Io {
    pub unsafe fn constructor_2(this: *mut Self, _a0: LvalueRef<Const<Io>>) {
        let _a0 = (_a0.as_ptr() as *const Io);
        (&raw mut (*this).__vptr).write(VPtr::new(&Io::__VTABLE_0));
        (&raw mut (*this).state).write((*_a0).state);
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).__vptr).write(VPtr::new(&Io::__VTABLE_0));
        (&raw mut (*this).state).write(0);
    }
}
impl Destructible for Io {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut Io);
        (&raw mut (*this).__vptr).write(VPtr::new(&Io::__VTABLE_0));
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
pub struct In {
    #[not_assigned]
    pub __vbase_ptr: *mut Io,
    pub __vbase: VirtualBase<Io>,
    pub __vptr: VPtr<In_VTable>,
}
pub struct In_VTable {
    pub __type: TypeInfo,
    pub __cast: unsafe fn(*mut In, ::std::any::TypeId) -> *mut (),
    pub read: unsafe fn(LvalueRef<In>) -> i32,
}
impl In {
    const __VTABLE_0: Io_VTable = Io_VTable {
        __type: TypeInfo::of::<In>(c"2In"),
        __cast: |__this, __type| unsafe {
            let __p = (VirtualBase::<Io>::owner(__this as *mut _) as *mut In);
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<In>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<Io>() {
                return (virtual_base_ptr!(__p, __vbase_ptr) as *mut Io).cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |__this| unsafe {
            let __p = (VirtualBase::<Io>::owner(__this as *mut _) as *mut In);
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
            ::std::mem::drop(Box::from_raw(__p));
        },
        __destroy: |__this| unsafe {
            let __p = (VirtualBase::<Io>::owner(__this as *mut _) as *mut In);
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
    };
    const __VTABLE_1: In_VTable = In_VTable {
        __type: TypeInfo::of::<In>(c"2In"),
        __cast: |__this, __type| unsafe {
            let __p = __this;
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<In>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<Io>() {
                return (virtual_base_ptr!(__p, __vbase_ptr) as *mut Io).cast();
            }
            ::core::ptr::null_mut()
        },
        read: |__this| unsafe { In::read(LvalueRef::bind((__this.as_ptr() as *mut In))) },
    };
    pub unsafe fn read_virtual(this: LvalueRef<In>) -> i32 {
        let __f = (*(this.as_ptr() as *mut In)).__vptr.get().read;
        __f(this)
    }
}
impl Upcast<Io> for In {
    unsafe fn upcast(__p: *mut In) -> *mut Io {
        (virtual_base_ptr!(__p, __vbase_ptr) as *mut Io)
    }
}
impl Polymorphic for In {
    unsafe fn dynamic_cast<__D: 'static>(__p: *mut In) -> *mut __D {
        if __p.is_null() {
            return ::std::ptr::null_mut();
        }
        let __p = (virtual_base_ptr!(__p, __vbase_ptr) as *mut Io);
        let __f = (*__p).__vptr.get().__cast;
        __f(__p, ::std::any::TypeId::of::<__D>()) as *mut __D
    }
}
impl In {
    unsafe fn delete_virtual(__p: *mut In) {
        let __p = (virtual_base_ptr!(__p, __vbase_ptr) as *mut Io);
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl In {
    unsafe fn destroy_virtual(this: LvalueRef<In>) {
        let __p = (this.as_ptr() as *mut In);
        let __p = (virtual_base_ptr!(__p, __vbase_ptr) as *mut Io);
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl In {
    pub unsafe fn read(this: LvalueRef<Self>) -> i32 {
        let this = (this.as_ptr() as *mut In);
        return (*(*(*this).__vbase_ptr).state.prefix_inc());
    }
    pub unsafe fn constructor_2(this: *mut Self, _a0: LvalueRef<Const<In>>) {
        Self::constructor_2_base(this, true, _a0)
    }
    pub unsafe fn constructor_2_base(this: *mut Self, __complete: bool, _a0: LvalueRef<Const<In>>) {
        let _a0 = (_a0.as_ptr() as *const In);
        (&raw mut (*this).__vbase_ptr).write(VirtualBase::init(
            &raw mut (*this).__vbase,
            __complete,
            (*this).__vbase_ptr,
        ));
        if __complete {
            Io::constructor_2((*this).__vbase_ptr, LvalueRef::bind((*_a0).__vbase_ptr));
        }
        VirtualBase::set_owner((*this).__vbase_ptr, this);
        (&raw mut (*(*this).__vbase_ptr).__vptr).write(VPtr::new(&In::__VTABLE_0));
        (&raw mut (*this).__vptr).write(VPtr::new(&In::__VTABLE_1));
    }
    pub unsafe fn constructor_3(this: *mut Self, _a0: RvalueRef<In>) {
        Self::constructor_3_base(this, true, _a0)
    }
    pub unsafe fn constructor_3_base(this: *mut Self, __complete: bool, _a0: RvalueRef<In>) {
        let _a0 = (_a0.as_ptr() as *mut In);
        (&raw mut (*this).__vbase_ptr).write(VirtualBase::init(
            &raw mut (*this).__vbase,
            __complete,
            (*this).__vbase_ptr,
        ));
        if __complete {
            Io::constructor_2((*this).__vbase_ptr, LvalueRef::bind((*_a0).__vbase_ptr));
        }
        VirtualBase::set_owner((*this).__vbase_ptr, this);
        (&raw mut (*(*this).__vbase_ptr).__vptr).write(VPtr::new(&In::__VTABLE_0));
        (&raw mut (*this).__vptr).write(VPtr::new(&In::__VTABLE_1));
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
            Io::constructor_1((*this).__vbase_ptr);
        }
        VirtualBase::set_owner((*this).__vbase_ptr, this);
        (&raw mut (*(*this).__vbase_ptr).__vptr).write(VPtr::new(&In::__VTABLE_0));
        (&raw mut (*this).__vptr).write(VPtr::new(&In::__VTABLE_1));
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[virtual_delete]
#[memberwise(copy_assign, move_assign)]
pub struct Out {
    #[not_assigned]
    pub __vbase_ptr: *mut Io,
    pub __vbase: VirtualBase<Io>,
    pub __vptr: VPtr<Out_VTable>,
}
pub struct Out_VTable {
    pub __type: TypeInfo,
    pub __cast: unsafe fn(*mut Out, ::std::any::TypeId) -> *mut (),
    pub write: unsafe fn(LvalueRef<Out>, i32),
}
impl Out {
    const __VTABLE_0: Io_VTable = Io_VTable {
        __type: TypeInfo::of::<Out>(c"3Out"),
        __cast: |__this, __type| unsafe {
            let __p = (VirtualBase::<Io>::owner(__this as *mut _) as *mut Out);
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<Out>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<Io>() {
                return (virtual_base_ptr!(__p, __vbase_ptr) as *mut Io).cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |__this| unsafe {
            let __p = (VirtualBase::<Io>::owner(__this as *mut _) as *mut Out);
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
            ::std::mem::drop(Box::from_raw(__p));
        },
        __destroy: |__this| unsafe {
            let __p = (VirtualBase::<Io>::owner(__this as *mut _) as *mut Out);
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
    };
    const __VTABLE_1: Out_VTable = Out_VTable {
        __type: TypeInfo::of::<Out>(c"3Out"),
        __cast: |__this, __type| unsafe {
            let __p = __this;
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<Out>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<Io>() {
                return (virtual_base_ptr!(__p, __vbase_ptr) as *mut Io).cast();
            }
            ::core::ptr::null_mut()
        },
        write: |__this, __a0| unsafe {
            Out::write(LvalueRef::bind((__this.as_ptr() as *mut Out)), __a0)
        },
    };
    pub unsafe fn write_virtual(this: LvalueRef<Out>, __a0: i32) {
        let __f = (*(this.as_ptr() as *mut Out)).__vptr.get().write;
        __f(this, __a0)
    }
}
impl Upcast<Io> for Out {
    unsafe fn upcast(__p: *mut Out) -> *mut Io {
        (virtual_base_ptr!(__p, __vbase_ptr) as *mut Io)
    }
}
impl Polymorphic for Out {
    unsafe fn dynamic_cast<__D: 'static>(__p: *mut Out) -> *mut __D {
        if __p.is_null() {
            return ::std::ptr::null_mut();
        }
        let __p = (virtual_base_ptr!(__p, __vbase_ptr) as *mut Io);
        let __f = (*__p).__vptr.get().__cast;
        __f(__p, ::std::any::TypeId::of::<__D>()) as *mut __D
    }
}
impl Out {
    unsafe fn delete_virtual(__p: *mut Out) {
        let __p = (virtual_base_ptr!(__p, __vbase_ptr) as *mut Io);
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl Out {
    unsafe fn destroy_virtual(this: LvalueRef<Out>) {
        let __p = (this.as_ptr() as *mut Out);
        let __p = (virtual_base_ptr!(__p, __vbase_ptr) as *mut Io);
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl Out {
    pub unsafe fn write(this: LvalueRef<Self>, mut x: i32) {
        let this = (this.as_ptr() as *mut Out);
        (*(*this).__vbase_ptr).state += x;
    }
    pub unsafe fn constructor_2(this: *mut Self, _a0: LvalueRef<Const<Out>>) {
        Self::constructor_2_base(this, true, _a0)
    }
    pub unsafe fn constructor_2_base(
        this: *mut Self,
        __complete: bool,
        _a0: LvalueRef<Const<Out>>,
    ) {
        let _a0 = (_a0.as_ptr() as *const Out);
        (&raw mut (*this).__vbase_ptr).write(VirtualBase::init(
            &raw mut (*this).__vbase,
            __complete,
            (*this).__vbase_ptr,
        ));
        if __complete {
            Io::constructor_2((*this).__vbase_ptr, LvalueRef::bind((*_a0).__vbase_ptr));
        }
        VirtualBase::set_owner((*this).__vbase_ptr, this);
        (&raw mut (*(*this).__vbase_ptr).__vptr).write(VPtr::new(&Out::__VTABLE_0));
        (&raw mut (*this).__vptr).write(VPtr::new(&Out::__VTABLE_1));
    }
    pub unsafe fn constructor_3(this: *mut Self, _a0: RvalueRef<Out>) {
        Self::constructor_3_base(this, true, _a0)
    }
    pub unsafe fn constructor_3_base(this: *mut Self, __complete: bool, _a0: RvalueRef<Out>) {
        let _a0 = (_a0.as_ptr() as *mut Out);
        (&raw mut (*this).__vbase_ptr).write(VirtualBase::init(
            &raw mut (*this).__vbase,
            __complete,
            (*this).__vbase_ptr,
        ));
        if __complete {
            Io::constructor_2((*this).__vbase_ptr, LvalueRef::bind((*_a0).__vbase_ptr));
        }
        VirtualBase::set_owner((*this).__vbase_ptr, this);
        (&raw mut (*(*this).__vbase_ptr).__vptr).write(VPtr::new(&Out::__VTABLE_0));
        (&raw mut (*this).__vptr).write(VPtr::new(&Out::__VTABLE_1));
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
            Io::constructor_1((*this).__vbase_ptr);
        }
        VirtualBase::set_owner((*this).__vbase_ptr, this);
        (&raw mut (*(*this).__vbase_ptr).__vptr).write(VPtr::new(&Out::__VTABLE_0));
        (&raw mut (*this).__vptr).write(VPtr::new(&Out::__VTABLE_1));
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[virtual_delete]
#[memberwise(copy_assign, move_assign)]
pub struct InOut {
    #[not_assigned]
    pub __vbase_ptr: *mut Io,
    #[not_assigned]
    pub __vbase: VirtualBase<Io>,
    pub __base: In,
    pub __base_1: Out,
}
impl InOut {
    const __VTABLE_0: Io_VTable = Io_VTable {
        __type: TypeInfo::of::<InOut>(c"5InOut"),
        __cast: |__this, __type| unsafe {
            let __p = (VirtualBase::<Io>::owner(__this as *mut _) as *mut InOut);
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<InOut>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<Io>() {
                return (virtual_base_ptr!(__p, __vbase_ptr) as *mut Io).cast();
            }
            if __type == ::std::any::TypeId::of::<In>() {
                return (base_ptr!(__p, __base) as *mut In).cast();
            }
            if __type == ::std::any::TypeId::of::<Out>() {
                return (base_ptr!(__p, __base_1) as *mut Out).cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |__this| unsafe {
            let __p = (VirtualBase::<Io>::owner(__this as *mut _) as *mut InOut);
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
            ::std::mem::drop(Box::from_raw(__p));
        },
        __destroy: |__this| unsafe {
            let __p = (VirtualBase::<Io>::owner(__this as *mut _) as *mut InOut);
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
    };
    const __VTABLE_1: In_VTable = In_VTable {
        __type: TypeInfo::of::<InOut>(c"5InOut"),
        __cast: |__this, __type| unsafe {
            let __p = (derived_ptr!(__this, InOut, __base) as *mut InOut);
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<InOut>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<Io>() {
                return (virtual_base_ptr!(__p, __vbase_ptr) as *mut Io).cast();
            }
            if __type == ::std::any::TypeId::of::<In>() {
                return (base_ptr!(__p, __base) as *mut In).cast();
            }
            if __type == ::std::any::TypeId::of::<Out>() {
                return (base_ptr!(__p, __base_1) as *mut Out).cast();
            }
            ::core::ptr::null_mut()
        },
        read: |__this| unsafe { In::read(LvalueRef::bind((__this.as_ptr() as *mut In))) },
    };
    const __VTABLE_2: Out_VTable = Out_VTable {
        __type: TypeInfo::of::<InOut>(c"5InOut"),
        __cast: |__this, __type| unsafe {
            let __p = (derived_ptr!(__this, InOut, __base_1) as *mut InOut);
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<InOut>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<Io>() {
                return (virtual_base_ptr!(__p, __vbase_ptr) as *mut Io).cast();
            }
            if __type == ::std::any::TypeId::of::<In>() {
                return (base_ptr!(__p, __base) as *mut In).cast();
            }
            if __type == ::std::any::TypeId::of::<Out>() {
                return (base_ptr!(__p, __base_1) as *mut Out).cast();
            }
            ::core::ptr::null_mut()
        },
        write: |__this, __a0| unsafe {
            InOut::write(
                LvalueRef::bind(
                    (derived_ptr!((__this.as_ptr() as *mut Out), InOut, __base_1) as *mut InOut),
                ),
                __a0,
            )
        },
    };
    pub unsafe fn write_virtual(this: LvalueRef<InOut>, __a0: i32) {
        Out::write_virtual(
            LvalueRef::bind((base_ptr!((this.as_ptr() as *mut InOut), __base_1) as *mut Out)),
            __a0,
        )
    }
}
impl Upcast<Io> for InOut {
    unsafe fn upcast(__p: *mut InOut) -> *mut Io {
        (virtual_base_ptr!(__p, __vbase_ptr) as *mut Io)
    }
}
impl Upcast<In> for InOut {
    unsafe fn upcast(__p: *mut InOut) -> *mut In {
        (base_ptr!(__p, __base) as *mut In)
    }
}
impl Downcast<InOut> for In {
    unsafe fn downcast(__p: *mut In) -> *mut InOut {
        (derived_ptr!(__p, InOut, __base) as *mut InOut)
    }
}
impl Upcast<Out> for InOut {
    unsafe fn upcast(__p: *mut InOut) -> *mut Out {
        (base_ptr!(__p, __base_1) as *mut Out)
    }
}
impl Downcast<InOut> for Out {
    unsafe fn downcast(__p: *mut Out) -> *mut InOut {
        (derived_ptr!(__p, InOut, __base_1) as *mut InOut)
    }
}
impl Polymorphic for InOut {
    unsafe fn dynamic_cast<__D: 'static>(__p: *mut InOut) -> *mut __D {
        if __p.is_null() {
            return ::std::ptr::null_mut();
        }
        let __p = (virtual_base_ptr!(__p, __vbase_ptr) as *mut Io);
        let __f = (*__p).__vptr.get().__cast;
        __f(__p, ::std::any::TypeId::of::<__D>()) as *mut __D
    }
}
impl InOut {
    unsafe fn delete_virtual(__p: *mut InOut) {
        let __p = (virtual_base_ptr!(__p, __vbase_ptr) as *mut Io);
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl InOut {
    unsafe fn destroy_virtual(this: LvalueRef<InOut>) {
        let __p = (this.as_ptr() as *mut InOut);
        let __p = (virtual_base_ptr!(__p, __vbase_ptr) as *mut Io);
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl InOut {
    pub unsafe fn write(this: LvalueRef<Self>, mut x: i32) {
        let this = (this.as_ptr() as *mut InOut);
        (*(*this).__vbase_ptr).state += ((2) * (x));
    }
    pub unsafe fn constructor_2(this: *mut Self, _a0: LvalueRef<Const<InOut>>) {
        Self::constructor_2_base(this, true, _a0)
    }
    pub unsafe fn constructor_2_base(
        this: *mut Self,
        __complete: bool,
        _a0: LvalueRef<Const<InOut>>,
    ) {
        let _a0 = (_a0.as_ptr() as *const InOut);
        (&raw mut (*this).__vbase_ptr).write(VirtualBase::init(
            &raw mut (*this).__vbase,
            __complete,
            (*this).__vbase_ptr,
        ));
        if __complete {
            Io::constructor_2((*this).__vbase_ptr, LvalueRef::bind((*_a0).__vbase_ptr));
        }
        (&raw mut (*(&raw mut (*this).__base)).__vbase_ptr).write((*this).__vbase_ptr);
        In::constructor_2_base(
            &raw mut (*this).__base,
            false,
            LvalueRef::bind(&(*_a0).__base),
        );
        (&raw mut (*(&raw mut (*this).__base_1)).__vbase_ptr).write((*this).__vbase_ptr);
        Out::constructor_2_base(
            &raw mut (*this).__base_1,
            false,
            LvalueRef::bind(&(*_a0).__base_1),
        );
        VirtualBase::set_owner((*this).__vbase_ptr, this);
        (&raw mut (*(*this).__vbase_ptr).__vptr).write(VPtr::new(&InOut::__VTABLE_0));
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&InOut::__VTABLE_1));
        (&raw mut (*this).__base_1.__vptr).write(VPtr::new(&InOut::__VTABLE_2));
    }
    pub unsafe fn constructor_3(this: *mut Self, _a0: RvalueRef<InOut>) {
        Self::constructor_3_base(this, true, _a0)
    }
    pub unsafe fn constructor_3_base(this: *mut Self, __complete: bool, _a0: RvalueRef<InOut>) {
        let _a0 = (_a0.as_ptr() as *mut InOut);
        (&raw mut (*this).__vbase_ptr).write(VirtualBase::init(
            &raw mut (*this).__vbase,
            __complete,
            (*this).__vbase_ptr,
        ));
        if __complete {
            Io::constructor_2((*this).__vbase_ptr, LvalueRef::bind((*_a0).__vbase_ptr));
        }
        (&raw mut (*(&raw mut (*this).__base)).__vbase_ptr).write((*this).__vbase_ptr);
        In::constructor_3_base(
            &raw mut (*this).__base,
            false,
            RvalueRef::bind(&mut (*_a0).__base),
        );
        (&raw mut (*(&raw mut (*this).__base_1)).__vbase_ptr).write((*this).__vbase_ptr);
        Out::constructor_3_base(
            &raw mut (*this).__base_1,
            false,
            RvalueRef::bind(&mut (*_a0).__base_1),
        );
        VirtualBase::set_owner((*this).__vbase_ptr, this);
        (&raw mut (*(*this).__vbase_ptr).__vptr).write(VPtr::new(&InOut::__VTABLE_0));
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&InOut::__VTABLE_1));
        (&raw mut (*this).__base_1.__vptr).write(VPtr::new(&InOut::__VTABLE_2));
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
            Io::constructor_1((*this).__vbase_ptr);
        }
        (&raw mut (*(&raw mut (*this).__base)).__vbase_ptr).write((*this).__vbase_ptr);
        In::constructor_1_base(&raw mut (*this).__base, false);
        (&raw mut (*(&raw mut (*this).__base_1)).__vbase_ptr).write((*this).__vbase_ptr);
        Out::constructor_1_base(&raw mut (*this).__base_1, false);
        VirtualBase::set_owner((*this).__vbase_ptr, this);
        (&raw mut (*(*this).__vbase_ptr).__vptr).write(VPtr::new(&InOut::__VTABLE_0));
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&InOut::__VTABLE_1));
        (&raw mut (*this).__base_1.__vptr).write(VPtr::new(&InOut::__VTABLE_2));
    }
}
#[repr(C)]
#[derive(TypeTraits, CppRecord, Destructible, TriviallyDestructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct I1 {
    pub __vptr: VPtr<I1_VTable>,
}
pub struct I1_VTable {
    pub __type: TypeInfo,
    pub __cast: unsafe fn(*mut I1, ::std::any::TypeId) -> *mut (),
    pub f: unsafe fn(LvalueRef<I1>) -> i32,
}
impl I1 {
    const __VTABLE_0: I1_VTable = I1_VTable {
        __type: TypeInfo::of::<I1>(c"2I1"),
        __cast: |__this, __type| unsafe {
            let __p = __this;
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<I1>() {
                return __p.cast();
            }
            ::core::ptr::null_mut()
        },
        f: |__this| pure_virtual_call(),
    };
    pub unsafe fn f_virtual(this: LvalueRef<I1>) -> i32 {
        let __f = (*(this.as_ptr() as *mut I1)).__vptr.get().f;
        __f(this)
    }
}
impl Polymorphic for I1 {
    unsafe fn dynamic_cast<__D: 'static>(__p: *mut I1) -> *mut __D {
        if __p.is_null() {
            return ::std::ptr::null_mut();
        }
        let __p = (__p as *mut I1);
        let __f = (*__p).__vptr.get().__cast;
        __f(__p, ::std::any::TypeId::of::<__D>()) as *mut __D
    }
}
impl I1 {
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).__vptr).write(VPtr::new(&I1::__VTABLE_0));
    }
    pub unsafe fn constructor_2(this: *mut Self, _a0: LvalueRef<Const<I1>>) {
        let _a0 = (_a0.as_ptr() as *const I1);
        (&raw mut (*this).__vptr).write(VPtr::new(&I1::__VTABLE_0));
    }
    pub unsafe fn constructor_3(this: *mut Self, _a0: RvalueRef<I1>) {
        let _a0 = (_a0.as_ptr() as *mut I1);
        (&raw mut (*this).__vptr).write(VPtr::new(&I1::__VTABLE_0));
    }
}
#[repr(C)]
#[derive(TypeTraits, CppRecord, Destructible, TriviallyDestructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct I2 {
    #[not_assigned]
    pub __vbase_ptr: *mut I1,
    pub __vbase: VirtualBase<I1>,
    pub __vptr: VPtr<I2_VTable>,
}
pub struct I2_VTable {
    pub __type: TypeInfo,
    pub __cast: unsafe fn(*mut I2, ::std::any::TypeId) -> *mut (),
    pub g: unsafe fn(LvalueRef<I2>) -> i32,
}
impl I2 {
    const __VTABLE_0: I1_VTable = I1_VTable {
        __type: TypeInfo::of::<I2>(c"2I2"),
        __cast: |__this, __type| unsafe {
            let __p = (VirtualBase::<I1>::owner(__this as *mut _) as *mut I2);
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<I2>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<I1>() {
                return (virtual_base_ptr!(__p, __vbase_ptr) as *mut I1).cast();
            }
            ::core::ptr::null_mut()
        },
        f: |__this| pure_virtual_call(),
    };
    const __VTABLE_1: I2_VTable = I2_VTable {
        __type: TypeInfo::of::<I2>(c"2I2"),
        __cast: |__this, __type| unsafe {
            let __p = __this;
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<I2>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<I1>() {
                return (virtual_base_ptr!(__p, __vbase_ptr) as *mut I1).cast();
            }
            ::core::ptr::null_mut()
        },
        g: |__this| pure_virtual_call(),
    };
    pub unsafe fn g_virtual(this: LvalueRef<I2>) -> i32 {
        let __f = (*(this.as_ptr() as *mut I2)).__vptr.get().g;
        __f(this)
    }
}
impl Upcast<I1> for I2 {
    unsafe fn upcast(__p: *mut I2) -> *mut I1 {
        (virtual_base_ptr!(__p, __vbase_ptr) as *mut I1)
    }
}
impl Polymorphic for I2 {
    unsafe fn dynamic_cast<__D: 'static>(__p: *mut I2) -> *mut __D {
        if __p.is_null() {
            return ::std::ptr::null_mut();
        }
        let __p = (virtual_base_ptr!(__p, __vbase_ptr) as *mut I1);
        let __f = (*__p).__vptr.get().__cast;
        __f(__p, ::std::any::TypeId::of::<__D>()) as *mut __D
    }
}
impl I2 {
    pub unsafe fn constructor_1(this: *mut Self) {
        Self::constructor_1_base(this, true)
    }
    pub unsafe fn constructor_1_base(this: *mut Self, __complete: bool) {
        (&raw mut (*this).__vbase_ptr).write(VirtualBase::init(
            &raw mut (*this).__vbase,
            __complete,
            (*this).__vbase_ptr,
        ));
        VirtualBase::set_owner((*this).__vbase_ptr, this);
        (&raw mut (*(*this).__vbase_ptr).__vptr).write(VPtr::new(&I2::__VTABLE_0));
        (&raw mut (*this).__vptr).write(VPtr::new(&I2::__VTABLE_1));
    }
    pub unsafe fn constructor_2(this: *mut Self, _a0: LvalueRef<Const<I2>>) {
        Self::constructor_2_base(this, true, _a0)
    }
    pub unsafe fn constructor_2_base(this: *mut Self, __complete: bool, _a0: LvalueRef<Const<I2>>) {
        let _a0 = (_a0.as_ptr() as *const I2);
        (&raw mut (*this).__vbase_ptr).write(VirtualBase::init(
            &raw mut (*this).__vbase,
            __complete,
            (*this).__vbase_ptr,
        ));
        VirtualBase::set_owner((*this).__vbase_ptr, this);
        (&raw mut (*(*this).__vbase_ptr).__vptr).write(VPtr::new(&I2::__VTABLE_0));
        (&raw mut (*this).__vptr).write(VPtr::new(&I2::__VTABLE_1));
    }
    pub unsafe fn constructor_3(this: *mut Self, _a0: RvalueRef<I2>) {
        Self::constructor_3_base(this, true, _a0)
    }
    pub unsafe fn constructor_3_base(this: *mut Self, __complete: bool, _a0: RvalueRef<I2>) {
        let _a0 = (_a0.as_ptr() as *mut I2);
        (&raw mut (*this).__vbase_ptr).write(VirtualBase::init(
            &raw mut (*this).__vbase,
            __complete,
            (*this).__vbase_ptr,
        ));
        VirtualBase::set_owner((*this).__vbase_ptr, this);
        (&raw mut (*(*this).__vbase_ptr).__vptr).write(VPtr::new(&I2::__VTABLE_0));
        (&raw mut (*this).__vptr).write(VPtr::new(&I2::__VTABLE_1));
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, TriviallyDestructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct Impl {
    #[not_assigned]
    pub __vbase_ptr: *mut I1,
    pub __vbase: VirtualBase<I1>,
}
impl Impl {
    const __VTABLE_0: I1_VTable = I1_VTable {
        __type: TypeInfo::of::<Impl>(c"4Impl"),
        __cast: |__this, __type| unsafe {
            let __p = (VirtualBase::<I1>::owner(__this as *mut _) as *mut Impl);
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<Impl>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<I1>() {
                return (virtual_base_ptr!(__p, __vbase_ptr) as *mut I1).cast();
            }
            ::core::ptr::null_mut()
        },
        f: |__this| unsafe {
            Impl::f(LvalueRef::bind(
                (VirtualBase::<I1>::owner((__this.as_ptr() as *mut I1) as *mut _) as *mut Impl),
            ))
        },
    };
    pub unsafe fn f_virtual(this: LvalueRef<Impl>) -> i32 {
        I1::f_virtual(LvalueRef::bind(
            (virtual_base_ptr!((this.as_ptr() as *mut Impl), __vbase_ptr) as *mut I1),
        ))
    }
}
impl Upcast<I1> for Impl {
    unsafe fn upcast(__p: *mut Impl) -> *mut I1 {
        (virtual_base_ptr!(__p, __vbase_ptr) as *mut I1)
    }
}
impl Polymorphic for Impl {
    unsafe fn dynamic_cast<__D: 'static>(__p: *mut Impl) -> *mut __D {
        if __p.is_null() {
            return ::std::ptr::null_mut();
        }
        let __p = (virtual_base_ptr!(__p, __vbase_ptr) as *mut I1);
        let __f = (*__p).__vptr.get().__cast;
        __f(__p, ::std::any::TypeId::of::<__D>()) as *mut __D
    }
}
impl Impl {
    pub unsafe fn f(this: LvalueRef<Self>) -> i32 {
        let this = (this.as_ptr() as *mut Impl);
        return 42;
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
            I1::constructor_1((*this).__vbase_ptr);
        }
        VirtualBase::set_owner((*this).__vbase_ptr, this);
        (&raw mut (*(*this).__vbase_ptr).__vptr).write(VPtr::new(&Impl::__VTABLE_0));
    }
    pub unsafe fn constructor_2(this: *mut Self, _a0: LvalueRef<Const<Impl>>) {
        Self::constructor_2_base(this, true, _a0)
    }
    pub unsafe fn constructor_2_base(
        this: *mut Self,
        __complete: bool,
        _a0: LvalueRef<Const<Impl>>,
    ) {
        let _a0 = (_a0.as_ptr() as *const Impl);
        (&raw mut (*this).__vbase_ptr).write(VirtualBase::init(
            &raw mut (*this).__vbase,
            __complete,
            (*this).__vbase_ptr,
        ));
        if __complete {
            I1::constructor_2((*this).__vbase_ptr, LvalueRef::bind((*_a0).__vbase_ptr));
        }
        VirtualBase::set_owner((*this).__vbase_ptr, this);
        (&raw mut (*(*this).__vbase_ptr).__vptr).write(VPtr::new(&Impl::__VTABLE_0));
    }
    pub unsafe fn constructor_3(this: *mut Self, _a0: RvalueRef<Impl>) {
        Self::constructor_3_base(this, true, _a0)
    }
    pub unsafe fn constructor_3_base(this: *mut Self, __complete: bool, _a0: RvalueRef<Impl>) {
        let _a0 = (_a0.as_ptr() as *mut Impl);
        (&raw mut (*this).__vbase_ptr).write(VirtualBase::init(
            &raw mut (*this).__vbase,
            __complete,
            (*this).__vbase_ptr,
        ));
        if __complete {
            I1::constructor_3((*this).__vbase_ptr, RvalueRef::bind((*_a0).__vbase_ptr));
        }
        VirtualBase::set_owner((*this).__vbase_ptr, this);
        (&raw mut (*(*this).__vbase_ptr).__vptr).write(VPtr::new(&Impl::__VTABLE_0));
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, TriviallyDestructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct Both {
    #[not_assigned]
    pub __vbase_ptr: *mut I1,
    #[not_assigned]
    pub __vbase: VirtualBase<I1>,
    pub __base: I2,
    pub __base_1: Impl,
}
impl Both {
    const __VTABLE_0: I1_VTable = I1_VTable {
        __type: TypeInfo::of::<Both>(c"4Both"),
        __cast: |__this, __type| unsafe {
            let __p = (VirtualBase::<I1>::owner(__this as *mut _) as *mut Both);
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<Both>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<I1>() {
                return (virtual_base_ptr!(__p, __vbase_ptr) as *mut I1).cast();
            }
            if __type == ::std::any::TypeId::of::<I2>() {
                return (base_ptr!(__p, __base) as *mut I2).cast();
            }
            if __type == ::std::any::TypeId::of::<Impl>() {
                return (base_ptr!(__p, __base_1) as *mut Impl).cast();
            }
            ::core::ptr::null_mut()
        },
        f: |__this| unsafe {
            Impl::f(LvalueRef::bind(
                (base_ptr!(
                    (VirtualBase::<I1>::owner((__this.as_ptr() as *mut I1) as *mut _) as *mut Both),
                    __base_1
                ) as *mut Impl),
            ))
        },
    };
    const __VTABLE_1: I2_VTable = I2_VTable {
        __type: TypeInfo::of::<Both>(c"4Both"),
        __cast: |__this, __type| unsafe {
            let __p = (derived_ptr!(__this, Both, __base) as *mut Both);
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<Both>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<I1>() {
                return (virtual_base_ptr!(__p, __vbase_ptr) as *mut I1).cast();
            }
            if __type == ::std::any::TypeId::of::<I2>() {
                return (base_ptr!(__p, __base) as *mut I2).cast();
            }
            if __type == ::std::any::TypeId::of::<Impl>() {
                return (base_ptr!(__p, __base_1) as *mut Impl).cast();
            }
            ::core::ptr::null_mut()
        },
        g: |__this| unsafe {
            Both::g(LvalueRef::bind(
                (derived_ptr!((__this.as_ptr() as *mut I2), Both, __base) as *mut Both),
            ))
        },
    };
    pub unsafe fn g_virtual(this: LvalueRef<Both>) -> i32 {
        I2::g_virtual(LvalueRef::bind(
            (base_ptr!((this.as_ptr() as *mut Both), __base) as *mut I2),
        ))
    }
}
impl Upcast<I1> for Both {
    unsafe fn upcast(__p: *mut Both) -> *mut I1 {
        (virtual_base_ptr!(__p, __vbase_ptr) as *mut I1)
    }
}
impl Upcast<I2> for Both {
    unsafe fn upcast(__p: *mut Both) -> *mut I2 {
        (base_ptr!(__p, __base) as *mut I2)
    }
}
impl Downcast<Both> for I2 {
    unsafe fn downcast(__p: *mut I2) -> *mut Both {
        (derived_ptr!(__p, Both, __base) as *mut Both)
    }
}
impl Upcast<Impl> for Both {
    unsafe fn upcast(__p: *mut Both) -> *mut Impl {
        (base_ptr!(__p, __base_1) as *mut Impl)
    }
}
impl Downcast<Both> for Impl {
    unsafe fn downcast(__p: *mut Impl) -> *mut Both {
        (derived_ptr!(__p, Both, __base_1) as *mut Both)
    }
}
impl Polymorphic for Both {
    unsafe fn dynamic_cast<__D: 'static>(__p: *mut Both) -> *mut __D {
        if __p.is_null() {
            return ::std::ptr::null_mut();
        }
        let __p = (virtual_base_ptr!(__p, __vbase_ptr) as *mut I1);
        let __f = (*__p).__vptr.get().__cast;
        __f(__p, ::std::any::TypeId::of::<__D>()) as *mut __D
    }
}
impl Both {
    pub unsafe fn g(this: LvalueRef<Self>) -> i32 {
        let this = (this.as_ptr() as *mut Both);
        return ((Impl::f_virtual(LvalueRef::bind(&raw mut (*this).__base_1))) + (1));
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
            I1::constructor_1((*this).__vbase_ptr);
        }
        (&raw mut (*(&raw mut (*this).__base)).__vbase_ptr).write((*this).__vbase_ptr);
        I2::constructor_1_base(&raw mut (*this).__base, false);
        (&raw mut (*(&raw mut (*this).__base_1)).__vbase_ptr).write((*this).__vbase_ptr);
        Impl::constructor_1_base(&raw mut (*this).__base_1, false);
        VirtualBase::set_owner((*this).__vbase_ptr, this);
        (&raw mut (*(*this).__vbase_ptr).__vptr).write(VPtr::new(&Both::__VTABLE_0));
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&Both::__VTABLE_1));
    }
    pub unsafe fn constructor_2(this: *mut Self, _a0: LvalueRef<Const<Both>>) {
        Self::constructor_2_base(this, true, _a0)
    }
    pub unsafe fn constructor_2_base(
        this: *mut Self,
        __complete: bool,
        _a0: LvalueRef<Const<Both>>,
    ) {
        let _a0 = (_a0.as_ptr() as *const Both);
        (&raw mut (*this).__vbase_ptr).write(VirtualBase::init(
            &raw mut (*this).__vbase,
            __complete,
            (*this).__vbase_ptr,
        ));
        if __complete {
            I1::constructor_2((*this).__vbase_ptr, LvalueRef::bind((*_a0).__vbase_ptr));
        }
        (&raw mut (*(&raw mut (*this).__base)).__vbase_ptr).write((*this).__vbase_ptr);
        I2::constructor_2_base(
            &raw mut (*this).__base,
            false,
            LvalueRef::bind(&(*_a0).__base),
        );
        (&raw mut (*(&raw mut (*this).__base_1)).__vbase_ptr).write((*this).__vbase_ptr);
        Impl::constructor_2_base(
            &raw mut (*this).__base_1,
            false,
            LvalueRef::bind(&(*_a0).__base_1),
        );
        VirtualBase::set_owner((*this).__vbase_ptr, this);
        (&raw mut (*(*this).__vbase_ptr).__vptr).write(VPtr::new(&Both::__VTABLE_0));
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&Both::__VTABLE_1));
    }
    pub unsafe fn constructor_3(this: *mut Self, _a0: RvalueRef<Both>) {
        Self::constructor_3_base(this, true, _a0)
    }
    pub unsafe fn constructor_3_base(this: *mut Self, __complete: bool, _a0: RvalueRef<Both>) {
        let _a0 = (_a0.as_ptr() as *mut Both);
        (&raw mut (*this).__vbase_ptr).write(VirtualBase::init(
            &raw mut (*this).__vbase,
            __complete,
            (*this).__vbase_ptr,
        ));
        if __complete {
            I1::constructor_3((*this).__vbase_ptr, RvalueRef::bind((*_a0).__vbase_ptr));
        }
        (&raw mut (*(&raw mut (*this).__base)).__vbase_ptr).write((*this).__vbase_ptr);
        I2::constructor_3_base(
            &raw mut (*this).__base,
            false,
            RvalueRef::bind(&mut (*_a0).__base),
        );
        (&raw mut (*(&raw mut (*this).__base_1)).__vbase_ptr).write((*this).__vbase_ptr);
        Impl::constructor_3_base(
            &raw mut (*this).__base_1,
            false,
            RvalueRef::bind(&mut (*_a0).__base_1),
        );
        VirtualBase::set_owner((*this).__vbase_ptr, this);
        (&raw mut (*(*this).__vbase_ptr).__vptr).write(VPtr::new(&Both::__VTABLE_0));
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&Both::__VTABLE_1));
    }
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    object!(d, D::constructor_1());
    (*d.__vbase_ptr).z = 5;
    (*d.m.__vbase_ptr).z = 6;
    libc::printf(
        c"%d %d %d %d %d %d %d\n".as_ptr() as *const libc::c_char,
        ((*d.__vbase_ptr).z),
        ((*d.__vbase_ptr_1).a),
        (d.__base.b),
        ((*d.m.__vbase_ptr).z),
        (d.m.c),
        (d.d),
        (d.end),
    );
    object!(e, D::constructor_2(8));
    libc::printf(
        c"%d %d\n".as_ptr() as *const libc::c_char,
        ((*e.__vbase_ptr).z),
        ((*(*((B::self_(LvalueRef::bind(&raw mut e.__base))).as_ptr() as *mut A)).__vbase_ptr).z),
    );
    object!(f, D::constructor_4(LvalueRef::bind(&e)));
    (*f.__vbase_ptr).z.postfix_inc();
    libc::printf(
        c"%d %d %d\n".as_ptr() as *const libc::c_char,
        ((*e.__vbase_ptr).z),
        ((*f.__vbase_ptr).z),
        ((*f.m.__vbase_ptr).z),
    );
    let mut z: *mut Z = (&mut (*e.__vbase_ptr) as *mut Z);
    let mut a: *mut A = (&mut (*e.__vbase_ptr_1) as *mut A);
    libc::printf(
        c"%d %d\n".as_ptr() as *const libc::c_char,
        ((*z).z),
        (((a) == ((B::self_(LvalueRef::bind(&raw mut e.__base))).as_ptr() as *mut A)) as i32),
    );
    let mut n: *mut D = std::ptr::null_mut();
    let mut nz: *mut Z = (virtual_base_ptr!(n, __vbase_ptr) as *mut Z);
    libc::printf(
        c"%d\n".as_ptr() as *const libc::c_char,
        (((nz).is_null()) as i32),
    );
    object!(io, InOut::constructor_1());
    let i: *mut In = &mut io.__base;
    let o: *mut Out = &mut io.__base_1;
    Out::write_virtual(LvalueRef::bind(&raw mut (*o)), 5);
    libc::printf(
        c"%d\n".as_ptr() as *const libc::c_char,
        (In::read_virtual(LvalueRef::bind(&raw mut (*i)))),
    );
    let mut p: *mut Io = (&mut (*io.__vbase_ptr) as *mut Io);
    libc::printf(
        c"%d %d\n".as_ptr() as *const libc::c_char,
        ((*p).state),
        ((({
            let __p = p;
            if __p.is_null() {
                std::ptr::null_mut()
            } else {
                let __p = (__p as *mut Io);
                let __f = (*__p).__vptr.get().__cast;
                (__f(__p, ::std::any::TypeId::of::<Out>()) as *mut Out)
            }
        }) == (o)) as i32),
    );
    object!(b, Both::constructor_1());
    let mut i1: *mut I1 = (&mut (*b.__vbase_ptr) as *mut I1);
    let mut i2: *mut I2 = (&mut b.__base as *mut I2);
    libc::printf(
        c"%d %d %d\n".as_ptr() as *const libc::c_char,
        (I1::f_virtual(LvalueRef::bind(&raw mut (*i1)))),
        (I1::f_virtual(LvalueRef::bind(&raw mut (*(*i2).__vbase_ptr)))),
        (I2::g_virtual(LvalueRef::bind(&raw mut (*i2)))),
    );
    object!(v, (CxxVector<D>), |v| Constructor::construct((v), ()));
    {
        let mut k: i32 = 0;
        'loop_: while ((k) < (5)) {
            'for_body: {
                {
                    temporary!(__tmp_0: D = ZeroInitialization::zero_init());
                    CxxVector::push_back(
                        (&mut v).bind_lvalue(),
                        (temporary!(__tmp_0, D::constructor_2(&raw mut __tmp_0, k))).bind_rvalue(),
                    )
                };
            }
            k.postfix_inc();
        }
    }
    {
        let mut __begin1: RandomAccessIterator<D> = (v).begin();
        let mut __end1: RandomAccessIterator<D> = (v).end();
        'loop_: for _ in Iterator::new(
            (&mut __begin1).bind_lvalue(),
            (&mut __end1).bind_lvalue_const(),
        ) {
            let x: *mut D = &mut (*((Indirection::indirection((&mut __begin1).bind_lvalue_const()))
                .as_ptr() as *mut D));
            libc::printf(
                c"%d%d ".as_ptr() as *const libc::c_char,
                ((*(*x).__vbase_ptr).z),
                ((*x).end),
            );
        }
    }
    libc::printf(c"\n".as_ptr() as *const libc::c_char);
    object!(q, (CxxVector<std_shared_ptr_Io_>), |q| {
        Constructor::construct((q), ())
    });
    {
        temporary!(__tmp_2: std_shared_ptr_InOut_ = ZeroInitialization::zero_init());
        temporary!(__tmp_1: std_shared_ptr_Io_ = ZeroInitialization::zero_init());
        CxxVector::push_back(
            (&mut q).bind_lvalue(),
            (temporary!(
                __tmp_1,
                std_shared_ptr_Io_::constructor_12_1(
                    &raw mut __tmp_1,
                    RvalueRef::bind(temporary!(__tmp_2, make_shared_0(&raw mut __tmp_2,)))
                )
            ))
            .bind_rvalue(),
        )
    };
    {
        temporary!(__tmp_4: std_shared_ptr_In_ = ZeroInitialization::zero_init());
        temporary!(__tmp_3: std_shared_ptr_Io_ = ZeroInitialization::zero_init());
        CxxVector::push_back(
            (&mut q).bind_lvalue(),
            (temporary!(
                __tmp_3,
                std_shared_ptr_Io_::constructor_12_2(
                    &raw mut __tmp_3,
                    RvalueRef::bind(temporary!(__tmp_4, make_shared_1(&raw mut __tmp_4,)))
                )
            ))
            .bind_rvalue(),
        )
    };
    {
        let mut __begin1: RandomAccessIterator<std_shared_ptr_Io_> = (q).begin();
        let mut __end1: RandomAccessIterator<std_shared_ptr_Io_> = (q).end();
        'loop_: for _ in Iterator::new(
            (&mut __begin1).bind_lvalue(),
            (&mut __end1).bind_lvalue_const(),
        ) {
            let x: *mut std_shared_ptr_Io_ =
                &mut (*((Indirection::indirection((&mut __begin1).bind_lvalue_const())).as_ptr()
                    as *mut std_shared_ptr_Io_));
            libc::printf(
                c"%d ".as_ptr() as *const libc::c_char,
                ((!(({
                    let __p = std_shared_ptr_Io_::get(LvalueRef::bind(&raw const (*x)));
                    if __p.is_null() {
                        std::ptr::null_mut()
                    } else {
                        let __p = (__p as *mut Io);
                        let __f = (*__p).__vptr.get().__cast;
                        (__f(__p, ::std::any::TypeId::of::<Out>()) as *mut Out)
                    }
                })
                .is_null())) as i32),
            );
        }
    }
    libc::printf(c"\n".as_ptr() as *const libc::c_char);
    0
}
impl Constructor<(RvalueRef<Self>,)> for D {
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *mut Self);
        D::constructor_5(__return, RvalueRef::bind(args));
    }
}
impl Constructor<(RvalueRef<Self>,)> for std_shared_ptr_Io_ {
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *mut Self);
        std_shared_ptr_Io_::constructor_11(__return, RvalueRef::bind(args));
    }
}
impl CopyAssignable for std_shared_ptr_InOut_ {
    unsafe fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        unreachable!("std_shared_ptr_InOut_::copy_assign is never defined")
    }
}
impl MoveAssignable for std_shared_ptr_InOut_ {
    unsafe fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!("std_shared_ptr_InOut_::move_assign is never defined")
    }
}
impl CopyAssignable for std_shared_ptr_In_ {
    unsafe fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        unreachable!("std_shared_ptr_In_::copy_assign is never defined")
    }
}
impl MoveAssignable for std_shared_ptr_In_ {
    unsafe fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!("std_shared_ptr_In_::move_assign is never defined")
    }
}
impl CopyAssignable for std_shared_ptr_Io_ {
    unsafe fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        unreachable!("std_shared_ptr_Io_::copy_assign is never defined")
    }
}
impl MoveAssignable for std_shared_ptr_Io_ {
    unsafe fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!("std_shared_ptr_Io_::move_assign is never defined")
    }
}
pub unsafe fn __cpp2rust_init_globals() {}
