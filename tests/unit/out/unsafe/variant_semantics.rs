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
pub struct __pthread_internal_list {
    pub __prev: *mut __pthread_internal_list,
    pub __next: *mut __pthread_internal_list,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct __pthread_mutex_s {
    pub __lock: i32,
    pub __count: u32,
    pub __owner: i32,
    pub __nusers: u32,
    pub __kind: i32,
    pub __spins: i16,
    pub __elision: i16,
    pub __list: __pthread_internal_list,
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
pub struct std_equal_to_std_variant_int__std_basic_string_char___ {
    __empty: EmptyObject,
}
impl std_equal_to_std_variant_int__std_basic_string_char___ {
    pub unsafe fn operator_call(
        this: LvalueRef<Const<Self>>,
        a: LvalueRef<Const<std_variant_int__std_basic_string_char__>>,
        b: LvalueRef<Const<std_variant_int__std_basic_string_char__>>,
    ) -> bool {
        let this = this.as_ptr() as *const std_equal_to_std_variant_int__std_basic_string_char___;
        let a = a.as_ptr() as *const std_variant_int__std_basic_string_char__;
        let b = b.as_ptr() as *const std_variant_int__std_basic_string_char__;
        return {
            let _a: *const std_variant_int__std_basic_string_char__ = a;
            operator_eq_0(LvalueRef::bind(_a), LvalueRef::bind(b))
        };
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
pub static mut in_place_index_1: std::cell::LazyCell<std_in_place_index_t_0_> =
    std::cell::LazyCell::new(|| unsafe { <std_in_place_index_t_0_>::default() });
pub static mut in_place_index_2: std::cell::LazyCell<std_in_place_index_t_1_> =
    std::cell::LazyCell::new(|| unsafe { <std_in_place_index_t_1_>::default() });
pub unsafe fn __invoke_3(f: RvalueRef<FnPtr<Generic>>, args: LvalueRef<i32>) {
    let f = f.as_ptr() as *mut FnPtr<Generic>;
    let args = args.as_ptr() as *mut i32;
    {
        (*f).spec::<fn(LvalueRef<i32>)>(0)
            .call(LvalueRef::bind(args));
        return;
    }
}
pub unsafe fn __invoke_4(f: RvalueRef<FnPtr<Generic>>, args: LvalueRef<Bad>) {
    let f = f.as_ptr() as *mut FnPtr<Generic>;
    let args = args.as_ptr() as *mut Bad;
    {
        (*f).spec::<fn(LvalueRef<Bad>)>(1)
            .call(LvalueRef::bind(args));
        return;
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
pub unsafe fn __cpp2rust_new_node_5(
    allocator: LvalueRef<Const<CxxAllocator<std_variant_int__std_basic_string_char__>>>,
    args: LvalueRef<Const<std_variant_int__std_basic_string_char__>>,
) -> *mut std___cpp2rust_hash_node_std_variant_int__std_basic_string_char___ {
    let allocator =
        allocator.as_ptr() as *const CxxAllocator<std_variant_int__std_basic_string_char__>;
    let args = args.as_ptr() as *const std_variant_int__std_basic_string_char__;
    {
        return {
            let __p: *mut std___cpp2rust_hash_node_std_variant_int__std_basic_string_char___ =
                Box::leak(Box::new(
                    <std___cpp2rust_hash_node_std_variant_int__std_basic_string_char___>::zero_init(
                    ),
                ));
            std___cpp2rust_hash_node_std_variant_int__std_basic_string_char___::constructor_1_1(
                __p,
                LvalueRef::bind(args),
            );
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_new_node_6(
    allocator: LvalueRef<Const<CxxAllocator<std_variant_int__std_basic_string_char__>>>,
    args: LvalueRef<std_variant_int__std_basic_string_char__>,
) -> *mut std___cpp2rust_hash_node_std_variant_int__std_basic_string_char___ {
    let allocator =
        allocator.as_ptr() as *const CxxAllocator<std_variant_int__std_basic_string_char__>;
    let args = args.as_ptr() as *mut std_variant_int__std_basic_string_char__;
    {
        return {
            let __p: *mut std___cpp2rust_hash_node_std_variant_int__std_basic_string_char___ =
                Box::leak(Box::new(
                    <std___cpp2rust_hash_node_std_variant_int__std_basic_string_char___>::zero_init(
                    ),
                ));
            std___cpp2rust_hash_node_std_variant_int__std_basic_string_char___::constructor_1_2(
                __p,
                LvalueRef::bind(args),
            );
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_new_node_7(
    allocator: LvalueRef<Const<CxxAllocator<std_variant_int__std_basic_string_char__>>>,
    args: RvalueRef<std_variant_int__std_basic_string_char__>,
) -> *mut std___cpp2rust_hash_node_std_variant_int__std_basic_string_char___ {
    let allocator =
        allocator.as_ptr() as *const CxxAllocator<std_variant_int__std_basic_string_char__>;
    let args = args.as_ptr() as *mut std_variant_int__std_basic_string_char__;
    {
        return {
            let __p: *mut std___cpp2rust_hash_node_std_variant_int__std_basic_string_char___ =
                Box::leak(Box::new(
                    <std___cpp2rust_hash_node_std_variant_int__std_basic_string_char___>::zero_init(
                    ),
                ));
            std___cpp2rust_hash_node_std_variant_int__std_basic_string_char___::constructor_1_3(
                __p,
                RvalueRef::bind(args),
            );
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_delete_8(
    allocator: LvalueRef<Const<CxxAllocator<std_variant_int__std_basic_string_char__>>>,
    mut object: *mut std___cpp2rust_hash_node_std_variant_int__std_basic_string_char___,
) {
    let allocator =
        allocator.as_ptr() as *const CxxAllocator<std_variant_int__std_basic_string_char__>;
    {
        {
            let __p = object;
            if !__p.is_null() {
                Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
                ::std::mem::drop(Box::from_raw(__p))
            }
        };
    }
}
pub unsafe fn __cpp2rust_copied_9(
    __return: *mut CxxAllocator<std_variant_int__std_basic_string_char__>,
    allocator: LvalueRef<Const<CxxAllocator<std_variant_int__std_basic_string_char__>>>,
) {
    let allocator =
        allocator.as_ptr() as *const CxxAllocator<std_variant_int__std_basic_string_char__>;
    {
        __return.write(CxxAllocator::zero_init());
        return;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_same_allocator_10(
    a: LvalueRef<Const<CxxAllocator<std_variant_int__std_basic_string_char__>>>,
    b: LvalueRef<Const<CxxAllocator<std_variant_int__std_basic_string_char__>>>,
) -> bool {
    let a = a.as_ptr() as *const CxxAllocator<std_variant_int__std_basic_string_char__>;
    let b = b.as_ptr() as *const CxxAllocator<std_variant_int__std_basic_string_char__>;
    {
        return true;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_takes_memory_11(
    a: LvalueRef<Const<CxxAllocator<std_variant_int__std_basic_string_char__>>>,
    b: LvalueRef<Const<CxxAllocator<std_variant_int__std_basic_string_char__>>>,
) -> bool {
    let a = a.as_ptr() as *const CxxAllocator<std_variant_int__std_basic_string_char__>;
    let b = b.as_ptr() as *const CxxAllocator<std_variant_int__std_basic_string_char__>;
    {
        return true;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_move_allocator_12(
    allocator: LvalueRef<CxxAllocator<std_variant_int__std_basic_string_char__>>,
    other: LvalueRef<CxxAllocator<std_variant_int__std_basic_string_char__>>,
) {
    let allocator =
        allocator.as_ptr() as *mut CxxAllocator<std_variant_int__std_basic_string_char__>;
    let other = other.as_ptr() as *mut CxxAllocator<std_variant_int__std_basic_string_char__>;
    {}
}
pub unsafe fn __cpp2rust_copy_allocator_13(
    allocator: LvalueRef<CxxAllocator<std_variant_int__std_basic_string_char__>>,
    other: LvalueRef<Const<CxxAllocator<std_variant_int__std_basic_string_char__>>>,
) {
    let allocator =
        allocator.as_ptr() as *mut CxxAllocator<std_variant_int__std_basic_string_char__>;
    let other = other.as_ptr() as *const CxxAllocator<std_variant_int__std_basic_string_char__>;
    {}
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_hash_int_ {
    __empty: EmptyObject,
}
impl std_hash_int_ {
    pub unsafe fn operator_call(this: LvalueRef<Const<Self>>, mut value: i32) -> usize {
        let this = this.as_ptr() as *const std_hash_int_;
        return value as usize;
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_hash_std_basic_string_char__ {
    __empty: EmptyObject,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_hash_std_variant_int__std_basic_string_char___ {
    pub __base: EmptyBase<std___cpp2rust_variant_hash_true__int__std_basic_string_char__>,
    __empty: EmptyObject,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct std_runtime_error {
    pub __base: std_exception,
    __what: Vec<libc::c_char>,
}
impl std_runtime_error {
    const __VTABLE_0: std_exception_VTable = std_exception_VTable {
        __type: TypeInfo::of::<std_runtime_error>(c"St13runtime_error"),
        __cast: |__this, __type| unsafe {
            let __p = derived_ptr!(__this, std_runtime_error, __base) as *mut std_runtime_error;
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<std_runtime_error>() {
                return __p.cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |__this| unsafe {
            let __p = derived_ptr!(__this, std_runtime_error, __base) as *mut std_runtime_error;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
            ::std::mem::drop(Box::from_raw(__p));
        },
        __destroy: |__this| unsafe {
            let __p = derived_ptr!(__this, std_runtime_error, __base) as *mut std_runtime_error;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        what: |__this| unsafe {
            std_runtime_error::what(LvalueRef::bind(derived_ptr!(
                __this.as_ptr() as *const std_exception,
                std_runtime_error,
                __base
            ) as *const std_runtime_error))
        },
    };
    pub unsafe fn what_virtual(this: LvalueRef<Const<std_runtime_error>>) -> *const libc::c_char {
        std_exception::what_virtual(LvalueRef::bind(base_ptr!(
            this.as_ptr() as *const std_runtime_error,
            __base
        ) as *const std_exception))
    }
}
impl std_runtime_error {
    unsafe fn delete_virtual(__p: *mut std_runtime_error) {
        let __p = base_ptr!(__p, __base) as *mut std_exception;
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl std_runtime_error {
    unsafe fn destroy_virtual(this: LvalueRef<std_runtime_error>) {
        let __p = this.as_ptr() as *mut std_runtime_error;
        let __p = base_ptr!(__p, __base) as *mut std_exception;
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl std_runtime_error {
    pub unsafe fn constructor_1(this: *mut Self, what: LvalueRef<Const<Vec<libc::c_char>>>) {
        let what = what.as_ptr() as *const Vec<libc::c_char>;
        std_exception::constructor_1(&raw mut (*this).__base);
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&std_runtime_error::__VTABLE_0));
        (&raw mut (*this).__what).write((*what).clone());
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__what));
            }
        });
    }
    pub unsafe fn constructor_2(this: *mut Self, mut what: *const libc::c_char) {
        std_exception::constructor_1(&raw mut (*this).__base);
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&std_runtime_error::__VTABLE_0));
        (&raw mut (*this).__what).write(
            std::slice::from_raw_parts(
                what,
                (0..).take_while(|&i| *(what).add(i) != 0).count() + 1,
            )
            .to_vec(),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__what));
            }
        });
    }
    pub unsafe fn constructor_3(this: *mut Self, _a0: LvalueRef<Const<std_runtime_error>>) {
        let _a0 = _a0.as_ptr() as *const std_runtime_error;
        std_exception::constructor_2(&raw mut (*this).__base, LvalueRef::bind(&(*_a0).__base));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&std_runtime_error::__VTABLE_0));
        (&raw mut (*this).__what).write(((*_a0).__what).clone());
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__what));
            }
        });
    }
    pub unsafe fn constructor_4(this: *mut Self, _a0: RvalueRef<std_runtime_error>) {
        let _a0 = _a0.as_ptr() as *mut std_runtime_error;
        std_exception::constructor_2(&raw mut (*this).__base, LvalueRef::bind(&mut (*_a0).__base));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&std_runtime_error::__VTABLE_0));
        (&raw mut (*this).__what).write(std::mem::replace(&mut (*_a0).__what, vec![0]));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__what));
            }
        });
    }
    pub unsafe fn what(this: LvalueRef<Const<Self>>) -> *const libc::c_char {
        let this = this.as_ptr() as *const std_runtime_error;
        return ((*this).__what).as_ptr();
    }
}
impl Destructible for std_runtime_error {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std_runtime_error;
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&std_runtime_error::__VTABLE_0));
        Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__what));
        Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
    }
    unsafe fn delete_object(this: *mut Self) {
        Self::delete_virtual(this)
    }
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
            LvalueRef::bind((generic_category_15()).as_ptr() as *const std_error_category),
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
                category_: ((generic_category_15()).as_ptr() as *const std_error_category),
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
            LvalueRef::bind((system_category_16()).as_ptr() as *const std_error_category),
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
                category_: ((system_category_16()).as_ptr() as *const std_error_category),
            }
        }
    }
}
pub unsafe fn operator_eq_17(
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
            temporary!(__tmp_0: std_error_condition = ZeroInitialization::zero_init());
            {
                temporary!(
                    __tmp_0 = std_error_category::default_error_condition_virtual(
                        LvalueRef::bind(this),
                        code,
                    )
                );
                operator_eq_17(LvalueRef::bind(&mut __tmp_0), LvalueRef::bind(condition))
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
            let mut __tmp_1 = { (libc::strerror(code)).cast_const() };
            std::slice::from_raw_parts(
                __tmp_1,
                (0..).take_while(|&i| *(__tmp_1).add(i) != 0).count() + 1,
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
            let mut __tmp_2 = { (libc::strerror(code)).cast_const() };
            std::slice::from_raw_parts(
                __tmp_2,
                (0..).take_while(|&i| *(__tmp_2).add(i) != 0).count() + 1,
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
                    LvalueRef::bind((generic_category_15()).as_ptr() as *const std_error_category),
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
pub unsafe fn generic_category_15() -> LvalueRef<Const<std_error_category>> {
    std::cell::LazyCell::force(&*&raw const category_18);
    return LvalueRef::bind(&(*std::cell::LazyCell::force_mut(&mut *&raw mut category_18)).__base);
}
pub unsafe fn system_category_16() -> LvalueRef<Const<std_error_category>> {
    std::cell::LazyCell::force(&*&raw const category_19);
    return LvalueRef::bind(&(*std::cell::LazyCell::force_mut(&mut *&raw mut category_19)).__base);
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[virtual_delete]
#[memberwise(copy_assign, move_assign)]
pub struct std_system_error {
    pub __base: std_runtime_error,
    code_: std_error_code,
}
impl std_system_error {
    const __VTABLE_0: std_exception_VTable = std_exception_VTable {
        __type: TypeInfo::of::<std_system_error>(c"St12system_error"),
        __cast: |__this, __type| unsafe {
            let __p =
                derived_ptr!(__this, std_system_error, __base.__base) as *mut std_system_error;
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<std_system_error>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<std_runtime_error>() {
                return (base_ptr!(__p, __base) as *mut std_runtime_error).cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |__this| unsafe {
            let __p =
                derived_ptr!(__this, std_system_error, __base.__base) as *mut std_system_error;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
            ::std::mem::drop(Box::from_raw(__p));
        },
        __destroy: |__this| unsafe {
            let __p =
                derived_ptr!(__this, std_system_error, __base.__base) as *mut std_system_error;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        what: |__this| unsafe {
            std_runtime_error::what(LvalueRef::bind(derived_ptr!(
                __this.as_ptr() as *const std_exception,
                std_runtime_error,
                __base
            ) as *const std_runtime_error))
        },
    };
}
impl std_system_error {
    unsafe fn delete_virtual(__p: *mut std_system_error) {
        let __p = base_ptr!(__p, __base.__base) as *mut std_exception;
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl std_system_error {
    unsafe fn destroy_virtual(this: LvalueRef<std_system_error>) {
        let __p = this.as_ptr() as *mut std_system_error;
        let __p = base_ptr!(__p, __base.__base) as *mut std_exception;
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl std_system_error {
    pub unsafe fn constructor_1(this: *mut Self, mut code: std_error_code) {
        {
            temporary!(__tmp_3: Vec<libc::c_char> = ZeroInitialization::zero_init());
            std_runtime_error::constructor_1(
                &raw mut (*this).__base,
                LvalueRef::bind(temporary!(
                    __tmp_3,
                    std_error_code::message(LvalueRef::bind(&raw const code), &raw mut __tmp_3,)
                )),
            )
        };
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
        (&raw mut (*this).__base.__base.__vptr).write(VPtr::new(&std_system_error::__VTABLE_0));
        (&raw mut (*this).code_).write(code);
    }
    pub unsafe fn constructor_2(
        this: *mut Self,
        mut code: std_error_code,
        what: LvalueRef<Const<Vec<libc::c_char>>>,
    ) {
        let what = what.as_ptr() as *const Vec<libc::c_char>;
        {
            temporary!(__tmp_5: Vec<libc::c_char> = ZeroInitialization::zero_init());
            temporary!(__tmp_4: Vec<libc::c_char> = ZeroInitialization::zero_init());
            std_runtime_error::constructor_1(
                &raw mut (*this).__base,
                LvalueRef::bind(temporary!(
                    __tmp_4 = {
                        let mut __s = {
                            let mut __tmp2 = (*what).clone();
                            __tmp2.pop();
                            __tmp2.extend_from_slice(::std::slice::from_raw_parts(
                                c": ".as_ptr(),
                                (0..).position(|i| *(c": ".as_ptr()).add(i) == 0).unwrap(),
                            ));
                            __tmp2.push(0);
                            __tmp2
                        };
                        __s.append_chars(
                            (*temporary!(
                                __tmp_5,
                                std_error_code::message(
                                    LvalueRef::bind(&raw const code),
                                    &raw mut __tmp_5,
                                )
                            ))
                            .chars(),
                        );
                        __s
                    }
                )),
            )
        };
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
        (&raw mut (*this).__base.__base.__vptr).write(VPtr::new(&std_system_error::__VTABLE_0));
        (&raw mut (*this).code_).write(code);
    }
    pub unsafe fn constructor_3(
        this: *mut Self,
        mut code: std_error_code,
        mut what: *const libc::c_char,
    ) {
        {
            temporary!(__tmp_6: Vec<libc::c_char> = ZeroInitialization::zero_init());
            std_system_error::constructor_2(
                this,
                code,
                LvalueRef::bind(temporary!(
                    __tmp_6 = std::slice::from_raw_parts(
                        what,
                        (0..).take_while(|&i| *(what).add(i) != 0).count() + 1
                    )
                    .to_vec()
                )),
            )
        };
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(this));
            }
        });
    }
    pub unsafe fn constructor_4(
        this: *mut Self,
        mut value: i32,
        category: LvalueRef<Const<std_error_category>>,
    ) {
        let category = category.as_ptr() as *const std_error_category;
        std_system_error::constructor_1(this, {
            let mut __v: std_error_code = ZeroInitialization::zero_init();
            std_error_code::constructor_2(&raw mut __v, value, LvalueRef::bind(category));
            __v
        });
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(this));
            }
        });
    }
    pub unsafe fn constructor_5(
        this: *mut Self,
        mut value: i32,
        category: LvalueRef<Const<std_error_category>>,
        what: LvalueRef<Const<Vec<libc::c_char>>>,
    ) {
        let category = category.as_ptr() as *const std_error_category;
        let what = what.as_ptr() as *const Vec<libc::c_char>;
        std_system_error::constructor_2(
            this,
            {
                let mut __v: std_error_code = ZeroInitialization::zero_init();
                std_error_code::constructor_2(&raw mut __v, value, LvalueRef::bind(category));
                __v
            },
            LvalueRef::bind(what),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(this));
            }
        });
    }
    pub unsafe fn constructor_6(
        this: *mut Self,
        mut value: i32,
        category: LvalueRef<Const<std_error_category>>,
        mut what: *const libc::c_char,
    ) {
        let category = category.as_ptr() as *const std_error_category;
        {
            temporary!(__tmp_7: Vec<libc::c_char> = ZeroInitialization::zero_init());
            std_system_error::constructor_2(
                this,
                {
                    let mut __v: std_error_code = ZeroInitialization::zero_init();
                    std_error_code::constructor_2(&raw mut __v, value, LvalueRef::bind(category));
                    __v
                },
                LvalueRef::bind(temporary!(
                    __tmp_7 = std::slice::from_raw_parts(
                        what,
                        (0..).take_while(|&i| *(what).add(i) != 0).count() + 1
                    )
                    .to_vec()
                )),
            )
        };
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(this));
            }
        });
    }
    pub unsafe fn code(this: LvalueRef<Const<Self>>) -> LvalueRef<Const<std_error_code>> {
        let this = this.as_ptr() as *const std_system_error;
        return LvalueRef::bind(&(*this).code_);
    }
    pub unsafe fn constructor_8(this: *mut Self, _a0: LvalueRef<Const<std_system_error>>) {
        let _a0 = _a0.as_ptr() as *const std_system_error;
        std_runtime_error::constructor_3(&raw mut (*this).__base, LvalueRef::bind(&(*_a0).__base));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
        (&raw mut (*this).__base.__base.__vptr).write(VPtr::new(&std_system_error::__VTABLE_0));
        (&raw mut (*this).code_).write((*_a0).code_);
    }
    pub unsafe fn constructor_9(this: *mut Self, _a0: RvalueRef<std_system_error>) {
        let _a0 = _a0.as_ptr() as *mut std_system_error;
        std_runtime_error::constructor_4(
            &raw mut (*this).__base,
            RvalueRef::bind(&mut (*_a0).__base),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
        (&raw mut (*this).__base.__base.__vptr).write(VPtr::new(&std_system_error::__VTABLE_0));
        (&raw mut (*this).code_).write((*_a0).code_);
    }
}
static mut category_18: std::cell::LazyCell<std___cpp2rust_generic_category> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let __static: std___cpp2rust_generic_category = {
                let mut __v: std___cpp2rust_generic_category = ZeroInitialization::zero_init();
                std___cpp2rust_generic_category::constructor_1(&raw mut __v);
                __v
            };
            libcc2rs::register_static_destructor(|| {
                Destructible::destroy(ReferenceBinding::bind_lvalue(
                    std::cell::LazyCell::force_mut(&mut *&raw mut category_18),
                ))
            });
            __static
        }
    });
static mut category_19: std::cell::LazyCell<std___cpp2rust_system_category> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let __static: std___cpp2rust_system_category = {
                let mut __v: std___cpp2rust_system_category = ZeroInitialization::zero_init();
                std___cpp2rust_system_category::constructor_1(&raw mut __v);
                __v
            };
            libcc2rs::register_static_destructor(|| {
                Destructible::destroy(ReferenceBinding::bind_lvalue(
                    std::cell::LazyCell::force_mut(&mut *&raw mut category_19),
                ))
            });
            __static
        }
    });
pub unsafe fn __cpp2rust_check_thread_20(mut error: i32) {
    if (error) != (0) {
        ::libcc2rs::throw_unsafe(
            {
                let __p: *mut std_system_error =
                    Box::leak(Box::new(<std_system_error>::zero_init()));
                std_system_error::constructor_4(
                    __p,
                    error,
                    LvalueRef::bind((generic_category_15()).as_ptr() as *const std_error_category),
                );
                __p
            },
            "system_error",
            [
                ("St12system_error", |__p| Box::new(__p)),
                ("St13runtime_error", |__p| {
                    Box::new(base_ptr!(__p, __base) as *mut std_runtime_error)
                }),
                ("St9exception", |__p| {
                    Box::new(base_ptr!(__p, __base.__base) as *mut std_exception)
                }),
            ],
        );
    }
}
#[repr(C)]
#[derive(TypeTraits, CppRecord)]
pub struct std_mutex {
    mutex_: ::libc::pthread_mutex_t,
}
impl std_mutex {
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).mutex_).write(std::mem::zeroed());
    }
    pub unsafe fn lock(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std_mutex;
        __cpp2rust_check_thread_20(libc::pthread_mutex_lock(
            &mut (*this).mutex_ as *mut ::libc::pthread_mutex_t,
        ));
    }
    pub unsafe fn try_lock(this: LvalueRef<Self>) -> bool {
        let this = this.as_ptr() as *mut std_mutex;
        return (libc::pthread_mutex_trylock(&mut (*this).mutex_ as *mut ::libc::pthread_mutex_t))
            == (0);
    }
    pub unsafe fn unlock(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std_mutex;
        libc::pthread_mutex_unlock(&mut (*this).mutex_ as *mut ::libc::pthread_mutex_t);
    }
    pub unsafe fn native_handle(this: LvalueRef<Self>) -> *mut ::libc::pthread_mutex_t {
        let this = this.as_ptr() as *mut std_mutex;
        return &mut (*this).mutex_ as *mut ::libc::pthread_mutex_t;
    }
}
impl Destructible for std_mutex {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std_mutex;
        libc::pthread_mutex_destroy(&mut (*this).mutex_ as *mut ::libc::pthread_mutex_t);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___cpp2rust_key_of_set_std_variant_int__std_basic_string_char___ {
    __empty: EmptyObject,
}
impl std___cpp2rust_key_of_set_std_variant_int__std_basic_string_char___ {
    pub unsafe fn key(
        value: LvalueRef<Const<std_variant_int__std_basic_string_char__>>,
    ) -> LvalueRef<Const<std_variant_int__std_basic_string_char__>> {
        let value = value.as_ptr() as *const std_variant_int__std_basic_string_char__;
        return LvalueRef::bind(value);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
pub struct std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_variant_int__std_basic_string_char_____std_variant_int__std_basic_string_char____std_allocator_std_variant_int__std_basic_string_char____
{
    pub __node_: *mut std___cpp2rust_hash_node_std_variant_int__std_basic_string_char___,
    pub __allocator_: *mut CxxAllocator<std_variant_int__std_basic_string_char__>,
}
impl std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_variant_int__std_basic_string_char_____std_variant_int__std_basic_string_char____std_allocator_std_variant_int__std_basic_string_char____ { pub unsafe fn constructor_1(this: *mut Self, ) { this.write(<Self as Default>::default()); } pub unsafe fn constructor_3(this: *mut Self, other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_variant_int__std_basic_string_char_____std_variant_int__std_basic_string_char____std_allocator_std_variant_int__std_basic_string_char____ >, ) { let other =  other.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_variant_int__std_basic_string_char_____std_variant_int__std_basic_string_char____std_allocator_std_variant_int__std_basic_string_char____  ; (&raw mut (*this).__node_).write(( * other ) . __node_ ); (&raw mut (*this).__allocator_).write(( * other ) . __allocator_ ); ( * other ) . __node_ = std::ptr::null_mut() ;
( * other ) . __allocator_ = std::ptr::null_mut() ;
} pub unsafe fn swap ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_variant_int__std_basic_string_char_____std_variant_int__std_basic_string_char____std_allocator_std_variant_int__std_basic_string_char____ >, ) { let this =  this.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_variant_int__std_basic_string_char_____std_variant_int__std_basic_string_char____std_allocator_std_variant_int__std_basic_string_char____  ; let other =  other.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_variant_int__std_basic_string_char_____std_variant_int__std_basic_string_char____std_allocator_std_variant_int__std_basic_string_char____  ; let mut node : *mut std___cpp2rust_hash_node_std_variant_int__std_basic_string_char___ = ( * this ) . __node_ ;
;
;
( * this ) . __node_ = ( * other ) . __node_ ;
( * other ) . __node_ = node ;
let mut allocator : *mut CxxAllocator<std_variant_int__std_basic_string_char__> = ( * this ) . __allocator_ ;
;
;
( * this ) . __allocator_ = ( * other ) . __allocator_ ;
( * other ) . __allocator_ = allocator ;
} }
impl MoveAssignable for std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_variant_int__std_basic_string_char_____std_variant_int__std_basic_string_char____std_allocator_std_variant_int__std_basic_string_char____ { unsafe fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_variant_int__std_basic_string_char_____std_variant_int__std_basic_string_char____std_allocator_std_variant_int__std_basic_string_char____ >, ) -> LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_variant_int__std_basic_string_char_____std_variant_int__std_basic_string_char____std_allocator_std_variant_int__std_basic_string_char____ > { let this =  this.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_variant_int__std_basic_string_char_____std_variant_int__std_basic_string_char____std_allocator_std_variant_int__std_basic_string_char____  ; let other =  other.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_variant_int__std_basic_string_char_____std_variant_int__std_basic_string_char____std_allocator_std_variant_int__std_basic_string_char____  ; object!(taken, std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_variant_int__std_basic_string_char_____std_variant_int__std_basic_string_char____std_allocator_std_variant_int__std_basic_string_char____::constructor_3(RvalueRef::bind(other ))); ;
;
if   ( this ) != (   other   )   { std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_variant_int__std_basic_string_char_____std_variant_int__std_basic_string_char____std_allocator_std_variant_int__std_basic_string_char____::swap ( LvalueRef::bind(this ) , LvalueRef ::bind ( & mut taken ) , ) ;
} return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
impl Destructible for std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_variant_int__std_basic_string_char_____std_variant_int__std_basic_string_char____std_allocator_std_variant_int__std_basic_string_char____ { unsafe fn destroy ( this: LvalueRef<Self> , ) { let _noexcept = ::libcc2rs::NoExcept::new(); let this =  this.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_variant_int__std_basic_string_char_____std_variant_int__std_basic_string_char____std_allocator_std_variant_int__std_basic_string_char____  ; if ! ( ( ( * this ) . __node_ ).is_null() ) {   { let _allocator: *const CxxAllocator<std_variant_int__std_basic_string_char__>  = & ( * ( * this ) . __allocator_ ) ; let _object: *mut std___cpp2rust_hash_node_std_variant_int__std_basic_string_char___  = ( * this ) . __node_ ; __cpp2rust_delete_8 ( LvalueRef ::bind ( _allocator ) , _object , ) }   ;
} { let __p = ( * this ) . __allocator_ ;
if !__p.is_null() { Destructible::destroy(ReferenceBinding::bind_lvalue(__p)) ;
::std::mem::drop(Box::from_raw(__p)) } } ;
} }
impl Default for std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_variant_int__std_basic_string_char_____std_variant_int__std_basic_string_char____std_allocator_std_variant_int__std_basic_string_char____ { fn default() -> Self { unsafe { std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_variant_int__std_basic_string_char_____std_variant_int__std_basic_string_char____std_allocator_std_variant_int__std_basic_string_char____ { __node_ : std::ptr::null_mut() , __allocator_ : std::ptr::null_mut() , } } } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(move_assign)]
pub struct std___cpp2rust_insert_return_std___cpp2rust_hash_iterator_std_variant_int__std_basic_string_char____true___std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_variant_int__std_basic_string_char_____std_variant_int__std_basic_string_char____std_allocator_std_variant_int__std_basic_string_char_____ { pub position : std___cpp2rust_hash_iterator_std_variant_int__std_basic_string_char____true_ , pub inserted : bool , pub node : std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_variant_int__std_basic_string_char_____std_variant_int__std_basic_string_char____std_allocator_std_variant_int__std_basic_string_char____ , }
impl std___cpp2rust_insert_return_std___cpp2rust_hash_iterator_std_variant_int__std_basic_string_char____true___std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_variant_int__std_basic_string_char_____std_variant_int__std_basic_string_char____std_allocator_std_variant_int__std_basic_string_char_____ { pub unsafe fn constructor_3(this: *mut Self, _a0: RvalueRef<std___cpp2rust_insert_return_std___cpp2rust_hash_iterator_std_variant_int__std_basic_string_char____true___std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_variant_int__std_basic_string_char_____std_variant_int__std_basic_string_char____std_allocator_std_variant_int__std_basic_string_char_____ >, ) { let _a0 =  _a0.as_ptr() as *mut std___cpp2rust_insert_return_std___cpp2rust_hash_iterator_std_variant_int__std_basic_string_char____true___std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_variant_int__std_basic_string_char_____std_variant_int__std_basic_string_char____std_allocator_std_variant_int__std_basic_string_char_____  ; (&raw mut (*this).position).write(( * _a0 ) . position ); (&raw mut (*this).inserted).write(( * _a0 ) . inserted ); std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_variant_int__std_basic_string_char_____std_variant_int__std_basic_string_char____std_allocator_std_variant_int__std_basic_string_char____::constructor_3(&raw mut (*this).node, RvalueRef::bind(& mut ( * _a0 ) . node )) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).node));
 } }); } pub unsafe fn constructor_1(this: *mut Self, ) { this.write(<Self as Default>::default()); } }
