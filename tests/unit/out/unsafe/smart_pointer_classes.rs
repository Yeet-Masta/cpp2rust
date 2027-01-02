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
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_std_shared_ptr_int___int___false__
{
    base_: std___cpp2rust_tree_iterator_std_pair_const_std_shared_ptr_int___int___false_,
}
impl std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_std_shared_ptr_int___int___false__ { }
impl IteratorTraits for std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_std_shared_ptr_int___int___false__ { type DifferenceType = i64 ; type ValueType = (std_shared_ptr_int_, i32) ; type Pointer = *mut (std_shared_ptr_int_, i32) ; type Reference = LvalueRef<(std_shared_ptr_int_, i32) >; type IteratorCategory = BidirectionalIteratorTag ; }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_std_shared_ptr_int___int___true__
{
    base_: std___cpp2rust_tree_iterator_std_pair_const_std_shared_ptr_int___int___true_,
}
impl std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_std_shared_ptr_int___int___true__ { }
impl IteratorTraits for std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_std_shared_ptr_int___int___true__ { type DifferenceType = i64 ; type ValueType = (std_shared_ptr_int_, i32) ; type Pointer = *const (std_shared_ptr_int_, i32) ; type Reference = LvalueRef<Const<(std_shared_ptr_int_, i32) >>; type IteratorCategory = BidirectionalIteratorTag ; }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_allocator_arg_t {
    __empty: EmptyObject,
}
pub unsafe fn __invoke_0(f: LvalueRef<Count>, args: LvalueRef<*mut i32>) {
    let f = f.as_ptr() as *mut Count;
    let args = args.as_ptr() as *mut *mut i32;
    {
        Count::operator_call_1_int(LvalueRef::bind(&raw const (*f)), *args);
        return;
    }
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
    allocator: LvalueRef<Const<CxxAllocator<(std_shared_ptr_int_, i32)>>>,
    args_1: RvalueRef<std___cpp2rust_mapped>,
    args_2: LvalueRef<Const<std_shared_ptr_int_>>,
) -> *mut std___cpp2rust_tree_node_std_pair_const_std_shared_ptr_int___int__ {
    let allocator = allocator.as_ptr() as *const CxxAllocator<(std_shared_ptr_int_, i32)>;
    let args_1 = args_1.as_ptr() as *mut std___cpp2rust_mapped;
    let args_2 = args_2.as_ptr() as *const std_shared_ptr_int_;
    {
        return {
            let __p: *mut std___cpp2rust_tree_node_std_pair_const_std_shared_ptr_int___int__ =
                Box::leak(Box::new(
                    <std___cpp2rust_tree_node_std_pair_const_std_shared_ptr_int___int__>::zero_init(
                    ),
                ));
            std___cpp2rust_tree_node_std_pair_const_std_shared_ptr_int___int__::constructor_2_1(
                __p,
                *args_1,
                LvalueRef::bind(args_2),
            );
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_new_node_2(
    allocator: LvalueRef<Const<CxxAllocator<std_shared_ptr_int_>>>,
    args: LvalueRef<Const<std_shared_ptr_int_>>,
) -> *mut std___cpp2rust_hash_node_std_shared_ptr_int__ {
    let allocator = allocator.as_ptr() as *const CxxAllocator<std_shared_ptr_int_>;
    let args = args.as_ptr() as *const std_shared_ptr_int_;
    {
        return {
            let __p: *mut std___cpp2rust_hash_node_std_shared_ptr_int__ = Box::leak(Box::new(
                <std___cpp2rust_hash_node_std_shared_ptr_int__>::zero_init(),
            ));
            std___cpp2rust_hash_node_std_shared_ptr_int__::constructor_1_1(
                __p,
                LvalueRef::bind(args),
            );
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_new_node_3(
    allocator: LvalueRef<Const<CxxAllocator<(std_shared_ptr_int_, i32)>>>,
    args: LvalueRef<Const<(std_shared_ptr_int_, i32)>>,
) -> *mut std___cpp2rust_tree_node_std_pair_const_std_shared_ptr_int___int__ {
    let allocator = allocator.as_ptr() as *const CxxAllocator<(std_shared_ptr_int_, i32)>;
    let args = args.as_ptr() as *const (std_shared_ptr_int_, i32);
    {
        return {
            let __p: *mut std___cpp2rust_tree_node_std_pair_const_std_shared_ptr_int___int__ =
                Box::leak(Box::new(
                    <std___cpp2rust_tree_node_std_pair_const_std_shared_ptr_int___int__>::zero_init(
                    ),
                ));
            std___cpp2rust_tree_node_std_pair_const_std_shared_ptr_int___int__::constructor_1_2(
                __p,
                LvalueRef::bind(args),
            );
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_new_node_4(
    allocator: LvalueRef<Const<CxxAllocator<(std_shared_ptr_int_, i32)>>>,
    args: RvalueRef<(std_shared_ptr_int_, i32)>,
) -> *mut std___cpp2rust_tree_node_std_pair_const_std_shared_ptr_int___int__ {
    let allocator = allocator.as_ptr() as *const CxxAllocator<(std_shared_ptr_int_, i32)>;
    let args = args.as_ptr() as *mut (std_shared_ptr_int_, i32);
    {
        return {
            let __p: *mut std___cpp2rust_tree_node_std_pair_const_std_shared_ptr_int___int__ =
                Box::leak(Box::new(
                    <std___cpp2rust_tree_node_std_pair_const_std_shared_ptr_int___int__>::zero_init(
                    ),
                ));
            std___cpp2rust_tree_node_std_pair_const_std_shared_ptr_int___int__::constructor_1_3(
                __p,
                RvalueRef::bind(args),
            );
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_new_node_5(
    allocator: LvalueRef<Const<CxxAllocator<std_shared_ptr_int_>>>,
    args: LvalueRef<std_shared_ptr_int_>,
) -> *mut std___cpp2rust_hash_node_std_shared_ptr_int__ {
    let allocator = allocator.as_ptr() as *const CxxAllocator<std_shared_ptr_int_>;
    let args = args.as_ptr() as *mut std_shared_ptr_int_;
    {
        return {
            let __p: *mut std___cpp2rust_hash_node_std_shared_ptr_int__ = Box::leak(Box::new(
                <std___cpp2rust_hash_node_std_shared_ptr_int__>::zero_init(),
            ));
            std___cpp2rust_hash_node_std_shared_ptr_int__::constructor_1_2(
                __p,
                LvalueRef::bind(args),
            );
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_new_node_6(
    allocator: LvalueRef<Const<CxxAllocator<std_shared_ptr_int_>>>,
    args: RvalueRef<std_shared_ptr_int_>,
) -> *mut std___cpp2rust_hash_node_std_shared_ptr_int__ {
    let allocator = allocator.as_ptr() as *const CxxAllocator<std_shared_ptr_int_>;
    let args = args.as_ptr() as *mut std_shared_ptr_int_;
    {
        return {
            let __p: *mut std___cpp2rust_hash_node_std_shared_ptr_int__ = Box::leak(Box::new(
                <std___cpp2rust_hash_node_std_shared_ptr_int__>::zero_init(),
            ));
            std___cpp2rust_hash_node_std_shared_ptr_int__::constructor_1_3(
                __p,
                RvalueRef::bind(args),
            );
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_delete_7(
    allocator: LvalueRef<Const<CxxAllocator<(std_shared_ptr_int_, i32)>>>,
    mut object: *mut std___cpp2rust_tree_node_std_pair_const_std_shared_ptr_int___int__,
) {
    let allocator = allocator.as_ptr() as *const CxxAllocator<(std_shared_ptr_int_, i32)>;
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
pub unsafe fn __cpp2rust_delete_8(
    allocator: LvalueRef<Const<CxxAllocator<std_shared_ptr_int_>>>,
    mut object: *mut std___cpp2rust_hash_node_std_shared_ptr_int__,
) {
    let allocator = allocator.as_ptr() as *const CxxAllocator<std_shared_ptr_int_>;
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
    __return: *mut CxxAllocator<(std_shared_ptr_int_, i32)>,
    allocator: LvalueRef<Const<CxxAllocator<(std_shared_ptr_int_, i32)>>>,
) {
    let allocator = allocator.as_ptr() as *const CxxAllocator<(std_shared_ptr_int_, i32)>;
    {
        __return.write(CxxAllocator::zero_init());
        return;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_copied_10(
    __return: *mut CxxAllocator<std_shared_ptr_int_>,
    allocator: LvalueRef<Const<CxxAllocator<std_shared_ptr_int_>>>,
) {
    let allocator = allocator.as_ptr() as *const CxxAllocator<std_shared_ptr_int_>;
    {
        __return.write(CxxAllocator::zero_init());
        return;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_same_allocator_11(
    a: LvalueRef<Const<CxxAllocator<(std_shared_ptr_int_, i32)>>>,
    b: LvalueRef<Const<CxxAllocator<(std_shared_ptr_int_, i32)>>>,
) -> bool {
    let a = a.as_ptr() as *const CxxAllocator<(std_shared_ptr_int_, i32)>;
    let b = b.as_ptr() as *const CxxAllocator<(std_shared_ptr_int_, i32)>;
    {
        return true;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_same_allocator_12(
    a: LvalueRef<Const<CxxAllocator<std_shared_ptr_int_>>>,
    b: LvalueRef<Const<CxxAllocator<std_shared_ptr_int_>>>,
) -> bool {
    let a = a.as_ptr() as *const CxxAllocator<std_shared_ptr_int_>;
    let b = b.as_ptr() as *const CxxAllocator<std_shared_ptr_int_>;
    {
        return true;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_takes_memory_13(
    a: LvalueRef<Const<CxxAllocator<(std_shared_ptr_int_, i32)>>>,
    b: LvalueRef<Const<CxxAllocator<(std_shared_ptr_int_, i32)>>>,
) -> bool {
    let a = a.as_ptr() as *const CxxAllocator<(std_shared_ptr_int_, i32)>;
    let b = b.as_ptr() as *const CxxAllocator<(std_shared_ptr_int_, i32)>;
    {
        return true;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_takes_memory_14(
    a: LvalueRef<Const<CxxAllocator<std_shared_ptr_int_>>>,
    b: LvalueRef<Const<CxxAllocator<std_shared_ptr_int_>>>,
) -> bool {
    let a = a.as_ptr() as *const CxxAllocator<std_shared_ptr_int_>;
    let b = b.as_ptr() as *const CxxAllocator<std_shared_ptr_int_>;
    {
        return true;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_move_allocator_15(
    allocator: LvalueRef<CxxAllocator<(std_shared_ptr_int_, i32)>>,
    other: LvalueRef<CxxAllocator<(std_shared_ptr_int_, i32)>>,
) {
    let allocator = allocator.as_ptr() as *mut CxxAllocator<(std_shared_ptr_int_, i32)>;
    let other = other.as_ptr() as *mut CxxAllocator<(std_shared_ptr_int_, i32)>;
    {}
}
pub unsafe fn __cpp2rust_move_allocator_16(
    allocator: LvalueRef<CxxAllocator<std_shared_ptr_int_>>,
    other: LvalueRef<CxxAllocator<std_shared_ptr_int_>>,
) {
    let allocator = allocator.as_ptr() as *mut CxxAllocator<std_shared_ptr_int_>;
    let other = other.as_ptr() as *mut CxxAllocator<std_shared_ptr_int_>;
    {}
}
pub unsafe fn __cpp2rust_copy_allocator_17(
    allocator: LvalueRef<CxxAllocator<(std_shared_ptr_int_, i32)>>,
    other: LvalueRef<Const<CxxAllocator<(std_shared_ptr_int_, i32)>>>,
) {
    let allocator = allocator.as_ptr() as *mut CxxAllocator<(std_shared_ptr_int_, i32)>;
    let other = other.as_ptr() as *const CxxAllocator<(std_shared_ptr_int_, i32)>;
    {}
}
pub unsafe fn __cpp2rust_copy_allocator_18(
    allocator: LvalueRef<CxxAllocator<std_shared_ptr_int_>>,
    other: LvalueRef<Const<CxxAllocator<std_shared_ptr_int_>>>,
) {
    let allocator = allocator.as_ptr() as *mut CxxAllocator<std_shared_ptr_int_>;
    let other = other.as_ptr() as *const CxxAllocator<std_shared_ptr_int_>;
    {}
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_equal_to_std_shared_ptr_int__ {
    __empty: EmptyObject,
}
impl std_equal_to_std_shared_ptr_int__ {
    pub unsafe fn operator_call(
        this: LvalueRef<Const<Self>>,
        a: LvalueRef<Const<std_shared_ptr_int_>>,
        b: LvalueRef<Const<std_shared_ptr_int_>>,
    ) -> bool {
        let this = this.as_ptr() as *const std_equal_to_std_shared_ptr_int__;
        let a = a.as_ptr() as *const std_shared_ptr_int_;
        let b = b.as_ptr() as *const std_shared_ptr_int_;
        return {
            let _a: *const std_shared_ptr_int_ = a;
            operator_eq_19(LvalueRef::bind(_a), LvalueRef::bind(b))
        };
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_less_std___control_block_ptr_ {
    __empty: EmptyObject,
}
impl std_less_std___control_block_ptr_ {
    pub unsafe fn operator_call(
        this: LvalueRef<Const<Self>>,
        a: LvalueRef<Const<*mut std___control_block>>,
        b: LvalueRef<Const<*mut std___control_block>>,
    ) -> bool {
        let this = this.as_ptr() as *const std_less_std___control_block_ptr_;
        let a = a.as_ptr() as *const *mut std___control_block;
        let b = b.as_ptr() as *const *mut std___control_block;
        return (*a) < (*b);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___cpp2rust_key_of_set_std_shared_ptr_int__ {
    __empty: EmptyObject,
}
impl std___cpp2rust_key_of_set_std_shared_ptr_int__ {
    pub unsafe fn key(
        value: LvalueRef<Const<std_shared_ptr_int_>>,
    ) -> LvalueRef<Const<std_shared_ptr_int_>> {
        let value = value.as_ptr() as *const std_shared_ptr_int_;
        return LvalueRef::bind(value);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___cpp2rust_key_of_map_std_shared_ptr_int___int_ {
    __empty: EmptyObject,
}
impl std___cpp2rust_key_of_map_std_shared_ptr_int___int_ {
    pub unsafe fn key(
        value: LvalueRef<Const<(std_shared_ptr_int_, i32)>>,
    ) -> LvalueRef<Const<std_shared_ptr_int_>> {
        let value = value.as_ptr() as *const (std_shared_ptr_int_, i32);
        return LvalueRef::bind(&(*value).0);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
pub struct std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_shared_ptr_int___int____std_pair_const_std_shared_ptr_int___int___std_allocator_std_pair_const_std_shared_ptr_int___int___
{
    pub __node_: *mut std___cpp2rust_tree_node_std_pair_const_std_shared_ptr_int___int__,
    pub __allocator_: *mut CxxAllocator<(std_shared_ptr_int_, i32)>,
}
impl std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_shared_ptr_int___int____std_pair_const_std_shared_ptr_int___int___std_allocator_std_pair_const_std_shared_ptr_int___int___ { pub unsafe fn constructor_1(this: *mut Self, ) { this.write(<Self as Default>::default()); } pub unsafe fn constructor_3(this: *mut Self, other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_shared_ptr_int___int____std_pair_const_std_shared_ptr_int___int___std_allocator_std_pair_const_std_shared_ptr_int___int___ >, ) { let other =  other.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_shared_ptr_int___int____std_pair_const_std_shared_ptr_int___int___std_allocator_std_pair_const_std_shared_ptr_int___int___  ; (&raw mut (*this).__node_).write(( * other ) . __node_ ); (&raw mut (*this).__allocator_).write(( * other ) . __allocator_ ); ( * other ) . __node_ = std::ptr::null_mut() ;
( * other ) . __allocator_ = std::ptr::null_mut() ;
} pub unsafe fn swap ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_shared_ptr_int___int____std_pair_const_std_shared_ptr_int___int___std_allocator_std_pair_const_std_shared_ptr_int___int___ >, ) { let this =  this.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_shared_ptr_int___int____std_pair_const_std_shared_ptr_int___int___std_allocator_std_pair_const_std_shared_ptr_int___int___  ; let other =  other.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_shared_ptr_int___int____std_pair_const_std_shared_ptr_int___int___std_allocator_std_pair_const_std_shared_ptr_int___int___  ; let mut node : *mut std___cpp2rust_tree_node_std_pair_const_std_shared_ptr_int___int__ = ( * this ) . __node_ ;
;
;
( * this ) . __node_ = ( * other ) . __node_ ;
( * other ) . __node_ = node ;
let mut allocator : *mut CxxAllocator<(std_shared_ptr_int_, i32)> = ( * this ) . __allocator_ ;
;
;
( * this ) . __allocator_ = ( * other ) . __allocator_ ;
( * other ) . __allocator_ = allocator ;
} }
impl MoveAssignable for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_shared_ptr_int___int____std_pair_const_std_shared_ptr_int___int___std_allocator_std_pair_const_std_shared_ptr_int___int___ { unsafe fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_shared_ptr_int___int____std_pair_const_std_shared_ptr_int___int___std_allocator_std_pair_const_std_shared_ptr_int___int___ >, ) -> LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_shared_ptr_int___int____std_pair_const_std_shared_ptr_int___int___std_allocator_std_pair_const_std_shared_ptr_int___int___ > { let this =  this.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_shared_ptr_int___int____std_pair_const_std_shared_ptr_int___int___std_allocator_std_pair_const_std_shared_ptr_int___int___  ; let other =  other.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_shared_ptr_int___int____std_pair_const_std_shared_ptr_int___int___std_allocator_std_pair_const_std_shared_ptr_int___int___  ; object!(taken, std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_shared_ptr_int___int____std_pair_const_std_shared_ptr_int___int___std_allocator_std_pair_const_std_shared_ptr_int___int___::constructor_3(RvalueRef::bind(other ))); ;
;
if   ( this ) != (   other   )   { std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_shared_ptr_int___int____std_pair_const_std_shared_ptr_int___int___std_allocator_std_pair_const_std_shared_ptr_int___int___::swap ( LvalueRef::bind(this ) , LvalueRef ::bind ( & mut taken ) , ) ;
} return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
impl Destructible for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_shared_ptr_int___int____std_pair_const_std_shared_ptr_int___int___std_allocator_std_pair_const_std_shared_ptr_int___int___ { unsafe fn destroy ( this: LvalueRef<Self> , ) { let _noexcept = ::libcc2rs::NoExcept::new(); let this =  this.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_shared_ptr_int___int____std_pair_const_std_shared_ptr_int___int___std_allocator_std_pair_const_std_shared_ptr_int___int___  ; if ! ( ( ( * this ) . __node_ ).is_null() ) {   { let _allocator: *const CxxAllocator<(std_shared_ptr_int_, i32)>  = & ( * ( * this ) . __allocator_ ) ; let _object: *mut std___cpp2rust_tree_node_std_pair_const_std_shared_ptr_int___int__  = ( * this ) . __node_ ; __cpp2rust_delete_7 ( LvalueRef ::bind ( _allocator ) , _object , ) }   ;
} { let __p = ( * this ) . __allocator_ ;
if !__p.is_null() { Destructible::destroy(ReferenceBinding::bind_lvalue(__p)) ;
::std::mem::drop(Box::from_raw(__p)) } } ;
} }
impl Default for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_shared_ptr_int___int____std_pair_const_std_shared_ptr_int___int___std_allocator_std_pair_const_std_shared_ptr_int___int___ { fn default() -> Self { unsafe { std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_shared_ptr_int___int____std_pair_const_std_shared_ptr_int___int___std_allocator_std_pair_const_std_shared_ptr_int___int___ { __node_ : std::ptr::null_mut() , __allocator_ : std::ptr::null_mut() , } } } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
pub struct std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_shared_ptr_int____std_shared_ptr_int___std_allocator_std_shared_ptr_int___
{
    pub __node_: *mut std___cpp2rust_hash_node_std_shared_ptr_int__,
    pub __allocator_: *mut CxxAllocator<std_shared_ptr_int_>,
}
impl std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_shared_ptr_int____std_shared_ptr_int___std_allocator_std_shared_ptr_int___ { pub unsafe fn constructor_1(this: *mut Self, ) { this.write(<Self as Default>::default()); } pub unsafe fn constructor_3(this: *mut Self, other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_shared_ptr_int____std_shared_ptr_int___std_allocator_std_shared_ptr_int___ >, ) { let other =  other.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_shared_ptr_int____std_shared_ptr_int___std_allocator_std_shared_ptr_int___  ; (&raw mut (*this).__node_).write(( * other ) . __node_ ); (&raw mut (*this).__allocator_).write(( * other ) . __allocator_ ); ( * other ) . __node_ = std::ptr::null_mut() ;
( * other ) . __allocator_ = std::ptr::null_mut() ;
} pub unsafe fn swap ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_shared_ptr_int____std_shared_ptr_int___std_allocator_std_shared_ptr_int___ >, ) { let this =  this.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_shared_ptr_int____std_shared_ptr_int___std_allocator_std_shared_ptr_int___  ; let other =  other.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_shared_ptr_int____std_shared_ptr_int___std_allocator_std_shared_ptr_int___  ; let mut node : *mut std___cpp2rust_hash_node_std_shared_ptr_int__ = ( * this ) . __node_ ;
;
;
( * this ) . __node_ = ( * other ) . __node_ ;
( * other ) . __node_ = node ;
let mut allocator : *mut CxxAllocator<std_shared_ptr_int_> = ( * this ) . __allocator_ ;
;
;
( * this ) . __allocator_ = ( * other ) . __allocator_ ;
( * other ) . __allocator_ = allocator ;
} }
impl MoveAssignable for std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_shared_ptr_int____std_shared_ptr_int___std_allocator_std_shared_ptr_int___ { unsafe fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_shared_ptr_int____std_shared_ptr_int___std_allocator_std_shared_ptr_int___ >, ) -> LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_shared_ptr_int____std_shared_ptr_int___std_allocator_std_shared_ptr_int___ > { let this =  this.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_shared_ptr_int____std_shared_ptr_int___std_allocator_std_shared_ptr_int___  ; let other =  other.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_shared_ptr_int____std_shared_ptr_int___std_allocator_std_shared_ptr_int___  ; object!(taken, std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_shared_ptr_int____std_shared_ptr_int___std_allocator_std_shared_ptr_int___::constructor_3(RvalueRef::bind(other ))); ;
;
if   ( this ) != (   other   )   { std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_shared_ptr_int____std_shared_ptr_int___std_allocator_std_shared_ptr_int___::swap ( LvalueRef::bind(this ) , LvalueRef ::bind ( & mut taken ) , ) ;
} return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
impl Destructible for std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_shared_ptr_int____std_shared_ptr_int___std_allocator_std_shared_ptr_int___ { unsafe fn destroy ( this: LvalueRef<Self> , ) { let _noexcept = ::libcc2rs::NoExcept::new(); let this =  this.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_shared_ptr_int____std_shared_ptr_int___std_allocator_std_shared_ptr_int___  ; if ! ( ( ( * this ) . __node_ ).is_null() ) {   { let _allocator: *const CxxAllocator<std_shared_ptr_int_>  = & ( * ( * this ) . __allocator_ ) ; let _object: *mut std___cpp2rust_hash_node_std_shared_ptr_int__  = ( * this ) . __node_ ; __cpp2rust_delete_8 ( LvalueRef ::bind ( _allocator ) , _object , ) }   ;
} { let __p = ( * this ) . __allocator_ ;
if !__p.is_null() { Destructible::destroy(ReferenceBinding::bind_lvalue(__p)) ;
::std::mem::drop(Box::from_raw(__p)) } } ;
} }
impl Default for std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_shared_ptr_int____std_shared_ptr_int___std_allocator_std_shared_ptr_int___ { fn default() -> Self { unsafe { std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_shared_ptr_int____std_shared_ptr_int___std_allocator_std_shared_ptr_int___ { __node_ : std::ptr::null_mut() , __allocator_ : std::ptr::null_mut() , } } } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(move_assign)]
pub struct std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_std_shared_ptr_int___int___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_shared_ptr_int___int____std_pair_const_std_shared_ptr_int___int___std_allocator_std_pair_const_std_shared_ptr_int___int____ { pub position : std___cpp2rust_tree_iterator_std_pair_const_std_shared_ptr_int___int___false_ , pub inserted : bool , pub node : std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_shared_ptr_int___int____std_pair_const_std_shared_ptr_int___int___std_allocator_std_pair_const_std_shared_ptr_int___int___ , }
impl std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_std_shared_ptr_int___int___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_shared_ptr_int___int____std_pair_const_std_shared_ptr_int___int___std_allocator_std_pair_const_std_shared_ptr_int___int____ { pub unsafe fn constructor_3(this: *mut Self, _a0: RvalueRef<std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_std_shared_ptr_int___int___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_shared_ptr_int___int____std_pair_const_std_shared_ptr_int___int___std_allocator_std_pair_const_std_shared_ptr_int___int____ >, ) { let _a0 =  _a0.as_ptr() as *mut std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_std_shared_ptr_int___int___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_shared_ptr_int___int____std_pair_const_std_shared_ptr_int___int___std_allocator_std_pair_const_std_shared_ptr_int___int____  ; (&raw mut (*this).position).write(( * _a0 ) . position ); (&raw mut (*this).inserted).write(( * _a0 ) . inserted ); std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_shared_ptr_int___int____std_pair_const_std_shared_ptr_int___int___std_allocator_std_pair_const_std_shared_ptr_int___int___::constructor_3(&raw mut (*this).node, RvalueRef::bind(& mut ( * _a0 ) . node )) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).node));
 } }); } pub unsafe fn constructor_1(this: *mut Self, ) { this.write(<Self as Default>::default()); } }
impl Default for std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_std_shared_ptr_int___int___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_shared_ptr_int___int____std_pair_const_std_shared_ptr_int___int___std_allocator_std_pair_const_std_shared_ptr_int___int____ { fn default() -> Self { unsafe { std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_std_shared_ptr_int___int___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_shared_ptr_int___int____std_pair_const_std_shared_ptr_int___int___std_allocator_std_pair_const_std_shared_ptr_int___int____ { position : <std___cpp2rust_tree_iterator_std_pair_const_std_shared_ptr_int___int___false_ >::default() , inserted : false , node : <std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_shared_ptr_int___int____std_pair_const_std_shared_ptr_int___int___std_allocator_std_pair_const_std_shared_ptr_int___int___ >::default() , } } } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(move_assign)]
pub struct std___cpp2rust_insert_return_std___cpp2rust_hash_iterator_std_shared_ptr_int___true___std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_shared_ptr_int____std_shared_ptr_int___std_allocator_std_shared_ptr_int____ { pub position : std___cpp2rust_hash_iterator_std_shared_ptr_int___true_ , pub inserted : bool , pub node : std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_shared_ptr_int____std_shared_ptr_int___std_allocator_std_shared_ptr_int___ , }
impl std___cpp2rust_insert_return_std___cpp2rust_hash_iterator_std_shared_ptr_int___true___std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_shared_ptr_int____std_shared_ptr_int___std_allocator_std_shared_ptr_int____ { pub unsafe fn constructor_3(this: *mut Self, _a0: RvalueRef<std___cpp2rust_insert_return_std___cpp2rust_hash_iterator_std_shared_ptr_int___true___std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_shared_ptr_int____std_shared_ptr_int___std_allocator_std_shared_ptr_int____ >, ) { let _a0 =  _a0.as_ptr() as *mut std___cpp2rust_insert_return_std___cpp2rust_hash_iterator_std_shared_ptr_int___true___std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_shared_ptr_int____std_shared_ptr_int___std_allocator_std_shared_ptr_int____  ; (&raw mut (*this).position).write(( * _a0 ) . position ); (&raw mut (*this).inserted).write(( * _a0 ) . inserted ); std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_shared_ptr_int____std_shared_ptr_int___std_allocator_std_shared_ptr_int___::constructor_3(&raw mut (*this).node, RvalueRef::bind(& mut ( * _a0 ) . node )) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).node));
 } }); } pub unsafe fn constructor_1(this: *mut Self, ) { this.write(<Self as Default>::default()); } }
impl Default for std___cpp2rust_insert_return_std___cpp2rust_hash_iterator_std_shared_ptr_int___true___std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_shared_ptr_int____std_shared_ptr_int___std_allocator_std_shared_ptr_int____ { fn default() -> Self { unsafe { std___cpp2rust_insert_return_std___cpp2rust_hash_iterator_std_shared_ptr_int___true___std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_shared_ptr_int____std_shared_ptr_int___std_allocator_std_shared_ptr_int____ { position : <std___cpp2rust_hash_iterator_std_shared_ptr_int___true_ >::default() , inserted : false , node : <std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_shared_ptr_int____std_shared_ptr_int___std_allocator_std_shared_ptr_int___ >::default() , } } } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_tree_link {
    pub parent: *mut std___cpp2rust_tree_link,
    pub left: *mut std___cpp2rust_tree_link,
    pub right: *mut std___cpp2rust_tree_link,
    pub red: bool,
}
impl std___cpp2rust_tree_link {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
}
impl Default for std___cpp2rust_tree_link {
    fn default() -> Self {
        unsafe {
            std___cpp2rust_tree_link {
                parent: std::ptr::null_mut(),
                left: std::ptr::null_mut(),
                right: std::ptr::null_mut(),
                red: true,
            }
        }
    }
}
impl std___cpp2rust_tree_node_std_pair_const_std_shared_ptr_int___int__ {
    pub unsafe fn constructor_1_2(
        this: *mut Self,
        args: LvalueRef<Const<(std_shared_ptr_int_, i32)>>,
    ) {
        let args = args.as_ptr() as *const (std_shared_ptr_int_, i32);
        (&raw mut (*this).__base).write(<std___cpp2rust_tree_link>::default());
        Constructor::construct(&raw mut (*this).value, ((args).bind_lvalue_const(),));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).value));
            }
        });
    }
}
impl std___cpp2rust_tree_node_std_pair_const_std_shared_ptr_int___int__ {
    pub unsafe fn constructor_1_3(this: *mut Self, args: RvalueRef<(std_shared_ptr_int_, i32)>) {
        let args = args.as_ptr() as *mut (std_shared_ptr_int_, i32);
        (&raw mut (*this).__base).write(<std___cpp2rust_tree_link>::default());
        move_keyed_pair(&raw mut (*this).value, (args).bind_rvalue());
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).value));
            }
        });
    }
}
impl std___cpp2rust_tree_node_std_pair_const_std_shared_ptr_int___int__ {
    pub unsafe fn constructor_2_1(
        this: *mut Self,
        mut _a0: std___cpp2rust_mapped,
        key: LvalueRef<Const<std_shared_ptr_int_>>,
    ) {
        let key = key.as_ptr() as *const std_shared_ptr_int_;
        (&raw mut (*this).__base).write(<std___cpp2rust_tree_link>::default());
        {
            std_shared_ptr_int_::constructor_10(
                &raw mut (*&raw mut (*this).value).0,
                LvalueRef::bind(key),
            );
            (&raw mut (*&raw mut (*this).value).1).write(0_i32);
        };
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
#[derive(CppRecord, Destructible)]
pub struct std___cpp2rust_tree_node_std_pair_const_std_shared_ptr_int___int__ {
    pub __base: std___cpp2rust_tree_link,
    pub value: (std_shared_ptr_int_, i32),
}
impl std___cpp2rust_tree_node_std_pair_const_std_shared_ptr_int___int__ {
    pub unsafe fn constructor_5(
        this: *mut Self,
        _a0: LvalueRef<Const<std___cpp2rust_tree_node_std_pair_const_std_shared_ptr_int___int__>>,
    ) {
        let _a0 = _a0.as_ptr()
            as *const std___cpp2rust_tree_node_std_pair_const_std_shared_ptr_int___int__;
        (&raw mut (*this).__base).write((*_a0).__base);
        Constructor::construct(
            &raw mut (*this).value,
            ((&(*_a0).value).bind_lvalue_const(),),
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
        _a0: RvalueRef<std___cpp2rust_tree_node_std_pair_const_std_shared_ptr_int___int__>,
    ) {
        let _a0 =
            _a0.as_ptr() as *mut std___cpp2rust_tree_node_std_pair_const_std_shared_ptr_int___int__;
        (&raw mut (*this).__base).write((*_a0).__base);
        move_keyed_pair(&raw mut (*this).value, (&mut (*_a0).value).bind_rvalue());
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).value));
            }
        });
    }
}
pub unsafe fn __cpp2rust_tree_next_20(
    mut link: *mut std___cpp2rust_tree_link,
) -> *mut std___cpp2rust_tree_link {
    if !(((*link).right).is_null()) {
        link = (*link).right;
        'loop_: while !(((*link).left).is_null()) {
            link = (*link).left;
        }
        return link;
    }
    let mut parent: *mut std___cpp2rust_tree_link = (*link).parent;
    'loop_: while (link) == ((*parent).right) {
        link = parent;
        parent = (*parent).parent;
    }
    return if ((*link).right) != (parent) {
        parent
    } else {
        link
    };
}
pub unsafe fn __cpp2rust_tree_previous_21(
    mut link: *mut std___cpp2rust_tree_link,
) -> *mut std___cpp2rust_tree_link {
    if ((*link).red) && ((((*link).parent).is_null()) || (((*(*link).parent).parent) == (link))) {
        return (*link).right;
    }
    if !(((*link).left).is_null()) {
        link = (*link).left;
        'loop_: while !(((*link).right).is_null()) {
            link = (*link).right;
        }
        return link;
    }
    let mut parent: *mut std___cpp2rust_tree_link = (*link).parent;
    'loop_: while (link) == ((*parent).left) {
        link = parent;
        parent = (*parent).parent;
    }
    return parent;
}
pub unsafe fn __cpp2rust_tree_replace_22(
    mut header: *mut std___cpp2rust_tree_link,
    mut from: *mut std___cpp2rust_tree_link,
    mut to: *mut std___cpp2rust_tree_link,
) {
    let mut parent: *mut std___cpp2rust_tree_link = (*from).parent;
    if (parent) == (header) {
        (*header).parent = to;
    } else if (from) == ((*parent).left) {
        (*parent).left = to;
    } else {
        (*parent).right = to;
    }
    if !((to).is_null()) {
        (*to).parent = parent;
    }
}
pub unsafe fn __cpp2rust_tree_rotate_left_23(
    mut header: *mut std___cpp2rust_tree_link,
    mut link: *mut std___cpp2rust_tree_link,
) {
    let mut up: *mut std___cpp2rust_tree_link = (*link).right;
    (*link).right = (*up).left;
    if !(((*up).left).is_null()) {
        (*(*up).left).parent = link;
    }
    __cpp2rust_tree_replace_22(header, link, up);
    (*up).left = link;
    (*link).parent = up;
}
pub unsafe fn __cpp2rust_tree_rotate_right_24(
    mut header: *mut std___cpp2rust_tree_link,
    mut link: *mut std___cpp2rust_tree_link,
) {
    let mut up: *mut std___cpp2rust_tree_link = (*link).left;
    (*link).left = (*up).right;
    if !(((*up).right).is_null()) {
        (*(*up).right).parent = link;
    }
    __cpp2rust_tree_replace_22(header, link, up);
    (*up).right = link;
    (*link).parent = up;
}
pub unsafe fn __cpp2rust_tree_insert_25(
    mut header: *mut std___cpp2rust_tree_link,
    mut parent: *mut std___cpp2rust_tree_link,
    mut left: bool,
    mut link: *mut std___cpp2rust_tree_link,
) {
    (*link).parent = parent;
    (*link).left = std::ptr::null_mut();
    (*link).right = std::ptr::null_mut();
    (*link).red = true;
    if (parent) == (header) {
        (*header).parent = link;
        (*header).left = link;
        (*header).right = link;
    } else if left {
        (*parent).left = link;
        if (parent) == ((*header).left) {
            (*header).left = link;
        }
    } else {
        (*parent).right = link;
        if (parent) == ((*header).right) {
            (*header).right = link;
        }
    }
    'loop_: while ((link) != ((*header).parent)) && ((*(*link).parent).red) {
        parent = (*link).parent;
        let mut grandparent: *mut std___cpp2rust_tree_link = (*parent).parent;
        let mut parent_left: bool = (parent) == ((*grandparent).left);
        let mut uncle: *mut std___cpp2rust_tree_link = if parent_left {
            (*grandparent).right
        } else {
            (*grandparent).left
        };
        if (!((uncle).is_null())) && ((*uncle).red) {
            (*parent).red = false;
            (*uncle).red = false;
            (*grandparent).red = true;
            link = grandparent;
            continue 'loop_;
        }
        if parent_left {
            if (link) == ((*parent).right) {
                __cpp2rust_tree_rotate_left_23(header, parent);
                link = parent;
                parent = (*link).parent;
            }
            (*parent).red = false;
            (*grandparent).red = true;
            __cpp2rust_tree_rotate_right_24(header, grandparent);
        } else {
            if (link) == ((*parent).left) {
                __cpp2rust_tree_rotate_right_24(header, parent);
                link = parent;
                parent = (*link).parent;
            }
            (*parent).red = false;
            (*grandparent).red = true;
            __cpp2rust_tree_rotate_left_23(header, grandparent);
        }
    }
    (*(*header).parent).red = false;
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_tree_iterator_std_pair_const_std_shared_ptr_int___int___false_ {
    pub __link_: *mut std___cpp2rust_tree_link,
}
impl std___cpp2rust_tree_iterator_std_pair_const_std_shared_ptr_int___int___false_ {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn constructor_2(this: *mut Self, mut link: *mut std___cpp2rust_tree_link) {
        (&raw mut (*this).__link_).write(link);
    }
    pub unsafe fn operator_deref(
        this: LvalueRef<Const<Self>>,
    ) -> LvalueRef<(std_shared_ptr_int_, i32)> {
        let this = this.as_ptr()
            as *const std___cpp2rust_tree_iterator_std_pair_const_std_shared_ptr_int___int___false_;
        return LvalueRef::bind(
            &mut (*(derived_ptr!(
                (*this).__link_,
                std___cpp2rust_tree_node_std_pair_const_std_shared_ptr_int___int__,
                __base
            )
                as *mut std___cpp2rust_tree_node_std_pair_const_std_shared_ptr_int___int__))
                .value,
        );
    }
    pub unsafe fn operator_arrow(this: LvalueRef<Const<Self>>) -> *mut (std_shared_ptr_int_, i32) {
        let this = this.as_ptr()
            as *const std___cpp2rust_tree_iterator_std_pair_const_std_shared_ptr_int___int___false_;
        return &mut (*(derived_ptr!(
            (*this).__link_,
            std___cpp2rust_tree_node_std_pair_const_std_shared_ptr_int___int__,
            __base
        )
            as *mut std___cpp2rust_tree_node_std_pair_const_std_shared_ptr_int___int__))
            .value as *mut (std_shared_ptr_int_, i32);
    }
    pub unsafe fn operator_inc_6(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std___cpp2rust_tree_iterator_std_pair_const_std_shared_ptr_int___int___false_>
    {
        let this = this.as_ptr()
            as *mut std___cpp2rust_tree_iterator_std_pair_const_std_shared_ptr_int___int___false_;
        (*this).__link_ = __cpp2rust_tree_next_20((*this).__link_);
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn operator_post_inc_7(
        this: LvalueRef<Self>,
        mut _a0: i32,
    ) -> std___cpp2rust_tree_iterator_std_pair_const_std_shared_ptr_int___int___false_ {
        let this = this.as_ptr()
            as *mut std___cpp2rust_tree_iterator_std_pair_const_std_shared_ptr_int___int___false_;
        let mut old: std___cpp2rust_tree_iterator_std_pair_const_std_shared_ptr_int___int___false_ =
            *this;
        (*this).__link_ = __cpp2rust_tree_next_20((*this).__link_);
        return old;
    }
}
impl IteratorTraits
    for std___cpp2rust_tree_iterator_std_pair_const_std_shared_ptr_int___int___false_
{
    type DifferenceType = isize;
    type ValueType = (std_shared_ptr_int_, i32);
    type Pointer = *mut (std_shared_ptr_int_, i32);
    type Reference = LvalueRef<(std_shared_ptr_int_, i32)>;
    type IteratorCategory = BidirectionalIteratorTag;
}
impl Default for std___cpp2rust_tree_iterator_std_pair_const_std_shared_ptr_int___int___false_ {
    fn default() -> Self {
        unsafe {
            std___cpp2rust_tree_iterator_std_pair_const_std_shared_ptr_int___int___false_ {
                __link_: std::ptr::null_mut(),
            }
        }
    }
}
impl std___cpp2rust_tree_iterator_std_pair_const_std_shared_ptr_int___int___true_ {
    pub unsafe fn constructor_3_1(
        this: *mut Self,
        other: LvalueRef<
            Const<std___cpp2rust_tree_iterator_std_pair_const_std_shared_ptr_int___int___false_>,
        >,
    ) {
        let other = other.as_ptr()
            as *const std___cpp2rust_tree_iterator_std_pair_const_std_shared_ptr_int___int___false_;
        (&raw mut (*this).__link_).write((*other).__link_);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_tree_iterator_std_pair_const_std_shared_ptr_int___int___true_ {
    pub __link_: *mut std___cpp2rust_tree_link,
}
impl std___cpp2rust_tree_iterator_std_pair_const_std_shared_ptr_int___int___true_ {}
impl IteratorTraits
    for std___cpp2rust_tree_iterator_std_pair_const_std_shared_ptr_int___int___true_
{
    type DifferenceType = isize;
    type ValueType = (std_shared_ptr_int_, i32);
    type Pointer = *const (std_shared_ptr_int_, i32);
    type Reference = LvalueRef<Const<(std_shared_ptr_int_, i32)>>;
    type IteratorCategory = BidirectionalIteratorTag;
}
pub unsafe fn operator_eq_26(
    a: LvalueRef<
        Const<std___cpp2rust_tree_iterator_std_pair_const_std_shared_ptr_int___int___false_>,
    >,
    b: LvalueRef<
        Const<std___cpp2rust_tree_iterator_std_pair_const_std_shared_ptr_int___int___false_>,
    >,
) -> bool {
    let a = a.as_ptr()
        as *const std___cpp2rust_tree_iterator_std_pair_const_std_shared_ptr_int___int___false_;
    let b = b.as_ptr()
        as *const std___cpp2rust_tree_iterator_std_pair_const_std_shared_ptr_int___int___false_;
    return ((*a).__link_) == ((*b).__link_);
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord)]
pub struct std___cpp2rust_tree_std_shared_ptr_int___std_pair_const_std_shared_ptr_int___int___std___cpp2rust_key_of_map_std_shared_ptr_int___int___std_owner_less_std_shared_ptr_int____std_allocator_std_pair_const_std_shared_ptr_int___int____true_
{
    header_: *mut std___cpp2rust_tree_link,
    size_: usize,
    compare_: std_owner_less_std_shared_ptr_int__,
    allocator_: CxxAllocator<(std_shared_ptr_int_, i32)>,
}
impl std___cpp2rust_tree_std_shared_ptr_int___std_pair_const_std_shared_ptr_int___int___std___cpp2rust_key_of_map_std_shared_ptr_int___int___std_owner_less_std_shared_ptr_int____std_allocator_std_pair_const_std_shared_ptr_int___int____true_ { pub unsafe fn constructor_1(this: *mut Self, ) { (&raw mut (*this).header_).write( Box::leak(Box::<std___cpp2rust_tree_link >::new(<std___cpp2rust_tree_link >::default() )) as *mut std___cpp2rust_tree_link   ); (&raw mut (*this).size_).write(0_usize ); (&raw mut (*this).compare_).write(<std_owner_less_std_shared_ptr_int__ >::default() ); (&raw mut (*this).allocator_).write(CxxAllocator::zero_init() ); let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).allocator_));
 } }); std___cpp2rust_tree_std_shared_ptr_int___std_pair_const_std_shared_ptr_int___int___std___cpp2rust_key_of_map_std_shared_ptr_int___int___std_owner_less_std_shared_ptr_int____std_allocator_std_pair_const_std_shared_ptr_int___int____true_::__reset ( LvalueRef::bind(this ) , ) ;
} pub unsafe fn constructor_10(this: *mut Self, other: LvalueRef<Const<std___cpp2rust_tree_std_shared_ptr_int___std_pair_const_std_shared_ptr_int___int___std___cpp2rust_key_of_map_std_shared_ptr_int___int___std_owner_less_std_shared_ptr_int____std_allocator_std_pair_const_std_shared_ptr_int___int____true_ >>, ) { let other =  other.as_ptr() as *const std___cpp2rust_tree_std_shared_ptr_int___std_pair_const_std_shared_ptr_int___int___std___cpp2rust_key_of_map_std_shared_ptr_int___int___std_owner_less_std_shared_ptr_int____std_allocator_std_pair_const_std_shared_ptr_int___int____true_  ; (&raw mut (*this).header_).write( Box::leak(Box::<std___cpp2rust_tree_link >::new(<std___cpp2rust_tree_link >::default() )) as *mut std___cpp2rust_tree_link   ); (&raw mut (*this).size_).write(0_usize ); (&raw mut (*this).compare_).write(( * other ) . compare_ ); __cpp2rust_copied_9 ( &raw mut (*this).allocator_ , LvalueRef ::bind ( & ( * other ) . allocator_ ) , ) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).allocator_));
 } }); std___cpp2rust_tree_std_shared_ptr_int___std_pair_const_std_shared_ptr_int___int___std___cpp2rust_key_of_map_std_shared_ptr_int___int___std_owner_less_std_shared_ptr_int____std_allocator_std_pair_const_std_shared_ptr_int___int____true_::__reset ( LvalueRef::bind(this ) , ) ;
std___cpp2rust_tree_std_shared_ptr_int___std_pair_const_std_shared_ptr_int___int___std___cpp2rust_key_of_map_std_shared_ptr_int___int___std_owner_less_std_shared_ptr_int____std_allocator_std_pair_const_std_shared_ptr_int___int____true_::__copy_from ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
} pub unsafe fn constructor_12(this: *mut Self, other: RvalueRef<std___cpp2rust_tree_std_shared_ptr_int___std_pair_const_std_shared_ptr_int___int___std___cpp2rust_key_of_map_std_shared_ptr_int___int___std_owner_less_std_shared_ptr_int____std_allocator_std_pair_const_std_shared_ptr_int___int____true_ >, ) { let other =  other.as_ptr() as *mut std___cpp2rust_tree_std_shared_ptr_int___std_pair_const_std_shared_ptr_int___int___std___cpp2rust_key_of_map_std_shared_ptr_int___int___std_owner_less_std_shared_ptr_int____std_allocator_std_pair_const_std_shared_ptr_int___int____true_  ; (&raw mut (*this).header_).write(( * other ) . header_ ); (&raw mut (*this).size_).write(( * other ) . size_ ); (&raw mut (*this).compare_).write(( * other ) . compare_ ); (&raw mut (*this).allocator_).write(Default::default() ); let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).allocator_));
 } }); ( * other ) . header_ =  Box::leak(Box::<std___cpp2rust_tree_link >::new(<std___cpp2rust_tree_link >::default() )) as *mut std___cpp2rust_tree_link   ;
std___cpp2rust_tree_std_shared_ptr_int___std_pair_const_std_shared_ptr_int___int___std___cpp2rust_key_of_map_std_shared_ptr_int___int___std_owner_less_std_shared_ptr_int____std_allocator_std_pair_const_std_shared_ptr_int___int____true_::__reset ( LvalueRef::bind(&raw mut ( * other ) ) , ) ;
} pub unsafe fn begin_18 ( this: LvalueRef<Self> , ) -> std___cpp2rust_tree_iterator_std_pair_const_std_shared_ptr_int___int___false_ { let this =  this.as_ptr() as *mut std___cpp2rust_tree_std_shared_ptr_int___std_pair_const_std_shared_ptr_int___int___std___cpp2rust_key_of_map_std_shared_ptr_int___int___std_owner_less_std_shared_ptr_int____std_allocator_std_pair_const_std_shared_ptr_int___int____true_  ; return { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_std_shared_ptr_int___int___false_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_std_shared_ptr_int___int___false_::constructor_2(&raw mut __v, ( * ( * this ) . header_ ) . left ) ;
__v } ;
} pub unsafe fn end_21 ( this: LvalueRef<Self> , ) -> std___cpp2rust_tree_iterator_std_pair_const_std_shared_ptr_int___int___false_ { let this =  this.as_ptr() as *mut std___cpp2rust_tree_std_shared_ptr_int___std_pair_const_std_shared_ptr_int___int___std___cpp2rust_key_of_map_std_shared_ptr_int___int___std_owner_less_std_shared_ptr_int____std_allocator_std_pair_const_std_shared_ptr_int___int____true_  ; return { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_std_shared_ptr_int___int___false_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_std_shared_ptr_int___int___false_::constructor_2(&raw mut __v, ( * this ) . header_ ) ;
__v } ;
} pub unsafe fn size ( this: LvalueRef<Const<Self>> , ) -> usize { let this =  this.as_ptr() as *const std___cpp2rust_tree_std_shared_ptr_int___std_pair_const_std_shared_ptr_int___int___std___cpp2rust_key_of_map_std_shared_ptr_int___int___std_owner_less_std_shared_ptr_int____std_allocator_std_pair_const_std_shared_ptr_int___int____true_  ; return ( * this ) . size_ ;
} pub unsafe fn clear ( this: LvalueRef<Self> , ) { let _noexcept = ::libcc2rs::NoExcept::new(); let this =  this.as_ptr() as *mut std___cpp2rust_tree_std_shared_ptr_int___std_pair_const_std_shared_ptr_int___int___std___cpp2rust_key_of_map_std_shared_ptr_int___int___std_owner_less_std_shared_ptr_int____std_allocator_std_pair_const_std_shared_ptr_int___int____true_  ;   { let _link: *mut std___cpp2rust_tree_link  = ( * ( * this ) . header_ ) . parent ; std___cpp2rust_tree_std_shared_ptr_int___std_pair_const_std_shared_ptr_int___int___std___cpp2rust_key_of_map_std_shared_ptr_int___int___std_owner_less_std_shared_ptr_int____std_allocator_std_pair_const_std_shared_ptr_int___int____true_::__destroy ( LvalueRef::bind(this ) , _link , ) }   ;
std___cpp2rust_tree_std_shared_ptr_int___std_pair_const_std_shared_ptr_int___int___std___cpp2rust_key_of_map_std_shared_ptr_int___int___std_owner_less_std_shared_ptr_int____std_allocator_std_pair_const_std_shared_ptr_int___int____true_::__reset ( LvalueRef::bind(this ) , ) ;
} pub unsafe fn lower_bound_60 ( this: LvalueRef<Self> , key: LvalueRef<Const<std_shared_ptr_int_ >>, ) -> std___cpp2rust_tree_iterator_std_pair_const_std_shared_ptr_int___int___false_ { let this =  this.as_ptr() as *mut std___cpp2rust_tree_std_shared_ptr_int___std_pair_const_std_shared_ptr_int___int___std___cpp2rust_key_of_map_std_shared_ptr_int___int___std_owner_less_std_shared_ptr_int____std_allocator_std_pair_const_std_shared_ptr_int___int____true_  ; let key =  key.as_ptr() as *const std_shared_ptr_int_  ; return { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_std_shared_ptr_int___int___false_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_std_shared_ptr_int___int___false_::constructor_2(&raw mut __v, std___cpp2rust_tree_std_shared_ptr_int___std_pair_const_std_shared_ptr_int___int___std___cpp2rust_key_of_map_std_shared_ptr_int___int___std_owner_less_std_shared_ptr_int____std_allocator_std_pair_const_std_shared_ptr_int___int____true_::__lower_bound_81_class_std_shared_ptr_int_ ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind ( key ) , ) ) ;
__v } ;
} unsafe fn __delete ( this: LvalueRef<Const<Self>> , mut node : *mut std___cpp2rust_tree_node_std_pair_const_std_shared_ptr_int___int__ , ) { let this =  this.as_ptr() as *const std___cpp2rust_tree_std_shared_ptr_int___std_pair_const_std_shared_ptr_int___int___std___cpp2rust_key_of_map_std_shared_ptr_int___int___std_owner_less_std_shared_ptr_int____std_allocator_std_pair_const_std_shared_ptr_int___int____true_  ; __cpp2rust_delete_7 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , node , ) ;
} unsafe fn __take ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_tree_std_shared_ptr_int___std_pair_const_std_shared_ptr_int___int___std___cpp2rust_key_of_map_std_shared_ptr_int___int___std_owner_less_std_shared_ptr_int____std_allocator_std_pair_const_std_shared_ptr_int___int____true_ >, ) { let this =  this.as_ptr() as *mut std___cpp2rust_tree_std_shared_ptr_int___std_pair_const_std_shared_ptr_int___int___std___cpp2rust_key_of_map_std_shared_ptr_int___int___std_owner_less_std_shared_ptr_int____std_allocator_std_pair_const_std_shared_ptr_int___int____true_  ; let other =  other.as_ptr() as *mut std___cpp2rust_tree_std_shared_ptr_int___std_pair_const_std_shared_ptr_int___int___std___cpp2rust_key_of_map_std_shared_ptr_int___int___std_owner_less_std_shared_ptr_int____std_allocator_std_pair_const_std_shared_ptr_int___int____true_  ; if   { let _a: *const CxxAllocator<(std_shared_ptr_int_, i32)>  = & ( * this ) . allocator_ ; let _b: *const CxxAllocator<(std_shared_ptr_int_, i32)>  = & ( * other ) . allocator_ ; __cpp2rust_same_allocator_11 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( _b ) , ) }   { swap((& mut ( * this ) . header_ ).bind_lvalue(), (& mut ( * other ) . header_ ).bind_lvalue()) ;
swap(((& mut ( * this ) . size_  as *mut usize).cast::<u64>()).bind_lvalue(), ((& mut ( * other ) . size_  as *mut usize).cast::<u64>()).bind_lvalue()) ;
;
return ;
;
} { let mut position : std___cpp2rust_tree_iterator_std_pair_const_std_shared_ptr_int___int___false_ = std___cpp2rust_tree_std_shared_ptr_int___std_pair_const_std_shared_ptr_int___int___std___cpp2rust_key_of_map_std_shared_ptr_int___int___std_owner_less_std_shared_ptr_int____std_allocator_std_pair_const_std_shared_ptr_int___int____true_::begin_18 ( LvalueRef::bind(&raw mut ( * other ) ) , ) ;
;
;
'loop_: while { temporary!(__tmp_0: std___cpp2rust_tree_iterator_std_pair_const_std_shared_ptr_int___int___false_ = ZeroInitialization::zero_init());! (   { let _a: *const std___cpp2rust_tree_iterator_std_pair_const_std_shared_ptr_int___int___false_  = & position ; temporary!(__tmp_0 = std___cpp2rust_tree_std_shared_ptr_int___std_pair_const_std_shared_ptr_int___int___std___cpp2rust_key_of_map_std_shared_ptr_int___int___std_owner_less_std_shared_ptr_int____std_allocator_std_pair_const_std_shared_ptr_int___int____true_::end_21 ( LvalueRef::bind(&raw mut ( * other ) ) , ) ); operator_eq_26 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( & mut __tmp_0 ) , ) }   ) } { 'for_body: { { temporary!(__tmp_1: std___cpp2rust_tree_iterator_std_pair_const_std_shared_ptr_int___int___false_ = ZeroInitialization::zero_init());  { let __object = this ; let _hint: std___cpp2rust_tree_iterator_std_pair_const_std_shared_ptr_int___int___true_  = { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_std_shared_ptr_int___int___true_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_std_shared_ptr_int___int___true_::constructor_3_1(&raw mut __v, LvalueRef::bind(temporary!(__tmp_1 = std___cpp2rust_tree_std_shared_ptr_int___std_pair_const_std_shared_ptr_int___int___std___cpp2rust_key_of_map_std_shared_ptr_int___int___std_owner_less_std_shared_ptr_int____std_allocator_std_pair_const_std_shared_ptr_int___int____true_::end_21 ( LvalueRef::bind(this ) , ) ) )) ;
__v } ; let _node: *mut std___cpp2rust_tree_node_std_pair_const_std_shared_ptr_int___int__  = std___cpp2rust_tree_std_shared_ptr_int___std_pair_const_std_shared_ptr_int___int___std___cpp2rust_key_of_map_std_shared_ptr_int___int___std_owner_less_std_shared_ptr_int____std_allocator_std_pair_const_std_shared_ptr_int___int____true_::__new_77_struct_std_pair_const_class_std_shared_ptr_int___int_ ( LvalueRef::bind(( this ) .cast_const() ) , RvalueRef ::bind ( & mut ( * ((std___cpp2rust_tree_iterator_std_pair_const_std_shared_ptr_int___int___false_ :: operator_deref ( LvalueRef::bind(&raw const position ) , ) ).as_ptr() as *mut (std_shared_ptr_int_, i32) ) ) ) , ) ; std___cpp2rust_tree_std_shared_ptr_int___std_pair_const_std_shared_ptr_int___int___std___cpp2rust_key_of_map_std_shared_ptr_int___int___std_owner_less_std_shared_ptr_int____std_allocator_std_pair_const_std_shared_ptr_int___int____true_::__insert_hint ( LvalueRef::bind(__object) , _hint , _node , ) }   } ;
} std___cpp2rust_tree_iterator_std_pair_const_std_shared_ptr_int___int___false_ :: operator_inc_6 ( LvalueRef::bind(&raw mut position ) , ) ;
} } std___cpp2rust_tree_std_shared_ptr_int___std_pair_const_std_shared_ptr_int___int___std___cpp2rust_key_of_map_std_shared_ptr_int___int___std_owner_less_std_shared_ptr_int____std_allocator_std_pair_const_std_shared_ptr_int___int____true_::clear ( LvalueRef::bind(&raw mut ( * other ) ) , ) ;
} unsafe fn __key ( mut link : *const std___cpp2rust_tree_link , ) -> LvalueRef<Const<std_shared_ptr_int_ >> { return LvalueRef ::bind (  (std___cpp2rust_key_of_map_std_shared_ptr_int___int_::key ( LvalueRef ::bind ( & ( * (derived_ptr!(link , std___cpp2rust_tree_node_std_pair_const_std_shared_ptr_int___int__, __base) as *const std___cpp2rust_tree_node_std_pair_const_std_shared_ptr_int___int__ ) ) . value ) , ) ).as_ptr() as *const std_shared_ptr_int_   ) ;
} unsafe fn __unique_parent ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<std_shared_ptr_int_ >>, ) -> *mut std___cpp2rust_tree_link { let this =  this.as_ptr() as *const std___cpp2rust_tree_std_shared_ptr_int___std_pair_const_std_shared_ptr_int___int___std___cpp2rust_key_of_map_std_shared_ptr_int___int___std_owner_less_std_shared_ptr_int____std_allocator_std_pair_const_std_shared_ptr_int___int____true_  ; let key =  key.as_ptr() as *const std_shared_ptr_int_  ; let mut parent : *mut std___cpp2rust_tree_link = ( * this ) . header_ ;
;
;
let mut link : *mut std___cpp2rust_tree_link = ( * ( * this ) . header_ ) . parent ;
;
;
let mut left : bool = true ;
;
;
'loop_: while ! ( ( link ).is_null() ) { parent = link ;
left = std_owner_less_std_shared_ptr_int__ :: operator_call_1 ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind ( key ) , LvalueRef ::bind (  (std___cpp2rust_tree_std_shared_ptr_int___std_pair_const_std_shared_ptr_int___int___std___cpp2rust_key_of_map_std_shared_ptr_int___int___std_owner_less_std_shared_ptr_int____std_allocator_std_pair_const_std_shared_ptr_int___int____true_::__key ( ( link ) .cast_const() , ) ).as_ptr() as *const std_shared_ptr_int_   ) , ) ;
link = if left { ( * link ) . left } else { ( * link ) . right } ;
} let mut previous : *mut std___cpp2rust_tree_link = parent ;
;
;
if left { if   ( parent ) == ( ( * ( * this ) . header_ ) . left )   { return parent ;
} previous = __cpp2rust_tree_previous_21 ( parent , ) ;
} return if std_owner_less_std_shared_ptr_int__ :: operator_call_1 ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind (  (std___cpp2rust_tree_std_shared_ptr_int___std_pair_const_std_shared_ptr_int___int___std___cpp2rust_key_of_map_std_shared_ptr_int___int___std_owner_less_std_shared_ptr_int____std_allocator_std_pair_const_std_shared_ptr_int___int____true_::__key ( ( previous ) .cast_const() , ) ).as_ptr() as *const std_shared_ptr_int_   ) , LvalueRef ::bind ( key ) , ) { parent } else { std::ptr::null_mut() } ;
} unsafe fn __attach ( this: LvalueRef<Self> , mut parent : *mut std___cpp2rust_tree_link , mut node : *mut std___cpp2rust_tree_node_std_pair_const_std_shared_ptr_int___int__ , ) -> std___cpp2rust_tree_iterator_std_pair_const_std_shared_ptr_int___int___false_ { let this =  this.as_ptr() as *mut std___cpp2rust_tree_std_shared_ptr_int___std_pair_const_std_shared_ptr_int___int___std___cpp2rust_key_of_map_std_shared_ptr_int___int___std_owner_less_std_shared_ptr_int____std_allocator_std_pair_const_std_shared_ptr_int___int____true_  ; let mut left : bool = (   ( parent ) == ( ( * this ) . header_ )   ) || ( std_owner_less_std_shared_ptr_int__ :: operator_call_1 ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind (  (std___cpp2rust_key_of_map_std_shared_ptr_int___int_::key ( LvalueRef ::bind ( & ( * node ) . value ) , ) ).as_ptr() as *const std_shared_ptr_int_   ) , LvalueRef ::bind (  (std___cpp2rust_tree_std_shared_ptr_int___std_pair_const_std_shared_ptr_int___int___std___cpp2rust_key_of_map_std_shared_ptr_int___int___std_owner_less_std_shared_ptr_int____std_allocator_std_pair_const_std_shared_ptr_int___int____true_::__key ( ( parent ) .cast_const() , ) ).as_ptr() as *const std_shared_ptr_int_   ) , ) ) ;
;
;
__cpp2rust_tree_insert_25 ( ( * this ) . header_ , parent , left ,  base_ptr!(node , __base) as *mut std___cpp2rust_tree_link   , ) ;
( * this ) . size_ .prefix_inc() ;
return { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_std_shared_ptr_int___int___false_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_std_shared_ptr_int___int___false_::constructor_2(&raw mut __v,  base_ptr!(node , __base) as *mut std___cpp2rust_tree_link   ) ;
__v } ;
} unsafe fn __insert_node ( this: LvalueRef<Self> , __return: *mut (std___cpp2rust_tree_iterator_std_pair_const_std_shared_ptr_int___int___false_, bool) , mut node : *mut std___cpp2rust_tree_node_std_pair_const_std_shared_ptr_int___int__ , ) { let this =  this.as_ptr() as *mut std___cpp2rust_tree_std_shared_ptr_int___std_pair_const_std_shared_ptr_int___int___std___cpp2rust_key_of_map_std_shared_ptr_int___int___std_owner_less_std_shared_ptr_int____std_allocator_std_pair_const_std_shared_ptr_int___int____true_  ; { let mut parent : *mut std___cpp2rust_tree_link = std___cpp2rust_tree_std_shared_ptr_int___std_pair_const_std_shared_ptr_int___int___std___cpp2rust_key_of_map_std_shared_ptr_int___int___std_owner_less_std_shared_ptr_int____std_allocator_std_pair_const_std_shared_ptr_int___int____true_::__unique_parent ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind (  (std___cpp2rust_key_of_map_std_shared_ptr_int___int_::key ( LvalueRef ::bind ( & ( * node ) . value ) , ) ).as_ptr() as *const std_shared_ptr_int_   ) , ) ;
;
;
if ( parent ).is_null() { let mut position : std___cpp2rust_tree_iterator_std_pair_const_std_shared_ptr_int___int___false_ = std___cpp2rust_tree_std_shared_ptr_int___std_pair_const_std_shared_ptr_int___int___std___cpp2rust_key_of_map_std_shared_ptr_int___int___std_owner_less_std_shared_ptr_int____std_allocator_std_pair_const_std_shared_ptr_int___int____true_::lower_bound_60 ( LvalueRef::bind(this ) , LvalueRef ::bind (  (std___cpp2rust_key_of_map_std_shared_ptr_int___int_::key ( LvalueRef ::bind ( & ( * node ) . value ) , ) ).as_ptr() as *const std_shared_ptr_int_   ) , ) ;
;
;
std___cpp2rust_tree_std_shared_ptr_int___std_pair_const_std_shared_ptr_int___int___std___cpp2rust_key_of_map_std_shared_ptr_int___int___std_owner_less_std_shared_ptr_int____std_allocator_std_pair_const_std_shared_ptr_int___int____true_::__delete ( LvalueRef::bind(( this ) .cast_const() ) , node , ) ;
__return .write ( ( position  ,  false  ) ) ;
return ;
;
} __return .write ( ( std___cpp2rust_tree_std_shared_ptr_int___std_pair_const_std_shared_ptr_int___int___std___cpp2rust_key_of_map_std_shared_ptr_int___int___std_owner_less_std_shared_ptr_int____std_allocator_std_pair_const_std_shared_ptr_int___int____true_::__attach ( LvalueRef::bind(this ) , parent , node , )  ,  true  ) ) ;
return ;
;
} panic!("ub: non-void function does not return a value") } unsafe fn __insert_hint ( this: LvalueRef<Self> , mut hint : std___cpp2rust_tree_iterator_std_pair_const_std_shared_ptr_int___int___true_ , mut node : *mut std___cpp2rust_tree_node_std_pair_const_std_shared_ptr_int___int__ , ) -> std___cpp2rust_tree_iterator_std_pair_const_std_shared_ptr_int___int___false_ { let this =  this.as_ptr() as *mut std___cpp2rust_tree_std_shared_ptr_int___std_pair_const_std_shared_ptr_int___int___std___cpp2rust_key_of_map_std_shared_ptr_int___int___std_owner_less_std_shared_ptr_int____std_allocator_std_pair_const_std_shared_ptr_int___int____true_  ; { return { temporary!(__tmp_2: (std___cpp2rust_tree_iterator_std_pair_const_std_shared_ptr_int___int___false_, bool) = ZeroInitialization::zero_init());( *temporary!(__tmp_2, std___cpp2rust_tree_std_shared_ptr_int___std_pair_const_std_shared_ptr_int___int___std___cpp2rust_key_of_map_std_shared_ptr_int___int___std_owner_less_std_shared_ptr_int____std_allocator_std_pair_const_std_shared_ptr_int___int____true_::__insert_node ( LvalueRef::bind(this ) , &raw mut __tmp_2 , node , ) )   ).0 } ;
} panic!("ub: non-void function does not return a value") } unsafe fn __reset ( this: LvalueRef<Self> , ) { let this =  this.as_ptr() as *mut std___cpp2rust_tree_std_shared_ptr_int___std_pair_const_std_shared_ptr_int___int___std___cpp2rust_key_of_map_std_shared_ptr_int___int___std_owner_less_std_shared_ptr_int____std_allocator_std_pair_const_std_shared_ptr_int___int____true_  ; ( * ( * this ) . header_ ) . parent = std::ptr::null_mut() ;
( * ( * this ) . header_ ) . left = ( * this ) . header_ ;
( * ( * this ) . header_ ) . right = ( * this ) . header_ ;
( * this ) . size_ = 0_usize ;
} unsafe fn __destroy ( this: LvalueRef<Self> , mut link : *mut std___cpp2rust_tree_link , ) { let this =  this.as_ptr() as *mut std___cpp2rust_tree_std_shared_ptr_int___std_pair_const_std_shared_ptr_int___int___std___cpp2rust_key_of_map_std_shared_ptr_int___int___std_owner_less_std_shared_ptr_int____std_allocator_std_pair_const_std_shared_ptr_int___int____true_  ; 'loop_: while ! ( ( link ).is_null() ) { std___cpp2rust_tree_std_shared_ptr_int___std_pair_const_std_shared_ptr_int___int___std___cpp2rust_key_of_map_std_shared_ptr_int___int___std_owner_less_std_shared_ptr_int____std_allocator_std_pair_const_std_shared_ptr_int___int____true_::__destroy ( LvalueRef::bind(this ) , ( * link ) . right , ) ;
let mut left : *mut std___cpp2rust_tree_link = ( * link ) . left ;
;
;
std___cpp2rust_tree_std_shared_ptr_int___std_pair_const_std_shared_ptr_int___int___std___cpp2rust_key_of_map_std_shared_ptr_int___int___std_owner_less_std_shared_ptr_int____std_allocator_std_pair_const_std_shared_ptr_int___int____true_::__delete ( LvalueRef::bind(( this ) .cast_const() ) ,  derived_ptr!(link , std___cpp2rust_tree_node_std_pair_const_std_shared_ptr_int___int__, __base) as *mut std___cpp2rust_tree_node_std_pair_const_std_shared_ptr_int___int__   , ) ;
link = left ;
} } unsafe fn __copy ( this: LvalueRef<Self> , mut from : *const std___cpp2rust_tree_link , mut parent : *mut std___cpp2rust_tree_link , ) -> *mut std___cpp2rust_tree_link { let this =  this.as_ptr() as *mut std___cpp2rust_tree_std_shared_ptr_int___std_pair_const_std_shared_ptr_int___int___std___cpp2rust_key_of_map_std_shared_ptr_int___int___std_owner_less_std_shared_ptr_int____std_allocator_std_pair_const_std_shared_ptr_int___int____true_  ; let mut top : *mut std___cpp2rust_tree_link = std::ptr::null_mut() ;
;
;
'loop_: while ! ( ( from ).is_null() ) { let mut link : *mut std___cpp2rust_tree_link =  base_ptr!(std___cpp2rust_tree_std_shared_ptr_int___std_pair_const_std_shared_ptr_int___int___std___cpp2rust_key_of_map_std_shared_ptr_int___int___std_owner_less_std_shared_ptr_int____std_allocator_std_pair_const_std_shared_ptr_int___int____true_::__new_77_const_struct_std_pair_const_class_std_shared_ptr_int___int__ref ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind ( & ( * (derived_ptr!(from , std___cpp2rust_tree_node_std_pair_const_std_shared_ptr_int___int__, __base) as *const std___cpp2rust_tree_node_std_pair_const_std_shared_ptr_int___int__ ) ) . value ) , ) , __base) as *mut std___cpp2rust_tree_link   ;
;
;
( * link ) . red = ( * from ) . red ;
( * link ) . parent = parent ;
if ( top ).is_null() { top = link ;
} else { ( * parent ) . left = link ;
} ( * link ) . right = std___cpp2rust_tree_std_shared_ptr_int___std_pair_const_std_shared_ptr_int___int___std___cpp2rust_key_of_map_std_shared_ptr_int___int___std_owner_less_std_shared_ptr_int____std_allocator_std_pair_const_std_shared_ptr_int___int____true_::__copy ( LvalueRef::bind(this ) , ( ( * from ) . right ) .cast_const() , link , ) ;
parent = link ;
from = ( ( * from ) . left ) .cast_const() ;
} return top ;
} unsafe fn __copy_from ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_tree_std_shared_ptr_int___std_pair_const_std_shared_ptr_int___int___std___cpp2rust_key_of_map_std_shared_ptr_int___int___std_owner_less_std_shared_ptr_int____std_allocator_std_pair_const_std_shared_ptr_int___int____true_ >>, ) { let this =  this.as_ptr() as *mut std___cpp2rust_tree_std_shared_ptr_int___std_pair_const_std_shared_ptr_int___int___std___cpp2rust_key_of_map_std_shared_ptr_int___int___std_owner_less_std_shared_ptr_int____std_allocator_std_pair_const_std_shared_ptr_int___int____true_  ; let other =  other.as_ptr() as *const std___cpp2rust_tree_std_shared_ptr_int___std_pair_const_std_shared_ptr_int___int___std___cpp2rust_key_of_map_std_shared_ptr_int___int___std_owner_less_std_shared_ptr_int____std_allocator_std_pair_const_std_shared_ptr_int___int____true_  ; if   ( ( * other ) . size_ ) == ( 0_usize )   { ;
return ;
;
} ( * ( * this ) . header_ ) . parent =   { let _from: *const std___cpp2rust_tree_link  = ( ( * ( * other ) . header_ ) . parent ) .cast_const() ; let _parent: *mut std___cpp2rust_tree_link  = ( * this ) . header_ ; std___cpp2rust_tree_std_shared_ptr_int___std_pair_const_std_shared_ptr_int___int___std___cpp2rust_key_of_map_std_shared_ptr_int___int___std_owner_less_std_shared_ptr_int____std_allocator_std_pair_const_std_shared_ptr_int___int____true_::__copy ( LvalueRef::bind(this ) , _from , _parent , ) }   ;
( * ( * this ) . header_ ) . left = ( * ( * this ) . header_ ) . parent ;
'loop_: while ! ( ( ( * ( * ( * this ) . header_ ) . left ) . left ).is_null() ) { ( * ( * this ) . header_ ) . left = ( * ( * ( * this ) . header_ ) . left ) . left ;
} ( * ( * this ) . header_ ) . right = ( * ( * this ) . header_ ) . parent ;
'loop_: while ! ( ( ( * ( * ( * this ) . header_ ) . right ) . right ).is_null() ) { ( * ( * this ) . header_ ) . right = ( * ( * ( * this ) . header_ ) . right ) . right ;
} ( * this ) . size_ = ( * other ) . size_ ;
} unsafe fn __new_77_struct_std___cpp2rust_mapped_const_class_std_shared_ptr_int__ref ( this: LvalueRef<Const<Self>> , args_0: RvalueRef<std___cpp2rust_mapped >, args_1: LvalueRef<Const<std_shared_ptr_int_ >>, ) -> *mut std___cpp2rust_tree_node_std_pair_const_std_shared_ptr_int___int__ { let this =  this.as_ptr() as *const std___cpp2rust_tree_std_shared_ptr_int___std_pair_const_std_shared_ptr_int___int___std___cpp2rust_key_of_map_std_shared_ptr_int___int___std_owner_less_std_shared_ptr_int____std_allocator_std_pair_const_std_shared_ptr_int___int____true_  ; let args_0 =  args_0.as_ptr() as *mut std___cpp2rust_mapped  ; let args_1 =  args_1.as_ptr() as *const std_shared_ptr_int_  ; return __cpp2rust_new_node_1 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , RvalueRef ::bind ( args_0 ) , LvalueRef ::bind ( args_1 ) , ) ;
} unsafe fn __new_77_const_struct_std_pair_const_class_std_shared_ptr_int___int__ref ( this: LvalueRef<Const<Self>> , args: LvalueRef<Const<(std_shared_ptr_int_, i32) >>, ) -> *mut std___cpp2rust_tree_node_std_pair_const_std_shared_ptr_int___int__ { let this =  this.as_ptr() as *const std___cpp2rust_tree_std_shared_ptr_int___std_pair_const_std_shared_ptr_int___int___std___cpp2rust_key_of_map_std_shared_ptr_int___int___std_owner_less_std_shared_ptr_int____std_allocator_std_pair_const_std_shared_ptr_int___int____true_  ; let args =  args.as_ptr() as *const (std_shared_ptr_int_, i32)  ; return __cpp2rust_new_node_3 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , LvalueRef ::bind ( args ) , ) ;
} unsafe fn __new_77_struct_std_pair_const_class_std_shared_ptr_int___int_ ( this: LvalueRef<Const<Self>> , args: RvalueRef<(std_shared_ptr_int_, i32) >, ) -> *mut std___cpp2rust_tree_node_std_pair_const_std_shared_ptr_int___int__ { let this =  this.as_ptr() as *const std___cpp2rust_tree_std_shared_ptr_int___std_pair_const_std_shared_ptr_int___int___std___cpp2rust_key_of_map_std_shared_ptr_int___int___std_owner_less_std_shared_ptr_int____std_allocator_std_pair_const_std_shared_ptr_int___int____true_  ; let args =  args.as_ptr() as *mut (std_shared_ptr_int_, i32)  ; return __cpp2rust_new_node_4 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , RvalueRef ::bind ( args ) , ) ;
} unsafe fn __lower_bound_81_class_std_shared_ptr_int_ ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<std_shared_ptr_int_ >>, ) -> *mut std___cpp2rust_tree_link { let this =  this.as_ptr() as *const std___cpp2rust_tree_std_shared_ptr_int___std_pair_const_std_shared_ptr_int___int___std___cpp2rust_key_of_map_std_shared_ptr_int___int___std_owner_less_std_shared_ptr_int____std_allocator_std_pair_const_std_shared_ptr_int___int____true_  ; let key =  key.as_ptr() as *const std_shared_ptr_int_  ; let mut bound : *mut std___cpp2rust_tree_link = ( * this ) . header_ ;
;
;
let mut link : *mut std___cpp2rust_tree_link = ( * ( * this ) . header_ ) . parent ;
;
;
'loop_: while ! ( ( link ).is_null() ) { if ! ( std_owner_less_std_shared_ptr_int__ :: operator_call_1 ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind (  (std___cpp2rust_tree_std_shared_ptr_int___std_pair_const_std_shared_ptr_int___int___std___cpp2rust_key_of_map_std_shared_ptr_int___int___std_owner_less_std_shared_ptr_int____std_allocator_std_pair_const_std_shared_ptr_int___int____true_::__key ( ( link ) .cast_const() , ) ).as_ptr() as *const std_shared_ptr_int_   ) , LvalueRef ::bind ( key ) , ) ) { bound = link ;
link = ( * link ) . left ;
} else { link = ( * link ) . right ;
} } return bound ;
} }
impl Destructible for std___cpp2rust_tree_std_shared_ptr_int___std_pair_const_std_shared_ptr_int___int___std___cpp2rust_key_of_map_std_shared_ptr_int___int___std_owner_less_std_shared_ptr_int____std_allocator_std_pair_const_std_shared_ptr_int___int____true_ { unsafe fn destroy ( this: LvalueRef<Self> , ) { let _noexcept = ::libcc2rs::NoExcept::new(); let this =  this.as_ptr() as *mut std___cpp2rust_tree_std_shared_ptr_int___std_pair_const_std_shared_ptr_int___int___std___cpp2rust_key_of_map_std_shared_ptr_int___int___std_owner_less_std_shared_ptr_int____std_allocator_std_pair_const_std_shared_ptr_int___int____true_  ;   { let _link: *mut std___cpp2rust_tree_link  = ( * ( * this ) . header_ ) . parent ; std___cpp2rust_tree_std_shared_ptr_int___std_pair_const_std_shared_ptr_int___int___std___cpp2rust_key_of_map_std_shared_ptr_int___int___std_owner_less_std_shared_ptr_int____std_allocator_std_pair_const_std_shared_ptr_int___int____true_::__destroy ( LvalueRef::bind(this ) , _link , ) }   ;
{ let __p = ( * this ) . header_ ;
if !__p.is_null() { ::std::mem::drop(Box::from_raw(__p)) } } ;
Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).allocator_));
} }
impl CopyAssignable for std___cpp2rust_tree_std_shared_ptr_int___std_pair_const_std_shared_ptr_int___int___std___cpp2rust_key_of_map_std_shared_ptr_int___int___std_owner_less_std_shared_ptr_int____std_allocator_std_pair_const_std_shared_ptr_int___int____true_ { unsafe fn copy_assign ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_tree_std_shared_ptr_int___std_pair_const_std_shared_ptr_int___int___std___cpp2rust_key_of_map_std_shared_ptr_int___int___std_owner_less_std_shared_ptr_int____std_allocator_std_pair_const_std_shared_ptr_int___int____true_ >>, ) -> LvalueRef<std___cpp2rust_tree_std_shared_ptr_int___std_pair_const_std_shared_ptr_int___int___std___cpp2rust_key_of_map_std_shared_ptr_int___int___std_owner_less_std_shared_ptr_int____std_allocator_std_pair_const_std_shared_ptr_int___int____true_ > { let this =  this.as_ptr() as *mut std___cpp2rust_tree_std_shared_ptr_int___std_pair_const_std_shared_ptr_int___int___std___cpp2rust_key_of_map_std_shared_ptr_int___int___std_owner_less_std_shared_ptr_int____std_allocator_std_pair_const_std_shared_ptr_int___int____true_  ; let other =  other.as_ptr() as *const std___cpp2rust_tree_std_shared_ptr_int___std_pair_const_std_shared_ptr_int___int___std___cpp2rust_key_of_map_std_shared_ptr_int___int___std_owner_less_std_shared_ptr_int____std_allocator_std_pair_const_std_shared_ptr_int___int____true_  ; if   ( ( this ) .cast_const() ) != (   other   )   { std___cpp2rust_tree_std_shared_ptr_int___std_pair_const_std_shared_ptr_int___int___std___cpp2rust_key_of_map_std_shared_ptr_int___int___std_owner_less_std_shared_ptr_int____std_allocator_std_pair_const_std_shared_ptr_int___int____true_::clear ( LvalueRef::bind(this ) , ) ;
_ = ( &raw const ( * this ) . compare_ , ( * other ) . compare_ ) ;
  { let _allocator: *mut CxxAllocator<(std_shared_ptr_int_, i32)>  = & mut ( * this ) . allocator_ ; let _other: *const CxxAllocator<(std_shared_ptr_int_, i32)>  = & ( * other ) . allocator_ ; __cpp2rust_copy_allocator_17 ( LvalueRef ::bind ( _allocator ) , LvalueRef ::bind ( _other ) , ) }   ;
std___cpp2rust_tree_std_shared_ptr_int___std_pair_const_std_shared_ptr_int___int___std___cpp2rust_key_of_map_std_shared_ptr_int___int___std_owner_less_std_shared_ptr_int____std_allocator_std_pair_const_std_shared_ptr_int___int____true_::__copy_from ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
} return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
impl MoveAssignable for std___cpp2rust_tree_std_shared_ptr_int___std_pair_const_std_shared_ptr_int___int___std___cpp2rust_key_of_map_std_shared_ptr_int___int___std_owner_less_std_shared_ptr_int____std_allocator_std_pair_const_std_shared_ptr_int___int____true_ { unsafe fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_tree_std_shared_ptr_int___std_pair_const_std_shared_ptr_int___int___std___cpp2rust_key_of_map_std_shared_ptr_int___int___std_owner_less_std_shared_ptr_int____std_allocator_std_pair_const_std_shared_ptr_int___int____true_ >, ) -> LvalueRef<std___cpp2rust_tree_std_shared_ptr_int___std_pair_const_std_shared_ptr_int___int___std___cpp2rust_key_of_map_std_shared_ptr_int___int___std_owner_less_std_shared_ptr_int____std_allocator_std_pair_const_std_shared_ptr_int___int____true_ > { let this =  this.as_ptr() as *mut std___cpp2rust_tree_std_shared_ptr_int___std_pair_const_std_shared_ptr_int___int___std___cpp2rust_key_of_map_std_shared_ptr_int___int___std_owner_less_std_shared_ptr_int____std_allocator_std_pair_const_std_shared_ptr_int___int____true_  ; let other =  other.as_ptr() as *mut std___cpp2rust_tree_std_shared_ptr_int___std_pair_const_std_shared_ptr_int___int___std___cpp2rust_key_of_map_std_shared_ptr_int___int___std_owner_less_std_shared_ptr_int____std_allocator_std_pair_const_std_shared_ptr_int___int____true_  ; if   ( this ) != (   other   )   { std___cpp2rust_tree_std_shared_ptr_int___std_pair_const_std_shared_ptr_int___int___std___cpp2rust_key_of_map_std_shared_ptr_int___int___std_owner_less_std_shared_ptr_int____std_allocator_std_pair_const_std_shared_ptr_int___int____true_::clear ( LvalueRef::bind(this ) , ) ;
if   { let _a: *const CxxAllocator<(std_shared_ptr_int_, i32)>  = & ( * this ) . allocator_ ; let _b: *const CxxAllocator<(std_shared_ptr_int_, i32)>  = & ( * other ) . allocator_ ; __cpp2rust_takes_memory_13 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( _b ) , ) }   {   { let _allocator: *mut CxxAllocator<(std_shared_ptr_int_, i32)>  = & mut ( * this ) . allocator_ ; let _other: *mut CxxAllocator<(std_shared_ptr_int_, i32)>  = & mut ( * other ) . allocator_ ; __cpp2rust_move_allocator_15 ( LvalueRef ::bind ( _allocator ) , LvalueRef ::bind ( _other ) , ) }   ;
swap((& mut ( * this ) . header_ ).bind_lvalue(), (& mut ( * other ) . header_ ).bind_lvalue()) ;
swap(((& mut ( * this ) . size_  as *mut usize).cast::<u64>()).bind_lvalue(), ((& mut ( * other ) . size_  as *mut usize).cast::<u64>()).bind_lvalue()) ;
} else { std___cpp2rust_tree_std_shared_ptr_int___std_pair_const_std_shared_ptr_int___int___std___cpp2rust_key_of_map_std_shared_ptr_int___int___std_owner_less_std_shared_ptr_int____std_allocator_std_pair_const_std_shared_ptr_int___int____true_::__take ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
} _ = ( &raw const ( * this ) . compare_ , ( * other ) . compare_ ) ;
} return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_map_std_shared_ptr_int___int__std_owner_less_std_shared_ptr_int____value_compare {
    compare_: std_owner_less_std_shared_ptr_int__,
}
impl std_map_std_shared_ptr_int___int__std_owner_less_std_shared_ptr_int____value_compare {}
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct std_map_std_shared_ptr_int___int__std_owner_less_std_shared_ptr_int____std_allocator_std_pair_const_std_shared_ptr_int___int___ { pub __base : std___cpp2rust_tree_std_shared_ptr_int___std_pair_const_std_shared_ptr_int___int___std___cpp2rust_key_of_map_std_shared_ptr_int___int___std_owner_less_std_shared_ptr_int____std_allocator_std_pair_const_std_shared_ptr_int___int____true_ , }
impl std_map_std_shared_ptr_int___int__std_owner_less_std_shared_ptr_int____std_allocator_std_pair_const_std_shared_ptr_int___int___ { pub unsafe fn constructor_1(this: *mut Self, ) { std___cpp2rust_tree_std_shared_ptr_int___std_pair_const_std_shared_ptr_int___int___std___cpp2rust_key_of_map_std_shared_ptr_int___int___std_owner_less_std_shared_ptr_int____std_allocator_std_pair_const_std_shared_ptr_int___int____true_::constructor_1(&raw mut (*this).__base) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
 } }); } pub unsafe fn operator_index_4 ( this: LvalueRef<Self> , key: LvalueRef<Const<std_shared_ptr_int_ >>, ) -> LvalueRef<i32 > { let this =  this.as_ptr() as *mut std_map_std_shared_ptr_int___int__std_owner_less_std_shared_ptr_int____std_allocator_std_pair_const_std_shared_ptr_int___int___  ; let key =  key.as_ptr() as *const std_shared_ptr_int_  ; return LvalueRef ::bind ( { temporary!(__tmp_3: (std___cpp2rust_tree_iterator_std_pair_const_std_shared_ptr_int___int___false_, bool) = ZeroInitialization::zero_init());& mut (  * std___cpp2rust_tree_iterator_std_pair_const_std_shared_ptr_int___int___false_ :: operator_arrow ( LvalueRef::bind(& ( *temporary!(__tmp_3, std_map_std_shared_ptr_int___int__std_owner_less_std_shared_ptr_int____std_allocator_std_pair_const_std_shared_ptr_int___int___::try_emplace_10 ( LvalueRef::bind(this ) , &raw mut __tmp_3 , LvalueRef ::bind ( key ) , ) )   ).0 ) , )   ).1 } ) ;
} pub unsafe fn constructor_3(this: *mut Self, _a0: LvalueRef<Const<std_map_std_shared_ptr_int___int__std_owner_less_std_shared_ptr_int____std_allocator_std_pair_const_std_shared_ptr_int___int___ >>, ) { let _a0 =  _a0.as_ptr() as *const std_map_std_shared_ptr_int___int__std_owner_less_std_shared_ptr_int____std_allocator_std_pair_const_std_shared_ptr_int___int___  ; std___cpp2rust_tree_std_shared_ptr_int___std_pair_const_std_shared_ptr_int___int___std___cpp2rust_key_of_map_std_shared_ptr_int___int___std_owner_less_std_shared_ptr_int____std_allocator_std_pair_const_std_shared_ptr_int___int____true_::constructor_10(&raw mut (*this).__base, LvalueRef::bind(& ( * _a0 ) . __base )) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
 } }); } pub unsafe fn constructor_4(this: *mut Self, _a0: RvalueRef<std_map_std_shared_ptr_int___int__std_owner_less_std_shared_ptr_int____std_allocator_std_pair_const_std_shared_ptr_int___int___ >, ) { let _a0 =  _a0.as_ptr() as *mut std_map_std_shared_ptr_int___int__std_owner_less_std_shared_ptr_int____std_allocator_std_pair_const_std_shared_ptr_int___int___  ; std___cpp2rust_tree_std_shared_ptr_int___std_pair_const_std_shared_ptr_int___int___std___cpp2rust_key_of_map_std_shared_ptr_int___int___std_owner_less_std_shared_ptr_int____std_allocator_std_pair_const_std_shared_ptr_int___int____true_::constructor_12(&raw mut (*this).__base, RvalueRef::bind(& mut ( * _a0 ) . __base )) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
 } }); } pub unsafe fn try_emplace_10 ( this: LvalueRef<Self> , __return: *mut (std___cpp2rust_tree_iterator_std_pair_const_std_shared_ptr_int___int___false_, bool) , key: LvalueRef<Const<std_shared_ptr_int_ >>, ) { let this =  this.as_ptr() as *mut std_map_std_shared_ptr_int___int__std_owner_less_std_shared_ptr_int____std_allocator_std_pair_const_std_shared_ptr_int___int___  ; let key =  key.as_ptr() as *const std_shared_ptr_int_  ; std_map_std_shared_ptr_int___int__std_owner_less_std_shared_ptr_int____std_allocator_std_pair_const_std_shared_ptr_int___int___::__try_emplace_18_const_class_std_shared_ptr_int__ref ( LvalueRef::bind(this ) , __return , LvalueRef ::bind ( key ) , ) ;
return ;
;
} unsafe fn __try_emplace_18_const_class_std_shared_ptr_int__ref ( this: LvalueRef<Self> , __return: *mut (std___cpp2rust_tree_iterator_std_pair_const_std_shared_ptr_int___int___false_, bool) , key: LvalueRef<Const<std_shared_ptr_int_ >>, ) { let this =  this.as_ptr() as *mut std_map_std_shared_ptr_int___int__std_owner_less_std_shared_ptr_int____std_allocator_std_pair_const_std_shared_ptr_int___int___  ; let key =  key.as_ptr() as *const std_shared_ptr_int_  ; let mut parent : *mut std___cpp2rust_tree_link = std___cpp2rust_tree_std_shared_ptr_int___std_pair_const_std_shared_ptr_int___int___std___cpp2rust_key_of_map_std_shared_ptr_int___int___std_owner_less_std_shared_ptr_int____std_allocator_std_pair_const_std_shared_ptr_int___int____true_::__unique_parent ( LvalueRef::bind(&raw const ( * this ) . __base ) , LvalueRef ::bind ( key ) , ) ;
;
;
if ( parent ).is_null() { __return .write ( ( std___cpp2rust_tree_std_shared_ptr_int___std_pair_const_std_shared_ptr_int___int___std___cpp2rust_key_of_map_std_shared_ptr_int___int___std_owner_less_std_shared_ptr_int____std_allocator_std_pair_const_std_shared_ptr_int___int____true_::lower_bound_60 ( LvalueRef::bind(&raw mut ( * this ) . __base ) , LvalueRef ::bind ( key ) , )  ,  false  ) ) ;
return ;
;
} __return .write ( { temporary!(__tmp_4: std___cpp2rust_mapped = ZeroInitialization::zero_init());(   { let __object = &raw mut ( * this ) . __base ; let _node: *mut std___cpp2rust_tree_node_std_pair_const_std_shared_ptr_int___int__  =   { temporary!(__tmp_4 = <std___cpp2rust_mapped >::default() ); std___cpp2rust_tree_std_shared_ptr_int___std_pair_const_std_shared_ptr_int___int___std___cpp2rust_key_of_map_std_shared_ptr_int___int___std_owner_less_std_shared_ptr_int____std_allocator_std_pair_const_std_shared_ptr_int___int____true_::__new_77_struct_std___cpp2rust_mapped_const_class_std_shared_ptr_int__ref ( LvalueRef::bind(&raw const ( * this ) . __base ) , RvalueRef ::bind ( & mut __tmp_4 ) , LvalueRef ::bind ( key ) , ) }   ; std___cpp2rust_tree_std_shared_ptr_int___std_pair_const_std_shared_ptr_int___int___std___cpp2rust_key_of_map_std_shared_ptr_int___int___std_owner_less_std_shared_ptr_int____std_allocator_std_pair_const_std_shared_ptr_int___int____true_::__attach ( LvalueRef::bind(__object) , parent , _node , ) }    ,  true  ) } ) ;
return ;
;
} }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_hash_std_shared_ptr_int__ {
    __empty: EmptyObject,
}
impl std_hash_std_shared_ptr_int__ {
    pub unsafe fn operator_call(
        this: LvalueRef<Const<Self>>,
        p: LvalueRef<Const<std_shared_ptr_int_>>,
    ) -> usize {
        let this = this.as_ptr() as *const std_hash_std_shared_ptr_int__;
        let p = p.as_ptr() as *const std_shared_ptr_int_;
        return {
            temporary!(__tmp_5: std_hash_int_ptr_ = ZeroInitialization::zero_init());
            std_hash_int_ptr_::operator_call(
                LvalueRef::bind(&(*(temporary!(__tmp_5 = <std_hash_int_ptr_>::default())))),
                std_shared_ptr_int_::get(LvalueRef::bind(&raw const (*p))),
            )
        };
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_hash_int_ptr_ {
    __empty: EmptyObject,
}
impl std_hash_int_ptr_ {
    pub unsafe fn operator_call(this: LvalueRef<Const<Self>>, mut p: *mut i32) -> usize {
        let this = this.as_ptr() as *const std_hash_int_ptr_;
        return p as usize;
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
#[derive(CppRecord, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct std_logic_error {
    pub __base: std_exception,
    __what: Vec<libc::c_char>,
}
impl std_logic_error {
    const __VTABLE_0: std_exception_VTable = std_exception_VTable {
        __type: TypeInfo::of::<std_logic_error>(c"St11logic_error"),
        __cast: |__this, __type| unsafe {
            let __p = derived_ptr!(__this, std_logic_error, __base) as *mut std_logic_error;
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<std_logic_error>() {
                return __p.cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |__this| unsafe {
            let __p = derived_ptr!(__this, std_logic_error, __base) as *mut std_logic_error;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
            ::std::mem::drop(Box::from_raw(__p));
        },
        __destroy: |__this| unsafe {
            let __p = derived_ptr!(__this, std_logic_error, __base) as *mut std_logic_error;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        what: |__this| unsafe {
            std_logic_error::what(LvalueRef::bind(derived_ptr!(
                __this.as_ptr() as *const std_exception,
                std_logic_error,
                __base
            ) as *const std_logic_error))
        },
    };
    pub unsafe fn what_virtual(this: LvalueRef<Const<std_logic_error>>) -> *const libc::c_char {
        std_exception::what_virtual(LvalueRef::bind(base_ptr!(
            this.as_ptr() as *const std_logic_error,
            __base
        ) as *const std_exception))
    }
}
impl std_logic_error {
    unsafe fn delete_virtual(__p: *mut std_logic_error) {
        let __p = base_ptr!(__p, __base) as *mut std_exception;
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl std_logic_error {
    unsafe fn destroy_virtual(this: LvalueRef<std_logic_error>) {
        let __p = this.as_ptr() as *mut std_logic_error;
        let __p = base_ptr!(__p, __base) as *mut std_exception;
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl std_logic_error {
    pub unsafe fn constructor_1(this: *mut Self, what: LvalueRef<Const<Vec<libc::c_char>>>) {
        let what = what.as_ptr() as *const Vec<libc::c_char>;
        std_exception::constructor_1(&raw mut (*this).__base);
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&std_logic_error::__VTABLE_0));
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
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&std_logic_error::__VTABLE_0));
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
    pub unsafe fn constructor_3(this: *mut Self, _a0: LvalueRef<Const<std_logic_error>>) {
        let _a0 = _a0.as_ptr() as *const std_logic_error;
        std_exception::constructor_2(&raw mut (*this).__base, LvalueRef::bind(&(*_a0).__base));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&std_logic_error::__VTABLE_0));
        (&raw mut (*this).__what).write(((*_a0).__what).clone());
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__what));
            }
        });
    }
    pub unsafe fn constructor_4(this: *mut Self, _a0: RvalueRef<std_logic_error>) {
        let _a0 = _a0.as_ptr() as *mut std_logic_error;
        std_exception::constructor_2(&raw mut (*this).__base, LvalueRef::bind(&mut (*_a0).__base));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&std_logic_error::__VTABLE_0));
        (&raw mut (*this).__what).write(std::mem::replace(&mut (*_a0).__what, vec![0]));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__what));
            }
        });
    }
    pub unsafe fn what(this: LvalueRef<Const<Self>>) -> *const libc::c_char {
        let this = this.as_ptr() as *const std_logic_error;
        return ((*this).__what).as_ptr();
    }
}
impl Destructible for std_logic_error {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std_logic_error;
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&std_logic_error::__VTABLE_0));
        Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__what));
        Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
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
pub struct std_length_error {
    pub __base: std_logic_error,
}
impl std_length_error {
    const __VTABLE_0: std_exception_VTable = std_exception_VTable {
        __type: TypeInfo::of::<std_length_error>(c"St12length_error"),
        __cast: |__this, __type| unsafe {
            let __p =
                derived_ptr!(__this, std_length_error, __base.__base) as *mut std_length_error;
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<std_length_error>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<std_logic_error>() {
                return (base_ptr!(__p, __base) as *mut std_logic_error).cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |__this| unsafe {
            let __p =
                derived_ptr!(__this, std_length_error, __base.__base) as *mut std_length_error;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
            ::std::mem::drop(Box::from_raw(__p));
        },
        __destroy: |__this| unsafe {
            let __p =
                derived_ptr!(__this, std_length_error, __base.__base) as *mut std_length_error;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        what: |__this| unsafe {
            std_logic_error::what(LvalueRef::bind(derived_ptr!(
                __this.as_ptr() as *const std_exception,
                std_logic_error,
                __base
            ) as *const std_logic_error))
        },
    };
}
impl std_length_error {
    unsafe fn delete_virtual(__p: *mut std_length_error) {
        let __p = base_ptr!(__p, __base.__base) as *mut std_exception;
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl std_length_error {
    unsafe fn destroy_virtual(this: LvalueRef<std_length_error>) {
        let __p = this.as_ptr() as *mut std_length_error;
        let __p = base_ptr!(__p, __base.__base) as *mut std_exception;
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl std_length_error {
    pub unsafe fn constructor_1(this: *mut Self, what: LvalueRef<Const<Vec<libc::c_char>>>) {
        let what = what.as_ptr() as *const Vec<libc::c_char>;
        std_logic_error::constructor_1(&raw mut (*this).__base, LvalueRef::bind(what));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
        (&raw mut (*this).__base.__base.__vptr).write(VPtr::new(&std_length_error::__VTABLE_0));
    }
    pub unsafe fn constructor_2(this: *mut Self, mut what: *const libc::c_char) {
        std_logic_error::constructor_2(&raw mut (*this).__base, what);
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
        (&raw mut (*this).__base.__base.__vptr).write(VPtr::new(&std_length_error::__VTABLE_0));
    }
    pub unsafe fn constructor_4(this: *mut Self, _a0: LvalueRef<Const<std_length_error>>) {
        let _a0 = _a0.as_ptr() as *const std_length_error;
        std_logic_error::constructor_3(&raw mut (*this).__base, LvalueRef::bind(&(*_a0).__base));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
        (&raw mut (*this).__base.__base.__vptr).write(VPtr::new(&std_length_error::__VTABLE_0));
    }
    pub unsafe fn constructor_5(this: *mut Self, _a0: RvalueRef<std_length_error>) {
        let _a0 = _a0.as_ptr() as *mut std_length_error;
        std_logic_error::constructor_4(
            &raw mut (*this).__base,
            RvalueRef::bind(&mut (*_a0).__base),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
        (&raw mut (*this).__base.__base.__vptr).write(VPtr::new(&std_length_error::__VTABLE_0));
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_default_delete_Tree_ {
    __empty: EmptyObject,
}
impl std_default_delete_Tree_ {
    pub unsafe fn operator_call(this: LvalueRef<Const<Self>>, mut p: *mut Tree_) {
        let this = this.as_ptr() as *const std_default_delete_Tree_;
        const _: () = assert!(true, "!is_void<T>::value");;
        const _: () = assert!(
            (::std::mem::size_of::<Tree_>()) > (0_usize),
            "sizeof(T) > 0"
        );;
        {
            let __p = p;
            if !__p.is_null() {
                Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
                ::std::mem::drop(Box::from_raw(__p))
            }
        };
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_default_delete_Shape_ {
    __empty: EmptyObject,
}
impl std_default_delete_Shape_ {
    pub unsafe fn operator_call(this: LvalueRef<Const<Self>>, mut p: *mut Shape) {
        let this = this.as_ptr() as *const std_default_delete_Shape_;
        const _: () = assert!(true, "!is_void<T>::value");;
        const _: () = assert!(
            (::std::mem::size_of::<Shape>()) > (0_usize),
            "sizeof(T) > 0"
        );;
        {
            let __p = p;
            if !__p.is_null() {
                let __p = __p as *mut Shape;
                let __f = (*__p).__vptr.get().__delete;
                __f(__p);
            }
        };
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_default_delete_Square_ {
    __empty: EmptyObject,
}
impl std_default_delete_Square_ {
    pub unsafe fn operator_call(this: LvalueRef<Const<Self>>, mut p: *mut Square) {
        let this = this.as_ptr() as *const std_default_delete_Square_;
        const _: () = assert!(true, "!is_void<T>::value");;
        const _: () = assert!(
            (::std::mem::size_of::<Square>()) > (0_usize),
            "sizeof(T) > 0"
        );;
        {
            let __p = p;
            if !__p.is_null() {
                let __p = base_ptr!(__p, __base) as *mut Shape;
                let __f = (*__p).__vptr.get().__delete;
                __f(__p);
            }
        };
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
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_default_delete_std_basic_string_char__std_char_traits_char___std_allocator_char__arrarr_
{
    __empty: EmptyObject,
}
impl std_default_delete_std_basic_string_char__std_char_traits_char___std_allocator_char__arrarr_ {
    pub unsafe fn operator_call_3_class_std_basic_string_char_(
        this: LvalueRef<Const<Self>>,
        mut p: *mut Vec<libc::c_char>,
    ) {
        let this =  this.as_ptr() as *const std_default_delete_std_basic_string_char__std_char_traits_char___std_allocator_char__arrarr_  ;
        const _: () = assert!(
            (::std::mem::size_of::<Vec<libc::c_char>>()) > (0_usize),
            "sizeof(T) > 0"
        );;
        {
            let __p = p;
            if !__p.is_null() {
                let __n = libcc2rs::take_array_length(__p);
                for __i in (0..__n).rev() {
                    Destructible::destroy(ReferenceBinding::bind_lvalue(__p.add(__i)));
                }
                ::std::mem::drop(Box::from_raw(::std::slice::from_raw_parts_mut(__p, __n)))
            }
        };
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_default_delete_const_intarrarr_ {
    __empty: EmptyObject,
}
impl std_default_delete_const_intarrarr_ {
    pub unsafe fn operator_call_3_const_int(this: LvalueRef<Const<Self>>, mut p: *const i32) {
        let this = this.as_ptr() as *const std_default_delete_const_intarrarr_;
        const _: () = assert!((::std::mem::size_of::<i32>()) > (0_usize), "sizeof(T) > 0");;
        {
            let __p = p;
            if !__p.is_null() {
                ::std::mem::drop(Box::from_raw(::std::slice::from_raw_parts(
                    __p,
                    libcc2rs::malloc_usable_size(__p as *mut ::libc::c_void)
                        / ::std::mem::size_of::<i32>(),
                ) as *const [i32]
                    as *mut [i32]))
            }
        };
    }
}
impl std___unique_ptr_data_Tree_ptr__std_default_delete_Tree___true_ {
    pub unsafe fn constructor_4_1(
        this: *mut Self,
        mut p: *mut Tree_,
        _a1: LvalueRef<std___unique_ptr_data_Tree_ptr__std_default_delete_Tree___true_>,
        mut _a2: TrueType,
    ) {
        let _a1 =
            _a1.as_ptr() as *mut std___unique_ptr_data_Tree_ptr__std_default_delete_Tree___true_;
        (&raw mut (*this).pointer_).write(p);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___unique_ptr_data_Tree_ptr__std_default_delete_Tree___true_ {
    pub pointer_: *mut Tree_,
}
impl std___unique_ptr_data_Tree_ptr__std_default_delete_Tree___true_ {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn constructor_2(this: *mut Self, mut p: *mut Tree_) {
        (&raw mut (*this).pointer_).write(p);
    }
    pub unsafe fn __destroy(this: LvalueRef<Self>, mut p: *mut Tree_) {
        let this =
            this.as_ptr() as *mut std___unique_ptr_data_Tree_ptr__std_default_delete_Tree___true_;
        let mut deleter: std_default_delete_Tree_ = <std_default_delete_Tree_>::default();
        std_default_delete_Tree_::operator_call(LvalueRef::bind(&raw const deleter), p);
    }
    pub unsafe fn __reset(this: LvalueRef<Self>, mut p: *mut Tree_) {
        let this =
            this.as_ptr() as *mut std___unique_ptr_data_Tree_ptr__std_default_delete_Tree___true_;
        let mut old: *mut Tree_ = (*this).pointer_;
        (*this).pointer_ = p;
        if !((old).is_null()) {
            std___unique_ptr_data_Tree_ptr__std_default_delete_Tree___true_::__destroy(
                LvalueRef::bind(this),
                old,
            );
        }
    }
    pub unsafe fn __assign_8_struct_Tree_ptr_struct_std_default_delete_struct_Tree__1(
        this: LvalueRef<Self>,
        mut p: *mut Tree_,
        _a1: LvalueRef<std___unique_ptr_data_Tree_ptr__std_default_delete_Tree___true_>,
    ) {
        let this =
            this.as_ptr() as *mut std___unique_ptr_data_Tree_ptr__std_default_delete_Tree___true_;
        let _a1 =
            _a1.as_ptr() as *mut std___unique_ptr_data_Tree_ptr__std_default_delete_Tree___true_;
        std___unique_ptr_data_Tree_ptr__std_default_delete_Tree___true_::__reset(
            LvalueRef::bind(this),
            p,
        );
    }
}
impl Default for std___unique_ptr_data_Tree_ptr__std_default_delete_Tree___true_ {
    fn default() -> Self {
        unsafe {
            std___unique_ptr_data_Tree_ptr__std_default_delete_Tree___true_ {
                pointer_: std::ptr::null_mut(),
            }
        }
    }
}
impl std___unique_ptr_data_Shape_ptr__std_default_delete_Shape___true_ {
    pub unsafe fn constructor_4_1(
        this: *mut Self,
        mut p: *mut Shape,
        _a1: LvalueRef<std___unique_ptr_data_Square_ptr__std_default_delete_Square___true_>,
        mut _a2: TrueType,
    ) {
        let _a1 = _a1.as_ptr()
            as *mut std___unique_ptr_data_Square_ptr__std_default_delete_Square___true_;
        (&raw mut (*this).pointer_).write(p);
    }
}
impl std___unique_ptr_data_Shape_ptr__std_default_delete_Shape___true_ {
    pub unsafe fn constructor_4_2(
        this: *mut Self,
        mut p: *mut Shape,
        _a1: LvalueRef<std___unique_ptr_data_Shape_ptr__std_default_delete_Shape___true_>,
        mut _a2: TrueType,
    ) {
        let _a1 =
            _a1.as_ptr() as *mut std___unique_ptr_data_Shape_ptr__std_default_delete_Shape___true_;
        (&raw mut (*this).pointer_).write(p);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___unique_ptr_data_Shape_ptr__std_default_delete_Shape___true_ {
    pub pointer_: *mut Shape,
}
impl std___unique_ptr_data_Shape_ptr__std_default_delete_Shape___true_ {
    pub unsafe fn constructor_2(this: *mut Self, mut p: *mut Shape) {
        (&raw mut (*this).pointer_).write(p);
    }
    pub unsafe fn __destroy(this: LvalueRef<Self>, mut p: *mut Shape) {
        let this =
            this.as_ptr() as *mut std___unique_ptr_data_Shape_ptr__std_default_delete_Shape___true_;
        let mut deleter: std_default_delete_Shape_ = <std_default_delete_Shape_>::default();
        std_default_delete_Shape_::operator_call(LvalueRef::bind(&raw const deleter), p);
    }
    pub unsafe fn __reset(this: LvalueRef<Self>, mut p: *mut Shape) {
        let this =
            this.as_ptr() as *mut std___unique_ptr_data_Shape_ptr__std_default_delete_Shape___true_;
        let mut old: *mut Shape = (*this).pointer_;
        (*this).pointer_ = p;
        if !((old).is_null()) {
            std___unique_ptr_data_Shape_ptr__std_default_delete_Shape___true_::__destroy(
                LvalueRef::bind(this),
                old,
            );
        }
    }
    pub unsafe fn __assign_8_struct_Shape_ptr_struct_std_default_delete_struct_Shape__1(
        this: LvalueRef<Self>,
        mut p: *mut Shape,
        _a1: LvalueRef<std___unique_ptr_data_Shape_ptr__std_default_delete_Shape___true_>,
    ) {
        let this =
            this.as_ptr() as *mut std___unique_ptr_data_Shape_ptr__std_default_delete_Shape___true_;
        let _a1 =
            _a1.as_ptr() as *mut std___unique_ptr_data_Shape_ptr__std_default_delete_Shape___true_;
        std___unique_ptr_data_Shape_ptr__std_default_delete_Shape___true_::__reset(
            LvalueRef::bind(this),
            p,
        );
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___unique_ptr_data_Square_ptr__std_default_delete_Square___true_ {
    pub pointer_: *mut Square,
}
impl std___unique_ptr_data_Square_ptr__std_default_delete_Square___true_ {
    pub unsafe fn constructor_2(this: *mut Self, mut p: *mut Square) {
        (&raw mut (*this).pointer_).write(p);
    }
    pub unsafe fn __destroy(this: LvalueRef<Self>, mut p: *mut Square) {
        let this = this.as_ptr()
            as *mut std___unique_ptr_data_Square_ptr__std_default_delete_Square___true_;
        let mut deleter: std_default_delete_Square_ = <std_default_delete_Square_>::default();
        std_default_delete_Square_::operator_call(LvalueRef::bind(&raw const deleter), p);
    }
}
impl std___unique_ptr_data_int_ptr__Count__false_ {
    pub unsafe fn constructor_3_1(
        this: *mut Self,
        mut p: *mut i32,
        deleter: LvalueRef<Const<Count>>,
    ) {
        let deleter = deleter.as_ptr() as *const Count;
        (&raw mut (*this).pointer_).write(p);
        (&raw mut (*this).deleter_).write(*deleter);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___unique_ptr_data_int_ptr__Count__false_ {
    pub pointer_: *mut i32,
    pub deleter_: Count,
}
impl std___unique_ptr_data_int_ptr__Count__false_ {
    pub unsafe fn __get_5(this: LvalueRef<Self>) -> LvalueRef<Count> {
        let this = this.as_ptr() as *mut std___unique_ptr_data_int_ptr__Count__false_;
        return LvalueRef::bind(&mut (*this).deleter_);
    }
    pub unsafe fn __destroy(this: LvalueRef<Self>, mut p: *mut i32) {
        let this = this.as_ptr() as *mut std___unique_ptr_data_int_ptr__Count__false_;
        Count::operator_call_1_int(LvalueRef::bind(&raw const (*this).deleter_), p);
    }
}
impl std___unique_ptr_data_int_ptr__Count_ref__false_ {
    pub unsafe fn constructor_3_1(this: *mut Self, mut p: *mut i32, deleter: LvalueRef<Count>) {
        let deleter = deleter.as_ptr() as *mut Count;
        (&raw mut (*this).pointer_).write(p);
        (&raw mut (*this).deleter_).write(deleter);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___unique_ptr_data_int_ptr__Count_ref__false_ {
    pub pointer_: *mut i32,
    pub deleter_: *mut Count,
}
impl std___unique_ptr_data_int_ptr__Count_ref__false_ {
    pub unsafe fn __get_5(this: LvalueRef<Self>) -> LvalueRef<Count> {
        let this = this.as_ptr() as *mut std___unique_ptr_data_int_ptr__Count_ref__false_;
        return LvalueRef::bind((*this).deleter_);
    }
    pub unsafe fn __destroy(this: LvalueRef<Self>, mut p: *mut i32) {
        let this = this.as_ptr() as *mut std___unique_ptr_data_int_ptr__Count_ref__false_;
        Count::operator_call_1_int(LvalueRef::bind(&raw const (*(*this).deleter_)), p);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___unique_ptr_data_std_basic_string_char__std_char_traits_char___std_allocator_char___ptr__std_default_delete_std_basic_string_char__std_char_traits_char___std_allocator_char__arrarr___true_
{
    pub pointer_: *mut Vec<libc::c_char>,
}
impl std___unique_ptr_data_std_basic_string_char__std_char_traits_char___std_allocator_char___ptr__std_default_delete_std_basic_string_char__std_char_traits_char___std_allocator_char__arrarr___true_ { pub unsafe fn constructor_2(this: *mut Self, mut p: *mut Vec<libc::c_char> , ) { (&raw mut (*this).pointer_).write(p ); } pub unsafe fn __destroy ( this: LvalueRef<Self> , mut p : *mut Vec<libc::c_char> , ) { let this =  this.as_ptr() as *mut std___unique_ptr_data_std_basic_string_char__std_char_traits_char___std_allocator_char___ptr__std_default_delete_std_basic_string_char__std_char_traits_char___std_allocator_char__arrarr___true_  ; let mut deleter : std_default_delete_std_basic_string_char__std_char_traits_char___std_allocator_char__arrarr_ = <std_default_delete_std_basic_string_char__std_char_traits_char___std_allocator_char__arrarr_ >::default() ;
;
;
std_default_delete_std_basic_string_char__std_char_traits_char___std_allocator_char__arrarr_ :: operator_call_3_class_std_basic_string_char_ ( LvalueRef::bind(&raw const deleter ) , p , ) ;
} pub unsafe fn __reset ( this: LvalueRef<Self> , mut p : *mut Vec<libc::c_char> , ) { let this =  this.as_ptr() as *mut std___unique_ptr_data_std_basic_string_char__std_char_traits_char___std_allocator_char___ptr__std_default_delete_std_basic_string_char__std_char_traits_char___std_allocator_char__arrarr___true_  ; let mut old : *mut Vec<libc::c_char> = ( * this ) . pointer_ ;
;
;
( * this ) . pointer_ = p ;
if ! ( ( old ).is_null() ) { std___unique_ptr_data_std_basic_string_char__std_char_traits_char___std_allocator_char___ptr__std_default_delete_std_basic_string_char__std_char_traits_char___std_allocator_char__arrarr___true_::__destroy ( LvalueRef::bind(this ) , old , ) ;
} } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___unique_ptr_data_const_int_ptr__std_default_delete_const_intarrarr___true_ {
    pub pointer_: *const i32,
}
impl std___unique_ptr_data_const_int_ptr__std_default_delete_const_intarrarr___true_ {
    pub unsafe fn constructor_2(this: *mut Self, mut p: *const i32) {
        (&raw mut (*this).pointer_).write(p);
    }
    pub unsafe fn __destroy(this: LvalueRef<Self>, mut p: *const i32) {
        let this = this.as_ptr()
            as *mut std___unique_ptr_data_const_int_ptr__std_default_delete_const_intarrarr___true_;
        let mut deleter: std_default_delete_const_intarrarr_ =
            <std_default_delete_const_intarrarr_>::default();
        std_default_delete_const_intarrarr_::operator_call_3_const_int(
            LvalueRef::bind(&raw const deleter),
            p,
        );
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
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn constructor_2(this: *mut Self, mut p: *mut i32) {
        (&raw mut (*this).pointer_).write(p);
    }
    pub unsafe fn __destroy(this: LvalueRef<Self>, mut p: *mut i32) {
        let this =
            this.as_ptr() as *mut std___unique_ptr_data_int_ptr__std_default_delete_int___true_;
        let mut deleter: std_default_delete_int_ = <std_default_delete_int_>::default();
        std_default_delete_int_::operator_call(LvalueRef::bind(&raw const deleter), p);
    }
    pub unsafe fn __reset(this: LvalueRef<Self>, mut p: *mut i32) {
        let this =
            this.as_ptr() as *mut std___unique_ptr_data_int_ptr__std_default_delete_int___true_;
        let mut old: *mut i32 = (*this).pointer_;
        (*this).pointer_ = p;
        if !((old).is_null()) {
            std___unique_ptr_data_int_ptr__std_default_delete_int___true_::__destroy(
                LvalueRef::bind(this),
                old,
            );
        }
    }
    pub unsafe fn __swap(
        this: LvalueRef<Self>,
        other: LvalueRef<std___unique_ptr_data_int_ptr__std_default_delete_int___true_>,
    ) {
        let this =
            this.as_ptr() as *mut std___unique_ptr_data_int_ptr__std_default_delete_int___true_;
        let other =
            other.as_ptr() as *mut std___unique_ptr_data_int_ptr__std_default_delete_int___true_;
        let mut p: *mut i32 = (*this).pointer_;
        (*this).pointer_ = (*other).pointer_;
        (*other).pointer_ = p;
    }
    pub unsafe fn __assign_8_int_ptr_struct_std_default_delete_int__1(
        this: LvalueRef<Self>,
        mut p: *mut i32,
        _a1: LvalueRef<std___unique_ptr_data_int_ptr__std_default_delete_int___true_>,
    ) {
        let this =
            this.as_ptr() as *mut std___unique_ptr_data_int_ptr__std_default_delete_int___true_;
        let _a1 =
            _a1.as_ptr() as *mut std___unique_ptr_data_int_ptr__std_default_delete_int___true_;
        std___unique_ptr_data_int_ptr__std_default_delete_int___true_::__reset(
            LvalueRef::bind(this),
            p,
        );
    }
}
impl Default for std___unique_ptr_data_int_ptr__std_default_delete_int___true_ {
    fn default() -> Self {
        unsafe {
            std___unique_ptr_data_int_ptr__std_default_delete_int___true_ {
                pointer_: std::ptr::null_mut(),
            }
        }
    }
}
impl std_unique_ptr_Tree__std_default_delete_Tree__ {
    pub unsafe fn construct_1(this: *mut Self) {
        (&raw mut (*this).data_)
            .write(<std___unique_ptr_data_Tree_ptr__std_default_delete_Tree___true_>::default());
    }
}
impl std_unique_ptr_Tree__std_default_delete_Tree__ {
    pub unsafe fn constructor_2_2(this: *mut Self, mut _a0: *mut ::libc::c_void) {
        (&raw mut (*this).data_)
            .write(<std___unique_ptr_data_Tree_ptr__std_default_delete_Tree___true_>::default());
    }
}
impl std_unique_ptr_Tree__std_default_delete_Tree__ {
    pub unsafe fn constructor_3_3(this: *mut Self, mut p: *mut Tree_) {
        std___unique_ptr_data_Tree_ptr__std_default_delete_Tree___true_::constructor_2(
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
pub struct std_unique_ptr_Tree__std_default_delete_Tree__ {
    data_: std___unique_ptr_data_Tree_ptr__std_default_delete_Tree___true_,
}
impl std_unique_ptr_Tree__std_default_delete_Tree__ {
    pub unsafe fn constructor_6(
        this: *mut Self,
        other: RvalueRef<std_unique_ptr_Tree__std_default_delete_Tree__>,
    ) {
        let other = other.as_ptr() as *mut std_unique_ptr_Tree__std_default_delete_Tree__;
        std___unique_ptr_data_Tree_ptr__std_default_delete_Tree___true_::constructor_4_1(
            &raw mut (*this).data_,
            std_unique_ptr_Tree__std_default_delete_Tree__::release(LvalueRef::bind(
                &raw mut (*other),
            )),
            LvalueRef::bind(&mut (*other).data_),
            TrueType,
        );
    }
    pub unsafe fn operator_arrow(this: LvalueRef<Const<Self>>) -> *mut Tree_ {
        let this = this.as_ptr() as *const std_unique_ptr_Tree__std_default_delete_Tree__;
        return (*this).data_.pointer_;
    }
    pub unsafe fn to_bool(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.as_ptr() as *const std_unique_ptr_Tree__std_default_delete_Tree__;
        return !(((*this).data_.pointer_).is_null());
    }
    pub unsafe fn release(this: LvalueRef<Self>) -> *mut Tree_ {
        let this = this.as_ptr() as *mut std_unique_ptr_Tree__std_default_delete_Tree__;
        let mut p: *mut Tree_ = (*this).data_.pointer_;
        (*this).data_.pointer_ = std::ptr::null_mut();
        return p;
    }
    pub unsafe fn reset(this: LvalueRef<Self>, mut p: *mut Tree_) {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.as_ptr() as *mut std_unique_ptr_Tree__std_default_delete_Tree__;
        std___unique_ptr_data_Tree_ptr__std_default_delete_Tree___true_::__reset(
            LvalueRef::bind(&raw mut (*this).data_),
            p,
        );
    }
}
impl Destructible for std_unique_ptr_Tree__std_default_delete_Tree__ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.as_ptr() as *mut std_unique_ptr_Tree__std_default_delete_Tree__;
        if !(((*this).data_.pointer_).is_null()) {
            {
                let _p: *mut Tree_ = (*this).data_.pointer_;
                std___unique_ptr_data_Tree_ptr__std_default_delete_Tree___true_::__destroy(
                    LvalueRef::bind(&raw mut (*this).data_),
                    _p,
                )
            };
        }
        (*this).data_.pointer_ = std::ptr::null_mut();
    }
}
impl MoveAssignable for std_unique_ptr_Tree__std_default_delete_Tree__ {
    unsafe fn move_assign(
        this: LvalueRef<Self>,
        other: RvalueRef<std_unique_ptr_Tree__std_default_delete_Tree__>,
    ) -> LvalueRef<std_unique_ptr_Tree__std_default_delete_Tree__> {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.as_ptr() as *mut std_unique_ptr_Tree__std_default_delete_Tree__;
        let other = other.as_ptr() as *mut std_unique_ptr_Tree__std_default_delete_Tree__;
        {
            let __object = &raw mut (*this).data_;
            let _p: *mut Tree_ = std_unique_ptr_Tree__std_default_delete_Tree__::release(
                LvalueRef::bind(&raw mut (*other)),
            );
            let _arg1: *mut std___unique_ptr_data_Tree_ptr__std_default_delete_Tree___true_ =
                &mut (*other).data_;
            std___unique_ptr_data_Tree_ptr__std_default_delete_Tree___true_::__assign_8_struct_Tree_ptr_struct_std_default_delete_struct_Tree__1 ( LvalueRef::bind(__object) , _p , LvalueRef ::bind ( _arg1 ) , )
        };
        return LvalueRef::bind(&mut (*this));
    }
}
impl std_unique_ptr_Shape__std_default_delete_Shape__ {
    pub unsafe fn constructor_3_1(this: *mut Self, mut p: *mut Shape) {
        std___unique_ptr_data_Shape_ptr__std_default_delete_Shape___true_::constructor_2(
            &raw mut (*this).data_,
            p,
        );
    }
}
impl std_unique_ptr_Shape__std_default_delete_Shape__ {
    pub unsafe fn constructor_7_2(
        this: *mut Self,
        other: RvalueRef<std_unique_ptr_Square__std_default_delete_Square__>,
    ) {
        let other = other.as_ptr() as *mut std_unique_ptr_Square__std_default_delete_Square__;
        std___unique_ptr_data_Shape_ptr__std_default_delete_Shape___true_::constructor_4_1(
            &raw mut (*this).data_,
            base_ptr!(
                std_unique_ptr_Square__std_default_delete_Square__::release(LvalueRef::bind(
                    &raw mut (*other)
                ),),
                __base
            ) as *mut Shape,
            LvalueRef::bind(&mut (*other).data_),
            TrueType,
        );
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_three_way_comparable]
#[derive(CppRecord)]
pub struct std_unique_ptr_Shape__std_default_delete_Shape__ {
    data_: std___unique_ptr_data_Shape_ptr__std_default_delete_Shape___true_,
}
impl std_unique_ptr_Shape__std_default_delete_Shape__ {
    pub unsafe fn constructor_6(
        this: *mut Self,
        other: RvalueRef<std_unique_ptr_Shape__std_default_delete_Shape__>,
    ) {
        let other = other.as_ptr() as *mut std_unique_ptr_Shape__std_default_delete_Shape__;
        std___unique_ptr_data_Shape_ptr__std_default_delete_Shape___true_::constructor_4_2(
            &raw mut (*this).data_,
            std_unique_ptr_Shape__std_default_delete_Shape__::release(LvalueRef::bind(
                &raw mut (*other),
            )),
            LvalueRef::bind(&mut (*other).data_),
            TrueType,
        );
    }
    pub unsafe fn operator_arrow(this: LvalueRef<Const<Self>>) -> *mut Shape {
        let this = this.as_ptr() as *const std_unique_ptr_Shape__std_default_delete_Shape__;
        return (*this).data_.pointer_;
    }
    pub unsafe fn release(this: LvalueRef<Self>) -> *mut Shape {
        let this = this.as_ptr() as *mut std_unique_ptr_Shape__std_default_delete_Shape__;
        let mut p: *mut Shape = (*this).data_.pointer_;
        (*this).data_.pointer_ = std::ptr::null_mut();
        return p;
    }
}
impl Destructible for std_unique_ptr_Shape__std_default_delete_Shape__ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.as_ptr() as *mut std_unique_ptr_Shape__std_default_delete_Shape__;
        if !(((*this).data_.pointer_).is_null()) {
            {
                let _p: *mut Shape = (*this).data_.pointer_;
                std___unique_ptr_data_Shape_ptr__std_default_delete_Shape___true_::__destroy(
                    LvalueRef::bind(&raw mut (*this).data_),
                    _p,
                )
            };
        }
        (*this).data_.pointer_ = std::ptr::null_mut();
    }
}
impl MoveAssignable for std_unique_ptr_Shape__std_default_delete_Shape__ {
    unsafe fn move_assign(
        this: LvalueRef<Self>,
        other: RvalueRef<std_unique_ptr_Shape__std_default_delete_Shape__>,
    ) -> LvalueRef<std_unique_ptr_Shape__std_default_delete_Shape__> {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.as_ptr() as *mut std_unique_ptr_Shape__std_default_delete_Shape__;
        let other = other.as_ptr() as *mut std_unique_ptr_Shape__std_default_delete_Shape__;
        {
            let __object = &raw mut (*this).data_;
            let _p: *mut Shape = std_unique_ptr_Shape__std_default_delete_Shape__::release(
                LvalueRef::bind(&raw mut (*other)),
            );
            let _arg1: *mut std___unique_ptr_data_Shape_ptr__std_default_delete_Shape___true_ =
                &mut (*other).data_;
            std___unique_ptr_data_Shape_ptr__std_default_delete_Shape___true_::__assign_8_struct_Shape_ptr_struct_std_default_delete_struct_Shape__1 ( LvalueRef::bind(__object) , _p , LvalueRef ::bind ( _arg1 ) , )
        };
        return LvalueRef::bind(&mut (*this));
    }
}
impl std_unique_ptr_Square__std_default_delete_Square__ {
    pub unsafe fn constructor_3_1(this: *mut Self, mut p: *mut Square) {
        std___unique_ptr_data_Square_ptr__std_default_delete_Square___true_::constructor_2(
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
pub struct std_unique_ptr_Square__std_default_delete_Square__ {
    data_: std___unique_ptr_data_Square_ptr__std_default_delete_Square___true_,
}
impl std_unique_ptr_Square__std_default_delete_Square__ {
    pub unsafe fn release(this: LvalueRef<Self>) -> *mut Square {
        let this = this.as_ptr() as *mut std_unique_ptr_Square__std_default_delete_Square__;
        let mut p: *mut Square = (*this).data_.pointer_;
        (*this).data_.pointer_ = std::ptr::null_mut();
        return p;
    }
}
impl Destructible for std_unique_ptr_Square__std_default_delete_Square__ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.as_ptr() as *mut std_unique_ptr_Square__std_default_delete_Square__;
        if !(((*this).data_.pointer_).is_null()) {
            {
                let _p: *mut Square = (*this).data_.pointer_;
                std___unique_ptr_data_Square_ptr__std_default_delete_Square___true_::__destroy(
                    LvalueRef::bind(&raw mut (*this).data_),
                    _p,
                )
            };
        }
        (*this).data_.pointer_ = std::ptr::null_mut();
    }
}
impl std_unique_ptr_int__Count_ {
    pub unsafe fn constructor_4_1(
        this: *mut Self,
        mut p: *mut i32,
        deleter: LvalueRef<Const<Count>>,
    ) {
        let deleter = deleter.as_ptr() as *const Count;
        std___unique_ptr_data_int_ptr__Count__false_::constructor_3_1(
            &raw mut (*this).data_,
            p,
            LvalueRef::bind(deleter),
        );
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_three_way_comparable]
#[derive(CppRecord)]
pub struct std_unique_ptr_int__Count_ {
    data_: std___unique_ptr_data_int_ptr__Count__false_,
}
impl std_unique_ptr_int__Count_ {
    pub unsafe fn get(this: LvalueRef<Const<Self>>) -> *mut i32 {
        let this = this.as_ptr() as *const std_unique_ptr_int__Count_;
        return (*this).data_.pointer_;
    }
    pub unsafe fn get_deleter_18(this: LvalueRef<Self>) -> LvalueRef<Count> {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.as_ptr() as *mut std_unique_ptr_int__Count_;
        return LvalueRef::bind(
            (std___unique_ptr_data_int_ptr__Count__false_::__get_5(LvalueRef::bind(
                &raw mut (*this).data_,
            )))
            .as_ptr() as *mut Count,
        );
    }
    pub unsafe fn to_bool(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.as_ptr() as *const std_unique_ptr_int__Count_;
        return !(((*this).data_.pointer_).is_null());
    }
    pub unsafe fn release(this: LvalueRef<Self>) -> *mut i32 {
        let this = this.as_ptr() as *mut std_unique_ptr_int__Count_;
        let mut p: *mut i32 = (*this).data_.pointer_;
        (*this).data_.pointer_ = std::ptr::null_mut();
        return p;
    }
}
impl Destructible for std_unique_ptr_int__Count_ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.as_ptr() as *mut std_unique_ptr_int__Count_;
        if !(((*this).data_.pointer_).is_null()) {
            {
                let _p: *mut i32 = (*this).data_.pointer_;
                std___unique_ptr_data_int_ptr__Count__false_::__destroy(
                    LvalueRef::bind(&raw mut (*this).data_),
                    _p,
                )
            };
        }
        (*this).data_.pointer_ = std::ptr::null_mut();
    }
}
impl std_unique_ptr_int__Count_ref_ {
    pub unsafe fn constructor_4_1(this: *mut Self, mut p: *mut i32, deleter: LvalueRef<Count>) {
        let deleter = deleter.as_ptr() as *mut Count;
        std___unique_ptr_data_int_ptr__Count_ref__false_::constructor_3_1(
            &raw mut (*this).data_,
            p,
            LvalueRef::bind(deleter),
        );
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_three_way_comparable]
#[derive(CppRecord)]
pub struct std_unique_ptr_int__Count_ref_ {
    data_: std___unique_ptr_data_int_ptr__Count_ref__false_,
}
impl std_unique_ptr_int__Count_ref_ {
    pub unsafe fn get(this: LvalueRef<Const<Self>>) -> *mut i32 {
        let this = this.as_ptr() as *const std_unique_ptr_int__Count_ref_;
        return (*this).data_.pointer_;
    }
    pub unsafe fn get_deleter_18(this: LvalueRef<Self>) -> LvalueRef<Count> {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.as_ptr() as *mut std_unique_ptr_int__Count_ref_;
        return LvalueRef::bind(
            (std___unique_ptr_data_int_ptr__Count_ref__false_::__get_5(LvalueRef::bind(
                &raw mut (*this).data_,
            )))
            .as_ptr() as *mut Count,
        );
    }
    pub unsafe fn release(this: LvalueRef<Self>) -> *mut i32 {
        let this = this.as_ptr() as *mut std_unique_ptr_int__Count_ref_;
        let mut p: *mut i32 = (*this).data_.pointer_;
        (*this).data_.pointer_ = std::ptr::null_mut();
        return p;
    }
}
impl Destructible for std_unique_ptr_int__Count_ref_ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.as_ptr() as *mut std_unique_ptr_int__Count_ref_;
        if !(((*this).data_.pointer_).is_null()) {
            {
                let _p: *mut i32 = (*this).data_.pointer_;
                std___unique_ptr_data_int_ptr__Count_ref__false_::__destroy(
                    LvalueRef::bind(&raw mut (*this).data_),
                    _p,
                )
            };
        }
        (*this).data_.pointer_ = std::ptr::null_mut();
    }
}
impl std_unique_ptr_std_basic_string_char__std_char_traits_char___std_allocator_char__arrarr__std_default_delete_std_basic_string_char__std_char_traits_char___std_allocator_char__arrarr__ { pub unsafe fn constructor_3_1(this: *mut Self, mut p: *mut Vec<libc::c_char> , ) { std___unique_ptr_data_std_basic_string_char__std_char_traits_char___std_allocator_char___ptr__std_default_delete_std_basic_string_char__std_char_traits_char___std_allocator_char__arrarr___true_::constructor_2(&raw mut (*this).data_, p ) ;
} }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_three_way_comparable]
#[derive(CppRecord)]
pub struct std_unique_ptr_std_basic_string_char__std_char_traits_char___std_allocator_char__arrarr__std_default_delete_std_basic_string_char__std_char_traits_char___std_allocator_char__arrarr__ { data_ : std___unique_ptr_data_std_basic_string_char__std_char_traits_char___std_allocator_char___ptr__std_default_delete_std_basic_string_char__std_char_traits_char___std_allocator_char__arrarr___true_ , }
impl std_unique_ptr_std_basic_string_char__std_char_traits_char___std_allocator_char__arrarr__std_default_delete_std_basic_string_char__std_char_traits_char___std_allocator_char__arrarr__ { pub unsafe fn operator_index ( this: LvalueRef<Const<Self>> , mut i : usize , ) -> LvalueRef<Vec<libc::c_char> > { let this =  this.as_ptr() as *const std_unique_ptr_std_basic_string_char__std_char_traits_char___std_allocator_char__arrarr__std_default_delete_std_basic_string_char__std_char_traits_char___std_allocator_char__arrarr__  ; return LvalueRef ::bind ( & mut ( * ( * this ) . data_ . pointer_ . offset ( ( i ) as isize ) ) ) ;
} pub unsafe fn get ( this: LvalueRef<Const<Self>> , ) -> *mut Vec<libc::c_char> { let this =  this.as_ptr() as *const std_unique_ptr_std_basic_string_char__std_char_traits_char___std_allocator_char__arrarr__std_default_delete_std_basic_string_char__std_char_traits_char___std_allocator_char__arrarr__  ; return ( * this ) . data_ . pointer_ ;
} pub unsafe fn reset ( this: LvalueRef<Self> , mut _a0 : *mut ::libc::c_void , ) { let this =  this.as_ptr() as *mut std_unique_ptr_std_basic_string_char__std_char_traits_char___std_allocator_char__arrarr__std_default_delete_std_basic_string_char__std_char_traits_char___std_allocator_char__arrarr__  ; std_unique_ptr_std_basic_string_char__std_char_traits_char___std_allocator_char__arrarr__std_default_delete_std_basic_string_char__std_char_traits_char___std_allocator_char__arrarr__::reset_20_class_std_basic_string_char__ptr_void ( LvalueRef::bind(this ) , std::ptr::null_mut() , ) ;
} pub unsafe fn reset_20_class_std_basic_string_char__ptr_void ( this: LvalueRef<Self> , mut p : *mut Vec<libc::c_char> , ) { let _noexcept = ::libcc2rs::NoExcept::new(); let this =  this.as_ptr() as *mut std_unique_ptr_std_basic_string_char__std_char_traits_char___std_allocator_char__arrarr__std_default_delete_std_basic_string_char__std_char_traits_char___std_allocator_char__arrarr__  ; std___unique_ptr_data_std_basic_string_char__std_char_traits_char___std_allocator_char___ptr__std_default_delete_std_basic_string_char__std_char_traits_char___std_allocator_char__arrarr___true_::__reset ( LvalueRef::bind(&raw mut ( * this ) . data_ ) , p , ) ;
} }
impl Destructible for std_unique_ptr_std_basic_string_char__std_char_traits_char___std_allocator_char__arrarr__std_default_delete_std_basic_string_char__std_char_traits_char___std_allocator_char__arrarr__ { unsafe fn destroy ( this: LvalueRef<Self> , ) { let _noexcept = ::libcc2rs::NoExcept::new(); let this =  this.as_ptr() as *mut std_unique_ptr_std_basic_string_char__std_char_traits_char___std_allocator_char__arrarr__std_default_delete_std_basic_string_char__std_char_traits_char___std_allocator_char__arrarr__  ; if ! ( ( ( * this ) . data_ . pointer_ ).is_null() ) {   { let _p: *mut Vec<libc::c_char>  = ( * this ) . data_ . pointer_ ; std___unique_ptr_data_std_basic_string_char__std_char_traits_char___std_allocator_char___ptr__std_default_delete_std_basic_string_char__std_char_traits_char___std_allocator_char__arrarr___true_::__destroy ( LvalueRef::bind(&raw mut ( * this ) . data_ ) , _p , ) }   ;
} ( * this ) . data_ . pointer_ = std::ptr::null_mut() ;
} }
impl std_unique_ptr_const_intarrarr__std_default_delete_const_intarrarr__ {
    pub unsafe fn constructor_3_1(this: *mut Self, mut p: *mut i32) {
        std___unique_ptr_data_const_int_ptr__std_default_delete_const_intarrarr___true_::constructor_2(&raw mut (*this).data_, ( p ) .cast_const() ) ;
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_three_way_comparable]
#[derive(CppRecord)]
pub struct std_unique_ptr_const_intarrarr__std_default_delete_const_intarrarr__ {
    data_: std___unique_ptr_data_const_int_ptr__std_default_delete_const_intarrarr___true_,
}
impl std_unique_ptr_const_intarrarr__std_default_delete_const_intarrarr__ {
    pub unsafe fn operator_index(
        this: LvalueRef<Const<Self>>,
        mut i: usize,
    ) -> LvalueRef<Const<i32>> {
        let this = this.as_ptr()
            as *const std_unique_ptr_const_intarrarr__std_default_delete_const_intarrarr__;
        return LvalueRef::bind(&(*(*this).data_.pointer_.offset((i) as isize)));
    }
}
impl Destructible for std_unique_ptr_const_intarrarr__std_default_delete_const_intarrarr__ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.as_ptr()
            as *mut std_unique_ptr_const_intarrarr__std_default_delete_const_intarrarr__;
        if !(((*this).data_.pointer_).is_null()) {
            {
                let _p: *const i32 = (*this).data_.pointer_;
                std___unique_ptr_data_const_int_ptr__std_default_delete_const_intarrarr___true_::__destroy ( LvalueRef::bind(&raw mut ( * this ) . data_ ) , _p , )
            };
        }
        (*this).data_.pointer_ = std::ptr::null();
    }
}
impl std_unique_ptr_int__std_default_delete_int__ {
    pub unsafe fn construct_1(this: *mut Self) {
        (&raw mut (*this).data_)
            .write(<std___unique_ptr_data_int_ptr__std_default_delete_int___true_>::default());
    }
}
impl std_unique_ptr_int__std_default_delete_int__ {
    pub unsafe fn constructor_2_2(this: *mut Self, mut _a0: *mut ::libc::c_void) {
        (&raw mut (*this).data_)
            .write(<std___unique_ptr_data_int_ptr__std_default_delete_int___true_>::default());
    }
}
impl std_unique_ptr_int__std_default_delete_int__ {
    pub unsafe fn constructor_3_3(this: *mut Self, mut p: *mut i32) {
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
    pub unsafe fn operator_deref(this: LvalueRef<Const<Self>>) -> LvalueRef<i32> {
        let this = this.as_ptr() as *const std_unique_ptr_int__std_default_delete_int__;
        return LvalueRef::bind(&mut (*(*this).data_.pointer_));
    }
    pub unsafe fn get(this: LvalueRef<Const<Self>>) -> *mut i32 {
        let this = this.as_ptr() as *const std_unique_ptr_int__std_default_delete_int__;
        return (*this).data_.pointer_;
    }
    pub unsafe fn to_bool(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.as_ptr() as *const std_unique_ptr_int__std_default_delete_int__;
        return !(((*this).data_.pointer_).is_null());
    }
    pub unsafe fn release(this: LvalueRef<Self>) -> *mut i32 {
        let this = this.as_ptr() as *mut std_unique_ptr_int__std_default_delete_int__;
        let mut p: *mut i32 = (*this).data_.pointer_;
        (*this).data_.pointer_ = std::ptr::null_mut();
        return p;
    }
    pub unsafe fn reset(this: LvalueRef<Self>, mut p: *mut i32) {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.as_ptr() as *mut std_unique_ptr_int__std_default_delete_int__;
        std___unique_ptr_data_int_ptr__std_default_delete_int___true_::__reset(
            LvalueRef::bind(&raw mut (*this).data_),
            p,
        );
    }
    pub unsafe fn swap(
        this: LvalueRef<Self>,
        other: LvalueRef<std_unique_ptr_int__std_default_delete_int__>,
    ) {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.as_ptr() as *mut std_unique_ptr_int__std_default_delete_int__;
        let other = other.as_ptr() as *mut std_unique_ptr_int__std_default_delete_int__;
        {
            let _other: *mut std___unique_ptr_data_int_ptr__std_default_delete_int___true_ =
                &mut (*other).data_;
            std___unique_ptr_data_int_ptr__std_default_delete_int___true_::__swap(
                LvalueRef::bind(&raw mut (*this).data_),
                LvalueRef::bind(_other),
            )
        };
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
impl MoveAssignable for std_unique_ptr_int__std_default_delete_int__ {
    unsafe fn move_assign(
        this: LvalueRef<Self>,
        other: RvalueRef<std_unique_ptr_int__std_default_delete_int__>,
    ) -> LvalueRef<std_unique_ptr_int__std_default_delete_int__> {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.as_ptr() as *mut std_unique_ptr_int__std_default_delete_int__;
        let other = other.as_ptr() as *mut std_unique_ptr_int__std_default_delete_int__;
        {
            let __object = &raw mut (*this).data_;
            let _p: *mut i32 = std_unique_ptr_int__std_default_delete_int__::release(
                LvalueRef::bind(&raw mut (*other)),
            );
            let _arg1: *mut std___unique_ptr_data_int_ptr__std_default_delete_int___true_ =
                &mut (*other).data_;
            std___unique_ptr_data_int_ptr__std_default_delete_int___true_::__assign_8_int_ptr_struct_std_default_delete_int__1 ( LvalueRef::bind(__object) , _p , LvalueRef ::bind ( _arg1 ) , )
        };
        return LvalueRef::bind(&mut (*this));
    }
}
pub unsafe fn operator_eq_28(
    a: LvalueRef<Const<std_unique_ptr_int__std_default_delete_int__>>,
    b: LvalueRef<Const<std_unique_ptr_int__std_default_delete_int__>>,
) -> bool {
    let a = a.as_ptr() as *const std_unique_ptr_int__std_default_delete_int__;
    let b = b.as_ptr() as *const std_unique_ptr_int__std_default_delete_int__;
    return (std_unique_ptr_int__std_default_delete_int__::get(LvalueRef::bind(&raw const (*a))))
        == (std_unique_ptr_int__std_default_delete_int__::get(LvalueRef::bind(&raw const (*b))));
}
pub unsafe fn operator_eq_29(
    p: LvalueRef<Const<std_unique_ptr_Tree__std_default_delete_Tree__>>,
    mut _a1: *mut ::libc::c_void,
) -> bool {
    let p = p.as_ptr() as *const std_unique_ptr_Tree__std_default_delete_Tree__;
    return !(std_unique_ptr_Tree__std_default_delete_Tree__::to_bool(LvalueRef::bind(
        &raw const (*p),
    )));
}
pub unsafe fn make_unique_30(__return: *mut std_unique_ptr_Square__std_default_delete_Square__) {
    std_unique_ptr_Square__std_default_delete_Square__::constructor_3_1(__return, {
        let __p: *mut Square = Box::leak(Box::new(<Square>::zero_init()));
        Square::constructor_1(__p);
        __p
    });
    return;
}
pub unsafe fn make_unique_31(__return: *mut std_unique_ptr_Tree__std_default_delete_Tree__) {
    std_unique_ptr_Tree__std_default_delete_Tree__::constructor_3_3(__return, {
        let __p: *mut Tree_ = Box::leak(Box::new(<Tree_>::zero_init()));
        Tree_::constructor_1(__p);
        __p
    });
    return;
}
pub unsafe fn make_unique_32(
    __return: *mut std_unique_ptr_int__std_default_delete_int__,
    args: RvalueRef<i32>,
) {
    let args = args.as_ptr() as *mut i32;
    std_unique_ptr_int__std_default_delete_int__::constructor_3_3(
        __return,
        Box::leak(Box::new(*args)) as *mut i32,
    );
    return;
}
pub unsafe fn make_unique_33(
    __return: *mut std_unique_ptr_std_basic_string_char__std_char_traits_char___std_allocator_char__arrarr__std_default_delete_std_basic_string_char__std_char_traits_char___std_allocator_char__arrarr__,
    mut size: usize,
) {
    std_unique_ptr_std_basic_string_char__std_char_traits_char___std_allocator_char__arrarr__std_default_delete_std_basic_string_char__std_char_traits_char___std_allocator_char__arrarr__::constructor_3_1(__return, libcc2rs::leak_array( Box::leak((0..checked_array_size_34 ( size , ) ).map(|_| vec![0]).collect::<Box<[Vec<libc::c_char> ]>>()) ) ) ;
    return;
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(CppRecord)]
pub struct std_shared_ptr_Tree_ {
    pointer_: *mut Tree_,
    block_: *mut std___control_block,
}
impl std_shared_ptr_Tree_ {}
impl std_shared_ptr_int_ {
    pub unsafe fn constructor_3_1(this: *mut Self, mut p: *mut i32) {
        (&raw mut (*this).pointer_).write(p);
        (&raw mut (*this).block_).write(std_shared_ptr_int_::__new_block_40_int(p, FalseType));
        std_shared_ptr_int_::__share_this_44_int(LvalueRef::bind(this), p);
    }
}
impl std_shared_ptr_int_ {
    pub unsafe fn constructor_4_2(this: *mut Self, mut p: *mut i32, mut deleter: Count) {
        (&raw mut (*this).pointer_).write(p);
        (&raw mut (*this).block_).write(base_ptr!(
            {
                let __p: *mut std___deleter_block_int_ptr__Count_ =
                    Box::leak(Box::new(<std___deleter_block_int_ptr__Count_>::zero_init()));
                std___deleter_block_int_ptr__Count_::constructor_1(
                    __p,
                    p,
                    LvalueRef::bind(&mut deleter),
                );
                __p
            },
            __base
        ) as *mut std___control_block);
        std_shared_ptr_int_::__share_this_44_int(LvalueRef::bind(this), p);
    }
}
impl std_shared_ptr_int_ {
    pub unsafe fn constructor_8_3(
        this: *mut Self,
        other: LvalueRef<Const<std_shared_ptr_int_>>,
        mut p: *mut i32,
    ) {
        let other = other.as_ptr() as *const std_shared_ptr_int_;
        (&raw mut (*this).pointer_).write(p);
        (&raw mut (*this).block_).write((*other).block_);
        std___control_block::acquire((*this).block_);
    }
}
impl std_shared_ptr_int_ {
    pub unsafe fn constructor_14_4(this: *mut Self, other: LvalueRef<Const<std_weak_ptr_int_>>) {
        let other = other.as_ptr() as *const std_weak_ptr_int_;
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
impl std_shared_ptr_int_ {
    pub unsafe fn constructor_16_5(this: *mut Self, other: RvalueRef<std_unique_ptr_int__Count_>) {
        let other = other.as_ptr() as *mut std_unique_ptr_int__Count_;
        (&raw mut (*this).pointer_).write(std::ptr::null_mut());
        (&raw mut (*this).block_).write(std::ptr::null_mut());
        if !((std_unique_ptr_int__Count_::get(LvalueRef::bind(&raw const (*other)))).is_null()) {
            let mut copy: Count =
                *((std_unique_ptr_int__Count_::get_deleter_18(LvalueRef::bind(&raw mut (*other))))
                    .as_ptr() as *mut Count);
            (*this).block_ = base_ptr!(
                {
                    let __p: *mut std___deleter_block_int_ptr__Count_ =
                        Box::leak(Box::new(<std___deleter_block_int_ptr__Count_>::zero_init()));
                    std___deleter_block_int_ptr__Count_::constructor_1(
                        __p,
                        std_unique_ptr_int__Count_::get(LvalueRef::bind(&raw const (*other))),
                        LvalueRef::bind(&mut copy),
                    );
                    __p
                },
                __base
            ) as *mut std___control_block;
            (*this).pointer_ =
                std_unique_ptr_int__Count_::get(LvalueRef::bind(&raw const (*other)));
            std_shared_ptr_int_::__share_this_44_int(
                LvalueRef::bind(this),
                std_unique_ptr_int__Count_::release(LvalueRef::bind(&raw mut (*other))),
            );
        }
    }
}
impl std_shared_ptr_int_ {
    pub unsafe fn constructor_16_6(
        this: *mut Self,
        other: RvalueRef<std_unique_ptr_int__Count_ref_>,
    ) {
        let other = other.as_ptr() as *mut std_unique_ptr_int__Count_ref_;
        (&raw mut (*this).pointer_).write(std::ptr::null_mut());
        (&raw mut (*this).block_).write(std::ptr::null_mut());
        if !((std_unique_ptr_int__Count_ref_::get(LvalueRef::bind(&raw const (*other)))).is_null())
        {
            let mut copy: *mut Count = ((std_unique_ptr_int__Count_ref_::get_deleter_18(
                LvalueRef::bind(&raw mut (*other)),
            ))
            .as_ptr() as *mut Count)
                .bind_lvalue()
                .as_ptr();
            (*this).block_ = base_ptr!(
                {
                    let __p: *mut std___deleter_block_int_ptr__std_reference_wrapper_Count__ =
                        Box::leak(Box::new(
                            <std___deleter_block_int_ptr__std_reference_wrapper_Count__>::zero_init(
                            ),
                        ));
                    std___deleter_block_int_ptr__std_reference_wrapper_Count__::constructor_1(
                        __p,
                        std_unique_ptr_int__Count_ref_::get(LvalueRef::bind(&raw const (*other))),
                        LvalueRef::bind(&mut copy),
                    );
                    __p
                },
                __base
            ) as *mut std___control_block;
            (*this).pointer_ =
                std_unique_ptr_int__Count_ref_::get(LvalueRef::bind(&raw const (*other)));
            std_shared_ptr_int_::__share_this_44_int(
                LvalueRef::bind(this),
                std_unique_ptr_int__Count_ref_::release(LvalueRef::bind(&raw mut (*other))),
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
pub struct std_shared_ptr_int_ {
    pointer_: *mut i32,
    block_: *mut std___control_block,
}
impl std_shared_ptr_int_ {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn constructor_2(this: *mut Self, mut _a0: *mut ::libc::c_void) {
        (&raw mut (*this).pointer_).write(std::ptr::null_mut());
        (&raw mut (*this).block_).write(std::ptr::null_mut());
    }
    pub unsafe fn constructor_10(this: *mut Self, other: LvalueRef<Const<std_shared_ptr_int_>>) {
        let other = other.as_ptr() as *const std_shared_ptr_int_;
        (&raw mut (*this).pointer_).write((*other).pointer_);
        (&raw mut (*this).block_).write((*other).block_);
        std___control_block::acquire((*this).block_);
    }
    pub unsafe fn constructor_12(this: *mut Self, other: RvalueRef<std_shared_ptr_int_>) {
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
    pub unsafe fn reset(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std_shared_ptr_int_;
        {
            temporary!(__tmp_6: std_shared_ptr_int_ = ZeroInitialization::zero_init());
            std_shared_ptr_int_::swap(
                LvalueRef::bind(&mut (*(temporary!(__tmp_6 = <std_shared_ptr_int_>::default())))),
                LvalueRef::bind(&mut (*this)),
            )
        };
    }
    pub unsafe fn get(this: LvalueRef<Const<Self>>) -> *mut i32 {
        let this = this.as_ptr() as *const std_shared_ptr_int_;
        return (*this).pointer_;
    }
    pub unsafe fn operator_deref(this: LvalueRef<Const<Self>>) -> LvalueRef<i32> {
        let this = this.as_ptr() as *const std_shared_ptr_int_;
        return LvalueRef::bind(&mut (*(*this).pointer_));
    }
    pub unsafe fn use_count(this: LvalueRef<Const<Self>>) -> i64 {
        let this = this.as_ptr() as *const std_shared_ptr_int_;
        return if ((*this).block_).is_null() {
            0_i64
        } else {
            ::libcc2rs::atomic_load_unsafe(&mut (*(*this).block_).uses as *mut i64)
        };
    }
    pub unsafe fn __block(this: LvalueRef<Const<Self>>) -> *mut std___control_block {
        let this = this.as_ptr() as *const std_shared_ptr_int_;
        return (*this).block_;
    }
    pub unsafe fn owner_before_36_int(
        this: LvalueRef<Const<Self>>,
        other: LvalueRef<Const<std_shared_ptr_int_>>,
    ) -> bool {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.as_ptr() as *const std_shared_ptr_int_;
        let other = other.as_ptr() as *const std_shared_ptr_int_;
        return {
            temporary!(__tmp_7: std_less_std___control_block_ptr_ = ZeroInitialization::zero_init());
            {
                let _a: *const *mut std___control_block = &(*this).block_;
                let _b: *const *mut std___control_block = &(*other).block_;
                std_less_std___control_block_ptr_::operator_call(
                    LvalueRef::bind(
                        &(*(temporary!(__tmp_7 = <std_less_std___control_block_ptr_>::default()))),
                    ),
                    LvalueRef::bind(_a),
                    LvalueRef::bind(_b),
                )
            }
        };
    }
    unsafe fn __new_block_40_int(mut p: *mut i32, mut _a1: FalseType) -> *mut std___control_block {
        const _: () = assert!(true, "!is_void<U>::value");;
        const _: () = assert!((::std::mem::size_of::<i32>()) > (0_usize), "sizeof(U) > 0");;
        match ::libcc2rs::catch::<*mut std___control_block>(&["..."], || unsafe {
            return ::libcc2rs::Flow::Return(base_ptr!(
                {
                    let __p: *mut std___pointer_block_int_ =
                        Box::leak(Box::new(<std___pointer_block_int_>::zero_init()));
                    std___pointer_block_int_::constructor_1(__p, p);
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
                        ::std::mem::drop(Box::from_raw(__p))
                    }
                };
                ::libcc2rs::rethrow();
            }
            _ => unreachable!(),
        };
        panic!("ub: non-void function does not return a value")
    }
    unsafe fn __share_43_int_struct_std_integral_constant__Bool__false_(
        this: LvalueRef<Self>,
        mut _a0: *mut i32,
        mut _a1: FalseType,
        mut _a2: i64,
    ) {
        let this = this.as_ptr() as *mut std_shared_ptr_int_;
    }
    unsafe fn __share_this_44_int(this: LvalueRef<Self>, mut p: *mut i32) {
        let this = this.as_ptr() as *mut std_shared_ptr_int_;
        std_shared_ptr_int_::__share_43_int_struct_std_integral_constant__Bool__false_(
            LvalueRef::bind(this),
            p,
            FalseType,
            0_i64,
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
            temporary!(__tmp_8: std_shared_ptr_int_ = ZeroInitialization::zero_init());
            std_shared_ptr_int_::swap(
                LvalueRef::bind(
                    &mut (*(temporary!(
                        __tmp_8,
                        std_shared_ptr_int_::constructor_10(
                            &raw mut __tmp_8,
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
            temporary!(__tmp_9: std_shared_ptr_int_ = ZeroInitialization::zero_init());
            std_shared_ptr_int_::swap(
                LvalueRef::bind(
                    &mut (*(temporary!(
                        __tmp_9,
                        std_shared_ptr_int_::constructor_12(
                            &raw mut __tmp_9,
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
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(CppRecord)]
pub struct std_shared_ptr_std_basic_string_char__std_char_traits_char___std_allocator_char___ {
    pointer_: *mut Vec<libc::c_char>,
    block_: *mut std___control_block,
}
impl std_shared_ptr_std_basic_string_char__std_char_traits_char___std_allocator_char___ {
    pub unsafe fn operator_arrow(this: LvalueRef<Const<Self>>) -> *mut Vec<libc::c_char> {
        let this =  this.as_ptr() as *const std_shared_ptr_std_basic_string_char__std_char_traits_char___std_allocator_char___  ;
        return (*this).pointer_;
    }
    pub unsafe fn constructor_17(
        this: *mut Self,
        mut _a0: TrueType,
        mut p: *mut Vec<libc::c_char>,
        mut block: *mut std___control_block,
    ) {
        (&raw mut (*this).pointer_).write(p);
        (&raw mut (*this).block_).write(block);
        std_shared_ptr_std_basic_string_char__std_char_traits_char___std_allocator_char___::__share_this_44_class_std_basic_string_char_ ( LvalueRef::bind(this ) , p , ) ;
    }
    unsafe fn __share_43_class_std_basic_string_char__struct_std_integral_constant__Bool__false_(
        this: LvalueRef<Self>,
        mut _a0: *mut Vec<libc::c_char>,
        mut _a1: FalseType,
        mut _a2: i64,
    ) {
        let this =  this.as_ptr() as *mut std_shared_ptr_std_basic_string_char__std_char_traits_char___std_allocator_char___  ;
    }
    unsafe fn __share_this_44_class_std_basic_string_char_(
        this: LvalueRef<Self>,
        mut p: *mut Vec<libc::c_char>,
    ) {
        let this =  this.as_ptr() as *mut std_shared_ptr_std_basic_string_char__std_char_traits_char___std_allocator_char___  ;
        std_shared_ptr_std_basic_string_char__std_char_traits_char___std_allocator_char___::__share_43_class_std_basic_string_char__struct_std_integral_constant__Bool__false_ ( LvalueRef::bind(this ) , p , FalseType , 0_i64 , ) ;
    }
}
impl Destructible
    for std_shared_ptr_std_basic_string_char__std_char_traits_char___std_allocator_char___
{
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this =  this.as_ptr() as *mut std_shared_ptr_std_basic_string_char__std_char_traits_char___std_allocator_char___  ;
        std___control_block::release((*this).block_);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(CppRecord)]
pub struct std_shared_ptr_intarrarr_ {
    pointer_: *mut i32,
    block_: *mut std___control_block,
}
impl std_shared_ptr_intarrarr_ {
    pub unsafe fn constructor_17(
        this: *mut Self,
        mut _a0: TrueType,
        mut p: *mut i32,
        mut block: *mut std___control_block,
    ) {
        (&raw mut (*this).pointer_).write(p);
        (&raw mut (*this).block_).write(block);
        std_shared_ptr_intarrarr_::__share_this_44_int(LvalueRef::bind(this), p);
    }
    pub unsafe fn operator_index_32_int(
        this: LvalueRef<Const<Self>>,
        mut i: isize,
    ) -> LvalueRef<i32> {
        let this = this.as_ptr() as *const std_shared_ptr_intarrarr_;
        return LvalueRef::bind(&mut (*(*this).pointer_.offset((i) as isize)));
    }
    unsafe fn __share_43_int_struct_std_integral_constant__Bool__true_(
        this: LvalueRef<Self>,
        mut _a0: *mut i32,
        mut _a1: TrueType,
        mut _a2: i64,
    ) {
        let this = this.as_ptr() as *mut std_shared_ptr_intarrarr_;
    }
    unsafe fn __share_this_44_int(this: LvalueRef<Self>, mut p: *mut i32) {
        let this = this.as_ptr() as *mut std_shared_ptr_intarrarr_;
        std_shared_ptr_intarrarr_::__share_43_int_struct_std_integral_constant__Bool__true_(
            LvalueRef::bind(this),
            p,
            TrueType,
            0_i64,
        );
    }
}
impl Destructible for std_shared_ptr_intarrarr_ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std_shared_ptr_intarrarr_;
        std___control_block::release((*this).block_);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(CppRecord)]
pub struct std_shared_ptr_intarr3arr_ {
    pointer_: *mut i32,
    block_: *mut std___control_block,
}
impl std_shared_ptr_intarr3arr_ {
    pub unsafe fn constructor_17(
        this: *mut Self,
        mut _a0: TrueType,
        mut p: *mut i32,
        mut block: *mut std___control_block,
    ) {
        (&raw mut (*this).pointer_).write(p);
        (&raw mut (*this).block_).write(block);
        std_shared_ptr_intarr3arr_::__share_this_44_int(LvalueRef::bind(this), p);
    }
    pub unsafe fn operator_index_32_int(
        this: LvalueRef<Const<Self>>,
        mut i: isize,
    ) -> LvalueRef<i32> {
        let this = this.as_ptr() as *const std_shared_ptr_intarr3arr_;
        return LvalueRef::bind(&mut (*(*this).pointer_.offset((i) as isize)));
    }
    unsafe fn __share_43_int_struct_std_integral_constant__Bool__true_(
        this: LvalueRef<Self>,
        mut _a0: *mut i32,
        mut _a1: TrueType,
        mut _a2: i64,
    ) {
        let this = this.as_ptr() as *mut std_shared_ptr_intarr3arr_;
    }
    unsafe fn __share_this_44_int(this: LvalueRef<Self>, mut p: *mut i32) {
        let this = this.as_ptr() as *mut std_shared_ptr_intarr3arr_;
        std_shared_ptr_intarr3arr_::__share_43_int_struct_std_integral_constant__Bool__true_(
            LvalueRef::bind(this),
            p,
            TrueType,
            0_i64,
        );
    }
}
impl Destructible for std_shared_ptr_intarr3arr_ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std_shared_ptr_intarr3arr_;
        std___control_block::release((*this).block_);
    }
}
impl std_shared_ptr_Thrower_ {
    pub unsafe fn constructor_3_1(this: *mut Self, mut p: *mut Thrower) {
        (&raw mut (*this).pointer_).write(p);
        (&raw mut (*this).block_).write(std_shared_ptr_Thrower_::__new_block_40_struct_Thrower(
            p, FalseType,
        ));
        std_shared_ptr_Thrower_::__share_this_44_struct_Thrower(LvalueRef::bind(this), p);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(CppRecord)]
pub struct std_shared_ptr_Thrower_ {
    pointer_: *mut Thrower,
    block_: *mut std___control_block,
}
impl std_shared_ptr_Thrower_ {
    unsafe fn __new_block_40_struct_Thrower(
        mut p: *mut Thrower,
        mut _a1: FalseType,
    ) -> *mut std___control_block {
        const _: () = assert!(true, "!is_void<U>::value");;
        const _: () = assert!(
            (::std::mem::size_of::<Thrower>()) > (0_usize),
            "sizeof(U) > 0"
        );;
        match ::libcc2rs::catch::<*mut std___control_block>(&["..."], || unsafe {
            return ::libcc2rs::Flow::Return(base_ptr!(
                {
                    let __p: *mut std___pointer_block_Thrower_ =
                        Box::leak(Box::new(<std___pointer_block_Thrower_>::zero_init()));
                    std___pointer_block_Thrower_::constructor_1(__p, p);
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
                        ::std::mem::drop(Box::from_raw(__p))
                    }
                };
                ::libcc2rs::rethrow();
            }
            _ => unreachable!(),
        };
        panic!("ub: non-void function does not return a value")
    }
    unsafe fn __share_43_struct_Thrower_struct_std_integral_constant__Bool__false_(
        this: LvalueRef<Self>,
        mut _a0: *mut Thrower,
        mut _a1: FalseType,
        mut _a2: i64,
    ) {
        let this = this.as_ptr() as *mut std_shared_ptr_Thrower_;
    }
    unsafe fn __share_this_44_struct_Thrower(this: LvalueRef<Self>, mut p: *mut Thrower) {
        let this = this.as_ptr() as *mut std_shared_ptr_Thrower_;
        std_shared_ptr_Thrower_::__share_43_struct_Thrower_struct_std_integral_constant__Bool__false_ ( LvalueRef::bind(this ) , p , FalseType , 0_i64 , ) ;
    }
}
impl Destructible for std_shared_ptr_Thrower_ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std_shared_ptr_Thrower_;
        std___control_block::release((*this).block_);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord)]
pub struct std_weak_ptr_Tree_ {
    pointer_: *mut Tree_,
    block_: *mut std___control_block,
}
impl std_weak_ptr_Tree_ {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
}
impl Destructible for std_weak_ptr_Tree_ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std_weak_ptr_Tree_;
        std___control_block::release_weak((*this).block_);
    }
}
impl Default for std_weak_ptr_Tree_ {
    fn default() -> Self {
        unsafe {
            std_weak_ptr_Tree_ {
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
pub struct std_weak_ptr_int_ {
    pointer_: *mut i32,
    block_: *mut std___control_block,
}
impl std_weak_ptr_int_ {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
}
impl Destructible for std_weak_ptr_int_ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std_weak_ptr_int_;
        std___control_block::release_weak((*this).block_);
    }
}
impl Default for std_weak_ptr_int_ {
    fn default() -> Self {
        unsafe {
            std_weak_ptr_int_ {
                pointer_: std::ptr::null_mut(),
                block_: std::ptr::null_mut(),
            }
        }
    }
}
impl std_weak_ptr_std_basic_string_char__std_char_traits_char___std_allocator_char___ {
    pub unsafe fn constructor_4_1(
        this: *mut Self,
        other: LvalueRef<
            Const<
                std_shared_ptr_std_basic_string_char__std_char_traits_char___std_allocator_char___,
            >,
        >,
    ) {
        let other =  other.as_ptr() as *const std_shared_ptr_std_basic_string_char__std_char_traits_char___std_allocator_char___  ;
        (&raw mut (*this).pointer_).write((*other).pointer_);
        (&raw mut (*this).block_).write((*other).block_);
        std___control_block::acquire_weak((*this).block_);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord)]
pub struct std_weak_ptr_std_basic_string_char__std_char_traits_char___std_allocator_char___ {
    pointer_: *mut Vec<libc::c_char>,
    block_: *mut std___control_block,
}
impl std_weak_ptr_std_basic_string_char__std_char_traits_char___std_allocator_char___ {
    pub unsafe fn use_count(this: LvalueRef<Const<Self>>) -> i64 {
        let this =  this.as_ptr() as *const std_weak_ptr_std_basic_string_char__std_char_traits_char___std_allocator_char___  ;
        return if ((*this).block_).is_null() {
            0_i64
        } else {
            ::libcc2rs::atomic_load_unsafe(&mut (*(*this).block_).uses as *mut i64)
        };
    }
}
impl Destructible
    for std_weak_ptr_std_basic_string_char__std_char_traits_char___std_allocator_char___
{
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this =  this.as_ptr() as *mut std_weak_ptr_std_basic_string_char__std_char_traits_char___std_allocator_char___  ;
        std___control_block::release_weak((*this).block_);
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
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&std_bad_weak_ptr::__VTABLE_0));
    }
    pub unsafe fn constructor_3(this: *mut Self, _a0: RvalueRef<std_bad_weak_ptr>) {
        let _a0 = _a0.as_ptr() as *mut std_bad_weak_ptr;
        std_exception::constructor_2(&raw mut (*this).__base, LvalueRef::bind(&mut (*_a0).__base));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&std_bad_weak_ptr::__VTABLE_0));
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        std_exception::constructor_1(&raw mut (*this).__base);
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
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
pub struct std___pointer_block_Thrower_ {
    pub __base: std___control_block,
    pointer_: *mut Thrower,
}
impl std___pointer_block_Thrower_ {
    const __VTABLE_0: std___control_block_VTable = std___control_block_VTable {
        __type: TypeInfo::of::<std___pointer_block_Thrower_>(c"St15__pointer_blockI7ThrowerE"),
        __cast: |__this, __type| unsafe {
            let __p = derived_ptr!(__this, std___pointer_block_Thrower_, __base)
                as *mut std___pointer_block_Thrower_;
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<std___pointer_block_Thrower_>() {
                return __p.cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |__this| unsafe {
            let __p = derived_ptr!(__this, std___pointer_block_Thrower_, __base)
                as *mut std___pointer_block_Thrower_;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
            ::std::mem::drop(Box::from_raw(__p));
        },
        __destroy: |__this| unsafe {
            let __p = derived_ptr!(__this, std___pointer_block_Thrower_, __base)
                as *mut std___pointer_block_Thrower_;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        dispose: |__this| unsafe {
            std___pointer_block_Thrower_::dispose(LvalueRef::bind(derived_ptr!(
                __this.as_ptr() as *mut std___control_block,
                std___pointer_block_Thrower_,
                __base
            )
                as *mut std___pointer_block_Thrower_))
        },
        deleter: |__this, __a0| unsafe {
            std___control_block::deleter(
                LvalueRef::bind(__this.as_ptr() as *mut std___control_block),
                __a0,
            )
        },
    };
    pub unsafe fn dispose_virtual(this: LvalueRef<std___pointer_block_Thrower_>) {
        std___control_block::dispose_virtual(LvalueRef::bind(base_ptr!(
            this.as_ptr() as *mut std___pointer_block_Thrower_,
            __base
        ) as *mut std___control_block))
    }
}
impl std___pointer_block_Thrower_ {
    unsafe fn delete_virtual(__p: *mut std___pointer_block_Thrower_) {
        let __p = base_ptr!(__p, __base) as *mut std___control_block;
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl std___pointer_block_Thrower_ {
    unsafe fn destroy_virtual(this: LvalueRef<std___pointer_block_Thrower_>) {
        let __p = this.as_ptr() as *mut std___pointer_block_Thrower_;
        let __p = base_ptr!(__p, __base) as *mut std___control_block;
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl std___pointer_block_Thrower_ {
    pub unsafe fn constructor_1(this: *mut Self, mut p: *mut Thrower) {
        std___control_block::constructor_1(&raw mut (*this).__base);
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
        (&raw mut (*this).__base.__vptr)
            .write(VPtr::new(&std___pointer_block_Thrower_::__VTABLE_0));
        (&raw mut (*this).pointer_).write(p);
    }
    pub unsafe fn dispose(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std___pointer_block_Thrower_;
        {
            let __p = (*this).pointer_;
            if !__p.is_null() {
                ::std::mem::drop(Box::from_raw(__p))
            }
        };
    }
    pub unsafe fn constructor_3(
        this: *mut Self,
        _a0: LvalueRef<Const<std___pointer_block_Thrower_>>,
    ) {
        let _a0 = _a0.as_ptr() as *const std___pointer_block_Thrower_;
        std___control_block::constructor_3(
            &raw mut (*this).__base,
            LvalueRef::bind(&(*_a0).__base),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
        (&raw mut (*this).__base.__vptr)
            .write(VPtr::new(&std___pointer_block_Thrower_::__VTABLE_0));
        (&raw mut (*this).pointer_).write((*_a0).pointer_);
    }
    pub unsafe fn constructor_4(this: *mut Self, _a0: RvalueRef<std___pointer_block_Thrower_>) {
        let _a0 = _a0.as_ptr() as *mut std___pointer_block_Thrower_;
        std___control_block::constructor_3(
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
            .write(VPtr::new(&std___pointer_block_Thrower_::__VTABLE_0));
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
pub struct std___pointer_block_int_ {
    pub __base: std___control_block,
    pointer_: *mut i32,
}
impl std___pointer_block_int_ {
    const __VTABLE_0: std___control_block_VTable = std___control_block_VTable {
        __type: TypeInfo::of::<std___pointer_block_int_>(c"St15__pointer_blockIiE"),
        __cast: |__this, __type| unsafe {
            let __p = derived_ptr!(__this, std___pointer_block_int_, __base)
                as *mut std___pointer_block_int_;
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<std___pointer_block_int_>() {
                return __p.cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |__this| unsafe {
            let __p = derived_ptr!(__this, std___pointer_block_int_, __base)
                as *mut std___pointer_block_int_;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
            ::std::mem::drop(Box::from_raw(__p));
        },
        __destroy: |__this| unsafe {
            let __p = derived_ptr!(__this, std___pointer_block_int_, __base)
                as *mut std___pointer_block_int_;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        dispose: |__this| unsafe {
            std___pointer_block_int_::dispose(LvalueRef::bind(derived_ptr!(
                __this.as_ptr() as *mut std___control_block,
                std___pointer_block_int_,
                __base
            )
                as *mut std___pointer_block_int_))
        },
        deleter: |__this, __a0| unsafe {
            std___control_block::deleter(
                LvalueRef::bind(__this.as_ptr() as *mut std___control_block),
                __a0,
            )
        },
    };
    pub unsafe fn dispose_virtual(this: LvalueRef<std___pointer_block_int_>) {
        std___control_block::dispose_virtual(LvalueRef::bind(base_ptr!(
            this.as_ptr() as *mut std___pointer_block_int_,
            __base
        ) as *mut std___control_block))
    }
}
impl std___pointer_block_int_ {
    unsafe fn delete_virtual(__p: *mut std___pointer_block_int_) {
        let __p = base_ptr!(__p, __base) as *mut std___control_block;
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl std___pointer_block_int_ {
    unsafe fn destroy_virtual(this: LvalueRef<std___pointer_block_int_>) {
        let __p = this.as_ptr() as *mut std___pointer_block_int_;
        let __p = base_ptr!(__p, __base) as *mut std___control_block;
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl std___pointer_block_int_ {
    pub unsafe fn constructor_1(this: *mut Self, mut p: *mut i32) {
        std___control_block::constructor_1(&raw mut (*this).__base);
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&std___pointer_block_int_::__VTABLE_0));
        (&raw mut (*this).pointer_).write(p);
    }
    pub unsafe fn dispose(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std___pointer_block_int_;
        {
            let __p = (*this).pointer_;
            if !__p.is_null() {
                ::std::mem::drop(Box::from_raw(__p))
            }
        };
    }
    pub unsafe fn constructor_3(this: *mut Self, _a0: LvalueRef<Const<std___pointer_block_int_>>) {
        let _a0 = _a0.as_ptr() as *const std___pointer_block_int_;
        std___control_block::constructor_3(
            &raw mut (*this).__base,
            LvalueRef::bind(&(*_a0).__base),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&std___pointer_block_int_::__VTABLE_0));
        (&raw mut (*this).pointer_).write((*_a0).pointer_);
    }
    pub unsafe fn constructor_4(this: *mut Self, _a0: RvalueRef<std___pointer_block_int_>) {
        let _a0 = _a0.as_ptr() as *mut std___pointer_block_int_;
        std___control_block::constructor_3(
            &raw mut (*this).__base,
            LvalueRef::bind(&mut (*_a0).__base),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&std___pointer_block_int_::__VTABLE_0));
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
pub struct std___deleter_block_int_ptr__Count_ {
    pub __base: std___control_block,
    pointer_: *mut i32,
    deleter_: Count,
}
impl std___deleter_block_int_ptr__Count_ {
    const __VTABLE_0: std___control_block_VTable = std___control_block_VTable {
        __type: TypeInfo::of::<std___deleter_block_int_ptr__Count_>(
            c"St15__deleter_blockIPi5CountE",
        ),
        __cast: |__this, __type| unsafe {
            let __p = derived_ptr!(__this, std___deleter_block_int_ptr__Count_, __base)
                as *mut std___deleter_block_int_ptr__Count_;
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<std___deleter_block_int_ptr__Count_>() {
                return __p.cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |__this| unsafe {
            let __p = derived_ptr!(__this, std___deleter_block_int_ptr__Count_, __base)
                as *mut std___deleter_block_int_ptr__Count_;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
            ::std::mem::drop(Box::from_raw(__p));
        },
        __destroy: |__this| unsafe {
            let __p = derived_ptr!(__this, std___deleter_block_int_ptr__Count_, __base)
                as *mut std___deleter_block_int_ptr__Count_;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        dispose: |__this| unsafe {
            std___deleter_block_int_ptr__Count_::dispose(LvalueRef::bind(derived_ptr!(
                __this.as_ptr() as *mut std___control_block,
                std___deleter_block_int_ptr__Count_,
                __base
            )
                as *mut std___deleter_block_int_ptr__Count_))
        },
        deleter: |__this, __a0| unsafe {
            std___deleter_block_int_ptr__Count_::deleter(
                LvalueRef::bind(derived_ptr!(
                    __this.as_ptr() as *mut std___control_block,
                    std___deleter_block_int_ptr__Count_,
                    __base
                )
                    as *mut std___deleter_block_int_ptr__Count_),
                __a0,
            )
        },
    };
    pub unsafe fn dispose_virtual(this: LvalueRef<std___deleter_block_int_ptr__Count_>) {
        std___control_block::dispose_virtual(LvalueRef::bind(base_ptr!(
            this.as_ptr() as *mut std___deleter_block_int_ptr__Count_,
            __base
        ) as *mut std___control_block))
    }
    pub unsafe fn deleter_virtual(
        this: LvalueRef<std___deleter_block_int_ptr__Count_>,
        __a0: LvalueRef<Const<std_type_info>>,
    ) -> *mut ::libc::c_void {
        std___control_block::deleter_virtual(
            LvalueRef::bind(base_ptr!(
                this.as_ptr() as *mut std___deleter_block_int_ptr__Count_,
                __base
            ) as *mut std___control_block),
            __a0,
        )
    }
}
impl std___deleter_block_int_ptr__Count_ {
    unsafe fn delete_virtual(__p: *mut std___deleter_block_int_ptr__Count_) {
        let __p = base_ptr!(__p, __base) as *mut std___control_block;
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl std___deleter_block_int_ptr__Count_ {
    unsafe fn destroy_virtual(this: LvalueRef<std___deleter_block_int_ptr__Count_>) {
        let __p = this.as_ptr() as *mut std___deleter_block_int_ptr__Count_;
        let __p = base_ptr!(__p, __base) as *mut std___control_block;
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl std___deleter_block_int_ptr__Count_ {
    pub unsafe fn constructor_1(this: *mut Self, mut p: *mut i32, deleter: LvalueRef<Count>) {
        let deleter = deleter.as_ptr() as *mut Count;
        std___control_block::constructor_1(&raw mut (*this).__base);
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
        (&raw mut (*this).__base.__vptr)
            .write(VPtr::new(&std___deleter_block_int_ptr__Count_::__VTABLE_0));
        (&raw mut (*this).pointer_).write(p);
        (&raw mut (*this).deleter_).write(*deleter);
    }
    pub unsafe fn dispose(this: LvalueRef<Self>) {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.as_ptr() as *mut std___deleter_block_int_ptr__Count_;
        {
            let _p: *mut i32 = (*this).pointer_;
            Count::operator_call_1_int(LvalueRef::bind(&raw const (*this).deleter_), _p)
        };
    }
    pub unsafe fn deleter(
        this: LvalueRef<Self>,
        type_: LvalueRef<Const<std_type_info>>,
    ) -> *mut ::libc::c_void {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.as_ptr() as *mut std___deleter_block_int_ptr__Count_;
        let type_ = type_.as_ptr() as *const std_type_info;
        return if std_type_info::operator_eq(
            LvalueRef::bind(&raw const (*type_)),
            LvalueRef::bind((type_info_of_35(c"5Count".as_ptr())).as_ptr() as *const std_type_info),
        ) {
            (&mut (*this).deleter_) as *mut _ as *mut ::libc::c_void
        } else {
            std::ptr::null_mut()
        };
    }
    pub unsafe fn constructor_3(
        this: *mut Self,
        _a0: LvalueRef<Const<std___deleter_block_int_ptr__Count_>>,
    ) {
        let _a0 = _a0.as_ptr() as *const std___deleter_block_int_ptr__Count_;
        std___control_block::constructor_3(
            &raw mut (*this).__base,
            LvalueRef::bind(&(*_a0).__base),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
        (&raw mut (*this).__base.__vptr)
            .write(VPtr::new(&std___deleter_block_int_ptr__Count_::__VTABLE_0));
        (&raw mut (*this).pointer_).write((*_a0).pointer_);
        (&raw mut (*this).deleter_).write((*_a0).deleter_);
    }
    pub unsafe fn constructor_4(
        this: *mut Self,
        _a0: RvalueRef<std___deleter_block_int_ptr__Count_>,
    ) {
        let _a0 = _a0.as_ptr() as *mut std___deleter_block_int_ptr__Count_;
        std___control_block::constructor_3(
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
            .write(VPtr::new(&std___deleter_block_int_ptr__Count_::__VTABLE_0));
        (&raw mut (*this).pointer_).write((*_a0).pointer_);
        (&raw mut (*this).deleter_).write((*_a0).deleter_);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[virtual_delete]
#[memberwise(copy_assign, move_assign)]
pub struct std___deleter_block_int_ptr__std_reference_wrapper_Count__ {
    pub __base: std___control_block,
    pointer_: *mut i32,
    deleter_: *mut Count,
}
impl std___deleter_block_int_ptr__std_reference_wrapper_Count__ {
    const __VTABLE_0: std___control_block_VTable = std___control_block_VTable {
        __type: TypeInfo::of::<std___deleter_block_int_ptr__std_reference_wrapper_Count__>(
            c"St15__deleter_blockIPiSt17reference_wrapperI5CountEE",
        ),
        __cast: |__this, __type| unsafe {
            let __p = derived_ptr!(
                __this,
                std___deleter_block_int_ptr__std_reference_wrapper_Count__,
                __base
            )
                as *mut std___deleter_block_int_ptr__std_reference_wrapper_Count__;
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type
                == ::std::any::TypeId::of::<
                    std___deleter_block_int_ptr__std_reference_wrapper_Count__,
                >()
            {
                return __p.cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |__this| unsafe {
            let __p = derived_ptr!(
                __this,
                std___deleter_block_int_ptr__std_reference_wrapper_Count__,
                __base
            )
                as *mut std___deleter_block_int_ptr__std_reference_wrapper_Count__;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
            ::std::mem::drop(Box::from_raw(__p));
        },
        __destroy: |__this| unsafe {
            let __p = derived_ptr!(
                __this,
                std___deleter_block_int_ptr__std_reference_wrapper_Count__,
                __base
            )
                as *mut std___deleter_block_int_ptr__std_reference_wrapper_Count__;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        dispose: |__this| unsafe {
            std___deleter_block_int_ptr__std_reference_wrapper_Count__::dispose(LvalueRef::bind(
                derived_ptr!(
                    __this.as_ptr() as *mut std___control_block,
                    std___deleter_block_int_ptr__std_reference_wrapper_Count__,
                    __base
                )
                    as *mut std___deleter_block_int_ptr__std_reference_wrapper_Count__,
            ))
        },
        deleter: |__this, __a0| unsafe {
            std___deleter_block_int_ptr__std_reference_wrapper_Count__::deleter(
                LvalueRef::bind(derived_ptr!(
                    __this.as_ptr() as *mut std___control_block,
                    std___deleter_block_int_ptr__std_reference_wrapper_Count__,
                    __base
                )
                    as *mut std___deleter_block_int_ptr__std_reference_wrapper_Count__),
                __a0,
            )
        },
    };
    pub unsafe fn dispose_virtual(
        this: LvalueRef<std___deleter_block_int_ptr__std_reference_wrapper_Count__>,
    ) {
        std___control_block::dispose_virtual(LvalueRef::bind(base_ptr!(
            this.as_ptr() as *mut std___deleter_block_int_ptr__std_reference_wrapper_Count__,
            __base
        ) as *mut std___control_block))
    }
    pub unsafe fn deleter_virtual(
        this: LvalueRef<std___deleter_block_int_ptr__std_reference_wrapper_Count__>,
        __a0: LvalueRef<Const<std_type_info>>,
    ) -> *mut ::libc::c_void {
        std___control_block::deleter_virtual(
            LvalueRef::bind(base_ptr!(
                this.as_ptr() as *mut std___deleter_block_int_ptr__std_reference_wrapper_Count__,
                __base
            ) as *mut std___control_block),
            __a0,
        )
    }
}
impl std___deleter_block_int_ptr__std_reference_wrapper_Count__ {
    unsafe fn delete_virtual(__p: *mut std___deleter_block_int_ptr__std_reference_wrapper_Count__) {
        let __p = base_ptr!(__p, __base) as *mut std___control_block;
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl std___deleter_block_int_ptr__std_reference_wrapper_Count__ {
    unsafe fn destroy_virtual(
        this: LvalueRef<std___deleter_block_int_ptr__std_reference_wrapper_Count__>,
    ) {
        let __p = this.as_ptr() as *mut std___deleter_block_int_ptr__std_reference_wrapper_Count__;
        let __p = base_ptr!(__p, __base) as *mut std___control_block;
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl std___deleter_block_int_ptr__std_reference_wrapper_Count__ {
    pub unsafe fn constructor_1(this: *mut Self, mut p: *mut i32, deleter: LvalueRef<*mut Count>) {
        let deleter = deleter.as_ptr() as *mut *mut Count;
        std___control_block::constructor_1(&raw mut (*this).__base);
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
        (&raw mut (*this).__base.__vptr).write(VPtr::new(
            &std___deleter_block_int_ptr__std_reference_wrapper_Count__::__VTABLE_0,
        ));
        (&raw mut (*this).pointer_).write(p);
        (&raw mut (*this).deleter_).write(*deleter);
    }
    pub unsafe fn dispose(this: LvalueRef<Self>) {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.as_ptr() as *mut std___deleter_block_int_ptr__std_reference_wrapper_Count__;
        {
            let _wrapper: *const *mut Count = &(*this).deleter_;
            let _args: *mut *mut i32 = &mut (*this).pointer_;
            reference_wrapper_operator_Call_36(LvalueRef::bind(_wrapper), LvalueRef::bind(_args))
        };
    }
    pub unsafe fn deleter(
        this: LvalueRef<Self>,
        type_: LvalueRef<Const<std_type_info>>,
    ) -> *mut ::libc::c_void {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.as_ptr() as *mut std___deleter_block_int_ptr__std_reference_wrapper_Count__;
        let type_ = type_.as_ptr() as *const std_type_info;
        return if std_type_info::operator_eq(
            LvalueRef::bind(&raw const (*type_)),
            LvalueRef::bind(
                (type_info_of_35(c"St17reference_wrapperI5CountE".as_ptr())).as_ptr()
                    as *const std_type_info,
            ),
        ) {
            (&mut (*this).deleter_) as *mut _ as *mut ::libc::c_void
        } else {
            std::ptr::null_mut()
        };
    }
    pub unsafe fn constructor_3(
        this: *mut Self,
        _a0: LvalueRef<Const<std___deleter_block_int_ptr__std_reference_wrapper_Count__>>,
    ) {
        let _a0 = _a0.as_ptr() as *const std___deleter_block_int_ptr__std_reference_wrapper_Count__;
        std___control_block::constructor_3(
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
            &std___deleter_block_int_ptr__std_reference_wrapper_Count__::__VTABLE_0,
        ));
        (&raw mut (*this).pointer_).write((*_a0).pointer_);
        (&raw mut (*this).deleter_).write((*_a0).deleter_);
    }
    pub unsafe fn constructor_4(
        this: *mut Self,
        _a0: RvalueRef<std___deleter_block_int_ptr__std_reference_wrapper_Count__>,
    ) {
        let _a0 = _a0.as_ptr() as *mut std___deleter_block_int_ptr__std_reference_wrapper_Count__;
        std___control_block::constructor_3(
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
            &std___deleter_block_int_ptr__std_reference_wrapper_Count__::__VTABLE_0,
        ));
        (&raw mut (*this).pointer_).write((*_a0).pointer_);
        (&raw mut (*this).deleter_).write((*_a0).deleter_);
    }
}
pub unsafe fn __destroy_shared_37(
    allocator: LvalueRef<Alloc_std_basic_string_char__std_char_traits_char___std_allocator_char___>,
    mut p: *mut Vec<libc::c_char>,
) {
    let _noexcept = ::libcc2rs::NoExcept::new();
    let allocator = allocator.as_ptr()
        as *mut Alloc_std_basic_string_char__std_char_traits_char___std_allocator_char___;
    {
        {
            allocator_traits_destroy_38(LvalueRef::bind(allocator), p);
        }
    }
}
pub unsafe fn __destroy_shared_39(allocator: LvalueRef<CxxAllocator<i32>>, mut p: *mut i32) {
    let _noexcept = ::libcc2rs::NoExcept::new();
    let allocator = allocator.as_ptr() as *mut CxxAllocator<i32>;
    {
        {
            allocator_traits_destroy_40(LvalueRef::bind(allocator), p);
        }
    }
}
pub unsafe fn __construct_shared_41(
    allocator: LvalueRef<CxxAllocator<i32>>,
    mut p: *mut i32,
    args: LvalueRef<Const<i32>>,
) {
    let allocator = allocator.as_ptr() as *mut CxxAllocator<i32>;
    let args = args.as_ptr() as *const i32;
    {
        allocator_traits_construct_42(LvalueRef::bind(allocator), p, LvalueRef::bind(args));
    }
}
pub unsafe fn __construct_shared_43(allocator: LvalueRef<CxxAllocator<i32>>, mut p: *mut i32) {
    let allocator = allocator.as_ptr() as *mut CxxAllocator<i32>;
    {
        allocator_traits_construct_44(LvalueRef::bind(allocator), p);
    }
}
impl std___allocated_block_std_basic_string_char__std_char_traits_char___std_allocator_char____Alloc_std_basic_string_char__std_char_traits_char___std_allocator_char_____std___value_initialize_ { pub unsafe fn constructor_2_1(this: *mut Self, mut _a0: TrueType , allocator: LvalueRef<Const<Alloc_std_basic_string_char__std_char_traits_char___std_allocator_char___ >>, args_2: RvalueRef<i32 >, args_3: RvalueRef<libc::c_char >, ) { let allocator =  allocator.as_ptr() as *const Alloc_std_basic_string_char__std_char_traits_char___std_allocator_char___  ; let args_2 =  args_2.as_ptr() as *mut i32  ; let args_3 =  args_3.as_ptr() as *mut libc::c_char  ; std___control_block::constructor_1(&raw mut (*this).__base) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
 } }); (&raw mut (*this).__base.__vptr).write(VPtr::new(&std___allocated_block_std_basic_string_char__std_char_traits_char___std_allocator_char____Alloc_std_basic_string_char__std_char_traits_char___std_allocator_char_____std___value_initialize_::__VTABLE_0)); (&raw mut (*this).allocator_).write(  * allocator   ); (&raw mut (*this).pointer_).write(allocator_traits_allocate_45 ( LvalueRef ::bind ( & mut ( * this ) . allocator_ ) , 1_usize , ) ); (&raw mut (*this).size_).write(0_usize ); (&raw mut (*this).capacity_).write(1_usize ); match ::libcc2rs::catch::<()>(&["...", ], || unsafe {   { let _allocator: *mut Alloc_std_basic_string_char__std_char_traits_char___std_allocator_char___  = & mut ( * this ) . allocator_ ; let _object: *mut Vec<libc::c_char>  = std___allocated_block_std_basic_string_char__std_char_traits_char___std_allocator_char____Alloc_std_basic_string_char__std_char_traits_char___std_allocator_char_____std___value_initialize_::get ( LvalueRef::bind(( this ) .cast_const() ) , ) ; allocator_traits_construct_46 ( LvalueRef ::bind ( _allocator ) , _object , RvalueRef ::bind ( args_2 ) , RvalueRef ::bind ( args_3 ) , ) }   ;
( * this ) . size_ = 1_usize ;
; ::libcc2rs::Flow::Next }) { Ok(::libcc2rs::Flow::Next) => {} Err(__caught) => { { std___allocated_block_std_basic_string_char__std_char_traits_char___std_allocator_char____Alloc_std_basic_string_char__std_char_traits_char___std_allocator_char_____std___value_initialize_::clear ( LvalueRef::bind(this ) , ) ;
::libcc2rs::rethrow() ;
} } _ => unreachable!(), } ;
} }
static mut units_47: std::cell::LazyCell<usize> = std::cell::LazyCell::new(|| unsafe {
    (::std::mem::size_of::<Vec<libc::c_char>>() as usize)
        .wrapping_div(::std::mem::size_of::<Vec<libc::c_char>>() as usize)
});
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[virtual_delete]
#[memberwise(copy_assign, move_assign)]
pub struct std___allocated_block_std_basic_string_char__std_char_traits_char___std_allocator_char____Alloc_std_basic_string_char__std_char_traits_char___std_allocator_char_____std___value_initialize_
{
    pub __base: std___control_block,
    allocator_: Alloc_std_basic_string_char__std_char_traits_char___std_allocator_char___,
    pointer_: *mut Vec<libc::c_char>,
    size_: usize,
    capacity_: usize,
}
impl std___allocated_block_std_basic_string_char__std_char_traits_char___std_allocator_char____Alloc_std_basic_string_char__std_char_traits_char___std_allocator_char_____std___value_initialize_ { const __VTABLE_0: std___control_block_VTable = std___control_block_VTable {__type: TypeInfo::of::<std___allocated_block_std_basic_string_char__std_char_traits_char___std_allocator_char____Alloc_std_basic_string_char__std_char_traits_char___std_allocator_char_____std___value_initialize_>(c"St17__allocated_blockINSt7__cxx1112basic_stringIcSt11char_traitsIcESaIcEEE5AllocIS5_ESt18__value_initializeE"),__cast: |__this, __type| unsafe { let __p =  derived_ptr!(__this, std___allocated_block_std_basic_string_char__std_char_traits_char___std_allocator_char____Alloc_std_basic_string_char__std_char_traits_char___std_allocator_char_____std___value_initialize_, __base) as *mut std___allocated_block_std_basic_string_char__std_char_traits_char___std_allocator_char____Alloc_std_basic_string_char__std_char_traits_char___std_allocator_char_____std___value_initialize_  ; if __type == ::std::any::TypeId::of::<()>() { return __p.cast(); }if __type == ::std::any::TypeId::of::<std___allocated_block_std_basic_string_char__std_char_traits_char___std_allocator_char____Alloc_std_basic_string_char__std_char_traits_char___std_allocator_char_____std___value_initialize_>() { return __p.cast(); } ::core::ptr::null_mut() },__delete: |__this| unsafe { let __p =  derived_ptr!(__this, std___allocated_block_std_basic_string_char__std_char_traits_char___std_allocator_char____Alloc_std_basic_string_char__std_char_traits_char___std_allocator_char_____std___value_initialize_, __base) as *mut std___allocated_block_std_basic_string_char__std_char_traits_char___std_allocator_char____Alloc_std_basic_string_char__std_char_traits_char___std_allocator_char_____std___value_initialize_  ; Destructible::destroy(ReferenceBinding::bind_lvalue(__p)); ::std::mem::drop(Box::from_raw(__p)); },__destroy: |__this| unsafe { let __p =  derived_ptr!(__this, std___allocated_block_std_basic_string_char__std_char_traits_char___std_allocator_char____Alloc_std_basic_string_char__std_char_traits_char___std_allocator_char_____std___value_initialize_, __base) as *mut std___allocated_block_std_basic_string_char__std_char_traits_char___std_allocator_char____Alloc_std_basic_string_char__std_char_traits_char___std_allocator_char_____std___value_initialize_  ; Destructible::destroy(ReferenceBinding::bind_lvalue(__p)) },dispose: |__this, | unsafe { std___allocated_block_std_basic_string_char__std_char_traits_char___std_allocator_char____Alloc_std_basic_string_char__std_char_traits_char___std_allocator_char_____std___value_initialize_::dispose(LvalueRef::bind( derived_ptr!( __this.as_ptr() as *mut std___control_block  , std___allocated_block_std_basic_string_char__std_char_traits_char___std_allocator_char____Alloc_std_basic_string_char__std_char_traits_char___std_allocator_char_____std___value_initialize_, __base) as *mut std___allocated_block_std_basic_string_char__std_char_traits_char___std_allocator_char____Alloc_std_basic_string_char__std_char_traits_char___std_allocator_char_____std___value_initialize_  ), ) },deleter: |__this, __a0,| unsafe { std___control_block::deleter(LvalueRef::bind( __this.as_ptr() as *mut std___control_block  ), __a0,) },}; pub unsafe fn dispose_virtual(this: LvalueRef<std___allocated_block_std_basic_string_char__std_char_traits_char___std_allocator_char____Alloc_std_basic_string_char__std_char_traits_char___std_allocator_char_____std___value_initialize_>, ) { std___control_block::dispose_virtual(LvalueRef::bind( base_ptr!( this.as_ptr() as *mut std___allocated_block_std_basic_string_char__std_char_traits_char___std_allocator_char____Alloc_std_basic_string_char__std_char_traits_char___std_allocator_char_____std___value_initialize_  , __base) as *mut std___control_block  ), ) } }
impl std___allocated_block_std_basic_string_char__std_char_traits_char___std_allocator_char____Alloc_std_basic_string_char__std_char_traits_char___std_allocator_char_____std___value_initialize_ { unsafe fn delete_virtual(__p: *mut std___allocated_block_std_basic_string_char__std_char_traits_char___std_allocator_char____Alloc_std_basic_string_char__std_char_traits_char___std_allocator_char_____std___value_initialize_ ) { let __p =  base_ptr!(__p, __base) as *mut std___control_block  ; let __f = (*__p).__vptr.get().__delete; __f(__p); } }
impl std___allocated_block_std_basic_string_char__std_char_traits_char___std_allocator_char____Alloc_std_basic_string_char__std_char_traits_char___std_allocator_char_____std___value_initialize_ { unsafe fn destroy_virtual(this: LvalueRef<std___allocated_block_std_basic_string_char__std_char_traits_char___std_allocator_char____Alloc_std_basic_string_char__std_char_traits_char___std_allocator_char_____std___value_initialize_>) { let __p =  this.as_ptr() as *mut std___allocated_block_std_basic_string_char__std_char_traits_char___std_allocator_char____Alloc_std_basic_string_char__std_char_traits_char___std_allocator_char_____std___value_initialize_  ; let __p =  base_ptr!(__p, __base) as *mut std___control_block  ; let __f = (*__p).__vptr.get().__destroy; __f(__p); } }
impl std___allocated_block_std_basic_string_char__std_char_traits_char___std_allocator_char____Alloc_std_basic_string_char__std_char_traits_char___std_allocator_char_____std___value_initialize_ { pub unsafe fn dispose ( this: LvalueRef<Self> , ) { let this =  this.as_ptr() as *mut std___allocated_block_std_basic_string_char__std_char_traits_char___std_allocator_char____Alloc_std_basic_string_char__std_char_traits_char___std_allocator_char_____std___value_initialize_  ; std___allocated_block_std_basic_string_char__std_char_traits_char___std_allocator_char____Alloc_std_basic_string_char__std_char_traits_char___std_allocator_char_____std___value_initialize_::clear ( LvalueRef::bind(this ) , ) ;
} pub unsafe fn get ( this: LvalueRef<Const<Self>> , ) -> *mut Vec<libc::c_char> { let this =  this.as_ptr() as *const std___allocated_block_std_basic_string_char__std_char_traits_char___std_allocator_char____Alloc_std_basic_string_char__std_char_traits_char___std_allocator_char_____std___value_initialize_  ; { return std___allocated_block_std_basic_string_char__std_char_traits_char___std_allocator_char____Alloc_std_basic_string_char__std_char_traits_char___std_allocator_char_____std___value_initialize_::__address_5_class_std_basic_string_char_ ( ( * this ) . pointer_ , ) ;
} panic!("ub: non-void function does not return a value") } unsafe fn clear ( this: LvalueRef<Self> , ) { let _noexcept = ::libcc2rs::NoExcept::new(); let this =  this.as_ptr() as *mut std___allocated_block_std_basic_string_char__std_char_traits_char___std_allocator_char____Alloc_std_basic_string_char__std_char_traits_char___std_allocator_char_____std___value_initialize_  ; 'loop_: while   ( ( * this ) . size_ ) > ( 0_usize )   { ( * this ) . size_ .prefix_dec() ;
  { let _allocator: *mut Alloc_std_basic_string_char__std_char_traits_char___std_allocator_char___  = & mut ( * this ) . allocator_ ; let _p: *mut Vec<libc::c_char>  = std___allocated_block_std_basic_string_char__std_char_traits_char___std_allocator_char____Alloc_std_basic_string_char__std_char_traits_char___std_allocator_char_____std___value_initialize_::get ( LvalueRef::bind(( this ) .cast_const() ) , ) . offset ( ( ( * this ) . size_ ) as isize ) ; __destroy_shared_37 ( LvalueRef ::bind ( _allocator ) , _p , ) }   ;
} ( { let _allocator: *mut Alloc_std_basic_string_char__std_char_traits_char___std_allocator_char___  = & mut ( * this ) . allocator_ ; let _pointer: *mut Vec<libc::c_char>  = ( * this ) . pointer_ ; let _size: usize  = ( ( * this ) . capacity_ ) . wrapping_mul (  1 as usize   ) ; allocator_traits_deallocate_48 ( LvalueRef ::bind ( _allocator ) , _pointer , _size , ) } ) ;
} pub unsafe fn constructor_4(this: *mut Self, _a0: LvalueRef<Const<std___allocated_block_std_basic_string_char__std_char_traits_char___std_allocator_char____Alloc_std_basic_string_char__std_char_traits_char___std_allocator_char_____std___value_initialize_ >>, ) { let _a0 =  _a0.as_ptr() as *const std___allocated_block_std_basic_string_char__std_char_traits_char___std_allocator_char____Alloc_std_basic_string_char__std_char_traits_char___std_allocator_char_____std___value_initialize_  ; std___control_block::constructor_3(&raw mut (*this).__base, LvalueRef::bind(& ( * _a0 ) . __base )) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
 } }); (&raw mut (*this).__base.__vptr).write(VPtr::new(&std___allocated_block_std_basic_string_char__std_char_traits_char___std_allocator_char____Alloc_std_basic_string_char__std_char_traits_char___std_allocator_char_____std___value_initialize_::__VTABLE_0)); (&raw mut (*this).allocator_).write(( * _a0 ) . allocator_ ); (&raw mut (*this).pointer_).write(( * _a0 ) . pointer_ ); (&raw mut (*this).size_).write(( * _a0 ) . size_ ); (&raw mut (*this).capacity_).write(( * _a0 ) . capacity_ ); } pub unsafe fn constructor_5(this: *mut Self, _a0: RvalueRef<std___allocated_block_std_basic_string_char__std_char_traits_char___std_allocator_char____Alloc_std_basic_string_char__std_char_traits_char___std_allocator_char_____std___value_initialize_ >, ) { let _a0 =  _a0.as_ptr() as *mut std___allocated_block_std_basic_string_char__std_char_traits_char___std_allocator_char____Alloc_std_basic_string_char__std_char_traits_char___std_allocator_char_____std___value_initialize_  ; std___control_block::constructor_3(&raw mut (*this).__base, LvalueRef::bind(& mut ( * _a0 ) . __base )) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
 } }); (&raw mut (*this).__base.__vptr).write(VPtr::new(&std___allocated_block_std_basic_string_char__std_char_traits_char___std_allocator_char____Alloc_std_basic_string_char__std_char_traits_char___std_allocator_char_____std___value_initialize_::__VTABLE_0)); (&raw mut (*this).allocator_).write(( * _a0 ) . allocator_ ); (&raw mut (*this).pointer_).write(( * _a0 ) . pointer_ ); (&raw mut (*this).size_).write(( * _a0 ) . size_ ); (&raw mut (*this).capacity_).write(( * _a0 ) . capacity_ ); } unsafe fn __address_5_class_std_basic_string_char_ ( mut pointer : *mut Vec<libc::c_char> , ) -> *mut Vec<libc::c_char> { return pointer ;
} }
impl std___allocated_block_int__std_allocator_int___std___value_initialize_ {
    pub unsafe fn constructor_1_1(
        this: *mut Self,
        allocator: LvalueRef<Const<CxxAllocator<i32>>>,
        mut size: usize,
        args: LvalueRef<Const<i32>>,
    ) {
        let allocator = allocator.as_ptr() as *const CxxAllocator<i32>;
        let args = args.as_ptr() as *const i32;
        std___control_block::constructor_1(&raw mut (*this).__base);
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
        (&raw mut (*this).__base.__vptr).write(VPtr::new(
            &std___allocated_block_int__std_allocator_int___std___value_initialize_::__VTABLE_0,
        ));
        (&raw mut (*this).allocator_).write(Default::default());
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).allocator_));
            }
        });
        (&raw mut (*this).pointer_).write(allocator_traits_allocate_49(
            LvalueRef::bind(&mut (*this).allocator_),
            (size).wrapping_mul(1 as usize),
        ));
        (&raw mut (*this).size_).write(0_usize);
        (&raw mut (*this).capacity_).write(size);
        match ::libcc2rs::catch::<()>(&["..."], || unsafe {
            'loop_: while ((*this).size_) < (size) {
                'for_body: {
                    {
                        let _allocator: *mut CxxAllocator<i32> = &mut (*this).allocator_;
                        let _p: *mut i32  = std___allocated_block_int__std_allocator_int___std___value_initialize_::get ( LvalueRef::bind(( this ) .cast_const() ) , ) . offset ( ( ( * this ) . size_ ) as isize ) ;
                        __construct_shared_41(
                            LvalueRef::bind(_allocator),
                            _p,
                            LvalueRef::bind(args),
                        )
                    };
                }
                (*this).size_.prefix_inc();
            }
            ::libcc2rs::Flow::Next
        }) {
            Ok(::libcc2rs::Flow::Next) => {}
            Err(__caught) => {
                std___allocated_block_int__std_allocator_int___std___value_initialize_::clear(
                    LvalueRef::bind(this),
                );
                ::libcc2rs::rethrow();
            }
            _ => unreachable!(),
        };
    }
}
impl std___allocated_block_int__std_allocator_int___std___value_initialize_ {
    pub unsafe fn constructor_1_2(
        this: *mut Self,
        allocator: LvalueRef<Const<CxxAllocator<i32>>>,
        mut size: usize,
    ) {
        let allocator = allocator.as_ptr() as *const CxxAllocator<i32>;
        std___control_block::constructor_1(&raw mut (*this).__base);
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
        (&raw mut (*this).__base.__vptr).write(VPtr::new(
            &std___allocated_block_int__std_allocator_int___std___value_initialize_::__VTABLE_0,
        ));
        (&raw mut (*this).allocator_).write(Default::default());
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).allocator_));
            }
        });
        (&raw mut (*this).pointer_).write(allocator_traits_allocate_49(
            LvalueRef::bind(&mut (*this).allocator_),
            (size).wrapping_mul(1 as usize),
        ));
        (&raw mut (*this).size_).write(0_usize);
        (&raw mut (*this).capacity_).write(size);
        match ::libcc2rs::catch::<()>(&["..."], || unsafe {
            'loop_: while ((*this).size_) < (size) {
                'for_body: {
                    {
                        let _allocator: *mut CxxAllocator<i32> = &mut (*this).allocator_;
                        let _p: *mut i32  = std___allocated_block_int__std_allocator_int___std___value_initialize_::get ( LvalueRef::bind(( this ) .cast_const() ) , ) . offset ( ( ( * this ) . size_ ) as isize ) ;
                        __construct_shared_43(LvalueRef::bind(_allocator), _p)
                    };
                }
                (*this).size_.prefix_inc();
            }
            ::libcc2rs::Flow::Next
        }) {
            Ok(::libcc2rs::Flow::Next) => {}
            Err(__caught) => {
                std___allocated_block_int__std_allocator_int___std___value_initialize_::clear(
                    LvalueRef::bind(this),
                );
                ::libcc2rs::rethrow();
            }
            _ => unreachable!(),
        };
    }
}
static mut units_50: std::cell::LazyCell<usize> = std::cell::LazyCell::new(|| unsafe {
    (::std::mem::size_of::<i32>() as usize).wrapping_div(::std::mem::size_of::<i32>() as usize)
});
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[virtual_delete]
#[memberwise(copy_assign, move_assign)]
pub struct std___allocated_block_int__std_allocator_int___std___value_initialize_ {
    pub __base: std___control_block,
    allocator_: CxxAllocator<i32>,
    pointer_: *mut i32,
    size_: usize,
    capacity_: usize,
}
impl std___allocated_block_int__std_allocator_int___std___value_initialize_ {
    const __VTABLE_0: std___control_block_VTable = std___control_block_VTable {
        __type: TypeInfo::of::<
            std___allocated_block_int__std_allocator_int___std___value_initialize_,
        >(c"St17__allocated_blockIiSaIiESt18__value_initializeE"),
        __cast: |__this, __type| unsafe {
            let __p = derived_ptr!(
                __this,
                std___allocated_block_int__std_allocator_int___std___value_initialize_,
                __base
            )
                as *mut std___allocated_block_int__std_allocator_int___std___value_initialize_;
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type
                == ::std::any::TypeId::of::<
                    std___allocated_block_int__std_allocator_int___std___value_initialize_,
                >()
            {
                return __p.cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |__this| unsafe {
            let __p = derived_ptr!(
                __this,
                std___allocated_block_int__std_allocator_int___std___value_initialize_,
                __base
            )
                as *mut std___allocated_block_int__std_allocator_int___std___value_initialize_;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
            ::std::mem::drop(Box::from_raw(__p));
        },
        __destroy: |__this| unsafe {
            let __p = derived_ptr!(
                __this,
                std___allocated_block_int__std_allocator_int___std___value_initialize_,
                __base
            )
                as *mut std___allocated_block_int__std_allocator_int___std___value_initialize_;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        dispose: |__this| unsafe {
            std___allocated_block_int__std_allocator_int___std___value_initialize_::dispose(LvalueRef::bind( derived_ptr!( __this.as_ptr() as *mut std___control_block  , std___allocated_block_int__std_allocator_int___std___value_initialize_, __base) as *mut std___allocated_block_int__std_allocator_int___std___value_initialize_  ), )
        },
        deleter: |__this, __a0| unsafe {
            std___control_block::deleter(
                LvalueRef::bind(__this.as_ptr() as *mut std___control_block),
                __a0,
            )
        },
    };
    pub unsafe fn dispose_virtual(
        this: LvalueRef<std___allocated_block_int__std_allocator_int___std___value_initialize_>,
    ) {
        std___control_block::dispose_virtual(LvalueRef::bind(base_ptr!(
            this.as_ptr()
                as *mut std___allocated_block_int__std_allocator_int___std___value_initialize_,
            __base
        ) as *mut std___control_block))
    }
}
impl std___allocated_block_int__std_allocator_int___std___value_initialize_ {
    unsafe fn delete_virtual(
        __p: *mut std___allocated_block_int__std_allocator_int___std___value_initialize_,
    ) {
        let __p = base_ptr!(__p, __base) as *mut std___control_block;
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl std___allocated_block_int__std_allocator_int___std___value_initialize_ {
    unsafe fn destroy_virtual(
        this: LvalueRef<std___allocated_block_int__std_allocator_int___std___value_initialize_>,
    ) {
        let __p = this.as_ptr()
            as *mut std___allocated_block_int__std_allocator_int___std___value_initialize_;
        let __p = base_ptr!(__p, __base) as *mut std___control_block;
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl std___allocated_block_int__std_allocator_int___std___value_initialize_ {
    pub unsafe fn dispose(this: LvalueRef<Self>) {
        let this = this.as_ptr()
            as *mut std___allocated_block_int__std_allocator_int___std___value_initialize_;
        std___allocated_block_int__std_allocator_int___std___value_initialize_::clear(
            LvalueRef::bind(this),
        );
    }
    pub unsafe fn get(this: LvalueRef<Const<Self>>) -> *mut i32 {
        let this = this.as_ptr()
            as *const std___allocated_block_int__std_allocator_int___std___value_initialize_;
        {
            return std___allocated_block_int__std_allocator_int___std___value_initialize_::__address_5_int ( ( * this ) . pointer_ , ) ;
        }
        panic!("ub: non-void function does not return a value")
    }
    unsafe fn clear(this: LvalueRef<Self>) {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.as_ptr()
            as *mut std___allocated_block_int__std_allocator_int___std___value_initialize_;
        'loop_: while ((*this).size_) > (0_usize) {
            (*this).size_.prefix_dec();
            {
                let _allocator: *mut CxxAllocator<i32> = &mut (*this).allocator_;
                let _p: *mut i32 =
                    std___allocated_block_int__std_allocator_int___std___value_initialize_::get(
                        LvalueRef::bind((this).cast_const()),
                    )
                    .offset(((*this).size_) as isize);
                __destroy_shared_39(LvalueRef::bind(_allocator), _p)
            };
        }
        ({
            let _allocator: *mut CxxAllocator<i32> = &mut (*this).allocator_;
            let _pointer: *mut i32 = (*this).pointer_;
            let _size: usize = ((*this).capacity_).wrapping_mul(1 as usize);
            allocator_traits_deallocate_51(LvalueRef::bind(_allocator), _pointer, _size)
        });
    }
    pub unsafe fn constructor_4(
        this: *mut Self,
        _a0: LvalueRef<
            Const<std___allocated_block_int__std_allocator_int___std___value_initialize_>,
        >,
    ) {
        let _a0 = _a0.as_ptr()
            as *const std___allocated_block_int__std_allocator_int___std___value_initialize_;
        std___control_block::constructor_3(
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
            &std___allocated_block_int__std_allocator_int___std___value_initialize_::__VTABLE_0,
        ));
        (&raw mut (*this).allocator_).write(Default::default());
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).allocator_));
            }
        });
        (&raw mut (*this).pointer_).write((*_a0).pointer_);
        (&raw mut (*this).size_).write((*_a0).size_);
        (&raw mut (*this).capacity_).write((*_a0).capacity_);
    }
    pub unsafe fn constructor_5(
        this: *mut Self,
        _a0: RvalueRef<std___allocated_block_int__std_allocator_int___std___value_initialize_>,
    ) {
        let _a0 = _a0.as_ptr()
            as *mut std___allocated_block_int__std_allocator_int___std___value_initialize_;
        std___control_block::constructor_3(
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
            &std___allocated_block_int__std_allocator_int___std___value_initialize_::__VTABLE_0,
        ));
        (&raw mut (*this).allocator_).write(Default::default());
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).allocator_));
            }
        });
        (&raw mut (*this).pointer_).write((*_a0).pointer_);
        (&raw mut (*this).size_).write((*_a0).size_);
        (&raw mut (*this).capacity_).write((*_a0).capacity_);
    }
    unsafe fn __address_5_int(mut pointer: *mut i32) -> *mut i32 {
        return pointer;
    }
}
impl std_shared_ptr_int_ {}
impl std_shared_ptr_int_ {}
impl std_shared_ptr_int_ {}
impl std_shared_ptr_int_ {}
impl std_shared_ptr_int_ {}
impl std_shared_ptr_int_ {}
impl std_shared_ptr_Thrower_ {}
impl std_weak_ptr_std_basic_string_char__std_char_traits_char___std_allocator_char___ {}
pub unsafe fn allocate_shared_52(
    __return: *mut std_shared_ptr_std_basic_string_char__std_char_traits_char___std_allocator_char___,
    allocator: LvalueRef<
        Const<Alloc_std_basic_string_char__std_char_traits_char___std_allocator_char___>,
    >,
    args_1: RvalueRef<i32>,
    args_2: RvalueRef<libc::c_char>,
) {
    let allocator = allocator.as_ptr()
        as *const Alloc_std_basic_string_char__std_char_traits_char___std_allocator_char___;
    let args_1 = args_1.as_ptr() as *mut i32;
    let args_2 = args_2.as_ptr() as *mut libc::c_char;
    let mut block : *mut std___allocated_block_std_basic_string_char__std_char_traits_char___std_allocator_char____Alloc_std_basic_string_char__std_char_traits_char___std_allocator_char_____std___value_initialize_ = { temporary!(__tmp_10: Alloc_std_basic_string_char__std_char_traits_char___std_allocator_char___ = ZeroInitialization::zero_init());{ let __p: *mut std___allocated_block_std_basic_string_char__std_char_traits_char___std_allocator_char____Alloc_std_basic_string_char__std_char_traits_char___std_allocator_char_____std___value_initialize_  = Box::leak(Box::new(<std___allocated_block_std_basic_string_char__std_char_traits_char___std_allocator_char____Alloc_std_basic_string_char__std_char_traits_char___std_allocator_char_____std___value_initialize_ >::zero_init())); std___allocated_block_std_basic_string_char__std_char_traits_char___std_allocator_char____Alloc_std_basic_string_char__std_char_traits_char___std_allocator_char_____std___value_initialize_::constructor_2_1(__p, TrueType , LvalueRef::bind(temporary!(__tmp_10 =   * allocator   ) ), RvalueRef::bind(args_1 ), RvalueRef::bind(args_2 )) ;
__p } } ;
    std_shared_ptr_std_basic_string_char__std_char_traits_char___std_allocator_char___::constructor_17(__return, TrueType , std___allocated_block_std_basic_string_char__std_char_traits_char___std_allocator_char____Alloc_std_basic_string_char__std_char_traits_char___std_allocator_char_____std___value_initialize_::get ( LvalueRef::bind(&raw const ( * ( block ) .cast_const() ) ) , ) ,  base_ptr!(block , __base) as *mut std___control_block   ) ;
    return;
}
pub unsafe fn make_shared_53(__return: *mut std_shared_ptr_Thrower_) {
    let mut p: *mut Thrower = {
        let __p: *mut Thrower = Box::leak(Box::new(<Thrower>::zero_init()));
        Thrower::constructor_1(__p);
        __p
    };
    std_shared_ptr_Thrower_::constructor_3_1(__return, p);
    return;
}
pub unsafe fn make_shared_54(__return: *mut std_shared_ptr_int_, args: RvalueRef<i32>) {
    let args = args.as_ptr() as *mut i32;
    let mut p: *mut i32 = Box::leak(Box::new(*args)) as *mut i32;
    std_shared_ptr_int_::constructor_3_1(__return, p);
    return;
}
pub unsafe fn __allocate_shared_array_55(
    __return: *mut std_shared_ptr_intarrarr_,
    allocator: LvalueRef<Const<CxxAllocator<()>>>,
    mut size: usize,
    args: LvalueRef<Const<i32>>,
) {
    let allocator = allocator.as_ptr() as *const CxxAllocator<()>;
    let args = args.as_ptr() as *const i32;
    let mut block: *mut std___allocated_block_int__std_allocator_int___std___value_initialize_ = {
        temporary!(__tmp_11: CxxAllocator<i32> = ZeroInitialization::zero_init());
        {
            let __p: *mut std___allocated_block_int__std_allocator_int___std___value_initialize_  = Box::leak(Box::new(<std___allocated_block_int__std_allocator_int___std___value_initialize_ >::zero_init()));
            std___allocated_block_int__std_allocator_int___std___value_initialize_::constructor_1_1(
                __p,
                LvalueRef::bind(temporary!(__tmp_11 = Default::default())),
                size,
                LvalueRef::bind(args),
            );
            __p
        }
    };
    std_shared_ptr_intarrarr_::constructor_17(
        __return,
        TrueType,
        std___allocated_block_int__std_allocator_int___std___value_initialize_::get(
            LvalueRef::bind(&raw const (*(block).cast_const())),
        ),
        base_ptr!(block, __base) as *mut std___control_block,
    );
    return;
}
pub unsafe fn __allocate_shared_array_56(
    __return: *mut std_shared_ptr_intarr3arr_,
    allocator: LvalueRef<Const<CxxAllocator<()>>>,
    mut size: usize,
) {
    let allocator = allocator.as_ptr() as *const CxxAllocator<()>;
    let mut block: *mut std___allocated_block_int__std_allocator_int___std___value_initialize_ = {
        temporary!(__tmp_12: CxxAllocator<i32> = ZeroInitialization::zero_init());
        {
            let __p: *mut std___allocated_block_int__std_allocator_int___std___value_initialize_  = Box::leak(Box::new(<std___allocated_block_int__std_allocator_int___std___value_initialize_ >::zero_init()));
            std___allocated_block_int__std_allocator_int___std___value_initialize_::constructor_1_2(
                __p,
                LvalueRef::bind(temporary!(__tmp_12 = Default::default())),
                size,
            );
            __p
        }
    };
    std_shared_ptr_intarr3arr_::constructor_17(
        __return,
        TrueType,
        std___allocated_block_int__std_allocator_int___std___value_initialize_::get(
            LvalueRef::bind(&raw const (*(block).cast_const())),
        ),
        base_ptr!(block, __base) as *mut std___control_block,
    );
    return;
}
pub unsafe fn make_shared_57(
    __return: *mut std_shared_ptr_intarrarr_,
    mut size: usize,
    value: LvalueRef<Const<i32>>,
) {
    let value = value.as_ptr() as *const i32;
    {
        temporary!(__tmp_13: CxxAllocator<()> = ZeroInitialization::zero_init());
        {
            temporary!(__tmp_13 = CxxAllocator::zero_init());
            __allocate_shared_array_55(
                __return,
                LvalueRef::bind(&mut __tmp_13),
                size,
                LvalueRef::bind(value),
            )
        }
    };
    return;
}
pub unsafe fn make_shared_58(__return: *mut std_shared_ptr_intarr3arr_) {
    {
        temporary!(__tmp_14: CxxAllocator<()> = ZeroInitialization::zero_init());
        {
            temporary!(__tmp_14 = CxxAllocator::zero_init());
            __allocate_shared_array_56(__return, LvalueRef::bind(&mut __tmp_14), 3 as usize)
        }
    };
    return;
}
pub unsafe fn get_deleter_59(p: LvalueRef<Const<std_shared_ptr_int_>>) -> *mut Count {
    let _noexcept = ::libcc2rs::NoExcept::new();
    let p = p.as_ptr() as *const std_shared_ptr_int_;
    let mut block: *mut std___control_block =
        std_shared_ptr_int_::__block(LvalueRef::bind(&raw const (*p)));
    return if (block).is_null() {
        std::ptr::null_mut()
    } else {
        std___control_block::deleter_virtual(
            LvalueRef::bind(&raw mut (*block)),
            LvalueRef::bind((type_info_of_35(c"5Count".as_ptr())).as_ptr() as *const std_type_info),
        ) as *mut Count
    };
}
pub unsafe fn get_deleter_60(p: LvalueRef<Const<std_shared_ptr_int_>>) -> *mut i32 {
    let _noexcept = ::libcc2rs::NoExcept::new();
    let p = p.as_ptr() as *const std_shared_ptr_int_;
    let mut block: *mut std___control_block =
        std_shared_ptr_int_::__block(LvalueRef::bind(&raw const (*p)));
    return if (block).is_null() {
        std::ptr::null_mut()
    } else {
        std___control_block::deleter_virtual(
            LvalueRef::bind(&raw mut (*block)),
            LvalueRef::bind((type_info_of_35(c"i".as_ptr())).as_ptr() as *const std_type_info),
        ) as *mut i32
    };
}
pub unsafe fn swap_61(a: LvalueRef<std_shared_ptr_int_>, b: LvalueRef<std_shared_ptr_int_>) {
    let a = a.as_ptr() as *mut std_shared_ptr_int_;
    let b = b.as_ptr() as *mut std_shared_ptr_int_;
    std_shared_ptr_int_::swap(LvalueRef::bind(&raw mut (*a)), LvalueRef::bind(b));
}
pub unsafe fn operator_eq_19(
    a: LvalueRef<Const<std_shared_ptr_int_>>,
    b: LvalueRef<Const<std_shared_ptr_int_>>,
) -> bool {
    let a = a.as_ptr() as *const std_shared_ptr_int_;
    let b = b.as_ptr() as *const std_shared_ptr_int_;
    return (std_shared_ptr_int_::get(LvalueRef::bind(&raw const (*a))))
        == (std_shared_ptr_int_::get(LvalueRef::bind(&raw const (*b))));
}
pub unsafe fn operator_cmp_62(
    a: LvalueRef<Const<std_shared_ptr_int_>>,
    b: LvalueRef<Const<std_shared_ptr_int_>>,
) -> libcc2rs::StrongOrdering {
    let a = a.as_ptr() as *const std_shared_ptr_int_;
    let b = b.as_ptr() as *const std_shared_ptr_int_;
    return libcc2rs::StrongOrdering::from(std::cmp::Ord::cmp(
        &(std_shared_ptr_int_::get(LvalueRef::bind(&raw const (*a)))),
        &(std_shared_ptr_int_::get(LvalueRef::bind(&raw const (*b)))),
    ));
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_owner_less_std_shared_ptr_int__ {
    __empty: EmptyObject,
}
impl std_owner_less_std_shared_ptr_int__ {
    pub unsafe fn operator_call_1(
        this: LvalueRef<Const<Self>>,
        a: LvalueRef<Const<std_shared_ptr_int_>>,
        b: LvalueRef<Const<std_shared_ptr_int_>>,
    ) -> bool {
        let this = this.as_ptr() as *const std_owner_less_std_shared_ptr_int__;
        let a = a.as_ptr() as *const std_shared_ptr_int_;
        let b = b.as_ptr() as *const std_shared_ptr_int_;
        return std_shared_ptr_int_::owner_before_36_int(
            LvalueRef::bind(&raw const (*a)),
            LvalueRef::bind(b),
        );
    }
}
#[repr(C)]
#[derive(TypeTraits, CppRecord)]
pub struct std___cpp2rust_lock {
    locked_: *mut bool,
}
impl std___cpp2rust_lock {
    pub unsafe fn constructor_1(this: *mut Self, locked: LvalueRef<bool>) {
        let locked = locked.as_ptr() as *mut bool;
        (&raw mut (*this).locked_).write(locked);
        'loop_: while ::libcc2rs::atomic_exchange_unsafe((*this).locked_, true) {
            libc::sched_yield();
        }
    }
}
impl Destructible for std___cpp2rust_lock {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std___cpp2rust_lock;
        ::libcc2rs::atomic_store_unsafe((*this).locked_, false);
    }
}
pub unsafe fn __cpp2rust_shared_ptr_lock_63() -> LvalueRef<bool> {
    return LvalueRef::bind(&mut (*std::cell::LazyCell::force_mut(&mut *&raw mut locked_64)));
}
pub unsafe fn atomic_load_65(
    __return: *mut std_shared_ptr_int_,
    mut p: *const std_shared_ptr_int_,
) {
    object!(
        lock,
        std___cpp2rust_lock::constructor_1(LvalueRef::bind(
            (__cpp2rust_shared_ptr_lock_63()).as_ptr() as *mut bool
        ))
    );
    std_shared_ptr_int_::constructor_10(__return, LvalueRef::bind(&(*p)));
    return;
}
static mut locked_64: std::cell::LazyCell<bool> = std::cell::LazyCell::new(|| unsafe { false });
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
impl std___cpp2rust_hash_node_std_shared_ptr_int__ {
    pub unsafe fn constructor_1_1(this: *mut Self, args: LvalueRef<Const<std_shared_ptr_int_>>) {
        let args = args.as_ptr() as *const std_shared_ptr_int_;
        (&raw mut (*this).__base).write(<std___cpp2rust_hash_link>::default());
        (&raw mut (*this).code).write(0_usize);
        std_shared_ptr_int_::constructor_10(&raw mut (*this).value, LvalueRef::bind(args));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).value));
            }
        });
    }
}
impl std___cpp2rust_hash_node_std_shared_ptr_int__ {
    pub unsafe fn constructor_1_2(this: *mut Self, args: LvalueRef<std_shared_ptr_int_>) {
        let args = args.as_ptr() as *mut std_shared_ptr_int_;
        (&raw mut (*this).__base).write(<std___cpp2rust_hash_link>::default());
        (&raw mut (*this).code).write(0_usize);
        std_shared_ptr_int_::constructor_10(&raw mut (*this).value, LvalueRef::bind(args));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).value));
            }
        });
    }
}
impl std___cpp2rust_hash_node_std_shared_ptr_int__ {
    pub unsafe fn constructor_1_3(this: *mut Self, args: RvalueRef<std_shared_ptr_int_>) {
        let args = args.as_ptr() as *mut std_shared_ptr_int_;
        (&raw mut (*this).__base).write(<std___cpp2rust_hash_link>::default());
        (&raw mut (*this).code).write(0_usize);
        std_shared_ptr_int_::constructor_12(&raw mut (*this).value, RvalueRef::bind(args));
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
pub struct std___cpp2rust_hash_node_std_shared_ptr_int__ {
    pub __base: std___cpp2rust_hash_link,
    pub code: usize,
    pub value: std_shared_ptr_int_,
}
impl std___cpp2rust_hash_node_std_shared_ptr_int__ {
    pub unsafe fn constructor_5(
        this: *mut Self,
        _a0: LvalueRef<Const<std___cpp2rust_hash_node_std_shared_ptr_int__>>,
    ) {
        let _a0 = _a0.as_ptr() as *const std___cpp2rust_hash_node_std_shared_ptr_int__;
        (&raw mut (*this).__base).write((*_a0).__base);
        (&raw mut (*this).code).write((*_a0).code);
        std_shared_ptr_int_::constructor_10(&raw mut (*this).value, LvalueRef::bind(&(*_a0).value));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).value));
            }
        });
    }
    pub unsafe fn constructor_6(
        this: *mut Self,
        _a0: RvalueRef<std___cpp2rust_hash_node_std_shared_ptr_int__>,
    ) {
        let _a0 = _a0.as_ptr() as *mut std___cpp2rust_hash_node_std_shared_ptr_int__;
        (&raw mut (*this).__base).write((*_a0).__base);
        (&raw mut (*this).code).write((*_a0).code);
        std_shared_ptr_int_::constructor_12(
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
pub unsafe fn __cpp2rust_next_bucket_count_66(mut n: usize) -> usize {
    if (n) < (14_usize) {
        return (*std::cell::LazyCell::force_mut(&mut *&raw mut small_67))[n] as usize;
    }
    let mut count: usize = (::std::mem::size_of::<[u32; 239]>() as usize)
        .wrapping_div(::std::mem::size_of::<u32>() as usize);
    let mut first: usize = 0_usize;
    'loop_: while (count) > (0_usize) {
        let mut half: usize = (count).wrapping_div(2_usize);
        if ((*std::cell::LazyCell::force_mut(&mut *&raw mut primes_68))[(first).wrapping_add(half)]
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
        (*std::cell::LazyCell::force_mut(&mut *&raw mut primes_68))[first] as usize
    } else {
        (n) | (1_usize)
    };
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_hash_iterator_std_shared_ptr_int___true_ {
    pub __link_: *mut std___cpp2rust_hash_link,
}
impl std___cpp2rust_hash_iterator_std_shared_ptr_int___true_ {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn constructor_2(this: *mut Self, mut link: *mut std___cpp2rust_hash_link) {
        (&raw mut (*this).__link_).write(link);
    }
    pub unsafe fn operator_deref(
        this: LvalueRef<Const<Self>>,
    ) -> LvalueRef<Const<std_shared_ptr_int_>> {
        let this = this.as_ptr() as *const std___cpp2rust_hash_iterator_std_shared_ptr_int___true_;
        return LvalueRef::bind(
            &(*(derived_ptr!(
                (*this).__link_,
                std___cpp2rust_hash_node_std_shared_ptr_int__,
                __base
            ) as *mut std___cpp2rust_hash_node_std_shared_ptr_int__))
                .value,
        );
    }
    pub unsafe fn operator_inc_6(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std___cpp2rust_hash_iterator_std_shared_ptr_int___true_> {
        let this = this.as_ptr() as *mut std___cpp2rust_hash_iterator_std_shared_ptr_int___true_;
        (*this).__link_ = (*(*this).__link_).next;
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn operator_post_inc_7(
        this: LvalueRef<Self>,
        mut _a0: i32,
    ) -> std___cpp2rust_hash_iterator_std_shared_ptr_int___true_ {
        let this = this.as_ptr() as *mut std___cpp2rust_hash_iterator_std_shared_ptr_int___true_;
        let mut old: std___cpp2rust_hash_iterator_std_shared_ptr_int___true_ = *this;
        (*this).__link_ = (*(*this).__link_).next;
        return old;
    }
}
impl IteratorTraits for std___cpp2rust_hash_iterator_std_shared_ptr_int___true_ {
    type DifferenceType = isize;
    type ValueType = std_shared_ptr_int_;
    type Pointer = *const std_shared_ptr_int_;
    type Reference = LvalueRef<Const<std_shared_ptr_int_>>;
    type IteratorCategory = ForwardIteratorTag;
}
impl Default for std___cpp2rust_hash_iterator_std_shared_ptr_int___true_ {
    fn default() -> Self {
        unsafe {
            std___cpp2rust_hash_iterator_std_shared_ptr_int___true_ {
                __link_: std::ptr::null_mut(),
            }
        }
    }
}
pub unsafe fn operator_eq_69(
    a: LvalueRef<Const<std___cpp2rust_hash_iterator_std_shared_ptr_int___true_>>,
    b: LvalueRef<Const<std___cpp2rust_hash_iterator_std_shared_ptr_int___true_>>,
) -> bool {
    let a = a.as_ptr() as *const std___cpp2rust_hash_iterator_std_shared_ptr_int___true_;
    let b = b.as_ptr() as *const std___cpp2rust_hash_iterator_std_shared_ptr_int___true_;
    return ((*a).__link_) == ((*b).__link_);
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_hash_local_iterator_std_shared_ptr_int___true_ {
    pub __base: std___cpp2rust_hash_iterator_std_shared_ptr_int___true_,
    pub __bucket_: usize,
    pub __bucket_count_: usize,
}
impl std___cpp2rust_hash_local_iterator_std_shared_ptr_int___true_ {}
impl IteratorTraits for std___cpp2rust_hash_local_iterator_std_shared_ptr_int___true_ {
    type DifferenceType = isize;
    type ValueType = std_shared_ptr_int_;
    type Pointer = *const std_shared_ptr_int_;
    type Reference = LvalueRef<Const<std_shared_ptr_int_>>;
    type IteratorCategory = ForwardIteratorTag;
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord)]
pub struct std___cpp2rust_hash_table_std_shared_ptr_int___std_shared_ptr_int___std___cpp2rust_key_of_set_std_shared_ptr_int____std_hash_std_shared_ptr_int____std_equal_to_std_shared_ptr_int____std_allocator_std_shared_ptr_int____true_
{
    head_: *mut std___cpp2rust_hash_link,
    buckets_: *mut *mut std___cpp2rust_hash_link,
    bucket_count_: usize,
    size_: usize,
    max_load_factor_: f32,
    next_resize_: usize,
    hash_: std_hash_std_shared_ptr_int__,
    equal_: std_equal_to_std_shared_ptr_int__,
    allocator_: CxxAllocator<std_shared_ptr_int_>,
}
impl std___cpp2rust_hash_table_std_shared_ptr_int___std_shared_ptr_int___std___cpp2rust_key_of_set_std_shared_ptr_int____std_hash_std_shared_ptr_int____std_equal_to_std_shared_ptr_int____std_allocator_std_shared_ptr_int____true_ { pub unsafe fn constructor_9(this: *mut Self, values: ParameterObject<CxxInitializerList<std_shared_ptr_int_> >, mut buckets: usize , hash: LvalueRef<Const<std_hash_std_shared_ptr_int__ >>, equal: LvalueRef<Const<std_equal_to_std_shared_ptr_int__ >>, allocator: LvalueRef<Const<CxxAllocator<std_shared_ptr_int_> >>, ) { let values =  values.as_ptr() as *mut CxxInitializerList<std_shared_ptr_int_>  ; let hash =  hash.as_ptr() as *const std_hash_std_shared_ptr_int__  ; let equal =  equal.as_ptr() as *const std_equal_to_std_shared_ptr_int__  ; let allocator =  allocator.as_ptr() as *const CxxAllocator<std_shared_ptr_int_>  ; (&raw mut (*this).head_).write( Box::leak(Box::<std___cpp2rust_hash_link >::new(<std___cpp2rust_hash_link >::default() )) as *mut std___cpp2rust_hash_link   ); (&raw mut (*this).buckets_).write(std::ptr::null_mut() ); (&raw mut (*this).bucket_count_).write(0_usize ); (&raw mut (*this).size_).write(0_usize ); (&raw mut (*this).max_load_factor_).write(1_f32 ); (&raw mut (*this).next_resize_).write(0_usize ); (&raw mut (*this).hash_).write(  * hash   ); (&raw mut (*this).equal_).write(  * equal   ); (&raw mut (*this).allocator_).write(Default::default() ); let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).allocator_));
 } }); std___cpp2rust_hash_table_std_shared_ptr_int___std_shared_ptr_int___std___cpp2rust_key_of_set_std_shared_ptr_int____std_hash_std_shared_ptr_int____std_equal_to_std_shared_ptr_int____std_allocator_std_shared_ptr_int____true_::__reset ( LvalueRef::bind(this ) , 1_usize , ) ;
  { let _first: *const std_shared_ptr_int_  = (  * values   ).begin() ; let _last: *const std_shared_ptr_int_  = (  * values   ).end() ; std___cpp2rust_hash_table_std_shared_ptr_int___std_shared_ptr_int___std___cpp2rust_key_of_set_std_shared_ptr_int____std_hash_std_shared_ptr_int____std_equal_to_std_shared_ptr_int____std_allocator_std_shared_ptr_int____true_::__insert_all_86_const_class_std_shared_ptr_int__ptr ( LvalueRef::bind(this ) , _first , _last , buckets , ) }   ;
} pub unsafe fn constructor_13(this: *mut Self, other: LvalueRef<Const<std___cpp2rust_hash_table_std_shared_ptr_int___std_shared_ptr_int___std___cpp2rust_key_of_set_std_shared_ptr_int____std_hash_std_shared_ptr_int____std_equal_to_std_shared_ptr_int____std_allocator_std_shared_ptr_int____true_ >>, ) { let other =  other.as_ptr() as *const std___cpp2rust_hash_table_std_shared_ptr_int___std_shared_ptr_int___std___cpp2rust_key_of_set_std_shared_ptr_int____std_hash_std_shared_ptr_int____std_equal_to_std_shared_ptr_int____std_allocator_std_shared_ptr_int____true_  ; (&raw mut (*this).head_).write( Box::leak(Box::<std___cpp2rust_hash_link >::new(<std___cpp2rust_hash_link >::default() )) as *mut std___cpp2rust_hash_link   ); (&raw mut (*this).buckets_).write(std::ptr::null_mut() ); (&raw mut (*this).bucket_count_).write(0_usize ); (&raw mut (*this).size_).write(0_usize ); (&raw mut (*this).max_load_factor_).write(1_f32 ); (&raw mut (*this).next_resize_).write(0_usize ); (&raw mut (*this).hash_).write(( * other ) . hash_ ); (&raw mut (*this).equal_).write(( * other ) . equal_ ); __cpp2rust_copied_10 ( &raw mut (*this).allocator_ , LvalueRef ::bind ( & ( * other ) . allocator_ ) , ) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).allocator_));
 } }); std___cpp2rust_hash_table_std_shared_ptr_int___std_shared_ptr_int___std___cpp2rust_key_of_set_std_shared_ptr_int____std_hash_std_shared_ptr_int____std_equal_to_std_shared_ptr_int____std_allocator_std_shared_ptr_int____true_::__copy_from ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
} pub unsafe fn constructor_15(this: *mut Self, other: RvalueRef<std___cpp2rust_hash_table_std_shared_ptr_int___std_shared_ptr_int___std___cpp2rust_key_of_set_std_shared_ptr_int____std_hash_std_shared_ptr_int____std_equal_to_std_shared_ptr_int____std_allocator_std_shared_ptr_int____true_ >, ) { let other =  other.as_ptr() as *mut std___cpp2rust_hash_table_std_shared_ptr_int___std_shared_ptr_int___std___cpp2rust_key_of_set_std_shared_ptr_int____std_hash_std_shared_ptr_int____std_equal_to_std_shared_ptr_int____std_allocator_std_shared_ptr_int____true_  ; (&raw mut (*this).head_).write(( * other ) . head_ ); (&raw mut (*this).buckets_).write(( * other ) . buckets_ ); (&raw mut (*this).bucket_count_).write(( * other ) . bucket_count_ ); (&raw mut (*this).size_).write(( * other ) . size_ ); (&raw mut (*this).max_load_factor_).write(( * other ) . max_load_factor_ ); (&raw mut (*this).next_resize_).write(( * other ) . next_resize_ ); (&raw mut (*this).hash_).write(( * other ) . hash_ ); (&raw mut (*this).equal_).write(( * other ) . equal_ ); (&raw mut (*this).allocator_).write(Default::default() ); let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).allocator_));
 } }); ( * other ) . head_ =  Box::leak(Box::<std___cpp2rust_hash_link >::new(<std___cpp2rust_hash_link >::default() )) as *mut std___cpp2rust_hash_link   ;
( * other ) . buckets_ = std::ptr::null_mut() ;
( * other ) . size_ = 0_usize ;
( * other ) . next_resize_ = 0_usize ;
std___cpp2rust_hash_table_std_shared_ptr_int___std_shared_ptr_int___std___cpp2rust_key_of_set_std_shared_ptr_int____std_hash_std_shared_ptr_int____std_equal_to_std_shared_ptr_int____std_allocator_std_shared_ptr_int____true_::__reset ( LvalueRef::bind(&raw mut ( * other ) ) , 1_usize , ) ;
} pub unsafe fn begin_21 ( this: LvalueRef<Self> , ) -> std___cpp2rust_hash_iterator_std_shared_ptr_int___true_ { let this =  this.as_ptr() as *mut std___cpp2rust_hash_table_std_shared_ptr_int___std_shared_ptr_int___std___cpp2rust_key_of_set_std_shared_ptr_int____std_hash_std_shared_ptr_int____std_equal_to_std_shared_ptr_int____std_allocator_std_shared_ptr_int____true_  ; return { let mut __v: std___cpp2rust_hash_iterator_std_shared_ptr_int___true_  = ZeroInitialization::zero_init(); std___cpp2rust_hash_iterator_std_shared_ptr_int___true_::constructor_2(&raw mut __v, ( * ( * this ) . head_ ) . next ) ;
__v } ;
} pub unsafe fn end_24 ( this: LvalueRef<Self> , ) -> std___cpp2rust_hash_iterator_std_shared_ptr_int___true_ { let this =  this.as_ptr() as *mut std___cpp2rust_hash_table_std_shared_ptr_int___std_shared_ptr_int___std___cpp2rust_key_of_set_std_shared_ptr_int____std_hash_std_shared_ptr_int____std_equal_to_std_shared_ptr_int____std_allocator_std_shared_ptr_int____true_  ; return { let mut __v: std___cpp2rust_hash_iterator_std_shared_ptr_int___true_  = ZeroInitialization::zero_init(); std___cpp2rust_hash_iterator_std_shared_ptr_int___true_::constructor_2(&raw mut __v, std::ptr::null_mut() ) ;
__v } ;
} pub unsafe fn size ( this: LvalueRef<Const<Self>> , ) -> usize { let this =  this.as_ptr() as *const std___cpp2rust_hash_table_std_shared_ptr_int___std_shared_ptr_int___std___cpp2rust_key_of_set_std_shared_ptr_int____std_hash_std_shared_ptr_int____std_equal_to_std_shared_ptr_int____std_allocator_std_shared_ptr_int____true_  ; return ( * this ) . size_ ;
} pub unsafe fn clear ( this: LvalueRef<Self> , ) { let _noexcept = ::libcc2rs::NoExcept::new(); let this =  this.as_ptr() as *mut std___cpp2rust_hash_table_std_shared_ptr_int___std_shared_ptr_int___std___cpp2rust_key_of_set_std_shared_ptr_int____std_hash_std_shared_ptr_int____std_equal_to_std_shared_ptr_int____std_allocator_std_shared_ptr_int____true_  ; std___cpp2rust_hash_table_std_shared_ptr_int___std_shared_ptr_int___std___cpp2rust_key_of_set_std_shared_ptr_int____std_hash_std_shared_ptr_int____std_equal_to_std_shared_ptr_int____std_allocator_std_shared_ptr_int____true_::__destroy ( LvalueRef::bind(this ) , ) ;
  { let _count: usize  = ( * this ) . bucket_count_ ; std___cpp2rust_hash_table_std_shared_ptr_int___std_shared_ptr_int___std___cpp2rust_key_of_set_std_shared_ptr_int____std_hash_std_shared_ptr_int____std_equal_to_std_shared_ptr_int____std_allocator_std_shared_ptr_int____true_::__reset ( LvalueRef::bind(this ) , _count , ) }   ;
} pub unsafe fn insert_41 ( this: LvalueRef<Self> , __return: *mut (std___cpp2rust_hash_iterator_std_shared_ptr_int___true_, bool) , value: LvalueRef<Const<std_shared_ptr_int_ >>, ) { let this =  this.as_ptr() as *mut std___cpp2rust_hash_table_std_shared_ptr_int___std_shared_ptr_int___std___cpp2rust_key_of_set_std_shared_ptr_int____std_hash_std_shared_ptr_int____std_equal_to_std_shared_ptr_int____std_allocator_std_shared_ptr_int____true_  ; let value =  value.as_ptr() as *const std_shared_ptr_int_  ; { let mut code : usize = std_hash_std_shared_ptr_int__ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . hash_ ) , LvalueRef ::bind (  (std___cpp2rust_key_of_set_std_shared_ptr_int__::key ( LvalueRef ::bind ( value ) , ) ).as_ptr() as *const std_shared_ptr_int_   ) , ) ;
;
;
{ let mut node : *mut std___cpp2rust_hash_node_std_shared_ptr_int__ = std___cpp2rust_hash_table_std_shared_ptr_int___std_shared_ptr_int___std___cpp2rust_key_of_set_std_shared_ptr_int____std_hash_std_shared_ptr_int____std_equal_to_std_shared_ptr_int____std_allocator_std_shared_ptr_int____true_::__find_97_class_std_shared_ptr_int_ ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind (  (std___cpp2rust_key_of_set_std_shared_ptr_int__::key ( LvalueRef ::bind ( value ) , ) ).as_ptr() as *const std_shared_ptr_int_   ) , code , ) ;
;
;
if ! ( node ).is_null() { __return .write ( ( { let mut __v: std___cpp2rust_hash_iterator_std_shared_ptr_int___true_  = ZeroInitialization::zero_init(); std___cpp2rust_hash_iterator_std_shared_ptr_int___true_::constructor_2(&raw mut __v,  base_ptr!(node , __base) as *mut std___cpp2rust_hash_link   ) ;
__v }  ,  false  ) ) ;
return ;
;
} } __return .write ( (   { let __object = this ; let _node: *mut std___cpp2rust_hash_node_std_shared_ptr_int__  = std___cpp2rust_hash_table_std_shared_ptr_int___std_shared_ptr_int___std___cpp2rust_key_of_set_std_shared_ptr_int____std_hash_std_shared_ptr_int____std_equal_to_std_shared_ptr_int____std_allocator_std_shared_ptr_int____true_::__new_83_const_class_std_shared_ptr_int__ref ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind ( value ) , ) ; std___cpp2rust_hash_table_std_shared_ptr_int___std_shared_ptr_int___std___cpp2rust_key_of_set_std_shared_ptr_int____std_hash_std_shared_ptr_int____std_equal_to_std_shared_ptr_int____std_allocator_std_shared_ptr_int____true_::__attach ( LvalueRef::bind(__object) , _node , code , std::ptr::null_mut() , ) }    ,  true  ) ) ;
return ;
;
} panic!("ub: non-void function does not return a value") } unsafe fn __delete ( this: LvalueRef<Const<Self>> , mut node : *mut std___cpp2rust_hash_node_std_shared_ptr_int__ , ) { let this =  this.as_ptr() as *const std___cpp2rust_hash_table_std_shared_ptr_int___std_shared_ptr_int___std___cpp2rust_key_of_set_std_shared_ptr_int____std_hash_std_shared_ptr_int____std_equal_to_std_shared_ptr_int____std_allocator_std_shared_ptr_int____true_  ; __cpp2rust_delete_8 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , node , ) ;
} unsafe fn __swap ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_hash_table_std_shared_ptr_int___std_shared_ptr_int___std___cpp2rust_key_of_set_std_shared_ptr_int____std_hash_std_shared_ptr_int____std_equal_to_std_shared_ptr_int____std_allocator_std_shared_ptr_int____true_ >, ) { let this =  this.as_ptr() as *mut std___cpp2rust_hash_table_std_shared_ptr_int___std_shared_ptr_int___std___cpp2rust_key_of_set_std_shared_ptr_int____std_hash_std_shared_ptr_int____std_equal_to_std_shared_ptr_int____std_allocator_std_shared_ptr_int____true_  ; let other =  other.as_ptr() as *mut std___cpp2rust_hash_table_std_shared_ptr_int___std_shared_ptr_int___std___cpp2rust_key_of_set_std_shared_ptr_int____std_hash_std_shared_ptr_int____std_equal_to_std_shared_ptr_int____std_allocator_std_shared_ptr_int____true_  ; swap((& mut ( * this ) . head_ ).bind_lvalue(), (& mut ( * other ) . head_ ).bind_lvalue()) ;
swap((& mut ( * this ) . buckets_ ).bind_lvalue(), (& mut ( * other ) . buckets_ ).bind_lvalue()) ;
swap(((& mut ( * this ) . bucket_count_  as *mut usize).cast::<u64>()).bind_lvalue(), ((& mut ( * other ) . bucket_count_  as *mut usize).cast::<u64>()).bind_lvalue()) ;
swap(((& mut ( * this ) . size_  as *mut usize).cast::<u64>()).bind_lvalue(), ((& mut ( * other ) . size_  as *mut usize).cast::<u64>()).bind_lvalue()) ;
swap((& mut ( * this ) . max_load_factor_ ).bind_lvalue(), (& mut ( * other ) . max_load_factor_ ).bind_lvalue()) ;
swap(((& mut ( * this ) . next_resize_  as *mut usize).cast::<u64>()).bind_lvalue(), ((& mut ( * other ) . next_resize_  as *mut usize).cast::<u64>()).bind_lvalue()) ;
swap((& mut ( * this ) . hash_ ).bind_lvalue(), (& mut ( * other ) . hash_ ).bind_lvalue()) ;
swap((& mut ( * this ) . equal_ ).bind_lvalue(), (& mut ( * other ) . equal_ ).bind_lvalue()) ;
} unsafe fn __take ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_hash_table_std_shared_ptr_int___std_shared_ptr_int___std___cpp2rust_key_of_set_std_shared_ptr_int____std_hash_std_shared_ptr_int____std_equal_to_std_shared_ptr_int____std_allocator_std_shared_ptr_int____true_ >, ) { let this =  this.as_ptr() as *mut std___cpp2rust_hash_table_std_shared_ptr_int___std_shared_ptr_int___std___cpp2rust_key_of_set_std_shared_ptr_int____std_hash_std_shared_ptr_int____std_equal_to_std_shared_ptr_int____std_allocator_std_shared_ptr_int____true_  ; let other =  other.as_ptr() as *mut std___cpp2rust_hash_table_std_shared_ptr_int___std_shared_ptr_int___std___cpp2rust_key_of_set_std_shared_ptr_int____std_hash_std_shared_ptr_int____std_equal_to_std_shared_ptr_int____std_allocator_std_shared_ptr_int____true_  ; if   { let _a: *const CxxAllocator<std_shared_ptr_int_>  = & ( * this ) . allocator_ ; let _b: *const CxxAllocator<std_shared_ptr_int_>  = & ( * other ) . allocator_ ; __cpp2rust_same_allocator_12 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( _b ) , ) }   { std___cpp2rust_hash_table_std_shared_ptr_int___std_shared_ptr_int___std___cpp2rust_key_of_set_std_shared_ptr_int____std_hash_std_shared_ptr_int____std_equal_to_std_shared_ptr_int____std_allocator_std_shared_ptr_int____true_::__swap ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
} else { { let mut position : std___cpp2rust_hash_iterator_std_shared_ptr_int___true_ = std___cpp2rust_hash_table_std_shared_ptr_int___std_shared_ptr_int___std___cpp2rust_key_of_set_std_shared_ptr_int____std_hash_std_shared_ptr_int____std_equal_to_std_shared_ptr_int____std_allocator_std_shared_ptr_int____true_::begin_21 ( LvalueRef::bind(&raw mut ( * other ) ) , ) ;
;
;
'loop_: while { temporary!(__tmp_15: std___cpp2rust_hash_iterator_std_shared_ptr_int___true_ = ZeroInitialization::zero_init());! (   { let _a: *const std___cpp2rust_hash_iterator_std_shared_ptr_int___true_  = & position ; temporary!(__tmp_15 = std___cpp2rust_hash_table_std_shared_ptr_int___std_shared_ptr_int___std___cpp2rust_key_of_set_std_shared_ptr_int____std_hash_std_shared_ptr_int____std_equal_to_std_shared_ptr_int____std_allocator_std_shared_ptr_int____true_::end_24 ( LvalueRef::bind(&raw mut ( * other ) ) , ) ); operator_eq_69 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( & mut __tmp_15 ) , ) }   ) } { 'for_body: { { let mut __v: (std___cpp2rust_hash_iterator_std_shared_ptr_int___true_, bool)  = ZeroInitialization::zero_init();   { let __object = this ; let _node: *mut std___cpp2rust_hash_node_std_shared_ptr_int__  = std___cpp2rust_hash_table_std_shared_ptr_int___std_shared_ptr_int___std___cpp2rust_key_of_set_std_shared_ptr_int____std_hash_std_shared_ptr_int____std_equal_to_std_shared_ptr_int____std_allocator_std_shared_ptr_int____true_::__new_83_class_std_shared_ptr_int_ ( LvalueRef::bind(( this ) .cast_const() ) , RvalueRef ::bind ( & mut ( * (&raw const ( * ((std___cpp2rust_hash_iterator_std_shared_ptr_int___true_ :: operator_deref ( LvalueRef::bind(&raw const position ) , ) ).as_ptr() as *const std_shared_ptr_int_ ) )  as *mut std_shared_ptr_int_) ) ) , ) ; std___cpp2rust_hash_table_std_shared_ptr_int___std_shared_ptr_int___std___cpp2rust_key_of_set_std_shared_ptr_int____std_hash_std_shared_ptr_int____std_equal_to_std_shared_ptr_int____std_allocator_std_shared_ptr_int____true_::__insert_node ( LvalueRef::bind(__object) , &raw mut __v , _node , ) }   ;
} ;
} std___cpp2rust_hash_iterator_std_shared_ptr_int___true_ :: operator_inc_6 ( LvalueRef::bind(&raw mut position ) , ) ;
} } std___cpp2rust_hash_table_std_shared_ptr_int___std_shared_ptr_int___std___cpp2rust_key_of_set_std_shared_ptr_int____std_hash_std_shared_ptr_int____std_equal_to_std_shared_ptr_int____std_allocator_std_shared_ptr_int____true_::clear ( LvalueRef::bind(&raw mut ( * other ) ) , ) ;
} } unsafe fn __key ( mut link : *const std___cpp2rust_hash_link , ) -> LvalueRef<Const<std_shared_ptr_int_ >> { return LvalueRef ::bind (  (std___cpp2rust_key_of_set_std_shared_ptr_int__::key ( LvalueRef ::bind ( & ( * (derived_ptr!(link , std___cpp2rust_hash_node_std_shared_ptr_int__, __base) as *const std___cpp2rust_hash_node_std_shared_ptr_int__ ) ) . value ) , ) ).as_ptr() as *const std_shared_ptr_int_   ) ;
} unsafe fn __bucket ( this: LvalueRef<Const<Self>> , mut link : *const std___cpp2rust_hash_link , ) -> usize { let this =  this.as_ptr() as *const std___cpp2rust_hash_table_std_shared_ptr_int___std_shared_ptr_int___std___cpp2rust_key_of_set_std_shared_ptr_int____std_hash_std_shared_ptr_int____std_equal_to_std_shared_ptr_int____std_allocator_std_shared_ptr_int____true_  ; return ( ( * (derived_ptr!(link , std___cpp2rust_hash_node_std_shared_ptr_int__, __base) as *const std___cpp2rust_hash_node_std_shared_ptr_int__ ) ) . code ) . wrapping_rem ( ( * this ) . bucket_count_ ) ;
} unsafe fn __next_bucket_count ( this: LvalueRef<Self> , mut n : usize , ) -> usize { let this =  this.as_ptr() as *mut std___cpp2rust_hash_table_std_shared_ptr_int___std_shared_ptr_int___std___cpp2rust_key_of_set_std_shared_ptr_int____std_hash_std_shared_ptr_int____std_equal_to_std_shared_ptr_int____std_allocator_std_shared_ptr_int____true_  ; let mut count : usize = __cpp2rust_next_bucket_count_66 ( n , ) ;
;
;
if   ( n ) != ( 0_usize )   { ( * this ) . next_resize_ =   (   (   count as f64   ) * (   ( * this ) . max_load_factor_ as f64   )   ) as usize   ;
} return count ;
} unsafe fn __grow ( this: LvalueRef<Self> , mut n : usize , ) { let this =  this.as_ptr() as *mut std___cpp2rust_hash_table_std_shared_ptr_int___std_shared_ptr_int___std___cpp2rust_key_of_set_std_shared_ptr_int____std_hash_std_shared_ptr_int____std_equal_to_std_shared_ptr_int____std_allocator_std_shared_ptr_int____true_  ; if   ( ( ( * this ) . size_ ) . wrapping_add ( n ) ) <= ( ( * this ) . next_resize_ )   { ;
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
} ( { let __object = this ; let _count: usize  = std___cpp2rust_hash_table_std_shared_ptr_int___std_shared_ptr_int___std___cpp2rust_key_of_set_std_shared_ptr_int____std_hash_std_shared_ptr_int____std_equal_to_std_shared_ptr_int____std_allocator_std_shared_ptr_int____true_::__next_bucket_count ( LvalueRef::bind(this ) , count , ) ; std___cpp2rust_hash_table_std_shared_ptr_int___std_shared_ptr_int___std___cpp2rust_key_of_set_std_shared_ptr_int____std_hash_std_shared_ptr_int____std_equal_to_std_shared_ptr_int____std_allocator_std_shared_ptr_int____true_::__rehash ( LvalueRef::bind(__object) , _count , ) } ) ;
} else { ( * this ) . next_resize_ =   (   (   ( * this ) . bucket_count_ as f64   ) * (   ( * this ) . max_load_factor_ as f64   )   ) as usize   ;
} } unsafe fn __attach ( this: LvalueRef<Self> , mut node : *mut std___cpp2rust_hash_node_std_shared_ptr_int__ , mut code : usize , mut hint : *mut std___cpp2rust_hash_link , ) -> std___cpp2rust_hash_iterator_std_shared_ptr_int___true_ { let this =  this.as_ptr() as *mut std___cpp2rust_hash_table_std_shared_ptr_int___std_shared_ptr_int___std___cpp2rust_key_of_set_std_shared_ptr_int____std_hash_std_shared_ptr_int____std_equal_to_std_shared_ptr_int____std_allocator_std_shared_ptr_int____true_  ; { std___cpp2rust_hash_table_std_shared_ptr_int___std_shared_ptr_int___std___cpp2rust_key_of_set_std_shared_ptr_int____std_hash_std_shared_ptr_int____std_equal_to_std_shared_ptr_int____std_allocator_std_shared_ptr_int____true_::__grow ( LvalueRef::bind(this ) , 1_usize , ) ;
( * node ) . code = code ;
  { let _bucket: usize  = ( code ) . wrapping_rem ( ( * this ) . bucket_count_ ) ; std___cpp2rust_hash_table_std_shared_ptr_int___std_shared_ptr_int___std___cpp2rust_key_of_set_std_shared_ptr_int____std_hash_std_shared_ptr_int____std_equal_to_std_shared_ptr_int____std_allocator_std_shared_ptr_int____true_::__link_first ( LvalueRef::bind(this ) ,  base_ptr!(node , __base) as *mut std___cpp2rust_hash_link   , _bucket , ) }   ;
} ( * this ) . size_ .prefix_inc() ;
return { let mut __v: std___cpp2rust_hash_iterator_std_shared_ptr_int___true_  = ZeroInitialization::zero_init(); std___cpp2rust_hash_iterator_std_shared_ptr_int___true_::constructor_2(&raw mut __v,  base_ptr!(node , __base) as *mut std___cpp2rust_hash_link   ) ;
__v } ;
} unsafe fn __link_first ( this: LvalueRef<Self> , mut link : *mut std___cpp2rust_hash_link , mut bucket : usize , ) { let this =  this.as_ptr() as *mut std___cpp2rust_hash_table_std_shared_ptr_int___std_shared_ptr_int___std___cpp2rust_key_of_set_std_shared_ptr_int____std_hash_std_shared_ptr_int____std_equal_to_std_shared_ptr_int____std_allocator_std_shared_ptr_int____true_  ; if ! ( (   * ( * this ) . buckets_ . offset ( ( bucket ) as isize )   ).is_null() ) { ( * link ) . next = ( * ( * ( * this ) . buckets_ . offset ( ( bucket ) as isize ) ) ) . next ;
( * ( * ( * this ) . buckets_ . offset ( ( bucket ) as isize ) ) ) . next = link ;
;
return ;
;
} ( * link ) . next = ( * ( * this ) . head_ ) . next ;
( * ( * this ) . head_ ) . next = link ;
if ! ( ( ( * link ) . next ).is_null() ) { ( * ( * this ) . buckets_ . offset ( ( std___cpp2rust_hash_table_std_shared_ptr_int___std_shared_ptr_int___std___cpp2rust_key_of_set_std_shared_ptr_int____std_hash_std_shared_ptr_int____std_equal_to_std_shared_ptr_int____std_allocator_std_shared_ptr_int____true_::__bucket ( LvalueRef::bind(( this ) .cast_const() ) , ( ( * link ) . next ) .cast_const() , ) ) as isize ) ) = link ;
} ( * ( * this ) . buckets_ . offset ( ( bucket ) as isize ) ) = ( * this ) . head_ ;
} unsafe fn __insert_node ( this: LvalueRef<Self> , __return: *mut (std___cpp2rust_hash_iterator_std_shared_ptr_int___true_, bool) , mut node : *mut std___cpp2rust_hash_node_std_shared_ptr_int__ , ) { let this =  this.as_ptr() as *mut std___cpp2rust_hash_table_std_shared_ptr_int___std_shared_ptr_int___std___cpp2rust_key_of_set_std_shared_ptr_int____std_hash_std_shared_ptr_int____std_equal_to_std_shared_ptr_int____std_allocator_std_shared_ptr_int____true_  ; let mut code : usize = std_hash_std_shared_ptr_int__ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . hash_ ) , LvalueRef ::bind (  (std___cpp2rust_key_of_set_std_shared_ptr_int__::key ( LvalueRef ::bind ( & ( * node ) . value ) , ) ).as_ptr() as *const std_shared_ptr_int_   ) , ) ;
;
;
{ { let mut found : *mut std___cpp2rust_hash_node_std_shared_ptr_int__ = std___cpp2rust_hash_table_std_shared_ptr_int___std_shared_ptr_int___std___cpp2rust_key_of_set_std_shared_ptr_int____std_hash_std_shared_ptr_int____std_equal_to_std_shared_ptr_int____std_allocator_std_shared_ptr_int____true_::__find_97_class_std_shared_ptr_int_ ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind (  (std___cpp2rust_key_of_set_std_shared_ptr_int__::key ( LvalueRef ::bind ( & ( * node ) . value ) , ) ).as_ptr() as *const std_shared_ptr_int_   ) , code , ) ;
;
;
if ! ( found ).is_null() { std___cpp2rust_hash_table_std_shared_ptr_int___std_shared_ptr_int___std___cpp2rust_key_of_set_std_shared_ptr_int____std_hash_std_shared_ptr_int____std_equal_to_std_shared_ptr_int____std_allocator_std_shared_ptr_int____true_::__delete ( LvalueRef::bind(( this ) .cast_const() ) , node , ) ;
__return .write ( ( { let mut __v: std___cpp2rust_hash_iterator_std_shared_ptr_int___true_  = ZeroInitialization::zero_init(); std___cpp2rust_hash_iterator_std_shared_ptr_int___true_::constructor_2(&raw mut __v,  base_ptr!(found , __base) as *mut std___cpp2rust_hash_link   ) ;
__v }  ,  false  ) ) ;
return ;
;
} } __return .write ( ( std___cpp2rust_hash_table_std_shared_ptr_int___std_shared_ptr_int___std___cpp2rust_key_of_set_std_shared_ptr_int____std_hash_std_shared_ptr_int____std_equal_to_std_shared_ptr_int____std_allocator_std_shared_ptr_int____true_::__attach ( LvalueRef::bind(this ) , node , code , std::ptr::null_mut() , )  ,  true  ) ) ;
return ;
;
} panic!("ub: non-void function does not return a value") } unsafe fn __rehash ( this: LvalueRef<Self> , mut count : usize , ) { let this =  this.as_ptr() as *mut std___cpp2rust_hash_table_std_shared_ptr_int___std_shared_ptr_int___std___cpp2rust_key_of_set_std_shared_ptr_int____std_hash_std_shared_ptr_int____std_equal_to_std_shared_ptr_int____std_allocator_std_shared_ptr_int____true_  ; let mut link : *mut std___cpp2rust_hash_link = ( * ( * this ) . head_ ) . next ;
;
;
( * ( * this ) . head_ ) . next = std::ptr::null_mut() ;
std___cpp2rust_hash_table_std_shared_ptr_int___std_shared_ptr_int___std___cpp2rust_key_of_set_std_shared_ptr_int____std_hash_std_shared_ptr_int____std_equal_to_std_shared_ptr_int____std_allocator_std_shared_ptr_int____true_::__reset_buckets ( LvalueRef::bind(this ) , count , ) ;
let mut previous : *mut std___cpp2rust_hash_link = std::ptr::null_mut() ;
;
;
let mut previous_bucket : usize = 0_usize ;
;
;
'loop_: while ! ( ( link ).is_null() ) { let mut next : *mut std___cpp2rust_hash_link = ( * link ) . next ;
;
;
let mut bucket : usize = std___cpp2rust_hash_table_std_shared_ptr_int___std_shared_ptr_int___std___cpp2rust_key_of_set_std_shared_ptr_int____std_hash_std_shared_ptr_int____std_equal_to_std_shared_ptr_int____std_allocator_std_shared_ptr_int____true_::__bucket ( LvalueRef::bind(( this ) .cast_const() ) , ( link ) .cast_const() , ) ;
;
;
{ std___cpp2rust_hash_table_std_shared_ptr_int___std_shared_ptr_int___std___cpp2rust_key_of_set_std_shared_ptr_int____std_hash_std_shared_ptr_int____std_equal_to_std_shared_ptr_int____std_allocator_std_shared_ptr_int____true_::__link_first ( LvalueRef::bind(this ) , link , bucket , ) ;
} previous = link ;
previous_bucket = bucket ;
link = next ;
} } unsafe fn __reset_buckets ( this: LvalueRef<Self> , mut count : usize , ) { let this =  this.as_ptr() as *mut std___cpp2rust_hash_table_std_shared_ptr_int___std_shared_ptr_int___std___cpp2rust_key_of_set_std_shared_ptr_int____std_hash_std_shared_ptr_int____std_equal_to_std_shared_ptr_int____std_allocator_std_shared_ptr_int____true_  ; if (   ( count ) != ( ( * this ) . bucket_count_ )   ) || ( ( ( * this ) . buckets_ ).is_null() ) { { let __p = ( * this ) . buckets_ ;
if !__p.is_null() { ::std::mem::drop(Box::from_raw(
          ::std::slice::from_raw_parts_mut(__p,
            libcc2rs::malloc_usable_size(__p as *mut ::libc::c_void) /
            ::std::mem::size_of::<*mut std___cpp2rust_hash_link >()))) } } ;
( * this ) . buckets_ = Box::leak((0..checked_array_size_70 ( count , ) ).map(|_| std::ptr::null_mut()).collect::<Box<[*mut std___cpp2rust_hash_link ]>>()) .as_mut_ptr() ;
( * this ) . bucket_count_ = count ;
} { let mut i : usize = 0_usize ;
;
;
'loop_: while   ( i ) < ( count )   { 'for_body: { ( * ( * this ) . buckets_ . offset ( ( i ) as isize ) ) = std::ptr::null_mut() ;
} i .prefix_inc() ;
} } } unsafe fn __reset ( this: LvalueRef<Self> , mut count : usize , ) { let this =  this.as_ptr() as *mut std___cpp2rust_hash_table_std_shared_ptr_int___std_shared_ptr_int___std___cpp2rust_key_of_set_std_shared_ptr_int____std_hash_std_shared_ptr_int____std_equal_to_std_shared_ptr_int____std_allocator_std_shared_ptr_int____true_  ; ( * ( * this ) . head_ ) . next = std::ptr::null_mut() ;
( * this ) . size_ = 0_usize ;
std___cpp2rust_hash_table_std_shared_ptr_int___std_shared_ptr_int___std___cpp2rust_key_of_set_std_shared_ptr_int____std_hash_std_shared_ptr_int____std_equal_to_std_shared_ptr_int____std_allocator_std_shared_ptr_int____true_::__reset_buckets ( LvalueRef::bind(this ) , count , ) ;
} unsafe fn __destroy ( this: LvalueRef<Self> , ) { let this =  this.as_ptr() as *mut std___cpp2rust_hash_table_std_shared_ptr_int___std_shared_ptr_int___std___cpp2rust_key_of_set_std_shared_ptr_int____std_hash_std_shared_ptr_int____std_equal_to_std_shared_ptr_int____std_allocator_std_shared_ptr_int____true_  ; let mut link : *mut std___cpp2rust_hash_link = ( * ( * this ) . head_ ) . next ;
;
;
'loop_: while ! ( ( link ).is_null() ) { let mut next : *mut std___cpp2rust_hash_link = ( * link ) . next ;
;
;
std___cpp2rust_hash_table_std_shared_ptr_int___std_shared_ptr_int___std___cpp2rust_key_of_set_std_shared_ptr_int____std_hash_std_shared_ptr_int____std_equal_to_std_shared_ptr_int____std_allocator_std_shared_ptr_int____true_::__delete ( LvalueRef::bind(( this ) .cast_const() ) ,  derived_ptr!(link , std___cpp2rust_hash_node_std_shared_ptr_int__, __base) as *mut std___cpp2rust_hash_node_std_shared_ptr_int__   , ) ;
link = next ;
} ( * ( * this ) . head_ ) . next = std::ptr::null_mut() ;
} unsafe fn __copy_from ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_hash_table_std_shared_ptr_int___std_shared_ptr_int___std___cpp2rust_key_of_set_std_shared_ptr_int____std_hash_std_shared_ptr_int____std_equal_to_std_shared_ptr_int____std_allocator_std_shared_ptr_int____true_ >>, ) { let this =  this.as_ptr() as *mut std___cpp2rust_hash_table_std_shared_ptr_int___std_shared_ptr_int___std___cpp2rust_key_of_set_std_shared_ptr_int____std_hash_std_shared_ptr_int____std_equal_to_std_shared_ptr_int____std_allocator_std_shared_ptr_int____true_  ; let other =  other.as_ptr() as *const std___cpp2rust_hash_table_std_shared_ptr_int___std_shared_ptr_int___std___cpp2rust_key_of_set_std_shared_ptr_int____std_hash_std_shared_ptr_int____std_equal_to_std_shared_ptr_int____std_allocator_std_shared_ptr_int____true_  ; std___cpp2rust_hash_table_std_shared_ptr_int___std_shared_ptr_int___std___cpp2rust_key_of_set_std_shared_ptr_int____std_hash_std_shared_ptr_int____std_equal_to_std_shared_ptr_int____std_allocator_std_shared_ptr_int____true_::__reset ( LvalueRef::bind(this ) , ( * other ) . bucket_count_ , ) ;
let mut last : *mut std___cpp2rust_hash_link = ( * this ) . head_ ;
;
;
{ let mut link : *mut std___cpp2rust_hash_link = ( * ( * other ) . head_ ) . next ;
;
;
'loop_: while ! ( ( link ).is_null() ) { 'for_body: { let mut node : *mut std___cpp2rust_hash_node_std_shared_ptr_int__ = std___cpp2rust_hash_table_std_shared_ptr_int___std_shared_ptr_int___std___cpp2rust_key_of_set_std_shared_ptr_int____std_hash_std_shared_ptr_int____std_equal_to_std_shared_ptr_int____std_allocator_std_shared_ptr_int____true_::__new_83_class_std_shared_ptr_int__ref ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind ( & mut ( * (derived_ptr!(link , std___cpp2rust_hash_node_std_shared_ptr_int__, __base) as *mut std___cpp2rust_hash_node_std_shared_ptr_int__ ) ) . value ) , ) ;
;
;
( * node ) . code = ( * (derived_ptr!(link , std___cpp2rust_hash_node_std_shared_ptr_int__, __base) as *mut std___cpp2rust_hash_node_std_shared_ptr_int__ ) ) . code ;
( * last ) . next =  base_ptr!(node , __base) as *mut std___cpp2rust_hash_link   ;
let mut bucket : usize = std___cpp2rust_hash_table_std_shared_ptr_int___std_shared_ptr_int___std___cpp2rust_key_of_set_std_shared_ptr_int____std_hash_std_shared_ptr_int____std_equal_to_std_shared_ptr_int____std_allocator_std_shared_ptr_int____true_::__bucket ( LvalueRef::bind(( this ) .cast_const() ) ,  base_ptr!(node , __base) as *const std___cpp2rust_hash_link   , ) ;
;
;
if (   * ( * this ) . buckets_ . offset ( ( bucket ) as isize )   ).is_null() { ( * ( * this ) . buckets_ . offset ( ( bucket ) as isize ) ) = last ;
} last =  base_ptr!(node , __base) as *mut std___cpp2rust_hash_link   ;
} link = ( * link ) . next ;
} } ( * this ) . size_ = ( * other ) . size_ ;
( * this ) . max_load_factor_ = ( * other ) . max_load_factor_ ;
( * this ) . next_resize_ = ( * other ) . next_resize_ ;
} unsafe fn __new_83_const_class_std_shared_ptr_int__ref ( this: LvalueRef<Const<Self>> , args: LvalueRef<Const<std_shared_ptr_int_ >>, ) -> *mut std___cpp2rust_hash_node_std_shared_ptr_int__ { let this =  this.as_ptr() as *const std___cpp2rust_hash_table_std_shared_ptr_int___std_shared_ptr_int___std___cpp2rust_key_of_set_std_shared_ptr_int____std_hash_std_shared_ptr_int____std_equal_to_std_shared_ptr_int____std_allocator_std_shared_ptr_int____true_  ; let args =  args.as_ptr() as *const std_shared_ptr_int_  ; return __cpp2rust_new_node_2 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , LvalueRef ::bind ( args ) , ) ;
} unsafe fn __new_83_class_std_shared_ptr_int__ref ( this: LvalueRef<Const<Self>> , args: LvalueRef<std_shared_ptr_int_ >, ) -> *mut std___cpp2rust_hash_node_std_shared_ptr_int__ { let this =  this.as_ptr() as *const std___cpp2rust_hash_table_std_shared_ptr_int___std_shared_ptr_int___std___cpp2rust_key_of_set_std_shared_ptr_int____std_hash_std_shared_ptr_int____std_equal_to_std_shared_ptr_int____std_allocator_std_shared_ptr_int____true_  ; let args =  args.as_ptr() as *mut std_shared_ptr_int_  ; return __cpp2rust_new_node_5 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , LvalueRef ::bind ( args ) , ) ;
} unsafe fn __new_83_class_std_shared_ptr_int_ ( this: LvalueRef<Const<Self>> , args: RvalueRef<std_shared_ptr_int_ >, ) -> *mut std___cpp2rust_hash_node_std_shared_ptr_int__ { let this =  this.as_ptr() as *const std___cpp2rust_hash_table_std_shared_ptr_int___std_shared_ptr_int___std___cpp2rust_key_of_set_std_shared_ptr_int____std_hash_std_shared_ptr_int____std_equal_to_std_shared_ptr_int____std_allocator_std_shared_ptr_int____true_  ; let args =  args.as_ptr() as *mut std_shared_ptr_int_  ; return __cpp2rust_new_node_6 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , RvalueRef ::bind ( args ) , ) ;
} unsafe fn __insert_all_86_const_class_std_shared_ptr_int__ptr ( this: LvalueRef<Self> , mut first : *const std_shared_ptr_int_ , mut last : *const std_shared_ptr_int_ , mut buckets : usize , ) { let this =  this.as_ptr() as *mut std___cpp2rust_hash_table_std_shared_ptr_int___std_shared_ptr_int___std___cpp2rust_key_of_set_std_shared_ptr_int____std_hash_std_shared_ptr_int____std_equal_to_std_shared_ptr_int____std_allocator_std_shared_ptr_int____true_  ; { } ( { let __object = this ; let _count: usize  = std___cpp2rust_hash_table_std_shared_ptr_int___std_shared_ptr_int___std___cpp2rust_key_of_set_std_shared_ptr_int____std_hash_std_shared_ptr_int____std_equal_to_std_shared_ptr_int____std_allocator_std_shared_ptr_int____true_::__next_bucket_count ( LvalueRef::bind(this ) , buckets , ) ; std___cpp2rust_hash_table_std_shared_ptr_int___std_shared_ptr_int___std___cpp2rust_key_of_set_std_shared_ptr_int____std_hash_std_shared_ptr_int____std_equal_to_std_shared_ptr_int____std_allocator_std_shared_ptr_int____true_::__reset ( LvalueRef::bind(__object) , _count , ) } ) ;
'loop_: while   ( first ) != ( last )   { { let mut __v: (std___cpp2rust_hash_iterator_std_shared_ptr_int___true_, bool)  = ZeroInitialization::zero_init(); std___cpp2rust_hash_table_std_shared_ptr_int___std_shared_ptr_int___std___cpp2rust_key_of_set_std_shared_ptr_int____std_hash_std_shared_ptr_int____std_equal_to_std_shared_ptr_int____std_allocator_std_shared_ptr_int____true_::insert_41 ( LvalueRef::bind(this ) , &raw mut __v , LvalueRef ::bind ( & ( * first ) ) , ) ;
} ;
first .prefix_inc() ;
} } unsafe fn __find_97_class_std_shared_ptr_int_ ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<std_shared_ptr_int_ >>, mut code : usize , ) -> *mut std___cpp2rust_hash_node_std_shared_ptr_int__ { let this =  this.as_ptr() as *const std___cpp2rust_hash_table_std_shared_ptr_int___std_shared_ptr_int___std___cpp2rust_key_of_set_std_shared_ptr_int____std_hash_std_shared_ptr_int____std_equal_to_std_shared_ptr_int____std_allocator_std_shared_ptr_int____true_  ; let key =  key.as_ptr() as *const std_shared_ptr_int_  ; let mut bucket : usize = ( code ) . wrapping_rem ( ( * this ) . bucket_count_ ) ;
;
;
if (   * ( * this ) . buckets_ . offset ( ( bucket ) as isize )   ).is_null() { return std::ptr::null_mut() ;
} let mut link : *mut std___cpp2rust_hash_link = ( * ( * ( * this ) . buckets_ . offset ( ( bucket ) as isize ) ) ) . next ;
;
;
'loop_: while ( ! ( ( link ).is_null() ) ) && (   ( std___cpp2rust_hash_table_std_shared_ptr_int___std_shared_ptr_int___std___cpp2rust_key_of_set_std_shared_ptr_int____std_hash_std_shared_ptr_int____std_equal_to_std_shared_ptr_int____std_allocator_std_shared_ptr_int____true_::__bucket ( LvalueRef::bind(this ) , ( link ) .cast_const() , ) ) == ( bucket )   ) { let mut node : *mut std___cpp2rust_hash_node_std_shared_ptr_int__ =  derived_ptr!(link , std___cpp2rust_hash_node_std_shared_ptr_int__, __base) as *mut std___cpp2rust_hash_node_std_shared_ptr_int__   ;
;
;
if (   ( ( * node ) . code ) == ( code )   ) && ( std_equal_to_std_shared_ptr_int__ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . equal_ ) , LvalueRef ::bind ( key ) , LvalueRef ::bind (  (std___cpp2rust_hash_table_std_shared_ptr_int___std_shared_ptr_int___std___cpp2rust_key_of_set_std_shared_ptr_int____std_hash_std_shared_ptr_int____std_equal_to_std_shared_ptr_int____std_allocator_std_shared_ptr_int____true_::__key ( ( link ) .cast_const() , ) ).as_ptr() as *const std_shared_ptr_int_   ) , ) ) { return node ;
} link = ( * link ) . next ;
} return std::ptr::null_mut() ;
} }
impl Destructible for std___cpp2rust_hash_table_std_shared_ptr_int___std_shared_ptr_int___std___cpp2rust_key_of_set_std_shared_ptr_int____std_hash_std_shared_ptr_int____std_equal_to_std_shared_ptr_int____std_allocator_std_shared_ptr_int____true_ { unsafe fn destroy ( this: LvalueRef<Self> , ) { let _noexcept = ::libcc2rs::NoExcept::new(); let this =  this.as_ptr() as *mut std___cpp2rust_hash_table_std_shared_ptr_int___std_shared_ptr_int___std___cpp2rust_key_of_set_std_shared_ptr_int____std_hash_std_shared_ptr_int____std_equal_to_std_shared_ptr_int____std_allocator_std_shared_ptr_int____true_  ; std___cpp2rust_hash_table_std_shared_ptr_int___std_shared_ptr_int___std___cpp2rust_key_of_set_std_shared_ptr_int____std_hash_std_shared_ptr_int____std_equal_to_std_shared_ptr_int____std_allocator_std_shared_ptr_int____true_::__destroy ( LvalueRef::bind(this ) , ) ;
{ let __p = ( * this ) . buckets_ ;
if !__p.is_null() { ::std::mem::drop(Box::from_raw(
          ::std::slice::from_raw_parts_mut(__p,
            libcc2rs::malloc_usable_size(__p as *mut ::libc::c_void) /
            ::std::mem::size_of::<*mut std___cpp2rust_hash_link >()))) } } ;
{ let __p = ( * this ) . head_ ;
if !__p.is_null() { ::std::mem::drop(Box::from_raw(__p)) } } ;
Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).allocator_));
} }
impl CopyAssignable for std___cpp2rust_hash_table_std_shared_ptr_int___std_shared_ptr_int___std___cpp2rust_key_of_set_std_shared_ptr_int____std_hash_std_shared_ptr_int____std_equal_to_std_shared_ptr_int____std_allocator_std_shared_ptr_int____true_ { unsafe fn copy_assign ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_hash_table_std_shared_ptr_int___std_shared_ptr_int___std___cpp2rust_key_of_set_std_shared_ptr_int____std_hash_std_shared_ptr_int____std_equal_to_std_shared_ptr_int____std_allocator_std_shared_ptr_int____true_ >>, ) -> LvalueRef<std___cpp2rust_hash_table_std_shared_ptr_int___std_shared_ptr_int___std___cpp2rust_key_of_set_std_shared_ptr_int____std_hash_std_shared_ptr_int____std_equal_to_std_shared_ptr_int____std_allocator_std_shared_ptr_int____true_ > { let this =  this.as_ptr() as *mut std___cpp2rust_hash_table_std_shared_ptr_int___std_shared_ptr_int___std___cpp2rust_key_of_set_std_shared_ptr_int____std_hash_std_shared_ptr_int____std_equal_to_std_shared_ptr_int____std_allocator_std_shared_ptr_int____true_  ; let other =  other.as_ptr() as *const std___cpp2rust_hash_table_std_shared_ptr_int___std_shared_ptr_int___std___cpp2rust_key_of_set_std_shared_ptr_int____std_hash_std_shared_ptr_int____std_equal_to_std_shared_ptr_int____std_allocator_std_shared_ptr_int____true_  ; if   ( ( this ) .cast_const() ) != (   other   )   { std___cpp2rust_hash_table_std_shared_ptr_int___std_shared_ptr_int___std___cpp2rust_key_of_set_std_shared_ptr_int____std_hash_std_shared_ptr_int____std_equal_to_std_shared_ptr_int____std_allocator_std_shared_ptr_int____true_::__destroy ( LvalueRef::bind(this ) , ) ;
_ = ( &raw const ( * this ) . hash_ , ( * other ) . hash_ ) ;
_ = ( &raw const ( * this ) . equal_ , ( * other ) . equal_ ) ;
  { let _allocator: *mut CxxAllocator<std_shared_ptr_int_>  = & mut ( * this ) . allocator_ ; let _other: *const CxxAllocator<std_shared_ptr_int_>  = & ( * other ) . allocator_ ; __cpp2rust_copy_allocator_18 ( LvalueRef ::bind ( _allocator ) , LvalueRef ::bind ( _other ) , ) }   ;
std___cpp2rust_hash_table_std_shared_ptr_int___std_shared_ptr_int___std___cpp2rust_key_of_set_std_shared_ptr_int____std_hash_std_shared_ptr_int____std_equal_to_std_shared_ptr_int____std_allocator_std_shared_ptr_int____true_::__copy_from ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
} return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
impl MoveAssignable for std___cpp2rust_hash_table_std_shared_ptr_int___std_shared_ptr_int___std___cpp2rust_key_of_set_std_shared_ptr_int____std_hash_std_shared_ptr_int____std_equal_to_std_shared_ptr_int____std_allocator_std_shared_ptr_int____true_ { unsafe fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_hash_table_std_shared_ptr_int___std_shared_ptr_int___std___cpp2rust_key_of_set_std_shared_ptr_int____std_hash_std_shared_ptr_int____std_equal_to_std_shared_ptr_int____std_allocator_std_shared_ptr_int____true_ >, ) -> LvalueRef<std___cpp2rust_hash_table_std_shared_ptr_int___std_shared_ptr_int___std___cpp2rust_key_of_set_std_shared_ptr_int____std_hash_std_shared_ptr_int____std_equal_to_std_shared_ptr_int____std_allocator_std_shared_ptr_int____true_ > { let this =  this.as_ptr() as *mut std___cpp2rust_hash_table_std_shared_ptr_int___std_shared_ptr_int___std___cpp2rust_key_of_set_std_shared_ptr_int____std_hash_std_shared_ptr_int____std_equal_to_std_shared_ptr_int____std_allocator_std_shared_ptr_int____true_  ; let other =  other.as_ptr() as *mut std___cpp2rust_hash_table_std_shared_ptr_int___std_shared_ptr_int___std___cpp2rust_key_of_set_std_shared_ptr_int____std_hash_std_shared_ptr_int____std_equal_to_std_shared_ptr_int____std_allocator_std_shared_ptr_int____true_  ; if   ( this ) != (   other   )   { std___cpp2rust_hash_table_std_shared_ptr_int___std_shared_ptr_int___std___cpp2rust_key_of_set_std_shared_ptr_int____std_hash_std_shared_ptr_int____std_equal_to_std_shared_ptr_int____std_allocator_std_shared_ptr_int____true_::clear ( LvalueRef::bind(this ) , ) ;
if   { let _a: *const CxxAllocator<std_shared_ptr_int_>  = & ( * this ) . allocator_ ; let _b: *const CxxAllocator<std_shared_ptr_int_>  = & ( * other ) . allocator_ ; __cpp2rust_takes_memory_14 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( _b ) , ) }   {   { let _allocator: *mut CxxAllocator<std_shared_ptr_int_>  = & mut ( * this ) . allocator_ ; let _other: *mut CxxAllocator<std_shared_ptr_int_>  = & mut ( * other ) . allocator_ ; __cpp2rust_move_allocator_16 ( LvalueRef ::bind ( _allocator ) , LvalueRef ::bind ( _other ) , ) }   ;
std___cpp2rust_hash_table_std_shared_ptr_int___std_shared_ptr_int___std___cpp2rust_key_of_set_std_shared_ptr_int____std_hash_std_shared_ptr_int____std_equal_to_std_shared_ptr_int____std_allocator_std_shared_ptr_int____true_::__swap ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
( * other ) . next_resize_ = 0_usize ;
std___cpp2rust_hash_table_std_shared_ptr_int___std_shared_ptr_int___std___cpp2rust_key_of_set_std_shared_ptr_int____std_hash_std_shared_ptr_int____std_equal_to_std_shared_ptr_int____std_allocator_std_shared_ptr_int____true_::__reset ( LvalueRef::bind(&raw mut ( * other ) ) , 1_usize , ) ;
} else { std___cpp2rust_hash_table_std_shared_ptr_int___std_shared_ptr_int___std___cpp2rust_key_of_set_std_shared_ptr_int____std_hash_std_shared_ptr_int____std_equal_to_std_shared_ptr_int____std_allocator_std_shared_ptr_int____true_::__take ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
} } return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
static mut small_67: std::cell::LazyCell<[u32; 14]> = std::cell::LazyCell::new(|| unsafe {
    [
        1_u32, 2_u32, 2_u32, 3_u32, 5_u32, 5_u32, 7_u32, 7_u32, 11_u32, 11_u32, 11_u32, 11_u32,
        13_u32, 13_u32,
    ]
});
static mut primes_68: std::cell::LazyCell<[u32; 239]> = std::cell::LazyCell::new(|| unsafe {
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
pub struct std_unordered_set_std_shared_ptr_int___std_hash_std_shared_ptr_int____std_equal_to_std_shared_ptr_int____std_allocator_std_shared_ptr_int___ { pub __base : std___cpp2rust_hash_table_std_shared_ptr_int___std_shared_ptr_int___std___cpp2rust_key_of_set_std_shared_ptr_int____std_hash_std_shared_ptr_int____std_equal_to_std_shared_ptr_int____std_allocator_std_shared_ptr_int____true_ , }
impl std_unordered_set_std_shared_ptr_int___std_hash_std_shared_ptr_int____std_equal_to_std_shared_ptr_int____std_allocator_std_shared_ptr_int___ { pub unsafe fn constructor_3(this: *mut Self, _a0: LvalueRef<Const<std_unordered_set_std_shared_ptr_int___std_hash_std_shared_ptr_int____std_equal_to_std_shared_ptr_int____std_allocator_std_shared_ptr_int___ >>, ) { let _a0 =  _a0.as_ptr() as *const std_unordered_set_std_shared_ptr_int___std_hash_std_shared_ptr_int____std_equal_to_std_shared_ptr_int____std_allocator_std_shared_ptr_int___  ; std___cpp2rust_hash_table_std_shared_ptr_int___std_shared_ptr_int___std___cpp2rust_key_of_set_std_shared_ptr_int____std_hash_std_shared_ptr_int____std_equal_to_std_shared_ptr_int____std_allocator_std_shared_ptr_int____true_::constructor_13(&raw mut (*this).__base, LvalueRef::bind(& ( * _a0 ) . __base )) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
 } }); } pub unsafe fn constructor_4(this: *mut Self, _a0: RvalueRef<std_unordered_set_std_shared_ptr_int___std_hash_std_shared_ptr_int____std_equal_to_std_shared_ptr_int____std_allocator_std_shared_ptr_int___ >, ) { let _a0 =  _a0.as_ptr() as *mut std_unordered_set_std_shared_ptr_int___std_hash_std_shared_ptr_int____std_equal_to_std_shared_ptr_int____std_allocator_std_shared_ptr_int___  ; std___cpp2rust_hash_table_std_shared_ptr_int___std_shared_ptr_int___std___cpp2rust_key_of_set_std_shared_ptr_int____std_hash_std_shared_ptr_int____std_equal_to_std_shared_ptr_int____std_allocator_std_shared_ptr_int____true_::constructor_15(&raw mut (*this).__base, RvalueRef::bind(& mut ( * _a0 ) . __base )) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
 } }); } pub unsafe fn constructor_13(this: *mut Self, __a0: ParameterObject<CxxInitializerList<std_shared_ptr_int_> >, mut __a1: usize , __a2: LvalueRef<Const<std_hash_std_shared_ptr_int__ >>, __a3: LvalueRef<Const<std_equal_to_std_shared_ptr_int__ >>, __a4: LvalueRef<Const<CxxAllocator<std_shared_ptr_int_> >>, ) { let __a0 =  __a0.as_ptr() as *mut CxxInitializerList<std_shared_ptr_int_>  ; let __a2 =  __a2.as_ptr() as *const std_hash_std_shared_ptr_int__  ; let __a3 =  __a3.as_ptr() as *const std_equal_to_std_shared_ptr_int__  ; let __a4 =  __a4.as_ptr() as *const CxxAllocator<std_shared_ptr_int_>  ; std___cpp2rust_hash_table_std_shared_ptr_int___std_shared_ptr_int___std___cpp2rust_key_of_set_std_shared_ptr_int____std_hash_std_shared_ptr_int____std_equal_to_std_shared_ptr_int____std_allocator_std_shared_ptr_int____true_::constructor_9(&raw mut (*this).__base, ParameterObject::bind(__a0) , __a1 , LvalueRef::bind(__a2 ), LvalueRef::bind(__a3 ), LvalueRef::bind(__a4 )) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
 } }); } }
#[repr(C)]
#[derive(TypeTraits, CppRecord, Destructible, Memberwise, MoveAssignable)]
#[virtual_delete]
#[memberwise(copy_assign)]
pub struct Shape {
    pub __vptr: VPtr<Shape_VTable>,
}
pub struct Shape_VTable {
    pub __type: TypeInfo,
    pub __cast: unsafe fn(*mut Shape, ::std::any::TypeId) -> *mut (),
    pub __delete: unsafe fn(*mut Shape),
    pub __destroy: unsafe fn(*mut Shape),
    pub sides: unsafe fn(LvalueRef<Const<Shape>>) -> i32,
}
impl Shape {
    const __VTABLE_0: Shape_VTable = Shape_VTable {
        __type: TypeInfo::of::<Shape>(c"5Shape"),
        __cast: |__this, __type| unsafe {
            let __p = __this;
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |_| pure_virtual_call(),
        __destroy: |_| pure_virtual_call(),
        sides: |__this| pure_virtual_call(),
    };
    pub unsafe fn sides_virtual(this: LvalueRef<Const<Shape>>) -> i32 {
        let __f = (*(this.as_ptr() as *const Shape)).__vptr.get().sides;
        __f(this)
    }
}
impl Shape {
    unsafe fn delete_virtual(__p: *mut Shape) {
        let __p = __p as *mut Shape;
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl Shape {
    unsafe fn destroy_virtual(this: LvalueRef<Shape>) {
        let __p = this.as_ptr() as *mut Shape;
        let __p = __p as *mut Shape;
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl Shape {
    pub unsafe fn constructor_2(this: *mut Self, _a0: LvalueRef<Const<Shape>>) {
        let _a0 = _a0.as_ptr() as *const Shape;
        (&raw mut (*this).__vptr).write(VPtr::new(&Shape::__VTABLE_0));
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).__vptr).write(VPtr::new(&Shape::__VTABLE_0));
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
pub struct Square {
    pub __base: Shape,
}
impl Square {
    const __VTABLE_0: Shape_VTable = Shape_VTable {
        __type: TypeInfo::of::<Square>(c"6Square"),
        __cast: |__this, __type| unsafe {
            let __p = derived_ptr!(__this, Square, __base) as *mut Square;
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<Square>() {
                return __p.cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |__this| unsafe {
            let __p = derived_ptr!(__this, Square, __base) as *mut Square;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
            ::std::mem::drop(Box::from_raw(__p));
        },
        __destroy: |__this| unsafe {
            let __p = derived_ptr!(__this, Square, __base) as *mut Square;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        sides: |__this| unsafe {
            Square::sides(LvalueRef::bind(derived_ptr!(
                __this.as_ptr() as *const Shape,
                Square,
                __base
            ) as *const Square))
        },
    };
    pub unsafe fn sides_virtual(this: LvalueRef<Const<Square>>) -> i32 {
        Shape::sides_virtual(LvalueRef::bind(
            base_ptr!(this.as_ptr() as *const Square, __base) as *const Shape,
        ))
    }
}
impl Square {
    unsafe fn delete_virtual(__p: *mut Square) {
        let __p = base_ptr!(__p, __base) as *mut Shape;
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl Square {
    unsafe fn destroy_virtual(this: LvalueRef<Square>) {
        let __p = this.as_ptr() as *mut Square;
        let __p = base_ptr!(__p, __base) as *mut Shape;
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl Square {
    pub unsafe fn sides(this: LvalueRef<Const<Self>>) -> i32 {
        let this = this.as_ptr() as *const Square;
        return 4;
    }
    pub unsafe fn constructor_2(this: *mut Self, _a0: LvalueRef<Const<Square>>) {
        let _a0 = _a0.as_ptr() as *const Square;
        Shape::constructor_2(&raw mut (*this).__base, LvalueRef::bind(&(*_a0).__base));
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&Square::__VTABLE_0));
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        Shape::constructor_1(&raw mut (*this).__base);
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&Square::__VTABLE_0));
    }
}
impl Destructible for Square {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.as_ptr() as *mut Square;
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&Square::__VTABLE_0));
        libc::puts(c"~Square".as_ptr());
    }
    unsafe fn delete_object(this: *mut Self) {
        Self::delete_virtual(this)
    }
}
#[repr(C)]
#[derive(TypeTraits, CppRecord)]
pub struct Tree_ {
    pub v: i32,
    pub l: std_unique_ptr_Tree__std_default_delete_Tree__,
    pub r: std_unique_ptr_Tree__std_default_delete_Tree__,
    pub up: std_weak_ptr_Tree_,
}
impl Tree_ {
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).v).write(0_i32);
        std_unique_ptr_Tree__std_default_delete_Tree__::construct_1(&raw mut (*this).l);
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).l));
            }
        });
        std_unique_ptr_Tree__std_default_delete_Tree__::construct_1(&raw mut (*this).r);
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).r));
            }
        });
        (&raw mut (*this).up).write(<std_weak_ptr_Tree_>::default());
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).up));
            }
        });
    }
}
impl Destructible for Tree_ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.as_ptr() as *mut Tree_;
        libc::printf(c"~T%d ".as_ptr() as *const libc::c_char, (*this).v);
        Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).up));
        Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).r));
        Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).l));
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct Count {
    pub n: *mut i32,
}
impl Count {
    pub unsafe fn operator_call_1_int(this: LvalueRef<Const<Self>>, mut p: *mut i32) {
        let this = this.as_ptr() as *const Count;
        (*(*this).n).prefix_inc();
        {
            let __p = p;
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
pub struct Alloc_std_basic_string_char__std_char_traits_char___std_allocator_char___ {
    __empty: EmptyObject,
}
impl Alloc_std_basic_string_char__std_char_traits_char___std_allocator_char___ {
    pub unsafe fn constructor_1(this: *mut Self) {
        _ = <Self as Default>::default();
    }
    pub unsafe fn allocate(this: LvalueRef<Self>, mut n: usize) -> *mut Vec<libc::c_char> {
        let this = this.as_ptr()
            as *mut Alloc_std_basic_string_char__std_char_traits_char___std_allocator_char___;
        libc::printf(c"alloc %d\n".as_ptr() as *const libc::c_char, n as i32);
        return {
            temporary!(__tmp_16: CxxAllocator<Vec<libc::c_char>> = ZeroInitialization::zero_init());
            <CxxAllocator<Vec<libc::c_char>> as Cpp17Allocator>::allocate(
                (temporary!(__tmp_16 = CxxAllocator::zero_init())).bind_lvalue(),
                n,
            )
        };
    }
    pub unsafe fn deallocate(this: LvalueRef<Self>, mut p: *mut Vec<libc::c_char>, mut n: usize) {
        let this = this.as_ptr()
            as *mut Alloc_std_basic_string_char__std_char_traits_char___std_allocator_char___;
        libc::printf(c"free %d\n".as_ptr() as *const libc::c_char, n as i32);
        {
            temporary!(__tmp_17: CxxAllocator<Vec<libc::c_char>> = ZeroInitialization::zero_init());
            <CxxAllocator<Vec<libc::c_char>> as Cpp17Allocator>::deallocate(
                (temporary!(__tmp_17 = CxxAllocator::zero_init())).bind_lvalue(),
                p,
                n,
            )
        };
    }
}
impl Default for Alloc_std_basic_string_char__std_char_traits_char___std_allocator_char___ {
    fn default() -> Self {
        unsafe {
            Alloc_std_basic_string_char__std_char_traits_char___std_allocator_char___ {
                __empty: EmptyObject::new(),
            }
        }
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct Thrower {
    __empty: EmptyObject,
}
impl Thrower {
    pub unsafe fn constructor_1(this: *mut Self) {
        ::libcc2rs::throw_unsafe(
            Box::leak(Box::new(5)) as *mut i32,
            "int",
            [("i", |__p| Box::new(__p))],
        );
    }
}
pub unsafe fn make_71(__return: *mut std_unique_ptr_Shape__std_default_delete_Shape__) {
    {
        temporary!(__tmp_18: std_unique_ptr_Square__std_default_delete_Square__ = ZeroInitialization::zero_init());
        std_unique_ptr_Shape__std_default_delete_Shape__::constructor_7_2(
            __return,
            RvalueRef::bind(temporary!(__tmp_18, make_unique_30(&raw mut __tmp_18,))),
        )
    };
    return;
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    object!(
        shapes,
        CxxVector<std_unique_ptr_Shape__std_default_delete_Shape__>,
        |shapes| Constructor::construct(shapes, ())
    );
    {
        temporary!(__tmp_19: std_unique_ptr_Shape__std_default_delete_Shape__ = ZeroInitialization::zero_init());
        CxxVector::push_back(
            (&mut shapes).bind_lvalue(),
            (temporary!(__tmp_19, make_71(&raw mut __tmp_19,))).bind_rvalue(),
        )
    };
    &mut *CxxVector::emplace_back(
        (&mut shapes).bind_lvalue(),
        (<RvalueRef<*mut Square>>::bind(
            &mut ({
                let __p: *mut Square = Box::leak(Box::new(<Square>::zero_init()));
                Square::constructor_1(__p);
                __p
            }),
        ),),
    );
    libc::printf(
        c"%d\n".as_ptr() as *const libc::c_char,
        Shape::sides_virtual(LvalueRef::bind(
            &raw const (*(std_unique_ptr_Shape__std_default_delete_Shape__::operator_arrow(
                LvalueRef::bind(&raw const (*(shapes).element(1_usize))),
            ))
            .cast_const()),
        )),
    );
    {
        temporary!(__tmp_20: RandomAccessIterator<std_unique_ptr_Shape__std_default_delete_Shape__> = ZeroInitialization::zero_init());
        CxxVector::erase(
            (&mut shapes).bind_lvalue(),
            (temporary!(
                __tmp_20,
                Constructor::construct(
                    &raw mut __tmp_20,
                    ((&mut ((shapes).begin())).bind_lvalue_const(),)
                )
            ))
            .bind_parameter_object(),
        )
    };
    {
        object!(t, std_unique_ptr_Tree__std_default_delete_Tree__, |t| {
            make_unique_31(t)
        });
        (*std_unique_ptr_Tree__std_default_delete_Tree__::operator_arrow(LvalueRef::bind(
            &raw const t,
        )))
        .v = 1;
        std_unique_ptr_Tree__std_default_delete_Tree__::reset(
            LvalueRef::bind(
                &raw mut (*std_unique_ptr_Tree__std_default_delete_Tree__::operator_arrow(
                    LvalueRef::bind(&raw const t),
                ))
                .l,
            ),
            {
                let __p: *mut Tree_ = Box::leak(Box::new(<Tree_>::zero_init()));
                {
                    (&raw mut (*__p).v).write(2);
                    std_unique_ptr_Tree__std_default_delete_Tree__::constructor_2_2(
                        &raw mut (*__p).l,
                        std::ptr::null_mut(),
                    );
                    let _unwind = ::libcc2rs::UnwindGuard::new({
                        let __field = &raw mut (*__p).l;
                        move || {
                            Destructible::destroy(ReferenceBinding::bind_lvalue(__field.add(0)));
                        }
                    });
                    std_unique_ptr_Tree__std_default_delete_Tree__::constructor_2_2(
                        &raw mut (*__p).r,
                        std::ptr::null_mut(),
                    );
                    let _unwind = ::libcc2rs::UnwindGuard::new({
                        let __field = &raw mut (*__p).r;
                        move || {
                            Destructible::destroy(ReferenceBinding::bind_lvalue(__field.add(0)));
                        }
                    });
                    (&raw mut (*__p).up).write(<std_weak_ptr_Tree_>::default());
                    let _unwind = ::libcc2rs::UnwindGuard::new({
                        let __field = &raw mut (*__p).up;
                        move || {
                            Destructible::destroy(ReferenceBinding::bind_lvalue(__field.add(0)));
                        }
                    });
                };
                __p
            },
        );
        {
            temporary!(__tmp_21: std_unique_ptr_Tree__std_default_delete_Tree__ = ZeroInitialization::zero_init());
            {
                temporary!(__tmp_21, make_unique_31(&raw mut __tmp_21,));
                assign!(( * std_unique_ptr_Tree__std_default_delete_Tree__ :: operator_arrow ( LvalueRef::bind(&raw const ( * std_unique_ptr_Tree__std_default_delete_Tree__ :: operator_arrow ( LvalueRef::bind(&raw const t ) , ) ) . l ) , ) ) . r  = RvalueRef(__tmp_21))
            }
        };
        (*std_unique_ptr_Tree__std_default_delete_Tree__::operator_arrow(LvalueRef::bind(
            &raw const (*std_unique_ptr_Tree__std_default_delete_Tree__::operator_arrow(
                LvalueRef::bind(
                    &raw const (*std_unique_ptr_Tree__std_default_delete_Tree__::operator_arrow(
                        LvalueRef::bind(&raw const t),
                    ))
                    .l,
                ),
            ))
            .r,
        )))
        .v = 3;
        object!(
            moved,
            std_unique_ptr_Tree__std_default_delete_Tree__::constructor_6(RvalueRef::bind(
                &mut (*std_unique_ptr_Tree__std_default_delete_Tree__::operator_arrow(
                    LvalueRef::bind(&raw const t),
                ))
                .l
            ))
        );
        libc::printf(
            c"%d %d\n".as_ptr() as *const libc::c_char,
            ({
                let _p: *const std_unique_ptr_Tree__std_default_delete_Tree__ =
                    &(*std_unique_ptr_Tree__std_default_delete_Tree__::operator_arrow(
                        LvalueRef::bind(&raw const t),
                    ))
                    .l;
                operator_eq_29(LvalueRef::bind(_p), std::ptr::null_mut())
            }) as i32,
            (*std_unique_ptr_Tree__std_default_delete_Tree__::operator_arrow(LvalueRef::bind(
                &raw const (*std_unique_ptr_Tree__std_default_delete_Tree__::operator_arrow(
                    LvalueRef::bind(&raw const moved),
                ))
                .r,
            )))
            .v,
        );
    }
    libc::printf(c"\n".as_ptr() as *const libc::c_char);
    let mut n: i32 = 0;
    {
        let mut c: Count = Count {
            n: (&mut n as *mut i32),
        };
        object!(
            a,
            std_unique_ptr_int__Count_::constructor_4_1(
                Box::leak(Box::new(1)) as *mut i32,
                LvalueRef::bind(&c)
            )
        );
        object!(
            b,
            std_unique_ptr_int__Count_ref_::constructor_4_1(
                Box::leak(Box::new(2)) as *mut i32,
                LvalueRef::bind(&mut c)
            )
        );
        object!(
            s,
            std_shared_ptr_int_::constructor_16_5(RvalueRef::bind(&mut a))
        );
        object!(
            s2,
            std_shared_ptr_int_::constructor_16_6(RvalueRef::bind(&mut b))
        );
        libc::printf(
            c"%d %d %d\n".as_ptr() as *const libc::c_char,
            *((std_shared_ptr_int_::operator_deref(LvalueRef::bind(&raw const s))).as_ptr()
                as *mut i32),
            *((std_shared_ptr_int_::operator_deref(LvalueRef::bind(&raw const s2))).as_ptr()
                as *mut i32),
            !(std_unique_ptr_int__Count_::to_bool(LvalueRef::bind(&raw const a))) as i32,
        );
    }
    libc::printf(c"%d\n".as_ptr() as *const libc::c_char, n);
    {
        object!(arr,  std_unique_ptr_std_basic_string_char__std_char_traits_char___std_allocator_char__arrarr__std_default_delete_std_basic_string_char__std_char_traits_char___std_allocator_char__arrarr__  , |arr| make_unique_33 ( arr , 3_usize , ) );
        match ( ((std_unique_ptr_std_basic_string_char__std_char_traits_char___std_allocator_char__arrarr__std_default_delete_std_basic_string_char__std_char_traits_char___std_allocator_char__arrarr__ :: operator_index ( LvalueRef::bind(&raw const arr ) , 1_usize , ) ).as_ptr() as *mut Vec<libc::c_char> )  as *mut Vec<libc::c_char>  ,) { (__tmp_22,) => { {let mut __s = ::std::slice::from_raw_parts( c"one" .as_ptr()  , libc::strlen( c"one" .as_ptr()  )).to_vec(); __s.push(0); (  * __tmp_22   ) = __s;} } } ;
        object!(
            ci,
            std_unique_ptr_const_intarrarr__std_default_delete_const_intarrarr__::constructor_3_1(
                Box::leak(Box::new([7, 8,])).as_mut_ptr()
            )
        );
        libc:: printf ( c"%s %d %d\n" .as_ptr() as *const libc::c_char ,   (  * ((std_unique_ptr_std_basic_string_char__std_char_traits_char___std_allocator_char__arrarr__std_default_delete_std_basic_string_char__std_char_traits_char___std_allocator_char__arrarr__ :: operator_index ( LvalueRef::bind(&raw const arr ) , 1_usize , ) ).as_ptr() as *mut Vec<libc::c_char> )   ).as_ptr()   ,     (  (  * ((std_unique_ptr_std_basic_string_char__std_char_traits_char___std_allocator_char__arrarr__std_default_delete_std_basic_string_char__std_char_traits_char___std_allocator_char__arrarr__ :: operator_index ( LvalueRef::bind(&raw const arr ) , 0_usize , ) ).as_ptr() as *mut Vec<libc::c_char> )   ).len() - 1  ) as i32     ,     * ((std_unique_ptr_const_intarrarr__std_default_delete_const_intarrarr__ :: operator_index ( LvalueRef::bind(&raw const ci ) , 1_usize , ) ).as_ptr() as *const i32 )     , ) ;
        std_unique_ptr_std_basic_string_char__std_char_traits_char___std_allocator_char__arrarr__std_default_delete_std_basic_string_char__std_char_traits_char___std_allocator_char__arrarr__::reset ( LvalueRef::bind(&raw mut arr ) , std::ptr::null_mut() , ) ;
        libc:: printf ( c"%d\n" .as_ptr() as *const libc::c_char ,     ( ( std_unique_ptr_std_basic_string_char__std_char_traits_char___std_allocator_char__arrarr__std_default_delete_std_basic_string_char__std_char_traits_char___std_allocator_char__arrarr__::get ( LvalueRef::bind(&raw const arr ) , ) ).is_null() ) as i32     , ) ;
    }
    {
        object!(
            s,
            std_shared_ptr_std_basic_string_char__std_char_traits_char___std_allocator_char___,
            |s| {
                temporary!(__tmp_23: Alloc_std_basic_string_char__std_char_traits_char___std_allocator_char___ = ZeroInitialization::zero_init());
                temporary!(__tmp_24: i32 = ZeroInitialization::zero_init());
                temporary!(__tmp_25: libc::c_char = ZeroInitialization::zero_init());
                {
                    temporary!(__tmp_23 = <Alloc_std_basic_string_char__std_char_traits_char___std_allocator_char___ >::default() );
                    temporary!(__tmp_24 = 3);
                    temporary!(__tmp_25 = 'x' as libc::c_char);
                    allocate_shared_52(
                        s,
                        LvalueRef::bind(&mut __tmp_23),
                        RvalueRef::bind(&mut __tmp_24),
                        RvalueRef::bind(&mut __tmp_25),
                    )
                }
            }
        );
        object!(w, std_weak_ptr_std_basic_string_char__std_char_traits_char___std_allocator_char___::constructor_4_1(LvalueRef::bind(& s )));
        libc:: printf ( c"%s %ld\n" .as_ptr() as *const libc::c_char ,   (  * ( std_shared_ptr_std_basic_string_char__std_char_traits_char___std_allocator_char___ :: operator_arrow ( LvalueRef::bind(&raw const s ) , ) ) .cast_const()   ).as_ptr()   ,   std_weak_ptr_std_basic_string_char__std_char_traits_char___std_allocator_char___::use_count ( LvalueRef::bind(&raw const w ) , )   , ) ;
    }
    {
        object!(a, std_shared_ptr_intarrarr_, |a| {
            temporary!(__tmp_26: i32 = ZeroInitialization::zero_init());
            {
                temporary!(__tmp_26 = 9);
                make_shared_57(a, 4_usize, LvalueRef::bind(&mut __tmp_26))
            }
        });
        object!(b, std_shared_ptr_intarr3arr_, |b| make_shared_58(b,));
        libc::printf(
            c"%d %d\n".as_ptr() as *const libc::c_char,
            *((std_shared_ptr_intarrarr_::operator_index_32_int(
                LvalueRef::bind(&raw const a),
                3_isize,
            ))
            .as_ptr() as *mut i32),
            *((std_shared_ptr_intarr3arr_::operator_index_32_int(
                LvalueRef::bind(&raw const b),
                2_isize,
            ))
            .as_ptr() as *mut i32),
        );
    }
    match ::libcc2rs::catch::<()>(&["i"], || unsafe {
        {
            temporary!(__tmp_27: std_shared_ptr_Thrower_ = ZeroInitialization::zero_init());
            {
                temporary!(__tmp_27, make_shared_53(&raw mut __tmp_27,));
            }
        };
        ::libcc2rs::Flow::Next
    }) {
        Ok(::libcc2rs::Flow::Next) => {}
        Err(__caught) => {
            if let Some(__thrown) = __caught.get::<*mut i32>("i") {
                let mut e: i32 = *__thrown;
                libc::printf(c"caught %d\n".as_ptr() as *const libc::c_char, e);
            } else {
                unreachable!()
            }
        }
        _ => unreachable!(),
    };
    match ::libcc2rs::catch::<()>(&["St12bad_weak_ptr"], || unsafe {
        let mut w: std_weak_ptr_int_ = <std_weak_ptr_int_>::default();
        let _dtor_w = DestroyGuard::new(&raw mut w);
        object!(
            s,
            std_shared_ptr_int_::constructor_14_4(LvalueRef::bind(&w))
        );
        ::libcc2rs::Flow::Next
    }) {
        Ok(::libcc2rs::Flow::Next) => {}
        Err(__caught) => {
            if let Some(__thrown) = __caught.get::<*mut std_bad_weak_ptr>("St12bad_weak_ptr") {
                let e: *const std_bad_weak_ptr = __thrown;
                libc::printf(
                    c"%s\n".as_ptr() as *const libc::c_char,
                    std_bad_weak_ptr::what_virtual(LvalueRef::bind(&raw const (*e))),
                );
            } else {
                unreachable!()
            }
        }
        _ => unreachable!(),
    };
    object!(m, std_map_std_shared_ptr_int___int__std_owner_less_std_shared_ptr_int____std_allocator_std_pair_const_std_shared_ptr_int___int___::constructor_1());
    object!(k, std_shared_ptr_int_, |k| {
        temporary!(__tmp_28: i32 = ZeroInitialization::zero_init());
        {
            temporary!(__tmp_28 = 3);
            make_shared_54(k, RvalueRef::bind(&mut __tmp_28))
        }
    });
    ( * ((std_map_std_shared_ptr_int___int__std_owner_less_std_shared_ptr_int____std_allocator_std_pair_const_std_shared_ptr_int___int___ :: operator_index_4 ( LvalueRef::bind(&raw mut m ) , LvalueRef ::bind ( & k ) , ) ).as_ptr() as *mut i32 ) ) = 4 ;
    object!(
        other,
        std_shared_ptr_int_::constructor_8_3(LvalueRef::bind(&k), std::ptr::null_mut())
    );
    libc:: printf ( c"%d %d\n" .as_ptr() as *const libc::c_char ,     * ((std_map_std_shared_ptr_int___int__std_owner_less_std_shared_ptr_int____std_allocator_std_pair_const_std_shared_ptr_int___int___ :: operator_index_4 ( LvalueRef::bind(&raw mut m ) , LvalueRef ::bind ( & other ) , ) ).as_ptr() as *mut i32 )     ,     std___cpp2rust_tree_std_shared_ptr_int___std_pair_const_std_shared_ptr_int___int___std___cpp2rust_key_of_map_std_shared_ptr_int___int___std_owner_less_std_shared_ptr_int____std_allocator_std_pair_const_std_shared_ptr_int___int____true_::size ( LvalueRef::bind(&raw const m . __base ) , ) as i32     , ) ;
    object!(set,  std_unordered_set_std_shared_ptr_int___std_hash_std_shared_ptr_int____std_equal_to_std_shared_ptr_int____std_allocator_std_shared_ptr_int___  , |set| { temporary!(__tmp_30: [ std_shared_ptr_int_ ; 3] = ZeroInitialization::zero_init());temporary!(__tmp_29: CxxInitializerList<std_shared_ptr_int_> = ZeroInitialization::zero_init());temporary!(__tmp_31: std_hash_std_shared_ptr_int__ = ZeroInitialization::zero_init());temporary!(__tmp_32: std_equal_to_std_shared_ptr_int__ = ZeroInitialization::zero_init());temporary!(__tmp_33: CxxAllocator<std_shared_ptr_int_> = ZeroInitialization::zero_init());std_unordered_set_std_shared_ptr_int___std_hash_std_shared_ptr_int____std_equal_to_std_shared_ptr_int____std_allocator_std_shared_ptr_int___::constructor_13(set, ParameterObject::bind(temporary!(__tmp_29 = CxxInitializerList::new(  temporary!(__tmp_30, { let mut _elements = ::libcc2rs::ElementsGuard::new({ let __first = &raw mut (*&raw mut __tmp_30)[0]; move |__i| { Destructible::destroy(ReferenceBinding::bind_lvalue(__first.add(__i))); } }); std_shared_ptr_int_::constructor_10(&raw mut (*&raw mut __tmp_30)[0], LvalueRef::bind(& k )) ;
_elements.constructed(); std_shared_ptr_int_::constructor_10(&raw mut (*&raw mut __tmp_30)[1], LvalueRef::bind(& k )) ;
_elements.constructed(); std_shared_ptr_int_::constructor_2(&raw mut (*&raw mut __tmp_30)[2], std::ptr::null_mut() ) ;
_elements.constructed(); } )  as *const std_shared_ptr_int_   , 3) )) , 0_usize , LvalueRef::bind(temporary!(__tmp_31 = <std_hash_std_shared_ptr_int__ >::default() ) ), LvalueRef::bind(temporary!(__tmp_32 = <std_equal_to_std_shared_ptr_int__ >::default() ) ), LvalueRef::bind(temporary!(__tmp_33 = CxxAllocator::zero_init() ) ))  });
    libc:: printf ( c"%d %ld\n" .as_ptr() as *const libc::c_char ,     std___cpp2rust_hash_table_std_shared_ptr_int___std_shared_ptr_int___std___cpp2rust_key_of_set_std_shared_ptr_int____std_hash_std_shared_ptr_int____std_equal_to_std_shared_ptr_int____std_allocator_std_shared_ptr_int____true_::size ( LvalueRef::bind(&raw const set . __base ) , ) as i32     ,   std_shared_ptr_int_::use_count ( LvalueRef::bind(&raw const k ) , )   , ) ;
    object!(
        d,
        std_shared_ptr_int_::constructor_4_2(
            Box::leak(Box::new(1)) as *mut i32,
            Count {
                n: (&mut n as *mut i32),
            }
        )
    );
    libc::printf(
        c"%d %d\n".as_ptr() as *const libc::c_char,
        (((*get_deleter_59(LvalueRef::bind(&d))).n) == (&mut n as *mut i32)) as i32,
        ((get_deleter_60(LvalueRef::bind(&d))).is_null()) as i32,
    );
    std_shared_ptr_int_::reset(LvalueRef::bind(&raw mut d));
    libc::printf(c"%d\n".as_ptr() as *const libc::c_char, n);
    object!(x, std_shared_ptr_int_, |x| {
        temporary!(__tmp_34: i32 = ZeroInitialization::zero_init());
        {
            temporary!(__tmp_34 = 1);
            make_shared_54(x, RvalueRef::bind(&mut __tmp_34))
        }
    });
    object!(y, std_shared_ptr_int_, |y| {
        temporary!(__tmp_35: i32 = ZeroInitialization::zero_init());
        {
            temporary!(__tmp_35 = 2);
            make_shared_54(y, RvalueRef::bind(&mut __tmp_35))
        }
    });
    swap_61(LvalueRef::bind(&mut x), LvalueRef::bind(&mut y));
    libc::printf(
        c"%d %d %d %d\n".as_ptr() as *const libc::c_char,
        *((std_shared_ptr_int_::operator_deref(LvalueRef::bind(&raw const x))).as_ptr()
            as *mut i32),
        *((std_shared_ptr_int_::operator_deref(LvalueRef::bind(&raw const y))).as_ptr()
            as *mut i32),
        ((libcc2rs::is_lt({
            let _a: *const std_shared_ptr_int_ = &x;
            operator_cmp_62(LvalueRef::bind(_a), LvalueRef::bind(&y))
        })) || (libcc2rs::is_lt({
            let _a: *const std_shared_ptr_int_ = &y;
            operator_cmp_62(LvalueRef::bind(_a), LvalueRef::bind(&x))
        }))) as i32,
        (libcc2rs::is_eq({
            let _a: *const std_shared_ptr_int_ = &x;
            let _b: *const std_shared_ptr_int_ = &x;
            operator_cmp_62(LvalueRef::bind(_a), LvalueRef::bind(_b))
        })) as i32,
    );
    object!(z, std_shared_ptr_int_, |z| atomic_load_65(
        z,
        (&raw mut x as *mut std_shared_ptr_int_).cast_const(),
    ));
    libc::printf(
        c"%ld\n".as_ptr() as *const libc::c_char,
        std_shared_ptr_int_::use_count(LvalueRef::bind(&raw const z)),
    );
    object!(
        p,
        std_unique_ptr_int__std_default_delete_int__::constructor_2_2(std::ptr::null_mut())
    );
    {
        temporary!(__tmp_37: i32 = ZeroInitialization::zero_init());
        temporary!(__tmp_36: std_unique_ptr_int__std_default_delete_int__ = ZeroInitialization::zero_init());
        {
            temporary!(__tmp_36, {
                temporary!(__tmp_37 = 3);
                make_unique_32(&raw mut __tmp_36, RvalueRef::bind(&mut __tmp_37))
            });
            assign!(p = RvalueRef(__tmp_36))
        }
    };
    let mut raw_: *mut i32 =
        std_unique_ptr_int__std_default_delete_int__::release(LvalueRef::bind(&raw mut p));
    libc::printf(
        c"%d %d\n".as_ptr() as *const libc::c_char,
        *raw_,
        std_unique_ptr_int__std_default_delete_int__::to_bool(LvalueRef::bind(&raw const p)) as i32,
    );
    {
        let __p = raw_;
        if !__p.is_null() {
            ::std::mem::drop(Box::from_raw(__p))
        }
    };
    if !(std_unique_ptr_int__std_default_delete_int__::to_bool(LvalueRef::bind(&raw const p))) {
        std_unique_ptr_int__std_default_delete_int__::reset(
            LvalueRef::bind(&raw mut p),
            Box::leak(Box::new(0_i32)) as *mut i32,
        );
    }
    (*((std_unique_ptr_int__std_default_delete_int__::operator_deref(LvalueRef::bind(&raw const p)))
        .as_ptr() as *mut i32)) = 6;
    object!(
        q,
        std_unique_ptr_int__std_default_delete_int__::construct_1()
    );
    std_unique_ptr_int__std_default_delete_int__::swap(
        LvalueRef::bind(&raw mut q),
        LvalueRef::bind(&mut p),
    );
    libc::printf(
        c"%d %d\n".as_ptr() as *const libc::c_char,
        *((std_unique_ptr_int__std_default_delete_int__::operator_deref(LvalueRef::bind(
            &raw const q,
        )))
        .as_ptr() as *mut i32),
        !({
            let _a: *const std_unique_ptr_int__std_default_delete_int__ = &p;
            operator_eq_28(LvalueRef::bind(_a), LvalueRef::bind(&q))
        }) as i32,
    );
    0
}
pub unsafe fn throwing_allocator_allocate_72(
    self_: LvalueRef<CxxAllocator<std_unique_ptr_Shape__std_default_delete_Shape__>>,
    mut n: usize,
) -> *mut std_unique_ptr_Shape__std_default_delete_Shape__ {
    let self_ =
        self_.as_ptr() as *mut CxxAllocator<std_unique_ptr_Shape__std_default_delete_Shape__>;
    if (n)
        > ((9223372036854775807_usize as u64).wrapping_div(::std::mem::size_of::<
            std_unique_ptr_Shape__std_default_delete_Shape__,
        >() as u64) as usize)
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
        > ((((1_usize) << (47)) as u64).wrapping_div(::std::mem::size_of::<
            std_unique_ptr_Shape__std_default_delete_Shape__,
        >() as u64) as usize)
    {
        throwing___throw_bad_alloc_73();
    }
    return <CxxAllocator<std_unique_ptr_Shape__std_default_delete_Shape__ > as Cpp17Allocator>::allocate((self_ ).bind_lvalue(),  n  ) ;
}
pub unsafe fn throwing_allocator_allocate_74(
    self_: LvalueRef<CxxAllocator<i32>>,
    mut n: usize,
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
        throwing___throw_bad_alloc_73();
    }
    return <CxxAllocator<i32> as Cpp17Allocator>::allocate((self_).bind_lvalue(), n);
}
pub unsafe fn allocator_traits_allocate_45(
    allocator: LvalueRef<Alloc_std_basic_string_char__std_char_traits_char___std_allocator_char___>,
    mut size: usize,
) -> *mut Vec<libc::c_char> {
    let allocator = allocator.as_ptr()
        as *mut Alloc_std_basic_string_char__std_char_traits_char___std_allocator_char___;
    return Alloc_std_basic_string_char__std_char_traits_char___std_allocator_char___::allocate(
        LvalueRef::bind(&raw mut (*allocator)),
        size,
    );
}
pub unsafe fn allocator_traits_allocate_49(
    allocator: LvalueRef<CxxAllocator<i32>>,
    mut size: usize,
) -> *mut i32 {
    let allocator = allocator.as_ptr() as *mut CxxAllocator<i32>;
    return throwing_allocator_allocate_74(LvalueRef::bind(allocator), size);
}
pub unsafe fn allocator_traits_deallocate_48(
    allocator: LvalueRef<Alloc_std_basic_string_char__std_char_traits_char___std_allocator_char___>,
    mut pointer: *mut Vec<libc::c_char>,
    mut size: usize,
) {
    let allocator = allocator.as_ptr()
        as *mut Alloc_std_basic_string_char__std_char_traits_char___std_allocator_char___;
    Alloc_std_basic_string_char__std_char_traits_char___std_allocator_char___::deallocate(
        LvalueRef::bind(&raw mut (*allocator)),
        pointer,
        size,
    );
}
pub unsafe fn allocator_traits_deallocate_51(
    allocator: LvalueRef<CxxAllocator<i32>>,
    mut pointer: *mut i32,
    mut size: usize,
) {
    let allocator = allocator.as_ptr() as *mut CxxAllocator<i32>;
    <CxxAllocator<i32> as Cpp17Allocator>::deallocate((allocator).bind_lvalue(), pointer, size);
}
pub unsafe fn __allocator_construct_75(
    mut _a0: i64,
    _a1: LvalueRef<CxxAllocator<i32>>,
    mut object: *mut i32,
    args: LvalueRef<Const<i32>>,
) {
    let _a1 = _a1.as_ptr() as *mut CxxAllocator<i32>;
    let args = args.as_ptr() as *const i32;
    {
        let __p: *mut i32 = (object as *mut ::libc::c_void).cast();
        (__p).write(*args);
        __p
    };
}
pub unsafe fn __allocator_construct_76(
    mut _a0: i64,
    _a1: LvalueRef<CxxAllocator<i32>>,
    mut object: *mut i32,
) {
    let _a1 = _a1.as_ptr() as *mut CxxAllocator<i32>;
    {
        let __p: *mut i32 = (object as *mut ::libc::c_void).cast();
        (__p).write(0_i32);
        __p
    };
}
pub unsafe fn __allocator_construct_77(
    mut _a0: i64,
    _a1: LvalueRef<Alloc_std_basic_string_char__std_char_traits_char___std_allocator_char___>,
    mut object: *mut Vec<libc::c_char>,
    args_3: RvalueRef<i32>,
    args_4: RvalueRef<libc::c_char>,
) {
    let _a1 = _a1.as_ptr()
        as *mut Alloc_std_basic_string_char__std_char_traits_char___std_allocator_char___;
    let args_3 = args_3.as_ptr() as *mut i32;
    let args_4 = args_4.as_ptr() as *mut libc::c_char;
    {
        temporary!(__tmp_38: CxxAllocator<libc::c_char> = ZeroInitialization::zero_init());
        {
            let __p: *mut Vec<libc::c_char> = (object as *mut ::libc::c_void).cast();
            {
                temporary!(__tmp_38 = CxxAllocator::zero_init());
                throwing_basic_string_construct_78(
                    __p,
                    (*args_3) as usize,
                    *args_4,
                    LvalueRef::bind(&mut __tmp_38),
                )
            };
            __p
        }
    };
}
pub unsafe fn allocator_traits_construct_42(
    allocator: LvalueRef<CxxAllocator<i32>>,
    mut object: *mut i32,
    args: LvalueRef<Const<i32>>,
) {
    let allocator = allocator.as_ptr() as *mut CxxAllocator<i32>;
    let args = args.as_ptr() as *const i32;
    __allocator_construct_75(
        0_i64,
        LvalueRef::bind(allocator),
        object,
        LvalueRef::bind(args),
    );
}
pub unsafe fn allocator_traits_construct_44(
    allocator: LvalueRef<CxxAllocator<i32>>,
    mut object: *mut i32,
) {
    let allocator = allocator.as_ptr() as *mut CxxAllocator<i32>;
    __allocator_construct_76(0_i64, LvalueRef::bind(allocator), object);
}
pub unsafe fn allocator_traits_construct_46(
    allocator: LvalueRef<Alloc_std_basic_string_char__std_char_traits_char___std_allocator_char___>,
    mut object: *mut Vec<libc::c_char>,
    args_2: RvalueRef<i32>,
    args_3: RvalueRef<libc::c_char>,
) {
    let allocator = allocator.as_ptr()
        as *mut Alloc_std_basic_string_char__std_char_traits_char___std_allocator_char___;
    let args_2 = args_2.as_ptr() as *mut i32;
    let args_3 = args_3.as_ptr() as *mut libc::c_char;
    __allocator_construct_77(
        0_i64,
        LvalueRef::bind(allocator),
        object,
        RvalueRef::bind(args_2),
        RvalueRef::bind(args_3),
    );
}
pub unsafe fn __allocator_destroy_79(
    mut _a0: i64,
    _a1: LvalueRef<Alloc_std_basic_string_char__std_char_traits_char___std_allocator_char___>,
    mut object: *mut Vec<libc::c_char>,
) {
    let _a1 = _a1.as_ptr()
        as *mut Alloc_std_basic_string_char__std_char_traits_char___std_allocator_char___;
    Destructible::destroy(ReferenceBinding::bind_lvalue(object));
}
pub unsafe fn __allocator_destroy_80(
    mut _a0: i64,
    _a1: LvalueRef<CxxAllocator<i32>>,
    mut object: *mut i32,
) {
    let _a1 = _a1.as_ptr() as *mut CxxAllocator<i32>;
}
pub unsafe fn allocator_traits_destroy_38(
    allocator: LvalueRef<Alloc_std_basic_string_char__std_char_traits_char___std_allocator_char___>,
    mut object: *mut Vec<libc::c_char>,
) {
    let allocator = allocator.as_ptr()
        as *mut Alloc_std_basic_string_char__std_char_traits_char___std_allocator_char___;
    __allocator_destroy_79(0_i64, LvalueRef::bind(allocator), object);
}
pub unsafe fn allocator_traits_destroy_40(
    allocator: LvalueRef<CxxAllocator<i32>>,
    mut object: *mut i32,
) {
    let allocator = allocator.as_ptr() as *mut CxxAllocator<i32>;
    __allocator_destroy_80(0_i64, LvalueRef::bind(allocator), object);
}
pub unsafe fn type_info_of_35(mut name: *const libc::c_char) -> LvalueRef<Const<std_type_info>> {
    if (name).is_null() {
        throwing___throw_bad_typeid_83();
    }
    {
        let mut node: *mut Node_81 = *std::cell::LazyCell::force_mut(&mut *&raw mut first_82);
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
    (*std::cell::LazyCell::force_mut(&mut *&raw mut first_82)) = {
        let __p: *mut Node_81 = Box::leak(Box::new(<Node_81>::zero_init()));
        {
            std_type_info::constructor_1(&raw mut (*__p).info, name);
            (&raw mut (*__p).next).write(*std::cell::LazyCell::force_mut(&mut *&raw mut first_82));
        };
        __p
    };
    return LvalueRef::bind(&(*(*std::cell::LazyCell::force_mut(&mut *&raw mut first_82))).info);
}
pub unsafe fn throwing___throw_length_error_84(mut what: *const libc::c_char) {
    ::libcc2rs::throw_unsafe(
        {
            let __p: *mut std_length_error = Box::leak(Box::new(<std_length_error>::zero_init()));
            std_length_error::constructor_2(__p, what);
            __p
        },
        "std::length_error",
        [
            ("St12length_error", |__p| Box::new(__p)),
            ("St11logic_error", |__p| {
                Box::new(base_ptr!(__p, __base) as *mut std_logic_error)
            }),
            ("St9exception", |__p| {
                Box::new(base_ptr!(__p, __base.__base) as *mut std_exception)
            }),
        ],
    );
}
pub unsafe fn throwing___throw_bad_alloc_73() {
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
pub unsafe fn throwing___throw_bad_array_new_length_85() {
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
pub unsafe fn checked_array_size_34(mut n: usize) -> usize {
    if (n)
        > (((-1_i32 as usize) as u64)
            .wrapping_div(::std::mem::size_of::<Vec<libc::c_char>>() as u64) as usize)
    {
        throwing___throw_bad_array_new_length_85();
    }
    if (((n as u64).wrapping_mul(::std::mem::size_of::<Vec<libc::c_char>>() as u64)) >> (47))
        != (0_u64)
    {
        throwing___throw_bad_alloc_73();
    }
    return n;
}
pub unsafe fn checked_array_size_70(mut n: usize) -> usize {
    if (n)
        > (((-1_i32 as usize) as u64)
            .wrapping_div(::std::mem::size_of::<*mut std___cpp2rust_hash_link>() as u64)
            as usize)
    {
        throwing___throw_bad_array_new_length_85();
    }
    if (((n as u64).wrapping_mul(::std::mem::size_of::<*mut std___cpp2rust_hash_link>() as u64))
        >> (47))
        != (0_u64)
    {
        throwing___throw_bad_alloc_73();
    }
    return n;
}
pub unsafe fn throwing___throw_bad_typeid_83() {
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
pub unsafe fn reference_wrapper_operator_Call_36(
    wrapper: LvalueRef<Const<*mut Count>>,
    args: LvalueRef<*mut i32>,
) {
    let wrapper = wrapper.as_ptr() as *const *mut Count;
    let args = args.as_ptr() as *mut *mut i32;
    __invoke_0(LvalueRef::bind(*wrapper), LvalueRef::bind(args));
    return;
}
pub unsafe fn check_memory_of_string_86(mut n: usize) {
    if (n)
        > ((((1_usize) << (47)) as u64).wrapping_div(::std::mem::size_of::<libc::c_char>() as u64)
            as usize)
    {
        throwing___throw_bad_alloc_73();
    }
}
pub unsafe fn throwing_basic_string_construct_78(
    __return: *mut Vec<libc::c_char>,
    mut n: usize,
    mut c: libc::c_char,
    allocator: LvalueRef<Const<CxxAllocator<libc::c_char>>>,
) {
    let allocator = allocator.as_ptr() as *const CxxAllocator<libc::c_char>;
    if (n)
        >= ((9223372036854775807_usize as u64)
            .wrapping_div(::std::mem::size_of::<libc::c_char>() as u64) as usize)
    {
        throwing___throw_length_error_84(c"basic_string::_M_create".as_ptr());
    }
    check_memory_of_string_86(n);
    __return.write(
        vec![c; (n) as usize]
            .iter()
            .cloned()
            .chain(std::iter::once(0))
            .collect::<Vec<_>>(),
    );
    return;
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct Node_81 {
    pub info: std_type_info,
    pub next: *mut Node_81,
}
static mut first_82: std::cell::LazyCell<*mut Node_81> =
    std::cell::LazyCell::new(|| unsafe { std::ptr::null_mut() });
pub struct OrphanRuleMarker;
impl Cpp17EmplaceConstructible<CxxAllocator<Self>, (RvalueRef<*mut Square>,), OrphanRuleMarker>
    for std_unique_ptr_Shape__std_default_delete_Shape__
{
    unsafe fn emplace_construct(
        a: LvalueRef<CxxAllocator<Self>>,
        p: *mut Self,
        __args: (RvalueRef<*mut Square>,),
    ) {
        let (args,) = __args;
        let a = a.as_ptr() as *mut CxxAllocator<Self>;
        let args = args.as_ptr() as *mut *mut Square;
        &({
            let __p: *mut Self = (p as *mut ::libc::c_void).cast();
            std_unique_ptr_Shape__std_default_delete_Shape__::constructor_3_1(
                __p,
                base_ptr!(*args, __base) as *mut Shape,
            );
            __p
        });
    }
}
impl Swappable for std___cpp2rust_tree_iterator_std_pair_const_std_shared_ptr_int___int___false_ {
    unsafe fn swap(t: LvalueRef<Self>, u: LvalueRef<Self>) {
        let t = t.as_ptr() as *mut Self;
        let u = u.as_ptr() as *mut Self;
        swap((t).bind_lvalue(), (u).bind_lvalue());
    }
}
impl Indirection<LvalueRef<Const<Self>>>
    for std___cpp2rust_tree_iterator_std_pair_const_std_shared_ptr_int___int___false_
{
    type IndirectionResult = LvalueRef<(std_shared_ptr_int_, i32)>;
    unsafe fn indirection(a: LvalueRef<Const<Self>>) -> LvalueRef<(std_shared_ptr_int_, i32)> {
        let a = a.as_ptr() as *const Self;
        LvalueRef::bind(
            &mut (*((Self::operator_deref(LvalueRef::bind(&raw const (*a)))).as_ptr()
                as *mut (std_shared_ptr_int_, i32))),
        )
    }
}
impl PrefixIncrement<LvalueRef<Self>>
    for std___cpp2rust_tree_iterator_std_pair_const_std_shared_ptr_int___int___false_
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
    for std___cpp2rust_tree_iterator_std_pair_const_std_shared_ptr_int___int___false_
{
    type PostfixIncrementResult = Self;
    unsafe fn postfix_increment(__return: *mut Self, a: LvalueRef<Self>) {
        let a = a.as_ptr() as *mut Self;
        __return.write(Self::operator_post_inc_7(LvalueRef::bind(&raw mut (*a)), 0));
    }
}
impl Swappable for std___cpp2rust_hash_iterator_std_shared_ptr_int___true_ {
    unsafe fn swap(t: LvalueRef<Self>, u: LvalueRef<Self>) {
        let t = t.as_ptr() as *mut Self;
        let u = u.as_ptr() as *mut Self;
        swap((t).bind_lvalue(), (u).bind_lvalue());
    }
}
impl Indirection<LvalueRef<Const<Self>>>
    for std___cpp2rust_hash_iterator_std_shared_ptr_int___true_
{
    type IndirectionResult = LvalueRef<Const<std_shared_ptr_int_>>;
    unsafe fn indirection(a: LvalueRef<Const<Self>>) -> LvalueRef<Const<std_shared_ptr_int_>> {
        let a = a.as_ptr() as *const Self;
        LvalueRef::bind(
            &(*((Self::operator_deref(LvalueRef::bind(&raw const (*a)))).as_ptr()
                as *const std_shared_ptr_int_)),
        )
    }
}
impl PrefixIncrement<LvalueRef<Self>> for std___cpp2rust_hash_iterator_std_shared_ptr_int___true_ {
    type PrefixIncrementResult = LvalueRef<Self>;
    unsafe fn prefix_increment(a: LvalueRef<Self>) -> LvalueRef<Self> {
        let a = a.as_ptr() as *mut Self;
        LvalueRef::bind(
            &mut (*((Self::operator_inc_6(LvalueRef::bind(&raw mut (*a)))).as_ptr() as *mut Self)),
        )
    }
}
impl PostfixIncrement<LvalueRef<Self>> for std___cpp2rust_hash_iterator_std_shared_ptr_int___true_ {
    type PostfixIncrementResult = Self;
    unsafe fn postfix_increment(__return: *mut Self, a: LvalueRef<Self>) {
        let a = a.as_ptr() as *mut Self;
        __return.write(Self::operator_post_inc_7(LvalueRef::bind(&raw mut (*a)), 0));
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)> for std_shared_ptr_int_ {
    unsafe fn construct(__return: *mut Self, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.as_ptr() as *const Self;
        std_shared_ptr_int_::constructor_10(__return, LvalueRef::bind(args));
    }
}
impl Constructor<(RvalueRef<Self>,)> for std_hash_std_shared_ptr_int__ {
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_ptr() as *mut Self;
        __return.write(*args);
    }
}
impl Constructor<(RvalueRef<Self>,)> for std_equal_to_std_shared_ptr_int__ {
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_ptr() as *mut Self;
        __return.write(*args);
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)>
    for std___cpp2rust_tree_iterator_std_pair_const_std_shared_ptr_int___int___false_
{
    unsafe fn construct(__return: *mut Self, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.as_ptr() as *const Self;
        __return.write(*args);
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)>
    for std___cpp2rust_hash_iterator_std_shared_ptr_int___true_
{
    unsafe fn construct(__return: *mut Self, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.as_ptr() as *const Self;
        __return.write(*args);
    }
}
impl Constructor<(RvalueRef<Self>,)> for std_shared_ptr_int_ {
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_ptr() as *mut Self;
        std_shared_ptr_int_::constructor_12(__return, RvalueRef::bind(args));
    }
}
impl Constructor<(RvalueRef<Self>,)> for std_unique_ptr_Shape__std_default_delete_Shape__ {
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_ptr() as *mut Self;
        std_unique_ptr_Shape__std_default_delete_Shape__::constructor_6(
            __return,
            RvalueRef::bind(args),
        );
    }
}
impl Constructor<(RvalueRef<Self>,)>
    for std___cpp2rust_tree_iterator_std_pair_const_std_shared_ptr_int___int___false_
{
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_ptr() as *mut Self;
        __return.write(*args);
    }
}
impl Constructor<(RvalueRef<Self>,)> for std___cpp2rust_hash_iterator_std_shared_ptr_int___true_ {
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_ptr() as *mut Self;
        __return.write(*args);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_is_array_int_ {
    __empty: EmptyObject,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_is_array_Thrower_ {
    __empty: EmptyObject,
}
impl CopyAssignable for std_shared_ptr_Thrower_ {
    unsafe fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        unreachable!("std_shared_ptr_Thrower_::copy_assign is never defined")
    }
}
impl MoveAssignable for std_shared_ptr_Thrower_ {
    unsafe fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!("std_shared_ptr_Thrower_::move_assign is never defined")
    }
}
impl CopyAssignable for std_shared_ptr_Tree_ {
    unsafe fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        unreachable!("std_shared_ptr_Tree_::copy_assign is never defined")
    }
}
impl Destructible for std_shared_ptr_Tree_ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        unreachable!("std_shared_ptr_Tree_::destroy is never defined")
    }
}
impl MoveAssignable for std_shared_ptr_Tree_ {
    unsafe fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!("std_shared_ptr_Tree_::move_assign is never defined")
    }
}
impl CopyAssignable for std_shared_ptr_intarr3arr_ {
    unsafe fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        unreachable!("std_shared_ptr_intarr3arr_::copy_assign is never defined")
    }
}
impl MoveAssignable for std_shared_ptr_intarr3arr_ {
    unsafe fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!("std_shared_ptr_intarr3arr_::move_assign is never defined")
    }
}
impl CopyAssignable for std_shared_ptr_intarrarr_ {
    unsafe fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        unreachable!("std_shared_ptr_intarrarr_::copy_assign is never defined")
    }
}
impl MoveAssignable for std_shared_ptr_intarrarr_ {
    unsafe fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!("std_shared_ptr_intarrarr_::move_assign is never defined")
    }
}
impl CopyAssignable
    for std_shared_ptr_std_basic_string_char__std_char_traits_char___std_allocator_char___
{
    unsafe fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        unreachable!(
            "std_shared_ptr_std_basic_string_char__std_char_traits_char___std_allocator_char___::copy_assign is never defined"
        )
    }
}
impl MoveAssignable
    for std_shared_ptr_std_basic_string_char__std_char_traits_char___std_allocator_char___
{
    unsafe fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!(
            "std_shared_ptr_std_basic_string_char__std_char_traits_char___std_allocator_char___::move_assign is never defined"
        )
    }
}
impl MoveAssignable for std_unique_ptr_Square__std_default_delete_Square__ {
    unsafe fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!(
            "std_unique_ptr_Square__std_default_delete_Square__::move_assign is never defined"
        )
    }
}
impl MoveAssignable for std_unique_ptr_const_intarrarr__std_default_delete_const_intarrarr__ {
    unsafe fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!(
            "std_unique_ptr_const_intarrarr__std_default_delete_const_intarrarr__::move_assign is never defined"
        )
    }
}
impl MoveAssignable for std_unique_ptr_int__Count_ {
    unsafe fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!("std_unique_ptr_int__Count_::move_assign is never defined")
    }
}
impl MoveAssignable for std_unique_ptr_int__Count_ref_ {
    unsafe fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!("std_unique_ptr_int__Count_ref_::move_assign is never defined")
    }
}
impl MoveAssignable for std_unique_ptr_std_basic_string_char__std_char_traits_char___std_allocator_char__arrarr__std_default_delete_std_basic_string_char__std_char_traits_char___std_allocator_char__arrarr__ { unsafe fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> { unreachable!("std_unique_ptr_std_basic_string_char__std_char_traits_char___std_allocator_char__arrarr__std_default_delete_std_basic_string_char__std_char_traits_char___std_allocator_char__arrarr__::move_assign is never defined") } }
impl CopyAssignable for std_weak_ptr_Tree_ {
    unsafe fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        unreachable!("std_weak_ptr_Tree_::copy_assign is never defined")
    }
}
impl MoveAssignable for std_weak_ptr_Tree_ {
    unsafe fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!("std_weak_ptr_Tree_::move_assign is never defined")
    }
}
impl CopyAssignable for std_weak_ptr_int_ {
    unsafe fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        unreachable!("std_weak_ptr_int_::copy_assign is never defined")
    }
}
impl MoveAssignable for std_weak_ptr_int_ {
    unsafe fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!("std_weak_ptr_int_::move_assign is never defined")
    }
}
impl CopyAssignable
    for std_weak_ptr_std_basic_string_char__std_char_traits_char___std_allocator_char___
{
    unsafe fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        unreachable!(
            "std_weak_ptr_std_basic_string_char__std_char_traits_char___std_allocator_char___::copy_assign is never defined"
        )
    }
}
impl MoveAssignable
    for std_weak_ptr_std_basic_string_char__std_char_traits_char___std_allocator_char___
{
    unsafe fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!(
            "std_weak_ptr_std_basic_string_char__std_char_traits_char___std_allocator_char___::move_assign is never defined"
        )
    }
}
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const units_47);
    std::cell::LazyCell::force(&*&raw const units_50);
}
