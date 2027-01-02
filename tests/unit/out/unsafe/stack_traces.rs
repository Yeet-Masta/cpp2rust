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
#[derive(Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_reverse_iterator___gnu_cxx___normal_iterator_const_std_stacktrace_entry_ptr__std_vector_std_stacktrace_entry__std_allocator_std_stacktrace_entry____
{
    base_: RandomAccessIterator<std_stacktrace_entry>,
}
impl std_reverse_iterator___gnu_cxx___normal_iterator_const_std_stacktrace_entry_ptr__std_vector_std_stacktrace_entry__std_allocator_std_stacktrace_entry____ { }
impl IteratorTraits for std_reverse_iterator___gnu_cxx___normal_iterator_const_std_stacktrace_entry_ptr__std_vector_std_stacktrace_entry__std_allocator_std_stacktrace_entry____ { type DifferenceType = i64 ; type ValueType = std_stacktrace_entry ; type Pointer = *const std_stacktrace_entry ; type Reference = LvalueRef<Const<std_stacktrace_entry >>; type IteratorCategory = RandomAccessIteratorTag ; }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___cpp2rust_using_allocator_std_stacktrace_entry_ {
    __empty: EmptyObject,
}
impl std___cpp2rust_using_allocator_std_stacktrace_entry_ {
    pub unsafe fn make_1_class_std_pmr_polymorphic_allocator_class_std_stacktrace_entry__const_class_std_stacktrace_entry_ref(
        allocator: LvalueRef<Const<std_pmr_polymorphic_allocator_std_stacktrace_entry_>>,
        args: LvalueRef<Const<std_stacktrace_entry>>,
    ) -> std_stacktrace_entry {
        let allocator =
            allocator.as_ptr() as *const std_pmr_polymorphic_allocator_std_stacktrace_entry_;
        let args = args.as_ptr() as *const std_stacktrace_entry;
        {
            return *args;
        }
        panic!("ub: non-void function does not return a value")
    }
    pub unsafe fn make_1_class_std_pmr_polymorphic_allocator_class_std_stacktrace_entry__class_std_stacktrace_entry_ref(
        allocator: LvalueRef<Const<std_pmr_polymorphic_allocator_std_stacktrace_entry_>>,
        args: LvalueRef<std_stacktrace_entry>,
    ) -> std_stacktrace_entry {
        let allocator =
            allocator.as_ptr() as *const std_pmr_polymorphic_allocator_std_stacktrace_entry_;
        let args = args.as_ptr() as *mut std_stacktrace_entry;
        {
            return *args;
        }
        panic!("ub: non-void function does not return a value")
    }
    pub unsafe fn make_1_class_std_pmr_polymorphic_allocator_class_std_stacktrace_entry__class_std_stacktrace_entry(
        allocator: LvalueRef<Const<std_pmr_polymorphic_allocator_std_stacktrace_entry_>>,
        args: RvalueRef<std_stacktrace_entry>,
    ) -> std_stacktrace_entry {
        let allocator =
            allocator.as_ptr() as *const std_pmr_polymorphic_allocator_std_stacktrace_entry_;
        let args = args.as_ptr() as *mut std_stacktrace_entry;
        {
            return *args;
        }
        panic!("ub: non-void function does not return a value")
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_hash_std_basic_stacktrace_std_allocator_std_stacktrace_entry___ {
    __empty: EmptyObject,
}
impl std_hash_std_basic_stacktrace_std_allocator_std_stacktrace_entry___ {
    pub unsafe fn operator_call(
        this: LvalueRef<Const<Self>>,
        trace: LvalueRef<Const<std_basic_stacktrace_std_allocator_std_stacktrace_entry__>>,
    ) -> usize {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.as_ptr()
            as *const std_hash_std_basic_stacktrace_std_allocator_std_stacktrace_entry___;
        let trace =
            trace.as_ptr() as *const std_basic_stacktrace_std_allocator_std_stacktrace_entry__;
        let mut value: usize = std_basic_stacktrace_std_allocator_std_stacktrace_entry__::size(
            LvalueRef::bind(&raw const (*trace)),
        );
        {
            let mut i: usize = 0_usize;
            'loop_: while (i)
                < (std_basic_stacktrace_std_allocator_std_stacktrace_entry__::size(
                    LvalueRef::bind(&raw const (*trace)),
                ))
            {
                'for_body: {
                    value =   (   ( value ) . wrapping_mul ( 31_usize ) as u64   ) . wrapping_add (   std_stacktrace_entry::native_handle ( LvalueRef::bind(&raw const ( * ((std_basic_stacktrace_std_allocator_std_stacktrace_entry__ :: operator_index ( LvalueRef::bind(&raw const ( * trace ) ) , i , ) ).as_ptr() as *const std_stacktrace_entry ) ) ) , ) as u64   ) as usize   ;
                }
                i.prefix_inc();
            }
        }
        return value;
    }
}
pub type std_memory_order = i32;
pub const std_memory_order_relaxed: std_memory_order = 0;
pub const std_memory_order_consume: std_memory_order = 1;
pub const std_memory_order_acquire: std_memory_order = 2;
pub const std_memory_order_release: std_memory_order = 3;
pub const std_memory_order_acq_rel: std_memory_order = 4;
pub const std_memory_order_seq_cst: std_memory_order = 5;
pub static mut memory_order_seq_cst_0: std::cell::LazyCell<std_memory_order> =
    std::cell::LazyCell::new(|| unsafe { std_memory_order_seq_cst });
pub unsafe fn __cpp2rust_clear_padding_1(_a0: LvalueRef<*mut std_pmr_memory_resource>) {
    let _a0 = _a0.as_ptr() as *mut *mut std_pmr_memory_resource;
}
impl std___cpp2rust_atomic_scalar_std_pmr_memory_resource_ptr__std___cpp2rust_atomic_object_std_pmr_memory_resource_ptr__ { pub unsafe fn constructor_2_1(this: *mut Self, value: LvalueRef<*mut std_pmr_memory_resource >, ) { let value =  value.as_ptr() as *mut *mut std_pmr_memory_resource  ; std___cpp2rust_atomic_object_std_pmr_memory_resource_ptr_::constructor_2(&raw mut (*this).__base, LvalueRef::bind(value )) ;
} }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_atomic_scalar_std_pmr_memory_resource_ptr__std___cpp2rust_atomic_object_std_pmr_memory_resource_ptr__
{
    pub __base: std___cpp2rust_atomic_object_std_pmr_memory_resource_ptr_,
}
impl std___cpp2rust_atomic_scalar_std_pmr_memory_resource_ptr__std___cpp2rust_atomic_object_std_pmr_memory_resource_ptr__ { pub unsafe fn constructor_1(this: *mut Self, ) { this.write(<Self as Default>::default()); } pub unsafe fn load ( this: LvalueRef<Const<Self>> , mut _a0 : std_memory_order , ) -> *mut std_pmr_memory_resource { let this =  this.as_ptr() as *const std___cpp2rust_atomic_scalar_std_pmr_memory_resource_ptr__std___cpp2rust_atomic_object_std_pmr_memory_resource_ptr__  ; return ::libcc2rs::atomic_load_unsafe(std___cpp2rust_atomic_object_std_pmr_memory_resource_ptr_::__object ( LvalueRef::bind(&raw const ( * this ) . __base ) , ) ) ;
} pub unsafe fn exchange ( this: LvalueRef<Const<Self>> , mut value : *mut std_pmr_memory_resource , mut _a1 : std_memory_order , ) -> *mut std_pmr_memory_resource { let this =  this.as_ptr() as *const std___cpp2rust_atomic_scalar_std_pmr_memory_resource_ptr__std___cpp2rust_atomic_object_std_pmr_memory_resource_ptr__  ; return ::libcc2rs::atomic_exchange_unsafe(std___cpp2rust_atomic_object_std_pmr_memory_resource_ptr_::__object ( LvalueRef::bind(&raw const ( * this ) . __base ) , ) , value ) ;
} }
impl Default for std___cpp2rust_atomic_scalar_std_pmr_memory_resource_ptr__std___cpp2rust_atomic_object_std_pmr_memory_resource_ptr__ { fn default() -> Self { unsafe { std___cpp2rust_atomic_scalar_std_pmr_memory_resource_ptr__std___cpp2rust_atomic_object_std_pmr_memory_resource_ptr__ { __base : <std___cpp2rust_atomic_object_std_pmr_memory_resource_ptr_ >::default() , } } } }
impl std___cpp2rust_atomic_pointer_std_pmr_memory_resource_ptr__std___cpp2rust_atomic_object_std_pmr_memory_resource_ptr__ { pub unsafe fn constructor_2_1(this: *mut Self, value: LvalueRef<*mut std_pmr_memory_resource >, ) { let value =  value.as_ptr() as *mut *mut std_pmr_memory_resource  ; std___cpp2rust_atomic_scalar_std_pmr_memory_resource_ptr__std___cpp2rust_atomic_object_std_pmr_memory_resource_ptr__::constructor_2_1(&raw mut (*this).__base, LvalueRef::bind(value )) ;
} }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_atomic_pointer_std_pmr_memory_resource_ptr__std___cpp2rust_atomic_object_std_pmr_memory_resource_ptr__ { pub __base : std___cpp2rust_atomic_scalar_std_pmr_memory_resource_ptr__std___cpp2rust_atomic_object_std_pmr_memory_resource_ptr__ , }
impl std___cpp2rust_atomic_pointer_std_pmr_memory_resource_ptr__std___cpp2rust_atomic_object_std_pmr_memory_resource_ptr__ { pub unsafe fn constructor_1(this: *mut Self, ) { this.write(<Self as Default>::default()); } }
impl Default for std___cpp2rust_atomic_pointer_std_pmr_memory_resource_ptr__std___cpp2rust_atomic_object_std_pmr_memory_resource_ptr__ { fn default() -> Self { unsafe { std___cpp2rust_atomic_pointer_std_pmr_memory_resource_ptr__std___cpp2rust_atomic_object_std_pmr_memory_resource_ptr__ { __base : <std___cpp2rust_atomic_scalar_std_pmr_memory_resource_ptr__std___cpp2rust_atomic_object_std_pmr_memory_resource_ptr__ >::default() , } } } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_atomic_object_std_pmr_memory_resource_ptr_ {
    value_: *mut std_pmr_memory_resource,
}
impl std___cpp2rust_atomic_object_std_pmr_memory_resource_ptr_ {
    unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    unsafe fn constructor_2(this: *mut Self, value: LvalueRef<*mut std_pmr_memory_resource>) {
        let value = value.as_ptr() as *mut *mut std_pmr_memory_resource;
        (&raw mut (*this).value_).write(*value);
        {
            __cpp2rust_clear_padding_1(LvalueRef::bind(&mut (*this).value_));
        }
    }
    unsafe fn __object(this: LvalueRef<Const<Self>>) -> *mut *mut std_pmr_memory_resource {
        let this =
            this.as_ptr() as *const std___cpp2rust_atomic_object_std_pmr_memory_resource_ptr_;
        return &mut (*(&raw const (*this).value_).cast_mut()) as *mut *mut std_pmr_memory_resource;
    }
}
impl Default for std___cpp2rust_atomic_object_std_pmr_memory_resource_ptr_ {
    fn default() -> Self {
        unsafe {
            std___cpp2rust_atomic_object_std_pmr_memory_resource_ptr_ {
                value_: std::ptr::null_mut(),
            }
        }
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_three_way_comparable]
#[derive(Copy, Clone, CppRecord, Destructible, TriviallyDestructible)]
pub struct std_atomic_std_pmr_memory_resource_ptr_ { pub __base : std___cpp2rust_atomic_pointer_std_pmr_memory_resource_ptr__std___cpp2rust_atomic_object_std_pmr_memory_resource_ptr__ , }
impl std_atomic_std_pmr_memory_resource_ptr_ {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn constructor_2(this: *mut Self, mut value: *mut std_pmr_memory_resource) {
        std___cpp2rust_atomic_pointer_std_pmr_memory_resource_ptr__std___cpp2rust_atomic_object_std_pmr_memory_resource_ptr__::constructor_2_1(&raw mut (*this).__base, LvalueRef::bind(& mut value )) ;
    }
}
impl Default for std_atomic_std_pmr_memory_resource_ptr_ {
    fn default() -> Self {
        unsafe {
            std_atomic_std_pmr_memory_resource_ptr_ { __base : <std___cpp2rust_atomic_pointer_std_pmr_memory_resource_ptr__std___cpp2rust_atomic_object_std_pmr_memory_resource_ptr__ >::default() , }
        }
    }
}
#[repr(C)]
#[derive(TypeTraits, CppRecord, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
pub struct std_pmr_memory_resource {
    pub __vptr: VPtr<std_pmr_memory_resource_VTable>,
}
pub struct std_pmr_memory_resource_VTable {
    pub __type: TypeInfo,
    pub __cast: unsafe fn(*mut std_pmr_memory_resource, ::std::any::TypeId) -> *mut (),
    pub __delete: unsafe fn(*mut std_pmr_memory_resource),
    pub __destroy: unsafe fn(*mut std_pmr_memory_resource),
    pub do_allocate:
        unsafe fn(LvalueRef<std_pmr_memory_resource>, usize, usize) -> *mut ::libc::c_void,
    pub do_deallocate:
        unsafe fn(LvalueRef<std_pmr_memory_resource>, *mut ::libc::c_void, usize, usize),
    pub do_is_equal: unsafe fn(
        LvalueRef<Const<std_pmr_memory_resource>>,
        LvalueRef<Const<std_pmr_memory_resource>>,
    ) -> bool,
}
impl std_pmr_memory_resource {
    const __VTABLE_0: std_pmr_memory_resource_VTable = std_pmr_memory_resource_VTable {
        __type: TypeInfo::of::<std_pmr_memory_resource>(c"NSt3pmr15memory_resourceE"),
        __cast: |__this, __type| unsafe {
            let __p = __this;
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |_| pure_virtual_call(),
        __destroy: |_| pure_virtual_call(),
        do_allocate: |__this, __a0, __a1| pure_virtual_call(),
        do_deallocate: |__this, __a0, __a1, __a2| pure_virtual_call(),
        do_is_equal: |__this, __a0| pure_virtual_call(),
    };
    pub unsafe fn do_allocate_virtual(
        this: LvalueRef<std_pmr_memory_resource>,
        __a0: usize,
        __a1: usize,
    ) -> *mut ::libc::c_void {
        let __f = (*(this.as_ptr() as *mut std_pmr_memory_resource))
            .__vptr
            .get()
            .do_allocate;
        __f(this, __a0, __a1)
    }
    pub unsafe fn do_deallocate_virtual(
        this: LvalueRef<std_pmr_memory_resource>,
        __a0: *mut ::libc::c_void,
        __a1: usize,
        __a2: usize,
    ) {
        let __f = (*(this.as_ptr() as *mut std_pmr_memory_resource))
            .__vptr
            .get()
            .do_deallocate;
        __f(this, __a0, __a1, __a2)
    }
    pub unsafe fn do_is_equal_virtual(
        this: LvalueRef<Const<std_pmr_memory_resource>>,
        __a0: LvalueRef<Const<std_pmr_memory_resource>>,
    ) -> bool {
        let __f = (*(this.as_ptr() as *const std_pmr_memory_resource))
            .__vptr
            .get()
            .do_is_equal;
        __f(this, __a0)
    }
}
impl std_pmr_memory_resource {
    unsafe fn delete_virtual(__p: *mut std_pmr_memory_resource) {
        let __p = __p as *mut std_pmr_memory_resource;
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl std_pmr_memory_resource {
    unsafe fn destroy_virtual(this: LvalueRef<std_pmr_memory_resource>) {
        let __p = this.as_ptr() as *mut std_pmr_memory_resource;
        let __p = __p as *mut std_pmr_memory_resource;
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl std_pmr_memory_resource {
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).__vptr).write(VPtr::new(&std_pmr_memory_resource::__VTABLE_0));
    }
    pub unsafe fn constructor_2(this: *mut Self, _a0: LvalueRef<Const<std_pmr_memory_resource>>) {
        let _a0 = _a0.as_ptr() as *const std_pmr_memory_resource;
        (&raw mut (*this).__vptr).write(VPtr::new(&std_pmr_memory_resource::__VTABLE_0));
    }
    pub unsafe fn allocate(
        this: LvalueRef<Self>,
        mut bytes: usize,
        mut alignment: usize,
    ) -> *mut ::libc::c_void {
        let this = this.as_ptr() as *mut std_pmr_memory_resource;
        return std_pmr_memory_resource::do_allocate_virtual(
            LvalueRef::bind(this),
            bytes,
            alignment,
        );
    }
    pub unsafe fn deallocate(
        this: LvalueRef<Self>,
        mut memory: *mut ::libc::c_void,
        mut bytes: usize,
        mut alignment: usize,
    ) {
        let this = this.as_ptr() as *mut std_pmr_memory_resource;
        std_pmr_memory_resource::do_deallocate_virtual(
            LvalueRef::bind(this),
            memory,
            bytes,
            alignment,
        );
    }
    pub unsafe fn is_equal(
        this: LvalueRef<Const<Self>>,
        other: LvalueRef<Const<std_pmr_memory_resource>>,
    ) -> bool {
        let this = this.as_ptr() as *const std_pmr_memory_resource;
        let other = other.as_ptr() as *const std_pmr_memory_resource;
        return std_pmr_memory_resource::do_is_equal_virtual(
            LvalueRef::bind(this),
            LvalueRef::bind(other),
        );
    }
}
impl Destructible for std_pmr_memory_resource {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std_pmr_memory_resource;
        (&raw mut (*this).__vptr).write(VPtr::new(&std_pmr_memory_resource::__VTABLE_0));
    }
    unsafe fn delete_object(this: *mut Self) {
        Self::delete_virtual(this)
    }
}
pub unsafe fn operator_eq_4(
    a: LvalueRef<Const<std_pmr_memory_resource>>,
    b: LvalueRef<Const<std_pmr_memory_resource>>,
) -> bool {
    let a = a.as_ptr() as *const std_pmr_memory_resource;
    let b = b.as_ptr() as *const std_pmr_memory_resource;
    return ((a) == (b))
        || (std_pmr_memory_resource::is_equal(
            LvalueRef::bind(&raw const (*a)),
            LvalueRef::bind(b),
        ));
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[virtual_delete]
#[memberwise(copy_assign, move_assign)]
pub struct std_pmr___cpp2rust_new_delete_resource {
    pub __base: std_pmr_memory_resource,
}
impl std_pmr___cpp2rust_new_delete_resource {
    const __VTABLE_0: std_pmr_memory_resource_VTable = std_pmr_memory_resource_VTable {
        __type: TypeInfo::of::<std_pmr___cpp2rust_new_delete_resource>(
            c"NSt3pmr30__cpp2rust_new_delete_resourceE",
        ),
        __cast: |__this, __type| unsafe {
            let __p = derived_ptr!(__this, std_pmr___cpp2rust_new_delete_resource, __base)
                as *mut std_pmr___cpp2rust_new_delete_resource;
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<std_pmr___cpp2rust_new_delete_resource>() {
                return __p.cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |__this| unsafe {
            let __p = derived_ptr!(__this, std_pmr___cpp2rust_new_delete_resource, __base)
                as *mut std_pmr___cpp2rust_new_delete_resource;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
            ::std::mem::drop(Box::from_raw(__p));
        },
        __destroy: |__this| unsafe {
            let __p = derived_ptr!(__this, std_pmr___cpp2rust_new_delete_resource, __base)
                as *mut std_pmr___cpp2rust_new_delete_resource;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        do_allocate: |__this, __a0, __a1| unsafe {
            std_pmr___cpp2rust_new_delete_resource::do_allocate(
                LvalueRef::bind(derived_ptr!(
                    __this.as_ptr() as *mut std_pmr_memory_resource,
                    std_pmr___cpp2rust_new_delete_resource,
                    __base
                )
                    as *mut std_pmr___cpp2rust_new_delete_resource),
                __a0,
                __a1,
            )
        },
        do_deallocate: |__this, __a0, __a1, __a2| unsafe {
            std_pmr___cpp2rust_new_delete_resource::do_deallocate(
                LvalueRef::bind(derived_ptr!(
                    __this.as_ptr() as *mut std_pmr_memory_resource,
                    std_pmr___cpp2rust_new_delete_resource,
                    __base
                )
                    as *mut std_pmr___cpp2rust_new_delete_resource),
                __a0,
                __a1,
                __a2,
            )
        },
        do_is_equal: |__this, __a0| unsafe {
            std_pmr___cpp2rust_new_delete_resource::do_is_equal(
                LvalueRef::bind(derived_ptr!(
                    __this.as_ptr() as *const std_pmr_memory_resource,
                    std_pmr___cpp2rust_new_delete_resource,
                    __base
                )
                    as *const std_pmr___cpp2rust_new_delete_resource),
                __a0,
            )
        },
    };
    pub unsafe fn do_allocate_virtual(
        this: LvalueRef<std_pmr___cpp2rust_new_delete_resource>,
        __a0: usize,
        __a1: usize,
    ) -> *mut ::libc::c_void {
        std_pmr_memory_resource::do_allocate_virtual(
            LvalueRef::bind(base_ptr!(
                this.as_ptr() as *mut std_pmr___cpp2rust_new_delete_resource,
                __base
            ) as *mut std_pmr_memory_resource),
            __a0,
            __a1,
        )
    }
    pub unsafe fn do_deallocate_virtual(
        this: LvalueRef<std_pmr___cpp2rust_new_delete_resource>,
        __a0: *mut ::libc::c_void,
        __a1: usize,
        __a2: usize,
    ) {
        std_pmr_memory_resource::do_deallocate_virtual(
            LvalueRef::bind(base_ptr!(
                this.as_ptr() as *mut std_pmr___cpp2rust_new_delete_resource,
                __base
            ) as *mut std_pmr_memory_resource),
            __a0,
            __a1,
            __a2,
        )
    }
    pub unsafe fn do_is_equal_virtual(
        this: LvalueRef<Const<std_pmr___cpp2rust_new_delete_resource>>,
        __a0: LvalueRef<Const<std_pmr_memory_resource>>,
    ) -> bool {
        std_pmr_memory_resource::do_is_equal_virtual(
            LvalueRef::bind(base_ptr!(
                this.as_ptr() as *const std_pmr___cpp2rust_new_delete_resource,
                __base
            ) as *const std_pmr_memory_resource),
            __a0,
        )
    }
}
impl std_pmr___cpp2rust_new_delete_resource {
    unsafe fn delete_virtual(__p: *mut std_pmr___cpp2rust_new_delete_resource) {
        let __p = base_ptr!(__p, __base) as *mut std_pmr_memory_resource;
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl std_pmr___cpp2rust_new_delete_resource {
    unsafe fn destroy_virtual(this: LvalueRef<std_pmr___cpp2rust_new_delete_resource>) {
        let __p = this.as_ptr() as *mut std_pmr___cpp2rust_new_delete_resource;
        let __p = base_ptr!(__p, __base) as *mut std_pmr_memory_resource;
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl std_pmr___cpp2rust_new_delete_resource {
    unsafe fn do_allocate(
        this: LvalueRef<Self>,
        mut bytes: usize,
        mut alignment: usize,
    ) -> *mut ::libc::c_void {
        let this = this.as_ptr() as *mut std_pmr___cpp2rust_new_delete_resource;
        if (alignment) > (16_u64 as usize) {
            return c_aligned_malloc(bytes, (alignment) as usize);
        }
        return throwing_operator_New_5(bytes);
    }
    unsafe fn do_deallocate(
        this: LvalueRef<Self>,
        mut memory: *mut ::libc::c_void,
        mut _a1: usize,
        mut alignment: usize,
    ) {
        let this = this.as_ptr() as *mut std_pmr___cpp2rust_new_delete_resource;
        if (alignment) > (16_u64 as usize) {
            c_free(memory);
        } else {
            c_free(memory);
        }
    }
    unsafe fn do_is_equal(
        this: LvalueRef<Const<Self>>,
        other: LvalueRef<Const<std_pmr_memory_resource>>,
    ) -> bool {
        let this = this.as_ptr() as *const std_pmr___cpp2rust_new_delete_resource;
        let other = other.as_ptr() as *const std_pmr_memory_resource;
        return (&(*this).__base as *const std_pmr_memory_resource) == (other);
    }
    pub unsafe fn constructor_2(
        this: *mut Self,
        _a0: LvalueRef<Const<std_pmr___cpp2rust_new_delete_resource>>,
    ) {
        let _a0 = _a0.as_ptr() as *const std_pmr___cpp2rust_new_delete_resource;
        std_pmr_memory_resource::constructor_2(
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
            &std_pmr___cpp2rust_new_delete_resource::__VTABLE_0,
        ));
    }
    pub unsafe fn constructor_3(
        this: *mut Self,
        _a0: RvalueRef<std_pmr___cpp2rust_new_delete_resource>,
    ) {
        let _a0 = _a0.as_ptr() as *mut std_pmr___cpp2rust_new_delete_resource;
        std_pmr_memory_resource::constructor_2(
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
            &std_pmr___cpp2rust_new_delete_resource::__VTABLE_0,
        ));
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        std_pmr_memory_resource::constructor_1(&raw mut (*this).__base);
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
        (&raw mut (*this).__base.__vptr).write(VPtr::new(
            &std_pmr___cpp2rust_new_delete_resource::__VTABLE_0,
        ));
    }
}
pub unsafe fn new_delete_resource_6() -> *mut std_pmr_memory_resource {
    let _noexcept = ::libcc2rs::NoExcept::new();
    resource_7_guard.init_unsafe(|| unsafe {
        let __static: *mut std_pmr_memory_resource = base_ptr!(
            {
                let __p: *mut std_pmr___cpp2rust_new_delete_resource = Box::leak(Box::new(
                    <std_pmr___cpp2rust_new_delete_resource>::zero_init(),
                ));
                std_pmr___cpp2rust_new_delete_resource::constructor_1(__p);
                __p
            },
            __base
        ) as *mut std_pmr_memory_resource;
        libcc2rs::put_static_value(__static);
        std::cell::LazyCell::force(&*&raw const resource_7);
    });
    return *std::cell::LazyCell::force_mut(&mut *&raw mut resource_7);
}
pub unsafe fn __cpp2rust_default_resource_8() -> LvalueRef<std_atomic_std_pmr_memory_resource_ptr_>
{
    std::cell::LazyCell::force(&*&raw const resource_9);
    return LvalueRef::bind(
        &mut (*&mut **std::cell::LazyCell::force_mut(&mut *&raw mut resource_9)),
    );
}
pub unsafe fn get_default_resource_10() -> *mut std_pmr_memory_resource {
    let _noexcept = ::libcc2rs::NoExcept::new();
    return std___cpp2rust_atomic_scalar_std_pmr_memory_resource_ptr__std___cpp2rust_atomic_object_std_pmr_memory_resource_ptr__::load ( LvalueRef::bind(&raw const ( * ((__cpp2rust_default_resource_8 ( ) ).as_ptr() as *mut std_atomic_std_pmr_memory_resource_ptr_ ) ) . __base . __base ) ,  *std::cell::LazyCell::force_mut(&mut *&raw mut memory_order_seq_cst_0)  , ) ;
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_pmr_polymorphic_allocator_std_stacktrace_entry_ {
    resource_: *mut std_pmr_memory_resource,
}
impl std_pmr_polymorphic_allocator_std_stacktrace_entry_ {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn allocate(this: LvalueRef<Self>, mut count: usize) -> *mut std_stacktrace_entry {
        let this = this.as_ptr() as *mut std_pmr_polymorphic_allocator_std_stacktrace_entry_;
        if (count)
            > ((((-1_i32 as usize) as usize).wrapping_div(2_usize) as u64)
                .wrapping_div(::std::mem::size_of::<std_stacktrace_entry>() as u64)
                as usize)
        {
            ::libcc2rs::throw_unsafe(
                {
                    let __p: *mut std_bad_array_new_length =
                        Box::leak(Box::new(<std_bad_array_new_length>::zero_init()));
                    std_bad_array_new_length::constructor_1(__p);
                    __p
                },
                "bad_array_new_length",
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
        return std_pmr_memory_resource::allocate(
            LvalueRef::bind(&raw mut (*(*this).resource_)),
            (count as u64).wrapping_mul(::std::mem::size_of::<std_stacktrace_entry>() as u64)
                as usize,
            ::std::mem::align_of::<std_stacktrace_entry>(),
        ) as *mut std_stacktrace_entry;
    }
    pub unsafe fn deallocate(
        this: LvalueRef<Self>,
        mut memory: *mut std_stacktrace_entry,
        mut count: usize,
    ) {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.as_ptr() as *mut std_pmr_polymorphic_allocator_std_stacktrace_entry_;
        std_pmr_memory_resource::deallocate(
            LvalueRef::bind(&raw mut (*(*this).resource_)),
            memory as *mut ::libc::c_void,
            (count as u64).wrapping_mul(::std::mem::size_of::<std_stacktrace_entry>() as u64)
                as usize,
            ::std::mem::align_of::<std_stacktrace_entry>(),
        );
    }
    pub unsafe fn select_on_container_copy_construction(
        this: LvalueRef<Const<Self>>,
    ) -> std_pmr_polymorphic_allocator_std_stacktrace_entry_ {
        let this = this.as_ptr() as *const std_pmr_polymorphic_allocator_std_stacktrace_entry_;
        return <std_pmr_polymorphic_allocator_std_stacktrace_entry_>::default();
    }
    pub unsafe fn resource(this: LvalueRef<Const<Self>>) -> *mut std_pmr_memory_resource {
        let this = this.as_ptr() as *const std_pmr_polymorphic_allocator_std_stacktrace_entry_;
        return (*this).resource_;
    }
    pub unsafe fn construct_14_class_std_stacktrace_entry_const_class_std_stacktrace_entry_ref(
        this: LvalueRef<Self>,
        mut object: *mut std_stacktrace_entry,
        args: LvalueRef<Const<std_stacktrace_entry>>,
    ) {
        let this = this.as_ptr() as *mut std_pmr_polymorphic_allocator_std_stacktrace_entry_;
        let args = args.as_ptr() as *const std_stacktrace_entry;
        {
            let __p: *mut std_stacktrace_entry = (object as *mut ::libc::c_void).cast();
            (__p).write(std___cpp2rust_using_allocator_std_stacktrace_entry_::make_1_class_std_pmr_polymorphic_allocator_class_std_stacktrace_entry__const_class_std_stacktrace_entry_ref ( LvalueRef ::bind ( & ( * this ) ) , LvalueRef ::bind ( args ) , ) ) ;
            __p
        };
    }
    pub unsafe fn construct_14_class_std_stacktrace_entry_class_std_stacktrace_entry_ref(
        this: LvalueRef<Self>,
        mut object: *mut std_stacktrace_entry,
        args: LvalueRef<std_stacktrace_entry>,
    ) {
        let this = this.as_ptr() as *mut std_pmr_polymorphic_allocator_std_stacktrace_entry_;
        let args = args.as_ptr() as *mut std_stacktrace_entry;
        {
            let __p: *mut std_stacktrace_entry = (object as *mut ::libc::c_void).cast();
            (__p).write(std___cpp2rust_using_allocator_std_stacktrace_entry_::make_1_class_std_pmr_polymorphic_allocator_class_std_stacktrace_entry__class_std_stacktrace_entry_ref ( LvalueRef ::bind ( & ( * this ) ) , LvalueRef ::bind ( args ) , ) ) ;
            __p
        };
    }
    pub unsafe fn construct_14_class_std_stacktrace_entry_class_std_stacktrace_entry(
        this: LvalueRef<Self>,
        mut object: *mut std_stacktrace_entry,
        args: RvalueRef<std_stacktrace_entry>,
    ) {
        let this = this.as_ptr() as *mut std_pmr_polymorphic_allocator_std_stacktrace_entry_;
        let args = args.as_ptr() as *mut std_stacktrace_entry;
        {
            let __p: *mut std_stacktrace_entry = (object as *mut ::libc::c_void).cast();
            (__p).write(std___cpp2rust_using_allocator_std_stacktrace_entry_::make_1_class_std_pmr_polymorphic_allocator_class_std_stacktrace_entry__class_std_stacktrace_entry ( LvalueRef ::bind ( & ( * this ) ) , RvalueRef ::bind ( args ) , ) ) ;
            __p
        };
    }
    pub unsafe fn destroy_15_class_std_stacktrace_entry(
        this: LvalueRef<Self>,
        mut object: *mut std_stacktrace_entry,
    ) {
        let this = this.as_ptr() as *mut std_pmr_polymorphic_allocator_std_stacktrace_entry_;
    }
}
impl Default for std_pmr_polymorphic_allocator_std_stacktrace_entry_ {
    fn default() -> Self {
        unsafe {
            std_pmr_polymorphic_allocator_std_stacktrace_entry_ {
                resource_: get_default_resource_10(),
            }
        }
    }
}
pub unsafe fn operator_eq_11(
    a: LvalueRef<Const<std_pmr_polymorphic_allocator_std_stacktrace_entry_>>,
    b: LvalueRef<Const<std_pmr_polymorphic_allocator_std_stacktrace_entry_>>,
) -> bool {
    let _noexcept = ::libcc2rs::NoExcept::new();
    let a = a.as_ptr() as *const std_pmr_polymorphic_allocator_std_stacktrace_entry_;
    let b = b.as_ptr() as *const std_pmr_polymorphic_allocator_std_stacktrace_entry_;
    return {
        let _a: *const std_pmr_memory_resource =
            &(*std_pmr_polymorphic_allocator_std_stacktrace_entry_::resource(LvalueRef::bind(
                &raw const (*a),
            )));
        let _b: *const std_pmr_memory_resource =
            &(*std_pmr_polymorphic_allocator_std_stacktrace_entry_::resource(LvalueRef::bind(
                &raw const (*b),
            )));
        operator_eq_4(LvalueRef::bind(_a), LvalueRef::bind(_b))
    };
}
static mut resource_7: std::cell::LazyCell<*mut std_pmr_memory_resource> =
    std::cell::LazyCell::new(|| unsafe { libcc2rs::take_static_value() });
static resource_7_guard: libcc2rs::StaticGuard = libcc2rs::StaticGuard::new();
static mut resource_9: std::cell::LazyCell<Box<std_atomic_std_pmr_memory_resource_ptr_>> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: Box<std_atomic_std_pmr_memory_resource_ptr_> =
                Box::new(ZeroInitialization::zero_init());
            std_atomic_std_pmr_memory_resource_ptr_::constructor_2(
                &raw mut *__v,
                new_delete_resource_6(),
            );
            __v
        }
    });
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
pub unsafe fn operator_eq_13(
    a: LvalueRef<Const<std_stacktrace_entry>>,
    b: LvalueRef<Const<std_stacktrace_entry>>,
) -> bool {
    let a = a.as_ptr() as *const std_stacktrace_entry;
    let b = b.as_ptr() as *const std_stacktrace_entry;
    return ((*a).handle_) == ((*b).handle_);
}
pub unsafe fn operator_cmp_14(
    a: LvalueRef<Const<std_stacktrace_entry>>,
    b: LvalueRef<Const<std_stacktrace_entry>>,
) -> libcc2rs::StrongOrdering {
    let a = a.as_ptr() as *const std_stacktrace_entry;
    let b = b.as_ptr() as *const std_stacktrace_entry;
    return libcc2rs::StrongOrdering::from(std::cmp::Ord::cmp(&((*a).handle_), &((*b).handle_)));
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_stacktrace_entry {
    handle_: usize,
}
impl std_stacktrace_entry {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn native_handle(this: LvalueRef<Const<Self>>) -> usize {
        let this = this.as_ptr() as *const std_stacktrace_entry;
        return (*this).handle_;
    }
    pub unsafe fn to_bool(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.as_ptr() as *const std_stacktrace_entry;
        return ((*this).handle_) != (0_usize);
    }
    pub unsafe fn description(this: LvalueRef<Const<Self>>, __return: *mut Vec<libc::c_char>) {
        let this = this.as_ptr() as *const std_stacktrace_entry;
        __return.write(vec![0]);
        return;
    }
    pub unsafe fn source_file(this: LvalueRef<Const<Self>>, __return: *mut Vec<libc::c_char>) {
        let this = this.as_ptr() as *const std_stacktrace_entry;
        __return.write(vec![0]);
        return;
    }
    pub unsafe fn source_line(this: LvalueRef<Const<Self>>) -> u32 {
        let this = this.as_ptr() as *const std_stacktrace_entry;
        return 0_u32;
    }
}
impl Default for std_stacktrace_entry {
    fn default() -> Self {
        unsafe { std_stacktrace_entry { handle_: 0_usize } }
    }
}
pub unsafe fn operator_eq_15(
    a: LvalueRef<Const<std_basic_stacktrace_std_allocator_std_stacktrace_entry__>>,
    b: LvalueRef<Const<std_basic_stacktrace_std_allocator_std_stacktrace_entry__>>,
) -> bool {
    let _noexcept = ::libcc2rs::NoExcept::new();
    let a = a.as_ptr() as *const std_basic_stacktrace_std_allocator_std_stacktrace_entry__;
    let b = b.as_ptr() as *const std_basic_stacktrace_std_allocator_std_stacktrace_entry__;
    if (std_basic_stacktrace_std_allocator_std_stacktrace_entry__::size(LvalueRef::bind(
        &raw const (*a),
    ))) != (std_basic_stacktrace_std_allocator_std_stacktrace_entry__::size(LvalueRef::bind(
        &raw const (*b),
    ))) {
        return false;
    }
    {
        let mut i: usize = 0_usize;
        'loop_: while (i)
            < (std_basic_stacktrace_std_allocator_std_stacktrace_entry__::size(LvalueRef::bind(
                &raw const (*a),
            )))
        {
            'for_body: {
                if !({
                    let _a: *const std_stacktrace_entry  = & ( * ((std_basic_stacktrace_std_allocator_std_stacktrace_entry__ :: operator_index ( LvalueRef::bind(&raw const ( * a ) ) , i , ) ).as_ptr() as *const std_stacktrace_entry ) ) ;
                    let _b: *const std_stacktrace_entry  = & ( * ((std_basic_stacktrace_std_allocator_std_stacktrace_entry__ :: operator_index ( LvalueRef::bind(&raw const ( * b ) ) , i , ) ).as_ptr() as *const std_stacktrace_entry ) ) ;
                    operator_eq_13(LvalueRef::bind(_a), LvalueRef::bind(_b))
                }) {
                    return false;
                }
            }
            i.prefix_inc();
        }
    }
    return true;
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Clone, VaArg, CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct std_basic_stacktrace_std_allocator_std_stacktrace_entry__ {
    entries_: CxxVector<std_stacktrace_entry>,
}
impl std_basic_stacktrace_std_allocator_std_stacktrace_entry__ {
    pub unsafe fn current_1(
        __return: *mut std_basic_stacktrace_std_allocator_std_stacktrace_entry__,
        allocator: LvalueRef<Const<CxxAllocator<std_stacktrace_entry>>>,
    ) {
        let allocator = allocator.as_ptr() as *const CxxAllocator<std_stacktrace_entry>;
        std_basic_stacktrace_std_allocator_std_stacktrace_entry__::constructor_2(
            __return,
            LvalueRef::bind(allocator),
        );
        return;
    }
    pub unsafe fn current_3(
        __return: *mut std_basic_stacktrace_std_allocator_std_stacktrace_entry__,
        mut _a0: usize,
        mut _a1: usize,
        allocator: LvalueRef<Const<CxxAllocator<std_stacktrace_entry>>>,
    ) {
        let allocator = allocator.as_ptr() as *const CxxAllocator<std_stacktrace_entry>;
        std_basic_stacktrace_std_allocator_std_stacktrace_entry__::constructor_2(
            __return,
            LvalueRef::bind(allocator),
        );
        return;
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        Constructor::construct(&raw mut (*this).entries_, ());
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).entries_));
            }
        });
    }
    pub unsafe fn constructor_2(
        this: *mut Self,
        allocator: LvalueRef<Const<CxxAllocator<std_stacktrace_entry>>>,
    ) {
        let allocator = allocator.as_ptr() as *const CxxAllocator<std_stacktrace_entry>;
        Constructor::construct(
            &raw mut (*this).entries_,
            ((allocator).bind_lvalue_const(),),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).entries_));
            }
        });
    }
    pub unsafe fn begin(
        this: LvalueRef<Const<Self>>,
        __return: *mut RandomAccessIterator<std_stacktrace_entry>,
    ) {
        let this =
            this.as_ptr() as *const std_basic_stacktrace_std_allocator_std_stacktrace_entry__;
        __return.write(((*this).entries_).begin());
        return;
    }
    pub unsafe fn end(
        this: LvalueRef<Const<Self>>,
        __return: *mut RandomAccessIterator<std_stacktrace_entry>,
    ) {
        let this =
            this.as_ptr() as *const std_basic_stacktrace_std_allocator_std_stacktrace_entry__;
        __return.write(((*this).entries_).end());
        return;
    }
    pub unsafe fn empty(this: LvalueRef<Const<Self>>) -> bool {
        let this =
            this.as_ptr() as *const std_basic_stacktrace_std_allocator_std_stacktrace_entry__;
        return ((*this).entries_).empty();
    }
    pub unsafe fn size(this: LvalueRef<Const<Self>>) -> usize {
        let this =
            this.as_ptr() as *const std_basic_stacktrace_std_allocator_std_stacktrace_entry__;
        return ((*this).entries_).size();
    }
    pub unsafe fn operator_index(
        this: LvalueRef<Const<Self>>,
        mut i: usize,
    ) -> LvalueRef<Const<std_stacktrace_entry>> {
        let this =
            this.as_ptr() as *const std_basic_stacktrace_std_allocator_std_stacktrace_entry__;
        return LvalueRef::bind(&(*((*this).entries_).element(i)));
    }
    pub unsafe fn at(
        this: LvalueRef<Const<Self>>,
        mut i: usize,
    ) -> LvalueRef<Const<std_stacktrace_entry>> {
        let this =
            this.as_ptr() as *const std_basic_stacktrace_std_allocator_std_stacktrace_entry__;
        if (i)
            >= (std_basic_stacktrace_std_allocator_std_stacktrace_entry__::size(LvalueRef::bind(
                this,
            )))
        {
            ::libcc2rs::throw_unsafe(
                {
                    let __p: *mut std_out_of_range =
                        Box::leak(Box::new(<std_out_of_range>::zero_init()));
                    std_out_of_range::constructor_2(__p, c"basic_stacktrace::at".as_ptr());
                    __p
                },
                "out_of_range",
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
        return LvalueRef::bind(&(*((*this).entries_).element(i)));
    }
    pub unsafe fn constructor_5(
        this: *mut Self,
        _a0: RvalueRef<std_basic_stacktrace_std_allocator_std_stacktrace_entry__>,
    ) {
        let _a0 = _a0.as_ptr() as *mut std_basic_stacktrace_std_allocator_std_stacktrace_entry__;
        Constructor::construct(
            &raw mut (*this).entries_,
            ((&mut (*_a0).entries_).bind_rvalue(),),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).entries_));
            }
        });
    }
}
pub unsafe fn to_string_16(
    __return: *mut Vec<libc::c_char>,
    entry: LvalueRef<Const<std_stacktrace_entry>>,
) {
    let entry = entry.as_ptr() as *const std_stacktrace_entry;
    std_stacktrace_entry::description(LvalueRef::bind(&raw const (*entry)), __return);
    return;
}
pub unsafe fn to_string_17(
    __return: *mut Vec<libc::c_char>,
    trace: LvalueRef<Const<std_basic_stacktrace_std_allocator_std_stacktrace_entry__>>,
) {
    let trace = trace.as_ptr() as *const std_basic_stacktrace_std_allocator_std_stacktrace_entry__;
    let mut text: Vec<libc::c_char> = vec![0];
    let _dtor_text = DestroyGuard::new(&raw mut text);
    {
        let mut i: usize = 0_usize;
        'loop_: while (i)
            < (std_basic_stacktrace_std_allocator_std_stacktrace_entry__::size(LvalueRef::bind(
                &raw const (*trace),
            )))
        {
            'for_body: {
                {
                    temporary!(__tmp_0: Vec<libc::c_char> = ZeroInitialization::zero_init());
                    {
                        (text ).append_chars(( *temporary!(__tmp_0 = {let mut __s =  { let mut __v: Vec<libc::c_char>  = ZeroInitialization::zero_init(); to_string_16 ( &raw mut __v , LvalueRef ::bind ( & ( * ((std_basic_stacktrace_std_allocator_std_stacktrace_entry__ :: operator_index ( LvalueRef::bind(&raw const ( * trace ) ) , i , ) ).as_ptr() as *const std_stacktrace_entry ) ) ) , ) ;
__v }  ; __s.append_chars(&[   '\n' as libc::c_char    ]); __s} )   ).chars());
                    }
                };
            }
            i.prefix_inc();
        }
    }
    __return.write(std::mem::replace(&mut text, vec![0]));
    return;
}
pub unsafe fn operator_shl_18(
    os: LvalueRef<Stream>,
    entry: LvalueRef<Const<std_stacktrace_entry>>,
) -> LvalueRef<Stream> {
    let os = os.as_ptr() as *mut Stream;
    let entry = entry.as_ptr() as *const std_stacktrace_entry;
    return LvalueRef::bind({
        temporary!(__tmp_1: Vec<libc::c_char> = ZeroInitialization::zero_init());
        &mut (*{
            (*os).put_str(&string_bytes(
                &(*temporary!(
                    __tmp_1,
                    to_string_16(&raw mut __tmp_1, LvalueRef::bind(entry),)
                )),
            ));
            &mut (*os)
        })
    });
}
pub unsafe fn where_19(__return: *mut Vec<libc::c_char>) {
    object!(text, Vec<libc::c_char>, |text| {
        temporary!(__tmp_3: CxxAllocator<std_stacktrace_entry> = ZeroInitialization::zero_init());
        temporary!(__tmp_2: std_basic_stacktrace_std_allocator_std_stacktrace_entry__ = ZeroInitialization::zero_init());
        {
            temporary!(__tmp_2, {
                temporary!(__tmp_3 = CxxAllocator::zero_init());
                std_basic_stacktrace_std_allocator_std_stacktrace_entry__::current_1(
                    &raw mut __tmp_2,
                    LvalueRef::bind(&mut __tmp_3),
                )
            });
            to_string_17(text, LvalueRef::bind(&mut __tmp_2))
        }
    });
    __return.write({
        let mut __tmp_4 = {
            if ((text).len() <= 1) || (((text).len() - 1) > (1_usize)) {
                c"ok".as_ptr()
            } else {
                c"?".as_ptr()
            }
        };
        std::slice::from_raw_parts(
            __tmp_4,
            (0..).take_while(|&i| *(__tmp_4).add(i) != 0).count() + 1,
        )
        .to_vec()
    });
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
        trace,
        std_basic_stacktrace_std_allocator_std_stacktrace_entry__::constructor_1()
    );
    object!(
        now,
        std_basic_stacktrace_std_allocator_std_stacktrace_entry__,
        |now| {
            temporary!(__tmp_5: CxxAllocator<std_stacktrace_entry> = ZeroInitialization::zero_init());
            {
                temporary!(__tmp_5 = CxxAllocator::zero_init());
                std_basic_stacktrace_std_allocator_std_stacktrace_entry__::current_3(
                    now,
                    0_usize,
                    5_usize,
                    LvalueRef::bind(&mut __tmp_5),
                )
            }
        }
    );
    {
        temporary!(__tmp_10: std_basic_stacktrace_std_allocator_std_stacktrace_entry__ = ZeroInitialization::zero_init());
        temporary!(__tmp_11: Vec<libc::c_char> = ZeroInitialization::zero_init());
        {
            match (match (match ({
                let mut __tmp_9 = {
                    std_basic_stacktrace_std_allocator_std_stacktrace_entry__::empty(
                        LvalueRef::bind(&raw const trace),
                    )
                };
                {
                    (*libcc2rs::cout_unsafe()).put(__tmp_9);
                    &raw mut (*libcc2rs::cout_unsafe())
                }
            } as *mut Stream,)
            {
                (__tmp_8,) => {
                    (*__tmp_8).put(
                        (std_basic_stacktrace_std_allocator_std_stacktrace_entry__::size(
                            LvalueRef::bind(&raw const now),
                        )) <= (5_usize),
                    );
                    &raw mut (*__tmp_8)
                }
            } as *mut Stream,)
            {
                (__tmp_7,) => {
                    (  * __tmp_7   ).put(     { let _a: *const std_basic_stacktrace_std_allocator_std_stacktrace_entry__  = & trace ; temporary!(__tmp_10, std_basic_stacktrace_std_allocator_std_stacktrace_entry__::constructor_1(&raw mut __tmp_10) ); operator_eq_15 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( & mut __tmp_10 ) , ) }      );
                    &raw mut (*__tmp_7)
                }
            } as *mut Stream,)
            {
                (__tmp_6,) => {
                    (*__tmp_6).put_str(&string_bytes(
                        &(*temporary!(__tmp_11, where_19(&raw mut __tmp_11,))),
                    ));
                }
            };
            {
                (*libcc2rs::cout_unsafe()).put('\n' as libc::c_char);
            }
        }
    };
    {
        object!(
            __begin1,
            RandomAccessIterator<std_stacktrace_entry>,
            |__begin1| std_basic_stacktrace_std_allocator_std_stacktrace_entry__::begin(
                LvalueRef::bind(&raw const trace),
                __begin1,
            )
        );
        object!(
            __end1,
            RandomAccessIterator<std_stacktrace_entry>,
            |__end1| std_basic_stacktrace_std_allocator_std_stacktrace_entry__::end(
                LvalueRef::bind(&raw const trace),
                __end1,
            )
        );
        'loop_: for _ in Iterator::new(
            (&mut __begin1).bind_lvalue(),
            (&mut __end1).bind_lvalue_const(),
        ) {
            let entry: *const std_stacktrace_entry =
                &(*((Indirection::indirection((&mut __begin1).bind_lvalue_const())).as_ptr()
                    as *const std_stacktrace_entry));
            match ((({
                let _os: *mut Stream = &mut (*libcc2rs::cout_unsafe());
                operator_shl_18(LvalueRef::bind(_os), LvalueRef::bind(entry))
            })
            .as_ptr() as *mut Stream) as *mut Stream,)
            {
                (__tmp_12,) => {
                    (*__tmp_12).put('\n' as libc::c_char);
                }
            };
        }
    }
    match ::libcc2rs::catch::<()>(&["St12out_of_range"], || unsafe {
        std_basic_stacktrace_std_allocator_std_stacktrace_entry__::at(
            LvalueRef::bind(&raw const trace),
            3_usize,
        );
        ::libcc2rs::Flow::Next
    }) {
        Ok(::libcc2rs::Flow::Next) => {}
        Err(__caught) => {
            if let Some(__thrown) = __caught.get::<*mut std_out_of_range>("St12out_of_range") {
                {
                    (*libcc2rs::cout_unsafe())
                        .put_c_str((c"out\n".as_ptr()) as *const libc::c_char);
                };
            } else {
                unreachable!()
            }
        }
        _ => unreachable!(),
    };
    let mut none: std_stacktrace_entry = <std_stacktrace_entry>::default();
    {
        match ({
            let mut __tmp_14 = { std_stacktrace_entry::to_bool(LvalueRef::bind(&raw const none)) };
            {
                (*libcc2rs::cout_unsafe()).put(__tmp_14);
                &raw mut (*libcc2rs::cout_unsafe())
            }
        } as *mut Stream,)
        {
            (__tmp_13,) => {
                (*__tmp_13).put(std_stacktrace_entry::source_line(LvalueRef::bind(
                    &raw const none,
                )));
            }
        };
        {
            (*libcc2rs::cout_unsafe()).put('\n' as libc::c_char);
        }
    };
    {
        temporary!(__tmp_16: std_hash_std_basic_stacktrace_std_allocator_std_stacktrace_entry___ = ZeroInitialization::zero_init());
        temporary!(__tmp_17: std_hash_std_basic_stacktrace_std_allocator_std_stacktrace_entry___ = ZeroInitialization::zero_init());
        temporary!(__tmp_18: std_basic_stacktrace_std_allocator_std_stacktrace_entry__ = ZeroInitialization::zero_init());
        {
            {
                let mut __tmp_15 = {
                    ( std_hash_std_basic_stacktrace_std_allocator_std_stacktrace_entry___ :: operator_call ( LvalueRef::bind(& ( * (temporary!(__tmp_16 = <std_hash_std_basic_stacktrace_std_allocator_std_stacktrace_entry___ >::default() ) ) ) ) , LvalueRef ::bind ( & trace ) , ) ) == (   { let __object = & ( * (temporary!(__tmp_17 = <std_hash_std_basic_stacktrace_std_allocator_std_stacktrace_entry___ >::default() ) ) ) ; temporary!(__tmp_18, std_basic_stacktrace_std_allocator_std_stacktrace_entry__::constructor_1(&raw mut __tmp_18) ); std_hash_std_basic_stacktrace_std_allocator_std_stacktrace_entry___ :: operator_call ( LvalueRef::bind(__object) , LvalueRef ::bind ( & mut __tmp_18 ) , ) }   )
                };
                (*libcc2rs::cout_unsafe()).put(__tmp_15);
            };
            {
                (*libcc2rs::cout_unsafe()).put('\n' as libc::c_char);
            }
        }
    };
    0
}
pub unsafe fn current_new_handler_20() -> LvalueRef<Option<unsafe fn()>> {
    return LvalueRef::bind(&mut (*std::cell::LazyCell::force_mut(&mut *&raw mut handler_21)));
}
pub unsafe fn get_new_handler_22() -> Option<unsafe fn()> {
    let _noexcept = ::libcc2rs::NoExcept::new();
    return *((current_new_handler_20()).as_ptr() as *mut Option<unsafe fn()>);
}
static mut handler_21: std::cell::LazyCell<Option<unsafe fn()>> =
    std::cell::LazyCell::new(|| unsafe { None });