impl Default for std___cpp2rust_insert_return_std___cpp2rust_hash_iterator_std_variant_int__std_basic_string_char____true___std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_variant_int__std_basic_string_char_____std_variant_int__std_basic_string_char____std_allocator_std_variant_int__std_basic_string_char_____ { fn default() -> Self { unsafe { std___cpp2rust_insert_return_std___cpp2rust_hash_iterator_std_variant_int__std_basic_string_char____true___std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_variant_int__std_basic_string_char_____std_variant_int__std_basic_string_char____std_allocator_std_variant_int__std_basic_string_char_____ { position : <std___cpp2rust_hash_iterator_std_variant_int__std_basic_string_char____true_ >::default() , inserted : false , node : <std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_variant_int__std_basic_string_char_____std_variant_int__std_basic_string_char____std_allocator_std_variant_int__std_basic_string_char____ >::default() , } } } }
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
impl std___cpp2rust_hash_node_std_variant_int__std_basic_string_char___ {
    pub unsafe fn constructor_1_1(
        this: *mut Self,
        args: LvalueRef<Const<std_variant_int__std_basic_string_char__>>,
    ) {
        let args = args.as_ptr() as *const std_variant_int__std_basic_string_char__;
        (&raw mut (*this).__base).write(<std___cpp2rust_hash_link>::default());
        (&raw mut (*this).code).write(0_usize);
        std_variant_int__std_basic_string_char__::constructor_2(
            &raw mut (*this).value,
            LvalueRef::bind(args),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).value));
            }
        });
    }
}
impl std___cpp2rust_hash_node_std_variant_int__std_basic_string_char___ {
    pub unsafe fn constructor_1_2(
        this: *mut Self,
        args: LvalueRef<std_variant_int__std_basic_string_char__>,
    ) {
        let args = args.as_ptr() as *mut std_variant_int__std_basic_string_char__;
        (&raw mut (*this).__base).write(<std___cpp2rust_hash_link>::default());
        (&raw mut (*this).code).write(0_usize);
        std_variant_int__std_basic_string_char__::constructor_2(
            &raw mut (*this).value,
            LvalueRef::bind(args),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).value));
            }
        });
    }
}
impl std___cpp2rust_hash_node_std_variant_int__std_basic_string_char___ {
    pub unsafe fn constructor_1_3(
        this: *mut Self,
        args: RvalueRef<std_variant_int__std_basic_string_char__>,
    ) {
        let args = args.as_ptr() as *mut std_variant_int__std_basic_string_char__;
        (&raw mut (*this).__base).write(<std___cpp2rust_hash_link>::default());
        (&raw mut (*this).code).write(0_usize);
        std_variant_int__std_basic_string_char__::constructor_3(
            &raw mut (*this).value,
            RvalueRef::bind(args),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).value));
            }
        });
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct std___cpp2rust_hash_node_std_variant_int__std_basic_string_char___ {
    pub __base: std___cpp2rust_hash_link,
    pub code: usize,
    pub value: std_variant_int__std_basic_string_char__,
}
impl std___cpp2rust_hash_node_std_variant_int__std_basic_string_char___ {
    pub unsafe fn constructor_5(
        this: *mut Self,
        _a0: LvalueRef<Const<std___cpp2rust_hash_node_std_variant_int__std_basic_string_char___>>,
    ) {
        let _a0 = _a0.as_ptr()
            as *const std___cpp2rust_hash_node_std_variant_int__std_basic_string_char___;
        (&raw mut (*this).__base).write((*_a0).__base);
        (&raw mut (*this).code).write((*_a0).code);
        std_variant_int__std_basic_string_char__::constructor_2(
            &raw mut (*this).value,
            LvalueRef::bind(&(*_a0).value),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).value));
            }
        });
    }
    pub unsafe fn constructor_6(
        this: *mut Self,
        _a0: RvalueRef<std___cpp2rust_hash_node_std_variant_int__std_basic_string_char___>,
    ) {
        let _a0 =
            _a0.as_ptr() as *mut std___cpp2rust_hash_node_std_variant_int__std_basic_string_char___;
        (&raw mut (*this).__base).write((*_a0).__base);
        (&raw mut (*this).code).write((*_a0).code);
        std_variant_int__std_basic_string_char__::constructor_3(
            &raw mut (*this).value,
            RvalueRef::bind(&mut (*_a0).value),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).value));
            }
        });
    }
}
pub unsafe fn __cpp2rust_next_bucket_count_21(mut n: usize) -> usize {
    if (n) < (14_usize) {
        return (*std::cell::LazyCell::force_mut(&mut *&raw mut small_22))[n] as usize;
    }
    let mut count: usize = (::std::mem::size_of::<[u32; 239]>() as usize)
        .wrapping_div(::std::mem::size_of::<u32>() as usize);
    let mut first: usize = 0_usize;
    'loop_: while (count) > (0_usize) {
        let mut half: usize = (count).wrapping_div(2_usize);
        if ((*std::cell::LazyCell::force_mut(&mut *&raw mut primes_23))[(first).wrapping_add(half)]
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
        (*std::cell::LazyCell::force_mut(&mut *&raw mut primes_23))[first] as usize
    } else {
        (n) | (1_usize)
    };
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_hash_iterator_std_variant_int__std_basic_string_char____true_ {
    pub __link_: *mut std___cpp2rust_hash_link,
}
impl std___cpp2rust_hash_iterator_std_variant_int__std_basic_string_char____true_ {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn constructor_2(this: *mut Self, mut link: *mut std___cpp2rust_hash_link) {
        (&raw mut (*this).__link_).write(link);
    }
    pub unsafe fn operator_deref(
        this: LvalueRef<Const<Self>>,
    ) -> LvalueRef<Const<std_variant_int__std_basic_string_char__>> {
        let this = this.as_ptr()
            as *const std___cpp2rust_hash_iterator_std_variant_int__std_basic_string_char____true_;
        return LvalueRef::bind(
            &(*(derived_ptr!(
                (*this).__link_,
                std___cpp2rust_hash_node_std_variant_int__std_basic_string_char___,
                __base
            )
                as *mut std___cpp2rust_hash_node_std_variant_int__std_basic_string_char___))
                .value,
        );
    }
    pub unsafe fn operator_inc_6(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std___cpp2rust_hash_iterator_std_variant_int__std_basic_string_char____true_>
    {
        let this = this.as_ptr()
            as *mut std___cpp2rust_hash_iterator_std_variant_int__std_basic_string_char____true_;
        (*this).__link_ = (*(*this).__link_).next;
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn operator_post_inc_7(
        this: LvalueRef<Self>,
        mut _a0: i32,
    ) -> std___cpp2rust_hash_iterator_std_variant_int__std_basic_string_char____true_ {
        let this = this.as_ptr()
            as *mut std___cpp2rust_hash_iterator_std_variant_int__std_basic_string_char____true_;
        let mut old: std___cpp2rust_hash_iterator_std_variant_int__std_basic_string_char____true_ =
            *this;
        (*this).__link_ = (*(*this).__link_).next;
        return old;
    }
}
impl IteratorTraits
    for std___cpp2rust_hash_iterator_std_variant_int__std_basic_string_char____true_
{
    type DifferenceType = isize;
    type ValueType = std_variant_int__std_basic_string_char__;
    type Pointer = *const std_variant_int__std_basic_string_char__;
    type Reference = LvalueRef<Const<std_variant_int__std_basic_string_char__>>;
    type IteratorCategory = ForwardIteratorTag;
}
impl Default for std___cpp2rust_hash_iterator_std_variant_int__std_basic_string_char____true_ {
    fn default() -> Self {
        unsafe {
            std___cpp2rust_hash_iterator_std_variant_int__std_basic_string_char____true_ {
                __link_: std::ptr::null_mut(),
            }
        }
    }
}
pub unsafe fn operator_ne_24(
    a: LvalueRef<
        Const<std___cpp2rust_hash_iterator_std_variant_int__std_basic_string_char____true_>,
    >,
    b: LvalueRef<
        Const<std___cpp2rust_hash_iterator_std_variant_int__std_basic_string_char____true_>,
    >,
) -> bool {
    let a = a.as_ptr()
        as *const std___cpp2rust_hash_iterator_std_variant_int__std_basic_string_char____true_;
    let b = b.as_ptr()
        as *const std___cpp2rust_hash_iterator_std_variant_int__std_basic_string_char____true_;
    return ((*a).__link_) != ((*b).__link_);
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_hash_local_iterator_std_variant_int__std_basic_string_char____true_ {
    pub __base: std___cpp2rust_hash_iterator_std_variant_int__std_basic_string_char____true_,
    pub __bucket_: usize,
    pub __bucket_count_: usize,
}
impl std___cpp2rust_hash_local_iterator_std_variant_int__std_basic_string_char____true_ {}
impl IteratorTraits
    for std___cpp2rust_hash_local_iterator_std_variant_int__std_basic_string_char____true_
{
    type DifferenceType = isize;
    type ValueType = std_variant_int__std_basic_string_char__;
    type Pointer = *const std_variant_int__std_basic_string_char__;
    type Reference = LvalueRef<Const<std_variant_int__std_basic_string_char__>>;
    type IteratorCategory = ForwardIteratorTag;
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord)]
pub struct std___cpp2rust_hash_table_std_variant_int__std_basic_string_char____std_variant_int__std_basic_string_char____std___cpp2rust_key_of_set_std_variant_int__std_basic_string_char_____std_hash_std_variant_int__std_basic_string_char_____std_equal_to_std_variant_int__std_basic_string_char_____std_allocator_std_variant_int__std_basic_string_char_____true_
{
    head_: *mut std___cpp2rust_hash_link,
    buckets_: *mut *mut std___cpp2rust_hash_link,
    bucket_count_: usize,
    size_: usize,
    max_load_factor_: f32,
    next_resize_: usize,
    hash_: std_hash_std_variant_int__std_basic_string_char___,
    equal_: std_equal_to_std_variant_int__std_basic_string_char___,
    allocator_: CxxAllocator<std_variant_int__std_basic_string_char__>,
}
impl std___cpp2rust_hash_table_std_variant_int__std_basic_string_char____std_variant_int__std_basic_string_char____std___cpp2rust_key_of_set_std_variant_int__std_basic_string_char_____std_hash_std_variant_int__std_basic_string_char_____std_equal_to_std_variant_int__std_basic_string_char_____std_allocator_std_variant_int__std_basic_string_char_____true_ { pub unsafe fn constructor_9(this: *mut Self, values: ParameterObject<CxxInitializerList<std_variant_int__std_basic_string_char__> >, mut buckets: usize , hash: LvalueRef<Const<std_hash_std_variant_int__std_basic_string_char___ >>, equal: LvalueRef<Const<std_equal_to_std_variant_int__std_basic_string_char___ >>, allocator: LvalueRef<Const<CxxAllocator<std_variant_int__std_basic_string_char__> >>, ) { let values =  values.as_ptr() as *mut CxxInitializerList<std_variant_int__std_basic_string_char__>  ; let hash =  hash.as_ptr() as *const std_hash_std_variant_int__std_basic_string_char___  ; let equal =  equal.as_ptr() as *const std_equal_to_std_variant_int__std_basic_string_char___  ; let allocator =  allocator.as_ptr() as *const CxxAllocator<std_variant_int__std_basic_string_char__>  ; (&raw mut (*this).head_).write( Box::leak(Box::<std___cpp2rust_hash_link >::new(<std___cpp2rust_hash_link >::default() )) as *mut std___cpp2rust_hash_link   ); (&raw mut (*this).buckets_).write(std::ptr::null_mut() ); (&raw mut (*this).bucket_count_).write(0_usize ); (&raw mut (*this).size_).write(0_usize ); (&raw mut (*this).max_load_factor_).write(1_f32 ); (&raw mut (*this).next_resize_).write(0_usize ); (&raw mut (*this).hash_).write(  * hash   ); (&raw mut (*this).equal_).write(  * equal   ); (&raw mut (*this).allocator_).write(Default::default() ); let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).allocator_));
 } }); std___cpp2rust_hash_table_std_variant_int__std_basic_string_char____std_variant_int__std_basic_string_char____std___cpp2rust_key_of_set_std_variant_int__std_basic_string_char_____std_hash_std_variant_int__std_basic_string_char_____std_equal_to_std_variant_int__std_basic_string_char_____std_allocator_std_variant_int__std_basic_string_char_____true_::__reset ( LvalueRef::bind(this ) , 1_usize , ) ;
  { let _first: *const std_variant_int__std_basic_string_char__  = (  * values   ).begin() ; let _last: *const std_variant_int__std_basic_string_char__  = (  * values   ).end() ; std___cpp2rust_hash_table_std_variant_int__std_basic_string_char____std_variant_int__std_basic_string_char____std___cpp2rust_key_of_set_std_variant_int__std_basic_string_char_____std_hash_std_variant_int__std_basic_string_char_____std_equal_to_std_variant_int__std_basic_string_char_____std_allocator_std_variant_int__std_basic_string_char_____true_::__insert_all_80_const_class_std_variant_int__class_std_basic_string_char____ptr ( LvalueRef::bind(this ) , _first , _last , buckets , ) }   ;
} pub unsafe fn constructor_13(this: *mut Self, other: LvalueRef<Const<std___cpp2rust_hash_table_std_variant_int__std_basic_string_char____std_variant_int__std_basic_string_char____std___cpp2rust_key_of_set_std_variant_int__std_basic_string_char_____std_hash_std_variant_int__std_basic_string_char_____std_equal_to_std_variant_int__std_basic_string_char_____std_allocator_std_variant_int__std_basic_string_char_____true_ >>, ) { let other =  other.as_ptr() as *const std___cpp2rust_hash_table_std_variant_int__std_basic_string_char____std_variant_int__std_basic_string_char____std___cpp2rust_key_of_set_std_variant_int__std_basic_string_char_____std_hash_std_variant_int__std_basic_string_char_____std_equal_to_std_variant_int__std_basic_string_char_____std_allocator_std_variant_int__std_basic_string_char_____true_  ; (&raw mut (*this).head_).write( Box::leak(Box::<std___cpp2rust_hash_link >::new(<std___cpp2rust_hash_link >::default() )) as *mut std___cpp2rust_hash_link   ); (&raw mut (*this).buckets_).write(std::ptr::null_mut() ); (&raw mut (*this).bucket_count_).write(0_usize ); (&raw mut (*this).size_).write(0_usize ); (&raw mut (*this).max_load_factor_).write(1_f32 ); (&raw mut (*this).next_resize_).write(0_usize ); (&raw mut (*this).hash_).write(( * other ) . hash_ ); (&raw mut (*this).equal_).write(( * other ) . equal_ ); __cpp2rust_copied_9 ( &raw mut (*this).allocator_ , LvalueRef ::bind ( & ( * other ) . allocator_ ) , ) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).allocator_));
 } }); std___cpp2rust_hash_table_std_variant_int__std_basic_string_char____std_variant_int__std_basic_string_char____std___cpp2rust_key_of_set_std_variant_int__std_basic_string_char_____std_hash_std_variant_int__std_basic_string_char_____std_equal_to_std_variant_int__std_basic_string_char_____std_allocator_std_variant_int__std_basic_string_char_____true_::__copy_from ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
} pub unsafe fn constructor_15(this: *mut Self, other: RvalueRef<std___cpp2rust_hash_table_std_variant_int__std_basic_string_char____std_variant_int__std_basic_string_char____std___cpp2rust_key_of_set_std_variant_int__std_basic_string_char_____std_hash_std_variant_int__std_basic_string_char_____std_equal_to_std_variant_int__std_basic_string_char_____std_allocator_std_variant_int__std_basic_string_char_____true_ >, ) { let other =  other.as_ptr() as *mut std___cpp2rust_hash_table_std_variant_int__std_basic_string_char____std_variant_int__std_basic_string_char____std___cpp2rust_key_of_set_std_variant_int__std_basic_string_char_____std_hash_std_variant_int__std_basic_string_char_____std_equal_to_std_variant_int__std_basic_string_char_____std_allocator_std_variant_int__std_basic_string_char_____true_  ; (&raw mut (*this).head_).write(( * other ) . head_ ); (&raw mut (*this).buckets_).write(( * other ) . buckets_ ); (&raw mut (*this).bucket_count_).write(( * other ) . bucket_count_ ); (&raw mut (*this).size_).write(( * other ) . size_ ); (&raw mut (*this).max_load_factor_).write(( * other ) . max_load_factor_ ); (&raw mut (*this).next_resize_).write(( * other ) . next_resize_ ); (&raw mut (*this).hash_).write(( * other ) . hash_ ); (&raw mut (*this).equal_).write(( * other ) . equal_ ); (&raw mut (*this).allocator_).write(Default::default() ); let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).allocator_));
 } }); ( * other ) . head_ =  Box::leak(Box::<std___cpp2rust_hash_link >::new(<std___cpp2rust_hash_link >::default() )) as *mut std___cpp2rust_hash_link   ;
