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
#[is_three_way_comparable]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_reverse_iterator_const_char_ptr_ {
    base_: *const libc::c_char,
}
impl std_reverse_iterator_const_char_ptr_ {}
impl IteratorTraits for std_reverse_iterator_const_char_ptr_ {
    type DifferenceType = isize;
    type ValueType = libc::c_char;
    type Pointer = *const libc::c_char;
    type Reference = LvalueRef<Const<libc::c_char>>;
    type IteratorCategory = RandomAccessIteratorTag;
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_equal_to_std_optional_int__ {
    __empty: EmptyObject,
}
impl std_equal_to_std_optional_int__ {
    pub unsafe fn operator_call(
        this: LvalueRef<Const<Self>>,
        a: LvalueRef<Const<std_optional_int_>>,
        b: LvalueRef<Const<std_optional_int_>>,
    ) -> bool {
        let this = this.as_ptr() as *const std_equal_to_std_optional_int__;
        let a = a.as_ptr() as *const std_optional_int_;
        let b = b.as_ptr() as *const std_optional_int_;
        return {
            let _a: *const std_optional_int_ = a;
            operator_eq_0(LvalueRef::bind(_a), LvalueRef::bind(b))
        };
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
pub static mut in_place_1: std::cell::LazyCell<std_in_place_t> =
    std::cell::LazyCell::new(|| unsafe { <std_in_place_t>::default() });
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
pub unsafe fn __cpp2rust_new_node_2(
    allocator: LvalueRef<Const<CxxAllocator<std_optional_int_>>>,
    args: LvalueRef<Const<std_optional_int_>>,
) -> *mut std___cpp2rust_hash_node_std_optional_int__ {
    let allocator = allocator.as_ptr() as *const CxxAllocator<std_optional_int_>;
    let args = args.as_ptr() as *const std_optional_int_;
    {
        return {
            let __p: *mut std___cpp2rust_hash_node_std_optional_int__ = Box::leak(Box::new(
                <std___cpp2rust_hash_node_std_optional_int__>::zero_init(),
            ));
            std___cpp2rust_hash_node_std_optional_int__::constructor_1_1(
                __p,
                LvalueRef::bind(args),
            );
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_new_node_3(
    allocator: LvalueRef<Const<CxxAllocator<std_optional_int_>>>,
    args: LvalueRef<std_optional_int_>,
) -> *mut std___cpp2rust_hash_node_std_optional_int__ {
    let allocator = allocator.as_ptr() as *const CxxAllocator<std_optional_int_>;
    let args = args.as_ptr() as *mut std_optional_int_;
    {
        return {
            let __p: *mut std___cpp2rust_hash_node_std_optional_int__ = Box::leak(Box::new(
                <std___cpp2rust_hash_node_std_optional_int__>::zero_init(),
            ));
            std___cpp2rust_hash_node_std_optional_int__::constructor_1_2(
                __p,
                LvalueRef::bind(args),
            );
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_new_node_4(
    allocator: LvalueRef<Const<CxxAllocator<std_optional_int_>>>,
    args: RvalueRef<std_optional_int_>,
) -> *mut std___cpp2rust_hash_node_std_optional_int__ {
    let allocator = allocator.as_ptr() as *const CxxAllocator<std_optional_int_>;
    let args = args.as_ptr() as *mut std_optional_int_;
    {
        return {
            let __p: *mut std___cpp2rust_hash_node_std_optional_int__ = Box::leak(Box::new(
                <std___cpp2rust_hash_node_std_optional_int__>::zero_init(),
            ));
            std___cpp2rust_hash_node_std_optional_int__::constructor_1_3(
                __p,
                RvalueRef::bind(args),
            );
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_delete_5(
    allocator: LvalueRef<Const<CxxAllocator<std_optional_int_>>>,
    mut object: *mut std___cpp2rust_hash_node_std_optional_int__,
) {
    let allocator = allocator.as_ptr() as *const CxxAllocator<std_optional_int_>;
    {
        {
            let __p = object;
            if !__p.is_null() {
                ::std::mem::drop(Box::from_raw(__p))
            }
        };
    }
}
pub unsafe fn __cpp2rust_copied_6(
    __return: *mut CxxAllocator<std_optional_int_>,
    allocator: LvalueRef<Const<CxxAllocator<std_optional_int_>>>,
) {
    let allocator = allocator.as_ptr() as *const CxxAllocator<std_optional_int_>;
    {
        __return.write(CxxAllocator::zero_init());
        return;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_same_allocator_7(
    a: LvalueRef<Const<CxxAllocator<std_optional_int_>>>,
    b: LvalueRef<Const<CxxAllocator<std_optional_int_>>>,
) -> bool {
    let a = a.as_ptr() as *const CxxAllocator<std_optional_int_>;
    let b = b.as_ptr() as *const CxxAllocator<std_optional_int_>;
    {
        return true;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_takes_memory_8(
    a: LvalueRef<Const<CxxAllocator<std_optional_int_>>>,
    b: LvalueRef<Const<CxxAllocator<std_optional_int_>>>,
) -> bool {
    let a = a.as_ptr() as *const CxxAllocator<std_optional_int_>;
    let b = b.as_ptr() as *const CxxAllocator<std_optional_int_>;
    {
        return true;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_move_allocator_9(
    allocator: LvalueRef<CxxAllocator<std_optional_int_>>,
    other: LvalueRef<CxxAllocator<std_optional_int_>>,
) {
    let allocator = allocator.as_ptr() as *mut CxxAllocator<std_optional_int_>;
    let other = other.as_ptr() as *mut CxxAllocator<std_optional_int_>;
    {}
}
pub unsafe fn __cpp2rust_copy_allocator_10(
    allocator: LvalueRef<CxxAllocator<std_optional_int_>>,
    other: LvalueRef<Const<CxxAllocator<std_optional_int_>>>,
) {
    let allocator = allocator.as_ptr() as *mut CxxAllocator<std_optional_int_>;
    let other = other.as_ptr() as *const CxxAllocator<std_optional_int_>;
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
pub struct std_hash_std_optional_int__ {
    pub __base: EmptyBase<std_cpp2rust_optional_hash_int__void_>,
    __empty: EmptyObject,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_basic_string_view_char__std_char_traits_char__ {
    data_: *const libc::c_char,
    size_: usize,
}
impl std_basic_string_view_char__std_char_traits_char__ {
    pub unsafe fn constructor_3(this: *mut Self, mut chars: *const libc::c_char, mut n: usize) {
        (&raw mut (*this).data_).write(chars);
        (&raw mut (*this).size_).write(n);
    }
    pub unsafe fn constructor_4(this: *mut Self, mut chars: *const libc::c_char) {
        (&raw mut (*this).data_).write(chars);
        (&raw mut (*this).size_)
            .write(std_basic_string_view_char__std_char_traits_char__::__length(chars));
    }
    pub unsafe fn size(this: LvalueRef<Const<Self>>) -> usize {
        let this = this.as_ptr() as *const std_basic_string_view_char__std_char_traits_char__;
        return (*this).size_;
    }
    pub unsafe fn data(this: LvalueRef<Const<Self>>) -> *const libc::c_char {
        let this = this.as_ptr() as *const std_basic_string_view_char__std_char_traits_char__;
        return (*this).data_;
    }
    unsafe fn __length(mut chars: *const libc::c_char) -> usize {
        let mut n: usize = 0_usize;
        'loop_: while {
            temporary!(__tmp_0: libc::c_char = ZeroInitialization::zero_init());
            !({
                temporary!(__tmp_0 = 0 as libc::c_char);
                char_traits_eq_12(
                    LvalueRef::bind(&(*chars.offset((n) as isize))),
                    LvalueRef::bind(&mut __tmp_0),
                )
            })
        } {
            n.prefix_inc();
        }
        return n;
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
#[derive(CppRecord, Destructible, Memberwise)]
#[virtual_delete]
#[memberwise(copy_assign, move_assign)]
pub struct std_out_of_range {
    pub __base: std_logic_error,
}
impl std_out_of_range {
    const __VTABLE_0: std_exception_VTable = std_exception_VTable {
        __type: TypeInfo::of::<std_out_of_range>(c"St12out_of_range"),
        __cast: |__this, __type| unsafe {
            let __p =
                derived_ptr!(__this, std_out_of_range, __base.__base) as *mut std_out_of_range;
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<std_out_of_range>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<std_logic_error>() {
                return (base_ptr!(__p, __base) as *mut std_logic_error).cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |__this| unsafe {
            let __p =
                derived_ptr!(__this, std_out_of_range, __base.__base) as *mut std_out_of_range;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
            ::std::mem::drop(Box::from_raw(__p));
        },
        __destroy: |__this| unsafe {
            let __p =
                derived_ptr!(__this, std_out_of_range, __base.__base) as *mut std_out_of_range;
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
impl std_out_of_range {
    unsafe fn delete_virtual(__p: *mut std_out_of_range) {
        let __p = base_ptr!(__p, __base.__base) as *mut std_exception;
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl std_out_of_range {
    unsafe fn destroy_virtual(this: LvalueRef<std_out_of_range>) {
        let __p = this.as_ptr() as *mut std_out_of_range;
        let __p = base_ptr!(__p, __base.__base) as *mut std_exception;
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl std_out_of_range {
    pub unsafe fn constructor_1(this: *mut Self, what: LvalueRef<Const<Vec<libc::c_char>>>) {
        let what = what.as_ptr() as *const Vec<libc::c_char>;
        std_logic_error::constructor_1(&raw mut (*this).__base, LvalueRef::bind(what));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
        (&raw mut (*this).__base.__base.__vptr).write(VPtr::new(&std_out_of_range::__VTABLE_0));
    }
    pub unsafe fn constructor_2(this: *mut Self, mut what: *const libc::c_char) {
        std_logic_error::constructor_2(&raw mut (*this).__base, what);
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
        (&raw mut (*this).__base.__base.__vptr).write(VPtr::new(&std_out_of_range::__VTABLE_0));
    }
    pub unsafe fn constructor_4(this: *mut Self, _a0: LvalueRef<Const<std_out_of_range>>) {
        let _a0 = _a0.as_ptr() as *const std_out_of_range;
        std_logic_error::constructor_3(&raw mut (*this).__base, LvalueRef::bind(&(*_a0).__base));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
        (&raw mut (*this).__base.__base.__vptr).write(VPtr::new(&std_out_of_range::__VTABLE_0));
    }
    pub unsafe fn constructor_5(this: *mut Self, _a0: RvalueRef<std_out_of_range>) {
        let _a0 = _a0.as_ptr() as *mut std_out_of_range;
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
        (&raw mut (*this).__base.__base.__vptr).write(VPtr::new(&std_out_of_range::__VTABLE_0));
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
pub unsafe fn make_unique_14(
    __return: *mut std_unique_ptr_int__std_default_delete_int__,
    args: LvalueRef<i32>,
) {
    let args = args.as_ptr() as *mut i32;
    std_unique_ptr_int__std_default_delete_int__::constructor_3_1(
        __return,
        Box::leak(Box::new(*args)) as *mut i32,
    );
    return;
}
pub unsafe fn __cpp2rust_construct_15(object: LvalueRef<i64>, args: LvalueRef<Const<i32>>) {
    let object = object.as_ptr() as *mut i64;
    let args = args.as_ptr() as *const i32;
    construct_at_16(object, LvalueRef::bind(args));
}
pub unsafe fn __cpp2rust_construct_17(
    object: LvalueRef<std_optional_int_>,
    args: LvalueRef<std_optional_int_>,
) {
    let object = object.as_ptr() as *mut std_optional_int_;
    let args = args.as_ptr() as *mut std_optional_int_;
    construct_at_18(object, LvalueRef::bind(args));
}
pub unsafe fn __cpp2rust_construct_19(object: LvalueRef<std_optional_int_>) {
    let object = object.as_ptr() as *mut std_optional_int_;
    construct_at_20(object);
}
pub unsafe fn __cpp2rust_construct_21(
    object: LvalueRef<Vec<libc::c_char>>,
    args: *const [libc::c_char; 6],
) {
    let object = object.as_ptr() as *mut Vec<libc::c_char>;
    construct_at_22(object, args);
}
pub unsafe fn __cpp2rust_construct_23(object: LvalueRef<bool>, args: LvalueRef<Const<i32>>) {
    let object = object.as_ptr() as *mut bool;
    let args = args.as_ptr() as *const i32;
    construct_at_24(object, LvalueRef::bind(args));
}
pub unsafe fn __cpp2rust_construct_25(object: LvalueRef<Loud>, args: LvalueRef<Const<Loud>>) {
    let object = object.as_ptr() as *mut Loud;
    let args = args.as_ptr() as *const Loud;
    construct_at_26(object, LvalueRef::bind(args));
}
pub unsafe fn __cpp2rust_construct_27(object: LvalueRef<Loud>, args: RvalueRef<Loud>) {
    let object = object.as_ptr() as *mut Loud;
    let args = args.as_ptr() as *mut Loud;
    construct_at_28(object, RvalueRef::bind(args));
}
pub unsafe fn __cpp2rust_construct_29(object: LvalueRef<Loud>, args: RvalueRef<i32>) {
    let object = object.as_ptr() as *mut Loud;
    let args = args.as_ptr() as *mut i32;
    construct_at_30(object, RvalueRef::bind(args));
}
pub unsafe fn __cpp2rust_construct_31(
    object: LvalueRef<std_unique_ptr_int__std_default_delete_int__>,
    args: RvalueRef<std_unique_ptr_int__std_default_delete_int__>,
) {
    let object = object.as_ptr() as *mut std_unique_ptr_int__std_default_delete_int__;
    let args = args.as_ptr() as *mut std_unique_ptr_int__std_default_delete_int__;
    construct_at_32(object, RvalueRef::bind(args));
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[virtual_delete]
#[memberwise(copy_assign, move_assign)]
pub struct std_bad_optional_access {
    pub __base: std_exception,
}
impl std_bad_optional_access {
    const __VTABLE_0: std_exception_VTable = std_exception_VTable {
        __type: TypeInfo::of::<std_bad_optional_access>(c"St19bad_optional_access"),
        __cast: |__this, __type| unsafe {
            let __p = derived_ptr!(__this, std_bad_optional_access, __base)
                as *mut std_bad_optional_access;
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<std_bad_optional_access>() {
                return __p.cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |__this| unsafe {
            let __p = derived_ptr!(__this, std_bad_optional_access, __base)
                as *mut std_bad_optional_access;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
            ::std::mem::drop(Box::from_raw(__p));
        },
        __destroy: |__this| unsafe {
            let __p = derived_ptr!(__this, std_bad_optional_access, __base)
                as *mut std_bad_optional_access;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        what: |__this| unsafe {
            std_bad_optional_access::what(LvalueRef::bind(derived_ptr!(
                __this.as_ptr() as *const std_exception,
                std_bad_optional_access,
                __base
            )
                as *const std_bad_optional_access))
        },
    };
    pub unsafe fn what_virtual(
        this: LvalueRef<Const<std_bad_optional_access>>,
    ) -> *const libc::c_char {
        std_exception::what_virtual(LvalueRef::bind(base_ptr!(
            this.as_ptr() as *const std_bad_optional_access,
            __base
        ) as *const std_exception))
    }
}
impl std_bad_optional_access {
    unsafe fn delete_virtual(__p: *mut std_bad_optional_access) {
        let __p = base_ptr!(__p, __base) as *mut std_exception;
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl std_bad_optional_access {
    unsafe fn destroy_virtual(this: LvalueRef<std_bad_optional_access>) {
        let __p = this.as_ptr() as *mut std_bad_optional_access;
        let __p = base_ptr!(__p, __base) as *mut std_exception;
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl std_bad_optional_access {
    pub unsafe fn what(this: LvalueRef<Const<Self>>) -> *const libc::c_char {
        let this = this.as_ptr() as *const std_bad_optional_access;
        return c"bad optional access".as_ptr();
    }
    pub unsafe fn constructor_2(this: *mut Self, _a0: LvalueRef<Const<std_bad_optional_access>>) {
        let _a0 = _a0.as_ptr() as *const std_bad_optional_access;
        std_exception::constructor_2(&raw mut (*this).__base, LvalueRef::bind(&(*_a0).__base));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&std_bad_optional_access::__VTABLE_0));
    }
    pub unsafe fn constructor_3(this: *mut Self, _a0: RvalueRef<std_bad_optional_access>) {
        let _a0 = _a0.as_ptr() as *mut std_bad_optional_access;
        std_exception::constructor_2(&raw mut (*this).__base, LvalueRef::bind(&mut (*_a0).__base));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&std_bad_optional_access::__VTABLE_0));
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        std_exception::constructor_1(&raw mut (*this).__base);
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&std_bad_optional_access::__VTABLE_0));
    }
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
pub static mut nullopt_33: std::cell::LazyCell<std_nullopt_t> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: std_nullopt_t = ZeroInitialization::zero_init();
            std_nullopt_t::constructor_1(&raw mut __v, 0);
            __v
        }
    });
impl std_optional_int_ {
    pub unsafe fn constructor_6_1(this: *mut Self, value: RvalueRef<i32>) {
        let value = value.as_ptr() as *mut i32;
        std_cpp2rust_optional_storage_int__true_::constructor_2_1(
            &raw mut (*this).__base,
            *std::cell::LazyCell::force_mut(&mut *&raw mut in_place_1),
            RvalueRef::bind(value),
        );
    }
}
static mut trivial__35: std::cell::LazyCell<bool> = std::cell::LazyCell::new(|| unsafe { true });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_optional_int_ {
    pub __base: std_cpp2rust_optional_storage_int__true_,
}
impl std_optional_int_ {
    pub unsafe fn constructor_1(this: *mut Self) {
        std_cpp2rust_optional_storage_int__true_::constructor_1(&raw mut (*this).__base);
    }
    pub unsafe fn constructor_2(this: *mut Self, mut _a0: std_nullopt_t) {
        std_cpp2rust_optional_storage_int__true_::constructor_1(&raw mut (*this).__base);
    }
    pub unsafe fn operator_deref_24(this: LvalueRef<Const<Self>>) -> LvalueRef<Const<i32>> {
        let this = this.as_ptr() as *const std_optional_int_;
        return LvalueRef::bind(&(*this).__base.anon_34.value_);
    }
    pub unsafe fn to_bool(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.as_ptr() as *const std_optional_int_;
        return (*this).__base.has_value_;
    }
    pub unsafe fn has_value(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.as_ptr() as *const std_optional_int_;
        return (*this).__base.has_value_;
    }
    pub unsafe fn value_31(this: LvalueRef<Self>) -> LvalueRef<i32> {
        let this = this.as_ptr() as *mut std_optional_int_;
        std_optional_int_::check(LvalueRef::bind((this).cast_const()));
        return LvalueRef::bind(&mut (*this).__base.anon_34.value_);
    }
    pub unsafe fn value_32(this: RvalueRef<Self>) -> RvalueRef<i32> {
        let this = this.as_ptr() as *mut std_optional_int_;
        std_optional_int_::check(LvalueRef::bind((this).cast_const()));
        return RvalueRef::bind(&mut (*this).__base.anon_34.value_);
    }
    unsafe fn check(this: LvalueRef<Const<Self>>) {
        let this = this.as_ptr() as *const std_optional_int_;
        if !((*this).__base.has_value_) {
            throwing___throw_bad_optional_access_37();
        }
    }
}
impl std_optional_long_ {
    pub unsafe fn constructor_7_1(this: *mut Self, other: LvalueRef<Const<std_optional_int_>>) {
        let other = other.as_ptr() as *const std_optional_int_;
        std_cpp2rust_optional_storage_long__true_::constructor_1(&raw mut (*this).__base);
        if std_optional_int_::has_value(LvalueRef::bind(&raw const (*other))) {
            std_optional_long_::construct_36_const_int_ref(
                LvalueRef::bind(this),
                LvalueRef::bind(
                    &(*((std_optional_int_::operator_deref_24(LvalueRef::bind(&raw const (*other))))
                        .as_ptr() as *const i32)),
                ),
            );
        }
    }
}
static mut trivial__39: std::cell::LazyCell<bool> = std::cell::LazyCell::new(|| unsafe { true });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_optional_long_ {
    pub __base: std_cpp2rust_optional_storage_long__true_,
}
impl std_optional_long_ {
    pub unsafe fn reset(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std_optional_long_;
        if (*this).__base.has_value_ {
            (*this).__base.has_value_ = false;
        }
    }
    pub unsafe fn has_value(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.as_ptr() as *const std_optional_long_;
        return (*this).__base.has_value_;
    }
    pub unsafe fn operator_assign_16_int_0(
        this: LvalueRef<Self>,
        other: LvalueRef<Const<std_optional_int_>>,
    ) -> LvalueRef<std_optional_long_> {
        let this = this.as_ptr() as *mut std_optional_long_;
        let other = other.as_ptr() as *const std_optional_int_;
        if !(std_optional_int_::has_value(LvalueRef::bind(&raw const (*other)))) {
            std_optional_long_::reset(LvalueRef::bind(this));
        } else if (*this).__base.has_value_ {
            (*this).__base.anon_38.value_ =
                (*((std_optional_int_::operator_deref_24(LvalueRef::bind(&raw const (*other))))
                    .as_ptr() as *const i32)) as i64;
        } else {
            std_optional_long_::construct_36_const_int_ref(
                LvalueRef::bind(this),
                LvalueRef::bind(
                    &(*((std_optional_int_::operator_deref_24(LvalueRef::bind(&raw const (*other))))
                        .as_ptr() as *const i32)),
                ),
            );
        }
        return LvalueRef::bind(&mut (*this));
    }
    unsafe fn construct_36_const_int_ref(this: LvalueRef<Self>, args: LvalueRef<Const<i32>>) {
        let this = this.as_ptr() as *mut std_optional_long_;
        let args = args.as_ptr() as *const i32;
        __cpp2rust_construct_15(
            LvalueRef::bind(&mut (*this).__base.anon_38.value_),
            LvalueRef::bind(args),
        );
        (*this).__base.has_value_ = true;
    }
}
impl std_optional_double_ {
    pub unsafe fn constructor_6_1(this: *mut Self, value: RvalueRef<f64>) {
        let value = value.as_ptr() as *mut f64;
        std_cpp2rust_optional_storage_double__true_::constructor_2_1(
            &raw mut (*this).__base,
            *std::cell::LazyCell::force_mut(&mut *&raw mut in_place_1),
            RvalueRef::bind(value),
        );
    }
}
static mut trivial__42: std::cell::LazyCell<bool> = std::cell::LazyCell::new(|| unsafe { true });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_optional_double_ {
    pub __base: std_cpp2rust_optional_storage_double__true_,
}
impl std_optional_double_ {
    pub unsafe fn operator_deref_24(this: LvalueRef<Const<Self>>) -> LvalueRef<Const<f64>> {
        let this = this.as_ptr() as *const std_optional_double_;
        return LvalueRef::bind(&(*this).__base.anon_41.value_);
    }
    pub unsafe fn has_value(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.as_ptr() as *const std_optional_double_;
        return (*this).__base.has_value_;
    }
}
impl std_optional_std_optional_int__ {
    pub unsafe fn constructor_6_1(this: *mut Self, value: LvalueRef<std_optional_int_>) {
        let value = value.as_ptr() as *mut std_optional_int_;
        std_cpp2rust_optional_storage_std_optional_int___true_::constructor_2_1(
            &raw mut (*this).__base,
            *std::cell::LazyCell::force_mut(&mut *&raw mut in_place_1),
            LvalueRef::bind(value),
        );
    }
}
static mut trivial__45: std::cell::LazyCell<bool> = std::cell::LazyCell::new(|| unsafe { true });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_optional_std_optional_int__ {
    pub __base: std_cpp2rust_optional_storage_std_optional_int___true_,
}
impl std_optional_std_optional_int__ {
    pub unsafe fn constructor_1(this: *mut Self) {
        std_cpp2rust_optional_storage_std_optional_int___true_::constructor_1(
            &raw mut (*this).__base,
        );
    }
    pub unsafe fn operator_assign_11(
        this: LvalueRef<Self>,
        mut _a0: std_nullopt_t,
    ) -> LvalueRef<std_optional_std_optional_int__> {
        let this = this.as_ptr() as *mut std_optional_std_optional_int__;
        std_optional_std_optional_int__::reset(LvalueRef::bind(this));
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn reset(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std_optional_std_optional_int__;
        if (*this).__base.has_value_ {
            (*this).__base.has_value_ = false;
        }
    }
    pub unsafe fn operator_arrow_23(this: LvalueRef<Self>) -> *mut std_optional_int_ {
        let this = this.as_ptr() as *mut std_optional_std_optional_int__;
        return &mut (*this).__base.anon_44.value_;
    }
    pub unsafe fn has_value(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.as_ptr() as *const std_optional_std_optional_int__;
        return (*this).__base.has_value_;
    }
    pub unsafe fn operator_assign_15_class_std_optional_int__ref_0(
        this: LvalueRef<Self>,
        value: LvalueRef<std_optional_int_>,
    ) -> LvalueRef<std_optional_std_optional_int__> {
        let this = this.as_ptr() as *mut std_optional_std_optional_int__;
        let value = value.as_ptr() as *mut std_optional_int_;
        if (*this).__base.has_value_ {
            (*this).__base.anon_44.value_ = *value;
        } else {
            std_optional_std_optional_int__::construct_36_class_std_optional_int__ref(
                LvalueRef::bind(this),
                LvalueRef::bind(value),
            );
        }
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn emplace_18(this: LvalueRef<Self>) -> LvalueRef<std_optional_int_> {
        let this = this.as_ptr() as *mut std_optional_std_optional_int__;
        std_optional_std_optional_int__::reset(LvalueRef::bind(this));
        std_optional_std_optional_int__::construct_36(LvalueRef::bind(this));
        return LvalueRef::bind(&mut (*this).__base.anon_44.value_);
    }
    unsafe fn construct_36_class_std_optional_int__ref(
        this: LvalueRef<Self>,
        args: LvalueRef<std_optional_int_>,
    ) {
        let this = this.as_ptr() as *mut std_optional_std_optional_int__;
        let args = args.as_ptr() as *mut std_optional_int_;
        __cpp2rust_construct_17(
            LvalueRef::bind(&mut (*this).__base.anon_44.value_),
            LvalueRef::bind(args),
        );
        (*this).__base.has_value_ = true;
    }
    unsafe fn construct_36(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std_optional_std_optional_int__;
        __cpp2rust_construct_19(LvalueRef::bind(&mut (*this).__base.anon_44.value_));
        (*this).__base.has_value_ = true;
    }
}
impl std_optional_std_basic_string_char__std_char_traits_char___std_allocator_char___ {
    pub unsafe fn constructor_6_1(this: *mut Self, value: *const [libc::c_char; 3]) {
        std_cpp2rust_optional_storage_std_basic_string_char__std_char_traits_char___std_allocator_char____false_::constructor_2_1(&raw mut (*this).__base,  *std::cell::LazyCell::force_mut(&mut *&raw mut in_place_1)  , value ) ;
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
    }
}
impl std_optional_std_basic_string_char__std_char_traits_char___std_allocator_char___ {
    pub unsafe fn constructor_6_2(this: *mut Self, value: RvalueRef<Vec<libc::c_char>>) {
        let value = value.as_ptr() as *mut Vec<libc::c_char>;
        std_cpp2rust_optional_storage_std_basic_string_char__std_char_traits_char___std_allocator_char____false_::constructor_2_2(&raw mut (*this).__base,  *std::cell::LazyCell::force_mut(&mut *&raw mut in_place_1)  , RvalueRef::bind(value )) ;
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
    }
}
impl std_optional_std_basic_string_char__std_char_traits_char___std_allocator_char___ {
    pub unsafe fn constructor_9_3(
        this: *mut Self,
        mut _a0: std_in_place_t,
        args_1: RvalueRef<i32>,
        args_2: RvalueRef<libc::c_char>,
    ) {
        let args_1 = args_1.as_ptr() as *mut i32;
        let args_2 = args_2.as_ptr() as *mut libc::c_char;
        std_cpp2rust_optional_storage_std_basic_string_char__std_char_traits_char___std_allocator_char____false_::constructor_2_3(&raw mut (*this).__base,  *std::cell::LazyCell::force_mut(&mut *&raw mut in_place_1)  , RvalueRef::bind(args_1 ), RvalueRef::bind(args_2 )) ;
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
    }
}
impl std_optional_std_basic_string_char__std_char_traits_char___std_allocator_char___ {
    pub unsafe fn constructor_10_4(
        this: *mut Self,
        mut _a0: std_in_place_t,
        list: ParameterObject<CxxInitializerList<libc::c_char>>,
    ) {
        let list = list.as_ptr() as *mut CxxInitializerList<libc::c_char>;
        std_cpp2rust_optional_storage_std_basic_string_char__std_char_traits_char___std_allocator_char____false_::constructor_2_4(&raw mut (*this).__base,  *std::cell::LazyCell::force_mut(&mut *&raw mut in_place_1)  , LvalueRef::bind(list )) ;
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
    }
}
static mut trivial__48: std::cell::LazyCell<bool> = std::cell::LazyCell::new(|| unsafe { false });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(CppRecord, Destructible)]
pub struct std_optional_std_basic_string_char__std_char_traits_char___std_allocator_char___ { pub __base : std_cpp2rust_optional_storage_std_basic_string_char__std_char_traits_char___std_allocator_char____false_ , }
impl std_optional_std_basic_string_char__std_char_traits_char___std_allocator_char___ {
    pub unsafe fn constructor_2(this: *mut Self, mut _a0: std_nullopt_t) {
        std_cpp2rust_optional_storage_std_basic_string_char__std_char_traits_char___std_allocator_char____false_::constructor_1(&raw mut (*this).__base) ;
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
    }
    pub unsafe fn operator_arrow_23(this: LvalueRef<Self>) -> *mut Vec<libc::c_char> {
        let this =  this.as_ptr() as *mut std_optional_std_basic_string_char__std_char_traits_char___std_allocator_char___  ;
        return &raw mut (*(&raw const (*this).__base.anon_47.value_)
            .cast_mut()
            .cast::<Vec<libc::c_char>>());
    }
    pub unsafe fn operator_deref_24(
        this: LvalueRef<Const<Self>>,
    ) -> LvalueRef<Const<Vec<libc::c_char>>> {
        let this =  this.as_ptr() as *const std_optional_std_basic_string_char__std_char_traits_char___std_allocator_char___  ;
        return LvalueRef::bind(
            &(*(&raw const (*this).__base.anon_47.value_)
                .cast_mut()
                .cast::<Vec<libc::c_char>>()),
        );
    }
    pub unsafe fn operator_deref_25(this: LvalueRef<Self>) -> LvalueRef<Vec<libc::c_char>> {
        let this =  this.as_ptr() as *mut std_optional_std_basic_string_char__std_char_traits_char___std_allocator_char___  ;
        return LvalueRef::bind(
            &mut (*(&raw const (*this).__base.anon_47.value_)
                .cast_mut()
                .cast::<Vec<libc::c_char>>()),
        );
    }
    pub unsafe fn has_value(this: LvalueRef<Const<Self>>) -> bool {
        let this =  this.as_ptr() as *const std_optional_std_basic_string_char__std_char_traits_char___std_allocator_char___  ;
        return (*this).__base.has_value_;
    }
    pub unsafe fn value_32(this: RvalueRef<Self>) -> RvalueRef<Vec<libc::c_char>> {
        let this =  this.as_ptr() as *mut std_optional_std_basic_string_char__std_char_traits_char___std_allocator_char___  ;
        std_optional_std_basic_string_char__std_char_traits_char___std_allocator_char___::check(
            LvalueRef::bind((this).cast_const()),
        );
        return RvalueRef::bind(
            &mut (*(&raw const (*this).__base.anon_47.value_)
                .cast_mut()
                .cast::<Vec<libc::c_char>>()),
        );
    }
    unsafe fn check(this: LvalueRef<Const<Self>>) {
        let this =  this.as_ptr() as *const std_optional_std_basic_string_char__std_char_traits_char___std_allocator_char___  ;
        if !((*this).__base.has_value_) {
            throwing___throw_bad_optional_access_37();
        }
    }
    pub unsafe fn operator_assign_15_const_char__ref_arr6arr_0(
        this: LvalueRef<Self>,
        value: *const [libc::c_char; 6],
    ) -> LvalueRef<std_optional_std_basic_string_char__std_char_traits_char___std_allocator_char___>
    {
        let this =  this.as_ptr() as *mut std_optional_std_basic_string_char__std_char_traits_char___std_allocator_char___  ;
        if (*this).__base.has_value_ {
            {
                let mut __tmp_1 = { (*value).as_ptr() };
                let mut __s = ::std::slice::from_raw_parts(__tmp_1, libc::strlen(__tmp_1)).to_vec();
                __s.push(0);
                (*(&raw const (*this).__base.anon_47.value_)
                    .cast_mut()
                    .cast::<Vec<libc::c_char>>()) = __s;
            };
        } else {
            std_optional_std_basic_string_char__std_char_traits_char___std_allocator_char___::construct_36_const_char__ref_arr6arr ( LvalueRef::bind(this ) , value , ) ;
        }
        return LvalueRef::bind(&mut (*this));
    }
    unsafe fn construct_36_const_char__ref_arr6arr(
        this: LvalueRef<Self>,
        args: *const [libc::c_char; 6],
    ) {
        let this =  this.as_ptr() as *mut std_optional_std_basic_string_char__std_char_traits_char___std_allocator_char___  ;
        __cpp2rust_construct_21(
            LvalueRef::bind(
                &mut (*(&raw const (*this).__base.anon_47.value_)
                    .cast_mut()
                    .cast::<Vec<libc::c_char>>()),
            ),
            args,
        );
        (*this).__base.has_value_ = true;
    }
}
impl std_optional_std_basic_string_view_char__std_char_traits_char___ {
    pub unsafe fn constructor_6_1(this: *mut Self, value: *const [libc::c_char; 5]) {
        std_cpp2rust_optional_storage_std_basic_string_view_char__std_char_traits_char____true_::constructor_2_1(&raw mut (*this).__base,  *std::cell::LazyCell::force_mut(&mut *&raw mut in_place_1)  , value ) ;
    }
}
static mut trivial__51: std::cell::LazyCell<bool> = std::cell::LazyCell::new(|| unsafe { true });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_optional_std_basic_string_view_char__std_char_traits_char___ {
    pub __base:
        std_cpp2rust_optional_storage_std_basic_string_view_char__std_char_traits_char____true_,
}
impl std_optional_std_basic_string_view_char__std_char_traits_char___ {
    pub unsafe fn operator_deref_25(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std_basic_string_view_char__std_char_traits_char__> {
        let this =
            this.as_ptr() as *mut std_optional_std_basic_string_view_char__std_char_traits_char___;
        return LvalueRef::bind(&mut (*this).__base.anon_50.value_);
    }
    pub unsafe fn to_bool(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.as_ptr()
            as *const std_optional_std_basic_string_view_char__std_char_traits_char___;
        return (*this).__base.has_value_;
    }
}
impl std_optional_bool_ {
    pub unsafe fn constructor_7_1(this: *mut Self, other: LvalueRef<Const<std_optional_int_>>) {
        let other = other.as_ptr() as *const std_optional_int_;
        std_cpp2rust_optional_storage_bool__true_::constructor_1(&raw mut (*this).__base);
        if std_optional_int_::has_value(LvalueRef::bind(&raw const (*other))) {
            std_optional_bool_::construct_36_const_int_ref(
                LvalueRef::bind(this),
                LvalueRef::bind(
                    &(*((std_optional_int_::operator_deref_24(LvalueRef::bind(&raw const (*other))))
                        .as_ptr() as *const i32)),
                ),
            );
        }
    }
}
static mut trivial__54: std::cell::LazyCell<bool> = std::cell::LazyCell::new(|| unsafe { true });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_optional_bool_ {
    pub __base: std_cpp2rust_optional_storage_bool__true_,
}
impl std_optional_bool_ {
    pub unsafe fn operator_deref_25(this: LvalueRef<Self>) -> LvalueRef<bool> {
        let this = this.as_ptr() as *mut std_optional_bool_;
        return LvalueRef::bind(&mut (*this).__base.anon_53.value_);
    }
    unsafe fn construct_36_const_int_ref(this: LvalueRef<Self>, args: LvalueRef<Const<i32>>) {
        let this = this.as_ptr() as *mut std_optional_bool_;
        let args = args.as_ptr() as *const i32;
        __cpp2rust_construct_23(
            LvalueRef::bind(&mut (*this).__base.anon_53.value_),
            LvalueRef::bind(args),
        );
        (*this).__base.has_value_ = true;
    }
}
impl std_optional_FromOptional_ {
    pub unsafe fn constructor_6_1(this: *mut Self, value: LvalueRef<std_optional_int_>) {
        let value = value.as_ptr() as *mut std_optional_int_;
        std_cpp2rust_optional_storage_FromOptional__true_::constructor_2_1(
            &raw mut (*this).__base,
            *std::cell::LazyCell::force_mut(&mut *&raw mut in_place_1),
            LvalueRef::bind(value),
        );
    }
}
static mut trivial__57: std::cell::LazyCell<bool> = std::cell::LazyCell::new(|| unsafe { true });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_optional_FromOptional_ {
    pub __base: std_cpp2rust_optional_storage_FromOptional__true_,
}
impl std_optional_FromOptional_ {
    pub unsafe fn operator_arrow_23(this: LvalueRef<Self>) -> *mut FromOptional {
        let this = this.as_ptr() as *mut std_optional_FromOptional_;
        return &mut (*this).__base.anon_56.value_;
    }
    pub unsafe fn has_value(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.as_ptr() as *const std_optional_FromOptional_;
        return (*this).__base.has_value_;
    }
}
impl std_optional_Loud_ {
    pub unsafe fn constructor_6_1(this: *mut Self, value: RvalueRef<i32>) {
        let value = value.as_ptr() as *mut i32;
        std_cpp2rust_optional_storage_Loud__false_::constructor_2_1(
            &raw mut (*this).__base,
            *std::cell::LazyCell::force_mut(&mut *&raw mut in_place_1),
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
static mut trivial__60: std::cell::LazyCell<bool> = std::cell::LazyCell::new(|| unsafe { false });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(CppRecord, Destructible)]
pub struct std_optional_Loud_ {
    pub __base: std_cpp2rust_optional_storage_Loud__false_,
}
impl std_optional_Loud_ {
    pub unsafe fn constructor_4(this: *mut Self, other: LvalueRef<Const<std_optional_Loud_>>) {
        let other = other.as_ptr() as *const std_optional_Loud_;
        std_cpp2rust_optional_storage_Loud__false_::constructor_1(&raw mut (*this).__base);
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
        if (*other).__base.has_value_ {
            std_optional_Loud_::construct_36_const_struct_Loud_ref(
                LvalueRef::bind(this),
                LvalueRef::bind(
                    &(*(&raw const (*other).__base.anon_59.value_)
                        .cast_mut()
                        .cast::<Loud>()),
                ),
            );
        }
    }
    pub unsafe fn operator_assign_11(
        this: LvalueRef<Self>,
        mut _a0: std_nullopt_t,
    ) -> LvalueRef<std_optional_Loud_> {
        let this = this.as_ptr() as *mut std_optional_Loud_;
        std_optional_Loud_::reset(LvalueRef::bind(this));
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn swap(this: LvalueRef<Self>, other: LvalueRef<std_optional_Loud_>) {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.as_ptr() as *mut std_optional_Loud_;
        let other = other.as_ptr() as *mut std_optional_Loud_;
        if ((*this).__base.has_value_) && ((*other).__base.has_value_) {
            swap(
                (&raw mut (*(&raw const (*this).__base.anon_59.value_)
                    .cast_mut()
                    .cast::<Loud>()))
                    .bind_lvalue(),
                (&raw mut (*(&raw const (*other).__base.anon_59.value_)
                    .cast_mut()
                    .cast::<Loud>()))
                    .bind_lvalue(),
            );
        } else if (*this).__base.has_value_ {
            std_optional_Loud_::construct_36_struct_Loud(
                LvalueRef::bind(&raw mut (*other)),
                RvalueRef::bind(
                    &mut (*(&raw const (*this).__base.anon_59.value_)
                        .cast_mut()
                        .cast::<Loud>()),
                ),
            );
            std_optional_Loud_::reset(LvalueRef::bind(this));
        } else if (*other).__base.has_value_ {
            std_optional_Loud_::construct_36_struct_Loud(
                LvalueRef::bind(this),
                RvalueRef::bind(
                    &mut (*(&raw const (*other).__base.anon_59.value_)
                        .cast_mut()
                        .cast::<Loud>()),
                ),
            );
            std_optional_Loud_::reset(LvalueRef::bind(&raw mut (*other)));
        }
    }
    pub unsafe fn reset(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std_optional_Loud_;
        if (*this).__base.has_value_ {
            (*this).__base.has_value_ = false;
            <Loud as Destructible>::destroy(LvalueRef::bind(
                &raw mut (*(&raw const (*this).__base.anon_59.value_)
                    .cast_mut()
                    .cast::<Loud>()),
            ));
        }
    }
    pub unsafe fn operator_arrow_23(this: LvalueRef<Self>) -> *mut Loud {
        let this = this.as_ptr() as *mut std_optional_Loud_;
        return &raw mut (*(&raw const (*this).__base.anon_59.value_)
            .cast_mut()
            .cast::<Loud>());
    }
    pub unsafe fn operator_deref_24(this: LvalueRef<Const<Self>>) -> LvalueRef<Const<Loud>> {
        let this = this.as_ptr() as *const std_optional_Loud_;
        return LvalueRef::bind(
            &(*(&raw const (*this).__base.anon_59.value_)
                .cast_mut()
                .cast::<Loud>()),
        );
    }
    pub unsafe fn operator_deref_26(this: RvalueRef<Self>) -> RvalueRef<Loud> {
        let this = this.as_ptr() as *mut std_optional_Loud_;
        return RvalueRef::bind(
            &mut (*(&raw const (*this).__base.anon_59.value_)
                .cast_mut()
                .cast::<Loud>()),
        );
    }
    pub unsafe fn has_value(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.as_ptr() as *const std_optional_Loud_;
        return (*this).__base.has_value_;
    }
    pub unsafe fn value_32(this: RvalueRef<Self>) -> RvalueRef<Loud> {
        let this = this.as_ptr() as *mut std_optional_Loud_;
        std_optional_Loud_::check(LvalueRef::bind((this).cast_const()));
        return RvalueRef::bind(
            &mut (*(&raw const (*this).__base.anon_59.value_)
                .cast_mut()
                .cast::<Loud>()),
        );
    }
    unsafe fn check(this: LvalueRef<Const<Self>>) {
        let this = this.as_ptr() as *const std_optional_Loud_;
        if !((*this).__base.has_value_) {
            throwing___throw_bad_optional_access_37();
        }
    }
    pub unsafe fn emplace_18_int(this: LvalueRef<Self>, args: RvalueRef<i32>) -> LvalueRef<Loud> {
        let this = this.as_ptr() as *mut std_optional_Loud_;
        let args = args.as_ptr() as *mut i32;
        std_optional_Loud_::reset(LvalueRef::bind(this));
        std_optional_Loud_::construct_36_int(LvalueRef::bind(this), RvalueRef::bind(args));
        return LvalueRef::bind(
            &mut (*(&raw const (*this).__base.anon_59.value_)
                .cast_mut()
                .cast::<Loud>()),
        );
    }
    pub unsafe fn value_or_34_int(
        this: LvalueRef<Const<Self>>,
        __return: *mut Loud,
        other: RvalueRef<i32>,
    ) {
        let this = this.as_ptr() as *const std_optional_Loud_;
        let other = other.as_ptr() as *mut i32;
        if (*this).__base.has_value_ {
            Loud::constructor_2(
                __return,
                LvalueRef::bind(
                    &(*(&raw const (*this).__base.anon_59.value_)
                        .cast_mut()
                        .cast::<Loud>()),
                ),
            );
            return;
        }
        Loud::constructor_1(__return, *other);
        return;
    }
    unsafe fn construct_36_const_struct_Loud_ref(
        this: LvalueRef<Self>,
        args: LvalueRef<Const<Loud>>,
    ) {
        let this = this.as_ptr() as *mut std_optional_Loud_;
        let args = args.as_ptr() as *const Loud;
        __cpp2rust_construct_25(
            LvalueRef::bind(
                &mut (*(&raw const (*this).__base.anon_59.value_)
                    .cast_mut()
                    .cast::<Loud>()),
            ),
            LvalueRef::bind(args),
        );
        (*this).__base.has_value_ = true;
    }
    unsafe fn construct_36_struct_Loud(this: LvalueRef<Self>, args: RvalueRef<Loud>) {
        let this = this.as_ptr() as *mut std_optional_Loud_;
        let args = args.as_ptr() as *mut Loud;
        __cpp2rust_construct_27(
            LvalueRef::bind(
                &mut (*(&raw const (*this).__base.anon_59.value_)
                    .cast_mut()
                    .cast::<Loud>()),
            ),
            RvalueRef::bind(args),
        );
        (*this).__base.has_value_ = true;
    }
    unsafe fn construct_36_int(this: LvalueRef<Self>, args: RvalueRef<i32>) {
        let this = this.as_ptr() as *mut std_optional_Loud_;
        let args = args.as_ptr() as *mut i32;
        __cpp2rust_construct_29(
            LvalueRef::bind(
                &mut (*(&raw const (*this).__base.anon_59.value_)
                    .cast_mut()
                    .cast::<Loud>()),
            ),
            RvalueRef::bind(args),
        );
        (*this).__base.has_value_ = true;
    }
}
impl CopyAssignable for std_optional_Loud_ {
    unsafe fn copy_assign(
        this: LvalueRef<Self>,
        other: LvalueRef<Const<std_optional_Loud_>>,
    ) -> LvalueRef<std_optional_Loud_> {
        let this = this.as_ptr() as *mut std_optional_Loud_;
        let other = other.as_ptr() as *const std_optional_Loud_;
        if ((this).cast_const()) == (other) {
            return LvalueRef::bind(&mut (*this));
        }
        if !((*other).__base.has_value_) {
            std_optional_Loud_::reset(LvalueRef::bind(this));
        } else if (*this).__base.has_value_ {
            {
                let _o: *const Loud = &(*(&raw const (*other).__base.anon_59.value_)
                    .cast_mut()
                    .cast::<Loud>());
                assign!(
                    (*(&raw const (*this).__base.anon_59.value_)
                        .cast_mut()
                        .cast::<Loud>()) = *_o
                )
            };
        } else {
            std_optional_Loud_::construct_36_const_struct_Loud_ref(
                LvalueRef::bind(this),
                LvalueRef::bind(
                    &(*(&raw const (*other).__base.anon_59.value_)
                        .cast_mut()
                        .cast::<Loud>()),
                ),
            );
        }
        return LvalueRef::bind(&mut (*this));
    }
}
impl MoveAssignable for std_optional_Loud_ {
    unsafe fn move_assign(
        this: LvalueRef<Self>,
        other: RvalueRef<std_optional_Loud_>,
    ) -> LvalueRef<std_optional_Loud_> {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.as_ptr() as *mut std_optional_Loud_;
        let other = other.as_ptr() as *mut std_optional_Loud_;
        if (this) == (other) {
            return LvalueRef::bind(&mut (*this));
        }
        if !((*other).__base.has_value_) {
            std_optional_Loud_::reset(LvalueRef::bind(this));
        } else if (*this).__base.has_value_ {
            {
                let _o: *mut Loud = &mut (*(&raw const (*other).__base.anon_59.value_)
                    .cast_mut()
                    .cast::<Loud>());
                assign!(
                    (*(&raw const (*this).__base.anon_59.value_)
                        .cast_mut()
                        .cast::<Loud>()) = RvalueRef(*_o)
                )
            };
        } else {
            std_optional_Loud_::construct_36_struct_Loud(
                LvalueRef::bind(this),
                RvalueRef::bind(
                    &mut (*(&raw const (*other).__base.anon_59.value_)
                        .cast_mut()
                        .cast::<Loud>()),
                ),
            );
        }
        return LvalueRef::bind(&mut (*this));
    }
}
impl std_optional_std_unique_ptr_int__std_default_delete_int___ {
    pub unsafe fn constructor_6_1(
        this: *mut Self,
        value: RvalueRef<std_unique_ptr_int__std_default_delete_int__>,
    ) {
        let value = value.as_ptr() as *mut std_unique_ptr_int__std_default_delete_int__;
        std_cpp2rust_optional_storage_std_unique_ptr_int__std_default_delete_int____false_::constructor_2_1(&raw mut (*this).__base,  *std::cell::LazyCell::force_mut(&mut *&raw mut in_place_1)  , RvalueRef::bind(value )) ;
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
    }
}
static mut trivial__63: std::cell::LazyCell<bool> = std::cell::LazyCell::new(|| unsafe { false });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_three_way_comparable]
#[derive(CppRecord, Destructible)]
pub struct std_optional_std_unique_ptr_int__std_default_delete_int___ {
    pub __base: std_cpp2rust_optional_storage_std_unique_ptr_int__std_default_delete_int____false_,
}
impl std_optional_std_unique_ptr_int__std_default_delete_int___ {
    pub unsafe fn constructor_1(this: *mut Self) {
        std_cpp2rust_optional_storage_std_unique_ptr_int__std_default_delete_int____false_::constructor_1(&raw mut (*this).__base) ;
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
    }
    pub unsafe fn constructor_5(
        this: *mut Self,
        other: RvalueRef<std_optional_std_unique_ptr_int__std_default_delete_int___>,
    ) {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let other =
            other.as_ptr() as *mut std_optional_std_unique_ptr_int__std_default_delete_int___;
        std_cpp2rust_optional_storage_std_unique_ptr_int__std_default_delete_int____false_::constructor_1(&raw mut (*this).__base) ;
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
        if (*other).__base.has_value_ {
            std_optional_std_unique_ptr_int__std_default_delete_int___::construct_36_class_std_unique_ptr_int_ ( LvalueRef::bind(this ) , RvalueRef ::bind ( & mut (*(&raw const ( * other ) . __base . anon_62 . value_ ).cast_mut().cast::<std_unique_ptr_int__std_default_delete_int__ >()) ) , ) ;
        }
    }
    pub unsafe fn operator_deref_25(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std_unique_ptr_int__std_default_delete_int__> {
        let this = this.as_ptr() as *mut std_optional_std_unique_ptr_int__std_default_delete_int___;
        return LvalueRef::bind(
            &mut (*(&raw const (*this).__base.anon_62.value_)
                .cast_mut()
                .cast::<std_unique_ptr_int__std_default_delete_int__>()),
        );
    }
    pub unsafe fn to_bool(this: LvalueRef<Const<Self>>) -> bool {
        let this =
            this.as_ptr() as *const std_optional_std_unique_ptr_int__std_default_delete_int___;
        return (*this).__base.has_value_;
    }
    unsafe fn construct_36_class_std_unique_ptr_int_(
        this: LvalueRef<Self>,
        args: RvalueRef<std_unique_ptr_int__std_default_delete_int__>,
    ) {
        let this = this.as_ptr() as *mut std_optional_std_unique_ptr_int__std_default_delete_int___;
        let args = args.as_ptr() as *mut std_unique_ptr_int__std_default_delete_int__;
        __cpp2rust_construct_31(
            LvalueRef::bind(
                &mut (*(&raw const (*this).__base.anon_62.value_)
                    .cast_mut()
                    .cast::<std_unique_ptr_int__std_default_delete_int__>()),
            ),
            RvalueRef::bind(args),
        );
        (*this).__base.has_value_ = true;
    }
}
impl std_optional_std_vector_int__std_allocator_int___ {
    pub unsafe fn constructor_10_1(
        this: *mut Self,
        mut _a0: std_in_place_t,
        list: ParameterObject<CxxInitializerList<i32>>,
    ) {
        let list = list.as_ptr() as *mut CxxInitializerList<i32>;
        std_cpp2rust_optional_storage_std_vector_int__std_allocator_int____false_::constructor_2_1(
            &raw mut (*this).__base,
            *std::cell::LazyCell::force_mut(&mut *&raw mut in_place_1),
            LvalueRef::bind(list),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
    }
}
static mut trivial__66: std::cell::LazyCell<bool> = std::cell::LazyCell::new(|| unsafe { false });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(CppRecord, Destructible)]
pub struct std_optional_std_vector_int__std_allocator_int___ {
    pub __base: std_cpp2rust_optional_storage_std_vector_int__std_allocator_int____false_,
}
impl std_optional_std_vector_int__std_allocator_int___ {
    pub unsafe fn operator_arrow_23(this: LvalueRef<Self>) -> *mut CxxVector<i32> {
        let this = this.as_ptr() as *mut std_optional_std_vector_int__std_allocator_int___;
        return &raw mut (*(&raw const (*this).__base.anon_65.value_)
            .cast_mut()
            .cast::<CxxVector<i32>>());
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
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_cpp2rust_optional_unusable_false_ {
    __empty: EmptyObject,
}
impl std_cpp2rust_optional_unusable_false_ {}
pub static mut cpp2rust_is_trivial_optional_36: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { (true) && (true) && (true) && (true) && (true) });
pub static mut cpp2rust_is_trivial_optional_40: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { (true) && (true) && (true) && (true) && (true) });
pub static mut cpp2rust_is_trivial_optional_43: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { (true) && (true) && (true) && (true) && (true) });
pub static mut cpp2rust_is_trivial_optional_46: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { (true) && (true) && (true) && (true) && (true) });
pub static mut cpp2rust_is_trivial_optional_49: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { (false) && (false) && (false) && (false) && (false) });
pub static mut cpp2rust_is_trivial_optional_52: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { (true) && (true) && (true) && (true) && (true) });
pub static mut cpp2rust_is_trivial_optional_55: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { (true) && (true) && (true) && (true) && (true) });
pub static mut cpp2rust_is_trivial_optional_58: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { (true) && (true) && (true) && (true) && (true) });
pub static mut cpp2rust_is_trivial_optional_61: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { (false) && (false) && (false) && (false) && (false) });
pub static mut cpp2rust_is_trivial_optional_64: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { (false) && (false) && (false) && (false) && (false) });
pub static mut cpp2rust_is_trivial_optional_67: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { (false) && (false) && (false) && (false) && (false) });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_cpp2rust_invoke_t {
    __empty: EmptyObject,
}
impl std_cpp2rust_optional_storage_int__true_ {
    pub unsafe fn constructor_2_1(this: *mut Self, mut _a0: std_in_place_t, args: RvalueRef<i32>) {
        let args = args.as_ptr() as *mut i32;
        (&raw mut (*this).anon_34).write(anon_34 { value_: (*args) });
        (&raw mut (*this).has_value_).write(true);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub union anon_34 {
    pub none_: libc::c_char,
    pub value_: i32,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_cpp2rust_optional_storage_int__true_ {
    pub anon_34: anon_34,
    pub has_value_: bool,
}
impl std_cpp2rust_optional_storage_int__true_ {
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).anon_34).write(anon_34 {
            none_: (0 as libc::c_char),
        });
        (&raw mut (*this).has_value_).write(false);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub union anon_38 {
    pub none_: libc::c_char,
    pub value_: i64,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_cpp2rust_optional_storage_long__true_ {
    pub anon_38: anon_38,
    pub has_value_: bool,
}
impl std_cpp2rust_optional_storage_long__true_ {
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).anon_38).write(anon_38 {
            none_: (0 as libc::c_char),
        });
        (&raw mut (*this).has_value_).write(false);
    }
}
impl std_cpp2rust_optional_storage_double__true_ {
    pub unsafe fn constructor_2_1(this: *mut Self, mut _a0: std_in_place_t, args: RvalueRef<f64>) {
        let args = args.as_ptr() as *mut f64;
        (&raw mut (*this).anon_41).write(anon_41 { value_: (*args) });
        (&raw mut (*this).has_value_).write(true);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub union anon_41 {
    pub none_: libc::c_char,
    pub value_: f64,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_cpp2rust_optional_storage_double__true_ {
    pub anon_41: anon_41,
    pub has_value_: bool,
}
impl std_cpp2rust_optional_storage_double__true_ {}
impl std_cpp2rust_optional_storage_std_optional_int___true_ {
    pub unsafe fn constructor_2_1(
        this: *mut Self,
        mut _a0: std_in_place_t,
        args: LvalueRef<std_optional_int_>,
    ) {
        let args = args.as_ptr() as *mut std_optional_int_;
        (&raw mut (*this).anon_44).write(anon_44 { value_: (*args) });
        (&raw mut (*this).has_value_).write(true);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub union anon_44 {
    pub none_: libc::c_char,
    pub value_: std_optional_int_,
}
impl Default for anon_44 {
    fn default() -> Self {
        unsafe { std::mem::zeroed() }
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_cpp2rust_optional_storage_std_optional_int___true_ {
    pub anon_44: anon_44,
    pub has_value_: bool,
}
impl std_cpp2rust_optional_storage_std_optional_int___true_ {
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).anon_44).write(anon_44 {
            none_: (0 as libc::c_char),
        });
        (&raw mut (*this).has_value_).write(false);
    }
}
impl std_cpp2rust_optional_storage_std_basic_string_char__std_char_traits_char___std_allocator_char____false_ { pub unsafe fn constructor_2_1(this: *mut Self, mut _a0: std_in_place_t , args: *const [ libc::c_char ; 3] , ) { (&raw mut (*this).anon_47).write(anon_47 { value_ : ::std::mem::ManuallyDrop::new ( { let mut __tmp_2 = { ( * args ) .as_ptr()  }; std::slice::from_raw_parts( __tmp_2  , (0..).take_while(|&i| *(__tmp_2 ).add(i) != 0).count() + 1).to_vec() } ) } ); let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).anon_47));
 } }); (&raw mut (*this).has_value_).write(true ); } }
impl std_cpp2rust_optional_storage_std_basic_string_char__std_char_traits_char___std_allocator_char____false_ { pub unsafe fn constructor_2_3(this: *mut Self, mut _a0: std_in_place_t , args_1: RvalueRef<i32 >, args_2: RvalueRef<libc::c_char >, ) { let args_1 =  args_1.as_ptr() as *mut i32  ; let args_2 =  args_2.as_ptr() as *mut libc::c_char  ; (&raw mut (*this).anon_47).write(unsafe { std::mem::zeroed() }); { temporary!(__tmp_3: CxxAllocator<libc::c_char> = ZeroInitialization::zero_init());  { temporary!(__tmp_3 = CxxAllocator::zero_init() ); throwing_basic_string_construct_123 ( (&raw const (*(&raw mut (*this).anon_47)).value_).cast_mut().cast::<Vec<libc::c_char> >() ,   (   * args_1   ) as usize   ,   * args_2   , LvalueRef ::bind ( & mut __tmp_3 ) , ) }   } ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).anon_47));
 } }); (&raw mut (*this).has_value_).write(true ); } }
impl std_cpp2rust_optional_storage_std_basic_string_char__std_char_traits_char___std_allocator_char____false_ { pub unsafe fn constructor_2_4(this: *mut Self, mut _a0: std_in_place_t , args: LvalueRef<CxxInitializerList<libc::c_char> >, ) { let args =  args.as_ptr() as *mut CxxInitializerList<libc::c_char>  ; (&raw mut (*this).anon_47).write(unsafe { std::mem::zeroed() }); { temporary!(__tmp_4: CxxInitializerList<libc::c_char> = ZeroInitialization::zero_init());temporary!(__tmp_5: CxxAllocator<libc::c_char> = ZeroInitialization::zero_init());  { temporary!(__tmp_4 = ( * args ) .clone() ); temporary!(__tmp_5 = CxxAllocator::zero_init() ); basic_string_construct_124 ( (&raw const (*(&raw mut (*this).anon_47)).value_).cast_mut().cast::<Vec<libc::c_char> >() , ParameterObject::bind(& mut __tmp_4) , LvalueRef ::bind ( & mut __tmp_5 ) , ) }   } ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).anon_47));
 } }); (&raw mut (*this).has_value_).write(true ); } }
impl std_cpp2rust_optional_storage_std_basic_string_char__std_char_traits_char___std_allocator_char____false_ { pub unsafe fn constructor_2_2(this: *mut Self, mut _a0: std_in_place_t , args: RvalueRef<Vec<libc::c_char> >, ) { let args =  args.as_ptr() as *mut Vec<libc::c_char>  ; (&raw mut (*this).anon_47).write(anon_47 { value_ : ::std::mem::ManuallyDrop::new ( std::mem::replace( &mut ( * args )  , vec![0]) ) } ); let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).anon_47));
 } }); (&raw mut (*this).has_value_).write(true ); } }
#[repr(C)]
#[derive(TypeTraits, CppRecord, Destructible)]
pub union anon_47 {
    pub none_: libc::c_char,
    pub value_: ::std::mem::ManuallyDrop<Vec<libc::c_char>>,
}
impl Default for anon_47 {
    fn default() -> Self {
        unsafe { std::mem::zeroed() }
    }
}
#[repr(C)]
#[derive(TypeTraits, CppRecord)]
pub struct std_cpp2rust_optional_storage_std_basic_string_char__std_char_traits_char___std_allocator_char____false_
{
    pub anon_47: anon_47,
    pub has_value_: bool,
}
impl std_cpp2rust_optional_storage_std_basic_string_char__std_char_traits_char___std_allocator_char____false_ { pub unsafe fn constructor_1(this: *mut Self, ) { (&raw mut (*this).anon_47).write(anon_47 { none_ : (0 as libc::c_char) } ); let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).anon_47));
 } }); (&raw mut (*this).has_value_).write(false ); } }
impl Destructible for std_cpp2rust_optional_storage_std_basic_string_char__std_char_traits_char___std_allocator_char____false_ { unsafe fn destroy ( this: LvalueRef<Self> , ) { let this =  this.as_ptr() as *mut std_cpp2rust_optional_storage_std_basic_string_char__std_char_traits_char___std_allocator_char____false_  ; if ( * this ) . has_value_ { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*(&raw const ( * this ) . anon_47 . value_ ).cast_mut().cast::<Vec<libc::c_char> >()) )) ;
} Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).anon_47));
} }
impl std_cpp2rust_optional_storage_std_basic_string_view_char__std_char_traits_char____true_ {
    pub unsafe fn constructor_2_1(
        this: *mut Self,
        mut _a0: std_in_place_t,
        args: *const [libc::c_char; 5],
    ) {
        (&raw mut (*this).anon_50).write(unsafe { std::mem::zeroed() });
        std_basic_string_view_char__std_char_traits_char__::constructor_4(
            &raw mut (*(&raw mut (*this).anon_50)).value_,
            (*args).as_ptr(),
        );
        (&raw mut (*this).has_value_).write(true);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub union anon_50 {
    pub none_: libc::c_char,
    pub value_: std_basic_string_view_char__std_char_traits_char__,
}
impl Default for anon_50 {
    fn default() -> Self {
        unsafe { std::mem::zeroed() }
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_cpp2rust_optional_storage_std_basic_string_view_char__std_char_traits_char____true_ {
    pub anon_50: anon_50,
    pub has_value_: bool,
}
impl std_cpp2rust_optional_storage_std_basic_string_view_char__std_char_traits_char____true_ {}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub union anon_53 {
    pub none_: libc::c_char,
    pub value_: bool,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_cpp2rust_optional_storage_bool__true_ {
    pub anon_53: anon_53,
    pub has_value_: bool,
}
impl std_cpp2rust_optional_storage_bool__true_ {
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).anon_53).write(anon_53 {
            none_: (0 as libc::c_char),
        });
        (&raw mut (*this).has_value_).write(false);
    }
}
impl std_cpp2rust_optional_storage_FromOptional__true_ {
    pub unsafe fn constructor_2_1(
        this: *mut Self,
        mut _a0: std_in_place_t,
        args: LvalueRef<std_optional_int_>,
    ) {
        let args = args.as_ptr() as *mut std_optional_int_;
        (&raw mut (*this).anon_56).write(unsafe { std::mem::zeroed() });
        FromOptional::constructor_1(
            &raw mut (*(&raw mut (*this).anon_56)).value_,
            LvalueRef::bind(args),
        );
        (&raw mut (*this).has_value_).write(true);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub union anon_56 {
    pub none_: libc::c_char,
    pub value_: FromOptional,
}
impl Default for anon_56 {
    fn default() -> Self {
        unsafe { std::mem::zeroed() }
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_cpp2rust_optional_storage_FromOptional__true_ {
    pub anon_56: anon_56,
    pub has_value_: bool,
}
impl std_cpp2rust_optional_storage_FromOptional__true_ {}
impl std_cpp2rust_optional_storage_Loud__false_ {
    pub unsafe fn constructor_2_1(this: *mut Self, mut _a0: std_in_place_t, args: RvalueRef<i32>) {
        let args = args.as_ptr() as *mut i32;
        (&raw mut (*this).anon_59).write(unsafe { std::mem::zeroed() });
        Loud::constructor_1(
            (&raw const (*(&raw mut (*this).anon_59)).value_)
                .cast_mut()
                .cast::<Loud>(),
            *args,
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).anon_59));
            }
        });
        (&raw mut (*this).has_value_).write(true);
    }
}
#[repr(C)]
#[derive(TypeTraits, CppRecord, Destructible)]
pub union anon_59 {
    pub none_: libc::c_char,
    pub value_: ::std::mem::ManuallyDrop<Loud>,
}
impl Default for anon_59 {
    fn default() -> Self {
        unsafe { std::mem::zeroed() }
    }
}
#[repr(C)]
#[derive(TypeTraits, CppRecord)]
pub struct std_cpp2rust_optional_storage_Loud__false_ {
    pub anon_59: anon_59,
    pub has_value_: bool,
}
impl std_cpp2rust_optional_storage_Loud__false_ {
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).anon_59).write(anon_59 {
            none_: (0 as libc::c_char),
        });
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).anon_59));
            }
        });
        (&raw mut (*this).has_value_).write(false);
    }
}
impl Destructible for std_cpp2rust_optional_storage_Loud__false_ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std_cpp2rust_optional_storage_Loud__false_;
        if (*this).has_value_ {
            <Loud as Destructible>::destroy(LvalueRef::bind(
                &raw mut (*(&raw const (*this).anon_59.value_)
                    .cast_mut()
                    .cast::<Loud>()),
            ));
        }
        Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).anon_59));
    }
}
impl std_cpp2rust_optional_storage_std_unique_ptr_int__std_default_delete_int____false_ {
    pub unsafe fn constructor_2_1(
        this: *mut Self,
        mut _a0: std_in_place_t,
        args: RvalueRef<std_unique_ptr_int__std_default_delete_int__>,
    ) {
        let args = args.as_ptr() as *mut std_unique_ptr_int__std_default_delete_int__;
        (&raw mut (*this).anon_62).write(unsafe { std::mem::zeroed() });
        std_unique_ptr_int__std_default_delete_int__::constructor_6(
            (&raw const (*(&raw mut (*this).anon_62)).value_)
                .cast_mut()
                .cast::<std_unique_ptr_int__std_default_delete_int__>(),
            RvalueRef::bind(args),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).anon_62));
            }
        });
        (&raw mut (*this).has_value_).write(true);
    }
}
#[repr(C)]
#[derive(TypeTraits, CppRecord, Destructible)]
pub union anon_62 {
    pub none_: libc::c_char,
    pub value_: ::std::mem::ManuallyDrop<std_unique_ptr_int__std_default_delete_int__>,
}
impl Default for anon_62 {
    fn default() -> Self {
        unsafe { std::mem::zeroed() }
    }
}
#[repr(C)]
#[derive(TypeTraits, CppRecord)]
pub struct std_cpp2rust_optional_storage_std_unique_ptr_int__std_default_delete_int____false_ {
    pub anon_62: anon_62,
    pub has_value_: bool,
}
impl std_cpp2rust_optional_storage_std_unique_ptr_int__std_default_delete_int____false_ {
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).anon_62).write(anon_62 {
            none_: (0 as libc::c_char),
        });
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).anon_62));
            }
        });
        (&raw mut (*this).has_value_).write(false);
    }
}
impl Destructible
    for std_cpp2rust_optional_storage_std_unique_ptr_int__std_default_delete_int____false_
{
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this =  this.as_ptr() as *mut std_cpp2rust_optional_storage_std_unique_ptr_int__std_default_delete_int____false_  ;
        if (*this).has_value_ {
            <std_unique_ptr_int__std_default_delete_int__ as Destructible>::destroy(
                LvalueRef::bind(
                    &raw mut (*(&raw const (*this).anon_62.value_)
                        .cast_mut()
                        .cast::<std_unique_ptr_int__std_default_delete_int__>()),
                ),
            );
        }
        Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).anon_62));
    }
}
impl std_cpp2rust_optional_storage_std_vector_int__std_allocator_int____false_ {
    pub unsafe fn constructor_2_1(
        this: *mut Self,
        mut _a0: std_in_place_t,
        args: LvalueRef<CxxInitializerList<i32>>,
    ) {
        let args = args.as_ptr() as *mut CxxInitializerList<i32>;
        (&raw mut (*this).anon_65).write(unsafe { std::mem::zeroed() });
        Constructor::construct(
            (&raw const (*(&raw mut (*this).anon_65)).value_)
                .cast_mut()
                .cast::<CxxVector<i32>>(),
            ((&mut ((*args).clone())).bind_parameter_object(),),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).anon_65));
            }
        });
        (&raw mut (*this).has_value_).write(true);
    }
}
#[repr(C)]
#[derive(TypeTraits, CppRecord, Destructible)]
pub union anon_65 {
    pub none_: libc::c_char,
    pub value_: ::std::mem::ManuallyDrop<CxxVector<i32>>,
}
impl Default for anon_65 {
    fn default() -> Self {
        unsafe { std::mem::zeroed() }
    }
}
#[repr(C)]
#[derive(TypeTraits, CppRecord)]
pub struct std_cpp2rust_optional_storage_std_vector_int__std_allocator_int____false_ {
    pub anon_65: anon_65,
    pub has_value_: bool,
}
impl std_cpp2rust_optional_storage_std_vector_int__std_allocator_int____false_ {}
impl Destructible for std_cpp2rust_optional_storage_std_vector_int__std_allocator_int____false_ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = this.as_ptr()
            as *mut std_cpp2rust_optional_storage_std_vector_int__std_allocator_int____false_;
        if (*this).has_value_ {
            Destructible::destroy(ReferenceBinding::bind_lvalue(
                &raw mut (*(&raw const (*this).anon_65.value_)
                    .cast_mut()
                    .cast::<CxxVector<i32>>()),
            ));
        }
        Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).anon_65));
    }
}
impl std_optional_int_ {}
impl std_optional_long_ {}
impl std_optional_double_ {}
impl std_optional_std_optional_int__ {}
impl std_optional_std_basic_string_char__std_char_traits_char___std_allocator_char___ {}
impl std_optional_std_basic_string_char__std_char_traits_char___std_allocator_char___ {}
impl std_optional_std_basic_string_char__std_char_traits_char___std_allocator_char___ {}
impl std_optional_std_basic_string_char__std_char_traits_char___std_allocator_char___ {}
impl std_optional_std_basic_string_view_char__std_char_traits_char___ {}
impl std_optional_bool_ {}
impl std_optional_FromOptional_ {}
impl std_optional_Loud_ {}
impl std_optional_std_unique_ptr_int__std_default_delete_int___ {}
impl std_optional_std_vector_int__std_allocator_int___ {}
pub unsafe fn operator_eq_125(
    a: LvalueRef<Const<std_optional_Loud_>>,
    b: LvalueRef<Const<std_optional_Loud_>>,
) -> bool {
    let a = a.as_ptr() as *const std_optional_Loud_;
    let b = b.as_ptr() as *const std_optional_Loud_;
    return ((std_optional_Loud_::has_value(LvalueRef::bind(&raw const (*a))) as i32)
        == (std_optional_Loud_::has_value(LvalueRef::bind(&raw const (*b))) as i32))
        && ((!(std_optional_Loud_::has_value(LvalueRef::bind(&raw const (*a)))))
            || ({
                let __object = &raw const (*((std_optional_Loud_::operator_deref_24(
                    LvalueRef::bind(&raw const (*a)),
                ))
                .as_ptr() as *const Loud));
                let _arg0: *const Loud =
                    &(*((std_optional_Loud_::operator_deref_24(LvalueRef::bind(&raw const (*b))))
                        .as_ptr() as *const Loud));
                Loud::operator_eq(LvalueRef::bind(__object), LvalueRef::bind(_arg0))
            }));
}
pub unsafe fn operator_eq_0(
    a: LvalueRef<Const<std_optional_int_>>,
    b: LvalueRef<Const<std_optional_int_>>,
) -> bool {
    let a = a.as_ptr() as *const std_optional_int_;
    let b = b.as_ptr() as *const std_optional_int_;
    return ((std_optional_int_::has_value(LvalueRef::bind(&raw const (*a))) as i32)
        == (std_optional_int_::has_value(LvalueRef::bind(&raw const (*b))) as i32))
        && ((!(std_optional_int_::has_value(LvalueRef::bind(&raw const (*a)))))
            || ((*((std_optional_int_::operator_deref_24(LvalueRef::bind(&raw const (*a)))).as_ptr()
                as *const i32))
                == (*((std_optional_int_::operator_deref_24(LvalueRef::bind(&raw const (*b))))
                    .as_ptr() as *const i32))));
}
pub unsafe fn operator_eq_126(
    a: LvalueRef<Const<std_optional_int_>>,
    mut _a1: std_nullopt_t,
) -> bool {
    let a = a.as_ptr() as *const std_optional_int_;
    return !(std_optional_int_::has_value(LvalueRef::bind(&raw const (*a))));
}
pub unsafe fn operator_eq_127(
    a: LvalueRef<
        Const<std_optional_std_basic_string_char__std_char_traits_char___std_allocator_char___>,
    >,
    b: *const [libc::c_char; 6],
) -> bool {
    let a = a.as_ptr()
        as *const std_optional_std_basic_string_char__std_char_traits_char___std_allocator_char___;
    return ( std_optional_std_basic_string_char__std_char_traits_char___std_allocator_char___::has_value ( LvalueRef::bind(&raw const ( * a ) ) , ) ) && ( match ( ((std_optional_std_basic_string_char__std_char_traits_char___std_allocator_char___ :: operator_deref_24 ( LvalueRef::bind(&raw const ( * a ) ) , ) ).as_ptr() as *const Vec<libc::c_char> )  as *const Vec<libc::c_char>  , { ( * b ) .as_ptr()  },) { (__tmp_6, mut __tmp_7,) => { (  * __tmp_6   ) == { std::slice::from_raw_parts( __tmp_7  , (0..).take_while(|&i| *(__tmp_7 ).add(i) != 0).count() + 1).to_vec() } } } ) ;
}
pub unsafe fn operator_ne_128(
    a: LvalueRef<Const<i32>>,
    b: LvalueRef<Const<std_optional_int_>>,
) -> bool {
    let a = a.as_ptr() as *const i32;
    let b = b.as_ptr() as *const std_optional_int_;
    return (!(std_optional_int_::has_value(LvalueRef::bind(&raw const (*b)))))
        || ((*a)
            != (*((std_optional_int_::operator_deref_24(LvalueRef::bind(&raw const (*b)))).as_ptr()
                as *const i32)));
}
pub unsafe fn operator_lt_129(
    a: LvalueRef<Const<std_optional_int_>>,
    b: LvalueRef<Const<i32>>,
) -> bool {
    let a = a.as_ptr() as *const std_optional_int_;
    let b = b.as_ptr() as *const i32;
    return (!(std_optional_int_::has_value(LvalueRef::bind(&raw const (*a)))))
        || ((*((std_optional_int_::operator_deref_24(LvalueRef::bind(&raw const (*a)))).as_ptr()
            as *const i32))
            < (*b));
}
pub unsafe fn operator_lt_130(
    a: LvalueRef<Const<std_optional_Loud_>>,
    b: LvalueRef<Const<Loud>>,
) -> bool {
    let a = a.as_ptr() as *const std_optional_Loud_;
    let b = b.as_ptr() as *const Loud;
    return (!(std_optional_Loud_::has_value(LvalueRef::bind(&raw const (*a)))))
        || (libcc2rs::is_lt(Loud::operator_cmp(
            LvalueRef::bind(
                &raw const (*((std_optional_Loud_::operator_deref_24(LvalueRef::bind(
                    &raw const (*a),
                )))
                .as_ptr() as *const Loud)),
            ),
            LvalueRef::bind(b),
        )));
}
pub unsafe fn operator_lt_131(
    a: LvalueRef<Const<i32>>,
    b: LvalueRef<Const<std_optional_int_>>,
) -> bool {
    let a = a.as_ptr() as *const i32;
    let b = b.as_ptr() as *const std_optional_int_;
    return (std_optional_int_::has_value(LvalueRef::bind(&raw const (*b))))
        && ((*a)
            < (*((std_optional_int_::operator_deref_24(LvalueRef::bind(&raw const (*b)))).as_ptr()
                as *const i32)));
}
pub unsafe fn operator_gt_132(
    a: LvalueRef<Const<i32>>,
    b: LvalueRef<Const<std_optional_int_>>,
) -> bool {
    let a = a.as_ptr() as *const i32;
    let b = b.as_ptr() as *const std_optional_int_;
    return (!(std_optional_int_::has_value(LvalueRef::bind(&raw const (*b)))))
        || ((*a)
            > (*((std_optional_int_::operator_deref_24(LvalueRef::bind(&raw const (*b)))).as_ptr()
                as *const i32)));
}
pub unsafe fn operator_ge_133(
    a: LvalueRef<Const<std_optional_int_>>,
    b: LvalueRef<Const<i32>>,
) -> bool {
    let a = a.as_ptr() as *const std_optional_int_;
    let b = b.as_ptr() as *const i32;
    return (std_optional_int_::has_value(LvalueRef::bind(&raw const (*a))))
        && ((*((std_optional_int_::operator_deref_24(LvalueRef::bind(&raw const (*a)))).as_ptr()
            as *const i32))
            >= (*b));
}
pub unsafe fn operator_cmp_134(
    a: LvalueRef<Const<std_optional_int_>>,
    b: LvalueRef<Const<std_optional_int_>>,
) -> libcc2rs::StrongOrdering {
    let a = a.as_ptr() as *const std_optional_int_;
    let b = b.as_ptr() as *const std_optional_int_;
    if (std_optional_int_::has_value(LvalueRef::bind(&raw const (*a))))
        && (std_optional_int_::has_value(LvalueRef::bind(&raw const (*b))))
    {
        return libcc2rs::StrongOrdering::from(std::cmp::Ord::cmp(
            &(*((std_optional_int_::operator_deref_24(LvalueRef::bind(&raw const (*a)))).as_ptr()
                as *const i32)),
            &(*((std_optional_int_::operator_deref_24(LvalueRef::bind(&raw const (*b)))).as_ptr()
                as *const i32)),
        ));
    }
    return libcc2rs::StrongOrdering::from(std::cmp::Ord::cmp(
        &(std_optional_int_::has_value(LvalueRef::bind(&raw const (*a))) as i32),
        &(std_optional_int_::has_value(LvalueRef::bind(&raw const (*b))) as i32),
    ));
}
pub unsafe fn operator_cmp_135(
    a: LvalueRef<Const<std_optional_double_>>,
    b: LvalueRef<Const<std_optional_int_>>,
) -> libcc2rs::PartialOrdering {
    let a = a.as_ptr() as *const std_optional_double_;
    let b = b.as_ptr() as *const std_optional_int_;
    if (std_optional_double_::has_value(LvalueRef::bind(&raw const (*a))))
        && (std_optional_int_::has_value(LvalueRef::bind(&raw const (*b))))
    {
        return libcc2rs::PartialOrdering::from(std::cmp::PartialOrd::partial_cmp(
            &(*((std_optional_double_::operator_deref_24(LvalueRef::bind(&raw const (*a)))).as_ptr()
                as *const f64)),
            &((*((std_optional_int_::operator_deref_24(LvalueRef::bind(&raw const (*b)))).as_ptr()
                as *const i32)) as f64),
        ));
    }
    return libcc2rs::PartialOrdering::from(libcc2rs::StrongOrdering::from(std::cmp::Ord::cmp(
        &(std_optional_double_::has_value(LvalueRef::bind(&raw const (*a))) as i32),
        &(std_optional_int_::has_value(LvalueRef::bind(&raw const (*b))) as i32),
    )));
}
pub unsafe fn operator_cmp_136(
    a: LvalueRef<Const<std_optional_int_>>,
    mut _a1: std_nullopt_t,
) -> libcc2rs::StrongOrdering {
    let a = a.as_ptr() as *const std_optional_int_;
    return libcc2rs::StrongOrdering::from(std::cmp::Ord::cmp(
        &(std_optional_int_::has_value(LvalueRef::bind(&raw const (*a))) as i32),
        &(false as i32),
    ));
}
pub unsafe fn operator_cmp_137(
    a: LvalueRef<Const<std_optional_int_>>,
    b: LvalueRef<Const<i32>>,
) -> libcc2rs::StrongOrdering {
    let a = a.as_ptr() as *const std_optional_int_;
    let b = b.as_ptr() as *const i32;
    if std_optional_int_::has_value(LvalueRef::bind(&raw const (*a))) {
        return libcc2rs::StrongOrdering::from(std::cmp::Ord::cmp(
            &(*((std_optional_int_::operator_deref_24(LvalueRef::bind(&raw const (*a)))).as_ptr()
                as *const i32)),
            &(*b),
        ));
    }
    return libcc2rs::STRONG_ORDERING_LESS;
}
pub unsafe fn swap_138(a: LvalueRef<std_optional_Loud_>, b: LvalueRef<std_optional_Loud_>) {
    let a = a.as_ptr() as *mut std_optional_Loud_;
    let b = b.as_ptr() as *mut std_optional_Loud_;
    std_optional_Loud_::swap(LvalueRef::bind(&raw mut (*a)), LvalueRef::bind(b));
}
pub unsafe fn make_optional_139(value: RvalueRef<i32>) -> std_optional_int_ {
    let value = value.as_ptr() as *mut i32;
    return {
        let mut __v: std_optional_int_ = ZeroInitialization::zero_init();
        std_optional_int_::constructor_6_1(&raw mut __v, RvalueRef::bind(value));
        __v
    };
}
pub unsafe fn make_optional_140(
    __return: *mut std_optional_std_basic_string_char__std_char_traits_char___std_allocator_char___,
    args_0: RvalueRef<i32>,
    args_1: RvalueRef<libc::c_char>,
) {
    let args_0 = args_0.as_ptr() as *mut i32;
    let args_1 = args_1.as_ptr() as *mut libc::c_char;
    std_optional_std_basic_string_char__std_char_traits_char___std_allocator_char___::constructor_9_3(__return,  *std::cell::LazyCell::force_mut(&mut *&raw mut in_place_1)  , RvalueRef::bind(args_0 ), RvalueRef::bind(args_1 )) ;
    return;
}
pub unsafe fn make_optional_141(
    __return: *mut std_optional_std_vector_int__std_allocator_int___,
    list: ParameterObject<CxxInitializerList<i32>>,
) {
    let list = list.as_ptr() as *mut CxxInitializerList<i32>;
    {
        temporary!(__tmp_8: CxxInitializerList<i32> = ZeroInitialization::zero_init());
        std_optional_std_vector_int__std_allocator_int___::constructor_10_1(
            __return,
            *std::cell::LazyCell::force_mut(&mut *&raw mut in_place_1),
            ParameterObject::bind(temporary!(__tmp_8 = (*list).clone())),
        )
    };
    return;
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_cpp2rust_optional_hash_int__void_ {
    __empty: EmptyObject,
}
impl std_cpp2rust_optional_hash_int__void_ {
    pub unsafe fn operator_call(
        this: LvalueRef<Const<Self>>,
        value: LvalueRef<Const<std_optional_int_>>,
    ) -> usize {
        let this = this.as_ptr() as *const std_cpp2rust_optional_hash_int__void_;
        let value = value.as_ptr() as *const std_optional_int_;
        return {
            temporary!(__tmp_9: std_hash_int_ = ZeroInitialization::zero_init());
            if std_optional_int_::has_value(LvalueRef::bind(&raw const (*value))) {
                std_hash_int_::operator_call(
                    LvalueRef::bind(&(*(temporary!(__tmp_9 = <std_hash_int_>::default())))),
                    *((std_optional_int_::operator_deref_24(LvalueRef::bind(&raw const (*value))))
                        .as_ptr() as *const i32),
                )
            } else {
                -3333_i32 as usize
            }
        };
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___cpp2rust_key_of_set_std_optional_int__ {
    __empty: EmptyObject,
}
impl std___cpp2rust_key_of_set_std_optional_int__ {
    pub unsafe fn key(
        value: LvalueRef<Const<std_optional_int_>>,
    ) -> LvalueRef<Const<std_optional_int_>> {
        let value = value.as_ptr() as *const std_optional_int_;
        return LvalueRef::bind(value);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
pub struct std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_optional_int____std_optional_int___std_allocator_std_optional_int___
{
    pub __node_: *mut std___cpp2rust_hash_node_std_optional_int__,
    pub __allocator_: *mut CxxAllocator<std_optional_int_>,
}
impl std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_optional_int____std_optional_int___std_allocator_std_optional_int___ { pub unsafe fn constructor_1(this: *mut Self, ) { this.write(<Self as Default>::default()); } pub unsafe fn constructor_3(this: *mut Self, other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_optional_int____std_optional_int___std_allocator_std_optional_int___ >, ) { let other =  other.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_optional_int____std_optional_int___std_allocator_std_optional_int___  ; (&raw mut (*this).__node_).write(( * other ) . __node_ ); (&raw mut (*this).__allocator_).write(( * other ) . __allocator_ ); ( * other ) . __node_ = std::ptr::null_mut() ;
( * other ) . __allocator_ = std::ptr::null_mut() ;
} pub unsafe fn swap ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_optional_int____std_optional_int___std_allocator_std_optional_int___ >, ) { let this =  this.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_optional_int____std_optional_int___std_allocator_std_optional_int___  ; let other =  other.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_optional_int____std_optional_int___std_allocator_std_optional_int___  ; let mut node : *mut std___cpp2rust_hash_node_std_optional_int__ = ( * this ) . __node_ ;
;
;
( * this ) . __node_ = ( * other ) . __node_ ;
( * other ) . __node_ = node ;
let mut allocator : *mut CxxAllocator<std_optional_int_> = ( * this ) . __allocator_ ;
;
;
( * this ) . __allocator_ = ( * other ) . __allocator_ ;
( * other ) . __allocator_ = allocator ;
} }
impl MoveAssignable for std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_optional_int____std_optional_int___std_allocator_std_optional_int___ { unsafe fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_optional_int____std_optional_int___std_allocator_std_optional_int___ >, ) -> LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_optional_int____std_optional_int___std_allocator_std_optional_int___ > { let this =  this.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_optional_int____std_optional_int___std_allocator_std_optional_int___  ; let other =  other.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_optional_int____std_optional_int___std_allocator_std_optional_int___  ; object!(taken, std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_optional_int____std_optional_int___std_allocator_std_optional_int___::constructor_3(RvalueRef::bind(other ))); ;
;
if   ( this ) != (   other   )   { std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_optional_int____std_optional_int___std_allocator_std_optional_int___::swap ( LvalueRef::bind(this ) , LvalueRef ::bind ( & mut taken ) , ) ;
} return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
impl Destructible for std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_optional_int____std_optional_int___std_allocator_std_optional_int___ { unsafe fn destroy ( this: LvalueRef<Self> , ) { let _noexcept = ::libcc2rs::NoExcept::new(); let this =  this.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_optional_int____std_optional_int___std_allocator_std_optional_int___  ; if ! ( ( ( * this ) . __node_ ).is_null() ) {   { let _allocator: *const CxxAllocator<std_optional_int_>  = & ( * ( * this ) . __allocator_ ) ; let _object: *mut std___cpp2rust_hash_node_std_optional_int__  = ( * this ) . __node_ ; __cpp2rust_delete_5 ( LvalueRef ::bind ( _allocator ) , _object , ) }   ;
} { let __p = ( * this ) . __allocator_ ;
if !__p.is_null() { Destructible::destroy(ReferenceBinding::bind_lvalue(__p)) ;
::std::mem::drop(Box::from_raw(__p)) } } ;
} }
impl Default for std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_optional_int____std_optional_int___std_allocator_std_optional_int___ { fn default() -> Self { unsafe { std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_optional_int____std_optional_int___std_allocator_std_optional_int___ { __node_ : std::ptr::null_mut() , __allocator_ : std::ptr::null_mut() , } } } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(move_assign)]
pub struct std___cpp2rust_insert_return_std___cpp2rust_hash_iterator_std_optional_int___true___std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_optional_int____std_optional_int___std_allocator_std_optional_int____ { pub position : std___cpp2rust_hash_iterator_std_optional_int___true_ , pub inserted : bool , pub node : std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_optional_int____std_optional_int___std_allocator_std_optional_int___ , }
impl std___cpp2rust_insert_return_std___cpp2rust_hash_iterator_std_optional_int___true___std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_optional_int____std_optional_int___std_allocator_std_optional_int____ { pub unsafe fn constructor_3(this: *mut Self, _a0: RvalueRef<std___cpp2rust_insert_return_std___cpp2rust_hash_iterator_std_optional_int___true___std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_optional_int____std_optional_int___std_allocator_std_optional_int____ >, ) { let _a0 =  _a0.as_ptr() as *mut std___cpp2rust_insert_return_std___cpp2rust_hash_iterator_std_optional_int___true___std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_optional_int____std_optional_int___std_allocator_std_optional_int____  ; (&raw mut (*this).position).write(( * _a0 ) . position ); (&raw mut (*this).inserted).write(( * _a0 ) . inserted ); std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_optional_int____std_optional_int___std_allocator_std_optional_int___::constructor_3(&raw mut (*this).node, RvalueRef::bind(& mut ( * _a0 ) . node )) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).node));
 } }); } pub unsafe fn constructor_1(this: *mut Self, ) { this.write(<Self as Default>::default()); } }