pub unsafe fn throwing_allocator_allocate_23(
    self_: LvalueRef<CxxAllocator<std_stacktrace_entry>>,
    mut n: usize,
) -> *mut std_stacktrace_entry {
    let self_ = self_.as_ptr() as *mut CxxAllocator<std_stacktrace_entry>;
    if (n)
        > ((9223372036854775807_usize as u64)
            .wrapping_div(::std::mem::size_of::<std_stacktrace_entry>() as u64) as usize)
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
            .wrapping_div(::std::mem::size_of::<std_stacktrace_entry>() as u64) as usize)
    {
        throwing___throw_bad_alloc_24();
    }
    return <CxxAllocator<std_stacktrace_entry> as Cpp17Allocator>::allocate(
        (self_).bind_lvalue(),
        n,
    );
}
pub unsafe fn throwing___throw_bad_alloc_24() {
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
pub unsafe fn throwing_operator_New_5(mut size: usize) -> *mut ::libc::c_void {
    'loop_: while true {
        let mut p: *mut ::libc::c_void = if ((size) >> (47)) == (0_usize) {
            c_malloc(if (size) != (0_usize) { size } else { 1_usize })
        } else {
            std::ptr::null_mut()
        };
        if !((p).is_null()) {
            return p;
        }
        let mut handler: Option<unsafe fn()> = get_new_handler_22();
        if (handler).is_none() {
            throwing___throw_bad_alloc_24();
        }
        (handler).unwrap()();
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn allocator_operator_EqualEqual_25(
    _a0: LvalueRef<Const<CxxAllocator<std_stacktrace_entry>>>,
    _a1: LvalueRef<Const<CxxAllocator<std_stacktrace_entry>>>,
) -> bool {
    let _a0 = _a0.as_ptr() as *const CxxAllocator<std_stacktrace_entry>;
    let _a1 = _a1.as_ptr() as *const CxxAllocator<std_stacktrace_entry>;
    return true;
}
impl Cpp17EqualityComparable<Self, LvalueRef<Const<Self>>, LvalueRef<Const<Self>>>
    for std_pmr_polymorphic_allocator_std_stacktrace_entry_
{
    type EqualResult = bool;
    unsafe fn equal(__return: *mut bool, a: LvalueRef<Const<Self>>, b: LvalueRef<Const<Self>>) {
        let a = a.as_ptr() as *const Self;
        let b = b.as_ptr() as *const Self;
        __return.write({
            let _a: *const Self = a;
            operator_eq_11(LvalueRef::bind(_a), LvalueRef::bind(b))
        });
    }
}
impl Cpp17AllocatorDestroy<std_stacktrace_entry>
    for std_pmr_polymorphic_allocator_std_stacktrace_entry_
{
    unsafe fn destroy(a: LvalueRef<Self>, p: *mut std_stacktrace_entry) {
        let a = a.as_ptr() as *mut Self;
        &(Self::destroy_15_class_std_stacktrace_entry(LvalueRef::bind(&raw mut (*a)), p));
    }
}
impl Cpp17Allocator for std_pmr_polymorphic_allocator_std_stacktrace_entry_ {
    type ValueType = std_stacktrace_entry;
    type DifferenceType = isize;
    type SizeType = usize;
    type PropagateOnContainerCopyAssignment = FalseType;
    type PropagateOnContainerMoveAssignment = FalseType;
    type PropagateOnContainerSwap = FalseType;
    type IsAlwaysEqual = FalseType;
    unsafe fn allocate(a: LvalueRef<Self>, n: usize) -> *mut std_stacktrace_entry {
        let a = a.as_ptr() as *mut Self;
        Self::allocate(LvalueRef::bind(&raw mut (*a)), n)
    }
    unsafe fn deallocate(a: LvalueRef<Self>, p: *mut std_stacktrace_entry, n: usize) {
        let a = a.as_ptr() as *mut Self;
        &(Self::deallocate(LvalueRef::bind(&raw mut (*a)), p, n));
    }
    unsafe fn select_on_container_copy_construction(
        __return: *mut Self,
        a: LvalueRef<Const<Self>>,
    ) {
        let a = a.as_ptr() as *const Self;
        __return.write(Self::select_on_container_copy_construction(
            LvalueRef::bind(&raw const (*a)),
        ));
    }
}
impl Cpp17AllocatorConstruct<std_stacktrace_entry, (LvalueRef<Const<std_stacktrace_entry>>,)>
    for std_pmr_polymorphic_allocator_std_stacktrace_entry_
{
    unsafe fn construct(
        a: LvalueRef<Self>,
        p: *mut std_stacktrace_entry,
        __args: (LvalueRef<Const<std_stacktrace_entry>>,),
    ) {
        let (args,) = __args;
        let a = a.as_ptr() as *mut Self;
        let args = args.as_ptr() as *const std_stacktrace_entry;
        &(Self::construct_14_class_std_stacktrace_entry_const_class_std_stacktrace_entry_ref(
            LvalueRef::bind(&raw mut (*a)),
            p,
            LvalueRef::bind(args),
        ));
    }
    unsafe fn construct_at(
        __return: *mut std_stacktrace_entry,
        a: LvalueRef<Self>,
        __args: (LvalueRef<Const<std_stacktrace_entry>>,),
    ) {
        let (args,) = __args;
        let a = a.as_ptr() as *mut Self;
        let args = args.as_ptr() as *const std_stacktrace_entry;
        __return.write(*args);
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)>
    for std_pmr_polymorphic_allocator_std_stacktrace_entry_
{
    unsafe fn construct(__return: *mut Self, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.as_ptr() as *const Self;
        __return.write(*args);
    }
}
impl Constructor<(RvalueRef<Self>,)> for std_pmr_polymorphic_allocator_std_stacktrace_entry_ {
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_ptr() as *mut Self;
        __return.write(*args);
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)> for std_stacktrace_entry {
    unsafe fn construct(__return: *mut Self, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.as_ptr() as *const Self;
        __return.write(*args);
    }
}
impl Cpp17AllocatorConstruct<std_stacktrace_entry, (RvalueRef<std_stacktrace_entry>,)>
    for std_pmr_polymorphic_allocator_std_stacktrace_entry_
{
    unsafe fn construct(
        a: LvalueRef<Self>,
        p: *mut std_stacktrace_entry,
        __args: (RvalueRef<std_stacktrace_entry>,),
    ) {
        let (args,) = __args;
        let a = a.as_ptr() as *mut Self;
        let args = args.as_ptr() as *mut std_stacktrace_entry;
        &(Self::construct_14_class_std_stacktrace_entry_class_std_stacktrace_entry(
            LvalueRef::bind(&raw mut (*a)),
            p,
            RvalueRef::bind(args),
        ));
    }
    unsafe fn construct_at(
        __return: *mut std_stacktrace_entry,
        a: LvalueRef<Self>,
        __args: (RvalueRef<std_stacktrace_entry>,),
    ) {
        let (args,) = __args;
        let a = a.as_ptr() as *mut Self;
        let args = args.as_ptr() as *mut std_stacktrace_entry;
        __return.write(*args);
    }
}
impl Constructor<(RvalueRef<Self>,)> for std_stacktrace_entry {
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_ptr() as *mut Self;
        __return.write(*args);
    }
}
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const memory_order_seq_cst_0);
}