( * other ) . buckets_ = std::ptr::null_mut() ;
( * other ) . size_ = 0_usize ;
( * other ) . next_resize_ = 0_usize ;
std___cpp2rust_hash_table_std_variant_int__std_basic_string_char____std_variant_int__std_basic_string_char____std___cpp2rust_key_of_set_std_variant_int__std_basic_string_char_____std_hash_std_variant_int__std_basic_string_char_____std_equal_to_std_variant_int__std_basic_string_char_____std_allocator_std_variant_int__std_basic_string_char_____true_::__reset ( LvalueRef::bind(&raw mut ( * other ) ) , 1_usize , ) ;
} pub unsafe fn begin_21 ( this: LvalueRef<Self> , ) -> std___cpp2rust_hash_iterator_std_variant_int__std_basic_string_char____true_ { let this =  this.as_ptr() as *mut std___cpp2rust_hash_table_std_variant_int__std_basic_string_char____std_variant_int__std_basic_string_char____std___cpp2rust_key_of_set_std_variant_int__std_basic_string_char_____std_hash_std_variant_int__std_basic_string_char_____std_equal_to_std_variant_int__std_basic_string_char_____std_allocator_std_variant_int__std_basic_string_char_____true_  ; return { let mut __v: std___cpp2rust_hash_iterator_std_variant_int__std_basic_string_char____true_  = ZeroInitialization::zero_init(); std___cpp2rust_hash_iterator_std_variant_int__std_basic_string_char____true_::constructor_2(&raw mut __v, ( * ( * this ) . head_ ) . next ) ;
__v } ;
} pub unsafe fn end_24 ( this: LvalueRef<Self> , ) -> std___cpp2rust_hash_iterator_std_variant_int__std_basic_string_char____true_ { let this =  this.as_ptr() as *mut std___cpp2rust_hash_table_std_variant_int__std_basic_string_char____std_variant_int__std_basic_string_char____std___cpp2rust_key_of_set_std_variant_int__std_basic_string_char_____std_hash_std_variant_int__std_basic_string_char_____std_equal_to_std_variant_int__std_basic_string_char_____std_allocator_std_variant_int__std_basic_string_char_____true_  ; return { let mut __v: std___cpp2rust_hash_iterator_std_variant_int__std_basic_string_char____true_  = ZeroInitialization::zero_init(); std___cpp2rust_hash_iterator_std_variant_int__std_basic_string_char____true_::constructor_2(&raw mut __v, std::ptr::null_mut() ) ;
__v } ;
} pub unsafe fn size ( this: LvalueRef<Const<Self>> , ) -> usize { let this =  this.as_ptr() as *const std___cpp2rust_hash_table_std_variant_int__std_basic_string_char____std_variant_int__std_basic_string_char____std___cpp2rust_key_of_set_std_variant_int__std_basic_string_char_____std_hash_std_variant_int__std_basic_string_char_____std_equal_to_std_variant_int__std_basic_string_char_____std_allocator_std_variant_int__std_basic_string_char_____true_  ; return ( * this ) . size_ ;
} pub unsafe fn clear ( this: LvalueRef<Self> , ) { let _noexcept = ::libcc2rs::NoExcept::new(); let this =  this.as_ptr() as *mut std___cpp2rust_hash_table_std_variant_int__std_basic_string_char____std_variant_int__std_basic_string_char____std___cpp2rust_key_of_set_std_variant_int__std_basic_string_char_____std_hash_std_variant_int__std_basic_string_char_____std_equal_to_std_variant_int__std_basic_string_char_____std_allocator_std_variant_int__std_basic_string_char_____true_  ; std___cpp2rust_hash_table_std_variant_int__std_basic_string_char____std_variant_int__std_basic_string_char____std___cpp2rust_key_of_set_std_variant_int__std_basic_string_char_____std_hash_std_variant_int__std_basic_string_char_____std_equal_to_std_variant_int__std_basic_string_char_____std_allocator_std_variant_int__std_basic_string_char_____true_::__destroy ( LvalueRef::bind(this ) , ) ;
  { let _count: usize  = ( * this ) . bucket_count_ ; std___cpp2rust_hash_table_std_variant_int__std_basic_string_char____std_variant_int__std_basic_string_char____std___cpp2rust_key_of_set_std_variant_int__std_basic_string_char_____std_hash_std_variant_int__std_basic_string_char_____std_equal_to_std_variant_int__std_basic_string_char_____std_allocator_std_variant_int__std_basic_string_char_____true_::__reset ( LvalueRef::bind(this ) , _count , ) }   ;
} pub unsafe fn insert_41 ( this: LvalueRef<Self> , __return: *mut (std___cpp2rust_hash_iterator_std_variant_int__std_basic_string_char____true_, bool) , value: LvalueRef<Const<std_variant_int__std_basic_string_char__ >>, ) { let this =  this.as_ptr() as *mut std___cpp2rust_hash_table_std_variant_int__std_basic_string_char____std_variant_int__std_basic_string_char____std___cpp2rust_key_of_set_std_variant_int__std_basic_string_char_____std_hash_std_variant_int__std_basic_string_char_____std_equal_to_std_variant_int__std_basic_string_char_____std_allocator_std_variant_int__std_basic_string_char_____true_  ; let value =  value.as_ptr() as *const std_variant_int__std_basic_string_char__  ; { let mut code : usize = std___cpp2rust_variant_hash_true__int__std_basic_string_char__ :: operator_call ( LvalueRef::bind(&raw const (*(&raw const ( * this ) . hash_ . __base ).cast_mut().cast::<std___cpp2rust_variant_hash_true__int__std_basic_string_char__ >()) ) , LvalueRef ::bind (  (std___cpp2rust_key_of_set_std_variant_int__std_basic_string_char___::key ( LvalueRef ::bind ( value ) , ) ).as_ptr() as *const std_variant_int__std_basic_string_char__   ) , ) ;
;
;
{ let mut node : *mut std___cpp2rust_hash_node_std_variant_int__std_basic_string_char___ = std___cpp2rust_hash_table_std_variant_int__std_basic_string_char____std_variant_int__std_basic_string_char____std___cpp2rust_key_of_set_std_variant_int__std_basic_string_char_____std_hash_std_variant_int__std_basic_string_char_____std_equal_to_std_variant_int__std_basic_string_char_____std_allocator_std_variant_int__std_basic_string_char_____true_::__find_91_class_std_variant_int__class_std_basic_string_char___ ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind (  (std___cpp2rust_key_of_set_std_variant_int__std_basic_string_char___::key ( LvalueRef ::bind ( value ) , ) ).as_ptr() as *const std_variant_int__std_basic_string_char__   ) , code , ) ;
;
;
if ! ( node ).is_null() { __return .write ( ( { let mut __v: std___cpp2rust_hash_iterator_std_variant_int__std_basic_string_char____true_  = ZeroInitialization::zero_init(); std___cpp2rust_hash_iterator_std_variant_int__std_basic_string_char____true_::constructor_2(&raw mut __v,  base_ptr!(node , __base) as *mut std___cpp2rust_hash_link   ) ;
__v }  ,  false  ) ) ;
return ;
;
} } __return .write ( (   { let __object = this ; let _node: *mut std___cpp2rust_hash_node_std_variant_int__std_basic_string_char___  = std___cpp2rust_hash_table_std_variant_int__std_basic_string_char____std_variant_int__std_basic_string_char____std___cpp2rust_key_of_set_std_variant_int__std_basic_string_char_____std_hash_std_variant_int__std_basic_string_char_____std_equal_to_std_variant_int__std_basic_string_char_____std_allocator_std_variant_int__std_basic_string_char_____true_::__new_77_const_class_std_variant_int__class_std_basic_string_char____ref ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind ( value ) , ) ; std___cpp2rust_hash_table_std_variant_int__std_basic_string_char____std_variant_int__std_basic_string_char____std___cpp2rust_key_of_set_std_variant_int__std_basic_string_char_____std_hash_std_variant_int__std_basic_string_char_____std_equal_to_std_variant_int__std_basic_string_char_____std_allocator_std_variant_int__std_basic_string_char_____true_::__attach ( LvalueRef::bind(__object) , _node , code , std::ptr::null_mut() , ) }    ,  true  ) ) ;
return ;
;
} panic!("ub: non-void function does not return a value") } unsafe fn __delete ( this: LvalueRef<Const<Self>> , mut node : *mut std___cpp2rust_hash_node_std_variant_int__std_basic_string_char___ , ) { let this =  this.as_ptr() as *const std___cpp2rust_hash_table_std_variant_int__std_basic_string_char____std_variant_int__std_basic_string_char____std___cpp2rust_key_of_set_std_variant_int__std_basic_string_char_____std_hash_std_variant_int__std_basic_string_char_____std_equal_to_std_variant_int__std_basic_string_char_____std_allocator_std_variant_int__std_basic_string_char_____true_  ; __cpp2rust_delete_8 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , node , ) ;
} unsafe fn __swap ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_hash_table_std_variant_int__std_basic_string_char____std_variant_int__std_basic_string_char____std___cpp2rust_key_of_set_std_variant_int__std_basic_string_char_____std_hash_std_variant_int__std_basic_string_char_____std_equal_to_std_variant_int__std_basic_string_char_____std_allocator_std_variant_int__std_basic_string_char_____true_ >, ) { let this =  this.as_ptr() as *mut std___cpp2rust_hash_table_std_variant_int__std_basic_string_char____std_variant_int__std_basic_string_char____std___cpp2rust_key_of_set_std_variant_int__std_basic_string_char_____std_hash_std_variant_int__std_basic_string_char_____std_equal_to_std_variant_int__std_basic_string_char_____std_allocator_std_variant_int__std_basic_string_char_____true_  ; let other =  other.as_ptr() as *mut std___cpp2rust_hash_table_std_variant_int__std_basic_string_char____std_variant_int__std_basic_string_char____std___cpp2rust_key_of_set_std_variant_int__std_basic_string_char_____std_hash_std_variant_int__std_basic_string_char_____std_equal_to_std_variant_int__std_basic_string_char_____std_allocator_std_variant_int__std_basic_string_char_____true_  ; swap((& mut ( * this ) . head_ ).bind_lvalue(), (& mut ( * other ) . head_ ).bind_lvalue()) ;
swap((& mut ( * this ) . buckets_ ).bind_lvalue(), (& mut ( * other ) . buckets_ ).bind_lvalue()) ;
swap(((& mut ( * this ) . bucket_count_  as *mut usize).cast::<u64>()).bind_lvalue(), ((& mut ( * other ) . bucket_count_  as *mut usize).cast::<u64>()).bind_lvalue()) ;
swap(((& mut ( * this ) . size_  as *mut usize).cast::<u64>()).bind_lvalue(), ((& mut ( * other ) . size_  as *mut usize).cast::<u64>()).bind_lvalue()) ;
swap((& mut ( * this ) . max_load_factor_ ).bind_lvalue(), (& mut ( * other ) . max_load_factor_ ).bind_lvalue()) ;
swap(((& mut ( * this ) . next_resize_  as *mut usize).cast::<u64>()).bind_lvalue(), ((& mut ( * other ) . next_resize_  as *mut usize).cast::<u64>()).bind_lvalue()) ;
swap((& mut ( * this ) . hash_ ).bind_lvalue(), (& mut ( * other ) . hash_ ).bind_lvalue()) ;
swap((& mut ( * this ) . equal_ ).bind_lvalue(), (& mut ( * other ) . equal_ ).bind_lvalue()) ;
} unsafe fn __take ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_hash_table_std_variant_int__std_basic_string_char____std_variant_int__std_basic_string_char____std___cpp2rust_key_of_set_std_variant_int__std_basic_string_char_____std_hash_std_variant_int__std_basic_string_char_____std_equal_to_std_variant_int__std_basic_string_char_____std_allocator_std_variant_int__std_basic_string_char_____true_ >, ) { let this =  this.as_ptr() as *mut std___cpp2rust_hash_table_std_variant_int__std_basic_string_char____std_variant_int__std_basic_string_char____std___cpp2rust_key_of_set_std_variant_int__std_basic_string_char_____std_hash_std_variant_int__std_basic_string_char_____std_equal_to_std_variant_int__std_basic_string_char_____std_allocator_std_variant_int__std_basic_string_char_____true_  ; let other =  other.as_ptr() as *mut std___cpp2rust_hash_table_std_variant_int__std_basic_string_char____std_variant_int__std_basic_string_char____std___cpp2rust_key_of_set_std_variant_int__std_basic_string_char_____std_hash_std_variant_int__std_basic_string_char_____std_equal_to_std_variant_int__std_basic_string_char_____std_allocator_std_variant_int__std_basic_string_char_____true_  ; if   { let _a: *const CxxAllocator<std_variant_int__std_basic_string_char__>  = & ( * this ) . allocator_ ; let _b: *const CxxAllocator<std_variant_int__std_basic_string_char__>  = & ( * other ) . allocator_ ; __cpp2rust_same_allocator_10 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( _b ) , ) }   { std___cpp2rust_hash_table_std_variant_int__std_basic_string_char____std_variant_int__std_basic_string_char____std___cpp2rust_key_of_set_std_variant_int__std_basic_string_char_____std_hash_std_variant_int__std_basic_string_char_____std_equal_to_std_variant_int__std_basic_string_char_____std_allocator_std_variant_int__std_basic_string_char_____true_::__swap ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
} else { { let mut position : std___cpp2rust_hash_iterator_std_variant_int__std_basic_string_char____true_ = std___cpp2rust_hash_table_std_variant_int__std_basic_string_char____std_variant_int__std_basic_string_char____std___cpp2rust_key_of_set_std_variant_int__std_basic_string_char_____std_hash_std_variant_int__std_basic_string_char_____std_equal_to_std_variant_int__std_basic_string_char_____std_allocator_std_variant_int__std_basic_string_char_____true_::begin_21 ( LvalueRef::bind(&raw mut ( * other ) ) , ) ;
;
;
'loop_: while { temporary!(__tmp_8: std___cpp2rust_hash_iterator_std_variant_int__std_basic_string_char____true_ = ZeroInitialization::zero_init());  { let _a: *const std___cpp2rust_hash_iterator_std_variant_int__std_basic_string_char____true_  = & position ; temporary!(__tmp_8 = std___cpp2rust_hash_table_std_variant_int__std_basic_string_char____std_variant_int__std_basic_string_char____std___cpp2rust_key_of_set_std_variant_int__std_basic_string_char_____std_hash_std_variant_int__std_basic_string_char_____std_equal_to_std_variant_int__std_basic_string_char_____std_allocator_std_variant_int__std_basic_string_char_____true_::end_24 ( LvalueRef::bind(&raw mut ( * other ) ) , ) ); operator_ne_24 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( & mut __tmp_8 ) , ) }   } { 'for_body: { { let mut __v: (std___cpp2rust_hash_iterator_std_variant_int__std_basic_string_char____true_, bool)  = ZeroInitialization::zero_init();   { let __object = this ; let _node: *mut std___cpp2rust_hash_node_std_variant_int__std_basic_string_char___  = std___cpp2rust_hash_table_std_variant_int__std_basic_string_char____std_variant_int__std_basic_string_char____std___cpp2rust_key_of_set_std_variant_int__std_basic_string_char_____std_hash_std_variant_int__std_basic_string_char_____std_equal_to_std_variant_int__std_basic_string_char_____std_allocator_std_variant_int__std_basic_string_char_____true_::__new_77_class_std_variant_int__class_std_basic_string_char___ ( LvalueRef::bind(( this ) .cast_const() ) , RvalueRef ::bind ( & mut ( * (&raw const ( * ((std___cpp2rust_hash_iterator_std_variant_int__std_basic_string_char____true_ :: operator_deref ( LvalueRef::bind(&raw const position ) , ) ).as_ptr() as *const std_variant_int__std_basic_string_char__ ) )  as *mut std_variant_int__std_basic_string_char__) ) ) , ) ; std___cpp2rust_hash_table_std_variant_int__std_basic_string_char____std_variant_int__std_basic_string_char____std___cpp2rust_key_of_set_std_variant_int__std_basic_string_char_____std_hash_std_variant_int__std_basic_string_char_____std_equal_to_std_variant_int__std_basic_string_char_____std_allocator_std_variant_int__std_basic_string_char_____true_::__insert_node ( LvalueRef::bind(__object) , &raw mut __v , _node , ) }   ;
} ;
} std___cpp2rust_hash_iterator_std_variant_int__std_basic_string_char____true_ :: operator_inc_6 ( LvalueRef::bind(&raw mut position ) , ) ;
} } std___cpp2rust_hash_table_std_variant_int__std_basic_string_char____std_variant_int__std_basic_string_char____std___cpp2rust_key_of_set_std_variant_int__std_basic_string_char_____std_hash_std_variant_int__std_basic_string_char_____std_equal_to_std_variant_int__std_basic_string_char_____std_allocator_std_variant_int__std_basic_string_char_____true_::clear ( LvalueRef::bind(&raw mut ( * other ) ) , ) ;
} } unsafe fn __key ( mut link : *const std___cpp2rust_hash_link , ) -> LvalueRef<Const<std_variant_int__std_basic_string_char__ >> { return LvalueRef ::bind (  (std___cpp2rust_key_of_set_std_variant_int__std_basic_string_char___::key ( LvalueRef ::bind ( & ( * (derived_ptr!(link , std___cpp2rust_hash_node_std_variant_int__std_basic_string_char___, __base) as *const std___cpp2rust_hash_node_std_variant_int__std_basic_string_char___ ) ) . value ) , ) ).as_ptr() as *const std_variant_int__std_basic_string_char__   ) ;
} unsafe fn __bucket ( this: LvalueRef<Const<Self>> , mut link : *const std___cpp2rust_hash_link , ) -> usize { let this =  this.as_ptr() as *const std___cpp2rust_hash_table_std_variant_int__std_basic_string_char____std_variant_int__std_basic_string_char____std___cpp2rust_key_of_set_std_variant_int__std_basic_string_char_____std_hash_std_variant_int__std_basic_string_char_____std_equal_to_std_variant_int__std_basic_string_char_____std_allocator_std_variant_int__std_basic_string_char_____true_  ; return ( ( * (derived_ptr!(link , std___cpp2rust_hash_node_std_variant_int__std_basic_string_char___, __base) as *const std___cpp2rust_hash_node_std_variant_int__std_basic_string_char___ ) ) . code ) . wrapping_rem ( ( * this ) . bucket_count_ ) ;
} unsafe fn __next_bucket_count ( this: LvalueRef<Self> , mut n : usize , ) -> usize { let this =  this.as_ptr() as *mut std___cpp2rust_hash_table_std_variant_int__std_basic_string_char____std_variant_int__std_basic_string_char____std___cpp2rust_key_of_set_std_variant_int__std_basic_string_char_____std_hash_std_variant_int__std_basic_string_char_____std_equal_to_std_variant_int__std_basic_string_char_____std_allocator_std_variant_int__std_basic_string_char_____true_  ; let mut count : usize = __cpp2rust_next_bucket_count_21 ( n , ) ;
;
;
if   ( n ) != ( 0_usize )   { ( * this ) . next_resize_ =   (   (   count as f64   ) * (   ( * this ) . max_load_factor_ as f64   )   ) as usize   ;
} return count ;
} unsafe fn __grow ( this: LvalueRef<Self> , mut n : usize , ) { let this =  this.as_ptr() as *mut std___cpp2rust_hash_table_std_variant_int__std_basic_string_char____std_variant_int__std_basic_string_char____std___cpp2rust_key_of_set_std_variant_int__std_basic_string_char_____std_hash_std_variant_int__std_basic_string_char_____std_equal_to_std_variant_int__std_basic_string_char_____std_allocator_std_variant_int__std_basic_string_char_____true_  ; if   ( ( ( * this ) . size_ ) . wrapping_add ( n ) ) <= ( ( * this ) . next_resize_ )   { ;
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
} ( { let __object = this ; let _count: usize  = std___cpp2rust_hash_table_std_variant_int__std_basic_string_char____std_variant_int__std_basic_string_char____std___cpp2rust_key_of_set_std_variant_int__std_basic_string_char_____std_hash_std_variant_int__std_basic_string_char_____std_equal_to_std_variant_int__std_basic_string_char_____std_allocator_std_variant_int__std_basic_string_char_____true_::__next_bucket_count ( LvalueRef::bind(this ) , count , ) ; std___cpp2rust_hash_table_std_variant_int__std_basic_string_char____std_variant_int__std_basic_string_char____std___cpp2rust_key_of_set_std_variant_int__std_basic_string_char_____std_hash_std_variant_int__std_basic_string_char_____std_equal_to_std_variant_int__std_basic_string_char_____std_allocator_std_variant_int__std_basic_string_char_____true_::__rehash ( LvalueRef::bind(__object) , _count , ) } ) ;
} else { ( * this ) . next_resize_ =   (   (   ( * this ) . bucket_count_ as f64   ) * (   ( * this ) . max_load_factor_ as f64   )   ) as usize   ;
} } unsafe fn __attach ( this: LvalueRef<Self> , mut node : *mut std___cpp2rust_hash_node_std_variant_int__std_basic_string_char___ , mut code : usize , mut hint : *mut std___cpp2rust_hash_link , ) -> std___cpp2rust_hash_iterator_std_variant_int__std_basic_string_char____true_ { let this =  this.as_ptr() as *mut std___cpp2rust_hash_table_std_variant_int__std_basic_string_char____std_variant_int__std_basic_string_char____std___cpp2rust_key_of_set_std_variant_int__std_basic_string_char_____std_hash_std_variant_int__std_basic_string_char_____std_equal_to_std_variant_int__std_basic_string_char_____std_allocator_std_variant_int__std_basic_string_char_____true_  ; { std___cpp2rust_hash_table_std_variant_int__std_basic_string_char____std_variant_int__std_basic_string_char____std___cpp2rust_key_of_set_std_variant_int__std_basic_string_char_____std_hash_std_variant_int__std_basic_string_char_____std_equal_to_std_variant_int__std_basic_string_char_____std_allocator_std_variant_int__std_basic_string_char_____true_::__grow ( LvalueRef::bind(this ) , 1_usize , ) ;
( * node ) . code = code ;
  { let _bucket: usize  = ( code ) . wrapping_rem ( ( * this ) . bucket_count_ ) ; std___cpp2rust_hash_table_std_variant_int__std_basic_string_char____std_variant_int__std_basic_string_char____std___cpp2rust_key_of_set_std_variant_int__std_basic_string_char_____std_hash_std_variant_int__std_basic_string_char_____std_equal_to_std_variant_int__std_basic_string_char_____std_allocator_std_variant_int__std_basic_string_char_____true_::__link_first ( LvalueRef::bind(this ) ,  base_ptr!(node , __base) as *mut std___cpp2rust_hash_link   , _bucket , ) }   ;
} ( * this ) . size_ .prefix_inc() ;
return { let mut __v: std___cpp2rust_hash_iterator_std_variant_int__std_basic_string_char____true_  = ZeroInitialization::zero_init(); std___cpp2rust_hash_iterator_std_variant_int__std_basic_string_char____true_::constructor_2(&raw mut __v,  base_ptr!(node , __base) as *mut std___cpp2rust_hash_link   ) ;
__v } ;
} unsafe fn __link_first ( this: LvalueRef<Self> , mut link : *mut std___cpp2rust_hash_link , mut bucket : usize , ) { let this =  this.as_ptr() as *mut std___cpp2rust_hash_table_std_variant_int__std_basic_string_char____std_variant_int__std_basic_string_char____std___cpp2rust_key_of_set_std_variant_int__std_basic_string_char_____std_hash_std_variant_int__std_basic_string_char_____std_equal_to_std_variant_int__std_basic_string_char_____std_allocator_std_variant_int__std_basic_string_char_____true_  ; if ! ( (   * ( * this ) . buckets_ . offset ( ( bucket ) as isize )   ).is_null() ) { ( * link ) . next = ( * ( * ( * this ) . buckets_ . offset ( ( bucket ) as isize ) ) ) . next ;
( * ( * ( * this ) . buckets_ . offset ( ( bucket ) as isize ) ) ) . next = link ;
;
return ;
;
} ( * link ) . next = ( * ( * this ) . head_ ) . next ;
( * ( * this ) . head_ ) . next = link ;
if ! ( ( ( * link ) . next ).is_null() ) { ( * ( * this ) . buckets_ . offset ( ( std___cpp2rust_hash_table_std_variant_int__std_basic_string_char____std_variant_int__std_basic_string_char____std___cpp2rust_key_of_set_std_variant_int__std_basic_string_char_____std_hash_std_variant_int__std_basic_string_char_____std_equal_to_std_variant_int__std_basic_string_char_____std_allocator_std_variant_int__std_basic_string_char_____true_::__bucket ( LvalueRef::bind(( this ) .cast_const() ) , ( ( * link ) . next ) .cast_const() , ) ) as isize ) ) = link ;
} ( * ( * this ) . buckets_ . offset ( ( bucket ) as isize ) ) = ( * this ) . head_ ;
} unsafe fn __insert_node ( this: LvalueRef<Self> , __return: *mut (std___cpp2rust_hash_iterator_std_variant_int__std_basic_string_char____true_, bool) , mut node : *mut std___cpp2rust_hash_node_std_variant_int__std_basic_string_char___ , ) { let this =  this.as_ptr() as *mut std___cpp2rust_hash_table_std_variant_int__std_basic_string_char____std_variant_int__std_basic_string_char____std___cpp2rust_key_of_set_std_variant_int__std_basic_string_char_____std_hash_std_variant_int__std_basic_string_char_____std_equal_to_std_variant_int__std_basic_string_char_____std_allocator_std_variant_int__std_basic_string_char_____true_  ; let mut code : usize = std___cpp2rust_variant_hash_true__int__std_basic_string_char__ :: operator_call ( LvalueRef::bind(&raw const (*(&raw const ( * this ) . hash_ . __base ).cast_mut().cast::<std___cpp2rust_variant_hash_true__int__std_basic_string_char__ >()) ) , LvalueRef ::bind (  (std___cpp2rust_key_of_set_std_variant_int__std_basic_string_char___::key ( LvalueRef ::bind ( & ( * node ) . value ) , ) ).as_ptr() as *const std_variant_int__std_basic_string_char__   ) , ) ;
;
;
{ { let mut found : *mut std___cpp2rust_hash_node_std_variant_int__std_basic_string_char___ = std___cpp2rust_hash_table_std_variant_int__std_basic_string_char____std_variant_int__std_basic_string_char____std___cpp2rust_key_of_set_std_variant_int__std_basic_string_char_____std_hash_std_variant_int__std_basic_string_char_____std_equal_to_std_variant_int__std_basic_string_char_____std_allocator_std_variant_int__std_basic_string_char_____true_::__find_91_class_std_variant_int__class_std_basic_string_char___ ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind (  (std___cpp2rust_key_of_set_std_variant_int__std_basic_string_char___::key ( LvalueRef ::bind ( & ( * node ) . value ) , ) ).as_ptr() as *const std_variant_int__std_basic_string_char__   ) , code , ) ;
;
;
if ! ( found ).is_null() { std___cpp2rust_hash_table_std_variant_int__std_basic_string_char____std_variant_int__std_basic_string_char____std___cpp2rust_key_of_set_std_variant_int__std_basic_string_char_____std_hash_std_variant_int__std_basic_string_char_____std_equal_to_std_variant_int__std_basic_string_char_____std_allocator_std_variant_int__std_basic_string_char_____true_::__delete ( LvalueRef::bind(( this ) .cast_const() ) , node , ) ;
__return .write ( ( { let mut __v: std___cpp2rust_hash_iterator_std_variant_int__std_basic_string_char____true_  = ZeroInitialization::zero_init(); std___cpp2rust_hash_iterator_std_variant_int__std_basic_string_char____true_::constructor_2(&raw mut __v,  base_ptr!(found , __base) as *mut std___cpp2rust_hash_link   ) ;
__v }  ,  false  ) ) ;
return ;
;
} } __return .write ( ( std___cpp2rust_hash_table_std_variant_int__std_basic_string_char____std_variant_int__std_basic_string_char____std___cpp2rust_key_of_set_std_variant_int__std_basic_string_char_____std_hash_std_variant_int__std_basic_string_char_____std_equal_to_std_variant_int__std_basic_string_char_____std_allocator_std_variant_int__std_basic_string_char_____true_::__attach ( LvalueRef::bind(this ) , node , code , std::ptr::null_mut() , )  ,  true  ) ) ;
return ;
;
} panic!("ub: non-void function does not return a value") } unsafe fn __rehash ( this: LvalueRef<Self> , mut count : usize , ) { let this =  this.as_ptr() as *mut std___cpp2rust_hash_table_std_variant_int__std_basic_string_char____std_variant_int__std_basic_string_char____std___cpp2rust_key_of_set_std_variant_int__std_basic_string_char_____std_hash_std_variant_int__std_basic_string_char_____std_equal_to_std_variant_int__std_basic_string_char_____std_allocator_std_variant_int__std_basic_string_char_____true_  ; let mut link : *mut std___cpp2rust_hash_link = ( * ( * this ) . head_ ) . next ;
;
;
( * ( * this ) . head_ ) . next = std::ptr::null_mut() ;
std___cpp2rust_hash_table_std_variant_int__std_basic_string_char____std_variant_int__std_basic_string_char____std___cpp2rust_key_of_set_std_variant_int__std_basic_string_char_____std_hash_std_variant_int__std_basic_string_char_____std_equal_to_std_variant_int__std_basic_string_char_____std_allocator_std_variant_int__std_basic_string_char_____true_::__reset_buckets ( LvalueRef::bind(this ) , count , ) ;
let mut previous : *mut std___cpp2rust_hash_link = std::ptr::null_mut() ;
;
;
let mut previous_bucket : usize = 0_usize ;
;
;
'loop_: while ! ( ( link ).is_null() ) { let mut next : *mut std___cpp2rust_hash_link = ( * link ) . next ;
;
;
let mut bucket : usize = std___cpp2rust_hash_table_std_variant_int__std_basic_string_char____std_variant_int__std_basic_string_char____std___cpp2rust_key_of_set_std_variant_int__std_basic_string_char_____std_hash_std_variant_int__std_basic_string_char_____std_equal_to_std_variant_int__std_basic_string_char_____std_allocator_std_variant_int__std_basic_string_char_____true_::__bucket ( LvalueRef::bind(( this ) .cast_const() ) , ( link ) .cast_const() , ) ;
;
;
{ std___cpp2rust_hash_table_std_variant_int__std_basic_string_char____std_variant_int__std_basic_string_char____std___cpp2rust_key_of_set_std_variant_int__std_basic_string_char_____std_hash_std_variant_int__std_basic_string_char_____std_equal_to_std_variant_int__std_basic_string_char_____std_allocator_std_variant_int__std_basic_string_char_____true_::__link_first ( LvalueRef::bind(this ) , link , bucket , ) ;
} previous = link ;
previous_bucket = bucket ;
link = next ;
} } unsafe fn __reset_buckets ( this: LvalueRef<Self> , mut count : usize , ) { let this =  this.as_ptr() as *mut std___cpp2rust_hash_table_std_variant_int__std_basic_string_char____std_variant_int__std_basic_string_char____std___cpp2rust_key_of_set_std_variant_int__std_basic_string_char_____std_hash_std_variant_int__std_basic_string_char_____std_equal_to_std_variant_int__std_basic_string_char_____std_allocator_std_variant_int__std_basic_string_char_____true_  ; if (   ( count ) != ( ( * this ) . bucket_count_ )   ) || ( ( ( * this ) . buckets_ ).is_null() ) { { let __p = ( * this ) . buckets_ ;
if !__p.is_null() { ::std::mem::drop(Box::from_raw(
          ::std::slice::from_raw_parts_mut(__p,
            libcc2rs::malloc_usable_size(__p as *mut ::libc::c_void) /
            ::std::mem::size_of::<*mut std___cpp2rust_hash_link >()))) } } ;
( * this ) . buckets_ = Box::leak((0..checked_array_size_25 ( count , ) ).map(|_| std::ptr::null_mut()).collect::<Box<[*mut std___cpp2rust_hash_link ]>>()) .as_mut_ptr() ;
( * this ) . bucket_count_ = count ;
} { let mut i : usize = 0_usize ;
;
;
'loop_: while   ( i ) < ( count )   { 'for_body: { ( * ( * this ) . buckets_ . offset ( ( i ) as isize ) ) = std::ptr::null_mut() ;
} i .prefix_inc() ;
} } } unsafe fn __reset ( this: LvalueRef<Self> , mut count : usize , ) { let this =  this.as_ptr() as *mut std___cpp2rust_hash_table_std_variant_int__std_basic_string_char____std_variant_int__std_basic_string_char____std___cpp2rust_key_of_set_std_variant_int__std_basic_string_char_____std_hash_std_variant_int__std_basic_string_char_____std_equal_to_std_variant_int__std_basic_string_char_____std_allocator_std_variant_int__std_basic_string_char_____true_  ; ( * ( * this ) . head_ ) . next = std::ptr::null_mut() ;
( * this ) . size_ = 0_usize ;
std___cpp2rust_hash_table_std_variant_int__std_basic_string_char____std_variant_int__std_basic_string_char____std___cpp2rust_key_of_set_std_variant_int__std_basic_string_char_____std_hash_std_variant_int__std_basic_string_char_____std_equal_to_std_variant_int__std_basic_string_char_____std_allocator_std_variant_int__std_basic_string_char_____true_::__reset_buckets ( LvalueRef::bind(this ) , count , ) ;
} unsafe fn __destroy ( this: LvalueRef<Self> , ) { let this =  this.as_ptr() as *mut std___cpp2rust_hash_table_std_variant_int__std_basic_string_char____std_variant_int__std_basic_string_char____std___cpp2rust_key_of_set_std_variant_int__std_basic_string_char_____std_hash_std_variant_int__std_basic_string_char_____std_equal_to_std_variant_int__std_basic_string_char_____std_allocator_std_variant_int__std_basic_string_char_____true_  ; let mut link : *mut std___cpp2rust_hash_link = ( * ( * this ) . head_ ) . next ;
;
;
'loop_: while ! ( ( link ).is_null() ) { let mut next : *mut std___cpp2rust_hash_link = ( * link ) . next ;
;
;
std___cpp2rust_hash_table_std_variant_int__std_basic_string_char____std_variant_int__std_basic_string_char____std___cpp2rust_key_of_set_std_variant_int__std_basic_string_char_____std_hash_std_variant_int__std_basic_string_char_____std_equal_to_std_variant_int__std_basic_string_char_____std_allocator_std_variant_int__std_basic_string_char_____true_::__delete ( LvalueRef::bind(( this ) .cast_const() ) ,  derived_ptr!(link , std___cpp2rust_hash_node_std_variant_int__std_basic_string_char___, __base) as *mut std___cpp2rust_hash_node_std_variant_int__std_basic_string_char___   , ) ;
link = next ;
} ( * ( * this ) . head_ ) . next = std::ptr::null_mut() ;
} unsafe fn __copy_from ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_hash_table_std_variant_int__std_basic_string_char____std_variant_int__std_basic_string_char____std___cpp2rust_key_of_set_std_variant_int__std_basic_string_char_____std_hash_std_variant_int__std_basic_string_char_____std_equal_to_std_variant_int__std_basic_string_char_____std_allocator_std_variant_int__std_basic_string_char_____true_ >>, ) { let this =  this.as_ptr() as *mut std___cpp2rust_hash_table_std_variant_int__std_basic_string_char____std_variant_int__std_basic_string_char____std___cpp2rust_key_of_set_std_variant_int__std_basic_string_char_____std_hash_std_variant_int__std_basic_string_char_____std_equal_to_std_variant_int__std_basic_string_char_____std_allocator_std_variant_int__std_basic_string_char_____true_  ; let other =  other.as_ptr() as *const std___cpp2rust_hash_table_std_variant_int__std_basic_string_char____std_variant_int__std_basic_string_char____std___cpp2rust_key_of_set_std_variant_int__std_basic_string_char_____std_hash_std_variant_int__std_basic_string_char_____std_equal_to_std_variant_int__std_basic_string_char_____std_allocator_std_variant_int__std_basic_string_char_____true_  ; std___cpp2rust_hash_table_std_variant_int__std_basic_string_char____std_variant_int__std_basic_string_char____std___cpp2rust_key_of_set_std_variant_int__std_basic_string_char_____std_hash_std_variant_int__std_basic_string_char_____std_equal_to_std_variant_int__std_basic_string_char_____std_allocator_std_variant_int__std_basic_string_char_____true_::__reset ( LvalueRef::bind(this ) , ( * other ) . bucket_count_ , ) ;
let mut last : *mut std___cpp2rust_hash_link = ( * this ) . head_ ;
;
;
{ let mut link : *mut std___cpp2rust_hash_link = ( * ( * other ) . head_ ) . next ;
;
;
'loop_: while ! ( ( link ).is_null() ) { 'for_body: { let mut node : *mut std___cpp2rust_hash_node_std_variant_int__std_basic_string_char___ = std___cpp2rust_hash_table_std_variant_int__std_basic_string_char____std_variant_int__std_basic_string_char____std___cpp2rust_key_of_set_std_variant_int__std_basic_string_char_____std_hash_std_variant_int__std_basic_string_char_____std_equal_to_std_variant_int__std_basic_string_char_____std_allocator_std_variant_int__std_basic_string_char_____true_::__new_77_class_std_variant_int__class_std_basic_string_char____ref ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind ( & mut ( * (derived_ptr!(link , std___cpp2rust_hash_node_std_variant_int__std_basic_string_char___, __base) as *mut std___cpp2rust_hash_node_std_variant_int__std_basic_string_char___ ) ) . value ) , ) ;
;
;
( * node ) . code = ( * (derived_ptr!(link , std___cpp2rust_hash_node_std_variant_int__std_basic_string_char___, __base) as *mut std___cpp2rust_hash_node_std_variant_int__std_basic_string_char___ ) ) . code ;
( * last ) . next =  base_ptr!(node , __base) as *mut std___cpp2rust_hash_link   ;
let mut bucket : usize = std___cpp2rust_hash_table_std_variant_int__std_basic_string_char____std_variant_int__std_basic_string_char____std___cpp2rust_key_of_set_std_variant_int__std_basic_string_char_____std_hash_std_variant_int__std_basic_string_char_____std_equal_to_std_variant_int__std_basic_string_char_____std_allocator_std_variant_int__std_basic_string_char_____true_::__bucket ( LvalueRef::bind(( this ) .cast_const() ) ,  base_ptr!(node , __base) as *const std___cpp2rust_hash_link   , ) ;
;
;
if (   * ( * this ) . buckets_ . offset ( ( bucket ) as isize )   ).is_null() { ( * ( * this ) . buckets_ . offset ( ( bucket ) as isize ) ) = last ;
} last =  base_ptr!(node , __base) as *mut std___cpp2rust_hash_link   ;
} link = ( * link ) . next ;
} } ( * this ) . size_ = ( * other ) . size_ ;
( * this ) . max_load_factor_ = ( * other ) . max_load_factor_ ;
( * this ) . next_resize_ = ( * other ) . next_resize_ ;
} unsafe fn __new_77_const_class_std_variant_int__class_std_basic_string_char____ref ( this: LvalueRef<Const<Self>> , args: LvalueRef<Const<std_variant_int__std_basic_string_char__ >>, ) -> *mut std___cpp2rust_hash_node_std_variant_int__std_basic_string_char___ { let this =  this.as_ptr() as *const std___cpp2rust_hash_table_std_variant_int__std_basic_string_char____std_variant_int__std_basic_string_char____std___cpp2rust_key_of_set_std_variant_int__std_basic_string_char_____std_hash_std_variant_int__std_basic_string_char_____std_equal_to_std_variant_int__std_basic_string_char_____std_allocator_std_variant_int__std_basic_string_char_____true_  ; let args =  args.as_ptr() as *const std_variant_int__std_basic_string_char__  ; return __cpp2rust_new_node_5 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , LvalueRef ::bind ( args ) , ) ;
} unsafe fn __new_77_class_std_variant_int__class_std_basic_string_char____ref ( this: LvalueRef<Const<Self>> , args: LvalueRef<std_variant_int__std_basic_string_char__ >, ) -> *mut std___cpp2rust_hash_node_std_variant_int__std_basic_string_char___ { let this =  this.as_ptr() as *const std___cpp2rust_hash_table_std_variant_int__std_basic_string_char____std_variant_int__std_basic_string_char____std___cpp2rust_key_of_set_std_variant_int__std_basic_string_char_____std_hash_std_variant_int__std_basic_string_char_____std_equal_to_std_variant_int__std_basic_string_char_____std_allocator_std_variant_int__std_basic_string_char_____true_  ; let args =  args.as_ptr() as *mut std_variant_int__std_basic_string_char__  ; return __cpp2rust_new_node_6 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , LvalueRef ::bind ( args ) , ) ;
} unsafe fn __new_77_class_std_variant_int__class_std_basic_string_char___ ( this: LvalueRef<Const<Self>> , args: RvalueRef<std_variant_int__std_basic_string_char__ >, ) -> *mut std___cpp2rust_hash_node_std_variant_int__std_basic_string_char___ { let this =  this.as_ptr() as *const std___cpp2rust_hash_table_std_variant_int__std_basic_string_char____std_variant_int__std_basic_string_char____std___cpp2rust_key_of_set_std_variant_int__std_basic_string_char_____std_hash_std_variant_int__std_basic_string_char_____std_equal_to_std_variant_int__std_basic_string_char_____std_allocator_std_variant_int__std_basic_string_char_____true_  ; let args =  args.as_ptr() as *mut std_variant_int__std_basic_string_char__  ; return __cpp2rust_new_node_7 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , RvalueRef ::bind ( args ) , ) ;
} unsafe fn __insert_all_80_const_class_std_variant_int__class_std_basic_string_char____ptr ( this: LvalueRef<Self> , mut first : *const std_variant_int__std_basic_string_char__ , mut last : *const std_variant_int__std_basic_string_char__ , mut buckets : usize , ) { let this =  this.as_ptr() as *mut std___cpp2rust_hash_table_std_variant_int__std_basic_string_char____std_variant_int__std_basic_string_char____std___cpp2rust_key_of_set_std_variant_int__std_basic_string_char_____std_hash_std_variant_int__std_basic_string_char_____std_equal_to_std_variant_int__std_basic_string_char_____std_allocator_std_variant_int__std_basic_string_char_____true_  ; { } ( { let __object = this ; let _count: usize  = std___cpp2rust_hash_table_std_variant_int__std_basic_string_char____std_variant_int__std_basic_string_char____std___cpp2rust_key_of_set_std_variant_int__std_basic_string_char_____std_hash_std_variant_int__std_basic_string_char_____std_equal_to_std_variant_int__std_basic_string_char_____std_allocator_std_variant_int__std_basic_string_char_____true_::__next_bucket_count ( LvalueRef::bind(this ) , buckets , ) ; std___cpp2rust_hash_table_std_variant_int__std_basic_string_char____std_variant_int__std_basic_string_char____std___cpp2rust_key_of_set_std_variant_int__std_basic_string_char_____std_hash_std_variant_int__std_basic_string_char_____std_equal_to_std_variant_int__std_basic_string_char_____std_allocator_std_variant_int__std_basic_string_char_____true_::__reset ( LvalueRef::bind(__object) , _count , ) } ) ;
'loop_: while   ( first ) != ( last )   { { let mut __v: (std___cpp2rust_hash_iterator_std_variant_int__std_basic_string_char____true_, bool)  = ZeroInitialization::zero_init(); std___cpp2rust_hash_table_std_variant_int__std_basic_string_char____std_variant_int__std_basic_string_char____std___cpp2rust_key_of_set_std_variant_int__std_basic_string_char_____std_hash_std_variant_int__std_basic_string_char_____std_equal_to_std_variant_int__std_basic_string_char_____std_allocator_std_variant_int__std_basic_string_char_____true_::insert_41 ( LvalueRef::bind(this ) , &raw mut __v , LvalueRef ::bind ( & ( * first ) ) , ) ;
} ;
first .prefix_inc() ;
} } unsafe fn __find_91_class_std_variant_int__class_std_basic_string_char___ ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<std_variant_int__std_basic_string_char__ >>, mut code : usize , ) -> *mut std___cpp2rust_hash_node_std_variant_int__std_basic_string_char___ { let this =  this.as_ptr() as *const std___cpp2rust_hash_table_std_variant_int__std_basic_string_char____std_variant_int__std_basic_string_char____std___cpp2rust_key_of_set_std_variant_int__std_basic_string_char_____std_hash_std_variant_int__std_basic_string_char_____std_equal_to_std_variant_int__std_basic_string_char_____std_allocator_std_variant_int__std_basic_string_char_____true_  ; let key =  key.as_ptr() as *const std_variant_int__std_basic_string_char__  ; let mut bucket : usize = ( code ) . wrapping_rem ( ( * this ) . bucket_count_ ) ;
;
;
if (   * ( * this ) . buckets_ . offset ( ( bucket ) as isize )   ).is_null() { return std::ptr::null_mut() ;
} let mut link : *mut std___cpp2rust_hash_link = ( * ( * ( * this ) . buckets_ . offset ( ( bucket ) as isize ) ) ) . next ;
;
;
'loop_: while ( ! ( ( link ).is_null() ) ) && (   ( std___cpp2rust_hash_table_std_variant_int__std_basic_string_char____std_variant_int__std_basic_string_char____std___cpp2rust_key_of_set_std_variant_int__std_basic_string_char_____std_hash_std_variant_int__std_basic_string_char_____std_equal_to_std_variant_int__std_basic_string_char_____std_allocator_std_variant_int__std_basic_string_char_____true_::__bucket ( LvalueRef::bind(this ) , ( link ) .cast_const() , ) ) == ( bucket )   ) { let mut node : *mut std___cpp2rust_hash_node_std_variant_int__std_basic_string_char___ =  derived_ptr!(link , std___cpp2rust_hash_node_std_variant_int__std_basic_string_char___, __base) as *mut std___cpp2rust_hash_node_std_variant_int__std_basic_string_char___   ;
;
;
if (   ( ( * node ) . code ) == ( code )   ) && ( std_equal_to_std_variant_int__std_basic_string_char___ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . equal_ ) , LvalueRef ::bind ( key ) , LvalueRef ::bind (  (std___cpp2rust_hash_table_std_variant_int__std_basic_string_char____std_variant_int__std_basic_string_char____std___cpp2rust_key_of_set_std_variant_int__std_basic_string_char_____std_hash_std_variant_int__std_basic_string_char_____std_equal_to_std_variant_int__std_basic_string_char_____std_allocator_std_variant_int__std_basic_string_char_____true_::__key ( ( link ) .cast_const() , ) ).as_ptr() as *const std_variant_int__std_basic_string_char__   ) , ) ) { return node ;
} link = ( * link ) . next ;
} return std::ptr::null_mut() ;
} }
impl Destructible for std___cpp2rust_hash_table_std_variant_int__std_basic_string_char____std_variant_int__std_basic_string_char____std___cpp2rust_key_of_set_std_variant_int__std_basic_string_char_____std_hash_std_variant_int__std_basic_string_char_____std_equal_to_std_variant_int__std_basic_string_char_____std_allocator_std_variant_int__std_basic_string_char_____true_ { unsafe fn destroy ( this: LvalueRef<Self> , ) { let _noexcept = ::libcc2rs::NoExcept::new(); let this =  this.as_ptr() as *mut std___cpp2rust_hash_table_std_variant_int__std_basic_string_char____std_variant_int__std_basic_string_char____std___cpp2rust_key_of_set_std_variant_int__std_basic_string_char_____std_hash_std_variant_int__std_basic_string_char_____std_equal_to_std_variant_int__std_basic_string_char_____std_allocator_std_variant_int__std_basic_string_char_____true_  ; std___cpp2rust_hash_table_std_variant_int__std_basic_string_char____std_variant_int__std_basic_string_char____std___cpp2rust_key_of_set_std_variant_int__std_basic_string_char_____std_hash_std_variant_int__std_basic_string_char_____std_equal_to_std_variant_int__std_basic_string_char_____std_allocator_std_variant_int__std_basic_string_char_____true_::__destroy ( LvalueRef::bind(this ) , ) ;
{ let __p = ( * this ) . buckets_ ;
if !__p.is_null() { ::std::mem::drop(Box::from_raw(
          ::std::slice::from_raw_parts_mut(__p,
            libcc2rs::malloc_usable_size(__p as *mut ::libc::c_void) /
            ::std::mem::size_of::<*mut std___cpp2rust_hash_link >()))) } } ;
{ let __p = ( * this ) . head_ ;
if !__p.is_null() { ::std::mem::drop(Box::from_raw(__p)) } } ;
Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).allocator_));
} }
impl CopyAssignable for std___cpp2rust_hash_table_std_variant_int__std_basic_string_char____std_variant_int__std_basic_string_char____std___cpp2rust_key_of_set_std_variant_int__std_basic_string_char_____std_hash_std_variant_int__std_basic_string_char_____std_equal_to_std_variant_int__std_basic_string_char_____std_allocator_std_variant_int__std_basic_string_char_____true_ { unsafe fn copy_assign ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_hash_table_std_variant_int__std_basic_string_char____std_variant_int__std_basic_string_char____std___cpp2rust_key_of_set_std_variant_int__std_basic_string_char_____std_hash_std_variant_int__std_basic_string_char_____std_equal_to_std_variant_int__std_basic_string_char_____std_allocator_std_variant_int__std_basic_string_char_____true_ >>, ) -> LvalueRef<std___cpp2rust_hash_table_std_variant_int__std_basic_string_char____std_variant_int__std_basic_string_char____std___cpp2rust_key_of_set_std_variant_int__std_basic_string_char_____std_hash_std_variant_int__std_basic_string_char_____std_equal_to_std_variant_int__std_basic_string_char_____std_allocator_std_variant_int__std_basic_string_char_____true_ > { let this =  this.as_ptr() as *mut std___cpp2rust_hash_table_std_variant_int__std_basic_string_char____std_variant_int__std_basic_string_char____std___cpp2rust_key_of_set_std_variant_int__std_basic_string_char_____std_hash_std_variant_int__std_basic_string_char_____std_equal_to_std_variant_int__std_basic_string_char_____std_allocator_std_variant_int__std_basic_string_char_____true_  ; let other =  other.as_ptr() as *const std___cpp2rust_hash_table_std_variant_int__std_basic_string_char____std_variant_int__std_basic_string_char____std___cpp2rust_key_of_set_std_variant_int__std_basic_string_char_____std_hash_std_variant_int__std_basic_string_char_____std_equal_to_std_variant_int__std_basic_string_char_____std_allocator_std_variant_int__std_basic_string_char_____true_  ; if   ( ( this ) .cast_const() ) != (   other   )   { std___cpp2rust_hash_table_std_variant_int__std_basic_string_char____std_variant_int__std_basic_string_char____std___cpp2rust_key_of_set_std_variant_int__std_basic_string_char_____std_hash_std_variant_int__std_basic_string_char_____std_equal_to_std_variant_int__std_basic_string_char_____std_allocator_std_variant_int__std_basic_string_char_____true_::__destroy ( LvalueRef::bind(this ) , ) ;
_ = ( &raw const ( * this ) . hash_ , ( * other ) . hash_ ) ;
_ = ( &raw const ( * this ) . equal_ , ( * other ) . equal_ ) ;
  { let _allocator: *mut CxxAllocator<std_variant_int__std_basic_string_char__>  = & mut ( * this ) . allocator_ ; let _other: *const CxxAllocator<std_variant_int__std_basic_string_char__>  = & ( * other ) . allocator_ ; __cpp2rust_copy_allocator_13 ( LvalueRef ::bind ( _allocator ) , LvalueRef ::bind ( _other ) , ) }   ;
std___cpp2rust_hash_table_std_variant_int__std_basic_string_char____std_variant_int__std_basic_string_char____std___cpp2rust_key_of_set_std_variant_int__std_basic_string_char_____std_hash_std_variant_int__std_basic_string_char_____std_equal_to_std_variant_int__std_basic_string_char_____std_allocator_std_variant_int__std_basic_string_char_____true_::__copy_from ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
} return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
impl MoveAssignable for std___cpp2rust_hash_table_std_variant_int__std_basic_string_char____std_variant_int__std_basic_string_char____std___cpp2rust_key_of_set_std_variant_int__std_basic_string_char_____std_hash_std_variant_int__std_basic_string_char_____std_equal_to_std_variant_int__std_basic_string_char_____std_allocator_std_variant_int__std_basic_string_char_____true_ { unsafe fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_hash_table_std_variant_int__std_basic_string_char____std_variant_int__std_basic_string_char____std___cpp2rust_key_of_set_std_variant_int__std_basic_string_char_____std_hash_std_variant_int__std_basic_string_char_____std_equal_to_std_variant_int__std_basic_string_char_____std_allocator_std_variant_int__std_basic_string_char_____true_ >, ) -> LvalueRef<std___cpp2rust_hash_table_std_variant_int__std_basic_string_char____std_variant_int__std_basic_string_char____std___cpp2rust_key_of_set_std_variant_int__std_basic_string_char_____std_hash_std_variant_int__std_basic_string_char_____std_equal_to_std_variant_int__std_basic_string_char_____std_allocator_std_variant_int__std_basic_string_char_____true_ > { let this =  this.as_ptr() as *mut std___cpp2rust_hash_table_std_variant_int__std_basic_string_char____std_variant_int__std_basic_string_char____std___cpp2rust_key_of_set_std_variant_int__std_basic_string_char_____std_hash_std_variant_int__std_basic_string_char_____std_equal_to_std_variant_int__std_basic_string_char_____std_allocator_std_variant_int__std_basic_string_char_____true_  ; let other =  other.as_ptr() as *mut std___cpp2rust_hash_table_std_variant_int__std_basic_string_char____std_variant_int__std_basic_string_char____std___cpp2rust_key_of_set_std_variant_int__std_basic_string_char_____std_hash_std_variant_int__std_basic_string_char_____std_equal_to_std_variant_int__std_basic_string_char_____std_allocator_std_variant_int__std_basic_string_char_____true_  ; if   ( this ) != (   other   )   { std___cpp2rust_hash_table_std_variant_int__std_basic_string_char____std_variant_int__std_basic_string_char____std___cpp2rust_key_of_set_std_variant_int__std_basic_string_char_____std_hash_std_variant_int__std_basic_string_char_____std_equal_to_std_variant_int__std_basic_string_char_____std_allocator_std_variant_int__std_basic_string_char_____true_::clear ( LvalueRef::bind(this ) , ) ;
if   { let _a: *const CxxAllocator<std_variant_int__std_basic_string_char__>  = & ( * this ) . allocator_ ; let _b: *const CxxAllocator<std_variant_int__std_basic_string_char__>  = & ( * other ) . allocator_ ; __cpp2rust_takes_memory_11 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( _b ) , ) }   {   { let _allocator: *mut CxxAllocator<std_variant_int__std_basic_string_char__>  = & mut ( * this ) . allocator_ ; let _other: *mut CxxAllocator<std_variant_int__std_basic_string_char__>  = & mut ( * other ) . allocator_ ; __cpp2rust_move_allocator_12 ( LvalueRef ::bind ( _allocator ) , LvalueRef ::bind ( _other ) , ) }   ;
std___cpp2rust_hash_table_std_variant_int__std_basic_string_char____std_variant_int__std_basic_string_char____std___cpp2rust_key_of_set_std_variant_int__std_basic_string_char_____std_hash_std_variant_int__std_basic_string_char_____std_equal_to_std_variant_int__std_basic_string_char_____std_allocator_std_variant_int__std_basic_string_char_____true_::__swap ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
( * other ) . next_resize_ = 0_usize ;
std___cpp2rust_hash_table_std_variant_int__std_basic_string_char____std_variant_int__std_basic_string_char____std___cpp2rust_key_of_set_std_variant_int__std_basic_string_char_____std_hash_std_variant_int__std_basic_string_char_____std_equal_to_std_variant_int__std_basic_string_char_____std_allocator_std_variant_int__std_basic_string_char_____true_::__reset ( LvalueRef::bind(&raw mut ( * other ) ) , 1_usize , ) ;
} else { std___cpp2rust_hash_table_std_variant_int__std_basic_string_char____std_variant_int__std_basic_string_char____std___cpp2rust_key_of_set_std_variant_int__std_basic_string_char_____std_hash_std_variant_int__std_basic_string_char_____std_equal_to_std_variant_int__std_basic_string_char_____std_allocator_std_variant_int__std_basic_string_char_____true_::__take ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
} } return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
static mut small_22: std::cell::LazyCell<[u32; 14]> = std::cell::LazyCell::new(|| unsafe {
    [
        1_u32, 2_u32, 2_u32, 3_u32, 5_u32, 5_u32, 7_u32, 7_u32, 11_u32, 11_u32, 11_u32, 11_u32,
        13_u32, 13_u32,
    ]
});
static mut primes_23: std::cell::LazyCell<[u32; 239]> = std::cell::LazyCell::new(|| unsafe {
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
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct std_unordered_set_std_variant_int__std_basic_string_char____std_hash_std_variant_int__std_basic_string_char_____std_equal_to_std_variant_int__std_basic_string_char_____std_allocator_std_variant_int__std_basic_string_char____ { pub __base : std___cpp2rust_hash_table_std_variant_int__std_basic_string_char____std_variant_int__std_basic_string_char____std___cpp2rust_key_of_set_std_variant_int__std_basic_string_char_____std_hash_std_variant_int__std_basic_string_char_____std_equal_to_std_variant_int__std_basic_string_char_____std_allocator_std_variant_int__std_basic_string_char_____true_ , }
impl std_unordered_set_std_variant_int__std_basic_string_char____std_hash_std_variant_int__std_basic_string_char_____std_equal_to_std_variant_int__std_basic_string_char_____std_allocator_std_variant_int__std_basic_string_char____ { pub unsafe fn constructor_3(this: *mut Self, _a0: LvalueRef<Const<std_unordered_set_std_variant_int__std_basic_string_char____std_hash_std_variant_int__std_basic_string_char_____std_equal_to_std_variant_int__std_basic_string_char_____std_allocator_std_variant_int__std_basic_string_char____ >>, ) { let _a0 =  _a0.as_ptr() as *const std_unordered_set_std_variant_int__std_basic_string_char____std_hash_std_variant_int__std_basic_string_char_____std_equal_to_std_variant_int__std_basic_string_char_____std_allocator_std_variant_int__std_basic_string_char____  ; std___cpp2rust_hash_table_std_variant_int__std_basic_string_char____std_variant_int__std_basic_string_char____std___cpp2rust_key_of_set_std_variant_int__std_basic_string_char_____std_hash_std_variant_int__std_basic_string_char_____std_equal_to_std_variant_int__std_basic_string_char_____std_allocator_std_variant_int__std_basic_string_char_____true_::constructor_13(&raw mut (*this).__base, LvalueRef::bind(& ( * _a0 ) . __base )) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
 } }); } pub unsafe fn constructor_4(this: *mut Self, _a0: RvalueRef<std_unordered_set_std_variant_int__std_basic_string_char____std_hash_std_variant_int__std_basic_string_char_____std_equal_to_std_variant_int__std_basic_string_char_____std_allocator_std_variant_int__std_basic_string_char____ >, ) { let _a0 =  _a0.as_ptr() as *mut std_unordered_set_std_variant_int__std_basic_string_char____std_hash_std_variant_int__std_basic_string_char_____std_equal_to_std_variant_int__std_basic_string_char_____std_allocator_std_variant_int__std_basic_string_char____  ; std___cpp2rust_hash_table_std_variant_int__std_basic_string_char____std_variant_int__std_basic_string_char____std___cpp2rust_key_of_set_std_variant_int__std_basic_string_char_____std_hash_std_variant_int__std_basic_string_char_____std_equal_to_std_variant_int__std_basic_string_char_____std_allocator_std_variant_int__std_basic_string_char_____true_::constructor_15(&raw mut (*this).__base, RvalueRef::bind(& mut ( * _a0 ) . __base )) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
 } }); } pub unsafe fn constructor_13(this: *mut Self, __a0: ParameterObject<CxxInitializerList<std_variant_int__std_basic_string_char__> >, mut __a1: usize , __a2: LvalueRef<Const<std_hash_std_variant_int__std_basic_string_char___ >>, __a3: LvalueRef<Const<std_equal_to_std_variant_int__std_basic_string_char___ >>, __a4: LvalueRef<Const<CxxAllocator<std_variant_int__std_basic_string_char__> >>, ) { let __a0 =  __a0.as_ptr() as *mut CxxInitializerList<std_variant_int__std_basic_string_char__>  ; let __a2 =  __a2.as_ptr() as *const std_hash_std_variant_int__std_basic_string_char___  ; let __a3 =  __a3.as_ptr() as *const std_equal_to_std_variant_int__std_basic_string_char___  ; let __a4 =  __a4.as_ptr() as *const CxxAllocator<std_variant_int__std_basic_string_char__>  ; std___cpp2rust_hash_table_std_variant_int__std_basic_string_char____std_variant_int__std_basic_string_char____std___cpp2rust_key_of_set_std_variant_int__std_basic_string_char_____std_hash_std_variant_int__std_basic_string_char_____std_equal_to_std_variant_int__std_basic_string_char_____std_allocator_std_variant_int__std_basic_string_char_____true_::constructor_9(&raw mut (*this).__base, ParameterObject::bind(__a0) , __a1 , LvalueRef::bind(__a2 ), LvalueRef::bind(__a3 ), LvalueRef::bind(__a4 )) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
 } }); } }
