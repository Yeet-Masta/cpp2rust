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
pub struct std_hash_void_ptr_ {
    __empty: EmptyObject,
}
impl std_hash_void_ptr_ {
    pub unsafe fn operator_call(this: LvalueRef<Const<Self>>, mut p: *mut ::libc::c_void) -> usize {
        let this = this.as_ptr() as *const std_hash_void_ptr_;
        return p as usize;
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_hash_std_coroutine_handle_void__ {
    __empty: EmptyObject,
}
impl std_hash_std_coroutine_handle_void__ {
    pub unsafe fn operator_call(
        this: LvalueRef<Const<Self>>,
        h: LvalueRef<Const<std_coroutine_handle_void_>>,
    ) -> usize {
        let this = this.as_ptr() as *const std_hash_std_coroutine_handle_void__;
        let h = h.as_ptr() as *const std_coroutine_handle_void_;
        return {
            temporary!(__tmp_0: std_hash_void_ptr_ = ZeroInitialization::zero_init());
            std_hash_void_ptr_::operator_call(
                LvalueRef::bind(&(*(temporary!(__tmp_0 = <std_hash_void_ptr_>::default())))),
                std_coroutine_handle_void_::address(LvalueRef::bind(&raw const (*h))),
            )
        };
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_equal_to_std_coroutine_handle_void__ {
    __empty: EmptyObject,
}
impl std_equal_to_std_coroutine_handle_void__ {
    pub unsafe fn operator_call(
        this: LvalueRef<Const<Self>>,
        a: LvalueRef<Const<std_coroutine_handle_void_>>,
        b: LvalueRef<Const<std_coroutine_handle_void_>>,
    ) -> bool {
        let this = this.as_ptr() as *const std_equal_to_std_coroutine_handle_void__;
        let a = a.as_ptr() as *const std_coroutine_handle_void_;
        let b = b.as_ptr() as *const std_coroutine_handle_void_;
        return {
            let _a: std_coroutine_handle_void_ = *a;
            operator_eq_0(_a, *b)
        };
    }
}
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
pub struct std_allocator_arg_t {
    __empty: EmptyObject,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___cpp2rust_mapped {
    __empty: EmptyObject,
}
pub unsafe fn __cpp2rust_new_node_1(
    allocator: LvalueRef<Const<CxxAllocator<std_coroutine_handle_void_>>>,
    args: LvalueRef<Const<std_coroutine_handle_void_>>,
) -> *mut std___cpp2rust_hash_node_std_coroutine_handle_void__ {
    let allocator = allocator.as_ptr() as *const CxxAllocator<std_coroutine_handle_void_>;
    let args = args.as_ptr() as *const std_coroutine_handle_void_;
    {
        return {
            let __p: *mut std___cpp2rust_hash_node_std_coroutine_handle_void__ = Box::leak(
                Box::new(<std___cpp2rust_hash_node_std_coroutine_handle_void__>::zero_init()),
            );
            std___cpp2rust_hash_node_std_coroutine_handle_void__::constructor_1_1(
                __p,
                LvalueRef::bind(args),
            );
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_new_node_2(
    allocator: LvalueRef<Const<CxxAllocator<std_coroutine_handle_void_>>>,
    args: LvalueRef<std_coroutine_handle_void_>,
) -> *mut std___cpp2rust_hash_node_std_coroutine_handle_void__ {
    let allocator = allocator.as_ptr() as *const CxxAllocator<std_coroutine_handle_void_>;
    let args = args.as_ptr() as *mut std_coroutine_handle_void_;
    {
        return {
            let __p: *mut std___cpp2rust_hash_node_std_coroutine_handle_void__ = Box::leak(
                Box::new(<std___cpp2rust_hash_node_std_coroutine_handle_void__>::zero_init()),
            );
            std___cpp2rust_hash_node_std_coroutine_handle_void__::constructor_1_2(
                __p,
                LvalueRef::bind(args),
            );
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_new_node_3(
    allocator: LvalueRef<Const<CxxAllocator<std_coroutine_handle_void_>>>,
    args: RvalueRef<std_coroutine_handle_void_>,
) -> *mut std___cpp2rust_hash_node_std_coroutine_handle_void__ {
    let allocator = allocator.as_ptr() as *const CxxAllocator<std_coroutine_handle_void_>;
    let args = args.as_ptr() as *mut std_coroutine_handle_void_;
    {
        return {
            let __p: *mut std___cpp2rust_hash_node_std_coroutine_handle_void__ = Box::leak(
                Box::new(<std___cpp2rust_hash_node_std_coroutine_handle_void__>::zero_init()),
            );
            std___cpp2rust_hash_node_std_coroutine_handle_void__::constructor_1_3(
                __p,
                RvalueRef::bind(args),
            );
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_delete_4(
    allocator: LvalueRef<Const<CxxAllocator<std_coroutine_handle_void_>>>,
    mut object: *mut std___cpp2rust_hash_node_std_coroutine_handle_void__,
) {
    let allocator = allocator.as_ptr() as *const CxxAllocator<std_coroutine_handle_void_>;
    {
        {
            let __p = object;
            if !__p.is_null() {
                ::std::mem::drop(Box::from_raw(__p))
            }
        };
    }
}
pub unsafe fn __cpp2rust_copied_5(
    __return: *mut CxxAllocator<std_coroutine_handle_void_>,
    allocator: LvalueRef<Const<CxxAllocator<std_coroutine_handle_void_>>>,
) {
    let allocator = allocator.as_ptr() as *const CxxAllocator<std_coroutine_handle_void_>;
    {
        __return.write(CxxAllocator::zero_init());
        return;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_same_allocator_6(
    a: LvalueRef<Const<CxxAllocator<std_coroutine_handle_void_>>>,
    b: LvalueRef<Const<CxxAllocator<std_coroutine_handle_void_>>>,
) -> bool {
    let a = a.as_ptr() as *const CxxAllocator<std_coroutine_handle_void_>;
    let b = b.as_ptr() as *const CxxAllocator<std_coroutine_handle_void_>;
    {
        return true;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_takes_memory_7(
    a: LvalueRef<Const<CxxAllocator<std_coroutine_handle_void_>>>,
    b: LvalueRef<Const<CxxAllocator<std_coroutine_handle_void_>>>,
) -> bool {
    let a = a.as_ptr() as *const CxxAllocator<std_coroutine_handle_void_>;
    let b = b.as_ptr() as *const CxxAllocator<std_coroutine_handle_void_>;
    {
        return true;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_move_allocator_8(
    allocator: LvalueRef<CxxAllocator<std_coroutine_handle_void_>>,
    other: LvalueRef<CxxAllocator<std_coroutine_handle_void_>>,
) {
    let allocator = allocator.as_ptr() as *mut CxxAllocator<std_coroutine_handle_void_>;
    let other = other.as_ptr() as *mut CxxAllocator<std_coroutine_handle_void_>;
    {}
}
pub unsafe fn __cpp2rust_copy_allocator_9(
    allocator: LvalueRef<CxxAllocator<std_coroutine_handle_void_>>,
    other: LvalueRef<Const<CxxAllocator<std_coroutine_handle_void_>>>,
) {
    let allocator = allocator.as_ptr() as *mut CxxAllocator<std_coroutine_handle_void_>;
    let other = other.as_ptr() as *const CxxAllocator<std_coroutine_handle_void_>;
    {}
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___cpp2rust_key_of_set_std_coroutine_handle_void__ {
    __empty: EmptyObject,
}
impl std___cpp2rust_key_of_set_std_coroutine_handle_void__ {
    pub unsafe fn key(
        value: LvalueRef<Const<std_coroutine_handle_void_>>,
    ) -> LvalueRef<Const<std_coroutine_handle_void_>> {
        let value = value.as_ptr() as *const std_coroutine_handle_void_;
        return LvalueRef::bind(value);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
pub struct std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_coroutine_handle_void____std_coroutine_handle_void___std_allocator_std_coroutine_handle_void___
{
    pub __node_: *mut std___cpp2rust_hash_node_std_coroutine_handle_void__,
    pub __allocator_: *mut CxxAllocator<std_coroutine_handle_void_>,
}
impl std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_coroutine_handle_void____std_coroutine_handle_void___std_allocator_std_coroutine_handle_void___ { pub unsafe fn constructor_1(this: *mut Self, ) { this.write(<Self as Default>::default()); } pub unsafe fn constructor_3(this: *mut Self, other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_coroutine_handle_void____std_coroutine_handle_void___std_allocator_std_coroutine_handle_void___ >, ) { let other =  other.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_coroutine_handle_void____std_coroutine_handle_void___std_allocator_std_coroutine_handle_void___  ; (&raw mut (*this).__node_).write(( * other ) . __node_ ); (&raw mut (*this).__allocator_).write(( * other ) . __allocator_ ); ( * other ) . __node_ = std::ptr::null_mut() ;
( * other ) . __allocator_ = std::ptr::null_mut() ;
} pub unsafe fn swap ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_coroutine_handle_void____std_coroutine_handle_void___std_allocator_std_coroutine_handle_void___ >, ) { let this =  this.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_coroutine_handle_void____std_coroutine_handle_void___std_allocator_std_coroutine_handle_void___  ; let other =  other.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_coroutine_handle_void____std_coroutine_handle_void___std_allocator_std_coroutine_handle_void___  ; let mut node : *mut std___cpp2rust_hash_node_std_coroutine_handle_void__ = ( * this ) . __node_ ;
;
;
( * this ) . __node_ = ( * other ) . __node_ ;
( * other ) . __node_ = node ;
let mut allocator : *mut CxxAllocator<std_coroutine_handle_void_> = ( * this ) . __allocator_ ;
;
;
( * this ) . __allocator_ = ( * other ) . __allocator_ ;
( * other ) . __allocator_ = allocator ;
} }
impl MoveAssignable for std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_coroutine_handle_void____std_coroutine_handle_void___std_allocator_std_coroutine_handle_void___ { unsafe fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_coroutine_handle_void____std_coroutine_handle_void___std_allocator_std_coroutine_handle_void___ >, ) -> LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_coroutine_handle_void____std_coroutine_handle_void___std_allocator_std_coroutine_handle_void___ > { let this =  this.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_coroutine_handle_void____std_coroutine_handle_void___std_allocator_std_coroutine_handle_void___  ; let other =  other.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_coroutine_handle_void____std_coroutine_handle_void___std_allocator_std_coroutine_handle_void___  ; object!(taken, std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_coroutine_handle_void____std_coroutine_handle_void___std_allocator_std_coroutine_handle_void___::constructor_3(RvalueRef::bind(other ))); ;
;
if   ( this ) != (   other   )   { std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_coroutine_handle_void____std_coroutine_handle_void___std_allocator_std_coroutine_handle_void___::swap ( LvalueRef::bind(this ) , LvalueRef ::bind ( & mut taken ) , ) ;
} return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
impl Destructible for std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_coroutine_handle_void____std_coroutine_handle_void___std_allocator_std_coroutine_handle_void___ { unsafe fn destroy ( this: LvalueRef<Self> , ) { let _noexcept = ::libcc2rs::NoExcept::new(); let this =  this.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_coroutine_handle_void____std_coroutine_handle_void___std_allocator_std_coroutine_handle_void___  ; if ! ( ( ( * this ) . __node_ ).is_null() ) {   { let _allocator: *const CxxAllocator<std_coroutine_handle_void_>  = & ( * ( * this ) . __allocator_ ) ; let _object: *mut std___cpp2rust_hash_node_std_coroutine_handle_void__  = ( * this ) . __node_ ; __cpp2rust_delete_4 ( LvalueRef ::bind ( _allocator ) , _object , ) }   ;
} { let __p = ( * this ) . __allocator_ ;
if !__p.is_null() { Destructible::destroy(ReferenceBinding::bind_lvalue(__p)) ;
::std::mem::drop(Box::from_raw(__p)) } } ;
} }
impl Default for std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_coroutine_handle_void____std_coroutine_handle_void___std_allocator_std_coroutine_handle_void___ { fn default() -> Self { unsafe { std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_coroutine_handle_void____std_coroutine_handle_void___std_allocator_std_coroutine_handle_void___ { __node_ : std::ptr::null_mut() , __allocator_ : std::ptr::null_mut() , } } } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(move_assign)]
pub struct std___cpp2rust_insert_return_std___cpp2rust_hash_iterator_std_coroutine_handle_void___true___std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_coroutine_handle_void____std_coroutine_handle_void___std_allocator_std_coroutine_handle_void____ { pub position : std___cpp2rust_hash_iterator_std_coroutine_handle_void___true_ , pub inserted : bool , pub node : std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_coroutine_handle_void____std_coroutine_handle_void___std_allocator_std_coroutine_handle_void___ , }
impl std___cpp2rust_insert_return_std___cpp2rust_hash_iterator_std_coroutine_handle_void___true___std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_coroutine_handle_void____std_coroutine_handle_void___std_allocator_std_coroutine_handle_void____ { pub unsafe fn constructor_3(this: *mut Self, _a0: RvalueRef<std___cpp2rust_insert_return_std___cpp2rust_hash_iterator_std_coroutine_handle_void___true___std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_coroutine_handle_void____std_coroutine_handle_void___std_allocator_std_coroutine_handle_void____ >, ) { let _a0 =  _a0.as_ptr() as *mut std___cpp2rust_insert_return_std___cpp2rust_hash_iterator_std_coroutine_handle_void___true___std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_coroutine_handle_void____std_coroutine_handle_void___std_allocator_std_coroutine_handle_void____  ; (&raw mut (*this).position).write(( * _a0 ) . position ); (&raw mut (*this).inserted).write(( * _a0 ) . inserted ); std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_coroutine_handle_void____std_coroutine_handle_void___std_allocator_std_coroutine_handle_void___::constructor_3(&raw mut (*this).node, RvalueRef::bind(& mut ( * _a0 ) . node )) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).node));
 } }); } pub unsafe fn constructor_1(this: *mut Self, ) { this.write(<Self as Default>::default()); } }
impl Default for std___cpp2rust_insert_return_std___cpp2rust_hash_iterator_std_coroutine_handle_void___true___std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_coroutine_handle_void____std_coroutine_handle_void___std_allocator_std_coroutine_handle_void____ { fn default() -> Self { unsafe { std___cpp2rust_insert_return_std___cpp2rust_hash_iterator_std_coroutine_handle_void___true___std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_coroutine_handle_void____std_coroutine_handle_void___std_allocator_std_coroutine_handle_void____ { position : <std___cpp2rust_hash_iterator_std_coroutine_handle_void___true_ >::default() , inserted : false , node : <std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_coroutine_handle_void____std_coroutine_handle_void___std_allocator_std_coroutine_handle_void___ >::default() , } } } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_hash_link {
    pub next: *mut std___cpp2rust_hash_link,
}
impl std___cpp2rust_hash_link {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
}
impl Default for std___cpp2rust_hash_link {
    fn default() -> Self {
        unsafe {
            std___cpp2rust_hash_link {
                next: std::ptr::null_mut(),
            }
        }
    }
}
impl std___cpp2rust_hash_node_std_coroutine_handle_void__ {
    pub unsafe fn constructor_1_1(
        this: *mut Self,
        args: LvalueRef<Const<std_coroutine_handle_void_>>,
    ) {
        let args = args.as_ptr() as *const std_coroutine_handle_void_;
        (&raw mut (*this).__base).write(<std___cpp2rust_hash_link>::default());
        (&raw mut (*this).code).write(0_usize);
        (&raw mut (*this).value).write(*args);
    }
}
impl std___cpp2rust_hash_node_std_coroutine_handle_void__ {
    pub unsafe fn constructor_1_2(this: *mut Self, args: LvalueRef<std_coroutine_handle_void_>) {
        let args = args.as_ptr() as *mut std_coroutine_handle_void_;
        (&raw mut (*this).__base).write(<std___cpp2rust_hash_link>::default());
        (&raw mut (*this).code).write(0_usize);
        (&raw mut (*this).value).write(*args);
    }
}
impl std___cpp2rust_hash_node_std_coroutine_handle_void__ {
    pub unsafe fn constructor_1_3(this: *mut Self, args: RvalueRef<std_coroutine_handle_void_>) {
        let args = args.as_ptr() as *mut std_coroutine_handle_void_;
        (&raw mut (*this).__base).write(<std___cpp2rust_hash_link>::default());
        (&raw mut (*this).code).write(0_usize);
        (&raw mut (*this).value).write(*args);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_hash_node_std_coroutine_handle_void__ {
    pub __base: std___cpp2rust_hash_link,
    pub code: usize,
    pub value: std_coroutine_handle_void_,
}
pub unsafe fn __cpp2rust_next_bucket_count_10(mut n: usize) -> usize {
    if (n) < (14_usize) {
        return (*std::cell::LazyCell::force_mut(&mut *&raw mut small_11))[n] as usize;
    }
    let mut count: usize = (::std::mem::size_of::<[u32; 239]>() as usize)
        .wrapping_div(::std::mem::size_of::<u32>() as usize);
    let mut first: usize = 0_usize;
    'loop_: while (count) > (0_usize) {
        let mut half: usize = (count).wrapping_div(2_usize);
        if ((*std::cell::LazyCell::force_mut(&mut *&raw mut primes_12))[(first).wrapping_add(half)]
            as usize)
            < (n)
        {
            first = (first).wrapping_add((half).wrapping_add(1_usize));
            count = (count).wrapping_sub((half).wrapping_add(1_usize));
        } else {
            count = half;
        }
    }
    return if (first)
        < ((::std::mem::size_of::<[u32; 239]>() as usize)
            .wrapping_div(::std::mem::size_of::<u32>() as usize))
    {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut primes_12))[first] as usize
    } else {
        (n) | (1_usize)
    };
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_hash_iterator_std_coroutine_handle_void___true_ {
    pub __link_: *mut std___cpp2rust_hash_link,
}
impl std___cpp2rust_hash_iterator_std_coroutine_handle_void___true_ {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn constructor_2(this: *mut Self, mut link: *mut std___cpp2rust_hash_link) {
        (&raw mut (*this).__link_).write(link);
    }
    pub unsafe fn operator_deref(
        this: LvalueRef<Const<Self>>,
    ) -> LvalueRef<Const<std_coroutine_handle_void_>> {
        let this =
            this.as_ptr() as *const std___cpp2rust_hash_iterator_std_coroutine_handle_void___true_;
        return LvalueRef::bind(
            &(*(derived_ptr!(
                (*this).__link_,
                std___cpp2rust_hash_node_std_coroutine_handle_void__,
                __base
            ) as *mut std___cpp2rust_hash_node_std_coroutine_handle_void__))
                .value,
        );
    }
    pub unsafe fn operator_inc_6(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std___cpp2rust_hash_iterator_std_coroutine_handle_void___true_> {
        let this =
            this.as_ptr() as *mut std___cpp2rust_hash_iterator_std_coroutine_handle_void___true_;
        (*this).__link_ = (*(*this).__link_).next;
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn operator_post_inc_7(
        this: LvalueRef<Self>,
        mut _a0: i32,
    ) -> std___cpp2rust_hash_iterator_std_coroutine_handle_void___true_ {
        let this =
            this.as_ptr() as *mut std___cpp2rust_hash_iterator_std_coroutine_handle_void___true_;
        let mut old: std___cpp2rust_hash_iterator_std_coroutine_handle_void___true_ = *this;
        (*this).__link_ = (*(*this).__link_).next;
        return old;
    }
}
impl IteratorTraits for std___cpp2rust_hash_iterator_std_coroutine_handle_void___true_ {
    type DifferenceType = isize;
    type ValueType = std_coroutine_handle_void_;
    type Pointer = *const std_coroutine_handle_void_;
    type Reference = LvalueRef<Const<std_coroutine_handle_void_>>;
    type IteratorCategory = ForwardIteratorTag;
}
impl Default for std___cpp2rust_hash_iterator_std_coroutine_handle_void___true_ {
    fn default() -> Self {
        unsafe {
            std___cpp2rust_hash_iterator_std_coroutine_handle_void___true_ {
                __link_: std::ptr::null_mut(),
            }
        }
    }
}
pub unsafe fn operator_eq_13(
    a: LvalueRef<Const<std___cpp2rust_hash_iterator_std_coroutine_handle_void___true_>>,
    b: LvalueRef<Const<std___cpp2rust_hash_iterator_std_coroutine_handle_void___true_>>,
) -> bool {
    let a = a.as_ptr() as *const std___cpp2rust_hash_iterator_std_coroutine_handle_void___true_;
    let b = b.as_ptr() as *const std___cpp2rust_hash_iterator_std_coroutine_handle_void___true_;
    return ((*a).__link_) == ((*b).__link_);
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_hash_local_iterator_std_coroutine_handle_void___true_ {
    pub __base: std___cpp2rust_hash_iterator_std_coroutine_handle_void___true_,
    pub __bucket_: usize,
    pub __bucket_count_: usize,
}
impl std___cpp2rust_hash_local_iterator_std_coroutine_handle_void___true_ {}
impl IteratorTraits for std___cpp2rust_hash_local_iterator_std_coroutine_handle_void___true_ {
    type DifferenceType = isize;
    type ValueType = std_coroutine_handle_void_;
    type Pointer = *const std_coroutine_handle_void_;
    type Reference = LvalueRef<Const<std_coroutine_handle_void_>>;
    type IteratorCategory = ForwardIteratorTag;
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord)]
pub struct std___cpp2rust_hash_table_std_coroutine_handle_void___std_coroutine_handle_void___std___cpp2rust_key_of_set_std_coroutine_handle_void____std_hash_std_coroutine_handle_void____std_equal_to_std_coroutine_handle_void____std_allocator_std_coroutine_handle_void____true_
{
    head_: *mut std___cpp2rust_hash_link,
    buckets_: *mut *mut std___cpp2rust_hash_link,
    bucket_count_: usize,
    size_: usize,
    max_load_factor_: f32,
    next_resize_: usize,
    hash_: std_hash_std_coroutine_handle_void__,
    equal_: std_equal_to_std_coroutine_handle_void__,
    allocator_: CxxAllocator<std_coroutine_handle_void_>,
}
impl std___cpp2rust_hash_table_std_coroutine_handle_void___std_coroutine_handle_void___std___cpp2rust_key_of_set_std_coroutine_handle_void____std_hash_std_coroutine_handle_void____std_equal_to_std_coroutine_handle_void____std_allocator_std_coroutine_handle_void____true_ { pub unsafe fn constructor_9(this: *mut Self, values: ParameterObject<CxxInitializerList<std_coroutine_handle_void_> >, mut buckets: usize , hash: LvalueRef<Const<std_hash_std_coroutine_handle_void__ >>, equal: LvalueRef<Const<std_equal_to_std_coroutine_handle_void__ >>, allocator: LvalueRef<Const<CxxAllocator<std_coroutine_handle_void_> >>, ) { let values =  values.as_ptr() as *mut CxxInitializerList<std_coroutine_handle_void_>  ; let hash =  hash.as_ptr() as *const std_hash_std_coroutine_handle_void__  ; let equal =  equal.as_ptr() as *const std_equal_to_std_coroutine_handle_void__  ; let allocator =  allocator.as_ptr() as *const CxxAllocator<std_coroutine_handle_void_>  ; (&raw mut (*this).head_).write( Box::leak(Box::<std___cpp2rust_hash_link >::new(<std___cpp2rust_hash_link >::default() )) as *mut std___cpp2rust_hash_link   ); (&raw mut (*this).buckets_).write(std::ptr::null_mut() ); (&raw mut (*this).bucket_count_).write(0_usize ); (&raw mut (*this).size_).write(0_usize ); (&raw mut (*this).max_load_factor_).write(1_f32 ); (&raw mut (*this).next_resize_).write(0_usize ); (&raw mut (*this).hash_).write(  * hash   ); (&raw mut (*this).equal_).write(  * equal   ); (&raw mut (*this).allocator_).write(Default::default() ); let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).allocator_));
 } }); std___cpp2rust_hash_table_std_coroutine_handle_void___std_coroutine_handle_void___std___cpp2rust_key_of_set_std_coroutine_handle_void____std_hash_std_coroutine_handle_void____std_equal_to_std_coroutine_handle_void____std_allocator_std_coroutine_handle_void____true_::__reset ( LvalueRef::bind(this ) , 1_usize , ) ;
  { let _first: *const std_coroutine_handle_void_  = (  * values   ).begin() ; let _last: *const std_coroutine_handle_void_  = (  * values   ).end() ; std___cpp2rust_hash_table_std_coroutine_handle_void___std_coroutine_handle_void___std___cpp2rust_key_of_set_std_coroutine_handle_void____std_hash_std_coroutine_handle_void____std_equal_to_std_coroutine_handle_void____std_allocator_std_coroutine_handle_void____true_::__insert_all_86_const_struct_std_coroutine_handle_void__ptr ( LvalueRef::bind(this ) , _first , _last , buckets , ) }   ;
} pub unsafe fn constructor_13(this: *mut Self, other: LvalueRef<Const<std___cpp2rust_hash_table_std_coroutine_handle_void___std_coroutine_handle_void___std___cpp2rust_key_of_set_std_coroutine_handle_void____std_hash_std_coroutine_handle_void____std_equal_to_std_coroutine_handle_void____std_allocator_std_coroutine_handle_void____true_ >>, ) { let other =  other.as_ptr() as *const std___cpp2rust_hash_table_std_coroutine_handle_void___std_coroutine_handle_void___std___cpp2rust_key_of_set_std_coroutine_handle_void____std_hash_std_coroutine_handle_void____std_equal_to_std_coroutine_handle_void____std_allocator_std_coroutine_handle_void____true_  ; (&raw mut (*this).head_).write( Box::leak(Box::<std___cpp2rust_hash_link >::new(<std___cpp2rust_hash_link >::default() )) as *mut std___cpp2rust_hash_link   ); (&raw mut (*this).buckets_).write(std::ptr::null_mut() ); (&raw mut (*this).bucket_count_).write(0_usize ); (&raw mut (*this).size_).write(0_usize ); (&raw mut (*this).max_load_factor_).write(1_f32 ); (&raw mut (*this).next_resize_).write(0_usize ); (&raw mut (*this).hash_).write(( * other ) . hash_ ); (&raw mut (*this).equal_).write(( * other ) . equal_ ); __cpp2rust_copied_5 ( &raw mut (*this).allocator_ , LvalueRef ::bind ( & ( * other ) . allocator_ ) , ) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).allocator_));
 } }); std___cpp2rust_hash_table_std_coroutine_handle_void___std_coroutine_handle_void___std___cpp2rust_key_of_set_std_coroutine_handle_void____std_hash_std_coroutine_handle_void____std_equal_to_std_coroutine_handle_void____std_allocator_std_coroutine_handle_void____true_::__copy_from ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
} pub unsafe fn constructor_15(this: *mut Self, other: RvalueRef<std___cpp2rust_hash_table_std_coroutine_handle_void___std_coroutine_handle_void___std___cpp2rust_key_of_set_std_coroutine_handle_void____std_hash_std_coroutine_handle_void____std_equal_to_std_coroutine_handle_void____std_allocator_std_coroutine_handle_void____true_ >, ) { let other =  other.as_ptr() as *mut std___cpp2rust_hash_table_std_coroutine_handle_void___std_coroutine_handle_void___std___cpp2rust_key_of_set_std_coroutine_handle_void____std_hash_std_coroutine_handle_void____std_equal_to_std_coroutine_handle_void____std_allocator_std_coroutine_handle_void____true_  ; (&raw mut (*this).head_).write(( * other ) . head_ ); (&raw mut (*this).buckets_).write(( * other ) . buckets_ ); (&raw mut (*this).bucket_count_).write(( * other ) . bucket_count_ ); (&raw mut (*this).size_).write(( * other ) . size_ ); (&raw mut (*this).max_load_factor_).write(( * other ) . max_load_factor_ ); (&raw mut (*this).next_resize_).write(( * other ) . next_resize_ ); (&raw mut (*this).hash_).write(( * other ) . hash_ ); (&raw mut (*this).equal_).write(( * other ) . equal_ ); (&raw mut (*this).allocator_).write(Default::default() ); let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).allocator_));
 } }); ( * other ) . head_ =  Box::leak(Box::<std___cpp2rust_hash_link >::new(<std___cpp2rust_hash_link >::default() )) as *mut std___cpp2rust_hash_link   ;
( * other ) . buckets_ = std::ptr::null_mut() ;
( * other ) . size_ = 0_usize ;
( * other ) . next_resize_ = 0_usize ;
std___cpp2rust_hash_table_std_coroutine_handle_void___std_coroutine_handle_void___std___cpp2rust_key_of_set_std_coroutine_handle_void____std_hash_std_coroutine_handle_void____std_equal_to_std_coroutine_handle_void____std_allocator_std_coroutine_handle_void____true_::__reset ( LvalueRef::bind(&raw mut ( * other ) ) , 1_usize , ) ;
} pub unsafe fn begin_21 ( this: LvalueRef<Self> , ) -> std___cpp2rust_hash_iterator_std_coroutine_handle_void___true_ { let this =  this.as_ptr() as *mut std___cpp2rust_hash_table_std_coroutine_handle_void___std_coroutine_handle_void___std___cpp2rust_key_of_set_std_coroutine_handle_void____std_hash_std_coroutine_handle_void____std_equal_to_std_coroutine_handle_void____std_allocator_std_coroutine_handle_void____true_  ; return { let mut __v: std___cpp2rust_hash_iterator_std_coroutine_handle_void___true_  = ZeroInitialization::zero_init(); std___cpp2rust_hash_iterator_std_coroutine_handle_void___true_::constructor_2(&raw mut __v, ( * ( * this ) . head_ ) . next ) ;
__v } ;
} pub unsafe fn end_24 ( this: LvalueRef<Self> , ) -> std___cpp2rust_hash_iterator_std_coroutine_handle_void___true_ { let this =  this.as_ptr() as *mut std___cpp2rust_hash_table_std_coroutine_handle_void___std_coroutine_handle_void___std___cpp2rust_key_of_set_std_coroutine_handle_void____std_hash_std_coroutine_handle_void____std_equal_to_std_coroutine_handle_void____std_allocator_std_coroutine_handle_void____true_  ; return { let mut __v: std___cpp2rust_hash_iterator_std_coroutine_handle_void___true_  = ZeroInitialization::zero_init(); std___cpp2rust_hash_iterator_std_coroutine_handle_void___true_::constructor_2(&raw mut __v, std::ptr::null_mut() ) ;
__v } ;
} pub unsafe fn size ( this: LvalueRef<Const<Self>> , ) -> usize { let this =  this.as_ptr() as *const std___cpp2rust_hash_table_std_coroutine_handle_void___std_coroutine_handle_void___std___cpp2rust_key_of_set_std_coroutine_handle_void____std_hash_std_coroutine_handle_void____std_equal_to_std_coroutine_handle_void____std_allocator_std_coroutine_handle_void____true_  ; return ( * this ) . size_ ;
} pub unsafe fn clear ( this: LvalueRef<Self> , ) { let _noexcept = ::libcc2rs::NoExcept::new(); let this =  this.as_ptr() as *mut std___cpp2rust_hash_table_std_coroutine_handle_void___std_coroutine_handle_void___std___cpp2rust_key_of_set_std_coroutine_handle_void____std_hash_std_coroutine_handle_void____std_equal_to_std_coroutine_handle_void____std_allocator_std_coroutine_handle_void____true_  ; std___cpp2rust_hash_table_std_coroutine_handle_void___std_coroutine_handle_void___std___cpp2rust_key_of_set_std_coroutine_handle_void____std_hash_std_coroutine_handle_void____std_equal_to_std_coroutine_handle_void____std_allocator_std_coroutine_handle_void____true_::__destroy ( LvalueRef::bind(this ) , ) ;
  { let _count: usize  = ( * this ) . bucket_count_ ; std___cpp2rust_hash_table_std_coroutine_handle_void___std_coroutine_handle_void___std___cpp2rust_key_of_set_std_coroutine_handle_void____std_hash_std_coroutine_handle_void____std_equal_to_std_coroutine_handle_void____std_allocator_std_coroutine_handle_void____true_::__reset ( LvalueRef::bind(this ) , _count , ) }   ;
} pub unsafe fn insert_41 ( this: LvalueRef<Self> , __return: *mut (std___cpp2rust_hash_iterator_std_coroutine_handle_void___true_, bool) , value: LvalueRef<Const<std_coroutine_handle_void_ >>, ) { let this =  this.as_ptr() as *mut std___cpp2rust_hash_table_std_coroutine_handle_void___std_coroutine_handle_void___std___cpp2rust_key_of_set_std_coroutine_handle_void____std_hash_std_coroutine_handle_void____std_equal_to_std_coroutine_handle_void____std_allocator_std_coroutine_handle_void____true_  ; let value =  value.as_ptr() as *const std_coroutine_handle_void_  ; { let mut code : usize = std_hash_std_coroutine_handle_void__ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . hash_ ) , LvalueRef ::bind (  (std___cpp2rust_key_of_set_std_coroutine_handle_void__::key ( LvalueRef ::bind ( value ) , ) ).as_ptr() as *const std_coroutine_handle_void_   ) , ) ;
;
;
{ let mut node : *mut std___cpp2rust_hash_node_std_coroutine_handle_void__ = std___cpp2rust_hash_table_std_coroutine_handle_void___std_coroutine_handle_void___std___cpp2rust_key_of_set_std_coroutine_handle_void____std_hash_std_coroutine_handle_void____std_equal_to_std_coroutine_handle_void____std_allocator_std_coroutine_handle_void____true_::__find_97_struct_std_coroutine_handle_void_ ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind (  (std___cpp2rust_key_of_set_std_coroutine_handle_void__::key ( LvalueRef ::bind ( value ) , ) ).as_ptr() as *const std_coroutine_handle_void_   ) , code , ) ;
;
;
if ! ( node ).is_null() { __return .write ( ( { let mut __v: std___cpp2rust_hash_iterator_std_coroutine_handle_void___true_  = ZeroInitialization::zero_init(); std___cpp2rust_hash_iterator_std_coroutine_handle_void___true_::constructor_2(&raw mut __v,  base_ptr!(node , __base) as *mut std___cpp2rust_hash_link   ) ;
__v }  ,  false  ) ) ;
return ;
;
} } __return .write ( (   { let __object = this ; let _node: *mut std___cpp2rust_hash_node_std_coroutine_handle_void__  = std___cpp2rust_hash_table_std_coroutine_handle_void___std_coroutine_handle_void___std___cpp2rust_key_of_set_std_coroutine_handle_void____std_hash_std_coroutine_handle_void____std_equal_to_std_coroutine_handle_void____std_allocator_std_coroutine_handle_void____true_::__new_83_const_struct_std_coroutine_handle_void__ref ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind ( value ) , ) ; std___cpp2rust_hash_table_std_coroutine_handle_void___std_coroutine_handle_void___std___cpp2rust_key_of_set_std_coroutine_handle_void____std_hash_std_coroutine_handle_void____std_equal_to_std_coroutine_handle_void____std_allocator_std_coroutine_handle_void____true_::__attach ( LvalueRef::bind(__object) , _node , code , std::ptr::null_mut() , ) }    ,  true  ) ) ;
return ;
;
} panic!("ub: non-void function does not return a value") } unsafe fn __delete ( this: LvalueRef<Const<Self>> , mut node : *mut std___cpp2rust_hash_node_std_coroutine_handle_void__ , ) { let this =  this.as_ptr() as *const std___cpp2rust_hash_table_std_coroutine_handle_void___std_coroutine_handle_void___std___cpp2rust_key_of_set_std_coroutine_handle_void____std_hash_std_coroutine_handle_void____std_equal_to_std_coroutine_handle_void____std_allocator_std_coroutine_handle_void____true_  ; __cpp2rust_delete_4 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , node , ) ;
} unsafe fn __swap ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_hash_table_std_coroutine_handle_void___std_coroutine_handle_void___std___cpp2rust_key_of_set_std_coroutine_handle_void____std_hash_std_coroutine_handle_void____std_equal_to_std_coroutine_handle_void____std_allocator_std_coroutine_handle_void____true_ >, ) { let this =  this.as_ptr() as *mut std___cpp2rust_hash_table_std_coroutine_handle_void___std_coroutine_handle_void___std___cpp2rust_key_of_set_std_coroutine_handle_void____std_hash_std_coroutine_handle_void____std_equal_to_std_coroutine_handle_void____std_allocator_std_coroutine_handle_void____true_  ; let other =  other.as_ptr() as *mut std___cpp2rust_hash_table_std_coroutine_handle_void___std_coroutine_handle_void___std___cpp2rust_key_of_set_std_coroutine_handle_void____std_hash_std_coroutine_handle_void____std_equal_to_std_coroutine_handle_void____std_allocator_std_coroutine_handle_void____true_  ; swap((& mut ( * this ) . head_ ).bind_lvalue(), (& mut ( * other ) . head_ ).bind_lvalue()) ;
swap((& mut ( * this ) . buckets_ ).bind_lvalue(), (& mut ( * other ) . buckets_ ).bind_lvalue()) ;
swap(((& mut ( * this ) . bucket_count_  as *mut usize).cast::<u64>()).bind_lvalue(), ((& mut ( * other ) . bucket_count_  as *mut usize).cast::<u64>()).bind_lvalue()) ;
swap(((& mut ( * this ) . size_  as *mut usize).cast::<u64>()).bind_lvalue(), ((& mut ( * other ) . size_  as *mut usize).cast::<u64>()).bind_lvalue()) ;
swap((& mut ( * this ) . max_load_factor_ ).bind_lvalue(), (& mut ( * other ) . max_load_factor_ ).bind_lvalue()) ;
swap(((& mut ( * this ) . next_resize_  as *mut usize).cast::<u64>()).bind_lvalue(), ((& mut ( * other ) . next_resize_  as *mut usize).cast::<u64>()).bind_lvalue()) ;
swap((& mut ( * this ) . hash_ ).bind_lvalue(), (& mut ( * other ) . hash_ ).bind_lvalue()) ;
swap((& mut ( * this ) . equal_ ).bind_lvalue(), (& mut ( * other ) . equal_ ).bind_lvalue()) ;
} unsafe fn __take ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_hash_table_std_coroutine_handle_void___std_coroutine_handle_void___std___cpp2rust_key_of_set_std_coroutine_handle_void____std_hash_std_coroutine_handle_void____std_equal_to_std_coroutine_handle_void____std_allocator_std_coroutine_handle_void____true_ >, ) { let this =  this.as_ptr() as *mut std___cpp2rust_hash_table_std_coroutine_handle_void___std_coroutine_handle_void___std___cpp2rust_key_of_set_std_coroutine_handle_void____std_hash_std_coroutine_handle_void____std_equal_to_std_coroutine_handle_void____std_allocator_std_coroutine_handle_void____true_  ; let other =  other.as_ptr() as *mut std___cpp2rust_hash_table_std_coroutine_handle_void___std_coroutine_handle_void___std___cpp2rust_key_of_set_std_coroutine_handle_void____std_hash_std_coroutine_handle_void____std_equal_to_std_coroutine_handle_void____std_allocator_std_coroutine_handle_void____true_  ; if   { let _a: *const CxxAllocator<std_coroutine_handle_void_>  = & ( * this ) . allocator_ ; let _b: *const CxxAllocator<std_coroutine_handle_void_>  = & ( * other ) . allocator_ ; __cpp2rust_same_allocator_6 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( _b ) , ) }   { std___cpp2rust_hash_table_std_coroutine_handle_void___std_coroutine_handle_void___std___cpp2rust_key_of_set_std_coroutine_handle_void____std_hash_std_coroutine_handle_void____std_equal_to_std_coroutine_handle_void____std_allocator_std_coroutine_handle_void____true_::__swap ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
} else { { let mut position : std___cpp2rust_hash_iterator_std_coroutine_handle_void___true_ = std___cpp2rust_hash_table_std_coroutine_handle_void___std_coroutine_handle_void___std___cpp2rust_key_of_set_std_coroutine_handle_void____std_hash_std_coroutine_handle_void____std_equal_to_std_coroutine_handle_void____std_allocator_std_coroutine_handle_void____true_::begin_21 ( LvalueRef::bind(&raw mut ( * other ) ) , ) ;
;
;
'loop_: while { temporary!(__tmp_1: std___cpp2rust_hash_iterator_std_coroutine_handle_void___true_ = ZeroInitialization::zero_init());! (   { let _a: *const std___cpp2rust_hash_iterator_std_coroutine_handle_void___true_  = & position ; temporary!(__tmp_1 = std___cpp2rust_hash_table_std_coroutine_handle_void___std_coroutine_handle_void___std___cpp2rust_key_of_set_std_coroutine_handle_void____std_hash_std_coroutine_handle_void____std_equal_to_std_coroutine_handle_void____std_allocator_std_coroutine_handle_void____true_::end_24 ( LvalueRef::bind(&raw mut ( * other ) ) , ) ); operator_eq_13 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( & mut __tmp_1 ) , ) }   ) } { 'for_body: { { let mut __v: (std___cpp2rust_hash_iterator_std_coroutine_handle_void___true_, bool)  = ZeroInitialization::zero_init();   { let __object = this ; let _node: *mut std___cpp2rust_hash_node_std_coroutine_handle_void__  = std___cpp2rust_hash_table_std_coroutine_handle_void___std_coroutine_handle_void___std___cpp2rust_key_of_set_std_coroutine_handle_void____std_hash_std_coroutine_handle_void____std_equal_to_std_coroutine_handle_void____std_allocator_std_coroutine_handle_void____true_::__new_83_struct_std_coroutine_handle_void_ ( LvalueRef::bind(( this ) .cast_const() ) , RvalueRef ::bind ( & mut ( * (&raw const ( * ((std___cpp2rust_hash_iterator_std_coroutine_handle_void___true_ :: operator_deref ( LvalueRef::bind(&raw const position ) , ) ).as_ptr() as *const std_coroutine_handle_void_ ) )  as *mut std_coroutine_handle_void_) ) ) , ) ; std___cpp2rust_hash_table_std_coroutine_handle_void___std_coroutine_handle_void___std___cpp2rust_key_of_set_std_coroutine_handle_void____std_hash_std_coroutine_handle_void____std_equal_to_std_coroutine_handle_void____std_allocator_std_coroutine_handle_void____true_::__insert_node ( LvalueRef::bind(__object) , &raw mut __v , _node , ) }   ;
} ;
} std___cpp2rust_hash_iterator_std_coroutine_handle_void___true_ :: operator_inc_6 ( LvalueRef::bind(&raw mut position ) , ) ;
} } std___cpp2rust_hash_table_std_coroutine_handle_void___std_coroutine_handle_void___std___cpp2rust_key_of_set_std_coroutine_handle_void____std_hash_std_coroutine_handle_void____std_equal_to_std_coroutine_handle_void____std_allocator_std_coroutine_handle_void____true_::clear ( LvalueRef::bind(&raw mut ( * other ) ) , ) ;
} } unsafe fn __key ( mut link : *const std___cpp2rust_hash_link , ) -> LvalueRef<Const<std_coroutine_handle_void_ >> { return LvalueRef ::bind (  (std___cpp2rust_key_of_set_std_coroutine_handle_void__::key ( LvalueRef ::bind ( & ( * (derived_ptr!(link , std___cpp2rust_hash_node_std_coroutine_handle_void__, __base) as *const std___cpp2rust_hash_node_std_coroutine_handle_void__ ) ) . value ) , ) ).as_ptr() as *const std_coroutine_handle_void_   ) ;
} unsafe fn __bucket ( this: LvalueRef<Const<Self>> , mut link : *const std___cpp2rust_hash_link , ) -> usize { let this =  this.as_ptr() as *const std___cpp2rust_hash_table_std_coroutine_handle_void___std_coroutine_handle_void___std___cpp2rust_key_of_set_std_coroutine_handle_void____std_hash_std_coroutine_handle_void____std_equal_to_std_coroutine_handle_void____std_allocator_std_coroutine_handle_void____true_  ; return ( ( * (derived_ptr!(link , std___cpp2rust_hash_node_std_coroutine_handle_void__, __base) as *const std___cpp2rust_hash_node_std_coroutine_handle_void__ ) ) . code ) . wrapping_rem ( ( * this ) . bucket_count_ ) ;
} unsafe fn __next_bucket_count ( this: LvalueRef<Self> , mut n : usize , ) -> usize { let this =  this.as_ptr() as *mut std___cpp2rust_hash_table_std_coroutine_handle_void___std_coroutine_handle_void___std___cpp2rust_key_of_set_std_coroutine_handle_void____std_hash_std_coroutine_handle_void____std_equal_to_std_coroutine_handle_void____std_allocator_std_coroutine_handle_void____true_  ; let mut count : usize = __cpp2rust_next_bucket_count_10 ( n , ) ;
;
;
if   ( n ) != ( 0_usize )   { ( * this ) . next_resize_ =   (   (   count as f64   ) * (   ( * this ) . max_load_factor_ as f64   )   ) as usize   ;
} return count ;
} unsafe fn __grow ( this: LvalueRef<Self> , mut n : usize , ) { let this =  this.as_ptr() as *mut std___cpp2rust_hash_table_std_coroutine_handle_void___std_coroutine_handle_void___std___cpp2rust_key_of_set_std_coroutine_handle_void____std_hash_std_coroutine_handle_void____std_equal_to_std_coroutine_handle_void____std_allocator_std_coroutine_handle_void____true_  ; if   ( ( ( * this ) . size_ ) . wrapping_add ( n ) ) <= ( ( * this ) . next_resize_ )   { ;
return ;
;
} let mut size : usize = ( ( * this ) . size_ ) . wrapping_add ( n ) ;
;
;
if (   ( ( * this ) . next_resize_ ) == ( 0_usize )   ) && (   ( size ) < ( 11_usize )   ) { size = 11_usize ;
} let mut needed : f64 =   (   size as f64   ) / (   ( * this ) . max_load_factor_ as f64   )   ;
;
;
if   ( needed ) >= (   ( * this ) . bucket_count_ as f64   )   { let mut count : usize = (   needed as usize   ) . wrapping_add ( 1_usize ) ;
;
;
if   ( count ) < ( ( ( * this ) . bucket_count_ ) . wrapping_mul ( 2_usize ) )   { count = ( ( * this ) . bucket_count_ ) . wrapping_mul ( 2_usize ) ;
} ( { let __object = this ; let _count: usize  = std___cpp2rust_hash_table_std_coroutine_handle_void___std_coroutine_handle_void___std___cpp2rust_key_of_set_std_coroutine_handle_void____std_hash_std_coroutine_handle_void____std_equal_to_std_coroutine_handle_void____std_allocator_std_coroutine_handle_void____true_::__next_bucket_count ( LvalueRef::bind(this ) , count , ) ; std___cpp2rust_hash_table_std_coroutine_handle_void___std_coroutine_handle_void___std___cpp2rust_key_of_set_std_coroutine_handle_void____std_hash_std_coroutine_handle_void____std_equal_to_std_coroutine_handle_void____std_allocator_std_coroutine_handle_void____true_::__rehash ( LvalueRef::bind(__object) , _count , ) } ) ;
} else { ( * this ) . next_resize_ =   (   (   ( * this ) . bucket_count_ as f64   ) * (   ( * this ) . max_load_factor_ as f64   )   ) as usize   ;
} } unsafe fn __attach ( this: LvalueRef<Self> , mut node : *mut std___cpp2rust_hash_node_std_coroutine_handle_void__ , mut code : usize , mut hint : *mut std___cpp2rust_hash_link , ) -> std___cpp2rust_hash_iterator_std_coroutine_handle_void___true_ { let this =  this.as_ptr() as *mut std___cpp2rust_hash_table_std_coroutine_handle_void___std_coroutine_handle_void___std___cpp2rust_key_of_set_std_coroutine_handle_void____std_hash_std_coroutine_handle_void____std_equal_to_std_coroutine_handle_void____std_allocator_std_coroutine_handle_void____true_  ; { std___cpp2rust_hash_table_std_coroutine_handle_void___std_coroutine_handle_void___std___cpp2rust_key_of_set_std_coroutine_handle_void____std_hash_std_coroutine_handle_void____std_equal_to_std_coroutine_handle_void____std_allocator_std_coroutine_handle_void____true_::__grow ( LvalueRef::bind(this ) , 1_usize , ) ;
( * node ) . code = code ;
  { let _bucket: usize  = ( code ) . wrapping_rem ( ( * this ) . bucket_count_ ) ; std___cpp2rust_hash_table_std_coroutine_handle_void___std_coroutine_handle_void___std___cpp2rust_key_of_set_std_coroutine_handle_void____std_hash_std_coroutine_handle_void____std_equal_to_std_coroutine_handle_void____std_allocator_std_coroutine_handle_void____true_::__link_first ( LvalueRef::bind(this ) ,  base_ptr!(node , __base) as *mut std___cpp2rust_hash_link   , _bucket , ) }   ;
} ( * this ) . size_ .prefix_inc() ;
return { let mut __v: std___cpp2rust_hash_iterator_std_coroutine_handle_void___true_  = ZeroInitialization::zero_init(); std___cpp2rust_hash_iterator_std_coroutine_handle_void___true_::constructor_2(&raw mut __v,  base_ptr!(node , __base) as *mut std___cpp2rust_hash_link   ) ;
__v } ;
} unsafe fn __link_first ( this: LvalueRef<Self> , mut link : *mut std___cpp2rust_hash_link , mut bucket : usize , ) { let this =  this.as_ptr() as *mut std___cpp2rust_hash_table_std_coroutine_handle_void___std_coroutine_handle_void___std___cpp2rust_key_of_set_std_coroutine_handle_void____std_hash_std_coroutine_handle_void____std_equal_to_std_coroutine_handle_void____std_allocator_std_coroutine_handle_void____true_  ; if ! ( (   * ( * this ) . buckets_ . offset ( ( bucket ) as isize )   ).is_null() ) { ( * link ) . next = ( * ( * ( * this ) . buckets_ . offset ( ( bucket ) as isize ) ) ) . next ;
( * ( * ( * this ) . buckets_ . offset ( ( bucket ) as isize ) ) ) . next = link ;
;
return ;
;
} ( * link ) . next = ( * ( * this ) . head_ ) . next ;
( * ( * this ) . head_ ) . next = link ;
if ! ( ( ( * link ) . next ).is_null() ) { ( * ( * this ) . buckets_ . offset ( ( std___cpp2rust_hash_table_std_coroutine_handle_void___std_coroutine_handle_void___std___cpp2rust_key_of_set_std_coroutine_handle_void____std_hash_std_coroutine_handle_void____std_equal_to_std_coroutine_handle_void____std_allocator_std_coroutine_handle_void____true_::__bucket ( LvalueRef::bind(( this ) .cast_const() ) , ( ( * link ) . next ) .cast_const() , ) ) as isize ) ) = link ;
} ( * ( * this ) . buckets_ . offset ( ( bucket ) as isize ) ) = ( * this ) . head_ ;
} unsafe fn __insert_node ( this: LvalueRef<Self> , __return: *mut (std___cpp2rust_hash_iterator_std_coroutine_handle_void___true_, bool) , mut node : *mut std___cpp2rust_hash_node_std_coroutine_handle_void__ , ) { let this =  this.as_ptr() as *mut std___cpp2rust_hash_table_std_coroutine_handle_void___std_coroutine_handle_void___std___cpp2rust_key_of_set_std_coroutine_handle_void____std_hash_std_coroutine_handle_void____std_equal_to_std_coroutine_handle_void____std_allocator_std_coroutine_handle_void____true_  ; let mut code : usize = std_hash_std_coroutine_handle_void__ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . hash_ ) , LvalueRef ::bind (  (std___cpp2rust_key_of_set_std_coroutine_handle_void__::key ( LvalueRef ::bind ( & ( * node ) . value ) , ) ).as_ptr() as *const std_coroutine_handle_void_   ) , ) ;
;
;
{ { let mut found : *mut std___cpp2rust_hash_node_std_coroutine_handle_void__ = std___cpp2rust_hash_table_std_coroutine_handle_void___std_coroutine_handle_void___std___cpp2rust_key_of_set_std_coroutine_handle_void____std_hash_std_coroutine_handle_void____std_equal_to_std_coroutine_handle_void____std_allocator_std_coroutine_handle_void____true_::__find_97_struct_std_coroutine_handle_void_ ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind (  (std___cpp2rust_key_of_set_std_coroutine_handle_void__::key ( LvalueRef ::bind ( & ( * node ) . value ) , ) ).as_ptr() as *const std_coroutine_handle_void_   ) , code , ) ;
;
;
if ! ( found ).is_null() { std___cpp2rust_hash_table_std_coroutine_handle_void___std_coroutine_handle_void___std___cpp2rust_key_of_set_std_coroutine_handle_void____std_hash_std_coroutine_handle_void____std_equal_to_std_coroutine_handle_void____std_allocator_std_coroutine_handle_void____true_::__delete ( LvalueRef::bind(( this ) .cast_const() ) , node , ) ;
__return .write ( ( { let mut __v: std___cpp2rust_hash_iterator_std_coroutine_handle_void___true_  = ZeroInitialization::zero_init(); std___cpp2rust_hash_iterator_std_coroutine_handle_void___true_::constructor_2(&raw mut __v,  base_ptr!(found , __base) as *mut std___cpp2rust_hash_link   ) ;
__v }  ,  false  ) ) ;
return ;
;
} } __return .write ( ( std___cpp2rust_hash_table_std_coroutine_handle_void___std_coroutine_handle_void___std___cpp2rust_key_of_set_std_coroutine_handle_void____std_hash_std_coroutine_handle_void____std_equal_to_std_coroutine_handle_void____std_allocator_std_coroutine_handle_void____true_::__attach ( LvalueRef::bind(this ) , node , code , std::ptr::null_mut() , )  ,  true  ) ) ;
return ;
;
} panic!("ub: non-void function does not return a value") } unsafe fn __rehash ( this: LvalueRef<Self> , mut count : usize , ) { let this =  this.as_ptr() as *mut std___cpp2rust_hash_table_std_coroutine_handle_void___std_coroutine_handle_void___std___cpp2rust_key_of_set_std_coroutine_handle_void____std_hash_std_coroutine_handle_void____std_equal_to_std_coroutine_handle_void____std_allocator_std_coroutine_handle_void____true_  ; let mut link : *mut std___cpp2rust_hash_link = ( * ( * this ) . head_ ) . next ;
;
;
( * ( * this ) . head_ ) . next = std::ptr::null_mut() ;
std___cpp2rust_hash_table_std_coroutine_handle_void___std_coroutine_handle_void___std___cpp2rust_key_of_set_std_coroutine_handle_void____std_hash_std_coroutine_handle_void____std_equal_to_std_coroutine_handle_void____std_allocator_std_coroutine_handle_void____true_::__reset_buckets ( LvalueRef::bind(this ) , count , ) ;
let mut previous : *mut std___cpp2rust_hash_link = std::ptr::null_mut() ;
;
;
let mut previous_bucket : usize = 0_usize ;
;
;
'loop_: while ! ( ( link ).is_null() ) { let mut next : *mut std___cpp2rust_hash_link = ( * link ) . next ;
;
;
let mut bucket : usize = std___cpp2rust_hash_table_std_coroutine_handle_void___std_coroutine_handle_void___std___cpp2rust_key_of_set_std_coroutine_handle_void____std_hash_std_coroutine_handle_void____std_equal_to_std_coroutine_handle_void____std_allocator_std_coroutine_handle_void____true_::__bucket ( LvalueRef::bind(( this ) .cast_const() ) , ( link ) .cast_const() , ) ;
;
;
{ std___cpp2rust_hash_table_std_coroutine_handle_void___std_coroutine_handle_void___std___cpp2rust_key_of_set_std_coroutine_handle_void____std_hash_std_coroutine_handle_void____std_equal_to_std_coroutine_handle_void____std_allocator_std_coroutine_handle_void____true_::__link_first ( LvalueRef::bind(this ) , link , bucket , ) ;
} previous = link ;
previous_bucket = bucket ;
link = next ;
} } unsafe fn __reset_buckets ( this: LvalueRef<Self> , mut count : usize , ) { let this =  this.as_ptr() as *mut std___cpp2rust_hash_table_std_coroutine_handle_void___std_coroutine_handle_void___std___cpp2rust_key_of_set_std_coroutine_handle_void____std_hash_std_coroutine_handle_void____std_equal_to_std_coroutine_handle_void____std_allocator_std_coroutine_handle_void____true_  ; if (   ( count ) != ( ( * this ) . bucket_count_ )   ) || ( ( ( * this ) . buckets_ ).is_null() ) { { let __p = ( * this ) . buckets_ ;
if !__p.is_null() { ::std::mem::drop(Box::from_raw(
          ::std::slice::from_raw_parts_mut(__p,
            libcc2rs::malloc_usable_size(__p as *mut ::libc::c_void) /
            ::std::mem::size_of::<*mut std___cpp2rust_hash_link >()))) } } ;
( * this ) . buckets_ = Box::leak((0..checked_array_size_14 ( count , ) ).map(|_| std::ptr::null_mut()).collect::<Box<[*mut std___cpp2rust_hash_link ]>>()) .as_mut_ptr() ;
( * this ) . bucket_count_ = count ;
} { let mut i : usize = 0_usize ;
;
;
'loop_: while   ( i ) < ( count )   { 'for_body: { ( * ( * this ) . buckets_ . offset ( ( i ) as isize ) ) = std::ptr::null_mut() ;
} i .prefix_inc() ;
} } } unsafe fn __reset ( this: LvalueRef<Self> , mut count : usize , ) { let this =  this.as_ptr() as *mut std___cpp2rust_hash_table_std_coroutine_handle_void___std_coroutine_handle_void___std___cpp2rust_key_of_set_std_coroutine_handle_void____std_hash_std_coroutine_handle_void____std_equal_to_std_coroutine_handle_void____std_allocator_std_coroutine_handle_void____true_  ; ( * ( * this ) . head_ ) . next = std::ptr::null_mut() ;
( * this ) . size_ = 0_usize ;
std___cpp2rust_hash_table_std_coroutine_handle_void___std_coroutine_handle_void___std___cpp2rust_key_of_set_std_coroutine_handle_void____std_hash_std_coroutine_handle_void____std_equal_to_std_coroutine_handle_void____std_allocator_std_coroutine_handle_void____true_::__reset_buckets ( LvalueRef::bind(this ) , count , ) ;
} unsafe fn __destroy ( this: LvalueRef<Self> , ) { let this =  this.as_ptr() as *mut std___cpp2rust_hash_table_std_coroutine_handle_void___std_coroutine_handle_void___std___cpp2rust_key_of_set_std_coroutine_handle_void____std_hash_std_coroutine_handle_void____std_equal_to_std_coroutine_handle_void____std_allocator_std_coroutine_handle_void____true_  ; let mut link : *mut std___cpp2rust_hash_link = ( * ( * this ) . head_ ) . next ;
;
;
'loop_: while ! ( ( link ).is_null() ) { let mut next : *mut std___cpp2rust_hash_link = ( * link ) . next ;
;
;
std___cpp2rust_hash_table_std_coroutine_handle_void___std_coroutine_handle_void___std___cpp2rust_key_of_set_std_coroutine_handle_void____std_hash_std_coroutine_handle_void____std_equal_to_std_coroutine_handle_void____std_allocator_std_coroutine_handle_void____true_::__delete ( LvalueRef::bind(( this ) .cast_const() ) ,  derived_ptr!(link , std___cpp2rust_hash_node_std_coroutine_handle_void__, __base) as *mut std___cpp2rust_hash_node_std_coroutine_handle_void__   , ) ;
link = next ;
} ( * ( * this ) . head_ ) . next = std::ptr::null_mut() ;
} unsafe fn __copy_from ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_hash_table_std_coroutine_handle_void___std_coroutine_handle_void___std___cpp2rust_key_of_set_std_coroutine_handle_void____std_hash_std_coroutine_handle_void____std_equal_to_std_coroutine_handle_void____std_allocator_std_coroutine_handle_void____true_ >>, ) { let this =  this.as_ptr() as *mut std___cpp2rust_hash_table_std_coroutine_handle_void___std_coroutine_handle_void___std___cpp2rust_key_of_set_std_coroutine_handle_void____std_hash_std_coroutine_handle_void____std_equal_to_std_coroutine_handle_void____std_allocator_std_coroutine_handle_void____true_  ; let other =  other.as_ptr() as *const std___cpp2rust_hash_table_std_coroutine_handle_void___std_coroutine_handle_void___std___cpp2rust_key_of_set_std_coroutine_handle_void____std_hash_std_coroutine_handle_void____std_equal_to_std_coroutine_handle_void____std_allocator_std_coroutine_handle_void____true_  ; std___cpp2rust_hash_table_std_coroutine_handle_void___std_coroutine_handle_void___std___cpp2rust_key_of_set_std_coroutine_handle_void____std_hash_std_coroutine_handle_void____std_equal_to_std_coroutine_handle_void____std_allocator_std_coroutine_handle_void____true_::__reset ( LvalueRef::bind(this ) , ( * other ) . bucket_count_ , ) ;
let mut last : *mut std___cpp2rust_hash_link = ( * this ) . head_ ;
;
;
{ let mut link : *mut std___cpp2rust_hash_link = ( * ( * other ) . head_ ) . next ;
;
;
'loop_: while ! ( ( link ).is_null() ) { 'for_body: { let mut node : *mut std___cpp2rust_hash_node_std_coroutine_handle_void__ = std___cpp2rust_hash_table_std_coroutine_handle_void___std_coroutine_handle_void___std___cpp2rust_key_of_set_std_coroutine_handle_void____std_hash_std_coroutine_handle_void____std_equal_to_std_coroutine_handle_void____std_allocator_std_coroutine_handle_void____true_::__new_83_struct_std_coroutine_handle_void__ref ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind ( & mut ( * (derived_ptr!(link , std___cpp2rust_hash_node_std_coroutine_handle_void__, __base) as *mut std___cpp2rust_hash_node_std_coroutine_handle_void__ ) ) . value ) , ) ;
;
;
( * node ) . code = ( * (derived_ptr!(link , std___cpp2rust_hash_node_std_coroutine_handle_void__, __base) as *mut std___cpp2rust_hash_node_std_coroutine_handle_void__ ) ) . code ;
( * last ) . next =  base_ptr!(node , __base) as *mut std___cpp2rust_hash_link   ;
let mut bucket : usize = std___cpp2rust_hash_table_std_coroutine_handle_void___std_coroutine_handle_void___std___cpp2rust_key_of_set_std_coroutine_handle_void____std_hash_std_coroutine_handle_void____std_equal_to_std_coroutine_handle_void____std_allocator_std_coroutine_handle_void____true_::__bucket ( LvalueRef::bind(( this ) .cast_const() ) ,  base_ptr!(node , __base) as *const std___cpp2rust_hash_link   , ) ;
;
;
if (   * ( * this ) . buckets_ . offset ( ( bucket ) as isize )   ).is_null() { ( * ( * this ) . buckets_ . offset ( ( bucket ) as isize ) ) = last ;
} last =  base_ptr!(node , __base) as *mut std___cpp2rust_hash_link   ;
} link = ( * link ) . next ;
} } ( * this ) . size_ = ( * other ) . size_ ;
( * this ) . max_load_factor_ = ( * other ) . max_load_factor_ ;
( * this ) . next_resize_ = ( * other ) . next_resize_ ;
} unsafe fn __new_83_const_struct_std_coroutine_handle_void__ref ( this: LvalueRef<Const<Self>> , args: LvalueRef<Const<std_coroutine_handle_void_ >>, ) -> *mut std___cpp2rust_hash_node_std_coroutine_handle_void__ { let this =  this.as_ptr() as *const std___cpp2rust_hash_table_std_coroutine_handle_void___std_coroutine_handle_void___std___cpp2rust_key_of_set_std_coroutine_handle_void____std_hash_std_coroutine_handle_void____std_equal_to_std_coroutine_handle_void____std_allocator_std_coroutine_handle_void____true_  ; let args =  args.as_ptr() as *const std_coroutine_handle_void_  ; return __cpp2rust_new_node_1 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , LvalueRef ::bind ( args ) , ) ;
} unsafe fn __new_83_struct_std_coroutine_handle_void__ref ( this: LvalueRef<Const<Self>> , args: LvalueRef<std_coroutine_handle_void_ >, ) -> *mut std___cpp2rust_hash_node_std_coroutine_handle_void__ { let this =  this.as_ptr() as *const std___cpp2rust_hash_table_std_coroutine_handle_void___std_coroutine_handle_void___std___cpp2rust_key_of_set_std_coroutine_handle_void____std_hash_std_coroutine_handle_void____std_equal_to_std_coroutine_handle_void____std_allocator_std_coroutine_handle_void____true_  ; let args =  args.as_ptr() as *mut std_coroutine_handle_void_  ; return __cpp2rust_new_node_2 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , LvalueRef ::bind ( args ) , ) ;
} unsafe fn __new_83_struct_std_coroutine_handle_void_ ( this: LvalueRef<Const<Self>> , args: RvalueRef<std_coroutine_handle_void_ >, ) -> *mut std___cpp2rust_hash_node_std_coroutine_handle_void__ { let this =  this.as_ptr() as *const std___cpp2rust_hash_table_std_coroutine_handle_void___std_coroutine_handle_void___std___cpp2rust_key_of_set_std_coroutine_handle_void____std_hash_std_coroutine_handle_void____std_equal_to_std_coroutine_handle_void____std_allocator_std_coroutine_handle_void____true_  ; let args =  args.as_ptr() as *mut std_coroutine_handle_void_  ; return __cpp2rust_new_node_3 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , RvalueRef ::bind ( args ) , ) ;
} unsafe fn __insert_all_86_const_struct_std_coroutine_handle_void__ptr ( this: LvalueRef<Self> , mut first : *const std_coroutine_handle_void_ , mut last : *const std_coroutine_handle_void_ , mut buckets : usize , ) { let this =  this.as_ptr() as *mut std___cpp2rust_hash_table_std_coroutine_handle_void___std_coroutine_handle_void___std___cpp2rust_key_of_set_std_coroutine_handle_void____std_hash_std_coroutine_handle_void____std_equal_to_std_coroutine_handle_void____std_allocator_std_coroutine_handle_void____true_  ; { } ( { let __object = this ; let _count: usize  = std___cpp2rust_hash_table_std_coroutine_handle_void___std_coroutine_handle_void___std___cpp2rust_key_of_set_std_coroutine_handle_void____std_hash_std_coroutine_handle_void____std_equal_to_std_coroutine_handle_void____std_allocator_std_coroutine_handle_void____true_::__next_bucket_count ( LvalueRef::bind(this ) , buckets , ) ; std___cpp2rust_hash_table_std_coroutine_handle_void___std_coroutine_handle_void___std___cpp2rust_key_of_set_std_coroutine_handle_void____std_hash_std_coroutine_handle_void____std_equal_to_std_coroutine_handle_void____std_allocator_std_coroutine_handle_void____true_::__reset ( LvalueRef::bind(__object) , _count , ) } ) ;
'loop_: while   ( first ) != ( last )   { { let mut __v: (std___cpp2rust_hash_iterator_std_coroutine_handle_void___true_, bool)  = ZeroInitialization::zero_init(); std___cpp2rust_hash_table_std_coroutine_handle_void___std_coroutine_handle_void___std___cpp2rust_key_of_set_std_coroutine_handle_void____std_hash_std_coroutine_handle_void____std_equal_to_std_coroutine_handle_void____std_allocator_std_coroutine_handle_void____true_::insert_41 ( LvalueRef::bind(this ) , &raw mut __v , LvalueRef ::bind ( & ( * first ) ) , ) ;
} ;
first .prefix_inc() ;
} } unsafe fn __find_97_struct_std_coroutine_handle_void_ ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<std_coroutine_handle_void_ >>, mut code : usize , ) -> *mut std___cpp2rust_hash_node_std_coroutine_handle_void__ { let this =  this.as_ptr() as *const std___cpp2rust_hash_table_std_coroutine_handle_void___std_coroutine_handle_void___std___cpp2rust_key_of_set_std_coroutine_handle_void____std_hash_std_coroutine_handle_void____std_equal_to_std_coroutine_handle_void____std_allocator_std_coroutine_handle_void____true_  ; let key =  key.as_ptr() as *const std_coroutine_handle_void_  ; let mut bucket : usize = ( code ) . wrapping_rem ( ( * this ) . bucket_count_ ) ;
;
;
if (   * ( * this ) . buckets_ . offset ( ( bucket ) as isize )   ).is_null() { return std::ptr::null_mut() ;
} let mut link : *mut std___cpp2rust_hash_link = ( * ( * ( * this ) . buckets_ . offset ( ( bucket ) as isize ) ) ) . next ;
;
;
'loop_: while ( ! ( ( link ).is_null() ) ) && (   ( std___cpp2rust_hash_table_std_coroutine_handle_void___std_coroutine_handle_void___std___cpp2rust_key_of_set_std_coroutine_handle_void____std_hash_std_coroutine_handle_void____std_equal_to_std_coroutine_handle_void____std_allocator_std_coroutine_handle_void____true_::__bucket ( LvalueRef::bind(this ) , ( link ) .cast_const() , ) ) == ( bucket )   ) { let mut node : *mut std___cpp2rust_hash_node_std_coroutine_handle_void__ =  derived_ptr!(link , std___cpp2rust_hash_node_std_coroutine_handle_void__, __base) as *mut std___cpp2rust_hash_node_std_coroutine_handle_void__   ;
;
;
if (   ( ( * node ) . code ) == ( code )   ) && ( std_equal_to_std_coroutine_handle_void__ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . equal_ ) , LvalueRef ::bind ( key ) , LvalueRef ::bind (  (std___cpp2rust_hash_table_std_coroutine_handle_void___std_coroutine_handle_void___std___cpp2rust_key_of_set_std_coroutine_handle_void____std_hash_std_coroutine_handle_void____std_equal_to_std_coroutine_handle_void____std_allocator_std_coroutine_handle_void____true_::__key ( ( link ) .cast_const() , ) ).as_ptr() as *const std_coroutine_handle_void_   ) , ) ) { return node ;
} link = ( * link ) . next ;
} return std::ptr::null_mut() ;
} }
impl Destructible for std___cpp2rust_hash_table_std_coroutine_handle_void___std_coroutine_handle_void___std___cpp2rust_key_of_set_std_coroutine_handle_void____std_hash_std_coroutine_handle_void____std_equal_to_std_coroutine_handle_void____std_allocator_std_coroutine_handle_void____true_ { unsafe fn destroy ( this: LvalueRef<Self> , ) { let _noexcept = ::libcc2rs::NoExcept::new(); let this =  this.as_ptr() as *mut std___cpp2rust_hash_table_std_coroutine_handle_void___std_coroutine_handle_void___std___cpp2rust_key_of_set_std_coroutine_handle_void____std_hash_std_coroutine_handle_void____std_equal_to_std_coroutine_handle_void____std_allocator_std_coroutine_handle_void____true_  ; std___cpp2rust_hash_table_std_coroutine_handle_void___std_coroutine_handle_void___std___cpp2rust_key_of_set_std_coroutine_handle_void____std_hash_std_coroutine_handle_void____std_equal_to_std_coroutine_handle_void____std_allocator_std_coroutine_handle_void____true_::__destroy ( LvalueRef::bind(this ) , ) ;
{ let __p = ( * this ) . buckets_ ;
if !__p.is_null() { ::std::mem::drop(Box::from_raw(
          ::std::slice::from_raw_parts_mut(__p,
            libcc2rs::malloc_usable_size(__p as *mut ::libc::c_void) /
            ::std::mem::size_of::<*mut std___cpp2rust_hash_link >()))) } } ;
{ let __p = ( * this ) . head_ ;
if !__p.is_null() { ::std::mem::drop(Box::from_raw(__p)) } } ;
Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).allocator_));
} }
impl CopyAssignable for std___cpp2rust_hash_table_std_coroutine_handle_void___std_coroutine_handle_void___std___cpp2rust_key_of_set_std_coroutine_handle_void____std_hash_std_coroutine_handle_void____std_equal_to_std_coroutine_handle_void____std_allocator_std_coroutine_handle_void____true_ { unsafe fn copy_assign ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_hash_table_std_coroutine_handle_void___std_coroutine_handle_void___std___cpp2rust_key_of_set_std_coroutine_handle_void____std_hash_std_coroutine_handle_void____std_equal_to_std_coroutine_handle_void____std_allocator_std_coroutine_handle_void____true_ >>, ) -> LvalueRef<std___cpp2rust_hash_table_std_coroutine_handle_void___std_coroutine_handle_void___std___cpp2rust_key_of_set_std_coroutine_handle_void____std_hash_std_coroutine_handle_void____std_equal_to_std_coroutine_handle_void____std_allocator_std_coroutine_handle_void____true_ > { let this =  this.as_ptr() as *mut std___cpp2rust_hash_table_std_coroutine_handle_void___std_coroutine_handle_void___std___cpp2rust_key_of_set_std_coroutine_handle_void____std_hash_std_coroutine_handle_void____std_equal_to_std_coroutine_handle_void____std_allocator_std_coroutine_handle_void____true_  ; let other =  other.as_ptr() as *const std___cpp2rust_hash_table_std_coroutine_handle_void___std_coroutine_handle_void___std___cpp2rust_key_of_set_std_coroutine_handle_void____std_hash_std_coroutine_handle_void____std_equal_to_std_coroutine_handle_void____std_allocator_std_coroutine_handle_void____true_  ; if   ( ( this ) .cast_const() ) != (   other   )   { std___cpp2rust_hash_table_std_coroutine_handle_void___std_coroutine_handle_void___std___cpp2rust_key_of_set_std_coroutine_handle_void____std_hash_std_coroutine_handle_void____std_equal_to_std_coroutine_handle_void____std_allocator_std_coroutine_handle_void____true_::__destroy ( LvalueRef::bind(this ) , ) ;
_ = ( &raw const ( * this ) . hash_ , ( * other ) . hash_ ) ;
_ = ( &raw const ( * this ) . equal_ , ( * other ) . equal_ ) ;
  { let _allocator: *mut CxxAllocator<std_coroutine_handle_void_>  = & mut ( * this ) . allocator_ ; let _other: *const CxxAllocator<std_coroutine_handle_void_>  = & ( * other ) . allocator_ ; __cpp2rust_copy_allocator_9 ( LvalueRef ::bind ( _allocator ) , LvalueRef ::bind ( _other ) , ) }   ;
std___cpp2rust_hash_table_std_coroutine_handle_void___std_coroutine_handle_void___std___cpp2rust_key_of_set_std_coroutine_handle_void____std_hash_std_coroutine_handle_void____std_equal_to_std_coroutine_handle_void____std_allocator_std_coroutine_handle_void____true_::__copy_from ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
} return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
impl MoveAssignable for std___cpp2rust_hash_table_std_coroutine_handle_void___std_coroutine_handle_void___std___cpp2rust_key_of_set_std_coroutine_handle_void____std_hash_std_coroutine_handle_void____std_equal_to_std_coroutine_handle_void____std_allocator_std_coroutine_handle_void____true_ { unsafe fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_hash_table_std_coroutine_handle_void___std_coroutine_handle_void___std___cpp2rust_key_of_set_std_coroutine_handle_void____std_hash_std_coroutine_handle_void____std_equal_to_std_coroutine_handle_void____std_allocator_std_coroutine_handle_void____true_ >, ) -> LvalueRef<std___cpp2rust_hash_table_std_coroutine_handle_void___std_coroutine_handle_void___std___cpp2rust_key_of_set_std_coroutine_handle_void____std_hash_std_coroutine_handle_void____std_equal_to_std_coroutine_handle_void____std_allocator_std_coroutine_handle_void____true_ > { let this =  this.as_ptr() as *mut std___cpp2rust_hash_table_std_coroutine_handle_void___std_coroutine_handle_void___std___cpp2rust_key_of_set_std_coroutine_handle_void____std_hash_std_coroutine_handle_void____std_equal_to_std_coroutine_handle_void____std_allocator_std_coroutine_handle_void____true_  ; let other =  other.as_ptr() as *mut std___cpp2rust_hash_table_std_coroutine_handle_void___std_coroutine_handle_void___std___cpp2rust_key_of_set_std_coroutine_handle_void____std_hash_std_coroutine_handle_void____std_equal_to_std_coroutine_handle_void____std_allocator_std_coroutine_handle_void____true_  ; if   ( this ) != (   other   )   { std___cpp2rust_hash_table_std_coroutine_handle_void___std_coroutine_handle_void___std___cpp2rust_key_of_set_std_coroutine_handle_void____std_hash_std_coroutine_handle_void____std_equal_to_std_coroutine_handle_void____std_allocator_std_coroutine_handle_void____true_::clear ( LvalueRef::bind(this ) , ) ;
if   { let _a: *const CxxAllocator<std_coroutine_handle_void_>  = & ( * this ) . allocator_ ; let _b: *const CxxAllocator<std_coroutine_handle_void_>  = & ( * other ) . allocator_ ; __cpp2rust_takes_memory_7 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( _b ) , ) }   {   { let _allocator: *mut CxxAllocator<std_coroutine_handle_void_>  = & mut ( * this ) . allocator_ ; let _other: *mut CxxAllocator<std_coroutine_handle_void_>  = & mut ( * other ) . allocator_ ; __cpp2rust_move_allocator_8 ( LvalueRef ::bind ( _allocator ) , LvalueRef ::bind ( _other ) , ) }   ;
std___cpp2rust_hash_table_std_coroutine_handle_void___std_coroutine_handle_void___std___cpp2rust_key_of_set_std_coroutine_handle_void____std_hash_std_coroutine_handle_void____std_equal_to_std_coroutine_handle_void____std_allocator_std_coroutine_handle_void____true_::__swap ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
( * other ) . next_resize_ = 0_usize ;
std___cpp2rust_hash_table_std_coroutine_handle_void___std_coroutine_handle_void___std___cpp2rust_key_of_set_std_coroutine_handle_void____std_hash_std_coroutine_handle_void____std_equal_to_std_coroutine_handle_void____std_allocator_std_coroutine_handle_void____true_::__reset ( LvalueRef::bind(&raw mut ( * other ) ) , 1_usize , ) ;
} else { std___cpp2rust_hash_table_std_coroutine_handle_void___std_coroutine_handle_void___std___cpp2rust_key_of_set_std_coroutine_handle_void____std_hash_std_coroutine_handle_void____std_equal_to_std_coroutine_handle_void____std_allocator_std_coroutine_handle_void____true_::__take ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
} } return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
static mut small_11: std::cell::LazyCell<[u32; 14]> = std::cell::LazyCell::new(|| unsafe {
    [
        1_u32, 2_u32, 2_u32, 3_u32, 5_u32, 5_u32, 7_u32, 7_u32, 11_u32, 11_u32, 11_u32, 11_u32,
        13_u32, 13_u32,
    ]
});
static mut primes_12: std::cell::LazyCell<[u32; 239]> = std::cell::LazyCell::new(|| unsafe {
    [
        17_u32,
        19_u32,
        23_u32,
        29_u32,
        31_u32,
        37_u32,
        41_u32,
        43_u32,
        47_u32,
        53_u32,
        59_u32,
        61_u32,
        67_u32,
        71_u32,
        73_u32,
        79_u32,
        83_u32,
        89_u32,
        97_u32,
        103_u32,
        109_u32,
        113_u32,
        127_u32,
        137_u32,
        139_u32,
        149_u32,
        157_u32,
        167_u32,
        179_u32,
        193_u32,
        199_u32,
        211_u32,
        227_u32,
        241_u32,
        257_u32,
        277_u32,
        293_u32,
        313_u32,
        337_u32,
        359_u32,
        383_u32,
        409_u32,
        439_u32,
        467_u32,
        503_u32,
        541_u32,
        577_u32,
        619_u32,
        661_u32,
        709_u32,
        761_u32,
        823_u32,
        887_u32,
        953_u32,
        1031_u32,
        1109_u32,
        1193_u32,
        1289_u32,
        1381_u32,
        1493_u32,
        1613_u32,
        1741_u32,
        1879_u32,
        2029_u32,
        2179_u32,
        2357_u32,
        2549_u32,
        2753_u32,
        2971_u32,
        3209_u32,
        3469_u32,
        3739_u32,
        4027_u32,
        4349_u32,
        4703_u32,
        5087_u32,
        5503_u32,
        5953_u32,
        6427_u32,
        6949_u32,
        7517_u32,
        8123_u32,
        8783_u32,
        9497_u32,
        10273_u32,
        11113_u32,
        12011_u32,
        12983_u32,
        14033_u32,
        15173_u32,
        16411_u32,
        17749_u32,
        19183_u32,
        20753_u32,
        22447_u32,
        24281_u32,
        26267_u32,
        28411_u32,
        30727_u32,
        33223_u32,
        35933_u32,
        38873_u32,
        42043_u32,
        45481_u32,
        49201_u32,
        53201_u32,
        57557_u32,
        62233_u32,
        67307_u32,
        72817_u32,
        78779_u32,
        85229_u32,
        92203_u32,
        99733_u32,
        107897_u32,
        116731_u32,
        126271_u32,
        136607_u32,
        147793_u32,
        159871_u32,
        172933_u32,
        187091_u32,
        202409_u32,
        218971_u32,
        236897_u32,
        256279_u32,
        277261_u32,
        299951_u32,
        324503_u32,
        351061_u32,
        379787_u32,
        410857_u32,
        444487_u32,
        480881_u32,
        520241_u32,
        562841_u32,
        608903_u32,
        658753_u32,
        712697_u32,
        771049_u32,
        834181_u32,
        902483_u32,
        976369_u32,
        1056323_u32,
        1142821_u32,
        1236397_u32,
        1337629_u32,
        1447153_u32,
        1565659_u32,
        1693859_u32,
        1832561_u32,
        1982627_u32,
        2144977_u32,
        2320627_u32,
        2510653_u32,
        2716249_u32,
        2938679_u32,
        3179303_u32,
        3439651_u32,
        3721303_u32,
        4026031_u32,
        4355707_u32,
        4712381_u32,
        5098259_u32,
        5515729_u32,
        5967347_u32,
        6456007_u32,
        6984629_u32,
        7556579_u32,
        8175383_u32,
        8844859_u32,
        9569143_u32,
        10352717_u32,
        11200489_u32,
        12117689_u32,
        13109983_u32,
        14183539_u32,
        15345007_u32,
        16601593_u32,
        17961079_u32,
        19431899_u32,
        21023161_u32,
        22744717_u32,
        24607243_u32,
        26622317_u32,
        28802401_u32,
        31160981_u32,
        33712729_u32,
        36473443_u32,
        39460231_u32,
        42691603_u32,
        46187573_u32,
        49969847_u32,
        54061849_u32,
        58488943_u32,
        63278561_u32,
        68460391_u32,
        74066549_u32,
        80131819_u32,
        86693767_u32,
        93793069_u32,
        101473717_u32,
        109783337_u32,
        118773397_u32,
        128499677_u32,
        139022417_u32,
        150406843_u32,
        162723577_u32,
        176048909_u32,
        190465427_u32,
        206062531_u32,
        222936881_u32,
        241193053_u32,
        260944219_u32,
        282312799_u32,
        305431229_u32,
        330442829_u32,
        357502601_u32,
        386778277_u32,
        418451333_u32,
        452718089_u32,
        489790921_u32,
        529899637_u32,
        573292817_u32,
        620239453_u32,
        671030513_u32,
        725980837_u32,
        785430967_u32,
        849749479_u32,
        919334987_u32,
        994618837_u32,
        1076067617_u32,
        1164186217_u32,
        1259520799_u32,
        1362662261_u32,
        1474249943_u32,
        1594975441_u32,
        1725587117_u32,
        1866894511_u32,
    ]
});
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_coroutine_handle_void_ {
    address_: *mut ::libc::c_void,
}
impl std_coroutine_handle_void_ {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn constructor_2(this: *mut Self, mut _a0: *mut ::libc::c_void) {
        (&raw mut (*this).address_).write(std::ptr::null_mut());
    }
    pub unsafe fn operator_assign_3(
        this: LvalueRef<Self>,
        mut _a0: *mut ::libc::c_void,
    ) -> LvalueRef<std_coroutine_handle_void_> {
        let this = this.as_ptr() as *mut std_coroutine_handle_void_;
        (*this).address_ = std::ptr::null_mut();
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn address(this: LvalueRef<Const<Self>>) -> *mut ::libc::c_void {
        let this = this.as_ptr() as *const std_coroutine_handle_void_;
        return (*this).address_;
    }
    pub unsafe fn from_address(mut address: *mut ::libc::c_void) -> std_coroutine_handle_void_ {
        let mut result: std_coroutine_handle_void_ = <std_coroutine_handle_void_>::default();
        result.address_ = address;
        return result;
    }
    pub unsafe fn to_bool(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.as_ptr() as *const std_coroutine_handle_void_;
        return !(((*this).address_).is_null());
    }
    pub unsafe fn done(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.as_ptr() as *const std_coroutine_handle_void_;
        return libcc2rs::coroutine::done((*this).address_);
    }
    pub unsafe fn operator_call(this: LvalueRef<Const<Self>>) {
        let this = this.as_ptr() as *const std_coroutine_handle_void_;
        libcc2rs::coroutine::resume((*this).address_);
    }
    pub unsafe fn resume(this: LvalueRef<Const<Self>>) {
        let this = this.as_ptr() as *const std_coroutine_handle_void_;
        libcc2rs::coroutine::resume((*this).address_);
    }
    pub unsafe fn destroy(this: LvalueRef<Const<Self>>) {
        let this = this.as_ptr() as *const std_coroutine_handle_void_;
        libcc2rs::coroutine::destroy((*this).address_);
    }
}
impl Default for std_coroutine_handle_void_ {
    fn default() -> Self {
        unsafe {
            std_coroutine_handle_void_ {
                address_: std::ptr::null_mut(),
            }
        }
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_coroutine_handle_std_noop_coroutine_promise_ {
    address_: *mut ::libc::c_void,
}
impl std_coroutine_handle_std_noop_coroutine_promise_ {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn to_std_coroutine_handle_void_(
        this: LvalueRef<Const<Self>>,
    ) -> std_coroutine_handle_void_ {
        let this = this.as_ptr() as *const std_coroutine_handle_std_noop_coroutine_promise_;
        return std_coroutine_handle_void_::from_address((*this).address_);
    }
    pub unsafe fn to_bool(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.as_ptr() as *const std_coroutine_handle_std_noop_coroutine_promise_;
        return true;
    }
    pub unsafe fn done(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.as_ptr() as *const std_coroutine_handle_std_noop_coroutine_promise_;
        return false;
    }
    pub unsafe fn operator_call(this: LvalueRef<Const<Self>>) {
        let this = this.as_ptr() as *const std_coroutine_handle_std_noop_coroutine_promise_;
    }
    pub unsafe fn resume(this: LvalueRef<Const<Self>>) {
        let this = this.as_ptr() as *const std_coroutine_handle_std_noop_coroutine_promise_;
    }
    pub unsafe fn destroy(this: LvalueRef<Const<Self>>) {
        let this = this.as_ptr() as *const std_coroutine_handle_std_noop_coroutine_promise_;
    }
    pub unsafe fn promise(this: LvalueRef<Const<Self>>) -> LvalueRef<std_noop_coroutine_promise> {
        let this = this.as_ptr() as *const std_coroutine_handle_std_noop_coroutine_promise_;
        return LvalueRef::bind(
            &mut (*std::cell::LazyCell::force_mut(&mut *&raw mut __cpp2rust_noop_promise_15)),
        );
    }
    pub unsafe fn address(this: LvalueRef<Const<Self>>) -> *mut ::libc::c_void {
        let this = this.as_ptr() as *const std_coroutine_handle_std_noop_coroutine_promise_;
        return (*this).address_;
    }
}
impl Default for std_coroutine_handle_std_noop_coroutine_promise_ {
    fn default() -> Self {
        unsafe {
            std_coroutine_handle_std_noop_coroutine_promise_ {
                address_: <*mut ::libc::c_void as libcc2rs::coroutine::Handle>::noop(),
            }
        }
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_coroutine_handle_Fire_promise_type_ {
    address_: *mut ::libc::c_void,
}
impl std_coroutine_handle_Fire_promise_type_ {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn from_address(
        mut address: *mut ::libc::c_void,
    ) -> std_coroutine_handle_Fire_promise_type_ {
        let mut result: std_coroutine_handle_Fire_promise_type_ =
            <std_coroutine_handle_Fire_promise_type_>::default();
        result.address_ = address;
        return result;
    }
    pub unsafe fn to_std_coroutine_handle_void_(
        this: LvalueRef<Const<Self>>,
    ) -> std_coroutine_handle_void_ {
        let this = this.as_ptr() as *const std_coroutine_handle_Fire_promise_type_;
        return std_coroutine_handle_void_::from_address((*this).address_);
    }
}
impl Default for std_coroutine_handle_Fire_promise_type_ {
    fn default() -> Self {
        unsafe {
            std_coroutine_handle_Fire_promise_type_ {
                address_: std::ptr::null_mut(),
            }
        }
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_coroutine_handle_Counter_promise_type_ {
    address_: *mut ::libc::c_void,
}
impl std_coroutine_handle_Counter_promise_type_ {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn from_promise(
        promise: LvalueRef<Counter_promise_type>,
    ) -> std_coroutine_handle_Counter_promise_type_ {
        let promise = promise.as_ptr() as *mut Counter_promise_type;
        return std_coroutine_handle_Counter_promise_type_::from_address(
            <*mut ::libc::c_void as libcc2rs::coroutine::Handle>::from_promise(
                (promise) as *mut ::libc::c_void,
            ),
        );
    }
    pub unsafe fn from_address(
        mut address: *mut ::libc::c_void,
    ) -> std_coroutine_handle_Counter_promise_type_ {
        let mut result: std_coroutine_handle_Counter_promise_type_ =
            <std_coroutine_handle_Counter_promise_type_>::default();
        result.address_ = address;
        return result;
    }
    pub unsafe fn to_std_coroutine_handle_void_(
        this: LvalueRef<Const<Self>>,
    ) -> std_coroutine_handle_void_ {
        let this = this.as_ptr() as *const std_coroutine_handle_Counter_promise_type_;
        return std_coroutine_handle_void_::from_address((*this).address_);
    }
    pub unsafe fn done(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.as_ptr() as *const std_coroutine_handle_Counter_promise_type_;
        return libcc2rs::coroutine::done((*this).address_);
    }
    pub unsafe fn operator_call(this: LvalueRef<Const<Self>>) {
        let this = this.as_ptr() as *const std_coroutine_handle_Counter_promise_type_;
        libcc2rs::coroutine::resume((*this).address_);
    }
    pub unsafe fn resume(this: LvalueRef<Const<Self>>) {
        let this = this.as_ptr() as *const std_coroutine_handle_Counter_promise_type_;
        libcc2rs::coroutine::resume((*this).address_);
    }
    pub unsafe fn promise(this: LvalueRef<Const<Self>>) -> LvalueRef<Counter_promise_type> {
        let this = this.as_ptr() as *const std_coroutine_handle_Counter_promise_type_;
        return LvalueRef::bind(
            &mut (*((libcc2rs::coroutine::promise((*this).address_)) as *mut Counter_promise_type)),
        );
    }
}
impl Default for std_coroutine_handle_Counter_promise_type_ {
    fn default() -> Self {
        unsafe {
            std_coroutine_handle_Counter_promise_type_ {
                address_: std::ptr::null_mut(),
            }
        }
    }
}
pub unsafe fn operator_eq_0(
    mut a: std_coroutine_handle_void_,
    mut b: std_coroutine_handle_void_,
) -> bool {
    return (std_coroutine_handle_void_::address(LvalueRef::bind(&raw const a)))
        == (std_coroutine_handle_void_::address(LvalueRef::bind(&raw const b)));
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_noop_coroutine_promise {
    __empty: EmptyObject,
}
pub static mut __cpp2rust_noop_promise_15: std::cell::LazyCell<std_noop_coroutine_promise> =
    std::cell::LazyCell::new(|| unsafe { <std_noop_coroutine_promise>::default() });
pub unsafe fn noop_coroutine_16() -> std_coroutine_handle_std_noop_coroutine_promise_ {
    return <std_coroutine_handle_std_noop_coroutine_promise_>::default();
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_suspend_always {
    __empty: EmptyObject,
}
impl std_suspend_always {
    pub unsafe fn await_ready(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.as_ptr() as *const std_suspend_always;
        return false;
    }
    pub unsafe fn await_suspend(this: LvalueRef<Const<Self>>, mut _a0: std_coroutine_handle_void_) {
        let this = this.as_ptr() as *const std_suspend_always;
    }
    pub unsafe fn await_resume(this: LvalueRef<Const<Self>>) {
        let this = this.as_ptr() as *const std_suspend_always;
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_suspend_never {
    __empty: EmptyObject,
}
impl std_suspend_never {
    pub unsafe fn await_ready(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.as_ptr() as *const std_suspend_never;
        return true;
    }
    pub unsafe fn await_suspend(this: LvalueRef<Const<Self>>, mut _a0: std_coroutine_handle_void_) {
        let this = this.as_ptr() as *const std_suspend_never;
    }
    pub unsafe fn await_resume(this: LvalueRef<Const<Self>>) {
        let this = this.as_ptr() as *const std_suspend_never;
    }
}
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
    pub unsafe fn constructor_2(this: *mut Self, mut p: *mut i32) {
        (&raw mut (*this).pointer_).write(p);
    }
    pub unsafe fn __destroy(this: LvalueRef<Self>, mut p: *mut i32) {
        let this =
            this.as_ptr() as *mut std___unique_ptr_data_int_ptr__std_default_delete_int___true_;
        let mut deleter: std_default_delete_int_ = <std_default_delete_int_>::default();
        std_default_delete_int_::operator_call(LvalueRef::bind(&raw const deleter), p);
    }
}
impl std_unique_ptr_int__std_default_delete_int__ {
    pub unsafe fn constructor_3_1(this: *mut Self, mut p: *mut i32) {
        std___unique_ptr_data_int_ptr__std_default_delete_int___true_::constructor_2(
            &raw mut (*this).data_,
            p,
        );
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_three_way_comparable]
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
pub unsafe fn make_unique_17(
    __return: *mut std_unique_ptr_int__std_default_delete_int__,
    args: RvalueRef<i32>,
) {
    let args = args.as_ptr() as *mut i32;
    std_unique_ptr_int__std_default_delete_int__::constructor_3_1(
        __return,
        Box::leak(Box::new(*args)) as *mut i32,
    );
    return;
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct std_unordered_set_std_coroutine_handle_void___std_hash_std_coroutine_handle_void____std_equal_to_std_coroutine_handle_void____std_allocator_std_coroutine_handle_void___ { pub __base : std___cpp2rust_hash_table_std_coroutine_handle_void___std_coroutine_handle_void___std___cpp2rust_key_of_set_std_coroutine_handle_void____std_hash_std_coroutine_handle_void____std_equal_to_std_coroutine_handle_void____std_allocator_std_coroutine_handle_void____true_ , }
impl std_unordered_set_std_coroutine_handle_void___std_hash_std_coroutine_handle_void____std_equal_to_std_coroutine_handle_void____std_allocator_std_coroutine_handle_void___ { pub unsafe fn constructor_3(this: *mut Self, _a0: LvalueRef<Const<std_unordered_set_std_coroutine_handle_void___std_hash_std_coroutine_handle_void____std_equal_to_std_coroutine_handle_void____std_allocator_std_coroutine_handle_void___ >>, ) { let _a0 =  _a0.as_ptr() as *const std_unordered_set_std_coroutine_handle_void___std_hash_std_coroutine_handle_void____std_equal_to_std_coroutine_handle_void____std_allocator_std_coroutine_handle_void___  ; std___cpp2rust_hash_table_std_coroutine_handle_void___std_coroutine_handle_void___std___cpp2rust_key_of_set_std_coroutine_handle_void____std_hash_std_coroutine_handle_void____std_equal_to_std_coroutine_handle_void____std_allocator_std_coroutine_handle_void____true_::constructor_13(&raw mut (*this).__base, LvalueRef::bind(& ( * _a0 ) . __base )) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
 } }); } pub unsafe fn constructor_4(this: *mut Self, _a0: RvalueRef<std_unordered_set_std_coroutine_handle_void___std_hash_std_coroutine_handle_void____std_equal_to_std_coroutine_handle_void____std_allocator_std_coroutine_handle_void___ >, ) { let _a0 =  _a0.as_ptr() as *mut std_unordered_set_std_coroutine_handle_void___std_hash_std_coroutine_handle_void____std_equal_to_std_coroutine_handle_void____std_allocator_std_coroutine_handle_void___  ; std___cpp2rust_hash_table_std_coroutine_handle_void___std_coroutine_handle_void___std___cpp2rust_key_of_set_std_coroutine_handle_void____std_hash_std_coroutine_handle_void____std_equal_to_std_coroutine_handle_void____std_allocator_std_coroutine_handle_void____true_::constructor_15(&raw mut (*this).__base, RvalueRef::bind(& mut ( * _a0 ) . __base )) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
 } }); } pub unsafe fn constructor_13(this: *mut Self, __a0: ParameterObject<CxxInitializerList<std_coroutine_handle_void_> >, mut __a1: usize , __a2: LvalueRef<Const<std_hash_std_coroutine_handle_void__ >>, __a3: LvalueRef<Const<std_equal_to_std_coroutine_handle_void__ >>, __a4: LvalueRef<Const<CxxAllocator<std_coroutine_handle_void_> >>, ) { let __a0 =  __a0.as_ptr() as *mut CxxInitializerList<std_coroutine_handle_void_>  ; let __a2 =  __a2.as_ptr() as *const std_hash_std_coroutine_handle_void__  ; let __a3 =  __a3.as_ptr() as *const std_equal_to_std_coroutine_handle_void__  ; let __a4 =  __a4.as_ptr() as *const CxxAllocator<std_coroutine_handle_void_>  ; std___cpp2rust_hash_table_std_coroutine_handle_void___std_coroutine_handle_void___std___cpp2rust_key_of_set_std_coroutine_handle_void____std_hash_std_coroutine_handle_void____std_equal_to_std_coroutine_handle_void____std_allocator_std_coroutine_handle_void____true_::constructor_9(&raw mut (*this).__base, ParameterObject::bind(__a0) , __a1 , LvalueRef::bind(__a2 ), LvalueRef::bind(__a3 ), LvalueRef::bind(__a4 )) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
 } }); } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct Fire_promise_type {
    __empty: EmptyObject,
}
impl Fire_promise_type {
    pub unsafe fn get_return_object(this: LvalueRef<Self>) -> Fire {
        let this = this.as_ptr() as *mut Fire_promise_type;
        return <Fire>::default();
    }
    pub unsafe fn initial_suspend(this: LvalueRef<Self>) -> std_suspend_never {
        let this = this.as_ptr() as *mut Fire_promise_type;
        return <std_suspend_never>::default();
    }
    pub unsafe fn final_suspend(this: LvalueRef<Self>) -> std_suspend_never {
        let this = this.as_ptr() as *mut Fire_promise_type;
        return <std_suspend_never>::default();
    }
    pub unsafe fn return_void(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut Fire_promise_type;
    }
    pub unsafe fn unhandled_exception(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut Fire_promise_type;
        ::libcc2rs::rethrow();
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct Fire {
    __empty: EmptyObject,
}
pub static mut queue_18: std::cell::LazyCell<CxxVector<std_coroutine_handle_void_>> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let __static: CxxVector<std_coroutine_handle_void_> = {
                let mut __v: CxxVector<std_coroutine_handle_void_> =
                    ZeroInitialization::zero_init();
                Constructor::construct(&raw mut __v, ());
                __v
            };
            libcc2rs::register_static_destructor(|| {
                Destructible::destroy(ReferenceBinding::bind_lvalue(
                    std::cell::LazyCell::force_mut(&mut *&raw mut queue_18),
                ))
            });
            __static
        }
    });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct Yield {
    pub really: bool,
}
impl Yield {
    pub unsafe fn await_ready(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.as_ptr() as *const Yield;
        return false;
    }
    pub unsafe fn await_suspend(this: LvalueRef<Self>, mut h: std_coroutine_handle_void_) -> bool {
        let this = this.as_ptr() as *mut Yield;
        if (*this).really {
            CxxVector::push_back(
                (&mut (*std::cell::LazyCell::force_mut(&mut *&raw mut queue_18))).bind_lvalue(),
                h,
            );
        }
        return (*this).really;
    }
    pub unsafe fn await_resume(this: LvalueRef<Self>) -> i32 {
        let this = this.as_ptr() as *mut Yield;
        return if (*this).really { 1 } else { 2 };
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct Ref {
    pub r: *mut i32,
}
impl Ref {
    pub unsafe fn await_ready(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.as_ptr() as *const Ref;
        return true;
    }
    pub unsafe fn await_suspend(this: LvalueRef<Self>, mut _a0: std_coroutine_handle_void_) {
        let this = this.as_ptr() as *mut Ref;
    }
    pub unsafe fn await_resume(this: LvalueRef<Self>) -> LvalueRef<i32> {
        let this = this.as_ptr() as *mut Ref;
        return LvalueRef::bind((*this).r);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct Str {
    pub s: Vec<libc::c_char>,
}
impl Str {
    pub unsafe fn await_ready(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.as_ptr() as *const Str;
        return false;
    }
    pub unsafe fn await_suspend(this: LvalueRef<Self>, mut h: std_coroutine_handle_void_) {
        let this = this.as_ptr() as *mut Str;
        CxxVector::push_back(
            (&mut (*std::cell::LazyCell::force_mut(&mut *&raw mut queue_18))).bind_lvalue(),
            h,
        );
    }
    pub unsafe fn await_resume(this: LvalueRef<Self>, __return: *mut Vec<libc::c_char>) {
        let this = this.as_ptr() as *mut Str;
        __return.write({
            let mut __tmp2 = ((*this).s).clone();
            __tmp2.pop();
            __tmp2.extend_from_slice(::std::slice::from_raw_parts(
                c"!".as_ptr(),
                (0..).position(|i| *(c"!".as_ptr()).add(i) == 0).unwrap(),
            ));
            __tmp2.push(0);
            __tmp2
        });
        return;
    }
    pub unsafe fn constructor_3(this: *mut Self, _a0: RvalueRef<Str>) {
        let _a0 = _a0.as_ptr() as *mut Str;
        (&raw mut (*this).s).write(std::mem::replace(&mut (*_a0).s, vec![0]));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).s));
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
    }
}
#[repr(C)]
#[derive(TypeTraits, CppRecord, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
pub struct Big {
    pub v: i32,
}
impl Big {
    pub unsafe fn constructor_1(this: *mut Self, mut i: i32) {
        (&raw mut (*this).v).write(i);
        libc::printf(c"Big %d\n".as_ptr() as *const libc::c_char, i);
    }
}
impl Destructible for Big {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.as_ptr() as *mut Big;
        libc::printf(c"~Big %d\n".as_ptr() as *const libc::c_char, (*this).v);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct MakeBig {
    __empty: EmptyObject,
}
impl MakeBig {
    pub unsafe fn await_ready(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.as_ptr() as *const MakeBig;
        return true;
    }
    pub unsafe fn await_suspend(this: LvalueRef<Self>, mut _a0: std_coroutine_handle_void_) {
        let this = this.as_ptr() as *mut MakeBig;
    }
    pub unsafe fn await_resume(this: LvalueRef<Self>, __return: *mut Big) {
        let this = this.as_ptr() as *mut MakeBig;
        Big::constructor_1(__return, 9);
        return;
    }
}
pub unsafe fn run_20(
    mut name: *const libc::c_char,
    p: ParameterObject<std_unique_ptr_int__std_default_delete_int__>,
) -> Fire {
    let p = p.as_ptr() as *mut std_unique_ptr_int__std_default_delete_int__;
    let p = {
        let __p: *mut std_unique_ptr_int__std_default_delete_int__ = Box::leak(Box::new(
            <std_unique_ptr_int__std_default_delete_int__>::zero_init(),
        ));
        std_unique_ptr_int__std_default_delete_int__::constructor_6(__p, RvalueRef::bind(p));
        __p
    };
    let __promise = Box::leak(Box::<Fire_promise_type>::new(<Fire_promise_type>::default()))
        as *mut Fire_promise_type;
    let __frame = ::libcc2rs::coroutine::Handle::create((__promise) as *mut ::libc::c_void);
    let __object = Fire_promise_type::get_return_object(LvalueRef::bind(&raw mut (*__promise)));
    ::libcc2rs::coroutine::start(&__frame, {
        async move {
            unsafe {
                let _owned_p = ::libcc2rs::coroutine::OnDrop::new({
                    move || unsafe {
                        {
                            let __p = p;
                            if !__p.is_null() {
                                Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
                                ::std::mem::drop(Box::from_raw(__p))
                            }
                        };
                    }
                });
                let _ = &name;
                let _owned___promise = ::libcc2rs::coroutine::OnDrop::new({
                    move || unsafe {
                        {
                            let __p = __promise;
                            if !__p.is_null() {
                                ::std::mem::drop(Box::from_raw(__p))
                            }
                        };
                    }
                });
                {
                    temporary!(__tmp_2: std_suspend_never = ZeroInitialization::zero_init());
                    {
                        let __awaiter_0: *mut std_suspend_never = temporary!(
                            __tmp_2 = Fire_promise_type::initial_suspend(LvalueRef::bind(
                                &raw mut (*__promise)
                            ),)
                        );
                        if !(std_suspend_never::await_ready(LvalueRef::bind(
                            &raw const (*__awaiter_0),
                        ))) {
                            let __await_suspend = {
                                move || unsafe {
                                    {
                                        temporary!(__tmp_3: std_coroutine_handle_Fire_promise_type_ = ZeroInitialization::zero_init());
                                        std_suspend_never::await_suspend ( LvalueRef::bind(&raw const ( * __awaiter_0 ) ) , std_coroutine_handle_Fire_promise_type_::to_std_coroutine_handle_void_ ( LvalueRef::bind(& ( * (temporary!(__tmp_3 = std_coroutine_handle_Fire_promise_type_::from_address ( __frame , ) ) ) ) ) , ) , )
                                    };
                                    ::libcc2rs::coroutine::Resumption::Suspend
                                }
                            };
                            ::libcc2rs::coroutine::suspend(&__frame, __await_suspend).await;
                        }
                        std_suspend_never::await_resume(LvalueRef::bind(&raw const (*__awaiter_0)))
                    }
                };
                let __result = ::libcc2rs::coroutine::catch::<()>(&["..."], async { unsafe { { let mut x : i32 = { temporary!(__tmp_4: Yield = ZeroInitialization::zero_init());{ let __awaiter_1: *mut Yield  = temporary!(__tmp_4 = Yield { really : true , } ) ;if !(Yield::await_ready ( LvalueRef::bind(&raw const ( * __awaiter_1 ) ) , ) ){ let __await_suspend = {  move || unsafe { ::libcc2rs::coroutine::Resumption::suspend_if({ temporary!(__tmp_5: std_coroutine_handle_Fire_promise_type_ = ZeroInitialization::zero_init());Yield::await_suspend ( LvalueRef::bind(&raw mut ( * __awaiter_1 ) ) , std_coroutine_handle_Fire_promise_type_::to_std_coroutine_handle_void_ ( LvalueRef::bind(& ( * (temporary!(__tmp_5 = std_coroutine_handle_Fire_promise_type_::from_address ( __frame , ) ) ) ) ) , ) , ) } ) } }; ::libcc2rs::coroutine::suspend(&__frame, __await_suspend).await; } Yield::await_resume ( LvalueRef::bind(&raw mut ( * __awaiter_1 ) ) , ) } } ;
;
;
libc:: printf ( c"%s %d\n" .as_ptr() as *const libc::c_char ,   name   ,   x   , ) ;
{ temporary!(__tmp_6: Yield = ZeroInitialization::zero_init());x = { let __awaiter_2: *mut Yield  = temporary!(__tmp_6 = Yield { really : false , } ) ;if !(Yield::await_ready ( LvalueRef::bind(&raw const ( * __awaiter_2 ) ) , ) ){ let __await_suspend = {  move || unsafe { ::libcc2rs::coroutine::Resumption::suspend_if({ temporary!(__tmp_7: std_coroutine_handle_Fire_promise_type_ = ZeroInitialization::zero_init());Yield::await_suspend ( LvalueRef::bind(&raw mut ( * __awaiter_2 ) ) , std_coroutine_handle_Fire_promise_type_::to_std_coroutine_handle_void_ ( LvalueRef::bind(& ( * (temporary!(__tmp_7 = std_coroutine_handle_Fire_promise_type_::from_address ( __frame , ) ) ) ) ) , ) , ) } ) } }; ::libcc2rs::coroutine::suspend(&__frame, __await_suspend).await; } Yield::await_resume ( LvalueRef::bind(&raw mut ( * __awaiter_2 ) ) , ) } } ;
libc:: printf ( c"%s %d\n" .as_ptr() as *const libc::c_char ,   name   ,   x   , ) ;
{ temporary!(__tmp_8: Ref = ZeroInitialization::zero_init());( * ({ let __awaiter_3: *mut Ref  = temporary!(__tmp_8 = Ref { r : & mut ( * ((std_unique_ptr_int__std_default_delete_int__ :: operator_deref ( LvalueRef::bind(&raw const ( * p ) ) , ) ).as_ptr() as *mut i32 ) ) , } ) ;if !(Ref::await_ready ( LvalueRef::bind(&raw const ( * __awaiter_3 ) ) , ) ){ let __await_suspend = {  move || unsafe { { temporary!(__tmp_9: std_coroutine_handle_Fire_promise_type_ = ZeroInitialization::zero_init());Ref::await_suspend ( LvalueRef::bind(&raw mut ( * __awaiter_3 ) ) , std_coroutine_handle_Fire_promise_type_::to_std_coroutine_handle_void_ ( LvalueRef::bind(& ( * (temporary!(__tmp_9 = std_coroutine_handle_Fire_promise_type_::from_address ( __frame , ) ) ) ) ) , ) , ) } ; ::libcc2rs::coroutine::Resumption::Suspend } }; ::libcc2rs::coroutine::suspend(&__frame, __await_suspend).await; } ((Ref::await_resume ( LvalueRef::bind(&raw mut ( * __awaiter_3 ) ) , ) ).as_ptr() as *mut i32 )  }) ) = 42 } ;
{ temporary!(__tmp_10: Ref = ZeroInitialization::zero_init());( * ({ let __awaiter_4: *mut Ref  = temporary!(__tmp_10 = Ref { r : & mut ( * ((std_unique_ptr_int__std_default_delete_int__ :: operator_deref ( LvalueRef::bind(&raw const ( * p ) ) , ) ).as_ptr() as *mut i32 ) ) , } ) ;if !(Ref::await_ready ( LvalueRef::bind(&raw const ( * __awaiter_4 ) ) , ) ){ let __await_suspend = {  move || unsafe { { temporary!(__tmp_11: std_coroutine_handle_Fire_promise_type_ = ZeroInitialization::zero_init());Ref::await_suspend ( LvalueRef::bind(&raw mut ( * __awaiter_4 ) ) , std_coroutine_handle_Fire_promise_type_::to_std_coroutine_handle_void_ ( LvalueRef::bind(& ( * (temporary!(__tmp_11 = std_coroutine_handle_Fire_promise_type_::from_address ( __frame , ) ) ) ) ) , ) , ) } ; ::libcc2rs::coroutine::Resumption::Suspend } }; ::libcc2rs::coroutine::suspend(&__frame, __await_suspend).await; } ((Ref::await_resume ( LvalueRef::bind(&raw mut ( * __awaiter_4 ) ) , ) ).as_ptr() as *mut i32 )  }) ) .prefix_inc() } ;
libc:: printf ( c"%s %d\n" .as_ptr() as *const libc::c_char ,   name   ,     * ((std_unique_ptr_int__std_default_delete_int__ :: operator_deref ( LvalueRef::bind(&raw const ( * p ) ) , ) ).as_ptr() as *mut i32 )     , ) ;
let r : *mut i32 = { temporary!(__tmp_12: Ref = ZeroInitialization::zero_init());& mut ( * ({ let __awaiter_5: *mut Ref  = temporary!(__tmp_12 = Ref { r : & mut ( * ((std_unique_ptr_int__std_default_delete_int__ :: operator_deref ( LvalueRef::bind(&raw const ( * p ) ) , ) ).as_ptr() as *mut i32 ) ) , } ) ;if !(Ref::await_ready ( LvalueRef::bind(&raw const ( * __awaiter_5 ) ) , ) ){ let __await_suspend = {  move || unsafe { { temporary!(__tmp_13: std_coroutine_handle_Fire_promise_type_ = ZeroInitialization::zero_init());Ref::await_suspend ( LvalueRef::bind(&raw mut ( * __awaiter_5 ) ) , std_coroutine_handle_Fire_promise_type_::to_std_coroutine_handle_void_ ( LvalueRef::bind(& ( * (temporary!(__tmp_13 = std_coroutine_handle_Fire_promise_type_::from_address ( __frame , ) ) ) ) ) , ) , ) } ; ::libcc2rs::coroutine::Resumption::Suspend } }; ::libcc2rs::coroutine::suspend(&__frame, __await_suspend).await; } ((Ref::await_resume ( LvalueRef::bind(&raw mut ( * __awaiter_5 ) ) , ) ).as_ptr() as *mut i32 )  }) ) } ;
;
;
( * r ) .postfix_inc() ;
object!(s,  Vec<libc::c_char>  , |s| { temporary!(__tmp_14: Str = ZeroInitialization::zero_init());{ let __awaiter_6: *mut Str  = temporary!(__tmp_14 = Str { s : std::slice::from_raw_parts( c"abc" .as_ptr()  , (0..).take_while(|&i| *(c"abc" .as_ptr() ).add(i) != 0).count() + 1).to_vec() , } ) ;if !(Str::await_ready ( LvalueRef::bind(&raw const ( * __awaiter_6 ) ) , ) ){ let __await_suspend = {  move || unsafe { { temporary!(__tmp_15: std_coroutine_handle_Fire_promise_type_ = ZeroInitialization::zero_init());Str::await_suspend ( LvalueRef::bind(&raw mut ( * __awaiter_6 ) ) , std_coroutine_handle_Fire_promise_type_::to_std_coroutine_handle_void_ ( LvalueRef::bind(& ( * (temporary!(__tmp_15 = std_coroutine_handle_Fire_promise_type_::from_address ( __frame , ) ) ) ) ) , ) , ) } ; ::libcc2rs::coroutine::Resumption::Suspend } }; ::libcc2rs::coroutine::suspend(&__frame, __await_suspend).await; } Str::await_resume ( LvalueRef::bind(&raw mut ( * __awaiter_6 ) ) , s , ) }  }); ;
;
{ temporary!(__tmp_18: Str = ZeroInitialization::zero_init());temporary!(__tmp_17: Vec<libc::c_char> = ZeroInitialization::zero_init());libc:: printf ( c"%s %s %d %zu\n" .as_ptr() as *const libc::c_char ,   name   ,   (s ).as_ptr()   ,     * ((std_unique_ptr_int__std_default_delete_int__ :: operator_deref ( LvalueRef::bind(&raw const ( * p ) ) , ) ).as_ptr() as *mut i32 )     ,   match ( temporary!(__tmp_17, { let __awaiter_7: *mut Str  = temporary!(__tmp_18 = Str { s : std::slice::from_raw_parts( c"xy" .as_ptr()  , (0..).take_while(|&i| *(c"xy" .as_ptr() ).add(i) != 0).count() + 1).to_vec() , } ) ;if !(Str::await_ready ( LvalueRef::bind(&raw const ( * __awaiter_7 ) ) , ) ){ let __await_suspend = {  move || unsafe { { temporary!(__tmp_19: std_coroutine_handle_Fire_promise_type_ = ZeroInitialization::zero_init());Str::await_suspend ( LvalueRef::bind(&raw mut ( * __awaiter_7 ) ) , std_coroutine_handle_Fire_promise_type_::to_std_coroutine_handle_void_ ( LvalueRef::bind(& ( * (temporary!(__tmp_19 = std_coroutine_handle_Fire_promise_type_::from_address ( __frame , ) ) ) ) ) , ) , ) } ; ::libcc2rs::coroutine::Resumption::Suspend } }; ::libcc2rs::coroutine::suspend(&__frame, __await_suspend).await; } Str::await_resume ( LvalueRef::bind(&raw mut ( * __awaiter_7 ) ) , &raw mut __tmp_17 , ) } ) as *const Vec<libc::c_char>  ,) { (__tmp_16,) => {  (  * __tmp_16   ).len() - 1  } }   , ) } ;
object!(b,  Big  , |b| { temporary!(__tmp_20: MakeBig = ZeroInitialization::zero_init());{ let __awaiter_8: *mut MakeBig  = temporary!(__tmp_20 = <MakeBig >::default() ) ;if !(MakeBig::await_ready ( LvalueRef::bind(&raw const ( * __awaiter_8 ) ) , ) ){ let __await_suspend = {  move || unsafe { { temporary!(__tmp_21: std_coroutine_handle_Fire_promise_type_ = ZeroInitialization::zero_init());MakeBig::await_suspend ( LvalueRef::bind(&raw mut ( * __awaiter_8 ) ) , std_coroutine_handle_Fire_promise_type_::to_std_coroutine_handle_void_ ( LvalueRef::bind(& ( * (temporary!(__tmp_21 = std_coroutine_handle_Fire_promise_type_::from_address ( __frame , ) ) ) ) ) , ) , ) } ; ::libcc2rs::coroutine::Resumption::Suspend } }; ::libcc2rs::coroutine::suspend(&__frame, __await_suspend).await; } MakeBig::await_resume ( LvalueRef::bind(&raw mut ( * __awaiter_8 ) ) , b , ) }  }); ;
;
{ temporary!(__tmp_23: MakeBig = ZeroInitialization::zero_init());temporary!(__tmp_22: Big = ZeroInitialization::zero_init());libc:: printf ( c"%d\n" .as_ptr() as *const libc::c_char ,     ( b . v ) + ( (*temporary!(__tmp_22, { let __awaiter_9: *mut MakeBig  = temporary!(__tmp_23 = <MakeBig >::default() ) ;if !(MakeBig::await_ready ( LvalueRef::bind(&raw const ( * __awaiter_9 ) ) , ) ){ let __await_suspend = {  move || unsafe { { temporary!(__tmp_24: std_coroutine_handle_Fire_promise_type_ = ZeroInitialization::zero_init());MakeBig::await_suspend ( LvalueRef::bind(&raw mut ( * __awaiter_9 ) ) , std_coroutine_handle_Fire_promise_type_::to_std_coroutine_handle_void_ ( LvalueRef::bind(& ( * (temporary!(__tmp_24 = std_coroutine_handle_Fire_promise_type_::from_address ( __frame , ) ) ) ) ) , ) , ) } ; ::libcc2rs::coroutine::Resumption::Suspend } }; ::libcc2rs::coroutine::suspend(&__frame, __await_suspend).await; } MakeBig::await_resume ( LvalueRef::bind(&raw mut ( * __awaiter_9 ) ) , &raw mut __tmp_22 , ) } ) ) . v )     , ) } ;
} Fire_promise_type::return_void ( LvalueRef::bind(&raw mut ( * __promise ) ) , ) ;
return ::libcc2rs::Flow::Return ( () ) ;
;
; ::libcc2rs::Flow::Next } }).await;
                if let Err(__caught) = __result {
                    ::libcc2rs::coroutine::unhandled(&__frame, __caught, || unsafe {
                        Fire_promise_type::unhandled_exception(LvalueRef::bind(
                            &raw mut (*__promise),
                        ));
                    })
                    .await;
                }
                {
                    temporary!(__tmp_25: std_suspend_never = ZeroInitialization::zero_init());
                    {
                        let __awaiter_10: *mut std_suspend_never = temporary!(
                            __tmp_25 = Fire_promise_type::final_suspend(LvalueRef::bind(
                                &raw mut (*__promise)
                            ),)
                        );
                        if !(std_suspend_never::await_ready(LvalueRef::bind(
                            &raw const (*__awaiter_10),
                        ))) {
                            let __await_suspend = {
                                move || unsafe {
                                    {
                                        temporary!(__tmp_26: std_coroutine_handle_Fire_promise_type_ = ZeroInitialization::zero_init());
                                        std_suspend_never::await_suspend ( LvalueRef::bind(&raw const ( * __awaiter_10 ) ) , std_coroutine_handle_Fire_promise_type_::to_std_coroutine_handle_void_ ( LvalueRef::bind(& ( * (temporary!(__tmp_26 = std_coroutine_handle_Fire_promise_type_::from_address ( __frame , ) ) ) ) ) , ) , )
                                    };
                                    ::libcc2rs::coroutine::Resumption::Suspend
                                }
                            };
                            ::libcc2rs::coroutine::suspend_last(&__frame, __await_suspend).await;
                        }
                        std_suspend_never::await_resume(LvalueRef::bind(&raw const (*__awaiter_10)))
                    }
                };
            }
        }
    });
    __object
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct Obj {
    pub base: i32,
}
impl Obj {
    pub unsafe fn member(this: LvalueRef<Self>, mut n: i32) -> Fire {
        let this = this.as_ptr() as *mut Obj;
        let __promise = Box::leak(Box::<Fire_promise_type>::new(<Fire_promise_type>::default()))
            as *mut Fire_promise_type;
        let __frame = ::libcc2rs::coroutine::Handle::create((__promise) as *mut ::libc::c_void);
        let __object = Fire_promise_type::get_return_object(LvalueRef::bind(&raw mut (*__promise)));
        ::libcc2rs::coroutine::start(&__frame, {
            async move {
                unsafe {
                    let _ = &n;
                    let _owned___promise = ::libcc2rs::coroutine::OnDrop::new({
                        move || unsafe {
                            {
                                let __p = __promise;
                                if !__p.is_null() {
                                    ::std::mem::drop(Box::from_raw(__p))
                                }
                            };
                        }
                    });
                    {
                        temporary!(__tmp_27: std_suspend_never = ZeroInitialization::zero_init());
                        {
                            let __awaiter_11: *mut std_suspend_never = temporary!(
                                __tmp_27 = Fire_promise_type::initial_suspend(LvalueRef::bind(
                                    &raw mut (*__promise)
                                ),)
                            );
                            if !(std_suspend_never::await_ready(LvalueRef::bind(
                                &raw const (*__awaiter_11),
                            ))) {
                                let __await_suspend = {
                                    move || unsafe {
                                        {
                                            temporary!(__tmp_28: std_coroutine_handle_Fire_promise_type_ = ZeroInitialization::zero_init());
                                            std_suspend_never::await_suspend ( LvalueRef::bind(&raw const ( * __awaiter_11 ) ) , std_coroutine_handle_Fire_promise_type_::to_std_coroutine_handle_void_ ( LvalueRef::bind(& ( * (temporary!(__tmp_28 = std_coroutine_handle_Fire_promise_type_::from_address ( __frame , ) ) ) ) ) , ) , )
                                        };
                                        ::libcc2rs::coroutine::Resumption::Suspend
                                    }
                                };
                                ::libcc2rs::coroutine::suspend(&__frame, __await_suspend).await;
                            }
                            std_suspend_never::await_resume(LvalueRef::bind(
                                &raw const (*__awaiter_11),
                            ))
                        }
                    };
                    let __result = ::libcc2rs::coroutine::catch::<()>(&["..."], async { unsafe { { { let mut i : i32 = 0 ;
;
;
'loop_: while   ( i ) < ( n )   { 'for_body: { { temporary!(__tmp_29: Yield = ZeroInitialization::zero_init());{ let __awaiter_12: *mut Yield  = temporary!(__tmp_29 = Yield { really : true , } ) ;if !(Yield::await_ready ( LvalueRef::bind(&raw const ( * __awaiter_12 ) ) , ) ){ let __await_suspend = {  move || unsafe { ::libcc2rs::coroutine::Resumption::suspend_if({ temporary!(__tmp_30: std_coroutine_handle_Fire_promise_type_ = ZeroInitialization::zero_init());Yield::await_suspend ( LvalueRef::bind(&raw mut ( * __awaiter_12 ) ) , std_coroutine_handle_Fire_promise_type_::to_std_coroutine_handle_void_ ( LvalueRef::bind(& ( * (temporary!(__tmp_30 = std_coroutine_handle_Fire_promise_type_::from_address ( __frame , ) ) ) ) ) , ) , ) } ) } }; ::libcc2rs::coroutine::suspend(&__frame, __await_suspend).await; } Yield::await_resume ( LvalueRef::bind(&raw mut ( * __awaiter_12 ) ) , ) } } ;
( * this ) . base += i ;
} i .postfix_inc() ;
} } libc:: printf ( c"base %d\n" .as_ptr() as *const libc::c_char ,   ( * this ) . base   , ) ;
} Fire_promise_type::return_void ( LvalueRef::bind(&raw mut ( * __promise ) ) , ) ;
return ::libcc2rs::Flow::Return ( () ) ;
;
; ::libcc2rs::Flow::Next } }).await;
                    if let Err(__caught) = __result {
                        ::libcc2rs::coroutine::unhandled(&__frame, __caught, || unsafe {
                            Fire_promise_type::unhandled_exception(LvalueRef::bind(
                                &raw mut (*__promise),
                            ));
                        })
                        .await;
                    }
                    {
                        temporary!(__tmp_31: std_suspend_never = ZeroInitialization::zero_init());
                        {
                            let __awaiter_13: *mut std_suspend_never = temporary!(
                                __tmp_31 = Fire_promise_type::final_suspend(LvalueRef::bind(
                                    &raw mut (*__promise)
                                ),)
                            );
                            if !(std_suspend_never::await_ready(LvalueRef::bind(
                                &raw const (*__awaiter_13),
                            ))) {
                                let __await_suspend = {
                                    move || unsafe {
                                        {
                                            temporary!(__tmp_32: std_coroutine_handle_Fire_promise_type_ = ZeroInitialization::zero_init());
                                            std_suspend_never::await_suspend ( LvalueRef::bind(&raw const ( * __awaiter_13 ) ) , std_coroutine_handle_Fire_promise_type_::to_std_coroutine_handle_void_ ( LvalueRef::bind(& ( * (temporary!(__tmp_32 = std_coroutine_handle_Fire_promise_type_::from_address ( __frame , ) ) ) ) ) , ) , )
                                        };
                                        ::libcc2rs::coroutine::Resumption::Suspend
                                    }
                                };
                                ::libcc2rs::coroutine::suspend_last(&__frame, __await_suspend)
                                    .await;
                            }
                            std_suspend_never::await_resume(LvalueRef::bind(
                                &raw const (*__awaiter_13),
                            ))
                        }
                    };
                }
            }
        });
        __object
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
}
impl Default for Obj {
    fn default() -> Self {
        unsafe { Obj { base: 100 } }
    }
}
pub unsafe fn drain_21() {
    'loop_: while !((*std::cell::LazyCell::force_mut(&mut *&raw mut queue_18)).empty()) {
        object!(q, CxxVector<std_coroutine_handle_void_>, |q| {
            Constructor::construct(
                q,
                ((&mut (*std::cell::LazyCell::force_mut(&mut *&raw mut queue_18))).bind_rvalue(),),
            )
        });
        CxxVector::clear(
            (&mut (*std::cell::LazyCell::force_mut(&mut *&raw mut queue_18))).bind_lvalue(),
        );
        {
            let mut __begin2: RandomAccessIterator<std_coroutine_handle_void_> = (q).begin();
            let mut __end2: RandomAccessIterator<std_coroutine_handle_void_> = (q).end();
            'loop_: for _ in Iterator::new(
                (&mut __begin2).bind_lvalue(),
                (&mut __end2).bind_lvalue_const(),
            ) {
                let mut h: std_coroutine_handle_void_ =
                    *((Indirection::indirection((&mut __begin2).bind_lvalue_const())).as_ptr()
                        as *mut std_coroutine_handle_void_);
                std_coroutine_handle_void_::resume(LvalueRef::bind(&raw const h));
            }
        }
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct Counter_promise_type {
    pub seen: i32,
    pub arg: i32,
}
impl Counter_promise_type {
    pub unsafe fn constructor_1(this: *mut Self, mut a: i32, s: LvalueRef<Vec<libc::c_char>>) {
        let s = s.as_ptr() as *mut Vec<libc::c_char>;
        (&raw mut (*this).seen).write(0);
        (&raw mut (*this).arg).write(a);
        {
            let __s =
                ::std::slice::from_raw_parts(c"ctor".as_ptr(), libc::strlen(c"ctor".as_ptr()))
                    .to_vec();
            (*s).append_chars(&__s);
        };
    }
    pub unsafe fn get_return_object(
        this: LvalueRef<Self>,
    ) -> std_coroutine_handle_Counter_promise_type_ {
        let this = this.as_ptr() as *mut Counter_promise_type;
        return std_coroutine_handle_Counter_promise_type_::from_promise(LvalueRef::bind(
            &mut (*this),
        ));
    }
    pub unsafe fn initial_suspend(this: LvalueRef<Self>) -> std_suspend_never {
        let this = this.as_ptr() as *mut Counter_promise_type;
        return <std_suspend_never>::default();
    }
    pub unsafe fn final_suspend(this: LvalueRef<Self>) -> std_suspend_always {
        let this = this.as_ptr() as *mut Counter_promise_type;
        return <std_suspend_always>::default();
    }
    pub unsafe fn return_value(this: LvalueRef<Self>, mut v: i32) {
        let this = this.as_ptr() as *mut Counter_promise_type;
        (*this).seen = v;
    }
    pub unsafe fn unhandled_exception(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut Counter_promise_type;
    }
    pub unsafe fn await_transform(this: LvalueRef<Self>, mut v: i32) -> std_suspend_always {
        let this = this.as_ptr() as *mut Counter_promise_type;
        (*this).seen += (v) * ((*this).arg);
        return <std_suspend_always>::default();
    }
    pub unsafe fn yield_value(this: LvalueRef<Self>, mut v: i32) -> std_suspend_always {
        let this = this.as_ptr() as *mut Counter_promise_type;
        (*this).seen = -v;
        return <std_suspend_always>::default();
    }
    pub unsafe fn await_transform_8_struct_Yield(
        this: LvalueRef<Self>,
        t: RvalueRef<Yield>,
    ) -> RvalueRef<Yield> {
        let this = this.as_ptr() as *mut Counter_promise_type;
        let t = t.as_ptr() as *mut Yield;
        return RvalueRef::bind(t);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct Counter {
    pub h: std_coroutine_handle_Counter_promise_type_,
}
impl Counter {
    pub unsafe fn constructor_1(
        this: *mut Self,
        mut h: std_coroutine_handle_Counter_promise_type_,
    ) {
        (&raw mut (*this).h).write(h);
    }
}
pub unsafe fn count_22(mut _a0: i32, s: LvalueRef<Vec<libc::c_char>>) -> Counter {
    let s = s.as_ptr() as *mut Vec<libc::c_char>;
    let __promise = {
        let __p: *mut Counter_promise_type =
            Box::leak(Box::new(<Counter_promise_type>::zero_init()));
        Counter_promise_type::constructor_1(__p, _a0, LvalueRef::bind(s));
        __p
    };
    let __frame = ::libcc2rs::coroutine::Handle::create((__promise) as *mut ::libc::c_void);
    let mut __coro_gro: std_coroutine_handle_Counter_promise_type_ =
        Counter_promise_type::get_return_object(LvalueRef::bind(&raw mut (*__promise)));
    ::libcc2rs::coroutine::start(&__frame, {
        async move {
            unsafe {
                let _ = &_a0;
                let _ = &s;
                let _owned___promise = ::libcc2rs::coroutine::OnDrop::new({
                    move || unsafe {
                        {
                            let __p = __promise;
                            if !__p.is_null() {
                                ::std::mem::drop(Box::from_raw(__p))
                            }
                        };
                    }
                });
                {
                    temporary!(__tmp_33: std_suspend_never = ZeroInitialization::zero_init());
                    {
                        let __awaiter_14: *mut std_suspend_never = temporary!(
                            __tmp_33 = Counter_promise_type::initial_suspend(LvalueRef::bind(
                                &raw mut (*__promise)
                            ),)
                        );
                        if !(std_suspend_never::await_ready(LvalueRef::bind(
                            &raw const (*__awaiter_14),
                        ))) {
                            let __await_suspend = {
                                move || unsafe {
                                    {
                                        temporary!(__tmp_34: std_coroutine_handle_Counter_promise_type_ = ZeroInitialization::zero_init());
                                        std_suspend_never::await_suspend ( LvalueRef::bind(&raw const ( * __awaiter_14 ) ) , std_coroutine_handle_Counter_promise_type_::to_std_coroutine_handle_void_ ( LvalueRef::bind(& ( * (temporary!(__tmp_34 = std_coroutine_handle_Counter_promise_type_::from_address ( __frame , ) ) ) ) ) , ) , )
                                    };
                                    ::libcc2rs::coroutine::Resumption::Suspend
                                }
                            };
                            ::libcc2rs::coroutine::suspend(&__frame, __await_suspend).await;
                        }
                        std_suspend_never::await_resume(LvalueRef::bind(&raw const (*__awaiter_14)))
                    }
                };
                let __result = ::libcc2rs::coroutine::catch::<()>(&["..."], async { unsafe { { { temporary!(__tmp_35: std_suspend_always = ZeroInitialization::zero_init());{ let __awaiter_15: *mut std_suspend_always  = temporary!(__tmp_35 = Counter_promise_type::await_transform ( LvalueRef::bind(&raw mut ( * __promise ) ) , 5 , ) ) ;if !(std_suspend_always::await_ready ( LvalueRef::bind(&raw const ( * __awaiter_15 ) ) , ) ){ let __await_suspend = {  move || unsafe { { temporary!(__tmp_36: std_coroutine_handle_Counter_promise_type_ = ZeroInitialization::zero_init());std_suspend_always::await_suspend ( LvalueRef::bind(&raw const ( * __awaiter_15 ) ) , std_coroutine_handle_Counter_promise_type_::to_std_coroutine_handle_void_ ( LvalueRef::bind(& ( * (temporary!(__tmp_36 = std_coroutine_handle_Counter_promise_type_::from_address ( __frame , ) ) ) ) ) , ) , ) } ; ::libcc2rs::coroutine::Resumption::Suspend } }; ::libcc2rs::coroutine::suspend(&__frame, __await_suspend).await; } std_suspend_always::await_resume ( LvalueRef::bind(&raw const ( * __awaiter_15 ) ) , ) } } ;
{ temporary!(__tmp_37: std_suspend_always = ZeroInitialization::zero_init());{ let __awaiter_16: *mut std_suspend_always  = temporary!(__tmp_37 = Counter_promise_type::yield_value ( LvalueRef::bind(&raw mut ( * __promise ) ) , 3 , ) ) ;if !(std_suspend_always::await_ready ( LvalueRef::bind(&raw const ( * __awaiter_16 ) ) , ) ){ let __await_suspend = {  move || unsafe { { temporary!(__tmp_38: std_coroutine_handle_Counter_promise_type_ = ZeroInitialization::zero_init());std_suspend_always::await_suspend ( LvalueRef::bind(&raw const ( * __awaiter_16 ) ) , std_coroutine_handle_Counter_promise_type_::to_std_coroutine_handle_void_ ( LvalueRef::bind(& ( * (temporary!(__tmp_38 = std_coroutine_handle_Counter_promise_type_::from_address ( __frame , ) ) ) ) ) , ) , ) } ; ::libcc2rs::coroutine::Resumption::Suspend } }; ::libcc2rs::coroutine::suspend(&__frame, __await_suspend).await; } std_suspend_always::await_resume ( LvalueRef::bind(&raw const ( * __awaiter_16 ) ) , ) } } ;
switch! ( match { temporary!(__tmp_39: Yield = ZeroInitialization::zero_init());{ let __awaiter_17: *mut Yield  =  (  { temporary!(__tmp_39 = Yield { really : false , } ); Counter_promise_type::await_transform_8_struct_Yield ( LvalueRef::bind(&raw mut ( * __promise ) ) , RvalueRef ::bind ( & mut __tmp_39 ) , ) }   ).as_ptr() as *mut Yield   ;if !(Yield::await_ready ( LvalueRef::bind(&raw const ( * __awaiter_17 ) ) , ) ){ let __await_suspend = {  move || unsafe { ::libcc2rs::coroutine::Resumption::suspend_if({ temporary!(__tmp_40: std_coroutine_handle_Counter_promise_type_ = ZeroInitialization::zero_init());Yield::await_suspend ( LvalueRef::bind(&raw mut ( * __awaiter_17 ) ) , std_coroutine_handle_Counter_promise_type_::to_std_coroutine_handle_void_ ( LvalueRef::bind(& ( * (temporary!(__tmp_40 = std_coroutine_handle_Counter_promise_type_::from_address ( __frame , ) ) ) ) ) , ) , ) } ) } }; ::libcc2rs::coroutine::suspend(&__frame, __await_suspend).await; } Yield::await_resume ( LvalueRef::bind(&raw mut ( * __awaiter_17 ) ) , ) } } { __v if __v == 1  => { Counter_promise_type::return_value ( LvalueRef::bind(&raw mut ( * __promise ) ) , 1 , ) ;
return ::libcc2rs::Flow::Return ( () ) ;
;
}, __v if __v == 2  => { {let __s = ::std::slice::from_raw_parts( c"two" .as_ptr()  , libc::strlen( c"two" .as_ptr()  )).to_vec(); (  * s   ).append_chars(&__s);} ;
break ;
},  _ => {} } ) ;
Counter_promise_type::return_value ( LvalueRef::bind(&raw mut ( * __promise ) ) ,   (  (  * s   ).len() - 1  ) as i32   , ) ;
return ::libcc2rs::Flow::Return ( () ) ;
;
} ; ::libcc2rs::Flow::Next } }).await;
                if let Err(__caught) = __result {
                    ::libcc2rs::coroutine::unhandled(&__frame, __caught, || unsafe {
                        Counter_promise_type::unhandled_exception(LvalueRef::bind(
                            &raw mut (*__promise),
                        ));
                    })
                    .await;
                }
                {
                    temporary!(__tmp_41: std_suspend_always = ZeroInitialization::zero_init());
                    {
                        let __awaiter_18: *mut std_suspend_always = temporary!(
                            __tmp_41 = Counter_promise_type::final_suspend(LvalueRef::bind(
                                &raw mut (*__promise)
                            ),)
                        );
                        if !(std_suspend_always::await_ready(LvalueRef::bind(
                            &raw const (*__awaiter_18),
                        ))) {
                            let __await_suspend = {
                                move || unsafe {
                                    {
                                        temporary!(__tmp_42: std_coroutine_handle_Counter_promise_type_ = ZeroInitialization::zero_init());
                                        std_suspend_always::await_suspend ( LvalueRef::bind(&raw const ( * __awaiter_18 ) ) , std_coroutine_handle_Counter_promise_type_::to_std_coroutine_handle_void_ ( LvalueRef::bind(& ( * (temporary!(__tmp_42 = std_coroutine_handle_Counter_promise_type_::from_address ( __frame , ) ) ) ) ) , ) , )
                                    };
                                    ::libcc2rs::coroutine::Resumption::Suspend
                                }
                            };
                            ::libcc2rs::coroutine::suspend_last(&__frame, __await_suspend).await;
                        }
                        std_suspend_always::await_resume(LvalueRef::bind(
                            &raw const (*__awaiter_18),
                        ))
                    }
                };
            }
        }
    });
    return {
        let mut __v: Counter = ZeroInitialization::zero_init();
        Counter::constructor_1(&raw mut __v, __coro_gro);
        __v
    };
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    {
        temporary!(__tmp_44: i32 = ZeroInitialization::zero_init());
        temporary!(__tmp_43: std_unique_ptr_int__std_default_delete_int__ = ZeroInitialization::zero_init());
        {
            temporary!(__tmp_43, {
                temporary!(__tmp_44 = 1);
                make_unique_17(&raw mut __tmp_43, RvalueRef::bind(&mut __tmp_44))
            });
            run_20(c"a".as_ptr(), ParameterObject::bind(&mut __tmp_43))
        }
    };
    {
        temporary!(__tmp_46: i32 = ZeroInitialization::zero_init());
        temporary!(__tmp_45: std_unique_ptr_int__std_default_delete_int__ = ZeroInitialization::zero_init());
        {
            temporary!(__tmp_45, {
                temporary!(__tmp_46 = 2);
                make_unique_17(&raw mut __tmp_45, RvalueRef::bind(&mut __tmp_46))
            });
            run_20(c"b".as_ptr(), ParameterObject::bind(&mut __tmp_45))
        }
    };
    let mut o: Obj = <Obj>::default();
    Obj::member(LvalueRef::bind(&raw mut o), 4);
    drain_21();
    let mut s: Vec<libc::c_char> = vec![0];
    let _dtor_s = DestroyGuard::new(&raw mut s);
    let mut c: Counter = count_22(10, LvalueRef::bind(&mut s));
    libc::printf(
        c"%s %d\n".as_ptr() as *const libc::c_char,
        (s).as_ptr(),
        (*((std_coroutine_handle_Counter_promise_type_::promise(LvalueRef::bind(&raw const c.h)))
            .as_ptr() as *mut Counter_promise_type))
            .seen,
    );
    std_coroutine_handle_Counter_promise_type_::operator_call(LvalueRef::bind(&raw const c.h));
    libc::printf(
        c"%d %d\n".as_ptr() as *const libc::c_char,
        (*((std_coroutine_handle_Counter_promise_type_::promise(LvalueRef::bind(&raw const c.h)))
            .as_ptr() as *mut Counter_promise_type))
            .seen,
        std_coroutine_handle_Counter_promise_type_::done(LvalueRef::bind(&raw const c.h)) as i32,
    );
    std_coroutine_handle_Counter_promise_type_::resume(LvalueRef::bind(&raw const c.h));
    libc::printf(
        c"%d %d\n".as_ptr() as *const libc::c_char,
        (*((std_coroutine_handle_Counter_promise_type_::promise(LvalueRef::bind(&raw const c.h)))
            .as_ptr() as *mut Counter_promise_type))
            .seen,
        std_coroutine_handle_Counter_promise_type_::done(LvalueRef::bind(&raw const c.h)) as i32,
    );
    let mut any: std_coroutine_handle_void_ =
        std_coroutine_handle_Counter_promise_type_::to_std_coroutine_handle_void_(LvalueRef::bind(
            &raw const c.h,
        ));
    libc::printf(
        c"%d %d %d\n".as_ptr() as *const libc::c_char,
        ({
            let _a: std_coroutine_handle_void_ = any;
            operator_eq_0(
                _a,
                std_coroutine_handle_Counter_promise_type_::to_std_coroutine_handle_void_(
                    LvalueRef::bind(&raw const c.h),
                ),
            )
        }) as i32,
        ({
            let _a: std_coroutine_handle_void_ = any;
            operator_eq_0(_a, {
                let mut __v: std_coroutine_handle_void_ = ZeroInitialization::zero_init();
                std_coroutine_handle_void_::constructor_2(&raw mut __v, std::ptr::null_mut());
                __v
            })
        }) as i32,
        std_coroutine_handle_void_::to_bool(LvalueRef::bind(&raw const any)) as i32,
    );
    let mut back: std_coroutine_handle_Counter_promise_type_ =
        std_coroutine_handle_Counter_promise_type_::from_address(
            std_coroutine_handle_void_::address(LvalueRef::bind(&raw const any)),
        );
    libc::printf(
        c"%d\n".as_ptr() as *const libc::c_char,
        (*((std_coroutine_handle_Counter_promise_type_::promise(LvalueRef::bind(&raw const back)))
            .as_ptr() as *mut Counter_promise_type))
            .arg,
    );
    object!(set,  std_unordered_set_std_coroutine_handle_void___std_hash_std_coroutine_handle_void____std_equal_to_std_coroutine_handle_void____std_allocator_std_coroutine_handle_void___  , |set| { temporary!(__tmp_48: [ std_coroutine_handle_void_ ; 2] = ZeroInitialization::zero_init());temporary!(__tmp_47: CxxInitializerList<std_coroutine_handle_void_> = ZeroInitialization::zero_init());temporary!(__tmp_49: std_hash_std_coroutine_handle_void__ = ZeroInitialization::zero_init());temporary!(__tmp_50: std_equal_to_std_coroutine_handle_void__ = ZeroInitialization::zero_init());temporary!(__tmp_51: CxxAllocator<std_coroutine_handle_void_> = ZeroInitialization::zero_init());std_unordered_set_std_coroutine_handle_void___std_hash_std_coroutine_handle_void____std_equal_to_std_coroutine_handle_void____std_allocator_std_coroutine_handle_void___::constructor_13(set, ParameterObject::bind(temporary!(__tmp_47 = CxxInitializerList::new(  temporary!(__tmp_48 = [ any , std_coroutine_handle_Counter_promise_type_::to_std_coroutine_handle_void_ ( LvalueRef::bind(&raw const back ) , ) , ] )  as *const std_coroutine_handle_void_   , 2) )) , 0_usize , LvalueRef::bind(temporary!(__tmp_49 = <std_hash_std_coroutine_handle_void__ >::default() ) ), LvalueRef::bind(temporary!(__tmp_50 = <std_equal_to_std_coroutine_handle_void__ >::default() ) ), LvalueRef::bind(temporary!(__tmp_51 = CxxAllocator::zero_init() ) ))  });
    libc:: printf ( c"%zu\n" .as_ptr() as *const libc::c_char ,   std___cpp2rust_hash_table_std_coroutine_handle_void___std_coroutine_handle_void___std___cpp2rust_key_of_set_std_coroutine_handle_void____std_hash_std_coroutine_handle_void____std_equal_to_std_coroutine_handle_void____std_allocator_std_coroutine_handle_void____true_::size ( LvalueRef::bind(&raw const set . __base ) , )   , ) ;
    std_coroutine_handle_void_::destroy(LvalueRef::bind(&raw const any));
    let mut captured: i32 = 7;
    let mut l: FnPtr<fn(i32) -> Fire> = lambda!(
        {
            let captured: *mut i32 = &mut captured;
            let k: i32 = 3;
        },
        |mut a: i32| -> Fire {
            let __promise = Box::leak(Box::<Fire_promise_type>::new(<Fire_promise_type>::default()))
                as *mut Fire_promise_type;
            let __frame = ::libcc2rs::coroutine::Handle::create((__promise) as *mut ::libc::c_void);
            let __object =
                Fire_promise_type::get_return_object(LvalueRef::bind(&raw mut (*__promise)));
            ::libcc2rs::coroutine::start(&__frame, {
                async move {
                    unsafe {
                        let _ = &a;
                        let _owned___promise = ::libcc2rs::coroutine::OnDrop::new({
                            move || unsafe {
                                {
                                    let __p = __promise;
                                    if !__p.is_null() {
                                        ::std::mem::drop(Box::from_raw(__p))
                                    }
                                };
                            }
                        });
                        {
                            temporary!(__tmp_52: std_suspend_never = ZeroInitialization::zero_init());
                            {
                                let __awaiter_19: *mut std_suspend_never = temporary!(
                                    __tmp_52 = Fire_promise_type::initial_suspend(LvalueRef::bind(
                                        &raw mut (*__promise)
                                    ),)
                                );
                                if !(std_suspend_never::await_ready(LvalueRef::bind(
                                    &raw const (*__awaiter_19),
                                ))) {
                                    let __await_suspend = {
                                        move || unsafe {
                                            {
                                                temporary!(__tmp_53: std_coroutine_handle_Fire_promise_type_ = ZeroInitialization::zero_init());
                                                std_suspend_never::await_suspend ( LvalueRef::bind(&raw const ( * __awaiter_19 ) ) , std_coroutine_handle_Fire_promise_type_::to_std_coroutine_handle_void_ ( LvalueRef::bind(& ( * (temporary!(__tmp_53 = std_coroutine_handle_Fire_promise_type_::from_address ( __frame , ) ) ) ) ) , ) , )
                                            };
                                            ::libcc2rs::coroutine::Resumption::Suspend
                                        }
                                    };
                                    ::libcc2rs::coroutine::suspend(&__frame, __await_suspend).await;
                                }
                                std_suspend_never::await_resume(LvalueRef::bind(
                                    &raw const (*__awaiter_19),
                                ))
                            }
                        };
                        let __result = ::libcc2rs::coroutine::catch::<()>(&["..."], async { unsafe { { { temporary!(__tmp_54: Yield = ZeroInitialization::zero_init());{ let __awaiter_20: *mut Yield  = temporary!(__tmp_54 = Yield { really : true , } ) ;if !(Yield::await_ready ( LvalueRef::bind(&raw const ( * __awaiter_20 ) ) , ) ){ let __await_suspend = {  move || unsafe { ::libcc2rs::coroutine::Resumption::suspend_if({ temporary!(__tmp_55: std_coroutine_handle_Fire_promise_type_ = ZeroInitialization::zero_init());Yield::await_suspend ( LvalueRef::bind(&raw mut ( * __awaiter_20 ) ) , std_coroutine_handle_Fire_promise_type_::to_std_coroutine_handle_void_ ( LvalueRef::bind(& ( * (temporary!(__tmp_55 = std_coroutine_handle_Fire_promise_type_::from_address ( __frame , ) ) ) ) ) , ) , ) } ) } }; ::libcc2rs::coroutine::suspend(&__frame, __await_suspend).await; } Yield::await_resume ( LvalueRef::bind(&raw mut ( * __awaiter_20 ) ) , ) } } ;
( * captured ) +=   ( a ) * ( k )   ;
} Fire_promise_type::return_void ( LvalueRef::bind(&raw mut ( * __promise ) ) , ) ;
return ::libcc2rs::Flow::Return ( () ) ;
;
; ::libcc2rs::Flow::Next } }).await;
                        if let Err(__caught) = __result {
                            ::libcc2rs::coroutine::unhandled(&__frame, __caught, || unsafe {
                                Fire_promise_type::unhandled_exception(LvalueRef::bind(
                                    &raw mut (*__promise),
                                ));
                            })
                            .await;
                        }
                        {
                            temporary!(__tmp_56: std_suspend_never = ZeroInitialization::zero_init());
                            {
                                let __awaiter_21: *mut std_suspend_never = temporary!(
                                    __tmp_56 = Fire_promise_type::final_suspend(LvalueRef::bind(
                                        &raw mut (*__promise)
                                    ),)
                                );
                                if !(std_suspend_never::await_ready(LvalueRef::bind(
                                    &raw const (*__awaiter_21),
                                ))) {
                                    let __await_suspend = {
                                        move || unsafe {
                                            {
                                                temporary!(__tmp_57: std_coroutine_handle_Fire_promise_type_ = ZeroInitialization::zero_init());
                                                std_suspend_never::await_suspend ( LvalueRef::bind(&raw const ( * __awaiter_21 ) ) , std_coroutine_handle_Fire_promise_type_::to_std_coroutine_handle_void_ ( LvalueRef::bind(& ( * (temporary!(__tmp_57 = std_coroutine_handle_Fire_promise_type_::from_address ( __frame , ) ) ) ) ) , ) , )
                                            };
                                            ::libcc2rs::coroutine::Resumption::Suspend
                                        }
                                    };
                                    ::libcc2rs::coroutine::suspend_last(&__frame, __await_suspend)
                                        .await;
                                }
                                std_suspend_never::await_resume(LvalueRef::bind(
                                    &raw const (*__awaiter_21),
                                ))
                            }
                        };
                    }
                }
            });
            __object
        }
    );
    l.call(2);
    l.call(3);
    drain_21();
    libc::printf(c"%d\n".as_ptr() as *const libc::c_char, captured);
    match ::libcc2rs::catch::<()>(&["i"], || unsafe {
        FnPtr::<fn(i32 ,) -> Fire >::new ( | mut z : i32 , | -> Fire { unsafe { let __promise =  Box::leak(Box::<Fire_promise_type >::new(<Fire_promise_type >::default() )) as *mut Fire_promise_type   ; let __frame = ::libcc2rs::coroutine::Handle::create(  ( __promise ) as *mut ::libc::c_void   ); let __object = Fire_promise_type::get_return_object ( LvalueRef::bind(&raw mut ( * __promise ) ) , ) ; ::libcc2rs::coroutine::start(&__frame, {  async move { unsafe { let _ = &z;let _owned___promise = ::libcc2rs::coroutine::OnDrop::new({  move || unsafe { { let __p = __promise ;
if !__p.is_null() { ::std::mem::drop(Box::from_raw(__p)) } } ; } }); { temporary!(__tmp_58: std_suspend_never = ZeroInitialization::zero_init());{ let __awaiter_22: *mut std_suspend_never  = temporary!(__tmp_58 = Fire_promise_type::initial_suspend ( LvalueRef::bind(&raw mut ( * __promise ) ) , ) ) ;if !(std_suspend_never::await_ready ( LvalueRef::bind(&raw const ( * __awaiter_22 ) ) , ) ){ let __await_suspend = {  move || unsafe { { temporary!(__tmp_59: std_coroutine_handle_Fire_promise_type_ = ZeroInitialization::zero_init());std_suspend_never::await_suspend ( LvalueRef::bind(&raw const ( * __awaiter_22 ) ) , std_coroutine_handle_Fire_promise_type_::to_std_coroutine_handle_void_ ( LvalueRef::bind(& ( * (temporary!(__tmp_59 = std_coroutine_handle_Fire_promise_type_::from_address ( __frame , ) ) ) ) ) , ) , ) } ; ::libcc2rs::coroutine::Resumption::Suspend } }; ::libcc2rs::coroutine::suspend(&__frame, __await_suspend).await; } std_suspend_never::await_resume ( LvalueRef::bind(&raw const ( * __awaiter_22 ) ) , ) } } ;
;
let __result = ::libcc2rs::coroutine::catch::<()>(&["..."], async { unsafe { { object!(b, Big::constructor_1(z )); ;
;
::libcc2rs::throw_unsafe( Box::leak(Box::new(z )) as *mut i32   , "int", [("i", |__p| Box::new(__p)), ]) ;
Fire_promise_type::return_void ( LvalueRef::bind(&raw mut ( * __promise ) ) , ) ;
return ::libcc2rs::Flow::Return ( () ) ;
;
} Fire_promise_type::return_void ( LvalueRef::bind(&raw mut ( * __promise ) ) , ) ;
return ::libcc2rs::Flow::Return ( () ) ;
;
; ::libcc2rs::Flow::Next } }).await; if let Err(__caught) = __result { ::libcc2rs::coroutine::unhandled(&__frame, __caught, || unsafe { Fire_promise_type::unhandled_exception ( LvalueRef::bind(&raw mut ( * __promise ) ) , ) ;
; }).await; } { temporary!(__tmp_60: std_suspend_never = ZeroInitialization::zero_init());{ let __awaiter_23: *mut std_suspend_never  = temporary!(__tmp_60 = Fire_promise_type::final_suspend ( LvalueRef::bind(&raw mut ( * __promise ) ) , ) ) ;if !(std_suspend_never::await_ready ( LvalueRef::bind(&raw const ( * __awaiter_23 ) ) , ) ){ let __await_suspend = {  move || unsafe { { temporary!(__tmp_61: std_coroutine_handle_Fire_promise_type_ = ZeroInitialization::zero_init());std_suspend_never::await_suspend ( LvalueRef::bind(&raw const ( * __awaiter_23 ) ) , std_coroutine_handle_Fire_promise_type_::to_std_coroutine_handle_void_ ( LvalueRef::bind(& ( * (temporary!(__tmp_61 = std_coroutine_handle_Fire_promise_type_::from_address ( __frame , ) ) ) ) ) , ) , ) } ; ::libcc2rs::coroutine::Resumption::Suspend } }; ::libcc2rs::coroutine::suspend_last(&__frame, __await_suspend).await; } std_suspend_never::await_resume ( LvalueRef::bind(&raw const ( * __awaiter_23 ) ) , ) } } ;
;
 } } }); __object } } ) .call ( 5 , ) ;
        ::libcc2rs::Flow::Next
    }) {
        Ok(::libcc2rs::Flow::Next) => {}
        Err(__caught) => {
            if let Some(__thrown) = __caught.get::<*mut i32>("i") {
                let mut i: i32 = *__thrown;
                libc::printf(c"thrown %d\n".as_ptr() as *const libc::c_char, i);
            } else {
                unreachable!()
            }
        }
        _ => unreachable!(),
    };
    {
        temporary!(__tmp_62: std_coroutine_handle_std_noop_coroutine_promise_ = ZeroInitialization::zero_init());
        std_coroutine_handle_std_noop_coroutine_promise_::resume(LvalueRef::bind(
            &(*(temporary!(__tmp_62 = noop_coroutine_16()))),
        ))
    };
    {
        temporary!(__tmp_63: std_coroutine_handle_std_noop_coroutine_promise_ = ZeroInitialization::zero_init());
        libc::printf(
            c"%d\n".as_ptr() as *const libc::c_char,
            std_coroutine_handle_std_noop_coroutine_promise_::done(LvalueRef::bind(
                &(*(temporary!(__tmp_63 = noop_coroutine_16()))),
            )) as i32,
        )
    };
    0
}
pub unsafe fn current_new_handler_23() -> LvalueRef<Option<unsafe fn()>> {
    return LvalueRef::bind(&mut (*std::cell::LazyCell::force_mut(&mut *&raw mut handler_24)));
}
pub unsafe fn get_new_handler_25() -> Option<unsafe fn()> {
    let _noexcept = ::libcc2rs::NoExcept::new();
    return *((current_new_handler_23()).as_ptr() as *mut Option<unsafe fn()>);
}
static mut handler_24: std::cell::LazyCell<Option<unsafe fn()>> =
    std::cell::LazyCell::new(|| unsafe { None });
pub unsafe fn throwing_allocator_allocate_26(
    self_: LvalueRef<CxxAllocator<std_coroutine_handle_void_>>,
    mut n: usize,
) -> *mut std_coroutine_handle_void_ {
    let self_ = self_.as_ptr() as *mut CxxAllocator<std_coroutine_handle_void_>;
    if (n)
        > ((9223372036854775807_usize as u64)
            .wrapping_div(::std::mem::size_of::<std_coroutine_handle_void_>() as u64)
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
        > ((((1_usize) << (47)) as u64)
            .wrapping_div(::std::mem::size_of::<std_coroutine_handle_void_>() as u64)
            as usize)
    {
        throwing___throw_bad_alloc_27();
    }
    return <CxxAllocator<std_coroutine_handle_void_> as Cpp17Allocator>::allocate(
        (self_).bind_lvalue(),
        n,
    );
}
pub unsafe fn throwing___throw_bad_alloc_27() {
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
pub unsafe fn throwing___throw_bad_array_new_length_28() {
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
pub unsafe fn checked_array_size_14(mut n: usize) -> usize {
    if (n)
        > (((-1_i32 as usize) as u64)
            .wrapping_div(::std::mem::size_of::<*mut std___cpp2rust_hash_link>() as u64)
            as usize)
    {
        throwing___throw_bad_array_new_length_28();
    }
    if (((n as u64).wrapping_mul(::std::mem::size_of::<*mut std___cpp2rust_hash_link>() as u64))
        >> (47))
        != (0_u64)
    {
        throwing___throw_bad_alloc_27();
    }
    return n;
}
pub unsafe fn throwing_operator_New_29(mut size: usize) -> *mut ::libc::c_void {
    'loop_: while true {
        let mut p: *mut ::libc::c_void = if ((size) >> (47)) == (0_usize) {
            c_malloc(if (size) != (0_usize) { size } else { 1_usize })
        } else {
            std::ptr::null_mut()
        };
        if !((p).is_null()) {
            return p;
        }
        let mut handler: Option<unsafe fn()> = get_new_handler_25();
        if (handler).is_none() {
            throwing___throw_bad_alloc_27();
        }
        (handler).unwrap()();
    }
    panic!("ub: non-void function does not return a value")
}
impl Swappable for std___cpp2rust_hash_iterator_std_coroutine_handle_void___true_ {
    unsafe fn swap(t: LvalueRef<Self>, u: LvalueRef<Self>) {
        let t = t.as_ptr() as *mut Self;
        let u = u.as_ptr() as *mut Self;
        swap((t).bind_lvalue(), (u).bind_lvalue());
    }
}
impl Indirection<LvalueRef<Const<Self>>>
    for std___cpp2rust_hash_iterator_std_coroutine_handle_void___true_
{
    type IndirectionResult = LvalueRef<Const<std_coroutine_handle_void_>>;
    unsafe fn indirection(
        a: LvalueRef<Const<Self>>,
    ) -> LvalueRef<Const<std_coroutine_handle_void_>> {
        let a = a.as_ptr() as *const Self;
        LvalueRef::bind(
            &(*((Self::operator_deref(LvalueRef::bind(&raw const (*a)))).as_ptr()
                as *const std_coroutine_handle_void_)),
        )
    }
}
impl PrefixIncrement<LvalueRef<Self>>
    for std___cpp2rust_hash_iterator_std_coroutine_handle_void___true_
{
    type PrefixIncrementResult = LvalueRef<Self>;
    unsafe fn prefix_increment(a: LvalueRef<Self>) -> LvalueRef<Self> {
        let a = a.as_ptr() as *mut Self;
        LvalueRef::bind(
            &mut (*((Self::operator_inc_6(LvalueRef::bind(&raw mut (*a)))).as_ptr() as *mut Self)),
        )
    }
}
impl PostfixIncrement<LvalueRef<Self>>
    for std___cpp2rust_hash_iterator_std_coroutine_handle_void___true_
{
    type PostfixIncrementResult = Self;
    unsafe fn postfix_increment(__return: *mut Self, a: LvalueRef<Self>) {
        let a = a.as_ptr() as *mut Self;
        __return.write(Self::operator_post_inc_7(LvalueRef::bind(&raw mut (*a)), 0));
    }
}
impl Constructor<(RvalueRef<Self>,)> for std_hash_std_coroutine_handle_void__ {
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_ptr() as *mut Self;
        __return.write(*args);
    }
}
impl Constructor<(RvalueRef<Self>,)> for std_equal_to_std_coroutine_handle_void__ {
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_ptr() as *mut Self;
        __return.write(*args);
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)>
    for std___cpp2rust_hash_iterator_std_coroutine_handle_void___true_
{
    unsafe fn construct(__return: *mut Self, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.as_ptr() as *const Self;
        __return.write(*args);
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)> for std_coroutine_handle_void_ {
    unsafe fn construct(__return: *mut Self, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.as_ptr() as *const Self;
        __return.write(*args);
    }
}
impl Constructor<(RvalueRef<Self>,)>
    for std___cpp2rust_hash_iterator_std_coroutine_handle_void___true_
{
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_ptr() as *mut Self;
        __return.write(*args);
    }
}
impl Constructor<(RvalueRef<Self>,)> for std_coroutine_handle_void_ {
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_ptr() as *mut Self;
        __return.write(*args);
    }
}
impl MoveAssignable for std_unique_ptr_int__std_default_delete_int__ {
    unsafe fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!("std_unique_ptr_int__std_default_delete_int__::move_assign is never defined")
    }
}
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const __cpp2rust_noop_promise_15);
    std::cell::LazyCell::force(&*&raw const queue_18);
}