impl Default for std___cpp2rust_insert_return_std___cpp2rust_hash_iterator_std_optional_int___true___std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_optional_int____std_optional_int___std_allocator_std_optional_int____ { fn default() -> Self { unsafe { std___cpp2rust_insert_return_std___cpp2rust_hash_iterator_std_optional_int___true___std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_optional_int____std_optional_int___std_allocator_std_optional_int____ { position : <std___cpp2rust_hash_iterator_std_optional_int___true_ >::default() , inserted : false , node : <std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_optional_int____std_optional_int___std_allocator_std_optional_int___ >::default() , } } } }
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
impl std___cpp2rust_hash_node_std_optional_int__ {
    pub unsafe fn constructor_1_1(this: *mut Self, args: LvalueRef<Const<std_optional_int_>>) {
        let args = args.as_ptr() as *const std_optional_int_;
        (&raw mut (*this).__base).write(<std___cpp2rust_hash_link>::default());
        (&raw mut (*this).code).write(0_usize);
        (&raw mut (*this).value).write(*args);
    }
}
impl std___cpp2rust_hash_node_std_optional_int__ {
    pub unsafe fn constructor_1_2(this: *mut Self, args: LvalueRef<std_optional_int_>) {
        let args = args.as_ptr() as *mut std_optional_int_;
        (&raw mut (*this).__base).write(<std___cpp2rust_hash_link>::default());
        (&raw mut (*this).code).write(0_usize);
        (&raw mut (*this).value).write(*args);
    }
}
impl std___cpp2rust_hash_node_std_optional_int__ {
    pub unsafe fn constructor_1_3(this: *mut Self, args: RvalueRef<std_optional_int_>) {
        let args = args.as_ptr() as *mut std_optional_int_;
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
pub struct std___cpp2rust_hash_node_std_optional_int__ {
    pub __base: std___cpp2rust_hash_link,
    pub code: usize,
    pub value: std_optional_int_,
}
pub unsafe fn __cpp2rust_next_bucket_count_142(mut n: usize) -> usize {
    if (n) < (14_usize) {
        return (*std::cell::LazyCell::force_mut(&mut *&raw mut small_143))[n] as usize;
    }
    let mut count: usize = (::std::mem::size_of::<[u32; 239]>() as usize)
        .wrapping_div(::std::mem::size_of::<u32>() as usize);
    let mut first: usize = 0_usize;
    'loop_: while (count) > (0_usize) {
        let mut half: usize = (count).wrapping_div(2_usize);
        if ((*std::cell::LazyCell::force_mut(&mut *&raw mut primes_144))[(first).wrapping_add(half)]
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
        (*std::cell::LazyCell::force_mut(&mut *&raw mut primes_144))[first] as usize
    } else {
        (n) | (1_usize)
    };
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_hash_iterator_std_optional_int___true_ {
    pub __link_: *mut std___cpp2rust_hash_link,
}
impl std___cpp2rust_hash_iterator_std_optional_int___true_ {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn constructor_2(this: *mut Self, mut link: *mut std___cpp2rust_hash_link) {
        (&raw mut (*this).__link_).write(link);
    }
    pub unsafe fn operator_deref(
        this: LvalueRef<Const<Self>>,
    ) -> LvalueRef<Const<std_optional_int_>> {
        let this = this.as_ptr() as *const std___cpp2rust_hash_iterator_std_optional_int___true_;
        return LvalueRef::bind(
            &(*(derived_ptr!(
                (*this).__link_,
                std___cpp2rust_hash_node_std_optional_int__,
                __base
            ) as *mut std___cpp2rust_hash_node_std_optional_int__))
                .value,
        );
    }
    pub unsafe fn operator_inc_6(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std___cpp2rust_hash_iterator_std_optional_int___true_> {
        let this = this.as_ptr() as *mut std___cpp2rust_hash_iterator_std_optional_int___true_;
        (*this).__link_ = (*(*this).__link_).next;
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn operator_post_inc_7(
        this: LvalueRef<Self>,
        mut _a0: i32,
    ) -> std___cpp2rust_hash_iterator_std_optional_int___true_ {
        let this = this.as_ptr() as *mut std___cpp2rust_hash_iterator_std_optional_int___true_;
        let mut old: std___cpp2rust_hash_iterator_std_optional_int___true_ = *this;
        (*this).__link_ = (*(*this).__link_).next;
        return old;
    }
}
impl IteratorTraits for std___cpp2rust_hash_iterator_std_optional_int___true_ {
    type DifferenceType = isize;
    type ValueType = std_optional_int_;
    type Pointer = *const std_optional_int_;
    type Reference = LvalueRef<Const<std_optional_int_>>;
    type IteratorCategory = ForwardIteratorTag;
}
impl Default for std___cpp2rust_hash_iterator_std_optional_int___true_ {
    fn default() -> Self {
        unsafe {
            std___cpp2rust_hash_iterator_std_optional_int___true_ {
                __link_: std::ptr::null_mut(),
            }
        }
    }
}
pub unsafe fn operator_eq_145(
    a: LvalueRef<Const<std___cpp2rust_hash_iterator_std_optional_int___true_>>,
    b: LvalueRef<Const<std___cpp2rust_hash_iterator_std_optional_int___true_>>,
) -> bool {
    let a = a.as_ptr() as *const std___cpp2rust_hash_iterator_std_optional_int___true_;
    let b = b.as_ptr() as *const std___cpp2rust_hash_iterator_std_optional_int___true_;
    return ((*a).__link_) == ((*b).__link_);
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_hash_local_iterator_std_optional_int___true_ {
    pub __base: std___cpp2rust_hash_iterator_std_optional_int___true_,
    pub __bucket_: usize,
    pub __bucket_count_: usize,
}
impl std___cpp2rust_hash_local_iterator_std_optional_int___true_ {}
impl IteratorTraits for std___cpp2rust_hash_local_iterator_std_optional_int___true_ {
    type DifferenceType = isize;
    type ValueType = std_optional_int_;
    type Pointer = *const std_optional_int_;
    type Reference = LvalueRef<Const<std_optional_int_>>;
    type IteratorCategory = ForwardIteratorTag;
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord)]
pub struct std___cpp2rust_hash_table_std_optional_int___std_optional_int___std___cpp2rust_key_of_set_std_optional_int____std_hash_std_optional_int____std_equal_to_std_optional_int____std_allocator_std_optional_int____true_
{
    head_: *mut std___cpp2rust_hash_link,
    buckets_: *mut *mut std___cpp2rust_hash_link,
    bucket_count_: usize,
    size_: usize,
    max_load_factor_: f32,
    next_resize_: usize,
    hash_: std_hash_std_optional_int__,
    equal_: std_equal_to_std_optional_int__,
    allocator_: CxxAllocator<std_optional_int_>,
}
impl std___cpp2rust_hash_table_std_optional_int___std_optional_int___std___cpp2rust_key_of_set_std_optional_int____std_hash_std_optional_int____std_equal_to_std_optional_int____std_allocator_std_optional_int____true_ { pub unsafe fn constructor_9(this: *mut Self, values: ParameterObject<CxxInitializerList<std_optional_int_> >, mut buckets: usize , hash: LvalueRef<Const<std_hash_std_optional_int__ >>, equal: LvalueRef<Const<std_equal_to_std_optional_int__ >>, allocator: LvalueRef<Const<CxxAllocator<std_optional_int_> >>, ) { let values =  values.as_ptr() as *mut CxxInitializerList<std_optional_int_>  ; let hash =  hash.as_ptr() as *const std_hash_std_optional_int__  ; let equal =  equal.as_ptr() as *const std_equal_to_std_optional_int__  ; let allocator =  allocator.as_ptr() as *const CxxAllocator<std_optional_int_>  ; (&raw mut (*this).head_).write( Box::leak(Box::<std___cpp2rust_hash_link >::new(<std___cpp2rust_hash_link >::default() )) as *mut std___cpp2rust_hash_link   ); (&raw mut (*this).buckets_).write(std::ptr::null_mut() ); (&raw mut (*this).bucket_count_).write(0_usize ); (&raw mut (*this).size_).write(0_usize ); (&raw mut (*this).max_load_factor_).write(1_f32 ); (&raw mut (*this).next_resize_).write(0_usize ); (&raw mut (*this).hash_).write(  * hash   ); (&raw mut (*this).equal_).write(  * equal   ); (&raw mut (*this).allocator_).write(Default::default() ); let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).allocator_));
 } }); std___cpp2rust_hash_table_std_optional_int___std_optional_int___std___cpp2rust_key_of_set_std_optional_int____std_hash_std_optional_int____std_equal_to_std_optional_int____std_allocator_std_optional_int____true_::__reset ( LvalueRef::bind(this ) , 1_usize , ) ;
  { let _first: *const std_optional_int_  = (  * values   ).begin() ; let _last: *const std_optional_int_  = (  * values   ).end() ; std___cpp2rust_hash_table_std_optional_int___std_optional_int___std___cpp2rust_key_of_set_std_optional_int____std_hash_std_optional_int____std_equal_to_std_optional_int____std_allocator_std_optional_int____true_::__insert_all_86_const_class_std_optional_int__ptr ( LvalueRef::bind(this ) , _first , _last , buckets , ) }   ;
} pub unsafe fn constructor_13(this: *mut Self, other: LvalueRef<Const<std___cpp2rust_hash_table_std_optional_int___std_optional_int___std___cpp2rust_key_of_set_std_optional_int____std_hash_std_optional_int____std_equal_to_std_optional_int____std_allocator_std_optional_int____true_ >>, ) { let other =  other.as_ptr() as *const std___cpp2rust_hash_table_std_optional_int___std_optional_int___std___cpp2rust_key_of_set_std_optional_int____std_hash_std_optional_int____std_equal_to_std_optional_int____std_allocator_std_optional_int____true_  ; (&raw mut (*this).head_).write( Box::leak(Box::<std___cpp2rust_hash_link >::new(<std___cpp2rust_hash_link >::default() )) as *mut std___cpp2rust_hash_link   ); (&raw mut (*this).buckets_).write(std::ptr::null_mut() ); (&raw mut (*this).bucket_count_).write(0_usize ); (&raw mut (*this).size_).write(0_usize ); (&raw mut (*this).max_load_factor_).write(1_f32 ); (&raw mut (*this).next_resize_).write(0_usize ); (&raw mut (*this).hash_).write(( * other ) . hash_ ); (&raw mut (*this).equal_).write(( * other ) . equal_ ); __cpp2rust_copied_6 ( &raw mut (*this).allocator_ , LvalueRef ::bind ( & ( * other ) . allocator_ ) , ) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).allocator_));
 } }); std___cpp2rust_hash_table_std_optional_int___std_optional_int___std___cpp2rust_key_of_set_std_optional_int____std_hash_std_optional_int____std_equal_to_std_optional_int____std_allocator_std_optional_int____true_::__copy_from ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
} pub unsafe fn constructor_15(this: *mut Self, other: RvalueRef<std___cpp2rust_hash_table_std_optional_int___std_optional_int___std___cpp2rust_key_of_set_std_optional_int____std_hash_std_optional_int____std_equal_to_std_optional_int____std_allocator_std_optional_int____true_ >, ) { let other =  other.as_ptr() as *mut std___cpp2rust_hash_table_std_optional_int___std_optional_int___std___cpp2rust_key_of_set_std_optional_int____std_hash_std_optional_int____std_equal_to_std_optional_int____std_allocator_std_optional_int____true_  ; (&raw mut (*this).head_).write(( * other ) . head_ ); (&raw mut (*this).buckets_).write(( * other ) . buckets_ ); (&raw mut (*this).bucket_count_).write(( * other ) . bucket_count_ ); (&raw mut (*this).size_).write(( * other ) . size_ ); (&raw mut (*this).max_load_factor_).write(( * other ) . max_load_factor_ ); (&raw mut (*this).next_resize_).write(( * other ) . next_resize_ ); (&raw mut (*this).hash_).write(( * other ) . hash_ ); (&raw mut (*this).equal_).write(( * other ) . equal_ ); (&raw mut (*this).allocator_).write(Default::default() ); let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).allocator_));
 } }); ( * other ) . head_ =  Box::leak(Box::<std___cpp2rust_hash_link >::new(<std___cpp2rust_hash_link >::default() )) as *mut std___cpp2rust_hash_link   ;