pub unsafe fn __cpp2rust_construct_26(object: LvalueRef<T>, args: RvalueRef<T>) {
    let object = object.as_ptr() as *mut T;
    let args = args.as_ptr() as *mut T;
    {
        let __p: *mut T = ((object) as *mut ::libc::c_void).cast();
        T::constructor_3(__p, RvalueRef::bind(args));
        __p
    };
}
pub unsafe fn __cpp2rust_construct_27(object: LvalueRef<i32>, args: LvalueRef<Const<i32>>) {
    let object = object.as_ptr() as *mut i32;
    let args = args.as_ptr() as *const i32;
    {
        let __p: *mut i32 = ((object) as *mut ::libc::c_void).cast();
        (__p).write(*args);
        __p
    };
}
pub unsafe fn __cpp2rust_construct_28(object: LvalueRef<i32>, args: RvalueRef<i32>) {
    let object = object.as_ptr() as *mut i32;
    let args = args.as_ptr() as *mut i32;
    {
        let __p: *mut i32 = ((object) as *mut ::libc::c_void).cast();
        (__p).write(*args);
        __p
    };
}
pub unsafe fn __cpp2rust_construct_29(object: LvalueRef<T>, args: *const [libc::c_char; 2]) {
    let object = object.as_ptr() as *mut T;
    {
        let __p: *mut T = ((object) as *mut ::libc::c_void).cast();
        T::constructor_1(__p, (*args).as_ptr());
        __p
    };
}
pub unsafe fn __cpp2rust_construct_30(object: LvalueRef<Bad>, args: RvalueRef<i32>) {
    let object = object.as_ptr() as *mut Bad;
    let args = args.as_ptr() as *mut i32;
    {
        let __p: *mut Bad = ((object) as *mut ::libc::c_void).cast();
        Bad::constructor_2(__p, *args);
        __p
    };
}
pub unsafe fn __cpp2rust_construct_31(object: LvalueRef<Bad>, args: LvalueRef<Const<Bad>>) {
    let object = object.as_ptr() as *mut Bad;
    let args = args.as_ptr() as *const Bad;
    {
        let __p: *mut Bad = ((object) as *mut ::libc::c_void).cast();
        Bad::constructor_3(__p, LvalueRef::bind(args));
        __p
    };
}
pub unsafe fn __cpp2rust_construct_32(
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
pub unsafe fn __cpp2rust_construct_33(
    object: LvalueRef<CxxVector<i32>>,
    args: RvalueRef<CxxVector<i32>>,
) {
    let object = object.as_ptr() as *mut CxxVector<i32>;
    let args = args.as_ptr() as *mut CxxVector<i32>;
    {
        let __p: *mut CxxVector<i32> = ((object) as *mut ::libc::c_void).cast();
        Constructor::construct(__p, ((args).bind_rvalue(),));
        __p
    };
}
pub unsafe fn __cpp2rust_construct_34(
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
pub unsafe fn __cpp2rust_construct_35(object: LvalueRef<std_mutex>) {
    let object = object.as_ptr() as *mut std_mutex;
    {
        let __p: *mut std_mutex = ((object) as *mut ::libc::c_void).cast();
        std_mutex::constructor_1(__p);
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
pub static mut variant_npos_36: std::cell::LazyCell<usize> =
    std::cell::LazyCell::new(|| unsafe { -1_i32 as usize });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_monostate {
    __empty: EmptyObject,
}
pub unsafe fn operator_le_37(mut _a0: std_monostate, mut _a1: std_monostate) -> bool {
    return true;
}
impl std_variant_int__T_ {
    pub unsafe fn constructor_4_1(this: *mut Self, value: RvalueRef<i32>) {
        let value = value.as_ptr() as *mut i32;
        std___cpp2rust_variant_storage_false__int__T_::constructor_2_1(
            &raw mut (*this).__base,
            *std::cell::LazyCell::force_mut(&mut *&raw mut in_place_index_1),
            RvalueRef::bind(value),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
    }
}
impl std_variant_int__T_ {
    pub unsafe fn constructor_4_2(this: *mut Self, value: RvalueRef<T>) {
        let value = value.as_ptr() as *mut T;
        std___cpp2rust_variant_storage_false__int__T_::constructor_2_2(
            &raw mut (*this).__base,
            *std::cell::LazyCell::force_mut(&mut *&raw mut in_place_index_2),
            RvalueRef::bind(value),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
    }
}
static mut __trivial_38: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { (true) && (false) });
static mut __copies_41: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { (true) && (true) });
static mut __moves_44: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { (true) && (true) });
static mut __copy_assigns_47: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { (true) && ((true) && (true)) });
static mut __move_assigns_50: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { (true) && ((true) && (true)) });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible)]
pub struct std_variant_int__T_ {
    pub __base: std___cpp2rust_variant_storage_false__int__T_,
}
impl std_variant_int__T_ {
    pub unsafe fn constructor_3(this: *mut Self, other: RvalueRef<std_variant_int__T_>) {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let other = other.as_ptr() as *mut std_variant_int__T_;
        std___cpp2rust_variant_storage_false__int__T_::constructor_1(&raw mut (*this).__base);
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
        std_variant_int__T_::__move_21_0(LvalueRef::bind(this), LvalueRef::bind(other));
    }
    pub unsafe fn valueless_by_exception(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.as_ptr() as *const std_variant_int__T_;
        return ((*this).__base.__index as i32) == (((18446744073709551615 as usize) as u8) as i32);
    }
    pub unsafe fn index(this: LvalueRef<Const<Self>>) -> usize {
        let this = this.as_ptr() as *const std_variant_int__T_;
        return if std_variant_int__T_::valueless_by_exception(LvalueRef::bind(this)) {
            18446744073709551615 as usize
        } else {
            (*this).__base.__index as usize
        };
    }
    pub unsafe fn swap(this: LvalueRef<Self>, other: LvalueRef<std_variant_int__T_>) {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.as_ptr() as *mut std_variant_int__T_;
        let other = other.as_ptr() as *mut std_variant_int__T_;
        if ((*this).__base.__index as i32) == ((*other).__base.__index as i32) {
            std_variant_int__T_::__swap_25_0(LvalueRef::bind(this), LvalueRef::bind(other));
        } else {
            object!(
                moved,
                std_variant_int__T_::constructor_3(RvalueRef::bind(other))
            );
            std___cpp2rust_variant_storage_false__int__T_::__reset(LvalueRef::bind(
                &raw mut (*other).__base,
            ));
            std_variant_int__T_::__move_21_0(
                LvalueRef::bind(&raw mut (*other)),
                LvalueRef::bind(&mut (*this)),
            );
            std___cpp2rust_variant_storage_false__int__T_::__reset(LvalueRef::bind(
                &raw mut (*this).__base,
            ));
            std_variant_int__T_::__move_21_0(LvalueRef::bind(this), LvalueRef::bind(&mut moved));
        }
    }
    pub unsafe fn operator_assign_11_struct_T_0_1_0(
        this: LvalueRef<Self>,
        value: RvalueRef<T>,
    ) -> LvalueRef<std_variant_int__T_> {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.as_ptr() as *mut std_variant_int__T_;
        let value = value.as_ptr() as *mut T;
        if ((*this).__base.__index as u64) == (1_u64) {
            assign!(
                (*((__cpp2rust_alternative_53(LvalueRef::bind(&mut (*this).__base.__all),)).as_ptr()
                    as *mut T)) = RvalueRef(*value)
            );
        } else {
            std_variant_int__T_::emplace_12_1_struct_T_0(
                LvalueRef::bind(this),
                RvalueRef::bind(value),
            );
        }
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn operator_assign_11_const_char__ref_arr2arr_0_1_0(
        this: LvalueRef<Self>,
        value: *const [libc::c_char; 2],
    ) -> LvalueRef<std_variant_int__T_> {
        let this = this.as_ptr() as *mut std_variant_int__T_;
        if ((*this).__base.__index as u64) == (1_u64) {
            {
                temporary!(__tmp_9: T = ZeroInitialization::zero_init());
                {
                    temporary!(
                        __tmp_9,
                        T::constructor_1(&raw mut __tmp_9, (*value).as_ptr())
                    );
                    assign!(
                        (*((__cpp2rust_alternative_53(LvalueRef::bind(&mut (*this).__base.__all),))
                            .as_ptr() as *mut T)) = RvalueRef(__tmp_9)
                    )
                }
            };
        } else {
            {
                temporary!(__tmp_10: T = ZeroInitialization::zero_init());
                {
                    let __object = this;
                    temporary!(
                        __tmp_10,
                        T::constructor_1(&raw mut __tmp_10, (*value).as_ptr())
                    );
                    std_variant_int__T_::emplace_12_1_struct_T_0(
                        LvalueRef::bind(__object),
                        RvalueRef::bind(&mut __tmp_10),
                    )
                }
            };
        }
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn emplace_12_1_const_char__ref_arr2arr_0(
        this: LvalueRef<Self>,
        args: *const [libc::c_char; 2],
    ) -> LvalueRef<T> {
        let this = this.as_ptr() as *mut std_variant_int__T_;
        {
            std___cpp2rust_variant_storage_false__int__T_::__reset(LvalueRef::bind(
                &raw mut (*this).__base,
            ));
            std_variant_int__T_::__construct_19_1_const_char__ref_arr2arr(
                LvalueRef::bind(this),
                args,
            );
        }
        return LvalueRef::bind(
            (__cpp2rust_alternative_53(LvalueRef::bind(&mut (*this).__base.__all))).as_ptr()
                as *mut T,
        );
    }
    pub unsafe fn emplace_12_0_const_int_ref_0(
        this: LvalueRef<Self>,
        args: LvalueRef<Const<i32>>,
    ) -> LvalueRef<i32> {
        let this = this.as_ptr() as *mut std_variant_int__T_;
        let args = args.as_ptr() as *const i32;
        {
            std___cpp2rust_variant_storage_false__int__T_::__reset(LvalueRef::bind(
                &raw mut (*this).__base,
            ));
            std_variant_int__T_::__construct_19_0_const_int_ref(
                LvalueRef::bind(this),
                LvalueRef::bind(args),
            );
        }
        return LvalueRef::bind(
            (__cpp2rust_alternative_54(LvalueRef::bind(&mut (*this).__base.__all))).as_ptr()
                as *mut i32,
        );
    }
    pub unsafe fn emplace_12_1_struct_T_0(
        this: LvalueRef<Self>,
        args: RvalueRef<T>,
    ) -> LvalueRef<T> {
        let this = this.as_ptr() as *mut std_variant_int__T_;
        let args = args.as_ptr() as *mut T;
        {
            std___cpp2rust_variant_storage_false__int__T_::__reset(LvalueRef::bind(
                &raw mut (*this).__base,
            ));
            std_variant_int__T_::__construct_19_1_struct_T(
                LvalueRef::bind(this),
                RvalueRef::bind(args),
            );
        }
        return LvalueRef::bind(
            (__cpp2rust_alternative_53(LvalueRef::bind(&mut (*this).__base.__all))).as_ptr()
                as *mut T,
        );
    }
    unsafe fn __construct_19_1_struct_T(this: LvalueRef<Self>, args: RvalueRef<T>) {
        let this = this.as_ptr() as *mut std_variant_int__T_;
        let args = args.as_ptr() as *mut T;
        __cpp2rust_construct_26(
            LvalueRef::bind(
                (__cpp2rust_alternative_53(LvalueRef::bind(&mut (*this).__base.__all))).as_ptr()
                    as *mut T,
            ),
            RvalueRef::bind(args),
        );
        (*this).__base.__index = 1_u64 as u8;
    }
    unsafe fn __construct_19_0_const_int_ref(this: LvalueRef<Self>, args: LvalueRef<Const<i32>>) {
        let this = this.as_ptr() as *mut std_variant_int__T_;
        let args = args.as_ptr() as *const i32;
        __cpp2rust_construct_27(
            LvalueRef::bind(
                (__cpp2rust_alternative_54(LvalueRef::bind(&mut (*this).__base.__all))).as_ptr()
                    as *mut i32,
            ),
            LvalueRef::bind(args),
        );
        (*this).__base.__index = 0_u64 as u8;
    }
    unsafe fn __construct_19_0_int(this: LvalueRef<Self>, args: RvalueRef<i32>) {
        let this = this.as_ptr() as *mut std_variant_int__T_;
        let args = args.as_ptr() as *mut i32;
        __cpp2rust_construct_28(
            LvalueRef::bind(
                (__cpp2rust_alternative_54(LvalueRef::bind(&mut (*this).__base.__all))).as_ptr()
                    as *mut i32,
            ),
            RvalueRef::bind(args),
        );
        (*this).__base.__index = 0_u64 as u8;
    }
    unsafe fn __construct_19_1_const_char__ref_arr2arr(
        this: LvalueRef<Self>,
        args: *const [libc::c_char; 2],
    ) {
        let this = this.as_ptr() as *mut std_variant_int__T_;
        __cpp2rust_construct_29(
            LvalueRef::bind(
                (__cpp2rust_alternative_53(LvalueRef::bind(&mut (*this).__base.__all))).as_ptr()
                    as *mut T,
            ),
            args,
        );
        (*this).__base.__index = 1_u64 as u8;
    }
    unsafe fn __move_21_0(this: LvalueRef<Self>, other: LvalueRef<std_variant_int__T_>) {
        let this = this.as_ptr() as *mut std_variant_int__T_;
        let other = other.as_ptr() as *mut std_variant_int__T_;
        {
            if ((*other).__base.__index as u64) == (0_u64) {
                std_variant_int__T_::__construct_19_0_int(
                    LvalueRef::bind(this),
                    RvalueRef::bind(
                        (__cpp2rust_alternative_54(LvalueRef::bind(&mut (*other).__base.__all)))
                            .as_ptr() as *mut i32,
                    ),
                );
            } else {
                std_variant_int__T_::__move_21_1(LvalueRef::bind(this), LvalueRef::bind(other));
            }
        }
    }
    unsafe fn __move_21_1(this: LvalueRef<Self>, other: LvalueRef<std_variant_int__T_>) {
        let this = this.as_ptr() as *mut std_variant_int__T_;
        let other = other.as_ptr() as *mut std_variant_int__T_;
        {
            if ((*other).__base.__index as u64) == (1_u64) {
                std_variant_int__T_::__construct_19_1_struct_T(
                    LvalueRef::bind(this),
                    RvalueRef::bind(
                        (__cpp2rust_alternative_53(LvalueRef::bind(&mut (*other).__base.__all)))
                            .as_ptr() as *mut T,
                    ),
                );
            } else {
                std_variant_int__T_::__move_21_2(LvalueRef::bind(this), LvalueRef::bind(other));
            }
        }
    }
    unsafe fn __move_21_2(this: LvalueRef<Self>, other: LvalueRef<std_variant_int__T_>) {
        let this = this.as_ptr() as *mut std_variant_int__T_;
        let other = other.as_ptr() as *mut std_variant_int__T_;
        {}
    }
    unsafe fn __emplace_copy_22_0(
        this: LvalueRef<Self>,
        other: LvalueRef<Const<std_variant_int__T_>>,
    ) {
        let this = this.as_ptr() as *mut std_variant_int__T_;
        let other = other.as_ptr() as *const std_variant_int__T_;
        {
            if ((*other).__base.__index as u64) != (0_u64) {
                std_variant_int__T_::__emplace_copy_22_1(
                    LvalueRef::bind(this),
                    LvalueRef::bind(other),
                );
            } else {
                std_variant_int__T_::emplace_12_0_const_int_ref_0(
                    LvalueRef::bind(this),
                    LvalueRef::bind(
                        (__cpp2rust_alternative_55(LvalueRef::bind(&(*other).__base.__all)))
                            .as_ptr() as *const i32,
                    ),
                );
            }
        }
    }
    unsafe fn __emplace_copy_22_1(
        this: LvalueRef<Self>,
        other: LvalueRef<Const<std_variant_int__T_>>,
    ) {
        let this = this.as_ptr() as *mut std_variant_int__T_;
        let other = other.as_ptr() as *const std_variant_int__T_;
        {
            if ((*other).__base.__index as u64) != (1_u64) {
                std_variant_int__T_::__emplace_copy_22_2(
                    LvalueRef::bind(this),
                    LvalueRef::bind(other),
                );
            } else {
                {
                    temporary!(__tmp_11: T = ZeroInitialization::zero_init());
                    {
                        let __object = this;
                        temporary!(
                            __tmp_11,
                            T::constructor_2(
                                &raw mut __tmp_11,
                                LvalueRef::bind(
                                    (__cpp2rust_alternative_56(LvalueRef::bind(
                                        &(*other).__base.__all
                                    ),))
                                    .as_ptr() as *const T
                                )
                            )
                        );
                        std_variant_int__T_::emplace_12_1_struct_T_0(
                            LvalueRef::bind(__object),
                            RvalueRef::bind(&mut __tmp_11),
                        )
                    }
                };
            }
        }
    }
    unsafe fn __emplace_copy_22_2(
        this: LvalueRef<Self>,
        other: LvalueRef<Const<std_variant_int__T_>>,
    ) {
        let this = this.as_ptr() as *mut std_variant_int__T_;
        let other = other.as_ptr() as *const std_variant_int__T_;
        {
            std___cpp2rust_variant_storage_false__int__T_::__reset(LvalueRef::bind(
                &raw mut (*this).__base,
            ));
        }
    }
    unsafe fn __assign_23_0(this: LvalueRef<Self>, other: LvalueRef<Const<std_variant_int__T_>>) {
        let this = this.as_ptr() as *mut std_variant_int__T_;
        let other = other.as_ptr() as *const std_variant_int__T_;
        {
            if ((*this).__base.__index as u64) == (0_u64) {
                (*((__cpp2rust_alternative_54(LvalueRef::bind(&mut (*this).__base.__all))).as_ptr()
                    as *mut i32)) =
                    *((__cpp2rust_alternative_55(LvalueRef::bind(&(*other).__base.__all))).as_ptr()
                        as *const i32);
            } else {
                std_variant_int__T_::__assign_23_1(LvalueRef::bind(this), LvalueRef::bind(other));
            }
        }
    }
    unsafe fn __assign_23_1(this: LvalueRef<Self>, other: LvalueRef<Const<std_variant_int__T_>>) {
        let this = this.as_ptr() as *mut std_variant_int__T_;
        let other = other.as_ptr() as *const std_variant_int__T_;
        {
            if ((*this).__base.__index as u64) == (1_u64) {
                {
                    let _o: *const T =
                        (__cpp2rust_alternative_56(LvalueRef::bind(&(*other).__base.__all)))
                            .as_ptr() as *const T;
                    assign!(
                        (*((__cpp2rust_alternative_53(LvalueRef::bind(&mut (*this).__base.__all),))
                            .as_ptr() as *mut T)) = *_o
                    )
                };
            } else {
                std_variant_int__T_::__assign_23_2(LvalueRef::bind(this), LvalueRef::bind(other));
            }
        }
    }
    unsafe fn __assign_23_2(this: LvalueRef<Self>, other: LvalueRef<Const<std_variant_int__T_>>) {
        let this = this.as_ptr() as *mut std_variant_int__T_;
        let other = other.as_ptr() as *const std_variant_int__T_;
        {}
    }
    unsafe fn __assign_moved_24_0(this: LvalueRef<Self>, other: LvalueRef<std_variant_int__T_>) {
        let this = this.as_ptr() as *mut std_variant_int__T_;
        let other = other.as_ptr() as *mut std_variant_int__T_;
        {
            if ((*this).__base.__index as u64) == (0_u64) {
                (*((__cpp2rust_alternative_54(LvalueRef::bind(&mut (*this).__base.__all))).as_ptr()
                    as *mut i32)) =
                    *((__cpp2rust_alternative_54(LvalueRef::bind(&mut (*other).__base.__all)))
                        .as_ptr() as *mut i32);
            } else {
                std_variant_int__T_::__assign_moved_24_1(
                    LvalueRef::bind(this),
                    LvalueRef::bind(other),
                );
            }
        }
    }
    unsafe fn __assign_moved_24_1(this: LvalueRef<Self>, other: LvalueRef<std_variant_int__T_>) {
        let this = this.as_ptr() as *mut std_variant_int__T_;
        let other = other.as_ptr() as *mut std_variant_int__T_;
        {
            if ((*this).__base.__index as u64) == (1_u64) {
                {
                    let _o: *mut T =
                        (__cpp2rust_alternative_53(LvalueRef::bind(&mut (*other).__base.__all)))
                            .as_ptr() as *mut T;
                    assign!(
                        (*((__cpp2rust_alternative_53(LvalueRef::bind(&mut (*this).__base.__all),))
                            .as_ptr() as *mut T)) = RvalueRef(*_o)
                    )
                };
            } else {
                std_variant_int__T_::__assign_moved_24_2(
                    LvalueRef::bind(this),
                    LvalueRef::bind(other),
                );
            }
        }
    }
    unsafe fn __assign_moved_24_2(this: LvalueRef<Self>, other: LvalueRef<std_variant_int__T_>) {
        let this = this.as_ptr() as *mut std_variant_int__T_;
        let other = other.as_ptr() as *mut std_variant_int__T_;
        {}
    }
    unsafe fn __swap_25_0(this: LvalueRef<Self>, other: LvalueRef<std_variant_int__T_>) {
        let this = this.as_ptr() as *mut std_variant_int__T_;
        let other = other.as_ptr() as *mut std_variant_int__T_;
        {
            if ((*this).__base.__index as u64) == (0_u64) {
                swap(
                    ((__cpp2rust_alternative_54(LvalueRef::bind(&mut (*this).__base.__all)))
                        .as_ptr() as *mut i32)
                        .bind_lvalue(),
                    ((__cpp2rust_alternative_54(LvalueRef::bind(&mut (*other).__base.__all)))
                        .as_ptr() as *mut i32)
                        .bind_lvalue(),
                );
            } else {
                std_variant_int__T_::__swap_25_1(LvalueRef::bind(this), LvalueRef::bind(other));
            }
        }
    }
    unsafe fn __swap_25_1(this: LvalueRef<Self>, other: LvalueRef<std_variant_int__T_>) {
        let this = this.as_ptr() as *mut std_variant_int__T_;
        let other = other.as_ptr() as *mut std_variant_int__T_;
        {
            if ((*this).__base.__index as u64) == (1_u64) {
                swap(
                    ((__cpp2rust_alternative_53(LvalueRef::bind(&mut (*this).__base.__all)))
                        .as_ptr() as *mut T)
                        .bind_lvalue(),
                    ((__cpp2rust_alternative_53(LvalueRef::bind(&mut (*other).__base.__all)))
                        .as_ptr() as *mut T)
                        .bind_lvalue(),
                );
            } else {
                std_variant_int__T_::__swap_25_2(LvalueRef::bind(this), LvalueRef::bind(other));
            }
        }
    }
    unsafe fn __swap_25_2(this: LvalueRef<Self>, other: LvalueRef<std_variant_int__T_>) {
        let this = this.as_ptr() as *mut std_variant_int__T_;
        let other = other.as_ptr() as *mut std_variant_int__T_;
        {}
    }
}
impl CopyAssignable for std_variant_int__T_ {
    unsafe fn copy_assign(
        this: LvalueRef<Self>,
        other: LvalueRef<Const<std_variant_int__T_>>,
    ) -> LvalueRef<std_variant_int__T_> {
        let this = this.as_ptr() as *mut std_variant_int__T_;
        let other = other.as_ptr() as *const std_variant_int__T_;
        if ((*this).__base.__index as i32) == ((*other).__base.__index as i32) {
            std_variant_int__T_::__assign_23_0(LvalueRef::bind(this), LvalueRef::bind(other));
        } else {
            std_variant_int__T_::__emplace_copy_22_0(LvalueRef::bind(this), LvalueRef::bind(other));
        }
        return LvalueRef::bind(&mut (*this));
    }
}
impl MoveAssignable for std_variant_int__T_ {
    unsafe fn move_assign(
        this: LvalueRef<Self>,
        other: RvalueRef<std_variant_int__T_>,
    ) -> LvalueRef<std_variant_int__T_> {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.as_ptr() as *mut std_variant_int__T_;
        let other = other.as_ptr() as *mut std_variant_int__T_;
        if ((*this).__base.__index as i32) == ((*other).__base.__index as i32) {
            std_variant_int__T_::__assign_moved_24_0(LvalueRef::bind(this), LvalueRef::bind(other));
        } else {
            std___cpp2rust_variant_storage_false__int__T_::__reset(LvalueRef::bind(
                &raw mut (*this).__base,
            ));
            std_variant_int__T_::__move_21_0(LvalueRef::bind(this), LvalueRef::bind(other));
        }
        return LvalueRef::bind(&mut (*this));
    }
}
impl std_variant_int__Bad_ {
    pub unsafe fn construct(this: *mut Self) {
        std___cpp2rust_variant_storage_true__int__Bad_::constructor_2_1(
            &raw mut (*this).__base,
            *std::cell::LazyCell::force_mut(&mut *&raw mut in_place_index_1),
        );
    }
}
static mut __trivial_57: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { (true) && (false) });
static mut __copies_59: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { (true) && (true) });
static mut __moves_61: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { (true) && (true) });
static mut __copy_assigns_63: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { (true) && ((true) && (true)) });
static mut __move_assigns_65: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { (true) && ((true) && (true)) });
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, TriviallyDestructible)]
pub struct std_variant_int__Bad_ {
    pub __base: std___cpp2rust_variant_storage_true__int__Bad_,
}
impl std_variant_int__Bad_ {
    pub unsafe fn constructor_2(this: *mut Self, other: LvalueRef<Const<std_variant_int__Bad_>>) {
        let other = other.as_ptr() as *const std_variant_int__Bad_;
        std___cpp2rust_variant_storage_true__int__Bad_::constructor_1(&raw mut (*this).__base);
        std_variant_int__Bad_::__copy_20_0(LvalueRef::bind(this), LvalueRef::bind(other));
    }
    pub unsafe fn valueless_by_exception(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.as_ptr() as *const std_variant_int__Bad_;
        return ((*this).__base.__index as i32) == (((18446744073709551615 as usize) as u8) as i32);
    }
    pub unsafe fn index(this: LvalueRef<Const<Self>>) -> usize {
        let this = this.as_ptr() as *const std_variant_int__Bad_;
        return if std_variant_int__Bad_::valueless_by_exception(LvalueRef::bind(this)) {
            18446744073709551615 as usize
        } else {
            (*this).__base.__index as usize
        };
    }
    pub unsafe fn operator_assign_11_int_0_0_0(
        this: LvalueRef<Self>,
        value: RvalueRef<i32>,
    ) -> LvalueRef<std_variant_int__Bad_> {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.as_ptr() as *mut std_variant_int__Bad_;
        let value = value.as_ptr() as *mut i32;
        if ((*this).__base.__index as u64) == (0_u64) {
            (*((__cpp2rust_alternative_67(LvalueRef::bind(&mut (*this).__base.__all))).as_ptr()
                as *mut i32)) = *value;
        } else {
            std_variant_int__Bad_::emplace_12_0_int_0(
                LvalueRef::bind(this),
                RvalueRef::bind(value),
            );
        }
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn emplace_12_1_int_0(
        this: LvalueRef<Self>,
        args: RvalueRef<i32>,
    ) -> LvalueRef<Bad> {
        let this = this.as_ptr() as *mut std_variant_int__Bad_;
        let args = args.as_ptr() as *mut i32;
        {
            std___cpp2rust_variant_storage_true__int__Bad_::__reset(LvalueRef::bind(
                &raw mut (*this).__base,
            ));
            std_variant_int__Bad_::__construct_19_1_int(
                LvalueRef::bind(this),
                RvalueRef::bind(args),
            );
        }
        return LvalueRef::bind(
            (__cpp2rust_alternative_68(LvalueRef::bind(&mut (*this).__base.__all))).as_ptr()
                as *mut Bad,
        );
    }
    pub unsafe fn emplace_12_0_int_0(
        this: LvalueRef<Self>,
        args: RvalueRef<i32>,
    ) -> LvalueRef<i32> {
        let this = this.as_ptr() as *mut std_variant_int__Bad_;
        let args = args.as_ptr() as *mut i32;
        {
            std___cpp2rust_variant_storage_true__int__Bad_::__reset(LvalueRef::bind(
                &raw mut (*this).__base,
            ));
            std_variant_int__Bad_::__construct_19_0_int(
                LvalueRef::bind(this),
                RvalueRef::bind(args),
            );
        }
        return LvalueRef::bind(
            (__cpp2rust_alternative_67(LvalueRef::bind(&mut (*this).__base.__all))).as_ptr()
                as *mut i32,
        );
    }
    unsafe fn __construct_19_1_int(this: LvalueRef<Self>, args: RvalueRef<i32>) {
        let this = this.as_ptr() as *mut std_variant_int__Bad_;
        let args = args.as_ptr() as *mut i32;
        __cpp2rust_construct_30(
            LvalueRef::bind(
                (__cpp2rust_alternative_68(LvalueRef::bind(&mut (*this).__base.__all))).as_ptr()
                    as *mut Bad,
            ),
            RvalueRef::bind(args),
        );
        (*this).__base.__index = 1_u64 as u8;
    }
    unsafe fn __construct_19_0_const_int_ref(this: LvalueRef<Self>, args: LvalueRef<Const<i32>>) {
        let this = this.as_ptr() as *mut std_variant_int__Bad_;
        let args = args.as_ptr() as *const i32;
        __cpp2rust_construct_27(
            LvalueRef::bind(
                (__cpp2rust_alternative_67(LvalueRef::bind(&mut (*this).__base.__all))).as_ptr()
                    as *mut i32,
            ),
            LvalueRef::bind(args),
        );
        (*this).__base.__index = 0_u64 as u8;
    }
    unsafe fn __construct_19_1_const_struct_Bad_ref(
        this: LvalueRef<Self>,
        args: LvalueRef<Const<Bad>>,
    ) {
        let this = this.as_ptr() as *mut std_variant_int__Bad_;
        let args = args.as_ptr() as *const Bad;
        __cpp2rust_construct_31(
            LvalueRef::bind(
                (__cpp2rust_alternative_68(LvalueRef::bind(&mut (*this).__base.__all))).as_ptr()
                    as *mut Bad,
            ),
            LvalueRef::bind(args),
        );
        (*this).__base.__index = 1_u64 as u8;
    }
    unsafe fn __construct_19_0_int(this: LvalueRef<Self>, args: RvalueRef<i32>) {
        let this = this.as_ptr() as *mut std_variant_int__Bad_;
        let args = args.as_ptr() as *mut i32;
        __cpp2rust_construct_28(
            LvalueRef::bind(
                (__cpp2rust_alternative_67(LvalueRef::bind(&mut (*this).__base.__all))).as_ptr()
                    as *mut i32,
            ),
            RvalueRef::bind(args),
        );
        (*this).__base.__index = 0_u64 as u8;
    }
    unsafe fn __copy_20_0(this: LvalueRef<Self>, other: LvalueRef<Const<std_variant_int__Bad_>>) {
        let this = this.as_ptr() as *mut std_variant_int__Bad_;
        let other = other.as_ptr() as *const std_variant_int__Bad_;
        {
            if ((*other).__base.__index as u64) == (0_u64) {
                std_variant_int__Bad_::__construct_19_0_const_int_ref(
                    LvalueRef::bind(this),
                    LvalueRef::bind(
                        (__cpp2rust_alternative_69(LvalueRef::bind(&(*other).__base.__all)))
                            .as_ptr() as *const i32,
                    ),
                );
            } else {
                std_variant_int__Bad_::__copy_20_1(LvalueRef::bind(this), LvalueRef::bind(other));
            }
        }
    }
    unsafe fn __copy_20_1(this: LvalueRef<Self>, other: LvalueRef<Const<std_variant_int__Bad_>>) {
        let this = this.as_ptr() as *mut std_variant_int__Bad_;
        let other = other.as_ptr() as *const std_variant_int__Bad_;
        {
            if ((*other).__base.__index as u64) == (1_u64) {
                std_variant_int__Bad_::__construct_19_1_const_struct_Bad_ref(
                    LvalueRef::bind(this),
                    LvalueRef::bind(
                        (__cpp2rust_alternative_70(LvalueRef::bind(&(*other).__base.__all)))
                            .as_ptr() as *const Bad,
                    ),
                );
            } else {
                std_variant_int__Bad_::__copy_20_2(LvalueRef::bind(this), LvalueRef::bind(other));
            }
        }
    }
    unsafe fn __copy_20_2(this: LvalueRef<Self>, other: LvalueRef<Const<std_variant_int__Bad_>>) {
        let this = this.as_ptr() as *mut std_variant_int__Bad_;
        let other = other.as_ptr() as *const std_variant_int__Bad_;
        {}
    }
}
impl std_variant_int__std_basic_string_char__ {
    pub unsafe fn construct_1(this: *mut Self) {
        std___cpp2rust_variant_storage_false__int__std_basic_string_char__::constructor_2_1(
            &raw mut (*this).__base,
            *std::cell::LazyCell::force_mut(&mut *&raw mut in_place_index_1),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
    }
}
impl std_variant_int__std_basic_string_char__ {
    pub unsafe fn constructor_4_2(this: *mut Self, value: RvalueRef<i32>) {
        let value = value.as_ptr() as *mut i32;
        std___cpp2rust_variant_storage_false__int__std_basic_string_char__::constructor_2_2(
            &raw mut (*this).__base,
            *std::cell::LazyCell::force_mut(&mut *&raw mut in_place_index_1),
            RvalueRef::bind(value),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
    }
}
impl std_variant_int__std_basic_string_char__ {
    pub unsafe fn constructor_4_3(this: *mut Self, value: *const [libc::c_char; 4]) {
        std___cpp2rust_variant_storage_false__int__std_basic_string_char__::constructor_2_3(
            &raw mut (*this).__base,
            *std::cell::LazyCell::force_mut(&mut *&raw mut in_place_index_2),
            value,
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
    }
}
impl std_variant_int__std_basic_string_char__ {
    pub unsafe fn constructor_4_4(this: *mut Self, value: *const [libc::c_char; 2]) {
        std___cpp2rust_variant_storage_false__int__std_basic_string_char__::constructor_2_4(
            &raw mut (*this).__base,
            *std::cell::LazyCell::force_mut(&mut *&raw mut in_place_index_2),
            value,
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
    }
}
static mut __trivial_71: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { (true) && (false) });
static mut __copies_73: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { (true) && (true) });
static mut __moves_75: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { (true) && (true) });
static mut __copy_assigns_77: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { (true) && ((true) && (true)) });
static mut __move_assigns_79: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { (true) && ((true) && (true)) });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible)]
pub struct std_variant_int__std_basic_string_char__ {
    pub __base: std___cpp2rust_variant_storage_false__int__std_basic_string_char__,
}
impl std_variant_int__std_basic_string_char__ {
    pub unsafe fn constructor_2(
        this: *mut Self,
        other: LvalueRef<Const<std_variant_int__std_basic_string_char__>>,
    ) {
        let other = other.as_ptr() as *const std_variant_int__std_basic_string_char__;
        std___cpp2rust_variant_storage_false__int__std_basic_string_char__::constructor_1(
            &raw mut (*this).__base,
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
        std_variant_int__std_basic_string_char__::__copy_20_0(
            LvalueRef::bind(this),
            LvalueRef::bind(other),
        );
    }
    pub unsafe fn constructor_3(
        this: *mut Self,
        other: RvalueRef<std_variant_int__std_basic_string_char__>,
    ) {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let other = other.as_ptr() as *mut std_variant_int__std_basic_string_char__;
        std___cpp2rust_variant_storage_false__int__std_basic_string_char__::constructor_1(
            &raw mut (*this).__base,
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
        std_variant_int__std_basic_string_char__::__move_21_0(
            LvalueRef::bind(this),
            LvalueRef::bind(other),
        );
    }
    pub unsafe fn valueless_by_exception(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.as_ptr() as *const std_variant_int__std_basic_string_char__;
        return ((*this).__base.__index as i32) == (((18446744073709551615 as usize) as u8) as i32);
    }
    pub unsafe fn index(this: LvalueRef<Const<Self>>) -> usize {
        let this = this.as_ptr() as *const std_variant_int__std_basic_string_char__;
        return if std_variant_int__std_basic_string_char__::valueless_by_exception(LvalueRef::bind(
            this,
        )) {
            18446744073709551615 as usize
        } else {
            (*this).__base.__index as usize
        };
    }
    pub unsafe fn emplace_12_0_const_int_ref_0(
        this: LvalueRef<Self>,
        args: LvalueRef<Const<i32>>,
    ) -> LvalueRef<i32> {
        let this = this.as_ptr() as *mut std_variant_int__std_basic_string_char__;
        let args = args.as_ptr() as *const i32;
        {
            std___cpp2rust_variant_storage_false__int__std_basic_string_char__::__reset(
                LvalueRef::bind(&raw mut (*this).__base),
            );
            std_variant_int__std_basic_string_char__::__construct_19_0_const_int_ref(
                LvalueRef::bind(this),
                LvalueRef::bind(args),
            );
        }
        return LvalueRef::bind(
            (__cpp2rust_alternative_81(LvalueRef::bind(&mut (*this).__base.__all))).as_ptr()
                as *mut i32,
        );
    }
    pub unsafe fn emplace_12_1_class_std_basic_string_char__0(
        this: LvalueRef<Self>,
        args: RvalueRef<Vec<libc::c_char>>,
    ) -> LvalueRef<Vec<libc::c_char>> {
        let this = this.as_ptr() as *mut std_variant_int__std_basic_string_char__;
        let args = args.as_ptr() as *mut Vec<libc::c_char>;
        {
            std___cpp2rust_variant_storage_false__int__std_basic_string_char__::__reset(
                LvalueRef::bind(&raw mut (*this).__base),
            );
            std_variant_int__std_basic_string_char__::__construct_19_1_class_std_basic_string_char_(
                LvalueRef::bind(this),
                RvalueRef::bind(args),
            );
        }
        return LvalueRef::bind(
            (__cpp2rust_alternative_82(LvalueRef::bind(&mut (*this).__base.__all))).as_ptr()
                as *mut Vec<libc::c_char>,
        );
    }
    unsafe fn __construct_19_0_int(this: LvalueRef<Self>, args: RvalueRef<i32>) {
        let this = this.as_ptr() as *mut std_variant_int__std_basic_string_char__;
        let args = args.as_ptr() as *mut i32;
        __cpp2rust_construct_28(
            LvalueRef::bind(
                (__cpp2rust_alternative_81(LvalueRef::bind(&mut (*this).__base.__all))).as_ptr()
                    as *mut i32,
            ),
            RvalueRef::bind(args),
        );
        (*this).__base.__index = 0_u64 as u8;
    }
    unsafe fn __construct_19_1_class_std_basic_string_char_(
        this: LvalueRef<Self>,
        args: RvalueRef<Vec<libc::c_char>>,
    ) {
        let this = this.as_ptr() as *mut std_variant_int__std_basic_string_char__;
        let args = args.as_ptr() as *mut Vec<libc::c_char>;
        __cpp2rust_construct_32(
            LvalueRef::bind(
                (__cpp2rust_alternative_82(LvalueRef::bind(&mut (*this).__base.__all))).as_ptr()
                    as *mut Vec<libc::c_char>,
            ),
            RvalueRef::bind(args),
        );
        (*this).__base.__index = 1_u64 as u8;
    }
    unsafe fn __construct_19_0_const_int_ref(this: LvalueRef<Self>, args: LvalueRef<Const<i32>>) {
        let this = this.as_ptr() as *mut std_variant_int__std_basic_string_char__;
        let args = args.as_ptr() as *const i32;
        __cpp2rust_construct_27(
            LvalueRef::bind(
                (__cpp2rust_alternative_81(LvalueRef::bind(&mut (*this).__base.__all))).as_ptr()
                    as *mut i32,
            ),
            LvalueRef::bind(args),
        );
        (*this).__base.__index = 0_u64 as u8;
    }
    unsafe fn __construct_19_1_const_class_std_basic_string_char__ref(
        this: LvalueRef<Self>,
        args: LvalueRef<Const<Vec<libc::c_char>>>,
    ) {
        let this = this.as_ptr() as *mut std_variant_int__std_basic_string_char__;
        let args = args.as_ptr() as *const Vec<libc::c_char>;
        __cpp2rust_construct_34(
            LvalueRef::bind(
                (__cpp2rust_alternative_82(LvalueRef::bind(&mut (*this).__base.__all))).as_ptr()
                    as *mut Vec<libc::c_char>,
            ),
            LvalueRef::bind(args),
        );
        (*this).__base.__index = 1_u64 as u8;
    }
    unsafe fn __copy_20_0(
        this: LvalueRef<Self>,
        other: LvalueRef<Const<std_variant_int__std_basic_string_char__>>,
    ) {
        let this = this.as_ptr() as *mut std_variant_int__std_basic_string_char__;
        let other = other.as_ptr() as *const std_variant_int__std_basic_string_char__;
        {
            if ((*other).__base.__index as u64) == (0_u64) {
                std_variant_int__std_basic_string_char__::__construct_19_0_const_int_ref(
                    LvalueRef::bind(this),
                    LvalueRef::bind(
                        (__cpp2rust_alternative_83(LvalueRef::bind(&(*other).__base.__all)))
                            .as_ptr() as *const i32,
                    ),
                );
            } else {
                std_variant_int__std_basic_string_char__::__copy_20_1(
                    LvalueRef::bind(this),
                    LvalueRef::bind(other),
                );
            }
        }
    }
    unsafe fn __copy_20_1(
        this: LvalueRef<Self>,
        other: LvalueRef<Const<std_variant_int__std_basic_string_char__>>,
    ) {
        let this = this.as_ptr() as *mut std_variant_int__std_basic_string_char__;
        let other = other.as_ptr() as *const std_variant_int__std_basic_string_char__;
        {
            if ((*other).__base.__index as u64) == (1_u64) {
                std_variant_int__std_basic_string_char__::__construct_19_1_const_class_std_basic_string_char__ref ( LvalueRef::bind(this ) , LvalueRef ::bind (  (__cpp2rust_alternative_84 ( LvalueRef ::bind ( & ( * other ) . __base . __all ) , ) ).as_ptr() as *const Vec<libc::c_char>   ) , ) ;
            } else {
                std_variant_int__std_basic_string_char__::__copy_20_2(
                    LvalueRef::bind(this),
                    LvalueRef::bind(other),
                );
            }
        }
    }
    unsafe fn __copy_20_2(
        this: LvalueRef<Self>,
        other: LvalueRef<Const<std_variant_int__std_basic_string_char__>>,
    ) {
        let this = this.as_ptr() as *mut std_variant_int__std_basic_string_char__;
        let other = other.as_ptr() as *const std_variant_int__std_basic_string_char__;
        {}
    }
    unsafe fn __move_21_0(
        this: LvalueRef<Self>,
        other: LvalueRef<std_variant_int__std_basic_string_char__>,
    ) {
        let this = this.as_ptr() as *mut std_variant_int__std_basic_string_char__;
        let other = other.as_ptr() as *mut std_variant_int__std_basic_string_char__;
        {
            if ((*other).__base.__index as u64) == (0_u64) {
                std_variant_int__std_basic_string_char__::__construct_19_0_int(
                    LvalueRef::bind(this),
                    RvalueRef::bind(
                        (__cpp2rust_alternative_81(LvalueRef::bind(&mut (*other).__base.__all)))
                            .as_ptr() as *mut i32,
                    ),
                );
            } else {
                std_variant_int__std_basic_string_char__::__move_21_1(
                    LvalueRef::bind(this),
                    LvalueRef::bind(other),
                );
            }
        }
    }
    unsafe fn __move_21_1(
        this: LvalueRef<Self>,
        other: LvalueRef<std_variant_int__std_basic_string_char__>,
    ) {
        let this = this.as_ptr() as *mut std_variant_int__std_basic_string_char__;
        let other = other.as_ptr() as *mut std_variant_int__std_basic_string_char__;
        {
            if ((*other).__base.__index as u64) == (1_u64) {
                std_variant_int__std_basic_string_char__::__construct_19_1_class_std_basic_string_char_ ( LvalueRef::bind(this ) , RvalueRef ::bind (  (__cpp2rust_alternative_82 ( LvalueRef ::bind ( & mut ( * other ) . __base . __all ) , ) ).as_ptr() as *mut Vec<libc::c_char>   ) , ) ;
            } else {
                std_variant_int__std_basic_string_char__::__move_21_2(
                    LvalueRef::bind(this),
                    LvalueRef::bind(other),
                );
            }
        }
    }
    unsafe fn __move_21_2(
        this: LvalueRef<Self>,
        other: LvalueRef<std_variant_int__std_basic_string_char__>,
    ) {
        let this = this.as_ptr() as *mut std_variant_int__std_basic_string_char__;
        let other = other.as_ptr() as *mut std_variant_int__std_basic_string_char__;
        {}
    }
    unsafe fn __emplace_copy_22_0(
        this: LvalueRef<Self>,
        other: LvalueRef<Const<std_variant_int__std_basic_string_char__>>,
    ) {
        let this = this.as_ptr() as *mut std_variant_int__std_basic_string_char__;
        let other = other.as_ptr() as *const std_variant_int__std_basic_string_char__;
        {
            if ((*other).__base.__index as u64) != (0_u64) {
                std_variant_int__std_basic_string_char__::__emplace_copy_22_1(
                    LvalueRef::bind(this),
                    LvalueRef::bind(other),
                );
            } else {
                std_variant_int__std_basic_string_char__::emplace_12_0_const_int_ref_0(
                    LvalueRef::bind(this),
                    LvalueRef::bind(
                        (__cpp2rust_alternative_83(LvalueRef::bind(&(*other).__base.__all)))
                            .as_ptr() as *const i32,
                    ),
                );
            }
        }
    }
    unsafe fn __emplace_copy_22_1(
        this: LvalueRef<Self>,
        other: LvalueRef<Const<std_variant_int__std_basic_string_char__>>,
    ) {
        let this = this.as_ptr() as *mut std_variant_int__std_basic_string_char__;
        let other = other.as_ptr() as *const std_variant_int__std_basic_string_char__;
        {
            if ((*other).__base.__index as u64) != (1_u64) {
                std_variant_int__std_basic_string_char__::__emplace_copy_22_2(
                    LvalueRef::bind(this),
                    LvalueRef::bind(other),
                );
            } else {
                {
                    temporary!(__tmp_12: Vec<libc::c_char> = ZeroInitialization::zero_init());
                    {
                        let __object = this;
                        temporary!(
                            __tmp_12 = (*((__cpp2rust_alternative_84(LvalueRef::bind(
                                &(*other).__base.__all
                            ),))
                            .as_ptr()
                                as *const Vec<libc::c_char>))
                                .clone()
                        );
                        std_variant_int__std_basic_string_char__::emplace_12_1_class_std_basic_string_char__0 ( LvalueRef::bind(__object) , RvalueRef ::bind ( & mut __tmp_12 ) , )
                    }
                };
            }
        }
    }
    unsafe fn __emplace_copy_22_2(
        this: LvalueRef<Self>,
        other: LvalueRef<Const<std_variant_int__std_basic_string_char__>>,
    ) {
        let this = this.as_ptr() as *mut std_variant_int__std_basic_string_char__;
        let other = other.as_ptr() as *const std_variant_int__std_basic_string_char__;
        {
            std___cpp2rust_variant_storage_false__int__std_basic_string_char__::__reset(
                LvalueRef::bind(&raw mut (*this).__base),
            );
        }
    }
    unsafe fn __assign_23_0(
        this: LvalueRef<Self>,
        other: LvalueRef<Const<std_variant_int__std_basic_string_char__>>,
    ) {
        let this = this.as_ptr() as *mut std_variant_int__std_basic_string_char__;
        let other = other.as_ptr() as *const std_variant_int__std_basic_string_char__;
        {
            if ((*this).__base.__index as u64) == (0_u64) {
                (*((__cpp2rust_alternative_81(LvalueRef::bind(&mut (*this).__base.__all))).as_ptr()
                    as *mut i32)) =
                    *((__cpp2rust_alternative_83(LvalueRef::bind(&(*other).__base.__all))).as_ptr()
                        as *const i32);
            } else {
                std_variant_int__std_basic_string_char__::__assign_23_1(
                    LvalueRef::bind(this),
                    LvalueRef::bind(other),
                );
            }
        }
    }
    unsafe fn __assign_23_1(
        this: LvalueRef<Self>,
        other: LvalueRef<Const<std_variant_int__std_basic_string_char__>>,
    ) {
        let this = this.as_ptr() as *mut std_variant_int__std_basic_string_char__;
        let other = other.as_ptr() as *const std_variant_int__std_basic_string_char__;
        {
            if ((*this).__base.__index as u64) == (1_u64) {
                match (
                    ((__cpp2rust_alternative_82(LvalueRef::bind(&mut (*this).__base.__all)))
                        .as_ptr() as *mut Vec<libc::c_char>)
                        as *mut Vec<libc::c_char>,
                    ((__cpp2rust_alternative_84(LvalueRef::bind(&(*other).__base.__all))).as_ptr()
                        as *const Vec<libc::c_char>)
                        as *const Vec<libc::c_char>,
                ) {
                    (__tmp_13, __tmp_14) => {
                        (*__tmp_13) = (*__tmp_14).clone();
                    }
                };
            } else {
                std_variant_int__std_basic_string_char__::__assign_23_2(
                    LvalueRef::bind(this),
                    LvalueRef::bind(other),
                );
            }
        }
    }
    unsafe fn __assign_23_2(
        this: LvalueRef<Self>,
        other: LvalueRef<Const<std_variant_int__std_basic_string_char__>>,
    ) {
        let this = this.as_ptr() as *mut std_variant_int__std_basic_string_char__;
        let other = other.as_ptr() as *const std_variant_int__std_basic_string_char__;
        {}
    }
    unsafe fn __assign_moved_24_0(
        this: LvalueRef<Self>,
        other: LvalueRef<std_variant_int__std_basic_string_char__>,
    ) {
        let this = this.as_ptr() as *mut std_variant_int__std_basic_string_char__;
        let other = other.as_ptr() as *mut std_variant_int__std_basic_string_char__;
        {
            if ((*this).__base.__index as u64) == (0_u64) {
                (*((__cpp2rust_alternative_81(LvalueRef::bind(&mut (*this).__base.__all))).as_ptr()
                    as *mut i32)) =
                    *((__cpp2rust_alternative_81(LvalueRef::bind(&mut (*other).__base.__all)))
                        .as_ptr() as *mut i32);
            } else {
                std_variant_int__std_basic_string_char__::__assign_moved_24_1(
                    LvalueRef::bind(this),
                    LvalueRef::bind(other),
                );
            }
        }
    }
    unsafe fn __assign_moved_24_1(
        this: LvalueRef<Self>,
        other: LvalueRef<std_variant_int__std_basic_string_char__>,
    ) {
        let this = this.as_ptr() as *mut std_variant_int__std_basic_string_char__;
        let other = other.as_ptr() as *mut std_variant_int__std_basic_string_char__;
        {
            if ((*this).__base.__index as u64) == (1_u64) {
                match (
                    ((__cpp2rust_alternative_82(LvalueRef::bind(&mut (*this).__base.__all)))
                        .as_ptr() as *mut Vec<libc::c_char>)
                        as *mut Vec<libc::c_char>,
                    ((__cpp2rust_alternative_82(LvalueRef::bind(&mut (*other).__base.__all)))
                        .as_ptr() as *mut Vec<libc::c_char>)
                        as *mut Vec<libc::c_char>,
                ) {
                    (__tmp_15, __tmp_16) => {
                        (*__tmp_15) = std::mem::replace(&mut (*__tmp_16), vec![0]);
                    }
                };
            } else {
                std_variant_int__std_basic_string_char__::__assign_moved_24_2(
                    LvalueRef::bind(this),
                    LvalueRef::bind(other),
                );
            }
        }
    }
    unsafe fn __assign_moved_24_2(
        this: LvalueRef<Self>,
        other: LvalueRef<std_variant_int__std_basic_string_char__>,
    ) {
        let this = this.as_ptr() as *mut std_variant_int__std_basic_string_char__;
        let other = other.as_ptr() as *mut std_variant_int__std_basic_string_char__;
        {}
    }
}
impl CopyAssignable for std_variant_int__std_basic_string_char__ {
    unsafe fn copy_assign(
        this: LvalueRef<Self>,
        other: LvalueRef<Const<std_variant_int__std_basic_string_char__>>,
    ) -> LvalueRef<std_variant_int__std_basic_string_char__> {
        let this = this.as_ptr() as *mut std_variant_int__std_basic_string_char__;
        let other = other.as_ptr() as *const std_variant_int__std_basic_string_char__;
        if ((*this).__base.__index as i32) == ((*other).__base.__index as i32) {
            std_variant_int__std_basic_string_char__::__assign_23_0(
                LvalueRef::bind(this),
                LvalueRef::bind(other),
            );
        } else {
            std_variant_int__std_basic_string_char__::__emplace_copy_22_0(
                LvalueRef::bind(this),
                LvalueRef::bind(other),
            );
        }
        return LvalueRef::bind(&mut (*this));
    }
}
impl MoveAssignable for std_variant_int__std_basic_string_char__ {
    unsafe fn move_assign(
        this: LvalueRef<Self>,
        other: RvalueRef<std_variant_int__std_basic_string_char__>,
    ) -> LvalueRef<std_variant_int__std_basic_string_char__> {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.as_ptr() as *mut std_variant_int__std_basic_string_char__;
        let other = other.as_ptr() as *mut std_variant_int__std_basic_string_char__;
        if ((*this).__base.__index as i32) == ((*other).__base.__index as i32) {
            std_variant_int__std_basic_string_char__::__assign_moved_24_0(
                LvalueRef::bind(this),
                LvalueRef::bind(other),
            );
        } else {
            std___cpp2rust_variant_storage_false__int__std_basic_string_char__::__reset(
                LvalueRef::bind(&raw mut (*this).__base),
            );
            std_variant_int__std_basic_string_char__::__move_21_0(
                LvalueRef::bind(this),
                LvalueRef::bind(other),
            );
        }
        return LvalueRef::bind(&mut (*this));
    }
}
static mut __trivial_85: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { (true) && (false) });
static mut __copies_87: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { (true) && (true) });
static mut __moves_89: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { (true) && (true) });
static mut __copy_assigns_91: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { (true) && ((true) && (true)) });
static mut __move_assigns_93: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { (true) && ((true) && (true)) });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible)]
pub struct std_variant_bool__std_basic_string_char__ {
    pub __base: std___cpp2rust_variant_storage_false__bool__std_basic_string_char__,
}
impl std_variant_bool__std_basic_string_char__ {}
impl std_variant_std_vector_int__std_allocator_int____int_ {
    pub unsafe fn constructor_8_1(
        this: *mut Self,
        mut _a0: std_in_place_index_t_0_,
        list: ParameterObject<CxxInitializerList<i32>>,
    ) {
        let list = list.as_ptr() as *mut CxxInitializerList<i32>;
        std___cpp2rust_variant_storage_false__std_vector_int__std_allocator_int____int_::constructor_2_1(&raw mut (*this).__base,  *std::cell::LazyCell::force_mut(&mut *&raw mut in_place_index_1)  , LvalueRef::bind(list )) ;
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
    }
}
static mut __trivial_95: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { (false) && (true) });
static mut __copies_97: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { (true) && (true) });
static mut __moves_99: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { (true) && (true) });
static mut __copy_assigns_101: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { (true) && ((true) && (true)) });
static mut __move_assigns_103: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { (true) && ((true) && (true)) });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible)]
pub struct std_variant_std_vector_int__std_allocator_int____int_ {
    pub __base: std___cpp2rust_variant_storage_false__std_vector_int__std_allocator_int____int_,
}
impl std_variant_std_vector_int__std_allocator_int____int_ {
    pub unsafe fn valueless_by_exception(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.as_ptr() as *const std_variant_std_vector_int__std_allocator_int____int_;
        return ((*this).__base.__index as i32) == (((18446744073709551615 as usize) as u8) as i32);
    }
    pub unsafe fn index(this: LvalueRef<Const<Self>>) -> usize {
        let this = this.as_ptr() as *const std_variant_std_vector_int__std_allocator_int____int_;
        return if std_variant_std_vector_int__std_allocator_int____int_::valueless_by_exception(
            LvalueRef::bind(this),
        ) {
            18446744073709551615 as usize
        } else {
            (*this).__base.__index as usize
        };
    }
    pub unsafe fn emplace_13_0_int_class_std_allocator_int__0(
        this: LvalueRef<Self>,
        list: ParameterObject<CxxInitializerList<i32>>,
        args: RvalueRef<CxxAllocator<i32>>,
    ) -> LvalueRef<CxxVector<i32>> {
        let list = list.as_ptr() as *mut CxxInitializerList<i32>;
        let this = this.as_ptr() as *mut std_variant_std_vector_int__std_allocator_int____int_;
        let args = args.as_ptr() as *mut CxxAllocator<i32>;
        {
            object!(value, CxxVector<i32>, |value| Constructor::construct(
                value,
                ((&mut ((*list).clone())).bind_parameter_object(),)
            ));
            std___cpp2rust_variant_storage_false__std_vector_int__std_allocator_int____int_::__reset ( LvalueRef::bind(&raw mut ( * this ) . __base ) , ) ;
            std_variant_std_vector_int__std_allocator_int____int_::__construct_19_0_class_std_vector_int_ ( LvalueRef::bind(this ) , RvalueRef ::bind ( & mut value ) , ) ;
        }
        return LvalueRef::bind(
            (__cpp2rust_alternative_105(LvalueRef::bind(&mut (*this).__base.__all))).as_ptr()
                as *mut CxxVector<i32>,
        );
    }
    pub unsafe fn emplace_15_class_std_vector_int__int_class_std_allocator_int__0(
        this: LvalueRef<Self>,
        list: ParameterObject<CxxInitializerList<i32>>,
        args: RvalueRef<CxxAllocator<i32>>,
    ) -> LvalueRef<CxxVector<i32>> {
        let list = list.as_ptr() as *mut CxxInitializerList<i32>;
        let this = this.as_ptr() as *mut std_variant_std_vector_int__std_allocator_int____int_;
        let args = args.as_ptr() as *mut CxxAllocator<i32>;
        {
            temporary!(__tmp_17: CxxInitializerList<i32> = ZeroInitialization::zero_init());
            return LvalueRef ::bind (  (  { temporary!(__tmp_17 = ( * list ) .clone() ); std_variant_std_vector_int__std_allocator_int____int_::emplace_13_0_int_class_std_allocator_int__0 ( LvalueRef::bind(this ) , ParameterObject::bind(& mut __tmp_17) , RvalueRef ::bind ( args ) , ) }   ).as_ptr() as *mut CxxVector<i32>   );
        };
    }
    unsafe fn __construct_19_0_class_std_vector_int_(
        this: LvalueRef<Self>,
        args: RvalueRef<CxxVector<i32>>,
    ) {
        let this = this.as_ptr() as *mut std_variant_std_vector_int__std_allocator_int____int_;
        let args = args.as_ptr() as *mut CxxVector<i32>;
        __cpp2rust_construct_33(
            LvalueRef::bind(
                (__cpp2rust_alternative_105(LvalueRef::bind(&mut (*this).__base.__all))).as_ptr()
                    as *mut CxxVector<i32>,
            ),
            RvalueRef::bind(args),
        );
        (*this).__base.__index = 0_u64 as u8;
    }
}
impl std_variant_std_monostate__std_mutex_ {
    pub unsafe fn construct_1(this: *mut Self) {
        std___cpp2rust_variant_storage_false__std_monostate__std_mutex_::constructor_2_1(
            &raw mut (*this).__base,
            *std::cell::LazyCell::force_mut(&mut *&raw mut in_place_index_1),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
    }
}
static mut __trivial_106: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { (true) && (false) });
static mut __copies_109: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { (true) && (false) });
static mut __moves_112: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { (true) && (false) });
static mut __copy_assigns_115: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { (false) && ((true) && (false)) });
static mut __move_assigns_118: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { (false) && ((true) && (false)) });
#[repr(C)]
#[derive(TypeTraits, CppRecord, Destructible)]
pub struct std_variant_std_monostate__std_mutex_ {
    pub __base: std___cpp2rust_variant_storage_false__std_monostate__std_mutex_,
}
impl std_variant_std_monostate__std_mutex_ {
    pub unsafe fn valueless_by_exception(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.as_ptr() as *const std_variant_std_monostate__std_mutex_;
        return ((*this).__base.__index as i32) == (((18446744073709551615 as usize) as u8) as i32);
    }
    pub unsafe fn index(this: LvalueRef<Const<Self>>) -> usize {
        let this = this.as_ptr() as *const std_variant_std_monostate__std_mutex_;
        return if std_variant_std_monostate__std_mutex_::valueless_by_exception(LvalueRef::bind(
            this,
        )) {
            18446744073709551615 as usize
        } else {
            (*this).__base.__index as usize
        };
    }
    pub unsafe fn emplace_12_1_0(this: LvalueRef<Self>) -> LvalueRef<std_mutex> {
        let this = this.as_ptr() as *mut std_variant_std_monostate__std_mutex_;
        {
            std___cpp2rust_variant_storage_false__std_monostate__std_mutex_::__reset(
                LvalueRef::bind(&raw mut (*this).__base),
            );
            std_variant_std_monostate__std_mutex_::__construct_19_1(LvalueRef::bind(this));
        }
        return LvalueRef::bind(
            (__cpp2rust_alternative_121(LvalueRef::bind(&mut (*this).__base.__all))).as_ptr()
                as *mut std_mutex,
        );
    }
    pub unsafe fn emplace_14_class_std_mutex_0(this: LvalueRef<Self>) -> LvalueRef<std_mutex> {
        let this = this.as_ptr() as *mut std_variant_std_monostate__std_mutex_;
        return LvalueRef::bind(
            (std_variant_std_monostate__std_mutex_::emplace_12_1_0(LvalueRef::bind(this))).as_ptr()
                as *mut std_mutex,
        );
    }
    unsafe fn __construct_19_1(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std_variant_std_monostate__std_mutex_;
        __cpp2rust_construct_35(LvalueRef::bind(
            (__cpp2rust_alternative_121(LvalueRef::bind(&mut (*this).__base.__all))).as_ptr()
                as *mut std_mutex,
        ));
        (*this).__base.__index = 1_u64 as u8;
    }
}
pub static mut variant_size_v_122: std::cell::LazyCell<usize> =
    std::cell::LazyCell::new(|| unsafe { (2 as u64) as usize });
pub static mut variant_size_v_124: std::cell::LazyCell<usize> =
    std::cell::LazyCell::new(|| unsafe { (2 as u64) as usize });
pub unsafe fn __cpp2rust_index_among_125() -> usize {
    {
        return (1_usize).wrapping_add(__cpp2rust_index_among_126() as usize);
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_index_among_126() -> usize {
    {
        return 0_usize;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_index_among_127() -> usize {
    {
        return 0_usize;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_index_among_128() -> usize {
    {
        return (1_usize).wrapping_add(__cpp2rust_index_among_129() as usize);
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_index_among_129() -> usize {
    {
        return 0_usize;
    }
    panic!("ub: non-void function does not return a value")
}
pub static mut __cpp2rust_moves_into_variant_130: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { false });
pub static mut __cpp2rust_moves_into_variant_132: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { false });
pub static mut __cpp2rust_moves_into_variant_133: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { false });
pub static mut __cpp2rust_moves_into_variant_134: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { true });
pub static mut __cpp2rust_moves_into_variant_136: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { false });
pub static mut __cpp2rust_moves_into_variant_137: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { true });
pub static mut __cpp2rust_is_made_first_138: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe {
        (false)
            || ((((false) && ((::std::mem::size_of::<T>()) <= (256_usize))) || (false))
                && (true)
                && (((true) && (true)) && ((true) && (true))))
    });
pub static mut __cpp2rust_is_made_first_142: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe {
        (true)
            || ((((true) && ((::std::mem::size_of::<i32>()) <= (256_usize))) || (false))
                && (true)
                && (((true) && (true)) && ((true) && (true))))
    });