( * other ) . buckets_ = std::ptr::null_mut() ;
( * other ) . size_ = 0_usize ;
( * other ) . next_resize_ = 0_usize ;
std___cpp2rust_hash_table_std_optional_int___std_optional_int___std___cpp2rust_key_of_set_std_optional_int____std_hash_std_optional_int____std_equal_to_std_optional_int____std_allocator_std_optional_int____true_::__reset ( LvalueRef::bind(&raw mut ( * other ) ) , 1_usize , ) ;
} pub unsafe fn begin_21 ( this: LvalueRef<Self> , ) -> std___cpp2rust_hash_iterator_std_optional_int___true_ { let this =  this.as_ptr() as *mut std___cpp2rust_hash_table_std_optional_int___std_optional_int___std___cpp2rust_key_of_set_std_optional_int____std_hash_std_optional_int____std_equal_to_std_optional_int____std_allocator_std_optional_int____true_  ; return { let mut __v: std___cpp2rust_hash_iterator_std_optional_int___true_  = ZeroInitialization::zero_init(); std___cpp2rust_hash_iterator_std_optional_int___true_::constructor_2(&raw mut __v, ( * ( * this ) . head_ ) . next ) ;
__v } ;
} pub unsafe fn end_24 ( this: LvalueRef<Self> , ) -> std___cpp2rust_hash_iterator_std_optional_int___true_ { let this =  this.as_ptr() as *mut std___cpp2rust_hash_table_std_optional_int___std_optional_int___std___cpp2rust_key_of_set_std_optional_int____std_hash_std_optional_int____std_equal_to_std_optional_int____std_allocator_std_optional_int____true_  ; return { let mut __v: std___cpp2rust_hash_iterator_std_optional_int___true_  = ZeroInitialization::zero_init(); std___cpp2rust_hash_iterator_std_optional_int___true_::constructor_2(&raw mut __v, std::ptr::null_mut() ) ;
__v } ;
} pub unsafe fn size ( this: LvalueRef<Const<Self>> , ) -> usize { let this =  this.as_ptr() as *const std___cpp2rust_hash_table_std_optional_int___std_optional_int___std___cpp2rust_key_of_set_std_optional_int____std_hash_std_optional_int____std_equal_to_std_optional_int____std_allocator_std_optional_int____true_  ; return ( * this ) . size_ ;
} pub unsafe fn clear ( this: LvalueRef<Self> , ) { let _noexcept = ::libcc2rs::NoExcept::new(); let this =  this.as_ptr() as *mut std___cpp2rust_hash_table_std_optional_int___std_optional_int___std___cpp2rust_key_of_set_std_optional_int____std_hash_std_optional_int____std_equal_to_std_optional_int____std_allocator_std_optional_int____true_  ; std___cpp2rust_hash_table_std_optional_int___std_optional_int___std___cpp2rust_key_of_set_std_optional_int____std_hash_std_optional_int____std_equal_to_std_optional_int____std_allocator_std_optional_int____true_::__destroy ( LvalueRef::bind(this ) , ) ;
  { let _count: usize  = ( * this ) . bucket_count_ ; std___cpp2rust_hash_table_std_optional_int___std_optional_int___std___cpp2rust_key_of_set_std_optional_int____std_hash_std_optional_int____std_equal_to_std_optional_int____std_allocator_std_optional_int____true_::__reset ( LvalueRef::bind(this ) , _count , ) }   ;
} pub unsafe fn insert_41 ( this: LvalueRef<Self> , __return: *mut (std___cpp2rust_hash_iterator_std_optional_int___true_, bool) , value: LvalueRef<Const<std_optional_int_ >>, ) { let this =  this.as_ptr() as *mut std___cpp2rust_hash_table_std_optional_int___std_optional_int___std___cpp2rust_key_of_set_std_optional_int____std_hash_std_optional_int____std_equal_to_std_optional_int____std_allocator_std_optional_int____true_  ; let value =  value.as_ptr() as *const std_optional_int_  ; { let mut code : usize = std_cpp2rust_optional_hash_int__void_ :: operator_call ( LvalueRef::bind(&raw const (*(&raw const ( * this ) . hash_ . __base ).cast_mut().cast::<std_cpp2rust_optional_hash_int__void_ >()) ) , LvalueRef ::bind (  (std___cpp2rust_key_of_set_std_optional_int__::key ( LvalueRef ::bind ( value ) , ) ).as_ptr() as *const std_optional_int_   ) , ) ;
;
;
{ let mut node : *mut std___cpp2rust_hash_node_std_optional_int__ = std___cpp2rust_hash_table_std_optional_int___std_optional_int___std___cpp2rust_key_of_set_std_optional_int____std_hash_std_optional_int____std_equal_to_std_optional_int____std_allocator_std_optional_int____true_::__find_97_class_std_optional_int_ ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind (  (std___cpp2rust_key_of_set_std_optional_int__::key ( LvalueRef ::bind ( value ) , ) ).as_ptr() as *const std_optional_int_   ) , code , ) ;
;
;
if ! ( node ).is_null() { __return .write ( ( { let mut __v: std___cpp2rust_hash_iterator_std_optional_int___true_  = ZeroInitialization::zero_init(); std___cpp2rust_hash_iterator_std_optional_int___true_::constructor_2(&raw mut __v,  base_ptr!(node , __base) as *mut std___cpp2rust_hash_link   ) ;
__v }  ,  false  ) ) ;
return ;
;
} } __return .write ( (   { let __object = this ; let _node: *mut std___cpp2rust_hash_node_std_optional_int__  = std___cpp2rust_hash_table_std_optional_int___std_optional_int___std___cpp2rust_key_of_set_std_optional_int____std_hash_std_optional_int____std_equal_to_std_optional_int____std_allocator_std_optional_int____true_::__new_83_const_class_std_optional_int__ref ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind ( value ) , ) ; std___cpp2rust_hash_table_std_optional_int___std_optional_int___std___cpp2rust_key_of_set_std_optional_int____std_hash_std_optional_int____std_equal_to_std_optional_int____std_allocator_std_optional_int____true_::__attach ( LvalueRef::bind(__object) , _node , code , std::ptr::null_mut() , ) }    ,  true  ) ) ;
return ;
;
} panic!("ub: non-void function does not return a value") } pub unsafe fn count ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<std_optional_int_ >>, ) -> usize { let this =  this.as_ptr() as *const std___cpp2rust_hash_table_std_optional_int___std_optional_int___std___cpp2rust_key_of_set_std_optional_int____std_hash_std_optional_int____std_equal_to_std_optional_int____std_allocator_std_optional_int____true_  ; let key =  key.as_ptr() as *const std_optional_int_  ; return std___cpp2rust_hash_table_std_optional_int___std_optional_int___std___cpp2rust_key_of_set_std_optional_int____std_hash_std_optional_int____std_equal_to_std_optional_int____std_allocator_std_optional_int____true_::__count_96_class_std_optional_int_ ( LvalueRef::bind(this ) , LvalueRef ::bind ( key ) , ) ;
} unsafe fn __delete ( this: LvalueRef<Const<Self>> , mut node : *mut std___cpp2rust_hash_node_std_optional_int__ , ) { let this =  this.as_ptr() as *const std___cpp2rust_hash_table_std_optional_int___std_optional_int___std___cpp2rust_key_of_set_std_optional_int____std_hash_std_optional_int____std_equal_to_std_optional_int____std_allocator_std_optional_int____true_  ; __cpp2rust_delete_5 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , node , ) ;
} unsafe fn __swap ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_hash_table_std_optional_int___std_optional_int___std___cpp2rust_key_of_set_std_optional_int____std_hash_std_optional_int____std_equal_to_std_optional_int____std_allocator_std_optional_int____true_ >, ) { let this =  this.as_ptr() as *mut std___cpp2rust_hash_table_std_optional_int___std_optional_int___std___cpp2rust_key_of_set_std_optional_int____std_hash_std_optional_int____std_equal_to_std_optional_int____std_allocator_std_optional_int____true_  ; let other =  other.as_ptr() as *mut std___cpp2rust_hash_table_std_optional_int___std_optional_int___std___cpp2rust_key_of_set_std_optional_int____std_hash_std_optional_int____std_equal_to_std_optional_int____std_allocator_std_optional_int____true_  ; swap((& mut ( * this ) . head_ ).bind_lvalue(), (& mut ( * other ) . head_ ).bind_lvalue()) ;
swap((& mut ( * this ) . buckets_ ).bind_lvalue(), (& mut ( * other ) . buckets_ ).bind_lvalue()) ;
swap(((& mut ( * this ) . bucket_count_  as *mut usize).cast::<u64>()).bind_lvalue(), ((& mut ( * other ) . bucket_count_  as *mut usize).cast::<u64>()).bind_lvalue()) ;
swap(((& mut ( * this ) . size_  as *mut usize).cast::<u64>()).bind_lvalue(), ((& mut ( * other ) . size_  as *mut usize).cast::<u64>()).bind_lvalue()) ;
swap((& mut ( * this ) . max_load_factor_ ).bind_lvalue(), (& mut ( * other ) . max_load_factor_ ).bind_lvalue()) ;
swap(((& mut ( * this ) . next_resize_  as *mut usize).cast::<u64>()).bind_lvalue(), ((& mut ( * other ) . next_resize_  as *mut usize).cast::<u64>()).bind_lvalue()) ;
swap((& mut ( * this ) . hash_ ).bind_lvalue(), (& mut ( * other ) . hash_ ).bind_lvalue()) ;
swap((& mut ( * this ) . equal_ ).bind_lvalue(), (& mut ( * other ) . equal_ ).bind_lvalue()) ;
} unsafe fn __take ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_hash_table_std_optional_int___std_optional_int___std___cpp2rust_key_of_set_std_optional_int____std_hash_std_optional_int____std_equal_to_std_optional_int____std_allocator_std_optional_int____true_ >, ) { let this =  this.as_ptr() as *mut std___cpp2rust_hash_table_std_optional_int___std_optional_int___std___cpp2rust_key_of_set_std_optional_int____std_hash_std_optional_int____std_equal_to_std_optional_int____std_allocator_std_optional_int____true_  ; let other =  other.as_ptr() as *mut std___cpp2rust_hash_table_std_optional_int___std_optional_int___std___cpp2rust_key_of_set_std_optional_int____std_hash_std_optional_int____std_equal_to_std_optional_int____std_allocator_std_optional_int____true_  ; if   { let _a: *const CxxAllocator<std_optional_int_>  = & ( * this ) . allocator_ ; let _b: *const CxxAllocator<std_optional_int_>  = & ( * other ) . allocator_ ; __cpp2rust_same_allocator_7 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( _b ) , ) }   { std___cpp2rust_hash_table_std_optional_int___std_optional_int___std___cpp2rust_key_of_set_std_optional_int____std_hash_std_optional_int____std_equal_to_std_optional_int____std_allocator_std_optional_int____true_::__swap ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
} else { { let mut position : std___cpp2rust_hash_iterator_std_optional_int___true_ = std___cpp2rust_hash_table_std_optional_int___std_optional_int___std___cpp2rust_key_of_set_std_optional_int____std_hash_std_optional_int____std_equal_to_std_optional_int____std_allocator_std_optional_int____true_::begin_21 ( LvalueRef::bind(&raw mut ( * other ) ) , ) ;
;
;
'loop_: while { temporary!(__tmp_10: std___cpp2rust_hash_iterator_std_optional_int___true_ = ZeroInitialization::zero_init());! (   { let _a: *const std___cpp2rust_hash_iterator_std_optional_int___true_  = & position ; temporary!(__tmp_10 = std___cpp2rust_hash_table_std_optional_int___std_optional_int___std___cpp2rust_key_of_set_std_optional_int____std_hash_std_optional_int____std_equal_to_std_optional_int____std_allocator_std_optional_int____true_::end_24 ( LvalueRef::bind(&raw mut ( * other ) ) , ) ); operator_eq_145 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( & mut __tmp_10 ) , ) }   ) } { 'for_body: { { let mut __v: (std___cpp2rust_hash_iterator_std_optional_int___true_, bool)  = ZeroInitialization::zero_init();   { let __object = this ; let _node: *mut std___cpp2rust_hash_node_std_optional_int__  = std___cpp2rust_hash_table_std_optional_int___std_optional_int___std___cpp2rust_key_of_set_std_optional_int____std_hash_std_optional_int____std_equal_to_std_optional_int____std_allocator_std_optional_int____true_::__new_83_class_std_optional_int_ ( LvalueRef::bind(( this ) .cast_const() ) , RvalueRef ::bind ( & mut ( * (&raw const ( * ((std___cpp2rust_hash_iterator_std_optional_int___true_ :: operator_deref ( LvalueRef::bind(&raw const position ) , ) ).as_ptr() as *const std_optional_int_ ) )  as *mut std_optional_int_) ) ) , ) ; std___cpp2rust_hash_table_std_optional_int___std_optional_int___std___cpp2rust_key_of_set_std_optional_int____std_hash_std_optional_int____std_equal_to_std_optional_int____std_allocator_std_optional_int____true_::__insert_node ( LvalueRef::bind(__object) , &raw mut __v , _node , ) }   ;
} ;
} std___cpp2rust_hash_iterator_std_optional_int___true_ :: operator_inc_6 ( LvalueRef::bind(&raw mut position ) , ) ;
} } std___cpp2rust_hash_table_std_optional_int___std_optional_int___std___cpp2rust_key_of_set_std_optional_int____std_hash_std_optional_int____std_equal_to_std_optional_int____std_allocator_std_optional_int____true_::clear ( LvalueRef::bind(&raw mut ( * other ) ) , ) ;
} } unsafe fn __key ( mut link : *const std___cpp2rust_hash_link , ) -> LvalueRef<Const<std_optional_int_ >> { return LvalueRef ::bind (  (std___cpp2rust_key_of_set_std_optional_int__::key ( LvalueRef ::bind ( & ( * (derived_ptr!(link , std___cpp2rust_hash_node_std_optional_int__, __base) as *const std___cpp2rust_hash_node_std_optional_int__ ) ) . value ) , ) ).as_ptr() as *const std_optional_int_   ) ;
} unsafe fn __bucket ( this: LvalueRef<Const<Self>> , mut link : *const std___cpp2rust_hash_link , ) -> usize { let this =  this.as_ptr() as *const std___cpp2rust_hash_table_std_optional_int___std_optional_int___std___cpp2rust_key_of_set_std_optional_int____std_hash_std_optional_int____std_equal_to_std_optional_int____std_allocator_std_optional_int____true_  ; return ( ( * (derived_ptr!(link , std___cpp2rust_hash_node_std_optional_int__, __base) as *const std___cpp2rust_hash_node_std_optional_int__ ) ) . code ) . wrapping_rem ( ( * this ) . bucket_count_ ) ;
} unsafe fn __next_bucket_count ( this: LvalueRef<Self> , mut n : usize , ) -> usize { let this =  this.as_ptr() as *mut std___cpp2rust_hash_table_std_optional_int___std_optional_int___std___cpp2rust_key_of_set_std_optional_int____std_hash_std_optional_int____std_equal_to_std_optional_int____std_allocator_std_optional_int____true_  ; let mut count : usize = __cpp2rust_next_bucket_count_142 ( n , ) ;
;
;
if   ( n ) != ( 0_usize )   { ( * this ) . next_resize_ =   (   (   count as f64   ) * (   ( * this ) . max_load_factor_ as f64   )   ) as usize   ;
} return count ;
} unsafe fn __grow ( this: LvalueRef<Self> , mut n : usize , ) { let this =  this.as_ptr() as *mut std___cpp2rust_hash_table_std_optional_int___std_optional_int___std___cpp2rust_key_of_set_std_optional_int____std_hash_std_optional_int____std_equal_to_std_optional_int____std_allocator_std_optional_int____true_  ; if   ( ( ( * this ) . size_ ) . wrapping_add ( n ) ) <= ( ( * this ) . next_resize_ )   { ;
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
} ( { let __object = this ; let _count: usize  = std___cpp2rust_hash_table_std_optional_int___std_optional_int___std___cpp2rust_key_of_set_std_optional_int____std_hash_std_optional_int____std_equal_to_std_optional_int____std_allocator_std_optional_int____true_::__next_bucket_count ( LvalueRef::bind(this ) , count , ) ; std___cpp2rust_hash_table_std_optional_int___std_optional_int___std___cpp2rust_key_of_set_std_optional_int____std_hash_std_optional_int____std_equal_to_std_optional_int____std_allocator_std_optional_int____true_::__rehash ( LvalueRef::bind(__object) , _count , ) } ) ;
} else { ( * this ) . next_resize_ =   (   (   ( * this ) . bucket_count_ as f64   ) * (   ( * this ) . max_load_factor_ as f64   )   ) as usize   ;
} } unsafe fn __attach ( this: LvalueRef<Self> , mut node : *mut std___cpp2rust_hash_node_std_optional_int__ , mut code : usize , mut hint : *mut std___cpp2rust_hash_link , ) -> std___cpp2rust_hash_iterator_std_optional_int___true_ { let this =  this.as_ptr() as *mut std___cpp2rust_hash_table_std_optional_int___std_optional_int___std___cpp2rust_key_of_set_std_optional_int____std_hash_std_optional_int____std_equal_to_std_optional_int____std_allocator_std_optional_int____true_  ; { std___cpp2rust_hash_table_std_optional_int___std_optional_int___std___cpp2rust_key_of_set_std_optional_int____std_hash_std_optional_int____std_equal_to_std_optional_int____std_allocator_std_optional_int____true_::__grow ( LvalueRef::bind(this ) , 1_usize , ) ;
( * node ) . code = code ;
  { let _bucket: usize  = ( code ) . wrapping_rem ( ( * this ) . bucket_count_ ) ; std___cpp2rust_hash_table_std_optional_int___std_optional_int___std___cpp2rust_key_of_set_std_optional_int____std_hash_std_optional_int____std_equal_to_std_optional_int____std_allocator_std_optional_int____true_::__link_first ( LvalueRef::bind(this ) ,  base_ptr!(node , __base) as *mut std___cpp2rust_hash_link   , _bucket , ) }   ;
} ( * this ) . size_ .prefix_inc() ;
return { let mut __v: std___cpp2rust_hash_iterator_std_optional_int___true_  = ZeroInitialization::zero_init(); std___cpp2rust_hash_iterator_std_optional_int___true_::constructor_2(&raw mut __v,  base_ptr!(node , __base) as *mut std___cpp2rust_hash_link   ) ;
__v } ;
} unsafe fn __link_first ( this: LvalueRef<Self> , mut link : *mut std___cpp2rust_hash_link , mut bucket : usize , ) { let this =  this.as_ptr() as *mut std___cpp2rust_hash_table_std_optional_int___std_optional_int___std___cpp2rust_key_of_set_std_optional_int____std_hash_std_optional_int____std_equal_to_std_optional_int____std_allocator_std_optional_int____true_  ; if ! ( (   * ( * this ) . buckets_ . offset ( ( bucket ) as isize )   ).is_null() ) { ( * link ) . next = ( * ( * ( * this ) . buckets_ . offset ( ( bucket ) as isize ) ) ) . next ;
( * ( * ( * this ) . buckets_ . offset ( ( bucket ) as isize ) ) ) . next = link ;
;
return ;
;
} ( * link ) . next = ( * ( * this ) . head_ ) . next ;
( * ( * this ) . head_ ) . next = link ;
if ! ( ( ( * link ) . next ).is_null() ) { ( * ( * this ) . buckets_ . offset ( ( std___cpp2rust_hash_table_std_optional_int___std_optional_int___std___cpp2rust_key_of_set_std_optional_int____std_hash_std_optional_int____std_equal_to_std_optional_int____std_allocator_std_optional_int____true_::__bucket ( LvalueRef::bind(( this ) .cast_const() ) , ( ( * link ) . next ) .cast_const() , ) ) as isize ) ) = link ;
} ( * ( * this ) . buckets_ . offset ( ( bucket ) as isize ) ) = ( * this ) . head_ ;
} unsafe fn __insert_node ( this: LvalueRef<Self> , __return: *mut (std___cpp2rust_hash_iterator_std_optional_int___true_, bool) , mut node : *mut std___cpp2rust_hash_node_std_optional_int__ , ) { let this =  this.as_ptr() as *mut std___cpp2rust_hash_table_std_optional_int___std_optional_int___std___cpp2rust_key_of_set_std_optional_int____std_hash_std_optional_int____std_equal_to_std_optional_int____std_allocator_std_optional_int____true_  ; let mut code : usize = std_cpp2rust_optional_hash_int__void_ :: operator_call ( LvalueRef::bind(&raw const (*(&raw const ( * this ) . hash_ . __base ).cast_mut().cast::<std_cpp2rust_optional_hash_int__void_ >()) ) , LvalueRef ::bind (  (std___cpp2rust_key_of_set_std_optional_int__::key ( LvalueRef ::bind ( & ( * node ) . value ) , ) ).as_ptr() as *const std_optional_int_   ) , ) ;
;
;
{ { let mut found : *mut std___cpp2rust_hash_node_std_optional_int__ = std___cpp2rust_hash_table_std_optional_int___std_optional_int___std___cpp2rust_key_of_set_std_optional_int____std_hash_std_optional_int____std_equal_to_std_optional_int____std_allocator_std_optional_int____true_::__find_97_class_std_optional_int_ ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind (  (std___cpp2rust_key_of_set_std_optional_int__::key ( LvalueRef ::bind ( & ( * node ) . value ) , ) ).as_ptr() as *const std_optional_int_   ) , code , ) ;
;
;
if ! ( found ).is_null() { std___cpp2rust_hash_table_std_optional_int___std_optional_int___std___cpp2rust_key_of_set_std_optional_int____std_hash_std_optional_int____std_equal_to_std_optional_int____std_allocator_std_optional_int____true_::__delete ( LvalueRef::bind(( this ) .cast_const() ) , node , ) ;
__return .write ( ( { let mut __v: std___cpp2rust_hash_iterator_std_optional_int___true_  = ZeroInitialization::zero_init(); std___cpp2rust_hash_iterator_std_optional_int___true_::constructor_2(&raw mut __v,  base_ptr!(found , __base) as *mut std___cpp2rust_hash_link   ) ;
__v }  ,  false  ) ) ;
return ;
;
} } __return .write ( ( std___cpp2rust_hash_table_std_optional_int___std_optional_int___std___cpp2rust_key_of_set_std_optional_int____std_hash_std_optional_int____std_equal_to_std_optional_int____std_allocator_std_optional_int____true_::__attach ( LvalueRef::bind(this ) , node , code , std::ptr::null_mut() , )  ,  true  ) ) ;
return ;
;
} panic!("ub: non-void function does not return a value") } unsafe fn __rehash ( this: LvalueRef<Self> , mut count : usize , ) { let this =  this.as_ptr() as *mut std___cpp2rust_hash_table_std_optional_int___std_optional_int___std___cpp2rust_key_of_set_std_optional_int____std_hash_std_optional_int____std_equal_to_std_optional_int____std_allocator_std_optional_int____true_  ; let mut link : *mut std___cpp2rust_hash_link = ( * ( * this ) . head_ ) . next ;
;
;
( * ( * this ) . head_ ) . next = std::ptr::null_mut() ;
std___cpp2rust_hash_table_std_optional_int___std_optional_int___std___cpp2rust_key_of_set_std_optional_int____std_hash_std_optional_int____std_equal_to_std_optional_int____std_allocator_std_optional_int____true_::__reset_buckets ( LvalueRef::bind(this ) , count , ) ;
let mut previous : *mut std___cpp2rust_hash_link = std::ptr::null_mut() ;
;
;
let mut previous_bucket : usize = 0_usize ;
;
;
'loop_: while ! ( ( link ).is_null() ) { let mut next : *mut std___cpp2rust_hash_link = ( * link ) . next ;
;
;
let mut bucket : usize = std___cpp2rust_hash_table_std_optional_int___std_optional_int___std___cpp2rust_key_of_set_std_optional_int____std_hash_std_optional_int____std_equal_to_std_optional_int____std_allocator_std_optional_int____true_::__bucket ( LvalueRef::bind(( this ) .cast_const() ) , ( link ) .cast_const() , ) ;
;
;
{ std___cpp2rust_hash_table_std_optional_int___std_optional_int___std___cpp2rust_key_of_set_std_optional_int____std_hash_std_optional_int____std_equal_to_std_optional_int____std_allocator_std_optional_int____true_::__link_first ( LvalueRef::bind(this ) , link , bucket , ) ;
} previous = link ;
previous_bucket = bucket ;
link = next ;
} } unsafe fn __reset_buckets ( this: LvalueRef<Self> , mut count : usize , ) { let this =  this.as_ptr() as *mut std___cpp2rust_hash_table_std_optional_int___std_optional_int___std___cpp2rust_key_of_set_std_optional_int____std_hash_std_optional_int____std_equal_to_std_optional_int____std_allocator_std_optional_int____true_  ; if (   ( count ) != ( ( * this ) . bucket_count_ )   ) || ( ( ( * this ) . buckets_ ).is_null() ) { { let __p = ( * this ) . buckets_ ;
if !__p.is_null() { ::std::mem::drop(Box::from_raw(
          ::std::slice::from_raw_parts_mut(__p,
            libcc2rs::malloc_usable_size(__p as *mut ::libc::c_void) /
            ::std::mem::size_of::<*mut std___cpp2rust_hash_link >()))) } } ;
( * this ) . buckets_ = Box::leak((0..checked_array_size_146 ( count , ) ).map(|_| std::ptr::null_mut()).collect::<Box<[*mut std___cpp2rust_hash_link ]>>()) .as_mut_ptr() ;
( * this ) . bucket_count_ = count ;
} { let mut i : usize = 0_usize ;
;
;
'loop_: while   ( i ) < ( count )   { 'for_body: { ( * ( * this ) . buckets_ . offset ( ( i ) as isize ) ) = std::ptr::null_mut() ;
} i .prefix_inc() ;
} } } unsafe fn __reset ( this: LvalueRef<Self> , mut count : usize , ) { let this =  this.as_ptr() as *mut std___cpp2rust_hash_table_std_optional_int___std_optional_int___std___cpp2rust_key_of_set_std_optional_int____std_hash_std_optional_int____std_equal_to_std_optional_int____std_allocator_std_optional_int____true_  ; ( * ( * this ) . head_ ) . next = std::ptr::null_mut() ;
( * this ) . size_ = 0_usize ;
std___cpp2rust_hash_table_std_optional_int___std_optional_int___std___cpp2rust_key_of_set_std_optional_int____std_hash_std_optional_int____std_equal_to_std_optional_int____std_allocator_std_optional_int____true_::__reset_buckets ( LvalueRef::bind(this ) , count , ) ;
} unsafe fn __destroy ( this: LvalueRef<Self> , ) { let this =  this.as_ptr() as *mut std___cpp2rust_hash_table_std_optional_int___std_optional_int___std___cpp2rust_key_of_set_std_optional_int____std_hash_std_optional_int____std_equal_to_std_optional_int____std_allocator_std_optional_int____true_  ; let mut link : *mut std___cpp2rust_hash_link = ( * ( * this ) . head_ ) . next ;
;
;
'loop_: while ! ( ( link ).is_null() ) { let mut next : *mut std___cpp2rust_hash_link = ( * link ) . next ;
;
;
std___cpp2rust_hash_table_std_optional_int___std_optional_int___std___cpp2rust_key_of_set_std_optional_int____std_hash_std_optional_int____std_equal_to_std_optional_int____std_allocator_std_optional_int____true_::__delete ( LvalueRef::bind(( this ) .cast_const() ) ,  derived_ptr!(link , std___cpp2rust_hash_node_std_optional_int__, __base) as *mut std___cpp2rust_hash_node_std_optional_int__   , ) ;
link = next ;
} ( * ( * this ) . head_ ) . next = std::ptr::null_mut() ;
} unsafe fn __copy_from ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_hash_table_std_optional_int___std_optional_int___std___cpp2rust_key_of_set_std_optional_int____std_hash_std_optional_int____std_equal_to_std_optional_int____std_allocator_std_optional_int____true_ >>, ) { let this =  this.as_ptr() as *mut std___cpp2rust_hash_table_std_optional_int___std_optional_int___std___cpp2rust_key_of_set_std_optional_int____std_hash_std_optional_int____std_equal_to_std_optional_int____std_allocator_std_optional_int____true_  ; let other =  other.as_ptr() as *const std___cpp2rust_hash_table_std_optional_int___std_optional_int___std___cpp2rust_key_of_set_std_optional_int____std_hash_std_optional_int____std_equal_to_std_optional_int____std_allocator_std_optional_int____true_  ; std___cpp2rust_hash_table_std_optional_int___std_optional_int___std___cpp2rust_key_of_set_std_optional_int____std_hash_std_optional_int____std_equal_to_std_optional_int____std_allocator_std_optional_int____true_::__reset ( LvalueRef::bind(this ) , ( * other ) . bucket_count_ , ) ;
let mut last : *mut std___cpp2rust_hash_link = ( * this ) . head_ ;
;
;
{ let mut link : *mut std___cpp2rust_hash_link = ( * ( * other ) . head_ ) . next ;
;
;
'loop_: while ! ( ( link ).is_null() ) { 'for_body: { let mut node : *mut std___cpp2rust_hash_node_std_optional_int__ = std___cpp2rust_hash_table_std_optional_int___std_optional_int___std___cpp2rust_key_of_set_std_optional_int____std_hash_std_optional_int____std_equal_to_std_optional_int____std_allocator_std_optional_int____true_::__new_83_class_std_optional_int__ref ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind ( & mut ( * (derived_ptr!(link , std___cpp2rust_hash_node_std_optional_int__, __base) as *mut std___cpp2rust_hash_node_std_optional_int__ ) ) . value ) , ) ;
;
;
( * node ) . code = ( * (derived_ptr!(link , std___cpp2rust_hash_node_std_optional_int__, __base) as *mut std___cpp2rust_hash_node_std_optional_int__ ) ) . code ;
( * last ) . next =  base_ptr!(node , __base) as *mut std___cpp2rust_hash_link   ;
let mut bucket : usize = std___cpp2rust_hash_table_std_optional_int___std_optional_int___std___cpp2rust_key_of_set_std_optional_int____std_hash_std_optional_int____std_equal_to_std_optional_int____std_allocator_std_optional_int____true_::__bucket ( LvalueRef::bind(( this ) .cast_const() ) ,  base_ptr!(node , __base) as *const std___cpp2rust_hash_link   , ) ;
;
;
if (   * ( * this ) . buckets_ . offset ( ( bucket ) as isize )   ).is_null() { ( * ( * this ) . buckets_ . offset ( ( bucket ) as isize ) ) = last ;
} last =  base_ptr!(node , __base) as *mut std___cpp2rust_hash_link   ;
} link = ( * link ) . next ;
} } ( * this ) . size_ = ( * other ) . size_ ;
( * this ) . max_load_factor_ = ( * other ) . max_load_factor_ ;
( * this ) . next_resize_ = ( * other ) . next_resize_ ;
} unsafe fn __new_83_const_class_std_optional_int__ref ( this: LvalueRef<Const<Self>> , args: LvalueRef<Const<std_optional_int_ >>, ) -> *mut std___cpp2rust_hash_node_std_optional_int__ { let this =  this.as_ptr() as *const std___cpp2rust_hash_table_std_optional_int___std_optional_int___std___cpp2rust_key_of_set_std_optional_int____std_hash_std_optional_int____std_equal_to_std_optional_int____std_allocator_std_optional_int____true_  ; let args =  args.as_ptr() as *const std_optional_int_  ; return __cpp2rust_new_node_2 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , LvalueRef ::bind ( args ) , ) ;
} unsafe fn __new_83_class_std_optional_int__ref ( this: LvalueRef<Const<Self>> , args: LvalueRef<std_optional_int_ >, ) -> *mut std___cpp2rust_hash_node_std_optional_int__ { let this =  this.as_ptr() as *const std___cpp2rust_hash_table_std_optional_int___std_optional_int___std___cpp2rust_key_of_set_std_optional_int____std_hash_std_optional_int____std_equal_to_std_optional_int____std_allocator_std_optional_int____true_  ; let args =  args.as_ptr() as *mut std_optional_int_  ; return __cpp2rust_new_node_3 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , LvalueRef ::bind ( args ) , ) ;
} unsafe fn __new_83_class_std_optional_int_ ( this: LvalueRef<Const<Self>> , args: RvalueRef<std_optional_int_ >, ) -> *mut std___cpp2rust_hash_node_std_optional_int__ { let this =  this.as_ptr() as *const std___cpp2rust_hash_table_std_optional_int___std_optional_int___std___cpp2rust_key_of_set_std_optional_int____std_hash_std_optional_int____std_equal_to_std_optional_int____std_allocator_std_optional_int____true_  ; let args =  args.as_ptr() as *mut std_optional_int_  ; return __cpp2rust_new_node_4 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , RvalueRef ::bind ( args ) , ) ;
} unsafe fn __insert_all_86_const_class_std_optional_int__ptr ( this: LvalueRef<Self> , mut first : *const std_optional_int_ , mut last : *const std_optional_int_ , mut buckets : usize , ) { let this =  this.as_ptr() as *mut std___cpp2rust_hash_table_std_optional_int___std_optional_int___std___cpp2rust_key_of_set_std_optional_int____std_hash_std_optional_int____std_equal_to_std_optional_int____std_allocator_std_optional_int____true_  ; { } ( { let __object = this ; let _count: usize  = std___cpp2rust_hash_table_std_optional_int___std_optional_int___std___cpp2rust_key_of_set_std_optional_int____std_hash_std_optional_int____std_equal_to_std_optional_int____std_allocator_std_optional_int____true_::__next_bucket_count ( LvalueRef::bind(this ) , buckets , ) ; std___cpp2rust_hash_table_std_optional_int___std_optional_int___std___cpp2rust_key_of_set_std_optional_int____std_hash_std_optional_int____std_equal_to_std_optional_int____std_allocator_std_optional_int____true_::__reset ( LvalueRef::bind(__object) , _count , ) } ) ;
'loop_: while   ( first ) != ( last )   { { let mut __v: (std___cpp2rust_hash_iterator_std_optional_int___true_, bool)  = ZeroInitialization::zero_init(); std___cpp2rust_hash_table_std_optional_int___std_optional_int___std___cpp2rust_key_of_set_std_optional_int____std_hash_std_optional_int____std_equal_to_std_optional_int____std_allocator_std_optional_int____true_::insert_41 ( LvalueRef::bind(this ) , &raw mut __v , LvalueRef ::bind ( & ( * first ) ) , ) ;
} ;
first .prefix_inc() ;
} } unsafe fn __count_96_class_std_optional_int_ ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<std_optional_int_ >>, ) -> usize { let this =  this.as_ptr() as *const std___cpp2rust_hash_table_std_optional_int___std_optional_int___std___cpp2rust_key_of_set_std_optional_int____std_hash_std_optional_int____std_equal_to_std_optional_int____std_allocator_std_optional_int____true_  ; let key =  key.as_ptr() as *const std_optional_int_  ; let mut link : *mut std___cpp2rust_hash_link =  base_ptr!(  { let __object = this ; let _key: *const std_optional_int_  = key ; let _code: usize  = std_cpp2rust_optional_hash_int__void_ :: operator_call ( LvalueRef::bind(&raw const (*(&raw const ( * this ) . hash_ . __base ).cast_mut().cast::<std_cpp2rust_optional_hash_int__void_ >()) ) , LvalueRef ::bind ( key ) , ) ; std___cpp2rust_hash_table_std_optional_int___std_optional_int___std___cpp2rust_key_of_set_std_optional_int____std_hash_std_optional_int____std_equal_to_std_optional_int____std_allocator_std_optional_int____true_::__find_97_class_std_optional_int_ ( LvalueRef::bind(__object) , LvalueRef ::bind ( _key ) , _code , ) }   , __base) as *mut std___cpp2rust_hash_link   ;
;
;
let mut count : usize = 0_usize ;
;
;
'loop_: while ( ! ( ( link ).is_null() ) ) && ( std_equal_to_std_optional_int__ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . equal_ ) , LvalueRef ::bind ( key ) , LvalueRef ::bind (  (std___cpp2rust_hash_table_std_optional_int___std_optional_int___std___cpp2rust_key_of_set_std_optional_int____std_hash_std_optional_int____std_equal_to_std_optional_int____std_allocator_std_optional_int____true_::__key ( ( link ) .cast_const() , ) ).as_ptr() as *const std_optional_int_   ) , ) ) { count .prefix_inc() ;
link = ( * link ) . next ;
} return count ;
} unsafe fn __find_97_class_std_optional_int_ ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<std_optional_int_ >>, mut code : usize , ) -> *mut std___cpp2rust_hash_node_std_optional_int__ { let this =  this.as_ptr() as *const std___cpp2rust_hash_table_std_optional_int___std_optional_int___std___cpp2rust_key_of_set_std_optional_int____std_hash_std_optional_int____std_equal_to_std_optional_int____std_allocator_std_optional_int____true_  ; let key =  key.as_ptr() as *const std_optional_int_  ; let mut bucket : usize = ( code ) . wrapping_rem ( ( * this ) . bucket_count_ ) ;
;
;
if (   * ( * this ) . buckets_ . offset ( ( bucket ) as isize )   ).is_null() { return std::ptr::null_mut() ;
} let mut link : *mut std___cpp2rust_hash_link = ( * ( * ( * this ) . buckets_ . offset ( ( bucket ) as isize ) ) ) . next ;
;
;
'loop_: while ( ! ( ( link ).is_null() ) ) && (   ( std___cpp2rust_hash_table_std_optional_int___std_optional_int___std___cpp2rust_key_of_set_std_optional_int____std_hash_std_optional_int____std_equal_to_std_optional_int____std_allocator_std_optional_int____true_::__bucket ( LvalueRef::bind(this ) , ( link ) .cast_const() , ) ) == ( bucket )   ) { let mut node : *mut std___cpp2rust_hash_node_std_optional_int__ =  derived_ptr!(link , std___cpp2rust_hash_node_std_optional_int__, __base) as *mut std___cpp2rust_hash_node_std_optional_int__   ;
;
;
if (   ( ( * node ) . code ) == ( code )   ) && ( std_equal_to_std_optional_int__ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . equal_ ) , LvalueRef ::bind ( key ) , LvalueRef ::bind (  (std___cpp2rust_hash_table_std_optional_int___std_optional_int___std___cpp2rust_key_of_set_std_optional_int____std_hash_std_optional_int____std_equal_to_std_optional_int____std_allocator_std_optional_int____true_::__key ( ( link ) .cast_const() , ) ).as_ptr() as *const std_optional_int_   ) , ) ) { return node ;
} link = ( * link ) . next ;
} return std::ptr::null_mut() ;
} }
impl Destructible for std___cpp2rust_hash_table_std_optional_int___std_optional_int___std___cpp2rust_key_of_set_std_optional_int____std_hash_std_optional_int____std_equal_to_std_optional_int____std_allocator_std_optional_int____true_ { unsafe fn destroy ( this: LvalueRef<Self> , ) { let _noexcept = ::libcc2rs::NoExcept::new(); let this =  this.as_ptr() as *mut std___cpp2rust_hash_table_std_optional_int___std_optional_int___std___cpp2rust_key_of_set_std_optional_int____std_hash_std_optional_int____std_equal_to_std_optional_int____std_allocator_std_optional_int____true_  ; std___cpp2rust_hash_table_std_optional_int___std_optional_int___std___cpp2rust_key_of_set_std_optional_int____std_hash_std_optional_int____std_equal_to_std_optional_int____std_allocator_std_optional_int____true_::__destroy ( LvalueRef::bind(this ) , ) ;
{ let __p = ( * this ) . buckets_ ;
if !__p.is_null() { ::std::mem::drop(Box::from_raw(
          ::std::slice::from_raw_parts_mut(__p,
            libcc2rs::malloc_usable_size(__p as *mut ::libc::c_void) /
            ::std::mem::size_of::<*mut std___cpp2rust_hash_link >()))) } } ;
{ let __p = ( * this ) . head_ ;
if !__p.is_null() { ::std::mem::drop(Box::from_raw(__p)) } } ;
Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).allocator_));
} }
impl CopyAssignable for std___cpp2rust_hash_table_std_optional_int___std_optional_int___std___cpp2rust_key_of_set_std_optional_int____std_hash_std_optional_int____std_equal_to_std_optional_int____std_allocator_std_optional_int____true_ { unsafe fn copy_assign ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_hash_table_std_optional_int___std_optional_int___std___cpp2rust_key_of_set_std_optional_int____std_hash_std_optional_int____std_equal_to_std_optional_int____std_allocator_std_optional_int____true_ >>, ) -> LvalueRef<std___cpp2rust_hash_table_std_optional_int___std_optional_int___std___cpp2rust_key_of_set_std_optional_int____std_hash_std_optional_int____std_equal_to_std_optional_int____std_allocator_std_optional_int____true_ > { let this =  this.as_ptr() as *mut std___cpp2rust_hash_table_std_optional_int___std_optional_int___std___cpp2rust_key_of_set_std_optional_int____std_hash_std_optional_int____std_equal_to_std_optional_int____std_allocator_std_optional_int____true_  ; let other =  other.as_ptr() as *const std___cpp2rust_hash_table_std_optional_int___std_optional_int___std___cpp2rust_key_of_set_std_optional_int____std_hash_std_optional_int____std_equal_to_std_optional_int____std_allocator_std_optional_int____true_  ; if   ( ( this ) .cast_const() ) != (   other   )   { std___cpp2rust_hash_table_std_optional_int___std_optional_int___std___cpp2rust_key_of_set_std_optional_int____std_hash_std_optional_int____std_equal_to_std_optional_int____std_allocator_std_optional_int____true_::__destroy ( LvalueRef::bind(this ) , ) ;
_ = ( &raw const ( * this ) . hash_ , ( * other ) . hash_ ) ;
_ = ( &raw const ( * this ) . equal_ , ( * other ) . equal_ ) ;
  { let _allocator: *mut CxxAllocator<std_optional_int_>  = & mut ( * this ) . allocator_ ; let _other: *const CxxAllocator<std_optional_int_>  = & ( * other ) . allocator_ ; __cpp2rust_copy_allocator_10 ( LvalueRef ::bind ( _allocator ) , LvalueRef ::bind ( _other ) , ) }   ;
std___cpp2rust_hash_table_std_optional_int___std_optional_int___std___cpp2rust_key_of_set_std_optional_int____std_hash_std_optional_int____std_equal_to_std_optional_int____std_allocator_std_optional_int____true_::__copy_from ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
} return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
impl MoveAssignable for std___cpp2rust_hash_table_std_optional_int___std_optional_int___std___cpp2rust_key_of_set_std_optional_int____std_hash_std_optional_int____std_equal_to_std_optional_int____std_allocator_std_optional_int____true_ { unsafe fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_hash_table_std_optional_int___std_optional_int___std___cpp2rust_key_of_set_std_optional_int____std_hash_std_optional_int____std_equal_to_std_optional_int____std_allocator_std_optional_int____true_ >, ) -> LvalueRef<std___cpp2rust_hash_table_std_optional_int___std_optional_int___std___cpp2rust_key_of_set_std_optional_int____std_hash_std_optional_int____std_equal_to_std_optional_int____std_allocator_std_optional_int____true_ > { let this =  this.as_ptr() as *mut std___cpp2rust_hash_table_std_optional_int___std_optional_int___std___cpp2rust_key_of_set_std_optional_int____std_hash_std_optional_int____std_equal_to_std_optional_int____std_allocator_std_optional_int____true_  ; let other =  other.as_ptr() as *mut std___cpp2rust_hash_table_std_optional_int___std_optional_int___std___cpp2rust_key_of_set_std_optional_int____std_hash_std_optional_int____std_equal_to_std_optional_int____std_allocator_std_optional_int____true_  ; if   ( this ) != (   other   )   { std___cpp2rust_hash_table_std_optional_int___std_optional_int___std___cpp2rust_key_of_set_std_optional_int____std_hash_std_optional_int____std_equal_to_std_optional_int____std_allocator_std_optional_int____true_::clear ( LvalueRef::bind(this ) , ) ;
if   { let _a: *const CxxAllocator<std_optional_int_>  = & ( * this ) . allocator_ ; let _b: *const CxxAllocator<std_optional_int_>  = & ( * other ) . allocator_ ; __cpp2rust_takes_memory_8 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( _b ) , ) }   {   { let _allocator: *mut CxxAllocator<std_optional_int_>  = & mut ( * this ) . allocator_ ; let _other: *mut CxxAllocator<std_optional_int_>  = & mut ( * other ) . allocator_ ; __cpp2rust_move_allocator_9 ( LvalueRef ::bind ( _allocator ) , LvalueRef ::bind ( _other ) , ) }   ;
std___cpp2rust_hash_table_std_optional_int___std_optional_int___std___cpp2rust_key_of_set_std_optional_int____std_hash_std_optional_int____std_equal_to_std_optional_int____std_allocator_std_optional_int____true_::__swap ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
( * other ) . next_resize_ = 0_usize ;
std___cpp2rust_hash_table_std_optional_int___std_optional_int___std___cpp2rust_key_of_set_std_optional_int____std_hash_std_optional_int____std_equal_to_std_optional_int____std_allocator_std_optional_int____true_::__reset ( LvalueRef::bind(&raw mut ( * other ) ) , 1_usize , ) ;
} else { std___cpp2rust_hash_table_std_optional_int___std_optional_int___std___cpp2rust_key_of_set_std_optional_int____std_hash_std_optional_int____std_equal_to_std_optional_int____std_allocator_std_optional_int____true_::__take ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
} } return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
static mut small_143: std::cell::LazyCell<[u32; 14]> = std::cell::LazyCell::new(|| unsafe {
    [
        1_u32, 2_u32, 2_u32, 3_u32, 5_u32, 5_u32, 7_u32, 7_u32, 11_u32, 11_u32, 11_u32, 11_u32,
        13_u32, 13_u32,
    ]
});
static mut primes_144: std::cell::LazyCell<[u32; 239]> = std::cell::LazyCell::new(|| unsafe {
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
pub struct std_unordered_set_std_optional_int___std_hash_std_optional_int____std_equal_to_std_optional_int____std_allocator_std_optional_int___ { pub __base : std___cpp2rust_hash_table_std_optional_int___std_optional_int___std___cpp2rust_key_of_set_std_optional_int____std_hash_std_optional_int____std_equal_to_std_optional_int____std_allocator_std_optional_int____true_ , }
impl std_unordered_set_std_optional_int___std_hash_std_optional_int____std_equal_to_std_optional_int____std_allocator_std_optional_int___ { pub unsafe fn constructor_3(this: *mut Self, _a0: LvalueRef<Const<std_unordered_set_std_optional_int___std_hash_std_optional_int____std_equal_to_std_optional_int____std_allocator_std_optional_int___ >>, ) { let _a0 =  _a0.as_ptr() as *const std_unordered_set_std_optional_int___std_hash_std_optional_int____std_equal_to_std_optional_int____std_allocator_std_optional_int___  ; std___cpp2rust_hash_table_std_optional_int___std_optional_int___std___cpp2rust_key_of_set_std_optional_int____std_hash_std_optional_int____std_equal_to_std_optional_int____std_allocator_std_optional_int____true_::constructor_13(&raw mut (*this).__base, LvalueRef::bind(& ( * _a0 ) . __base )) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
 } }); } pub unsafe fn constructor_4(this: *mut Self, _a0: RvalueRef<std_unordered_set_std_optional_int___std_hash_std_optional_int____std_equal_to_std_optional_int____std_allocator_std_optional_int___ >, ) { let _a0 =  _a0.as_ptr() as *mut std_unordered_set_std_optional_int___std_hash_std_optional_int____std_equal_to_std_optional_int____std_allocator_std_optional_int___  ; std___cpp2rust_hash_table_std_optional_int___std_optional_int___std___cpp2rust_key_of_set_std_optional_int____std_hash_std_optional_int____std_equal_to_std_optional_int____std_allocator_std_optional_int____true_::constructor_15(&raw mut (*this).__base, RvalueRef::bind(& mut ( * _a0 ) . __base )) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
 } }); } pub unsafe fn constructor_13(this: *mut Self, __a0: ParameterObject<CxxInitializerList<std_optional_int_> >, mut __a1: usize , __a2: LvalueRef<Const<std_hash_std_optional_int__ >>, __a3: LvalueRef<Const<std_equal_to_std_optional_int__ >>, __a4: LvalueRef<Const<CxxAllocator<std_optional_int_> >>, ) { let __a0 =  __a0.as_ptr() as *mut CxxInitializerList<std_optional_int_>  ; let __a2 =  __a2.as_ptr() as *const std_hash_std_optional_int__  ; let __a3 =  __a3.as_ptr() as *const std_equal_to_std_optional_int__  ; let __a4 =  __a4.as_ptr() as *const CxxAllocator<std_optional_int_>  ; std___cpp2rust_hash_table_std_optional_int___std_optional_int___std___cpp2rust_key_of_set_std_optional_int____std_hash_std_optional_int____std_equal_to_std_optional_int____std_allocator_std_optional_int____true_::constructor_9(&raw mut (*this).__base, ParameterObject::bind(__a0) , __a1 , LvalueRef::bind(__a2 ), LvalueRef::bind(__a3 ), LvalueRef::bind(__a4 )) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
 } }); } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(CppRecord)]