pub static mut __cpp2rust_is_made_first_146: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe {
        (false)
            || ((((false) && ((::std::mem::size_of::<Bad>()) <= (256_usize))) || (false))
                && (false)
                && (((true) && (true)) && ((true) && (true))))
    });
pub static mut __cpp2rust_is_made_first_150: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe {
        (true)
            || ((((true) && ((::std::mem::size_of::<i32>()) <= (256_usize))) || (false))
                && (true)
                && (((true) && (true)) && ((true) && (true))))
    });
pub static mut __cpp2rust_is_made_first_151: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe {
        (false)
            || ((((false) && ((::std::mem::size_of::<CxxVector<i32>>()) <= (256_usize))) || (true))
                && (true)
                && (((true) && (true)) && ((true) && (true))))
    });
pub static mut __cpp2rust_is_made_first_155: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe {
        (false)
            || ((((false) && ((::std::mem::size_of::<std_mutex>()) <= (256_usize))) || (false))
                && (false)
                && (((true) && (true)) && ((false) && (false))))
    });
pub static mut __cpp2rust_is_made_first_159: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe {
        (false)
            || ((((false) && ((::std::mem::size_of::<Vec<libc::c_char>>()) <= (256_usize)))
                || (true))
                && (true)
                && (((true) && (true)) && ((true) && (true))))
    });
pub static mut __cpp2rust_is_made_first_163: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe {
        (true)
            || ((((true) && ((::std::mem::size_of::<i32>()) <= (256_usize))) || (false))
                && (true)
                && (((true) && (true)) && ((true) && (true))))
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
pub static mut __cpp2rust_is_trivial_alternative_40: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { (false) && (false) && (false) && (false) && (false) });
pub static mut __cpp2rust_is_trivial_alternative_39: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { (true) && (true) && (true) && (true) && (true) });
pub static mut __cpp2rust_is_trivial_alternative_58: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { (false) && (false) && (true) && (true) && (true) });
pub static mut __cpp2rust_is_trivial_alternative_108: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { (false) && (false) && (false) && (false) && (false) });
pub static mut __cpp2rust_is_trivial_alternative_72: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { (false) && (false) && (false) && (false) && (false) });
pub static mut __cpp2rust_is_trivial_alternative_86: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { (true) && (true) && (true) && (true) && (true) });
pub static mut __cpp2rust_is_trivial_alternative_96: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { (false) && (false) && (false) && (false) && (false) });
pub static mut __cpp2rust_is_trivial_alternative_107: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { (true) && (true) && (true) && (true) && (true) });
impl std___cpp2rust_union_false__int__T_ {
    pub unsafe fn construct_1(
        this: *mut Self,
        mut _a0: std_in_place_index_t_0_,
        args: RvalueRef<i32>,
    ) {
        let args = args.as_ptr() as *mut i32;
        this.write(std___cpp2rust_union_false__int__T_ { first: (*args) });
    }
}
impl std___cpp2rust_union_false__int__T_ {
    pub unsafe fn construct_2(
        this: *mut Self,
        mut _a0: std_in_place_index_t_1_,
        args: RvalueRef<T>,
    ) {
        let args = args.as_ptr() as *mut T;
        this.write(unsafe { std::mem::zeroed() });
        std___cpp2rust_union_false__T_::construct_1(
            (&raw const (*this).rest)
                .cast_mut()
                .cast::<std___cpp2rust_union_false__T_>(),
            *std::cell::LazyCell::force_mut(&mut *&raw mut in_place_index_1),
            RvalueRef::bind(args),
        );
    }
}
#[repr(C)]
#[derive(TypeTraits, CppRecord)]
pub union std___cpp2rust_union_false__int__T_ {
    pub none: libc::c_char,
    pub first: i32,
    pub rest: ::std::mem::ManuallyDrop<std___cpp2rust_union_false__T_>,
}
impl std___cpp2rust_union_false__int__T_ {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(std___cpp2rust_union_false__int__T_ {
            none: (0 as libc::c_char),
        });
    }
}
impl Destructible for std___cpp2rust_union_false__int__T_ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std___cpp2rust_union_false__int__T_;
    }
}
impl std___cpp2rust_union_false__T_ {
    pub unsafe fn construct_1(
        this: *mut Self,
        mut _a0: std_in_place_index_t_0_,
        args: RvalueRef<T>,
    ) {
        let args = args.as_ptr() as *mut T;
        this.write(unsafe { std::mem::zeroed() });
        T::constructor_3(
            (&raw const (*this).first).cast_mut().cast::<T>(),
            RvalueRef::bind(args),
        );
    }
}
#[repr(C)]
#[derive(TypeTraits, CppRecord)]
pub union std___cpp2rust_union_false__T_ {
    pub none: libc::c_char,
    pub first: ::std::mem::ManuallyDrop<T>,
    pub rest: std___cpp2rust_union_false_,
}
impl std___cpp2rust_union_false__T_ {}
impl Destructible for std___cpp2rust_union_false__T_ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std___cpp2rust_union_false__T_;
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
impl std___cpp2rust_union_true__int__Bad_ {
    pub unsafe fn construct_1(this: *mut Self, mut _a0: std_in_place_index_t_0_) {
        this.write(std___cpp2rust_union_true__int__Bad_ { first: 0_i32 });
    }
}
#[repr(C)]
#[derive(TypeTraits, CppRecord, Destructible, TriviallyDestructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub union std___cpp2rust_union_true__int__Bad_ {
    pub none: libc::c_char,
    pub first: i32,
    pub rest: ::std::mem::ManuallyDrop<std___cpp2rust_union_true__Bad_>,
}
impl std___cpp2rust_union_true__int__Bad_ {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(std___cpp2rust_union_true__int__Bad_ {
            none: (0 as libc::c_char),
        });
    }
}
#[repr(C)]
#[derive(TypeTraits, CppRecord, Destructible, TriviallyDestructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub union std___cpp2rust_union_true__Bad_ {
    pub none: libc::c_char,
    pub first: ::std::mem::ManuallyDrop<Bad>,
    pub rest: std___cpp2rust_union_true_,
}
impl std___cpp2rust_union_true__Bad_ {}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub union std___cpp2rust_union_true_ {
    __empty: u8,
}
#[repr(C)]
#[derive(TypeTraits, CppRecord)]
pub union std___cpp2rust_union_false__std_mutex_ {
    pub none: libc::c_char,
    pub first: ::std::mem::ManuallyDrop<std_mutex>,
    pub rest: std___cpp2rust_union_false_,
}
impl std___cpp2rust_union_false__std_mutex_ {}
impl std___cpp2rust_union_false__int__std_basic_string_char__ {
    pub unsafe fn construct_1(
        this: *mut Self,
        mut _a0: std_in_place_index_t_0_,
        args: RvalueRef<i32>,
    ) {
        let args = args.as_ptr() as *mut i32;
        this.write(std___cpp2rust_union_false__int__std_basic_string_char__ { first: (*args) });
    }
}
impl std___cpp2rust_union_false__int__std_basic_string_char__ {
    pub unsafe fn construct_2(this: *mut Self, mut _a0: std_in_place_index_t_0_) {
        this.write(std___cpp2rust_union_false__int__std_basic_string_char__ { first: 0_i32 });
    }
}
impl std___cpp2rust_union_false__int__std_basic_string_char__ {
    pub unsafe fn construct_3(
        this: *mut Self,
        mut _a0: std_in_place_index_t_1_,
        args: *const [libc::c_char; 4],
    ) {
        this.write(unsafe { std::mem::zeroed() });
        std___cpp2rust_union_false__std_basic_string_char__::construct_1(
            (&raw const (*this).rest)
                .cast_mut()
                .cast::<std___cpp2rust_union_false__std_basic_string_char__>(),
            *std::cell::LazyCell::force_mut(&mut *&raw mut in_place_index_1),
            args,
        );
    }
}
impl std___cpp2rust_union_false__int__std_basic_string_char__ {
    pub unsafe fn construct_4(
        this: *mut Self,
        mut _a0: std_in_place_index_t_1_,
        args: *const [libc::c_char; 2],
    ) {
        this.write(unsafe { std::mem::zeroed() });
        std___cpp2rust_union_false__std_basic_string_char__::construct_2(
            (&raw const (*this).rest)
                .cast_mut()
                .cast::<std___cpp2rust_union_false__std_basic_string_char__>(),
            *std::cell::LazyCell::force_mut(&mut *&raw mut in_place_index_1),
            args,
        );
    }
}
#[repr(C)]
#[derive(TypeTraits, CppRecord)]
pub union std___cpp2rust_union_false__int__std_basic_string_char__ {
    pub none: libc::c_char,
    pub first: i32,
    pub rest: ::std::mem::ManuallyDrop<std___cpp2rust_union_false__std_basic_string_char__>,
}
impl std___cpp2rust_union_false__int__std_basic_string_char__ {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(std___cpp2rust_union_false__int__std_basic_string_char__ {
            none: (0 as libc::c_char),
        });
    }
}
impl Destructible for std___cpp2rust_union_false__int__std_basic_string_char__ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std___cpp2rust_union_false__int__std_basic_string_char__;
    }
}
impl std___cpp2rust_union_false__std_basic_string_char__ {
    pub unsafe fn construct_1(
        this: *mut Self,
        mut _a0: std_in_place_index_t_0_,
        args: *const [libc::c_char; 4],
    ) {
        this.write(std___cpp2rust_union_false__std_basic_string_char__ {
            first: ::std::mem::ManuallyDrop::new({
                let mut __tmp_18 = { (*args).as_ptr() };
                std::slice::from_raw_parts(
                    __tmp_18,
                    (0..).take_while(|&i| *(__tmp_18).add(i) != 0).count() + 1,
                )
                .to_vec()
            }),
        });
    }
}
impl std___cpp2rust_union_false__std_basic_string_char__ {
    pub unsafe fn construct_2(
        this: *mut Self,
        mut _a0: std_in_place_index_t_0_,
        args: *const [libc::c_char; 2],
    ) {
        this.write(std___cpp2rust_union_false__std_basic_string_char__ {
            first: ::std::mem::ManuallyDrop::new({
                let mut __tmp_19 = { (*args).as_ptr() };
                std::slice::from_raw_parts(
                    __tmp_19,
                    (0..).take_while(|&i| *(__tmp_19).add(i) != 0).count() + 1,
                )
                .to_vec()
            }),
        });
    }
}
#[repr(C)]
#[derive(TypeTraits, CppRecord)]
pub union std___cpp2rust_union_false__std_basic_string_char__ {
    pub none: libc::c_char,
    pub first: ::std::mem::ManuallyDrop<Vec<libc::c_char>>,
    pub rest: std___cpp2rust_union_false_,
}
impl std___cpp2rust_union_false__std_basic_string_char__ {}
impl Destructible for std___cpp2rust_union_false__std_basic_string_char__ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std___cpp2rust_union_false__std_basic_string_char__;
    }
}
#[repr(C)]
#[derive(TypeTraits, CppRecord)]
pub union std___cpp2rust_union_false__bool__std_basic_string_char__ {
    pub none: libc::c_char,
    pub first: bool,
    pub rest: ::std::mem::ManuallyDrop<std___cpp2rust_union_false__std_basic_string_char__>,
}
impl std___cpp2rust_union_false__bool__std_basic_string_char__ {}
impl std___cpp2rust_union_false__std_vector_int__std_allocator_int____int_ {
    pub unsafe fn construct_1(
        this: *mut Self,
        mut _a0: std_in_place_index_t_0_,
        args: LvalueRef<CxxInitializerList<i32>>,
    ) {
        let args = args.as_ptr() as *mut CxxInitializerList<i32>;
        this.write(unsafe { std::mem::zeroed() });
        Constructor::construct(
            (&raw const (*this).first)
                .cast_mut()
                .cast::<CxxVector<i32>>(),
            ((&mut ((*args).clone())).bind_parameter_object(),),
        );
    }
}
#[repr(C)]
#[derive(TypeTraits, CppRecord)]
pub union std___cpp2rust_union_false__std_vector_int__std_allocator_int____int_ {
    pub none: libc::c_char,
    pub first: ::std::mem::ManuallyDrop<CxxVector<i32>>,
    pub rest: ::std::mem::ManuallyDrop<std___cpp2rust_union_false__int_>,
}
impl std___cpp2rust_union_false__std_vector_int__std_allocator_int____int_ {}
impl Destructible for std___cpp2rust_union_false__std_vector_int__std_allocator_int____int_ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = this.as_ptr()
            as *mut std___cpp2rust_union_false__std_vector_int__std_allocator_int____int_;
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
pub union std___cpp2rust_union_false__int_ {
    pub none: libc::c_char,
    pub first: i32,
    pub rest: std___cpp2rust_union_false_,
}
impl std___cpp2rust_union_false__int_ {}
impl std___cpp2rust_union_false__std_monostate__std_mutex_ {
    pub unsafe fn construct_1(this: *mut Self, mut _a0: std_in_place_index_t_0_) {
        this.write(std___cpp2rust_union_false__std_monostate__std_mutex_ {
            first: <std_monostate>::default(),
        });
    }
}
#[repr(C)]
#[derive(TypeTraits, CppRecord)]
pub union std___cpp2rust_union_false__std_monostate__std_mutex_ {
    pub none: libc::c_char,
    pub first: std_monostate,
    pub rest: ::std::mem::ManuallyDrop<std___cpp2rust_union_false__std_mutex_>,
}
impl std___cpp2rust_union_false__std_monostate__std_mutex_ {}
impl Destructible for std___cpp2rust_union_false__std_monostate__std_mutex_ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std___cpp2rust_union_false__std_monostate__std_mutex_;
    }
}
pub unsafe fn __cpp2rust_alternative_53(
    all: LvalueRef<std___cpp2rust_union_false__int__T_>,
) -> LvalueRef<T> {
    let all = all.as_ptr() as *mut std___cpp2rust_union_false__int__T_;
    {
        return LvalueRef::bind(
            (__cpp2rust_alternative_204(LvalueRef::bind(
                &mut (*(&raw const (*all).rest)
                    .cast_mut()
                    .cast::<std___cpp2rust_union_false__T_>()),
            )))
            .as_ptr() as *mut T,
        );
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_alternative_204(
    all: LvalueRef<std___cpp2rust_union_false__T_>,
) -> LvalueRef<T> {
    let all = all.as_ptr() as *mut std___cpp2rust_union_false__T_;
    {
        return LvalueRef::bind(&mut (*(&raw const (*all).first).cast_mut().cast::<T>()));
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_alternative_68(
    all: LvalueRef<std___cpp2rust_union_true__int__Bad_>,
) -> LvalueRef<Bad> {
    let all = all.as_ptr() as *mut std___cpp2rust_union_true__int__Bad_;
    {
        return LvalueRef::bind(
            (__cpp2rust_alternative_205(LvalueRef::bind(
                &mut (*(&raw const (*all).rest)
                    .cast_mut()
                    .cast::<std___cpp2rust_union_true__Bad_>()),
            )))
            .as_ptr() as *mut Bad,
        );
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_alternative_205(
    all: LvalueRef<std___cpp2rust_union_true__Bad_>,
) -> LvalueRef<Bad> {
    let all = all.as_ptr() as *mut std___cpp2rust_union_true__Bad_;
    {
        return LvalueRef::bind(&mut (*(&raw const (*all).first).cast_mut().cast::<Bad>()));
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_alternative_67(
    all: LvalueRef<std___cpp2rust_union_true__int__Bad_>,
) -> LvalueRef<i32> {
    let all = all.as_ptr() as *mut std___cpp2rust_union_true__int__Bad_;
    {
        return LvalueRef::bind(&mut (*all).first);
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_alternative_84(
    all: LvalueRef<Const<std___cpp2rust_union_false__int__std_basic_string_char__>>,
) -> LvalueRef<Const<Vec<libc::c_char>>> {
    let all = all.as_ptr() as *const std___cpp2rust_union_false__int__std_basic_string_char__;
    {
        return LvalueRef::bind(
            (__cpp2rust_alternative_206(LvalueRef::bind(
                &(*(&raw const (*all).rest)
                    .cast_mut()
                    .cast::<std___cpp2rust_union_false__std_basic_string_char__>()),
            )))
            .as_ptr() as *const Vec<libc::c_char>,
        );
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_alternative_206(
    all: LvalueRef<Const<std___cpp2rust_union_false__std_basic_string_char__>>,
) -> LvalueRef<Const<Vec<libc::c_char>>> {
    let all = all.as_ptr() as *const std___cpp2rust_union_false__std_basic_string_char__;
    {
        return LvalueRef::bind(
            &(*(&raw const (*all).first)
                .cast_mut()
                .cast::<Vec<libc::c_char>>()),
        );
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_alternative_83(
    all: LvalueRef<Const<std___cpp2rust_union_false__int__std_basic_string_char__>>,
) -> LvalueRef<Const<i32>> {
    let all = all.as_ptr() as *const std___cpp2rust_union_false__int__std_basic_string_char__;
    {
        return LvalueRef::bind(&(*all).first);
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_alternative_105(
    all: LvalueRef<std___cpp2rust_union_false__std_vector_int__std_allocator_int____int_>,
) -> LvalueRef<CxxVector<i32>> {
    let all =
        all.as_ptr() as *mut std___cpp2rust_union_false__std_vector_int__std_allocator_int____int_;
    {
        return LvalueRef::bind(
            &mut (*(&raw const (*all).first)
                .cast_mut()
                .cast::<CxxVector<i32>>()),
        );
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_alternative_54(
    all: LvalueRef<std___cpp2rust_union_false__int__T_>,
) -> LvalueRef<i32> {
    let all = all.as_ptr() as *mut std___cpp2rust_union_false__int__T_;
    {
        return LvalueRef::bind(&mut (*all).first);
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_alternative_55(
    all: LvalueRef<Const<std___cpp2rust_union_false__int__T_>>,
) -> LvalueRef<Const<i32>> {
    let all = all.as_ptr() as *const std___cpp2rust_union_false__int__T_;
    {
        return LvalueRef::bind(&(*all).first);
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_alternative_56(
    all: LvalueRef<Const<std___cpp2rust_union_false__int__T_>>,
) -> LvalueRef<Const<T>> {
    let all = all.as_ptr() as *const std___cpp2rust_union_false__int__T_;
    {
        return LvalueRef::bind(
            (__cpp2rust_alternative_207(LvalueRef::bind(
                &(*(&raw const (*all).rest)
                    .cast_mut()
                    .cast::<std___cpp2rust_union_false__T_>()),
            )))
            .as_ptr() as *const T,
        );
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_alternative_207(
    all: LvalueRef<Const<std___cpp2rust_union_false__T_>>,
) -> LvalueRef<Const<T>> {
    let all = all.as_ptr() as *const std___cpp2rust_union_false__T_;
    {
        return LvalueRef::bind(&(*(&raw const (*all).first).cast_mut().cast::<T>()));
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_alternative_69(
    all: LvalueRef<Const<std___cpp2rust_union_true__int__Bad_>>,
) -> LvalueRef<Const<i32>> {
    let all = all.as_ptr() as *const std___cpp2rust_union_true__int__Bad_;
    {
        return LvalueRef::bind(&(*all).first);
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_alternative_70(
    all: LvalueRef<Const<std___cpp2rust_union_true__int__Bad_>>,
) -> LvalueRef<Const<Bad>> {
    let all = all.as_ptr() as *const std___cpp2rust_union_true__int__Bad_;
    {
        return LvalueRef::bind(
            (__cpp2rust_alternative_208(LvalueRef::bind(
                &(*(&raw const (*all).rest)
                    .cast_mut()
                    .cast::<std___cpp2rust_union_true__Bad_>()),
            )))
            .as_ptr() as *const Bad,
        );
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_alternative_208(
    all: LvalueRef<Const<std___cpp2rust_union_true__Bad_>>,
) -> LvalueRef<Const<Bad>> {
    let all = all.as_ptr() as *const std___cpp2rust_union_true__Bad_;
    {
        return LvalueRef::bind(&(*(&raw const (*all).first).cast_mut().cast::<Bad>()));
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_alternative_81(
    all: LvalueRef<std___cpp2rust_union_false__int__std_basic_string_char__>,
) -> LvalueRef<i32> {
    let all = all.as_ptr() as *mut std___cpp2rust_union_false__int__std_basic_string_char__;
    {
        return LvalueRef::bind(&mut (*all).first);
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_alternative_82(
    all: LvalueRef<std___cpp2rust_union_false__int__std_basic_string_char__>,
) -> LvalueRef<Vec<libc::c_char>> {
    let all = all.as_ptr() as *mut std___cpp2rust_union_false__int__std_basic_string_char__;
    {
        return LvalueRef::bind(
            (__cpp2rust_alternative_209(LvalueRef::bind(
                &mut (*(&raw const (*all).rest)
                    .cast_mut()
                    .cast::<std___cpp2rust_union_false__std_basic_string_char__>()),
            )))
            .as_ptr() as *mut Vec<libc::c_char>,
        );
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_alternative_209(
    all: LvalueRef<std___cpp2rust_union_false__std_basic_string_char__>,
) -> LvalueRef<Vec<libc::c_char>> {
    let all = all.as_ptr() as *mut std___cpp2rust_union_false__std_basic_string_char__;
    {
        return LvalueRef::bind(
            &mut (*(&raw const (*all).first)
                .cast_mut()
                .cast::<Vec<libc::c_char>>()),
        );
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_alternative_210(
    all: LvalueRef<std___cpp2rust_union_false__std_vector_int__std_allocator_int____int_>,
) -> LvalueRef<i32> {
    let all =
        all.as_ptr() as *mut std___cpp2rust_union_false__std_vector_int__std_allocator_int____int_;
    {
        return LvalueRef::bind(
            (__cpp2rust_alternative_211(LvalueRef::bind(
                &mut (*(&raw const (*all).rest)
                    .cast_mut()
                    .cast::<std___cpp2rust_union_false__int_>()),
            )))
            .as_ptr() as *mut i32,
        );
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_alternative_211(
    all: LvalueRef<std___cpp2rust_union_false__int_>,
) -> LvalueRef<i32> {
    let all = all.as_ptr() as *mut std___cpp2rust_union_false__int_;
    {
        return LvalueRef::bind(&mut (*all).first);
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_alternative_212(
    all: LvalueRef<std___cpp2rust_union_false__std_monostate__std_mutex_>,
) -> LvalueRef<std_monostate> {
    let all = all.as_ptr() as *mut std___cpp2rust_union_false__std_monostate__std_mutex_;
    {
        return LvalueRef::bind(&mut (*all).first);
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_alternative_121(
    all: LvalueRef<std___cpp2rust_union_false__std_monostate__std_mutex_>,
) -> LvalueRef<std_mutex> {
    let all = all.as_ptr() as *mut std___cpp2rust_union_false__std_monostate__std_mutex_;
    {
        return LvalueRef::bind(
            (__cpp2rust_alternative_213(LvalueRef::bind(
                &mut (*(&raw const (*all).rest)
                    .cast_mut()
                    .cast::<std___cpp2rust_union_false__std_mutex_>()),
            )))
            .as_ptr() as *mut std_mutex,
        );
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_alternative_213(
    all: LvalueRef<std___cpp2rust_union_false__std_mutex_>,
) -> LvalueRef<std_mutex> {
    let all = all.as_ptr() as *mut std___cpp2rust_union_false__std_mutex_;
    {
        return LvalueRef::bind(&mut (*(&raw const (*all).first).cast_mut().cast::<std_mutex>()));
    }
    panic!("ub: non-void function does not return a value")
}
impl std___cpp2rust_variant_storage_false__int__T_ {
    pub unsafe fn constructor_2_1(
        this: *mut Self,
        mut index: std_in_place_index_t_0_,
        args: RvalueRef<i32>,
    ) {
        let args = args.as_ptr() as *mut i32;
        std___cpp2rust_union_false__int__T_::construct_1(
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
impl std___cpp2rust_variant_storage_false__int__T_ {
    pub unsafe fn constructor_2_2(
        this: *mut Self,
        mut index: std_in_place_index_t_1_,
        args: RvalueRef<T>,
    ) {
        let args = args.as_ptr() as *mut T;
        std___cpp2rust_union_false__int__T_::construct_2(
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
#[repr(C)]
#[derive(TypeTraits, CppRecord)]
pub struct std___cpp2rust_variant_storage_false__int__T_ {
    pub __all: std___cpp2rust_union_false__int__T_,
    pub __index: u8,
}
impl std___cpp2rust_variant_storage_false__int__T_ {
    pub unsafe fn constructor_1(this: *mut Self) {
        std___cpp2rust_union_false__int__T_::constructor_1(&raw mut (*this).__all);
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__all));
            }
        });
        (&raw mut (*this).__index).write((18446744073709551615 as usize) as u8);
    }
    pub unsafe fn __reset(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std___cpp2rust_variant_storage_false__int__T_;
        std___cpp2rust_variant_storage_false__int__T_::__destroy_7_0(LvalueRef::bind(this));
    }
    pub unsafe fn __destroy_7_0(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std___cpp2rust_variant_storage_false__int__T_;
        {
            if ((*this).__index as u64) == (0_u64) {
                (*this).__index = (18446744073709551615 as usize) as u8;
                _ = (__cpp2rust_alternative_54(LvalueRef::bind(&mut (*this).__all))).as_ptr()
                    as *mut i32;
            } else {
                std___cpp2rust_variant_storage_false__int__T_::__destroy_7_1(LvalueRef::bind(this));
            }
        }
    }
    pub unsafe fn __destroy_7_1(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std___cpp2rust_variant_storage_false__int__T_;
        {
            if ((*this).__index as u64) == (1_u64) {
                (*this).__index = (18446744073709551615 as usize) as u8;
                <T as Destructible>::destroy(LvalueRef::bind(
                    &raw mut (*((__cpp2rust_alternative_53(LvalueRef::bind(&mut (*this).__all)))
                        .as_ptr() as *mut T)),
                ));
            } else {
                std___cpp2rust_variant_storage_false__int__T_::__destroy_7_2(LvalueRef::bind(this));
            }
        }
    }
    pub unsafe fn __destroy_7_2(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std___cpp2rust_variant_storage_false__int__T_;
        {}
    }
}
impl Destructible for std___cpp2rust_variant_storage_false__int__T_ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.as_ptr() as *mut std___cpp2rust_variant_storage_false__int__T_;
        std___cpp2rust_variant_storage_false__int__T_::__reset(LvalueRef::bind(this));
        Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__all));
    }
}
impl std___cpp2rust_variant_storage_true__int__Bad_ {
    pub unsafe fn constructor_2_1(this: *mut Self, mut index: std_in_place_index_t_0_) {
        std___cpp2rust_union_true__int__Bad_::construct_1(&raw mut (*this).__all, index);
        (&raw mut (*this).__index).write(0_u64 as u8);
    }
}
#[repr(C)]
#[derive(TypeTraits, CppRecord, Destructible, TriviallyDestructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct std___cpp2rust_variant_storage_true__int__Bad_ {
    pub __all: std___cpp2rust_union_true__int__Bad_,
    pub __index: u8,
}
impl std___cpp2rust_variant_storage_true__int__Bad_ {
    pub unsafe fn constructor_1(this: *mut Self) {
        std___cpp2rust_union_true__int__Bad_::constructor_1(&raw mut (*this).__all);
        (&raw mut (*this).__index).write((18446744073709551615 as usize) as u8);
    }
    pub unsafe fn __reset(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std___cpp2rust_variant_storage_true__int__Bad_;
        (*this).__index = (18446744073709551615 as usize) as u8;
    }
}
impl std___cpp2rust_variant_storage_false__int__std_basic_string_char__ {
    pub unsafe fn constructor_2_2(
        this: *mut Self,
        mut index: std_in_place_index_t_0_,
        args: RvalueRef<i32>,
    ) {
        let args = args.as_ptr() as *mut i32;
        std___cpp2rust_union_false__int__std_basic_string_char__::construct_1(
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
impl std___cpp2rust_variant_storage_false__int__std_basic_string_char__ {
    pub unsafe fn constructor_2_3(
        this: *mut Self,
        mut index: std_in_place_index_t_1_,
        args: *const [libc::c_char; 4],
    ) {
        std___cpp2rust_union_false__int__std_basic_string_char__::construct_3(
            &raw mut (*this).__all,
            index,
            args,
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
impl std___cpp2rust_variant_storage_false__int__std_basic_string_char__ {
    pub unsafe fn constructor_2_1(this: *mut Self, mut index: std_in_place_index_t_0_) {
        std___cpp2rust_union_false__int__std_basic_string_char__::construct_2(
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
impl std___cpp2rust_variant_storage_false__int__std_basic_string_char__ {
    pub unsafe fn constructor_2_4(
        this: *mut Self,
        mut index: std_in_place_index_t_1_,
        args: *const [libc::c_char; 2],
    ) {
        std___cpp2rust_union_false__int__std_basic_string_char__::construct_4(
            &raw mut (*this).__all,
            index,
            args,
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
#[repr(C)]
#[derive(TypeTraits, CppRecord)]
pub struct std___cpp2rust_variant_storage_false__int__std_basic_string_char__ {
    pub __all: std___cpp2rust_union_false__int__std_basic_string_char__,
    pub __index: u8,
}
impl std___cpp2rust_variant_storage_false__int__std_basic_string_char__ {
    pub unsafe fn constructor_1(this: *mut Self) {
        std___cpp2rust_union_false__int__std_basic_string_char__::constructor_1(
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
        let this = this.as_ptr()
            as *mut std___cpp2rust_variant_storage_false__int__std_basic_string_char__;
        std___cpp2rust_variant_storage_false__int__std_basic_string_char__::__destroy_7_0(
            LvalueRef::bind(this),
        );
    }
    pub unsafe fn __destroy_7_0(this: LvalueRef<Self>) {
        let this = this.as_ptr()
            as *mut std___cpp2rust_variant_storage_false__int__std_basic_string_char__;
        {
            if ((*this).__index as u64) == (0_u64) {
                (*this).__index = (18446744073709551615 as usize) as u8;
                _ = (__cpp2rust_alternative_81(LvalueRef::bind(&mut (*this).__all))).as_ptr()
                    as *mut i32;
            } else {
                std___cpp2rust_variant_storage_false__int__std_basic_string_char__::__destroy_7_1(
                    LvalueRef::bind(this),
                );
            }
        }
    }
    pub unsafe fn __destroy_7_1(this: LvalueRef<Self>) {
        let this = this.as_ptr()
            as *mut std___cpp2rust_variant_storage_false__int__std_basic_string_char__;
        {
            if ((*this).__index as u64) == (1_u64) {
                (*this).__index = (18446744073709551615 as usize) as u8;
                Destructible::destroy(ReferenceBinding::bind_lvalue(
                    (__cpp2rust_alternative_82(LvalueRef::bind(&mut (*this).__all))).as_ptr()
                        as *mut Vec<libc::c_char>,
                ));
            } else {
                std___cpp2rust_variant_storage_false__int__std_basic_string_char__::__destroy_7_2(
                    LvalueRef::bind(this),
                );
            }
        }
    }
    pub unsafe fn __destroy_7_2(this: LvalueRef<Self>) {
        let this = this.as_ptr()
            as *mut std___cpp2rust_variant_storage_false__int__std_basic_string_char__;
        {}
    }
}
impl Destructible for std___cpp2rust_variant_storage_false__int__std_basic_string_char__ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.as_ptr()
            as *mut std___cpp2rust_variant_storage_false__int__std_basic_string_char__;
        std___cpp2rust_variant_storage_false__int__std_basic_string_char__::__reset(
            LvalueRef::bind(this),
        );
        Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__all));
    }
}
#[repr(C)]
#[derive(TypeTraits, CppRecord)]
pub struct std___cpp2rust_variant_storage_false__bool__std_basic_string_char__ {
    pub __all: std___cpp2rust_union_false__bool__std_basic_string_char__,
    pub __index: u8,
}
impl std___cpp2rust_variant_storage_false__bool__std_basic_string_char__ {}
impl std___cpp2rust_variant_storage_false__std_vector_int__std_allocator_int____int_ {
    pub unsafe fn constructor_2_1(
        this: *mut Self,
        mut index: std_in_place_index_t_0_,
        args: LvalueRef<CxxInitializerList<i32>>,
    ) {
        let args = args.as_ptr() as *mut CxxInitializerList<i32>;
        std___cpp2rust_union_false__std_vector_int__std_allocator_int____int_::construct_1(
            &raw mut (*this).__all,
            index,
            LvalueRef::bind(args),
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
#[repr(C)]
#[derive(TypeTraits, CppRecord)]
pub struct std___cpp2rust_variant_storage_false__std_vector_int__std_allocator_int____int_ {
    pub __all: std___cpp2rust_union_false__std_vector_int__std_allocator_int____int_,
    pub __index: u8,
}
impl std___cpp2rust_variant_storage_false__std_vector_int__std_allocator_int____int_ {
    pub unsafe fn __reset(this: LvalueRef<Self>) {
        let this = this.as_ptr()
            as *mut std___cpp2rust_variant_storage_false__std_vector_int__std_allocator_int____int_;
        std___cpp2rust_variant_storage_false__std_vector_int__std_allocator_int____int_::__destroy_7_0 ( LvalueRef::bind(this ) , ) ;
    }
    pub unsafe fn __destroy_7_0(this: LvalueRef<Self>) {
        let this = this.as_ptr()
            as *mut std___cpp2rust_variant_storage_false__std_vector_int__std_allocator_int____int_;
        {
            if ((*this).__index as u64) == (0_u64) {
                (*this).__index = (18446744073709551615 as usize) as u8;
                Destructible::destroy(ReferenceBinding::bind_lvalue(
                    (__cpp2rust_alternative_105(LvalueRef::bind(&mut (*this).__all))).as_ptr()
                        as *mut CxxVector<i32>,
                ));
            } else {
                std___cpp2rust_variant_storage_false__std_vector_int__std_allocator_int____int_::__destroy_7_1 ( LvalueRef::bind(this ) , ) ;
            }
        }
    }
    pub unsafe fn __destroy_7_1(this: LvalueRef<Self>) {
        let this = this.as_ptr()
            as *mut std___cpp2rust_variant_storage_false__std_vector_int__std_allocator_int____int_;
        {
            if ((*this).__index as u64) == (1_u64) {
                (*this).__index = (18446744073709551615 as usize) as u8;
                _ = (__cpp2rust_alternative_210(LvalueRef::bind(&mut (*this).__all))).as_ptr()
                    as *mut i32;
            } else {
                std___cpp2rust_variant_storage_false__std_vector_int__std_allocator_int____int_::__destroy_7_2 ( LvalueRef::bind(this ) , ) ;
            }
        }
    }
    pub unsafe fn __destroy_7_2(this: LvalueRef<Self>) {
        let this = this.as_ptr()
            as *mut std___cpp2rust_variant_storage_false__std_vector_int__std_allocator_int____int_;
        {}
    }
}
impl Destructible
    for std___cpp2rust_variant_storage_false__std_vector_int__std_allocator_int____int_
{
    unsafe fn destroy(this: LvalueRef<Self>) {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.as_ptr()
            as *mut std___cpp2rust_variant_storage_false__std_vector_int__std_allocator_int____int_;
        std___cpp2rust_variant_storage_false__std_vector_int__std_allocator_int____int_::__reset(
            LvalueRef::bind(this),
        );
        Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__all));
    }
}
impl std___cpp2rust_variant_storage_false__std_monostate__std_mutex_ {
    pub unsafe fn constructor_2_1(this: *mut Self, mut index: std_in_place_index_t_0_) {
        std___cpp2rust_union_false__std_monostate__std_mutex_::construct_1(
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
#[repr(C)]
#[derive(TypeTraits, CppRecord)]
pub struct std___cpp2rust_variant_storage_false__std_monostate__std_mutex_ {
    pub __all: std___cpp2rust_union_false__std_monostate__std_mutex_,
    pub __index: u8,
}
impl std___cpp2rust_variant_storage_false__std_monostate__std_mutex_ {
    pub unsafe fn __reset(this: LvalueRef<Self>) {
        let this =
            this.as_ptr() as *mut std___cpp2rust_variant_storage_false__std_monostate__std_mutex_;
        std___cpp2rust_variant_storage_false__std_monostate__std_mutex_::__destroy_7_0(
            LvalueRef::bind(this),
        );
    }
    pub unsafe fn __destroy_7_0(this: LvalueRef<Self>) {
        let this =
            this.as_ptr() as *mut std___cpp2rust_variant_storage_false__std_monostate__std_mutex_;
        {
            if ((*this).__index as u64) == (0_u64) {
                (*this).__index = (18446744073709551615 as usize) as u8;
                _ = (__cpp2rust_alternative_212(LvalueRef::bind(&mut (*this).__all))).as_ptr()
                    as *mut std_monostate;
            } else {
                std___cpp2rust_variant_storage_false__std_monostate__std_mutex_::__destroy_7_1(
                    LvalueRef::bind(this),
                );
            }
        }
    }
    pub unsafe fn __destroy_7_1(this: LvalueRef<Self>) {
        let this =
            this.as_ptr() as *mut std___cpp2rust_variant_storage_false__std_monostate__std_mutex_;
        {
            if ((*this).__index as u64) == (1_u64) {
                (*this).__index = (18446744073709551615 as usize) as u8;
                <std_mutex as Destructible>::destroy(LvalueRef::bind(
                    &raw mut (*((__cpp2rust_alternative_121(LvalueRef::bind(&mut (*this).__all)))
                        .as_ptr() as *mut std_mutex)),
                ));
            } else {
                std___cpp2rust_variant_storage_false__std_monostate__std_mutex_::__destroy_7_2(
                    LvalueRef::bind(this),
                );
            }
        }
    }
    pub unsafe fn __destroy_7_2(this: LvalueRef<Self>) {
        let this =
            this.as_ptr() as *mut std___cpp2rust_variant_storage_false__std_monostate__std_mutex_;
        {}
    }
}
impl Destructible for std___cpp2rust_variant_storage_false__std_monostate__std_mutex_ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this =
            this.as_ptr() as *mut std___cpp2rust_variant_storage_false__std_monostate__std_mutex_;
        std___cpp2rust_variant_storage_false__std_monostate__std_mutex_::__reset(LvalueRef::bind(
            this,
        ));
        Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__all));
    }
}
impl std_variant_int__T_ {}
impl std_variant_int__T_ {}
impl std_variant_int__Bad_ {}
impl std_variant_int__std_basic_string_char__ {}
impl std_variant_int__std_basic_string_char__ {}
impl std_variant_int__std_basic_string_char__ {}
impl std_variant_int__std_basic_string_char__ {}
impl std_variant_std_vector_int__std_allocator_int____int_ {}
impl std_variant_std_monostate__std_mutex_ {}
pub unsafe fn get_214(v: LvalueRef<std_variant_int__T_>) -> LvalueRef<T> {
    let v = v.as_ptr() as *mut std_variant_int__T_;
    if (std_variant_int__T_::index(LvalueRef::bind(&raw const (*v)))) != (1_u64 as usize) {
        throwing___throw_bad_variant_access_215();
    }
    return LvalueRef::bind(
        (__cpp2rust_alternative_53(LvalueRef::bind(&mut (*v).__base.__all))).as_ptr() as *mut T,
    );
}
pub unsafe fn get_216(v: LvalueRef<std_variant_int__Bad_>) -> LvalueRef<i32> {
    let v = v.as_ptr() as *mut std_variant_int__Bad_;
    if (std_variant_int__Bad_::index(LvalueRef::bind(&raw const (*v)))) != (0_u64 as usize) {
        throwing___throw_bad_variant_access_215();
    }
    return LvalueRef::bind(
        (__cpp2rust_alternative_67(LvalueRef::bind(&mut (*v).__base.__all))).as_ptr() as *mut i32,
    );
}
pub unsafe fn get_217(v: LvalueRef<std_variant_int__Bad_>) -> LvalueRef<Bad> {
    let v = v.as_ptr() as *mut std_variant_int__Bad_;
    if (std_variant_int__Bad_::index(LvalueRef::bind(&raw const (*v)))) != (1_u64 as usize) {
        throwing___throw_bad_variant_access_215();
    }
    return LvalueRef::bind(
        (__cpp2rust_alternative_68(LvalueRef::bind(&mut (*v).__base.__all))).as_ptr() as *mut Bad,
    );
}
pub unsafe fn get_218(
    v: LvalueRef<std_variant_std_vector_int__std_allocator_int____int_>,
) -> LvalueRef<CxxVector<i32>> {
    let v = v.as_ptr() as *mut std_variant_std_vector_int__std_allocator_int____int_;
    if (std_variant_std_vector_int__std_allocator_int____int_::index(LvalueRef::bind(
        &raw const (*v),
    ))) != (0_u64 as usize)
    {
        throwing___throw_bad_variant_access_215();
    }
    return LvalueRef::bind(
        (__cpp2rust_alternative_105(LvalueRef::bind(&mut (*v).__base.__all))).as_ptr()
            as *mut CxxVector<i32>,
    );
}
pub unsafe fn get_219(
    v: LvalueRef<Const<std_variant_int__std_basic_string_char__>>,
) -> LvalueRef<Const<Vec<libc::c_char>>> {
    let v = v.as_ptr() as *const std_variant_int__std_basic_string_char__;
    if (std_variant_int__std_basic_string_char__::index(LvalueRef::bind(&raw const (*v))))
        != (1_u64 as usize)
    {
        throwing___throw_bad_variant_access_215();
    }
    return LvalueRef::bind(
        (__cpp2rust_alternative_84(LvalueRef::bind(&(*v).__base.__all))).as_ptr()
            as *const Vec<libc::c_char>,
    );
}
pub unsafe fn get_220(
    v: LvalueRef<Const<std_variant_int__std_basic_string_char__>>,
) -> LvalueRef<Const<i32>> {
    let v = v.as_ptr() as *const std_variant_int__std_basic_string_char__;
    if (std_variant_int__std_basic_string_char__::index(LvalueRef::bind(&raw const (*v))))
        != (0_u64 as usize)
    {
        throwing___throw_bad_variant_access_215();
    }
    return LvalueRef::bind(
        (__cpp2rust_alternative_83(LvalueRef::bind(&(*v).__base.__all))).as_ptr() as *const i32,
    );
}
pub unsafe fn get_221(v: LvalueRef<std_variant_int__T_>) -> LvalueRef<T> {
    let v = v.as_ptr() as *mut std_variant_int__T_;
    return LvalueRef::bind((get_214(LvalueRef::bind(v))).as_ptr() as *mut T);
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
    pub unsafe fn visit_1_class__lambda_at_variant_semantics_cpp_73_16__class_std_variant_int__struct_Bad__ref(
        f: RvalueRef<FnPtr<Generic>>,
        v: LvalueRef<std_variant_int__Bad_>,
    ) {
        let f = f.as_ptr() as *mut FnPtr<Generic>;
        let v = v.as_ptr() as *mut std_variant_int__Bad_;
        std___cpp2rust_visitor_void__1_::visit_from_2_0_class__lambda_at_variant_semantics_cpp_73_16__class_std_variant_int__struct_Bad__ref ( RvalueRef ::bind ( f ) , LvalueRef ::bind ( v ) , ) ;
        return;
    }
    pub unsafe fn visit_from_2_0_class__lambda_at_variant_semantics_cpp_73_16__class_std_variant_int__struct_Bad__ref(
        f: RvalueRef<FnPtr<Generic>>,
        v: LvalueRef<std_variant_int__Bad_>,
    ) {
        let f = f.as_ptr() as *mut FnPtr<Generic>;
        let v = v.as_ptr() as *mut std_variant_int__Bad_;
        {
            if (std_variant_int__Bad_::index(LvalueRef::bind(&raw const (*v)))) != (0_u64 as usize)
            {
                std___cpp2rust_visitor_void__1_::visit_from_2_1_class__lambda_at_variant_semantics_cpp_73_16__class_std_variant_int__struct_Bad__ref ( RvalueRef ::bind ( f ) , LvalueRef ::bind ( v ) , ) ;
                return;
            }
        }
        std___cpp2rust_visitor_void__0_::visit_1_class__lambda_at_variant_semantics_cpp_73_16__int_ref ( RvalueRef ::bind ( f ) , LvalueRef ::bind (  (get_216 ( LvalueRef ::bind ( v ) , ) ).as_ptr() as *mut i32   ) , ) ;
        return;
    }
    pub unsafe fn visit_from_2_1_class__lambda_at_variant_semantics_cpp_73_16__class_std_variant_int__struct_Bad__ref(
        f: RvalueRef<FnPtr<Generic>>,
        v: LvalueRef<std_variant_int__Bad_>,
    ) {
        let f = f.as_ptr() as *mut FnPtr<Generic>;
        let v = v.as_ptr() as *mut std_variant_int__Bad_;
        {}
        std___cpp2rust_visitor_void__0_::visit_1_class__lambda_at_variant_semantics_cpp_73_16__struct_Bad_ref ( RvalueRef ::bind ( f ) , LvalueRef ::bind (  (get_217 ( LvalueRef ::bind ( v ) , ) ).as_ptr() as *mut Bad   ) , ) ;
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
    pub unsafe fn visit_1_class__lambda_at_variant_semantics_cpp_73_16__struct_Bad_ref(
        f: RvalueRef<FnPtr<Generic>>,
        args: LvalueRef<Bad>,
    ) {
        let f = f.as_ptr() as *mut FnPtr<Generic>;
        let args = args.as_ptr() as *mut Bad;
        {
            __invoke_4(RvalueRef::bind(f), LvalueRef::bind(args));
        }
    }
    pub unsafe fn visit_1_class__lambda_at_variant_semantics_cpp_73_16__int_ref(
        f: RvalueRef<FnPtr<Generic>>,
        args: LvalueRef<i32>,
    ) {
        let f = f.as_ptr() as *mut FnPtr<Generic>;
        let args = args.as_ptr() as *mut i32;
        {
            __invoke_3(RvalueRef::bind(f), LvalueRef::bind(args));
        }
    }
}
pub unsafe fn visit_222(f: RvalueRef<FnPtr<Generic>>, variants: LvalueRef<std_variant_int__Bad_>) {
    let f = f.as_ptr() as *mut FnPtr<Generic>;
    let variants = variants.as_ptr() as *mut std_variant_int__Bad_;
    if (std_variant_int__Bad_::valueless_by_exception(LvalueRef::bind(&raw const (*variants))))
        || (false)
    {
        throwing___throw_bad_variant_access_215();
    }
    std___cpp2rust_visitor_void__1_::visit_1_class__lambda_at_variant_semantics_cpp_73_16__class_std_variant_int__struct_Bad__ref ( RvalueRef ::bind ( f ) , LvalueRef ::bind ( variants ) , ) ;
    return;
}
pub unsafe fn __cpp2rust_variant_equal_223(
    a: LvalueRef<Const<std_variant_int__std_basic_string_char__>>,
    b: LvalueRef<Const<std_variant_int__std_basic_string_char__>>,
) -> bool {
    let a = a.as_ptr() as *const std_variant_int__std_basic_string_char__;
    let b = b.as_ptr() as *const std_variant_int__std_basic_string_char__;
    {
        if (std_variant_int__std_basic_string_char__::index(LvalueRef::bind(&raw const (*a))))
            != (0_u64 as usize)
        {
            return __cpp2rust_variant_equal_224(LvalueRef::bind(a), LvalueRef::bind(b));
        }
    }
    return (*((get_220(LvalueRef::bind(a))).as_ptr() as *const i32))
        == (*((get_220(LvalueRef::bind(b))).as_ptr() as *const i32));
}
pub unsafe fn __cpp2rust_variant_equal_224(
    a: LvalueRef<Const<std_variant_int__std_basic_string_char__>>,
    b: LvalueRef<Const<std_variant_int__std_basic_string_char__>>,
) -> bool {
    let a = a.as_ptr() as *const std_variant_int__std_basic_string_char__;
    let b = b.as_ptr() as *const std_variant_int__std_basic_string_char__;
    {}
    return (&(*((get_219(LvalueRef::bind(a))).as_ptr() as *const Vec<libc::c_char>)))
        == (&(*((get_219(LvalueRef::bind(b))).as_ptr() as *const Vec<libc::c_char>)));
}
pub unsafe fn __cpp2rust_variant_not_equal_225(
    a: LvalueRef<Const<std_variant_int__std_basic_string_char__>>,
    b: LvalueRef<Const<std_variant_int__std_basic_string_char__>>,
) -> bool {
    let a = a.as_ptr() as *const std_variant_int__std_basic_string_char__;
    let b = b.as_ptr() as *const std_variant_int__std_basic_string_char__;
    {
        if (std_variant_int__std_basic_string_char__::index(LvalueRef::bind(&raw const (*a))))
            != (0_u64 as usize)
        {
            return __cpp2rust_variant_not_equal_226(LvalueRef::bind(a), LvalueRef::bind(b));
        }
    }
    return (*((get_220(LvalueRef::bind(a))).as_ptr() as *const i32))
        != (*((get_220(LvalueRef::bind(b))).as_ptr() as *const i32));
}
pub unsafe fn __cpp2rust_variant_not_equal_226(
    a: LvalueRef<Const<std_variant_int__std_basic_string_char__>>,
    b: LvalueRef<Const<std_variant_int__std_basic_string_char__>>,
) -> bool {
    let a = a.as_ptr() as *const std_variant_int__std_basic_string_char__;
    let b = b.as_ptr() as *const std_variant_int__std_basic_string_char__;
    {}
    return (&(*((get_219(LvalueRef::bind(a))).as_ptr() as *const Vec<libc::c_char>)))
        != (&(*((get_219(LvalueRef::bind(b))).as_ptr() as *const Vec<libc::c_char>)));
}
pub unsafe fn __cpp2rust_variant_less_227(
    a: LvalueRef<Const<std_variant_int__std_basic_string_char__>>,
    b: LvalueRef<Const<std_variant_int__std_basic_string_char__>>,
) -> bool {
    let a = a.as_ptr() as *const std_variant_int__std_basic_string_char__;
    let b = b.as_ptr() as *const std_variant_int__std_basic_string_char__;
    {
        if (std_variant_int__std_basic_string_char__::index(LvalueRef::bind(&raw const (*a))))
            != (0_u64 as usize)
        {
            return __cpp2rust_variant_less_228(LvalueRef::bind(a), LvalueRef::bind(b));
        }
    }
    return (*((get_220(LvalueRef::bind(a))).as_ptr() as *const i32))
        < (*((get_220(LvalueRef::bind(b))).as_ptr() as *const i32));
}
pub unsafe fn __cpp2rust_variant_less_228(
    a: LvalueRef<Const<std_variant_int__std_basic_string_char__>>,
    b: LvalueRef<Const<std_variant_int__std_basic_string_char__>>,
) -> bool {
    let a = a.as_ptr() as *const std_variant_int__std_basic_string_char__;
    let b = b.as_ptr() as *const std_variant_int__std_basic_string_char__;
    {}
    return (*((get_219(LvalueRef::bind(a))).as_ptr() as *const Vec<libc::c_char>))
        .compare_chars(
            (*((get_219(LvalueRef::bind(b))).as_ptr() as *const Vec<libc::c_char>)).chars(),
        )
        .is_lt();
}
pub unsafe fn __cpp2rust_variant_greater_229(
    a: LvalueRef<Const<std_variant_int__std_basic_string_char__>>,
    b: LvalueRef<Const<std_variant_int__std_basic_string_char__>>,
) -> bool {
    let a = a.as_ptr() as *const std_variant_int__std_basic_string_char__;
    let b = b.as_ptr() as *const std_variant_int__std_basic_string_char__;
    {
        if (std_variant_int__std_basic_string_char__::index(LvalueRef::bind(&raw const (*a))))
            != (0_u64 as usize)
        {
            return __cpp2rust_variant_greater_230(LvalueRef::bind(a), LvalueRef::bind(b));
        }
    }
    return (*((get_220(LvalueRef::bind(a))).as_ptr() as *const i32))
        > (*((get_220(LvalueRef::bind(b))).as_ptr() as *const i32));
}
pub unsafe fn __cpp2rust_variant_greater_230(
    a: LvalueRef<Const<std_variant_int__std_basic_string_char__>>,
    b: LvalueRef<Const<std_variant_int__std_basic_string_char__>>,
) -> bool {
    let a = a.as_ptr() as *const std_variant_int__std_basic_string_char__;
    let b = b.as_ptr() as *const std_variant_int__std_basic_string_char__;
    {}
    return (*((get_219(LvalueRef::bind(a))).as_ptr() as *const Vec<libc::c_char>))
        .compare_chars(
            (*((get_219(LvalueRef::bind(b))).as_ptr() as *const Vec<libc::c_char>)).chars(),
        )
        .is_gt();
}
pub unsafe fn __cpp2rust_variant_less_equal_231(
    a: LvalueRef<Const<std_variant_int__std_basic_string_char__>>,
    b: LvalueRef<Const<std_variant_int__std_basic_string_char__>>,
) -> bool {
    let a = a.as_ptr() as *const std_variant_int__std_basic_string_char__;
    let b = b.as_ptr() as *const std_variant_int__std_basic_string_char__;
    {
        if (std_variant_int__std_basic_string_char__::index(LvalueRef::bind(&raw const (*a))))
            != (0_u64 as usize)
        {
            return __cpp2rust_variant_less_equal_232(LvalueRef::bind(a), LvalueRef::bind(b));
        }
    }
    return (*((get_220(LvalueRef::bind(a))).as_ptr() as *const i32))
        <= (*((get_220(LvalueRef::bind(b))).as_ptr() as *const i32));
}
pub unsafe fn __cpp2rust_variant_less_equal_232(
    a: LvalueRef<Const<std_variant_int__std_basic_string_char__>>,
    b: LvalueRef<Const<std_variant_int__std_basic_string_char__>>,
) -> bool {
    let a = a.as_ptr() as *const std_variant_int__std_basic_string_char__;
    let b = b.as_ptr() as *const std_variant_int__std_basic_string_char__;
    {}
    return (*((get_219(LvalueRef::bind(a))).as_ptr() as *const Vec<libc::c_char>))
        .compare_chars(
            (*((get_219(LvalueRef::bind(b))).as_ptr() as *const Vec<libc::c_char>)).chars(),
        )
        .is_le();
}
pub unsafe fn __cpp2rust_variant_greater_equal_233(
    a: LvalueRef<Const<std_variant_int__std_basic_string_char__>>,
    b: LvalueRef<Const<std_variant_int__std_basic_string_char__>>,
) -> bool {
    let a = a.as_ptr() as *const std_variant_int__std_basic_string_char__;
    let b = b.as_ptr() as *const std_variant_int__std_basic_string_char__;
    {
        if (std_variant_int__std_basic_string_char__::index(LvalueRef::bind(&raw const (*a))))
            != (0_u64 as usize)
        {
            return __cpp2rust_variant_greater_equal_234(LvalueRef::bind(a), LvalueRef::bind(b));
        }
    }
    return (*((get_220(LvalueRef::bind(a))).as_ptr() as *const i32))
        >= (*((get_220(LvalueRef::bind(b))).as_ptr() as *const i32));
}
pub unsafe fn __cpp2rust_variant_greater_equal_234(
    a: LvalueRef<Const<std_variant_int__std_basic_string_char__>>,
    b: LvalueRef<Const<std_variant_int__std_basic_string_char__>>,
) -> bool {
    let a = a.as_ptr() as *const std_variant_int__std_basic_string_char__;
    let b = b.as_ptr() as *const std_variant_int__std_basic_string_char__;
    {}
    return (*((get_219(LvalueRef::bind(a))).as_ptr() as *const Vec<libc::c_char>))
        .compare_chars(
            (*((get_219(LvalueRef::bind(b))).as_ptr() as *const Vec<libc::c_char>)).chars(),
        )
        .is_ge();
}
pub unsafe fn operator_eq_0(
    a: LvalueRef<Const<std_variant_int__std_basic_string_char__>>,
    b: LvalueRef<Const<std_variant_int__std_basic_string_char__>>,
) -> bool {
    let a = a.as_ptr() as *const std_variant_int__std_basic_string_char__;
    let b = b.as_ptr() as *const std_variant_int__std_basic_string_char__;
    if (std_variant_int__std_basic_string_char__::index(LvalueRef::bind(&raw const (*a))))
        != (std_variant_int__std_basic_string_char__::index(LvalueRef::bind(&raw const (*b))))
    {
        return false;
    }
    return (std_variant_int__std_basic_string_char__::valueless_by_exception(LvalueRef::bind(
        &raw const (*a),
    ))) || (__cpp2rust_variant_equal_223(LvalueRef::bind(a), LvalueRef::bind(b)));
}
pub unsafe fn operator_ne_235(
    a: LvalueRef<Const<std_variant_int__std_basic_string_char__>>,
    b: LvalueRef<Const<std_variant_int__std_basic_string_char__>>,
) -> bool {
    let a = a.as_ptr() as *const std_variant_int__std_basic_string_char__;
    let b = b.as_ptr() as *const std_variant_int__std_basic_string_char__;
    if (std_variant_int__std_basic_string_char__::index(LvalueRef::bind(&raw const (*a))))
        != (std_variant_int__std_basic_string_char__::index(LvalueRef::bind(&raw const (*b))))
    {
        return true;
    }
    return (!(std_variant_int__std_basic_string_char__::valueless_by_exception(LvalueRef::bind(
        &raw const (*a),
    )))) && (__cpp2rust_variant_not_equal_225(LvalueRef::bind(a), LvalueRef::bind(b)));
}
pub unsafe fn operator_lt_236(
    a: LvalueRef<Const<std_variant_int__std_basic_string_char__>>,
    b: LvalueRef<Const<std_variant_int__std_basic_string_char__>>,
) -> bool {
    let a = a.as_ptr() as *const std_variant_int__std_basic_string_char__;
    let b = b.as_ptr() as *const std_variant_int__std_basic_string_char__;
    if (std_variant_int__std_basic_string_char__::index(LvalueRef::bind(&raw const (*a))))
        != (std_variant_int__std_basic_string_char__::index(LvalueRef::bind(&raw const (*b))))
    {
        return ((std_variant_int__std_basic_string_char__::index(LvalueRef::bind(
            &raw const (*a),
        )))
        .wrapping_add(1_usize))
            < ((std_variant_int__std_basic_string_char__::index(LvalueRef::bind(
                &raw const (*b),
            )))
            .wrapping_add(1_usize));
    }
    return (!(std_variant_int__std_basic_string_char__::valueless_by_exception(LvalueRef::bind(
        &raw const (*a),
    )))) && (__cpp2rust_variant_less_227(LvalueRef::bind(a), LvalueRef::bind(b)));
}
pub unsafe fn operator_gt_237(
    a: LvalueRef<Const<std_variant_int__std_basic_string_char__>>,
    b: LvalueRef<Const<std_variant_int__std_basic_string_char__>>,
) -> bool {
    let a = a.as_ptr() as *const std_variant_int__std_basic_string_char__;
    let b = b.as_ptr() as *const std_variant_int__std_basic_string_char__;
    if (std_variant_int__std_basic_string_char__::index(LvalueRef::bind(&raw const (*a))))
        != (std_variant_int__std_basic_string_char__::index(LvalueRef::bind(&raw const (*b))))
    {
        return ((std_variant_int__std_basic_string_char__::index(LvalueRef::bind(
            &raw const (*a),
        )))
        .wrapping_add(1_usize))
            > ((std_variant_int__std_basic_string_char__::index(LvalueRef::bind(
                &raw const (*b),
            )))
            .wrapping_add(1_usize));
    }
    return (!(std_variant_int__std_basic_string_char__::valueless_by_exception(LvalueRef::bind(
        &raw const (*a),
    )))) && (__cpp2rust_variant_greater_229(LvalueRef::bind(a), LvalueRef::bind(b)));
}
pub unsafe fn operator_le_238(
    a: LvalueRef<Const<std_variant_int__std_basic_string_char__>>,
    b: LvalueRef<Const<std_variant_int__std_basic_string_char__>>,
) -> bool {
    let a = a.as_ptr() as *const std_variant_int__std_basic_string_char__;
    let b = b.as_ptr() as *const std_variant_int__std_basic_string_char__;
    if (std_variant_int__std_basic_string_char__::index(LvalueRef::bind(&raw const (*a))))
        != (std_variant_int__std_basic_string_char__::index(LvalueRef::bind(&raw const (*b))))
    {
        return ((std_variant_int__std_basic_string_char__::index(LvalueRef::bind(
            &raw const (*a),
        )))
        .wrapping_add(1_usize))
            < ((std_variant_int__std_basic_string_char__::index(LvalueRef::bind(
                &raw const (*b),
            )))
            .wrapping_add(1_usize));
    }
    return (std_variant_int__std_basic_string_char__::valueless_by_exception(LvalueRef::bind(
        &raw const (*a),
    ))) || (__cpp2rust_variant_less_equal_231(LvalueRef::bind(a), LvalueRef::bind(b)));
}
pub unsafe fn operator_ge_239(
    a: LvalueRef<Const<std_variant_int__std_basic_string_char__>>,
    b: LvalueRef<Const<std_variant_int__std_basic_string_char__>>,
) -> bool {
    let a = a.as_ptr() as *const std_variant_int__std_basic_string_char__;
    let b = b.as_ptr() as *const std_variant_int__std_basic_string_char__;
    if (std_variant_int__std_basic_string_char__::index(LvalueRef::bind(&raw const (*a))))
        != (std_variant_int__std_basic_string_char__::index(LvalueRef::bind(&raw const (*b))))
    {
        return ((std_variant_int__std_basic_string_char__::index(LvalueRef::bind(
            &raw const (*a),
        )))
        .wrapping_add(1_usize))
            > ((std_variant_int__std_basic_string_char__::index(LvalueRef::bind(
                &raw const (*b),
            )))
            .wrapping_add(1_usize));
    }
    return (std_variant_int__std_basic_string_char__::valueless_by_exception(LvalueRef::bind(
        &raw const (*a),
    ))) || (__cpp2rust_variant_greater_equal_233(LvalueRef::bind(a), LvalueRef::bind(b)));
}
pub unsafe fn swap_240(a: LvalueRef<std_variant_int__T_>, b: LvalueRef<std_variant_int__T_>) {
    let a = a.as_ptr() as *mut std_variant_int__T_;
    let b = b.as_ptr() as *mut std_variant_int__T_;
    std_variant_int__T_::swap(LvalueRef::bind(&raw mut (*a)), LvalueRef::bind(b));
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___cpp2rust_variant_hash_true__int__std_basic_string_char__ {
    __empty: EmptyObject,
}
impl std___cpp2rust_variant_hash_true__int__std_basic_string_char__ {
    pub unsafe fn operator_call(
        this: LvalueRef<Const<Self>>,
        v: LvalueRef<Const<std_variant_int__std_basic_string_char__>>,
    ) -> usize {
        let this =
            this.as_ptr() as *const std___cpp2rust_variant_hash_true__int__std_basic_string_char__;
        let v = v.as_ptr() as *const std_variant_int__std_basic_string_char__;
        return if std_variant_int__std_basic_string_char__::valueless_by_exception(LvalueRef::bind(
            &raw const (*v),
        )) {
            18446744073709551615 as usize
        } else {
            std___cpp2rust_variant_hash_true__int__std_basic_string_char__::__hash_2_0(
                LvalueRef::bind(v),
            )
        };
    }
    unsafe fn __hash_2_0(v: LvalueRef<Const<std_variant_int__std_basic_string_char__>>) -> usize {
        let v = v.as_ptr() as *const std_variant_int__std_basic_string_char__;
        {
            if (std_variant_int__std_basic_string_char__::index(LvalueRef::bind(&raw const (*v))))
                != (0_u64 as usize)
            {
                return std___cpp2rust_variant_hash_true__int__std_basic_string_char__::__hash_2_1(
                    LvalueRef::bind(v),
                );
            }
        }
        return {
            temporary!(__tmp_20: std_hash_int_ = ZeroInitialization::zero_init());
            (0_u64 as u64).wrapping_add(std_hash_int_::operator_call(
                LvalueRef::bind(&(*(temporary!(__tmp_20 = <std_hash_int_>::default())))),
                *((get_220(LvalueRef::bind(v))).as_ptr() as *const i32),
            ) as u64)
        } as usize;
    }
    unsafe fn __hash_2_1(v: LvalueRef<Const<std_variant_int__std_basic_string_char__>>) -> usize {
        let v = v.as_ptr() as *const std_variant_int__std_basic_string_char__;
        {}
        return (1_u64 as u64).wrapping_add(StringHash::hash(
            &(*((get_219(LvalueRef::bind(v))).as_ptr() as *const Vec<libc::c_char>)),
        ) as u64) as usize;
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord)]
pub struct T {
    pub n: Vec<libc::c_char>,
}
impl T {
    pub unsafe fn constructor_1(this: *mut Self, mut s: *const libc::c_char) {
        (&raw mut (*this).n).write(
            std::slice::from_raw_parts(s, (0..).take_while(|&i| *(s).add(i) != 0).count() + 1)
                .to_vec(),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).n));
            }
        });
        {
            let __s =
                ::std::slice::from_raw_parts(c"c".as_ptr(), libc::strlen(c"c".as_ptr())).to_vec();
            (*std::cell::LazyCell::force_mut(&mut *&raw mut log_241)).append_chars(&__s);
        };
    }
    pub unsafe fn constructor_2(this: *mut Self, o: LvalueRef<Const<T>>) {
        let o = o.as_ptr() as *const T;
        (&raw mut (*this).n).write(((*o).n).clone());
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).n));
            }
        });
        {
            let __s =
                ::std::slice::from_raw_parts(c"C".as_ptr(), libc::strlen(c"C".as_ptr())).to_vec();
            (*std::cell::LazyCell::force_mut(&mut *&raw mut log_241)).append_chars(&__s);
        };
    }
    pub unsafe fn constructor_3(this: *mut Self, o: RvalueRef<T>) {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let o = o.as_ptr() as *mut T;
        (&raw mut (*this).n).write(std::mem::replace(&mut (*o).n, vec![0]));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).n));
            }
        });
        {
            let __s =
                ::std::slice::from_raw_parts(c"M".as_ptr(), libc::strlen(c"M".as_ptr())).to_vec();
            (*std::cell::LazyCell::force_mut(&mut *&raw mut log_241)).append_chars(&__s);
        };
    }
}
impl CopyAssignable for T {
    unsafe fn copy_assign(this: LvalueRef<Self>, o: LvalueRef<Const<T>>) -> LvalueRef<T> {
        let this = this.as_ptr() as *mut T;
        let o = o.as_ptr() as *const T;
        {
            (*this).n = ((*o).n).clone();
        };
        {
            let __s =
                ::std::slice::from_raw_parts(c"=".as_ptr(), libc::strlen(c"=".as_ptr())).to_vec();
            (*std::cell::LazyCell::force_mut(&mut *&raw mut log_241)).append_chars(&__s);
        };
        return LvalueRef::bind(&mut (*this));
    }
}
impl MoveAssignable for T {
    unsafe fn move_assign(this: LvalueRef<Self>, o: RvalueRef<T>) -> LvalueRef<T> {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.as_ptr() as *mut T;
        let o = o.as_ptr() as *mut T;
        {
            (*this).n = std::mem::replace(&mut (*o).n, vec![0]);
        };
        {
            let __s =
                ::std::slice::from_raw_parts(c"~".as_ptr(), libc::strlen(c"~".as_ptr())).to_vec();
            (*std::cell::LazyCell::force_mut(&mut *&raw mut log_241)).append_chars(&__s);
        };
        return LvalueRef::bind(&mut (*this));
    }
}
impl Destructible for T {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.as_ptr() as *mut T;
        {
            let __s =
                ::std::slice::from_raw_parts(c"d".as_ptr(), libc::strlen(c"d".as_ptr())).to_vec();
            (*std::cell::LazyCell::force_mut(&mut *&raw mut log_241)).append_chars(&__s);
        };
        Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).n));
    }
}
pub static mut log_241: std::cell::LazyCell<Vec<libc::c_char>> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let __static: Vec<libc::c_char> = vec![0];
            libcc2rs::register_static_destructor(|| {
                Destructible::destroy(ReferenceBinding::bind_lvalue(
                    std::cell::LazyCell::force_mut(&mut *&raw mut log_241),
                ))
            });
            __static
        }
    });
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(
    CppRecord,
    TriviallyDefaultConstructible,
    Destructible,
    TriviallyDestructible,
    Memberwise,
    MoveAssignable,
)]
#[memberwise(copy_assign)]
pub struct Bad {
    __empty: EmptyObject,
}
impl Bad {
    pub unsafe fn constructor_2(this: *mut Self, mut _a0: i32) {
        ::libcc2rs::throw_unsafe(
            Box::leak(Box::new(5)) as *mut i32,
            "int",
            [("i", |__p| Box::new(__p))],
        );
    }
    pub unsafe fn constructor_3(this: *mut Self, _a0: LvalueRef<Const<Bad>>) {
        let _a0 = _a0.as_ptr() as *const Bad;
        ::libcc2rs::throw_unsafe(
            Box::leak(Box::new(6)) as *mut i32,
            "int",
            [("i", |__p| Box::new(__p))],
        );
    }
    pub unsafe fn constructor_4(this: *mut Self, _a0: RvalueRef<Bad>) {
        let _a0 = _a0.as_ptr() as *mut Bad;
    }
}
pub unsafe fn show_242(mut w: *const libc::c_char) {
    {
        {
            {
                {
                    (*libcc2rs::cout_unsafe()).put_c_str((w) as *const libc::c_char);
                };
                {
                    (*libcc2rs::cout_unsafe()).put(' ' as libc::c_char);
                }
            };
            {
                (*libcc2rs::cout_unsafe()).put_str(&string_bytes(
                    &(*std::cell::LazyCell::force_mut(&mut *&raw mut log_241)),
                ));
            }
        };
        {
            (*libcc2rs::cout_unsafe()).put('\n' as libc::c_char);
        }
    };
    {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut log_241)).clear();
        (*std::cell::LazyCell::force_mut(&mut *&raw mut log_241)).push(0)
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
        object!(a, std_variant_int__T_, |a| {
            temporary!(__tmp_21: i32 = ZeroInitialization::zero_init());
            std_variant_int__T_::constructor_4_1(a, RvalueRef::bind(temporary!(__tmp_21 = 1)))
        });
        object!(b, std_variant_int__T_, |b| {
            temporary!(__tmp_22: T = ZeroInitialization::zero_init());
            std_variant_int__T_::constructor_4_2(
                b,
                RvalueRef::bind(temporary!(
                    __tmp_22,
                    T::constructor_1(&raw mut __tmp_22, c"x".as_ptr())
                )),
            )
        });
        show_242(c"init".as_ptr());
        assign!(a = b);
        show_242(c"copy".as_ptr());
        assign!(b = RvalueRef(a));
        show_242(c"move".as_ptr());
        {
            temporary!(__tmp_23: T = ZeroInitialization::zero_init());
            {
                temporary!(__tmp_23, T::constructor_1(&raw mut __tmp_23, c"q".as_ptr()));
                std_variant_int__T_::operator_assign_11_struct_T_0_1_0(
                    LvalueRef::bind(&raw mut a),
                    RvalueRef::bind(&mut __tmp_23),
                )
            }
        };
        show_242(c"conv".as_ptr());
        std_variant_int__T_::operator_assign_11_const_char__ref_arr2arr_0_1_0(
            LvalueRef::bind(&raw mut a),
            &std::mem::transmute(*b"z\0"),
        );
        show_242(c"lit".as_ptr());
        object!(c, std_variant_int__T_, |c| {
            temporary!(__tmp_24: i32 = ZeroInitialization::zero_init());
            std_variant_int__T_::constructor_4_1(c, RvalueRef::bind(temporary!(__tmp_24 = 3)))
        });
        swap_240(LvalueRef::bind(&mut a), LvalueRef::bind(&mut c));
        show_242(c"swap".as_ptr());
        {
            match ({
                let mut __tmp_26 =
                    { std_variant_int__T_::index(LvalueRef::bind(&raw const a)) as u64 };
                {
                    (*libcc2rs::cout_unsafe()).put(__tmp_26);
                    &raw mut (*libcc2rs::cout_unsafe())
                }
            } as *mut Stream,)
            {
                (__tmp_25,) => {
                    (*__tmp_25).put_str(&string_bytes(
                        &(*((get_221(LvalueRef::bind(&mut c))).as_ptr() as *mut T)).n,
                    ));
                }
            };
            {
                (*libcc2rs::cout_unsafe()).put('\n' as libc::c_char);
            }
        };
        swap_240(LvalueRef::bind(&mut b), LvalueRef::bind(&mut c));
        show_242(c"swap2".as_ptr());
        std_variant_int__T_::emplace_12_1_const_char__ref_arr2arr_0(
            LvalueRef::bind(&raw mut c),
            &std::mem::transmute(*b"e\0"),
        );
        show_242(c"emplace".as_ptr());
    }
    show_242(c"end".as_ptr());
    object!(v, std_variant_int__Bad_());
    match ::libcc2rs::catch::<()>(&["i"], || unsafe {
        {
            temporary!(__tmp_27: i32 = ZeroInitialization::zero_init());
            {
                temporary!(__tmp_27 = 3);
                std_variant_int__Bad_::emplace_12_1_int_0(
                    LvalueRef::bind(&raw mut v),
                    RvalueRef::bind(&mut __tmp_27),
                )
            }
        };
        ::libcc2rs::Flow::Next
    }) {
        Ok(::libcc2rs::Flow::Next) => {}
        Err(__caught) => {
            if let Some(__thrown) = __caught.get::<*mut i32>("i") {
                let mut e: i32 = *__thrown;
                {
                    match (match ({
                        (*libcc2rs::cout_unsafe()).put(e);
                        &raw mut (*libcc2rs::cout_unsafe())
                    } as *mut Stream,)
                    {
                        (__tmp_29,) => {
                            (*__tmp_29).put(std_variant_int__Bad_::valueless_by_exception(
                                LvalueRef::bind(&raw const v),
                            ));
                            &raw mut (*__tmp_29)
                        }
                    } as *mut Stream,)
                    {
                        (__tmp_28,) => {
                            (*__tmp_28).put(
                                (std_variant_int__Bad_::index(LvalueRef::bind(&raw const v)))
                                    == (18446744073709551615 as usize),
                            );
                        }
                    };
                    {
                        (*libcc2rs::cout_unsafe()).put('\n' as libc::c_char);
                    }
                };
            } else {
                unreachable!()
            }
        }
        _ => unreachable!(),
    };
    match ::libcc2rs::catch::<()>(&["St18bad_variant_access"], || unsafe {
        {
            temporary!(__tmp_30: FnPtr<Generic> = ZeroInitialization::zero_init());
            {
                temporary!(
                    __tmp_30 = lambda!(
                        Generic,
                        {},
                        |_a0: LvalueRef<i32>| {
                            let _a0 = _a0.as_ptr() as *mut i32;
                        },
                        |_a0: LvalueRef<Bad>| {
                            let _a0 = _a0.as_ptr() as *mut Bad;
                        }
                    )
                );
                visit_222(RvalueRef::bind(&mut __tmp_30), LvalueRef::bind(&mut v))
            }
        };
        ::libcc2rs::Flow::Next
    }) {
        Ok(::libcc2rs::Flow::Next) => {}
        Err(__caught) => {
            if let Some(__thrown) =
                __caught.get::<*mut std_bad_variant_access>("St18bad_variant_access")
            {
                {
                    (*libcc2rs::cout_unsafe())
                        .put_c_str((c"bad\n".as_ptr()) as *const libc::c_char);
                };
            } else {
                unreachable!()
            }
        }
        _ => unreachable!(),
    };
    object!(w, std_variant_int__Bad_::constructor_2(LvalueRef::bind(&v)));
    {
        {
            let mut __tmp_31 =
                { std_variant_int__Bad_::valueless_by_exception(LvalueRef::bind(&raw const w)) };
            (*libcc2rs::cout_unsafe()).put(__tmp_31);
        };
        {
            (*libcc2rs::cout_unsafe()).put('\n' as libc::c_char);
        }
    };
    {
        temporary!(__tmp_32: i32 = ZeroInitialization::zero_init());
        {
            temporary!(__tmp_32 = 4);
            std_variant_int__Bad_::operator_assign_11_int_0_0_0(
                LvalueRef::bind(&raw mut v),
                RvalueRef::bind(&mut __tmp_32),
            )
        }
    };
    {
        {
            let mut __tmp_33 = { *((get_216(LvalueRef::bind(&mut v))).as_ptr() as *mut i32) };
            (*libcc2rs::cout_unsafe()).put(__tmp_33);
        };
        {
            (*libcc2rs::cout_unsafe()).put('\n' as libc::c_char);
        }
    };
    const _: () = assert!(
        true,
        "!std::is_copy_constructible_v<std::variant<int, std::unique_ptr<int>>>"
    );;
    const _: () = assert!(
        true,
        "std::is_move_constructible_v<std::variant<int, std::unique_ptr<int>>>"
    );;
    const _: () = assert!(
        true,
        "!std::is_copy_assignable_v<std::variant<std::unique_ptr<int>>>"
    );;
    const _: () = assert!(
        true,
        "!std::is_move_constructible_v<std::variant<std::mutex>>"
    );;
    const _: () = assert!(
        true,
        "std::is_nothrow_move_constructible_v<std::variant<int, std::string>>"
    );;
    const _: () = assert!(true, "!std::is_default_constructible_v<std::variant<T>>");;
    const _: () = assert!(
        true,
        "!std::is_constructible_v<std::variant<int>, std::string>"
    );;
    const _: () = assert!(
        true,
        "!std::is_default_constructible_v<std::hash<std::variant<T>>>"
    );;
    const _: () = assert!(
        true,
        "std::is_same_v<decltype(std::variant<bool, std::string>(\"s\").index()),\n                     size_t>"
    );;
    object!(p, std_variant_int__std_basic_string_char__, |p| {
        temporary!(__tmp_34: i32 = ZeroInitialization::zero_init());
        std_variant_int__std_basic_string_char__::constructor_4_2(
            p,
            RvalueRef::bind(temporary!(__tmp_34 = 5)),
        )
    });
    object!(
        q,
        std_variant_int__std_basic_string_char__::constructor_4_3(&std::mem::transmute(*b"abc\0"))
    );
    {
        match (match (match (match (match (match ({
            let mut __tmp_41 = {
                {
                    let _a: *const std_variant_int__std_basic_string_char__ = &p;
                    operator_lt_236(LvalueRef::bind(_a), LvalueRef::bind(&q))
                }
            };
            {
                (*libcc2rs::cout_unsafe()).put(__tmp_41);
                &raw mut (*libcc2rs::cout_unsafe())
            }
        } as *mut Stream,)
        {
            (__tmp_40,) => {
                (*__tmp_40).put({
                    let _a: *const std_variant_int__std_basic_string_char__ = &p;
                    operator_eq_0(LvalueRef::bind(_a), LvalueRef::bind(&q))
                });
                &raw mut (*__tmp_40)
            }
        } as *mut Stream,)
        {
            (__tmp_39,) => {
                (*__tmp_39).put({
                    let _a: *const std_variant_int__std_basic_string_char__ = &p;
                    operator_ne_235(LvalueRef::bind(_a), LvalueRef::bind(&q))
                });
                &raw mut (*__tmp_39)
            }
        } as *mut Stream,)
        {
            (__tmp_38,) => {
                (*__tmp_38).put({
                    let _a: *const std_variant_int__std_basic_string_char__ = &q;
                    operator_gt_237(LvalueRef::bind(_a), LvalueRef::bind(&p))
                });
                &raw mut (*__tmp_38)
            }
        } as *mut Stream,)
        {
            (__tmp_37,) => {
                (*__tmp_37).put({
                    let _a: *const std_variant_int__std_basic_string_char__ = &q;
                    let _b: *const std_variant_int__std_basic_string_char__ = &q;
                    operator_le_238(LvalueRef::bind(_a), LvalueRef::bind(_b))
                });
                &raw mut (*__tmp_37)
            }
        } as *mut Stream,)
        {
            (__tmp_36,) => {
                (*__tmp_36).put({
                    let _a: *const std_variant_int__std_basic_string_char__ = &p;
                    operator_ge_239(LvalueRef::bind(_a), LvalueRef::bind(&q))
                });
                &raw mut (*__tmp_36)
            }
        } as *mut Stream,)
        {
            (__tmp_35,) => {
                (*__tmp_35).put(
                    std_variant_int__std_basic_string_char__::index(LvalueRef::bind(&raw const q))
                        as u64,
                );
            }
        };
        {
            (*libcc2rs::cout_unsafe()).put('\n' as libc::c_char);
        }
    };
    {
        temporary!(__tmp_42: std_variant_int__std_basic_string_char__ = ZeroInitialization::zero_init());
        {
            temporary!(
                __tmp_42,
                std_variant_int__std_basic_string_char__::construct_1(&raw mut __tmp_42)
            );
            assign!(q = RvalueRef(__tmp_42))
        }
    };
    {
        {
            let mut __tmp_43 = {
                std_variant_int__std_basic_string_char__::index(LvalueRef::bind(&raw const q))
                    as u64
            };
            (*libcc2rs::cout_unsafe()).put(__tmp_43);
        };
        {
            (*libcc2rs::cout_unsafe()).put('\n' as libc::c_char);
        }
    };
    object!(
        l,
        std_variant_std_vector_int__std_allocator_int____int_,
        |l| {
            temporary!(__tmp_45: [ i32 ; 3] = ZeroInitialization::zero_init());
            temporary!(__tmp_44: CxxInitializerList<i32> = ZeroInitialization::zero_init());
            std_variant_std_vector_int__std_allocator_int____int_::constructor_8_1(
                l,
                *std::cell::LazyCell::force_mut(&mut *&raw mut in_place_index_1),
                ParameterObject::bind(temporary!(
                    __tmp_44 =
                        CxxInitializerList::new(temporary!(__tmp_45 = [1, 2, 3,]) as *const i32, 3)
                )),
            )
        }
    );
    {
        temporary!(__tmp_47: [ i32 ; 2] = ZeroInitialization::zero_init());
        temporary!(__tmp_46: CxxInitializerList<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_48: CxxAllocator<i32> = ZeroInitialization::zero_init());
        {
            temporary!(
                __tmp_46 = CxxInitializerList::new(temporary!(__tmp_47 = [4, 5,]) as *const i32, 2)
            );
            temporary!(__tmp_48 = CxxAllocator::zero_init());
            std_variant_std_vector_int__std_allocator_int____int_::emplace_15_class_std_vector_int__int_class_std_allocator_int__0 ( LvalueRef::bind(&raw mut l ) , ParameterObject::bind(& mut __tmp_46) , RvalueRef ::bind ( & mut __tmp_48 ) , )
        }
    };
    {
        {
            let mut __tmp_49 = {
                ((*((get_218(LvalueRef::bind(&mut l))).as_ptr() as *mut CxxVector<i32>)).size())
                    as u64
            };
            (*libcc2rs::cout_unsafe()).put(__tmp_49);
        };
        {
            (*libcc2rs::cout_unsafe()).put('\n' as libc::c_char);
        }
    };
    object!(hs,  std_unordered_set_std_variant_int__std_basic_string_char____std_hash_std_variant_int__std_basic_string_char_____std_equal_to_std_variant_int__std_basic_string_char_____std_allocator_std_variant_int__std_basic_string_char____  , |hs| { temporary!(__tmp_52: i32 = ZeroInitialization::zero_init());temporary!(__tmp_53: i32 = ZeroInitialization::zero_init());temporary!(__tmp_51: [ std_variant_int__std_basic_string_char__ ; 5] = ZeroInitialization::zero_init());temporary!(__tmp_50: CxxInitializerList<std_variant_int__std_basic_string_char__> = ZeroInitialization::zero_init());temporary!(__tmp_54: std_hash_std_variant_int__std_basic_string_char___ = ZeroInitialization::zero_init());temporary!(__tmp_55: std_equal_to_std_variant_int__std_basic_string_char___ = ZeroInitialization::zero_init());temporary!(__tmp_56: CxxAllocator<std_variant_int__std_basic_string_char__> = ZeroInitialization::zero_init());std_unordered_set_std_variant_int__std_basic_string_char____std_hash_std_variant_int__std_basic_string_char_____std_equal_to_std_variant_int__std_basic_string_char_____std_allocator_std_variant_int__std_basic_string_char____::constructor_13(hs, ParameterObject::bind(temporary!(__tmp_50 = CxxInitializerList::new(  temporary!(__tmp_51, { let mut _elements = ::libcc2rs::ElementsGuard::new({ let __first = &raw mut (*&raw mut __tmp_51)[0]; move |__i| { Destructible::destroy(ReferenceBinding::bind_lvalue(__first.add(__i))); } }); std_variant_int__std_basic_string_char__::constructor_4_2(&raw mut (*&raw mut __tmp_51)[0], RvalueRef::bind(temporary!(__tmp_52 = 1 ) )) ;
_elements.constructed(); std_variant_int__std_basic_string_char__::constructor_4_4(&raw mut (*&raw mut __tmp_51)[1], & std::mem::transmute(*b"a\0") ) ;
_elements.constructed(); std_variant_int__std_basic_string_char__::constructor_4_2(&raw mut (*&raw mut __tmp_51)[2], RvalueRef::bind(temporary!(__tmp_53 = 1 ) )) ;
_elements.constructed(); std_variant_int__std_basic_string_char__::constructor_4_4(&raw mut (*&raw mut __tmp_51)[3], & std::mem::transmute(*b"b\0") ) ;
_elements.constructed(); std_variant_int__std_basic_string_char__::constructor_4_4(&raw mut (*&raw mut __tmp_51)[4], & std::mem::transmute(*b"a\0") ) ;
_elements.constructed(); } )  as *const std_variant_int__std_basic_string_char__   , 5) )) , 0_usize , LvalueRef::bind(temporary!(__tmp_54 = <std_hash_std_variant_int__std_basic_string_char___ >::default() ) ), LvalueRef::bind(temporary!(__tmp_55 = <std_equal_to_std_variant_int__std_basic_string_char___ >::default() ) ), LvalueRef::bind(temporary!(__tmp_56 = CxxAllocator::zero_init() ) ))  });
    {
        {
            let mut __tmp_57 = {
                std___cpp2rust_hash_table_std_variant_int__std_basic_string_char____std_variant_int__std_basic_string_char____std___cpp2rust_key_of_set_std_variant_int__std_basic_string_char_____std_hash_std_variant_int__std_basic_string_char_____std_equal_to_std_variant_int__std_basic_string_char_____std_allocator_std_variant_int__std_basic_string_char_____true_::size ( LvalueRef::bind(&raw const hs . __base ) , ) as u64
            };
            (*libcc2rs::cout_unsafe()).put(__tmp_57);
        };
        {
            (*libcc2rs::cout_unsafe()).put('\n' as libc::c_char);
        }
    };
    object!(m, std_variant_std_monostate__std_mutex_::construct_1());
    std_variant_std_monostate__std_mutex_::emplace_14_class_std_mutex_0(LvalueRef::bind(
        &raw mut m,
    ));
    {
        match ({
            let mut __tmp_59 = {
                std_variant_std_monostate__std_mutex_::index(LvalueRef::bind(&raw const m)) as u64
            };
            {
                (*libcc2rs::cout_unsafe()).put(__tmp_59);
                &raw mut (*libcc2rs::cout_unsafe())
            }
        } as *mut Stream,)
        {
            (__tmp_58,) => {
                (*__tmp_58).put(operator_le_37(
                    <std_monostate>::default(),
                    <std_monostate>::default(),
                ));
            }
        };
        {
            (*libcc2rs::cout_unsafe()).put('\n' as libc::c_char);
        }
    };
    0
}
pub unsafe fn allocator_max_size_243(_a0: LvalueRef<Const<CxxAllocator<i32>>>) -> usize {
    let _a0 = _a0.as_ptr() as *const CxxAllocator<i32>;
    return (((-1_i32 as usize) as usize).wrapping_div(2_usize) as u64)
        .wrapping_div(::std::mem::size_of::<i32>() as u64) as usize;
}
pub unsafe fn allocator_construct_244(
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
pub unsafe fn allocator_construct_245(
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
pub unsafe fn allocator_destroy_246(_a0: LvalueRef<CxxAllocator<i32>>, mut object: *mut i32) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<i32>;
}
pub unsafe fn throwing_allocator_allocate_247(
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
        throwing___throw_bad_alloc_248();
    }
    return <CxxAllocator<i32> as Cpp17Allocator>::allocate((self_).bind_lvalue(), n);
}
pub unsafe fn throwing___throw_bad_alloc_248() {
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
pub unsafe fn throwing___throw_bad_array_new_length_249() {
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
pub unsafe fn checked_array_size_25(mut n: usize) -> usize {
    if (n)
        > (((-1_i32 as usize) as u64)
            .wrapping_div(::std::mem::size_of::<*mut std___cpp2rust_hash_link>() as u64)
            as usize)
    {
        throwing___throw_bad_array_new_length_249();
    }
    if (((n as u64).wrapping_mul(::std::mem::size_of::<*mut std___cpp2rust_hash_link>() as u64))
        >> (47))
        != (0_u64)
    {
        throwing___throw_bad_alloc_248();
    }
    return n;
}
pub unsafe fn throwing___throw_bad_variant_access_215() {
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
impl Swappable for std___cpp2rust_hash_iterator_std_variant_int__std_basic_string_char____true_ {
    unsafe fn swap(t: LvalueRef<Self>, u: LvalueRef<Self>) {
        let t = t.as_ptr() as *mut Self;
        let u = u.as_ptr() as *mut Self;
        swap((t).bind_lvalue(), (u).bind_lvalue());
    }
}
impl Indirection<LvalueRef<Const<Self>>>
    for std___cpp2rust_hash_iterator_std_variant_int__std_basic_string_char____true_
{
    type IndirectionResult = LvalueRef<Const<std_variant_int__std_basic_string_char__>>;
    unsafe fn indirection(
        a: LvalueRef<Const<Self>>,
    ) -> LvalueRef<Const<std_variant_int__std_basic_string_char__>> {
        let a = a.as_ptr() as *const Self;
        LvalueRef::bind(
            &(*((Self::operator_deref(LvalueRef::bind(&raw const (*a)))).as_ptr()
                as *const std_variant_int__std_basic_string_char__)),
        )
    }
}
impl PrefixIncrement<LvalueRef<Self>>
    for std___cpp2rust_hash_iterator_std_variant_int__std_basic_string_char____true_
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
    for std___cpp2rust_hash_iterator_std_variant_int__std_basic_string_char____true_
{
    type PostfixIncrementResult = Self;
    unsafe fn postfix_increment(__return: *mut Self, a: LvalueRef<Self>) {
        let a = a.as_ptr() as *mut Self;
        __return.write(Self::operator_post_inc_7(LvalueRef::bind(&raw mut (*a)), 0));
    }
}
impl Constructor<(RvalueRef<Self>,)> for std_hash_std_variant_int__std_basic_string_char___ {
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_ptr() as *mut Self;
        __return.write(*args);
    }
}
impl Constructor<(RvalueRef<Self>,)> for std_equal_to_std_variant_int__std_basic_string_char___ {
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_ptr() as *mut Self;
        __return.write(*args);
    }
}
impl Constructor<(RvalueRef<Self>,)> for T {
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_ptr() as *mut Self;
        T::constructor_3(__return, RvalueRef::bind(args));
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)>
    for std___cpp2rust_hash_iterator_std_variant_int__std_basic_string_char____true_
{
    unsafe fn construct(__return: *mut Self, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.as_ptr() as *const Self;
        __return.write(*args);
    }
}
impl Constructor<(RvalueRef<Self>,)>
    for std___cpp2rust_hash_iterator_std_variant_int__std_basic_string_char____true_
{
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_ptr() as *mut Self;
        __return.write(*args);
    }
}
impl Destructible for std___cpp2rust_union_false__bool__std_basic_string_char__ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        unreachable!(
            "std___cpp2rust_union_false__bool__std_basic_string_char__::destroy is never defined"
        )
    }
}
impl Destructible for std___cpp2rust_union_false__int_ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        unreachable!("std___cpp2rust_union_false__int_::destroy is never defined")
    }
}
impl Destructible for std___cpp2rust_union_false__std_mutex_ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        unreachable!("std___cpp2rust_union_false__std_mutex_::destroy is never defined")
    }
}
impl Destructible for std___cpp2rust_variant_storage_false__bool__std_basic_string_char__ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        unreachable!(
            "std___cpp2rust_variant_storage_false__bool__std_basic_string_char__::destroy is never defined"
        )
    }
}
impl CopyAssignable for std_variant_bool__std_basic_string_char__ {
    unsafe fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        unreachable!("std_variant_bool__std_basic_string_char__::copy_assign is never defined")
    }
}
impl MoveAssignable for std_variant_bool__std_basic_string_char__ {
    unsafe fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!("std_variant_bool__std_basic_string_char__::move_assign is never defined")
    }
}
impl CopyAssignable for std_variant_int__Bad_ {
    unsafe fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        unreachable!("std_variant_int__Bad_::copy_assign is never defined")
    }
}
impl MoveAssignable for std_variant_int__Bad_ {
    unsafe fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!("std_variant_int__Bad_::move_assign is never defined")
    }
}
impl CopyAssignable for std_variant_std_vector_int__std_allocator_int____int_ {
    unsafe fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        unreachable!(
            "std_variant_std_vector_int__std_allocator_int____int_::copy_assign is never defined"
        )
    }
}
impl MoveAssignable for std_variant_std_vector_int__std_allocator_int____int_ {
    unsafe fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!(
            "std_variant_std_vector_int__std_allocator_int____int_::move_assign is never defined"
        )
    }
}
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const in_place_index_1);
    std::cell::LazyCell::force(&*&raw const in_place_index_2);
    std::cell::LazyCell::force(&*&raw const variant_npos_36);
    std::cell::LazyCell::force(&*&raw const __trivial_38);
    std::cell::LazyCell::force(&*&raw const __copies_41);
    std::cell::LazyCell::force(&*&raw const __moves_44);
    std::cell::LazyCell::force(&*&raw const __copy_assigns_47);
    std::cell::LazyCell::force(&*&raw const __move_assigns_50);
    std::cell::LazyCell::force(&*&raw const __trivial_57);
    std::cell::LazyCell::force(&*&raw const __copies_59);
    std::cell::LazyCell::force(&*&raw const __moves_61);
    std::cell::LazyCell::force(&*&raw const __copy_assigns_63);
    std::cell::LazyCell::force(&*&raw const __move_assigns_65);
    std::cell::LazyCell::force(&*&raw const __trivial_71);
    std::cell::LazyCell::force(&*&raw const __copies_73);
    std::cell::LazyCell::force(&*&raw const __moves_75);
    std::cell::LazyCell::force(&*&raw const __copy_assigns_77);
    std::cell::LazyCell::force(&*&raw const __move_assigns_79);
    std::cell::LazyCell::force(&*&raw const __trivial_85);
    std::cell::LazyCell::force(&*&raw const __copies_87);
    std::cell::LazyCell::force(&*&raw const __moves_89);
    std::cell::LazyCell::force(&*&raw const __copy_assigns_91);
    std::cell::LazyCell::force(&*&raw const __move_assigns_93);
    std::cell::LazyCell::force(&*&raw const __trivial_95);
    std::cell::LazyCell::force(&*&raw const __copies_97);
    std::cell::LazyCell::force(&*&raw const __moves_99);
    std::cell::LazyCell::force(&*&raw const __copy_assigns_101);
    std::cell::LazyCell::force(&*&raw const __move_assigns_103);
    std::cell::LazyCell::force(&*&raw const __trivial_106);
    std::cell::LazyCell::force(&*&raw const __copies_109);
    std::cell::LazyCell::force(&*&raw const __moves_112);
    std::cell::LazyCell::force(&*&raw const __copy_assigns_115);
    std::cell::LazyCell::force(&*&raw const __move_assigns_118);
    std::cell::LazyCell::force(&*&raw const variant_size_v_122);
    std::cell::LazyCell::force(&*&raw const variant_size_v_124);
    std::cell::LazyCell::force(&*&raw const __cpp2rust_moves_into_variant_130);
    std::cell::LazyCell::force(&*&raw const __cpp2rust_moves_into_variant_132);
    std::cell::LazyCell::force(&*&raw const __cpp2rust_moves_into_variant_133);
    std::cell::LazyCell::force(&*&raw const __cpp2rust_moves_into_variant_134);
    std::cell::LazyCell::force(&*&raw const __cpp2rust_moves_into_variant_136);
    std::cell::LazyCell::force(&*&raw const __cpp2rust_moves_into_variant_137);
    std::cell::LazyCell::force(&*&raw const __cpp2rust_is_made_first_138);
    std::cell::LazyCell::force(&*&raw const __cpp2rust_is_made_first_142);
    std::cell::LazyCell::force(&*&raw const __cpp2rust_is_made_first_146);
    std::cell::LazyCell::force(&*&raw const __cpp2rust_is_made_first_150);
    std::cell::LazyCell::force(&*&raw const __cpp2rust_is_made_first_151);
    std::cell::LazyCell::force(&*&raw const __cpp2rust_is_made_first_155);
    std::cell::LazyCell::force(&*&raw const __cpp2rust_is_made_first_159);
    std::cell::LazyCell::force(&*&raw const __cpp2rust_is_made_first_163);
    std::cell::LazyCell::force(&*&raw const __cpp2rust_is_trivial_alternative_40);
    std::cell::LazyCell::force(&*&raw const __cpp2rust_is_trivial_alternative_39);
    std::cell::LazyCell::force(&*&raw const __cpp2rust_is_trivial_alternative_58);
    std::cell::LazyCell::force(&*&raw const __cpp2rust_is_trivial_alternative_108);
    std::cell::LazyCell::force(&*&raw const __cpp2rust_is_trivial_alternative_72);
    std::cell::LazyCell::force(&*&raw const __cpp2rust_is_trivial_alternative_86);
    std::cell::LazyCell::force(&*&raw const __cpp2rust_is_trivial_alternative_96);
    std::cell::LazyCell::force(&*&raw const __cpp2rust_is_trivial_alternative_107);
    std::cell::LazyCell::force(&*&raw const log_241);
}