pub struct Loud {
    pub v: i32,
}
impl Loud {
    pub unsafe fn constructor_1(this: *mut Self, mut x: i32) {
        (&raw mut (*this).v).write(x);
        {
            {
                {
                    (*libcc2rs::cout_unsafe()).put_c_str((c"ctor".as_ptr()) as *const libc::c_char);
                };
                {
                    (*libcc2rs::cout_unsafe()).put((*this).v);
                }
            };
            {
                (*libcc2rs::cout_unsafe()).put(' ' as libc::c_char);
            }
        };
    }
    pub unsafe fn constructor_2(this: *mut Self, o: LvalueRef<Const<Loud>>) {
        let o = o.as_ptr() as *const Loud;
        (&raw mut (*this).v).write((*o).v);
        {
            {
                {
                    (*libcc2rs::cout_unsafe()).put_c_str((c"copy".as_ptr()) as *const libc::c_char);
                };
                {
                    (*libcc2rs::cout_unsafe()).put((*this).v);
                }
            };
            {
                (*libcc2rs::cout_unsafe()).put(' ' as libc::c_char);
            }
        };
    }
    pub unsafe fn constructor_3(this: *mut Self, o: RvalueRef<Loud>) {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let o = o.as_ptr() as *mut Loud;
        (&raw mut (*this).v).write((*o).v);
        (*o).v = -1_i32;
        {
            {
                {
                    (*libcc2rs::cout_unsafe()).put_c_str((c"move".as_ptr()) as *const libc::c_char);
                };
                {
                    (*libcc2rs::cout_unsafe()).put((*this).v);
                }
            };
            {
                (*libcc2rs::cout_unsafe()).put(' ' as libc::c_char);
            }
        };
    }
    pub unsafe fn operator_cmp(
        this: LvalueRef<Const<Self>>,
        _a0: LvalueRef<Const<Loud>>,
    ) -> libcc2rs::StrongOrdering {
        let this = this.as_ptr() as *const Loud;
        let _a0 = _a0.as_ptr() as *const Loud;
        {
            let mut cmp: libcc2rs::StrongOrdering =
                libcc2rs::StrongOrdering::from(std::cmp::Ord::cmp(&((*this).v), &((*_a0).v)));
            if !(libcc2rs::is_eq(cmp)) {
                return cmp;
            }
        }
        return libcc2rs::STRONG_ORDERING_EQUAL;
    }
    pub unsafe fn operator_eq(this: LvalueRef<Const<Self>>, _a0: LvalueRef<Const<Loud>>) -> bool {
        let this = this.as_ptr() as *const Loud;
        let _a0 = _a0.as_ptr() as *const Loud;
        return ((*this).v) == ((*_a0).v);
    }
}
impl CopyAssignable for Loud {
    unsafe fn copy_assign(this: LvalueRef<Self>, o: LvalueRef<Const<Loud>>) -> LvalueRef<Loud> {
        let this = this.as_ptr() as *mut Loud;
        let o = o.as_ptr() as *const Loud;
        (*this).v = (*o).v;
        {
            (*libcc2rs::cout_unsafe()).put_c_str((c"copy=".as_ptr()) as *const libc::c_char);
        };
        return LvalueRef::bind(&mut (*this));
    }
}
impl MoveAssignable for Loud {
    unsafe fn move_assign(this: LvalueRef<Self>, o: RvalueRef<Loud>) -> LvalueRef<Loud> {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.as_ptr() as *mut Loud;
        let o = o.as_ptr() as *mut Loud;
        (*this).v = (*o).v;
        {
            (*libcc2rs::cout_unsafe()).put_c_str((c"move=".as_ptr()) as *const libc::c_char);
        };
        return LvalueRef::bind(&mut (*this));
    }
}
impl Destructible for Loud {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.as_ptr() as *mut Loud;
        {
            {
                {
                    (*libcc2rs::cout_unsafe()).put('~' as libc::c_char);
                };
                {
                    (*libcc2rs::cout_unsafe()).put((*this).v);
                }
            };
            {
                (*libcc2rs::cout_unsafe()).put(' ' as libc::c_char);
            }
        };
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct FromOptional {
    pub some: bool,
}
impl FromOptional {
    pub unsafe fn constructor_1(this: *mut Self, o: LvalueRef<Const<std_optional_int_>>) {
        let o = o.as_ptr() as *const std_optional_int_;
        (&raw mut (*this).some).write(std_optional_int_::to_bool(LvalueRef::bind(&raw const (*o))));
    }
}
pub static mut conv_147: std::cell::LazyCell<bool> = std::cell::LazyCell::new(|| unsafe { false });
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    object!(a, std_optional_int_, |a| {
        temporary!(__tmp_11: i32 = ZeroInitialization::zero_init());
        std_optional_int_::constructor_6_1(a, RvalueRef::bind(temporary!(__tmp_11 = 3)))
    });
    object!(b, std_optional_int_::constructor_1());
    object!(c, std_optional_int_, |c| {
        temporary!(__tmp_12: i32 = ZeroInitialization::zero_init());
        std_optional_int_::constructor_6_1(c, RvalueRef::bind(temporary!(__tmp_12 = 5)))
    });
    object!(d, std_optional_long_::constructor_7_1(LvalueRef::bind(&a)));
    std_optional_long_::operator_assign_16_int_0(LvalueRef::bind(&raw mut d), LvalueRef::bind(&c));
    std_optional_long_::operator_assign_16_int_0(LvalueRef::bind(&raw mut d), LvalueRef::bind(&b));
    {
        temporary!(__tmp_26: i32 = ZeroInitialization::zero_init());
        temporary!(__tmp_27: i32 = ZeroInitialization::zero_init());
        temporary!(__tmp_28: i32 = ZeroInitialization::zero_init());
        temporary!(__tmp_29: i32 = ZeroInitialization::zero_init());
        temporary!(__tmp_30: i32 = ZeroInitialization::zero_init());
        {
            match (match (match (
                match (match (match (match (match (match (match (match (match ({
                    let mut __tmp_25 =
                        { std_optional_int_::has_value(LvalueRef::bind(&raw const a)) };
                    {
                        (*libcc2rs::cout_unsafe()).put(__tmp_25);
                        &raw mut (*libcc2rs::cout_unsafe())
                    }
                }
                    as *mut Stream,)
                {
                    (__tmp_24,) => {
                        (*__tmp_24)
                            .put(std_optional_long_::has_value(LvalueRef::bind(&raw const d)));
                        &raw mut (*__tmp_24)
                    }
                }
                    as *mut Stream,)
                {
                    (__tmp_23,) => {
                        (*__tmp_23).put(libcc2rs::is_lt({
                            let _a: *const std_optional_int_ = &a;
                            operator_cmp_134(LvalueRef::bind(_a), LvalueRef::bind(&c))
                        }));
                        &raw mut (*__tmp_23)
                    }
                } as *mut Stream,)
                {
                    (__tmp_22,) => {
                        (*__tmp_22).put(libcc2rs::is_gt({
                            let _a: *const std_optional_int_ = &a;
                            operator_cmp_134(LvalueRef::bind(_a), LvalueRef::bind(&c))
                        }));
                        &raw mut (*__tmp_22)
                    }
                } as *mut Stream,)
                {
                    (__tmp_21,) => {
                        (*__tmp_21).put(libcc2rs::is_lt({
                            let _a: *const std_optional_int_ = &b;
                            operator_cmp_134(LvalueRef::bind(_a), LvalueRef::bind(&a))
                        }));
                        &raw mut (*__tmp_21)
                    }
                } as *mut Stream,)
                {
                    (__tmp_20,) => {
                        (*__tmp_20).put(libcc2rs::is_lteq({
                            let _a: *const std_optional_int_ = &b;
                            let _b: *const std_optional_int_ = &b;
                            operator_cmp_134(LvalueRef::bind(_a), LvalueRef::bind(_b))
                        }));
                        &raw mut (*__tmp_20)
                    }
                } as *mut Stream,)
                {
                    (__tmp_19,) => {
                        (*__tmp_19).put({
                            let _a: *const std_optional_int_ = &a;
                            temporary!(__tmp_26 = 3);
                            operator_ge_133(LvalueRef::bind(_a), LvalueRef::bind(&mut __tmp_26))
                        });
                        &raw mut (*__tmp_19)
                    }
                } as *mut Stream,)
                {
                    (__tmp_18,) => {
                        (*__tmp_18).put({
                            temporary!(__tmp_27 = 3);
                            operator_ne_128(LvalueRef::bind(&mut __tmp_27), LvalueRef::bind(&a))
                        });
                        &raw mut (*__tmp_18)
                    }
                } as *mut Stream,)
                {
                    (__tmp_17,) => {
                        (*__tmp_17).put({
                            temporary!(__tmp_28 = 4);
                            operator_gt_132(LvalueRef::bind(&mut __tmp_28), LvalueRef::bind(&a))
                        });
                        &raw mut (*__tmp_17)
                    }
                } as *mut Stream,)
                {
                    (__tmp_16,) => {
                        (*__tmp_16).put({
                            let _a: *const std_optional_int_ = &b;
                            operator_eq_126(
                                LvalueRef::bind(_a),
                                *std::cell::LazyCell::force_mut(&mut *&raw mut nullopt_33),
                            )
                        });
                        &raw mut (*__tmp_16)
                    }
                } as *mut Stream,
            ) {
                (__tmp_15,) => {
                    (*__tmp_15).put(
                        !({
                            let _a: *const std_optional_int_ = &a;
                            operator_eq_126(
                                LvalueRef::bind(_a),
                                *std::cell::LazyCell::force_mut(&mut *&raw mut nullopt_33),
                            )
                        }),
                    );
                    &raw mut (*__tmp_15)
                }
            } as *mut Stream,)
            {
                (__tmp_14,) => {
                    (*__tmp_14).put({
                        let _a: *const std_optional_int_ = &b;
                        temporary!(__tmp_29 = 0);
                        operator_lt_129(LvalueRef::bind(_a), LvalueRef::bind(&mut __tmp_29))
                    });
                    &raw mut (*__tmp_14)
                }
            } as *mut Stream,)
            {
                (__tmp_13,) => {
                    (*__tmp_13).put({
                        temporary!(__tmp_30 = 0);
                        operator_lt_131(LvalueRef::bind(&mut __tmp_30), LvalueRef::bind(&b))
                    });
                }
            };
            {
                (*libcc2rs::cout_unsafe()).put('\n' as libc::c_char);
            }
        }
    };
    {
        temporary!(__tmp_35: i32 = ZeroInitialization::zero_init());
        temporary!(__tmp_37: f64 = ZeroInitialization::zero_init());
        temporary!(__tmp_36: std_optional_double_ = ZeroInitialization::zero_init());
        {
            match (match (match ({
                let mut __tmp_34 = {
                    libcc2rs::is_lt({
                        let _a: *const std_optional_int_ = &a;
                        operator_cmp_134(LvalueRef::bind(_a), LvalueRef::bind(&c))
                    })
                };
                {
                    (*libcc2rs::cout_unsafe()).put(__tmp_34);
                    &raw mut (*libcc2rs::cout_unsafe())
                }
            } as *mut Stream,)
            {
                (__tmp_33,) => {
                    (*__tmp_33).put(libcc2rs::is_eq({
                        let _a: *const std_optional_int_ = &a;
                        temporary!(__tmp_35 = 3);
                        operator_cmp_137(LvalueRef::bind(_a), LvalueRef::bind(&mut __tmp_35))
                    }));
                    &raw mut (*__tmp_33)
                }
            } as *mut Stream,)
            {
                (__tmp_32,) => {
                    (*__tmp_32).put(libcc2rs::is_gt({
                        let _a: *const std_optional_int_ = &a;
                        operator_cmp_136(
                            LvalueRef::bind(_a),
                            *std::cell::LazyCell::force_mut(&mut *&raw mut nullopt_33),
                        )
                    }));
                    &raw mut (*__tmp_32)
                }
            } as *mut Stream,)
            {
                (__tmp_31,) => {
                    (*__tmp_31).put(libcc2rs::is_lt({
                        temporary!(
                            __tmp_36,
                            std_optional_double_::constructor_6_1(
                                &raw mut __tmp_36,
                                RvalueRef::bind(temporary!(__tmp_37 = 1.5_f64))
                            )
                        );
                        operator_cmp_135(LvalueRef::bind(&mut __tmp_36), LvalueRef::bind(&a))
                    }));
                }
            };
            {
                (*libcc2rs::cout_unsafe()).put('\n' as libc::c_char);
            }
        }
    };
    object!(
        n,
        std_optional_std_optional_int__::constructor_6_1(LvalueRef::bind(&mut a))
    );
    object!(m, std_optional_std_optional_int__::constructor_1());
    std_optional_std_optional_int__::operator_assign_15_class_std_optional_int__ref_0(
        LvalueRef::bind(&raw mut n),
        LvalueRef::bind(&mut b),
    );
    match (match ({
        let mut __tmp_40 =
            { std_optional_std_optional_int__::has_value(LvalueRef::bind(&raw const n)) };
        {
            (*libcc2rs::cout_unsafe()).put(__tmp_40);
            &raw mut (*libcc2rs::cout_unsafe())
        }
    } as *mut Stream,)
    {
        (__tmp_39,) => {
            (*__tmp_39).put(std_optional_int_::has_value(LvalueRef::bind(
                &raw const (*(std_optional_std_optional_int__::operator_arrow_23(
                    LvalueRef::bind(&raw mut n),
                ))
                .cast_const()),
            )));
            &raw mut (*__tmp_39)
        }
    } as *mut Stream,)
    {
        (__tmp_38,) => {
            (*__tmp_38).put(std_optional_std_optional_int__::has_value(LvalueRef::bind(
                &raw const m,
            )));
        }
    };
    std_optional_std_optional_int__::operator_assign_11(
        LvalueRef::bind(&raw mut m),
        *std::cell::LazyCell::force_mut(&mut *&raw mut nullopt_33),
    );
    std_optional_std_optional_int__::emplace_18(LvalueRef::bind(&raw mut m));
    {
        match ({
            let mut __tmp_42 =
                { std_optional_std_optional_int__::has_value(LvalueRef::bind(&raw const m)) };
            {
                (*libcc2rs::cout_unsafe()).put(__tmp_42);
                &raw mut (*libcc2rs::cout_unsafe())
            }
        } as *mut Stream,)
        {
            (__tmp_41,) => {
                (*__tmp_41).put(std_optional_int_::has_value(LvalueRef::bind(
                    &raw const (*(std_optional_std_optional_int__::operator_arrow_23(
                        LvalueRef::bind(&raw mut m),
                    ))
                    .cast_const()),
                )));
            }
        };
        {
            (*libcc2rs::cout_unsafe()).put('\n' as libc::c_char);
        }
    };
    object!(s, std_optional_std_basic_string_char__std_char_traits_char___std_allocator_char___::constructor_6_1(& std::mem::transmute(*b"hi\0") ));
    object!(
        t,
        std_optional_std_basic_string_char__std_char_traits_char___std_allocator_char___,
        |t| {
            temporary!(__tmp_43: i32 = ZeroInitialization::zero_init());
            temporary!(__tmp_44: libc::c_char = ZeroInitialization::zero_init());
            std_optional_std_basic_string_char__std_char_traits_char___std_allocator_char___::constructor_9_3(t,  *std::cell::LazyCell::force_mut(&mut *&raw mut in_place_1)  , RvalueRef::bind(temporary!(__tmp_43 = 3 ) ), RvalueRef::bind(temporary!(__tmp_44 =   'x' as libc::c_char   ) ))
        }
    );
    object!(
        u,
        std_optional_std_basic_string_char__std_char_traits_char___std_allocator_char___,
        |u| {
            temporary!(__tmp_46: [ libc::c_char ; 2] = ZeroInitialization::zero_init());
            temporary!(__tmp_45: CxxInitializerList<libc::c_char> = ZeroInitialization::zero_init());
            std_optional_std_basic_string_char__std_char_traits_char___std_allocator_char___::constructor_10_4(u,  *std::cell::LazyCell::force_mut(&mut *&raw mut in_place_1)  , ParameterObject::bind(temporary!(__tmp_45 = CxxInitializerList::new(  temporary!(__tmp_46 = [   'a' as libc::c_char   ,   'b' as libc::c_char   , ] )  as *const libc::c_char   , 2) )) )
        }
    );
    std_optional_std_basic_string_char__std_char_traits_char___std_allocator_char___ :: operator_assign_15_const_char__ref_arr6arr_0 ( LvalueRef::bind(&raw mut s ) , & std::mem::transmute(*b"there\0") , ) ;
    object!(
        sv,
        std_optional_std_basic_string_view_char__std_char_traits_char___::constructor_6_1(
            &std::mem::transmute(*b"view\0")
        )
    );
    object!(
        fromview,
        std_optional_std_basic_string_char__std_char_traits_char___std_allocator_char___,
        |fromview| {
            temporary!(__tmp_48: CxxAllocator<libc::c_char> = ZeroInitialization::zero_init());
            temporary!(__tmp_47: Vec<libc::c_char> = ZeroInitialization::zero_init());
            if std_optional_std_basic_string_view_char__std_char_traits_char___::to_bool(
                LvalueRef::bind(&raw const sv),
            ) {
                std_optional_std_basic_string_char__std_char_traits_char___std_allocator_char___::constructor_6_2(fromview, RvalueRef::bind(temporary!(__tmp_47,   { temporary!(__tmp_48 = CxxAllocator::zero_init() ); basic_string_construct_149 ( &raw mut __tmp_47 , LvalueRef ::bind ( & ( * ((std_optional_std_basic_string_view_char__std_char_traits_char___ :: operator_deref_25 ( LvalueRef::bind(&raw mut sv ) , ) ).as_ptr() as *mut std_basic_string_view_char__std_char_traits_char__ ) ) ) , LvalueRef ::bind ( & mut __tmp_48 ) , ) }   ) )) ;
            } else {
                std_optional_std_basic_string_char__std_char_traits_char___std_allocator_char___::constructor_2(fromview,  *std::cell::LazyCell::force_mut(&mut *&raw mut nullopt_33)  ) ;
            }
        }
    );
    {
        match (match (match (match (match ({
            ( *libcc2rs::cout_unsafe()  ).put_str(&string_bytes( &( * ((std_optional_std_basic_string_char__std_char_traits_char___std_allocator_char___ :: operator_deref_25 ( LvalueRef::bind(&raw mut s ) , ) ).as_ptr() as *mut Vec<libc::c_char> ) )  ));
            &raw mut (*libcc2rs::cout_unsafe())
        } as *mut Stream,)
        {
            (__tmp_53,) => {
                (  * __tmp_53   ).put_str(&string_bytes( &( * ((std_optional_std_basic_string_char__std_char_traits_char___std_allocator_char___ :: operator_deref_25 ( LvalueRef::bind(&raw mut t ) , ) ).as_ptr() as *mut Vec<libc::c_char> ) )  ));
                &raw mut (*__tmp_53)
            }
        } as *mut Stream,)
        {
            (__tmp_52,) => {
                (  * __tmp_52   ).put_str(&string_bytes( &( * ((std_optional_std_basic_string_char__std_char_traits_char___std_allocator_char___ :: operator_deref_25 ( LvalueRef::bind(&raw mut u ) , ) ).as_ptr() as *mut Vec<libc::c_char> ) )  ));
                &raw mut (*__tmp_52)
            }
        } as *mut Stream,)
        {
            (__tmp_51,) => {
                (  * __tmp_51   ).put_str(&string_bytes( &( * ((std_optional_std_basic_string_char__std_char_traits_char___std_allocator_char___ :: operator_deref_25 ( LvalueRef::bind(&raw mut fromview ) , ) ).as_ptr() as *mut Vec<libc::c_char> ) )  ));
                &raw mut (*__tmp_51)
            }
        } as *mut Stream,)
        {
            (__tmp_50,) => {
                (  * __tmp_50   ).put(     { let _a: *const std_optional_std_basic_string_char__std_char_traits_char___std_allocator_char___  = & s ; operator_eq_127 ( LvalueRef ::bind ( _a ) , & std::mem::transmute(*b"there\0") , ) }      );
                &raw mut (*__tmp_50)
            }
        } as *mut Stream,)
        {
            (__tmp_49,) => {
                (  * __tmp_49   ).put(   (  (  * ( std_optional_std_basic_string_char__std_char_traits_char___std_allocator_char___ :: operator_arrow_23 ( LvalueRef::bind(&raw mut s ) , ) ) .cast_const()   ).len() - 1  ) as u64    );
            }
        };
        {
            (*libcc2rs::cout_unsafe()).put('\n' as libc::c_char);
        }
    };
    object!(ob, std_optional_bool_::constructor_7_1(LvalueRef::bind(&a)));
    {
        {
            let mut __tmp_54 = {
                *((std_optional_bool_::operator_deref_25(LvalueRef::bind(&raw mut ob))).as_ptr()
                    as *mut bool)
            };
            (*libcc2rs::cout_unsafe()).put(__tmp_54);
        };
        {
            (*libcc2rs::cout_unsafe()).put('\n' as libc::c_char);
        }
    };
    object!(fo, FromOptional::constructor_1(LvalueRef::bind(&a)));
    object!(
        of,
        std_optional_FromOptional_::constructor_6_1(LvalueRef::bind(&mut b))
    );
    {
        match (match ({
            (*libcc2rs::cout_unsafe()).put(fo.some);
            &raw mut (*libcc2rs::cout_unsafe())
        } as *mut Stream,)
        {
            (__tmp_56,) => {
                (*__tmp_56).put(std_optional_FromOptional_::has_value(LvalueRef::bind(
                    &raw const of,
                )));
                &raw mut (*__tmp_56)
            }
        } as *mut Stream,)
        {
            (__tmp_55,) => {
                (*__tmp_55).put(
                    (*std_optional_FromOptional_::operator_arrow_23(LvalueRef::bind(&raw mut of)))
                        .some,
                );
            }
        };
        {
            (*libcc2rs::cout_unsafe()).put('\n' as libc::c_char);
        }
    };
    {
        object!(l, std_optional_Loud_, |l| {
            temporary!(__tmp_57: i32 = ZeroInitialization::zero_init());
            std_optional_Loud_::constructor_6_1(l, RvalueRef::bind(temporary!(__tmp_57 = 1)))
        });
        object!(k, std_optional_Loud_::constructor_4(LvalueRef::bind(&l)));
        assign!(k = RvalueRef(l));
        std_optional_Loud_::operator_assign_11(
            LvalueRef::bind(&raw mut l),
            *std::cell::LazyCell::force_mut(&mut *&raw mut nullopt_33),
        );
        assign!(l = k);
        {
            temporary!(__tmp_60: Loud = ZeroInitialization::zero_init());
            match ({
                let mut __tmp_59 = {
                    {
                        let _a: *const std_optional_Loud_ = &l;
                        operator_eq_125(LvalueRef::bind(_a), LvalueRef::bind(&k))
                    }
                };
                {
                    (*libcc2rs::cout_unsafe()).put(__tmp_59);
                    &raw mut (*libcc2rs::cout_unsafe())
                }
            } as *mut Stream,)
            {
                (__tmp_58,) => {
                    (*__tmp_58).put({
                        let _a: *const std_optional_Loud_ = &l;
                        temporary!(__tmp_60, Loud::constructor_1(&raw mut __tmp_60, 9));
                        operator_lt_130(LvalueRef::bind(_a), LvalueRef::bind(&mut __tmp_60))
                    });
                }
            }
        };
        {
            temporary!(__tmp_61: i32 = ZeroInitialization::zero_init());
            {
                temporary!(__tmp_61 = 7);
                std_optional_Loud_::emplace_18_int(
                    LvalueRef::bind(&raw mut l),
                    RvalueRef::bind(&mut __tmp_61),
                )
            }
        };
        swap_138(LvalueRef::bind(&mut l), LvalueRef::bind(&mut k));
        match ({
            let mut __tmp_63 =
                { (*std_optional_Loud_::operator_arrow_23(LvalueRef::bind(&raw mut l))).v };
            {
                (*libcc2rs::cout_unsafe()).put(__tmp_63);
                &raw mut (*libcc2rs::cout_unsafe())
            }
        } as *mut Stream,)
        {
            (__tmp_62,) => {
                (*__tmp_62)
                    .put((*std_optional_Loud_::operator_arrow_23(LvalueRef::bind(&raw mut k))).v);
            }
        };
        object!(
            w,
            Loud::constructor_3(RvalueRef::bind(
                &mut (*((std_optional_Loud_::operator_deref_26(RvalueRef::bind(&raw mut k),))
                    .as_ptr() as *mut Loud))
            ))
        );
        object!(
            x,
            Loud::constructor_3(RvalueRef::bind(
                (std_optional_Loud_::value_32(RvalueRef::bind(&raw mut l),)).as_ptr() as *mut Loud
            ))
        );
        object!(y, Loud, |y| {
            temporary!(__tmp_64: i32 = ZeroInitialization::zero_init());
            {
                temporary!(__tmp_64 = 4);
                std_optional_Loud_::value_or_34_int(
                    LvalueRef::bind(&raw const k),
                    y,
                    RvalueRef::bind(&mut __tmp_64),
                )
            }
        });
        {
            (*libcc2rs::cout_unsafe()).put('\n' as libc::c_char);
        };
    }
    {
        (*libcc2rs::cout_unsafe()).put('\n' as libc::c_char);
    };
    object!(
        v,
        CxxVector<std_optional_std_unique_ptr_int__std_default_delete_int___>,
        |v| Constructor::construct(v, ())
    );
    {
        let mut i: i32 = 0;
        'loop_: while (i) < (5) {
            'for_body: {
                {
                    temporary!(__tmp_66: std_unique_ptr_int__std_default_delete_int__ = ZeroInitialization::zero_init());
                    temporary!(__tmp_65: std_optional_std_unique_ptr_int__std_default_delete_int___ = ZeroInitialization::zero_init());
                    CxxVector::push_back((& mut v ).bind_lvalue(), (temporary!(__tmp_65, std_optional_std_unique_ptr_int__std_default_delete_int___::constructor_6_1(&raw mut __tmp_65, RvalueRef::bind(temporary!(__tmp_66, make_unique_14 ( &raw mut __tmp_66 , LvalueRef ::bind ( & mut i ) , ) ) )) )).bind_rvalue())
                };
            }
            i.prefix_inc();
        }
    }
    &mut *CxxVector::emplace_back((&mut v).bind_lvalue(), ());
    let mut sum: i32 = 0;
    {
        let mut __begin1: RandomAccessIterator<
            std_optional_std_unique_ptr_int__std_default_delete_int___,
        > = (v).begin();
        let mut __end1: RandomAccessIterator<
            std_optional_std_unique_ptr_int__std_default_delete_int___,
        > = (v).end();
        'loop_: for _ in Iterator::new(
            (&mut __begin1).bind_lvalue(),
            (&mut __end1).bind_lvalue_const(),
        ) {
            let e: *mut std_optional_std_unique_ptr_int__std_default_delete_int___ =
                &mut (*((Indirection::indirection((&mut __begin1).bind_lvalue_const())).as_ptr()
                    as *mut std_optional_std_unique_ptr_int__std_default_delete_int___));
            sum += if std_optional_std_unique_ptr_int__std_default_delete_int___::to_bool(
                LvalueRef::bind(&raw const (*e)),
            ) {
                * ((std_unique_ptr_int__std_default_delete_int__ :: operator_deref ( LvalueRef::bind(&raw const ( * ((std_optional_std_unique_ptr_int__std_default_delete_int___ :: operator_deref_25 ( LvalueRef::bind(&raw mut ( * e ) ) , ) ).as_ptr() as *mut std_unique_ptr_int__std_default_delete_int__ ) ) ) , ) ).as_ptr() as *mut i32 )
            } else {
                100
            };
        }
    }
    {
        {
            (*libcc2rs::cout_unsafe()).put(sum);
        };
        {
            (*libcc2rs::cout_unsafe()).put('\n' as libc::c_char);
        }
    };
    const _: () = assert!(
        true,
        "!std::is_copy_constructible_v<std::optional<std::unique_ptr<int>>>"
    );;
    const _: () = assert!(
        true,
        "std::is_copy_constructible_v<std::optional<std::string>>"
    );;
    const _: () = assert!(
        true,
        "!conv<std::optional<std::string>, std::optional<int>>"
    );;
    const _: () = assert!(
        true,
        "!std::is_constructible_v<std::optional<int>, std::string>"
    );;
    const _: () = assert!(
        true,
        "std::is_nothrow_move_constructible_v<std::optional<std::string>>"
    );;
    const _: () = assert!(true, "std::three_way_comparable<std::optional<int>>");;
    object!(h,  std_unordered_set_std_optional_int___std_hash_std_optional_int____std_equal_to_std_optional_int____std_allocator_std_optional_int___  , |h| { temporary!(__tmp_68: [ std_optional_int_ ; 4] = ZeroInitialization::zero_init());temporary!(__tmp_67: CxxInitializerList<std_optional_int_> = ZeroInitialization::zero_init());temporary!(__tmp_69: std_hash_std_optional_int__ = ZeroInitialization::zero_init());temporary!(__tmp_70: std_equal_to_std_optional_int__ = ZeroInitialization::zero_init());temporary!(__tmp_71: CxxAllocator<std_optional_int_> = ZeroInitialization::zero_init());std_unordered_set_std_optional_int___std_hash_std_optional_int____std_equal_to_std_optional_int____std_allocator_std_optional_int___::constructor_13(h, ParameterObject::bind(temporary!(__tmp_67 = CxxInitializerList::new(  temporary!(__tmp_68 = [ a , b , c , a , ] )  as *const std_optional_int_   , 4) )) , 0_usize , LvalueRef::bind(temporary!(__tmp_69 = <std_hash_std_optional_int__ >::default() ) ), LvalueRef::bind(temporary!(__tmp_70 = <std_equal_to_std_optional_int__ >::default() ) ), LvalueRef::bind(temporary!(__tmp_71 = CxxAllocator::zero_init() ) ))  });
    {
        temporary!(__tmp_75: std_optional_int_ = ZeroInitialization::zero_init());
        temporary!(__tmp_76: std_hash_std_optional_int__ = ZeroInitialization::zero_init());
        temporary!(__tmp_77: std_hash_int_ = ZeroInitialization::zero_init());
        {
            match (match ({
                let mut __tmp_74 = {
                    std___cpp2rust_hash_table_std_optional_int___std_optional_int___std___cpp2rust_key_of_set_std_optional_int____std_hash_std_optional_int____std_equal_to_std_optional_int____std_allocator_std_optional_int____true_::size ( LvalueRef::bind(&raw const h . __base ) , ) as u64
                };
                {
                    (*libcc2rs::cout_unsafe()).put(__tmp_74);
                    &raw mut (*libcc2rs::cout_unsafe())
                }
            } as *mut Stream,)
            {
                (__tmp_73,) => {
                    (  * __tmp_73   ).put(   ( { let __object = &raw const h . __base ; temporary!(__tmp_75, std_optional_int_::constructor_2(&raw mut __tmp_75,  *std::cell::LazyCell::force_mut(&mut *&raw mut nullopt_33)  ) ); std___cpp2rust_hash_table_std_optional_int___std_optional_int___std___cpp2rust_key_of_set_std_optional_int____std_hash_std_optional_int____std_equal_to_std_optional_int____std_allocator_std_optional_int____true_::count ( LvalueRef::bind(__object) , LvalueRef ::bind ( & mut __tmp_75 ) , ) } ) as u64    );
                    &raw mut (*__tmp_73)
                }
            } as *mut Stream,)
            {
                (__tmp_72,) => {
                    (*__tmp_72).put(
                        (std_cpp2rust_optional_hash_int__void_::operator_call(
                            LvalueRef::bind(
                                &(*(&raw const (*(temporary!(
                                    __tmp_76 = <std_hash_std_optional_int__>::default()
                                )))
                                .__base)
                                    .cast_mut()
                                    .cast::<std_cpp2rust_optional_hash_int__void_>()),
                            ),
                            LvalueRef::bind(&a),
                        )) == (std_hash_int_::operator_call(
                            LvalueRef::bind(
                                &(*(temporary!(__tmp_77 = <std_hash_int_>::default()))),
                            ),
                            3,
                        )),
                    );
                }
            };
            {
                (*libcc2rs::cout_unsafe()).put('\n' as libc::c_char);
            }
        }
    };
    match ::libcc2rs::catch::<()>(&["St19bad_optional_access"], || unsafe {
        {
            let mut __tmp_78 = {
                *((std_optional_int_::value_31(LvalueRef::bind(&raw mut b))).as_ptr() as *mut i32)
            };
            (*libcc2rs::cout_unsafe()).put(__tmp_78);
        };
        ::libcc2rs::Flow::Next
    }) {
        Ok(::libcc2rs::Flow::Next) => {}
        Err(__caught) => {
            if let Some(__thrown) =
                __caught.get::<*mut std_bad_optional_access>("St19bad_optional_access")
            {
                let e: *const std_bad_optional_access = __thrown;
                {
                    {
                        let mut __tmp_79 = {
                            std_bad_optional_access::what_virtual(LvalueRef::bind(&raw const (*e)))
                        };
                        (*libcc2rs::cout_unsafe()).put_c_str((__tmp_79) as *const libc::c_char);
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
    object!(
        mk,
        std_optional_std_vector_int__std_allocator_int___,
        |mk| {
            temporary!(__tmp_81: [ i32 ; 3] = ZeroInitialization::zero_init());
            temporary!(__tmp_80: CxxInitializerList<i32> = ZeroInitialization::zero_init());
            {
                temporary!(
                    __tmp_80 =
                        CxxInitializerList::new(temporary!(__tmp_81 = [1, 2, 3,]) as *const i32, 3)
                );
                make_optional_141(mk, ParameterObject::bind(&mut __tmp_80))
            }
        }
    );
    {
        temporary!(__tmp_86: i32 = ZeroInitialization::zero_init());
        temporary!(__tmp_85: std_optional_int_ = ZeroInitialization::zero_init());
        temporary!(__tmp_88: i32 = ZeroInitialization::zero_init());
        temporary!(__tmp_89: libc::c_char = ZeroInitialization::zero_init());
        temporary!(__tmp_87: std_optional_std_basic_string_char__std_char_traits_char___std_allocator_char___ = ZeroInitialization::zero_init());
        {
            match (match ({
                let mut __tmp_84 = {
                    ((*(std_optional_std_vector_int__std_allocator_int___::operator_arrow_23(
                        LvalueRef::bind(&raw mut mk),
                    ))
                    .cast_const())
                    .size()) as u64
                };
                {
                    (*libcc2rs::cout_unsafe()).put(__tmp_84);
                    &raw mut (*libcc2rs::cout_unsafe())
                }
            } as *mut Stream,)
            {
                (__tmp_83,) => {
                    (*__tmp_83).put(
                        *((std_optional_int_::value_32(RvalueRef::bind(
                            &mut (*(temporary!(
                                __tmp_85 = {
                                    temporary!(__tmp_86 = 5);
                                    make_optional_139(RvalueRef::bind(&mut __tmp_86))
                                }
                            ))),
                        )))
                        .as_ptr() as *mut i32),
                    );
                    &raw mut (*__tmp_83)
                }
            } as *mut Stream,)
            {
                (__tmp_82,) => {
                    (  * __tmp_82   ).put_str(&string_bytes( &( * ((std_optional_std_basic_string_char__std_char_traits_char___std_allocator_char___::value_32 ( RvalueRef::bind(&mut ( * (temporary!(__tmp_87,   { temporary!(__tmp_88 = 2 ); temporary!(__tmp_89 =   'z' as libc::c_char   ); make_optional_140 ( &raw mut __tmp_87 , RvalueRef ::bind ( & mut __tmp_88 ) , RvalueRef ::bind ( & mut __tmp_89 ) , ) }   ) ) ) ) , ) ).as_ptr() as *mut Vec<libc::c_char> ) )  ));
                }
            };
            {
                (*libcc2rs::cout_unsafe()).put('\n' as libc::c_char);
            }
        }
    };
    0
}
pub unsafe fn raw_address_150(object: LvalueRef<i64>) -> *mut ::libc::c_void {
    let object = object.as_ptr() as *mut i64;
    return ((object) as *const ::libc::c_void).cast_mut();
}
pub unsafe fn raw_address_151(object: LvalueRef<std_optional_int_>) -> *mut ::libc::c_void {
    let object = object.as_ptr() as *mut std_optional_int_;
    return ((object) as *const ::libc::c_void).cast_mut();
}
pub unsafe fn raw_address_152(object: LvalueRef<Vec<libc::c_char>>) -> *mut ::libc::c_void {
    let object = object.as_ptr() as *mut Vec<libc::c_char>;
    return ((object) as *const ::libc::c_void).cast_mut();
}
pub unsafe fn raw_address_153(object: LvalueRef<bool>) -> *mut ::libc::c_void {
    let object = object.as_ptr() as *mut bool;
    return ((object) as *const ::libc::c_void).cast_mut();
}
pub unsafe fn raw_address_154(object: LvalueRef<Loud>) -> *mut ::libc::c_void {
    let object = object.as_ptr() as *mut Loud;
    return ((object) as *const ::libc::c_void).cast_mut();
}
pub unsafe fn raw_address_155(
    object: LvalueRef<std_unique_ptr_int__std_default_delete_int__>,
) -> *mut ::libc::c_void {
    let object = object.as_ptr() as *mut std_unique_ptr_int__std_default_delete_int__;
    return ((object) as *const ::libc::c_void).cast_mut();
}
pub unsafe fn construct_at_16(mut location: *mut i64, args: LvalueRef<Const<i32>>) -> *mut i64 {
    let args = args.as_ptr() as *const i32;
    {
        return {
            let __p: *mut i64 = (raw_address_150(LvalueRef::bind(&mut (*location)))).cast();
            (__p).write((*args) as i64);
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn construct_at_18(
    mut location: *mut std_optional_int_,
    args: LvalueRef<std_optional_int_>,
) -> *mut std_optional_int_ {
    let args = args.as_ptr() as *mut std_optional_int_;
    {
        return {
            let __p: *mut std_optional_int_ =
                (raw_address_151(LvalueRef::bind(&mut (*location)))).cast();
            (__p).write(*args);
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn construct_at_20(mut location: *mut std_optional_int_) -> *mut std_optional_int_ {
    {
        return {
            let __p: *mut std_optional_int_ =
                (raw_address_151(LvalueRef::bind(&mut (*location)))).cast();
            std_optional_int_::constructor_1(__p);
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn construct_at_22(
    mut location: *mut Vec<libc::c_char>,
    args: *const [libc::c_char; 6],
) -> *mut Vec<libc::c_char> {
    {
        return {
            let __p: *mut Vec<libc::c_char> =
                (raw_address_152(LvalueRef::bind(&mut (*location)))).cast();
            (__p).write({
                let mut __tmp_90 = { (*args).as_ptr() };
                std::slice::from_raw_parts(
                    __tmp_90,
                    (0..).take_while(|&i| *(__tmp_90).add(i) != 0).count() + 1,
                )
                .to_vec()
            });
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn construct_at_24(mut location: *mut bool, args: LvalueRef<Const<i32>>) -> *mut bool {
    let args = args.as_ptr() as *const i32;
    {
        return {
            let __p: *mut bool = (raw_address_153(LvalueRef::bind(&mut (*location)))).cast();
            (__p).write((*args) != 0);
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn construct_at_26(mut location: *mut Loud, args: LvalueRef<Const<Loud>>) -> *mut Loud {
    let args = args.as_ptr() as *const Loud;
    {
        return {
            let __p: *mut Loud = (raw_address_154(LvalueRef::bind(&mut (*location)))).cast();
            Loud::constructor_2(__p, LvalueRef::bind(args));
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn construct_at_28(mut location: *mut Loud, args: RvalueRef<Loud>) -> *mut Loud {
    let args = args.as_ptr() as *mut Loud;
    {
        return {
            let __p: *mut Loud = (raw_address_154(LvalueRef::bind(&mut (*location)))).cast();
            Loud::constructor_3(__p, RvalueRef::bind(args));
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn construct_at_30(mut location: *mut Loud, args: RvalueRef<i32>) -> *mut Loud {
    let args = args.as_ptr() as *mut i32;
    {
        return {
            let __p: *mut Loud = (raw_address_154(LvalueRef::bind(&mut (*location)))).cast();
            Loud::constructor_1(__p, *args);
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn construct_at_32(
    mut location: *mut std_unique_ptr_int__std_default_delete_int__,
    args: RvalueRef<std_unique_ptr_int__std_default_delete_int__>,
) -> *mut std_unique_ptr_int__std_default_delete_int__ {
    let args = args.as_ptr() as *mut std_unique_ptr_int__std_default_delete_int__;
    {
        return {
            let __p: *mut std_unique_ptr_int__std_default_delete_int__ =
                (raw_address_155(LvalueRef::bind(&mut (*location)))).cast();
            std_unique_ptr_int__std_default_delete_int__::constructor_6(__p, RvalueRef::bind(args));
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn throwing_allocator_allocate_156(
    self_: LvalueRef<CxxAllocator<std_optional_std_unique_ptr_int__std_default_delete_int___>>,
    mut n: usize,
) -> *mut std_optional_std_unique_ptr_int__std_default_delete_int___ {
    let self_ = self_.as_ptr()
        as *mut CxxAllocator<std_optional_std_unique_ptr_int__std_default_delete_int___>;
    if (n)
        > ((9223372036854775807_usize as u64).wrapping_div(::std::mem::size_of::<
            std_optional_std_unique_ptr_int__std_default_delete_int___,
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
            std_optional_std_unique_ptr_int__std_default_delete_int___,
        >() as u64) as usize)
    {
        throwing___throw_bad_alloc_157();
    }
    return <CxxAllocator<std_optional_std_unique_ptr_int__std_default_delete_int___ > as Cpp17Allocator>::allocate((self_ ).bind_lvalue(),  n  ) ;
}
pub unsafe fn throwing_allocator_allocate_158(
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
        throwing___throw_bad_alloc_157();
    }
    return <CxxAllocator<i32> as Cpp17Allocator>::allocate((self_).bind_lvalue(), n);
}
pub unsafe fn throwing___throw_length_error_159(mut what: *const libc::c_char) {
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
pub unsafe fn throwing___throw_out_of_range_160(mut what: *const libc::c_char) {
    ::libcc2rs::throw_unsafe(
        {
            let __p: *mut std_out_of_range = Box::leak(Box::new(<std_out_of_range>::zero_init()));
            std_out_of_range::constructor_2(__p, what);
            __p
        },
        "std::out_of_range",
        [
            ("St12out_of_range", |__p| Box::new(__p)),
            ("St11logic_error", |__p| {
                Box::new(base_ptr!(__p, __base) as *mut std_logic_error)
            }),
            ("St9exception", |__p| {
                Box::new(base_ptr!(__p, __base.__base) as *mut std_exception)
            }),
        ],
    );
}
pub unsafe fn throwing___throw_bad_alloc_157() {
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
pub unsafe fn throwing___throw_bad_array_new_length_161() {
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
pub unsafe fn checked_array_size_146(mut n: usize) -> usize {
    if (n)
        > (((-1_i32 as usize) as u64)
            .wrapping_div(::std::mem::size_of::<*mut std___cpp2rust_hash_link>() as u64)
            as usize)
    {
        throwing___throw_bad_array_new_length_161();
    }
    if (((n as u64).wrapping_mul(::std::mem::size_of::<*mut std___cpp2rust_hash_link>() as u64))
        >> (47))
        != (0_u64)
    {
        throwing___throw_bad_alloc_157();
    }
    return n;
}
pub unsafe fn throwing___throw_bad_optional_access_37() {
    ::libcc2rs::throw_unsafe(
        {
            let __p: *mut std_bad_optional_access =
                Box::leak(Box::new(<std_bad_optional_access>::zero_init()));
            std_bad_optional_access::constructor_1(__p);
            __p
        },
        "std::bad_optional_access",
        [
            ("St19bad_optional_access", |__p| Box::new(__p)),
            ("St9exception", |__p| {
                Box::new(base_ptr!(__p, __base) as *mut std_exception)
            }),
        ],
    );
}
pub unsafe fn basic_string_construct_124(
    __return: *mut Vec<libc::c_char>,
    list: ParameterObject<CxxInitializerList<libc::c_char>>,
    _a1: LvalueRef<Const<CxxAllocator<libc::c_char>>>,
) {
    let list = list.as_ptr() as *mut CxxInitializerList<libc::c_char>;
    let _a1 = _a1.as_ptr() as *const CxxAllocator<libc::c_char>;
    __return.write(
        std::slice::from_raw_parts((*list).begin(), (*list).size())
            .to_vec()
            .iter()
            .copied()
            .chain(std::iter::once(0))
            .collect::<Vec<_>>(),
    );
    return;
}
pub unsafe fn basic_string_construct_149(
    __return: *mut Vec<libc::c_char>,
    view: LvalueRef<Const<std_basic_string_view_char__std_char_traits_char__>>,
    _a1: LvalueRef<Const<CxxAllocator<libc::c_char>>>,
) {
    let view = view.as_ptr() as *const std_basic_string_view_char__std_char_traits_char__;
    let _a1 = _a1.as_ptr() as *const CxxAllocator<libc::c_char>;
    __return.write(
        std::slice::from_raw_parts(
            std_basic_string_view_char__std_char_traits_char__::data(LvalueRef::bind(
                &raw const (*view),
            )),
            std_basic_string_view_char__std_char_traits_char__::size(LvalueRef::bind(
                &raw const (*view),
            )),
        )
        .to_vec()
        .iter()
        .copied()
        .chain(std::iter::once(0))
        .collect::<Vec<_>>(),
    );
    return;
}
pub unsafe fn char_traits_eq_12(
    a: LvalueRef<Const<libc::c_char>>,
    b: LvalueRef<Const<libc::c_char>>,
) -> bool {
    let a = a.as_ptr() as *const libc::c_char;
    let b = b.as_ptr() as *const libc::c_char;
    return ((*a) as i32) == ((*b) as i32);
}
pub unsafe fn check_memory_of_string_162(mut n: usize) {
    if (n)
        > ((((1_usize) << (47)) as u64).wrapping_div(::std::mem::size_of::<libc::c_char>() as u64)
            as usize)
    {
        throwing___throw_bad_alloc_157();
    }
}
pub unsafe fn throwing_basic_string_construct_123(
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
        throwing___throw_length_error_159(c"basic_string::_M_create".as_ptr());
    }
    check_memory_of_string_162(n);
    __return.write(
        vec![c; (n) as usize]
            .iter()
            .cloned()
            .chain(std::iter::once(0))
            .collect::<Vec<_>>(),
    );
    return;
}
pub struct OrphanRuleMarker;
impl Cpp17EmplaceConstructible<CxxAllocator<Self>, (), OrphanRuleMarker>
    for std_optional_std_unique_ptr_int__std_default_delete_int___
{
    unsafe fn emplace_construct(a: LvalueRef<CxxAllocator<Self>>, p: *mut Self, __args: ()) {
        let () = __args;
        let a = a.as_ptr() as *mut CxxAllocator<Self>;
        &({
            let __p: *mut Self = (p as *mut ::libc::c_void).cast();
            std_optional_std_unique_ptr_int__std_default_delete_int___::constructor_1(__p);
            __p
        });
    }
}
impl Constructor<(RvalueRef<Self>,)> for Loud {
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_ptr() as *mut Self;
        Loud::constructor_3(__return, RvalueRef::bind(args));
    }
}
impl Swappable for std___cpp2rust_hash_iterator_std_optional_int___true_ {
    unsafe fn swap(t: LvalueRef<Self>, u: LvalueRef<Self>) {
        let t = t.as_ptr() as *mut Self;
        let u = u.as_ptr() as *mut Self;
        swap((t).bind_lvalue(), (u).bind_lvalue());
    }
}
impl Indirection<LvalueRef<Const<Self>>> for std___cpp2rust_hash_iterator_std_optional_int___true_ {
    type IndirectionResult = LvalueRef<Const<std_optional_int_>>;
    unsafe fn indirection(a: LvalueRef<Const<Self>>) -> LvalueRef<Const<std_optional_int_>> {
        let a = a.as_ptr() as *const Self;
        LvalueRef::bind(
            &(*((Self::operator_deref(LvalueRef::bind(&raw const (*a)))).as_ptr()
                as *const std_optional_int_)),
        )
    }
}
impl PrefixIncrement<LvalueRef<Self>> for std___cpp2rust_hash_iterator_std_optional_int___true_ {
    type PrefixIncrementResult = LvalueRef<Self>;
    unsafe fn prefix_increment(a: LvalueRef<Self>) -> LvalueRef<Self> {
        let a = a.as_ptr() as *mut Self;
        LvalueRef::bind(
            &mut (*((Self::operator_inc_6(LvalueRef::bind(&raw mut (*a)))).as_ptr() as *mut Self)),
        )
    }
}
impl PostfixIncrement<LvalueRef<Self>> for std___cpp2rust_hash_iterator_std_optional_int___true_ {
    type PostfixIncrementResult = Self;
    unsafe fn postfix_increment(__return: *mut Self, a: LvalueRef<Self>) {
        let a = a.as_ptr() as *mut Self;
        __return.write(Self::operator_post_inc_7(LvalueRef::bind(&raw mut (*a)), 0));
    }
}
impl Constructor<(RvalueRef<Self>,)> for std_hash_std_optional_int__ {
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_ptr() as *mut Self;
        __return.write(*args);
    }
}
impl Constructor<(RvalueRef<Self>,)> for std_equal_to_std_optional_int__ {
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_ptr() as *mut Self;
        __return.write(*args);
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)>
    for std___cpp2rust_hash_iterator_std_optional_int___true_
{
    unsafe fn construct(__return: *mut Self, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.as_ptr() as *const Self;
        __return.write(*args);
    }
}
impl Constructor<(RvalueRef<Self>,)>
    for std_optional_std_unique_ptr_int__std_default_delete_int___
{
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_ptr() as *mut Self;
        std_optional_std_unique_ptr_int__std_default_delete_int___::constructor_5(
            __return,
            RvalueRef::bind(args),
        );
    }
}
impl Constructor<(RvalueRef<Self>,)> for std___cpp2rust_hash_iterator_std_optional_int___true_ {
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_ptr() as *mut Self;
        __return.write(*args);
    }
}
impl CopyAssignable
    for std_optional_std_basic_string_char__std_char_traits_char___std_allocator_char___
{
    unsafe fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        unreachable!(
            "std_optional_std_basic_string_char__std_char_traits_char___std_allocator_char___::copy_assign is never defined"
        )
    }
}
impl MoveAssignable
    for std_optional_std_basic_string_char__std_char_traits_char___std_allocator_char___
{
    unsafe fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!(
            "std_optional_std_basic_string_char__std_char_traits_char___std_allocator_char___::move_assign is never defined"
        )
    }
}
impl MoveAssignable for std_optional_std_unique_ptr_int__std_default_delete_int___ {
    unsafe fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!(
            "std_optional_std_unique_ptr_int__std_default_delete_int___::move_assign is never defined"
        )
    }
}
impl CopyAssignable for std_optional_std_vector_int__std_allocator_int___ {
    unsafe fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        unreachable!(
            "std_optional_std_vector_int__std_allocator_int___::copy_assign is never defined"
        )
    }
}
impl MoveAssignable for std_optional_std_vector_int__std_allocator_int___ {
    unsafe fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!(
            "std_optional_std_vector_int__std_allocator_int___::move_assign is never defined"
        )
    }
}
impl MoveAssignable for std_unique_ptr_int__std_default_delete_int__ {
    unsafe fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!("std_unique_ptr_int__std_default_delete_int__::move_assign is never defined")
    }
}
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const in_place_1);
    std::cell::LazyCell::force(&*&raw const nullopt_33);
    std::cell::LazyCell::force(&*&raw const trivial__35);
    std::cell::LazyCell::force(&*&raw const trivial__39);
    std::cell::LazyCell::force(&*&raw const trivial__42);
    std::cell::LazyCell::force(&*&raw const trivial__45);
    std::cell::LazyCell::force(&*&raw const trivial__48);
    std::cell::LazyCell::force(&*&raw const trivial__51);
    std::cell::LazyCell::force(&*&raw const trivial__54);
    std::cell::LazyCell::force(&*&raw const trivial__57);
    std::cell::LazyCell::force(&*&raw const trivial__60);
    std::cell::LazyCell::force(&*&raw const trivial__63);
    std::cell::LazyCell::force(&*&raw const trivial__66);
    std::cell::LazyCell::force(&*&raw const cpp2rust_is_trivial_optional_36);
    std::cell::LazyCell::force(&*&raw const cpp2rust_is_trivial_optional_40);
    std::cell::LazyCell::force(&*&raw const cpp2rust_is_trivial_optional_43);
    std::cell::LazyCell::force(&*&raw const cpp2rust_is_trivial_optional_46);
    std::cell::LazyCell::force(&*&raw const cpp2rust_is_trivial_optional_49);
    std::cell::LazyCell::force(&*&raw const cpp2rust_is_trivial_optional_52);
    std::cell::LazyCell::force(&*&raw const cpp2rust_is_trivial_optional_55);
    std::cell::LazyCell::force(&*&raw const cpp2rust_is_trivial_optional_58);
    std::cell::LazyCell::force(&*&raw const cpp2rust_is_trivial_optional_61);
    std::cell::LazyCell::force(&*&raw const cpp2rust_is_trivial_optional_64);
    std::cell::LazyCell::force(&*&raw const cpp2rust_is_trivial_optional_67);
    std::cell::LazyCell::force(&*&raw const conv_147);
}
