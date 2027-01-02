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
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_in_place_index_t_2_ {
    __empty: EmptyObject,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_in_place_index_t_3_ {
    __empty: EmptyObject,
}
pub static mut in_place_index_0: std::cell::LazyCell<std_in_place_index_t_0_> =
    std::cell::LazyCell::new(|| unsafe { <std_in_place_index_t_0_>::default() });
pub static mut in_place_index_1: std::cell::LazyCell<std_in_place_index_t_1_> =
    std::cell::LazyCell::new(|| unsafe { <std_in_place_index_t_1_>::default() });
pub static mut in_place_index_2: std::cell::LazyCell<std_in_place_index_t_2_> =
    std::cell::LazyCell::new(|| unsafe { <std_in_place_index_t_2_>::default() });
pub static mut in_place_index_3: std::cell::LazyCell<std_in_place_index_t_3_> =
    std::cell::LazyCell::new(|| unsafe { <std_in_place_index_t_3_>::default() });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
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
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___Value___false__
{
    base_: std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___Value___false_,
}
impl std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___Value___false__ { }
impl IteratorTraits for std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___Value___false__ { type DifferenceType = isize ; type ValueType = (Vec<libc::c_char>, Value_) ; type Pointer = *mut (Vec<libc::c_char>, Value_) ; type Reference = LvalueRef<(Vec<libc::c_char>, Value_) >; type IteratorCategory = BidirectionalIteratorTag ; }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___Value___true__
{
    base_: std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___Value___true_,
}
impl std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___Value___true__ { }
impl IteratorTraits for std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___Value___true__ { type DifferenceType = isize ; type ValueType = (Vec<libc::c_char>, Value_) ; type Pointer = *const (Vec<libc::c_char>, Value_) ; type Reference = LvalueRef<Const<(Vec<libc::c_char>, Value_) >>; type IteratorCategory = BidirectionalIteratorTag ; }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___double__ptr__double__double____false__ { base_ : std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___double__ptr__double__double____false_ , }
impl std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___double__ptr__double__double____false__ { }
impl IteratorTraits for std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___double__ptr__double__double____false__ { type DifferenceType = isize ; type ValueType = (Vec<libc::c_char>, Option<unsafe fn(f64 ,f64 ,) -> f64 >) ; type Pointer = *mut (Vec<libc::c_char>, Option<unsafe fn(f64 ,f64 ,) -> f64 >) ; type Reference = LvalueRef<(Vec<libc::c_char>, Option<unsafe fn(f64 ,f64 ,) -> f64 >) >; type IteratorCategory = BidirectionalIteratorTag ; }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___double__ptr__double__double____true__ { base_ : std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___double__ptr__double__double____true_ , }
impl std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___double__ptr__double__double____true__ { }
impl IteratorTraits for std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___double__ptr__double__double____true__ { type DifferenceType = isize ; type ValueType = (Vec<libc::c_char>, Option<unsafe fn(f64 ,f64 ,) -> f64 >) ; type Pointer = *const (Vec<libc::c_char>, Option<unsafe fn(f64 ,f64 ,) -> f64 >) ; type Reference = LvalueRef<Const<(Vec<libc::c_char>, Option<unsafe fn(f64 ,f64 ,) -> f64 >) >>; type IteratorCategory = BidirectionalIteratorTag ; }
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
pub unsafe fn __invoke_4(f: RvalueRef<FnPtr<Generic>>, args: LvalueRef<Const<std_monostate>>) {
    let f = f.as_ptr() as *mut FnPtr<Generic>;
    let args = args.as_ptr() as *const std_monostate;
    {
        (*f).spec::<fn(LvalueRef<Const<std_monostate>>)>(0)
            .call(LvalueRef::bind(args));
        return;
    }
}
pub unsafe fn __invoke_5(
    f: RvalueRef<FnPtr<Generic>>,
    args: LvalueRef<Const<std_shared_ptr_Closure_>>,
) {
    let f = f.as_ptr() as *mut FnPtr<Generic>;
    let args = args.as_ptr() as *const std_shared_ptr_Closure_;
    {
        (*f).spec::<fn(LvalueRef<Const<std_shared_ptr_Closure_>>)>(1)
            .call(LvalueRef::bind(args));
        return;
    }
}
pub unsafe fn __invoke_6(f: RvalueRef<FnPtr<Generic>>, args: LvalueRef<Const<Vec<libc::c_char>>>) {
    let f = f.as_ptr() as *mut FnPtr<Generic>;
    let args = args.as_ptr() as *const Vec<libc::c_char>;
    {
        (*f).spec::<fn(LvalueRef<Const<Vec<libc::c_char>>>)>(2)
            .call(LvalueRef::bind(args));
        return;
    }
}
pub unsafe fn __invoke_7(f: RvalueRef<FnPtr<Generic>>, args: LvalueRef<Const<f64>>) {
    let f = f.as_ptr() as *mut FnPtr<Generic>;
    let args = args.as_ptr() as *const f64;
    {
        (*f).spec::<fn(LvalueRef<Const<f64>>)>(3)
            .call(LvalueRef::bind(args));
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
pub unsafe fn __cpp2rust_new_node_8(
    allocator: LvalueRef<Const<CxxAllocator<(Vec<libc::c_char>, Value_)>>>,
    args_1: RvalueRef<std___cpp2rust_mapped>,
    args_2: LvalueRef<Const<Vec<libc::c_char>>>,
) -> *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___Value__ {
    let allocator = allocator.as_ptr() as *const CxxAllocator<(Vec<libc::c_char>, Value_)>;
    let args_1 = args_1.as_ptr() as *mut std___cpp2rust_mapped;
    let args_2 = args_2.as_ptr() as *const Vec<libc::c_char>;
    {
        return {
            let __p: *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___Value__  = Box::leak(Box::new(<std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___Value__ >::zero_init()));
            std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___Value__::constructor_2_1(__p,   * args_1   , LvalueRef::bind(args_2 )) ;
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}pub unsafe fn __cpp2rust_new_node_9 ( allocator: LvalueRef<Const<CxxAllocator<(Vec<libc::c_char>, Option<unsafe fn(f64 ,f64 ,) -> f64 >)> >>, args: LvalueRef<Const<(Vec<libc::c_char>, Option<unsafe fn(f64 ,f64 ,) -> f64 >) >>, ) -> *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___double__ptr__double__double___{
    let allocator = allocator.as_ptr()
        as *const CxxAllocator<(Vec<libc::c_char>, Option<unsafe fn(f64, f64) -> f64>)>;
    let args = args.as_ptr() as *const (Vec<libc::c_char>, Option<unsafe fn(f64, f64) -> f64>);
    {
        return {
            let __p: *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___double__ptr__double__double___  = Box::leak(Box::new(<std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___double__ptr__double__double___ >::zero_init()));
            std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___double__ptr__double__double___::constructor_1_1(__p, LvalueRef::bind(args )) ;
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_new_node_10(
    allocator: LvalueRef<Const<CxxAllocator<(Vec<libc::c_char>, Value_)>>>,
    args: LvalueRef<Const<(Vec<libc::c_char>, Value_)>>,
) -> *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___Value__ {
    let allocator = allocator.as_ptr() as *const CxxAllocator<(Vec<libc::c_char>, Value_)>;
    let args = args.as_ptr() as *const (Vec<libc::c_char>, Value_);
    {
        return {
            let __p: *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___Value__  = Box::leak(Box::new(<std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___Value__ >::zero_init()));
            std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___Value__::constructor_1_2(__p, LvalueRef::bind(args )) ;
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_new_node_11(
    allocator: LvalueRef<Const<CxxAllocator<(Vec<libc::c_char>, Value_)>>>,
    args: RvalueRef<(Vec<libc::c_char>, Value_)>,
) -> *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___Value__ {
    let allocator = allocator.as_ptr() as *const CxxAllocator<(Vec<libc::c_char>, Value_)>;
    let args = args.as_ptr() as *mut (Vec<libc::c_char>, Value_);
    {
        return {
            let __p: *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___Value__  = Box::leak(Box::new(<std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___Value__ >::zero_init()));
            std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___Value__::constructor_1_3(__p, RvalueRef::bind(args )) ;
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}pub unsafe fn __cpp2rust_new_node_12 ( allocator: LvalueRef<Const<CxxAllocator<(Vec<libc::c_char>, Option<unsafe fn(f64 ,f64 ,) -> f64 >)> >>, args: RvalueRef<(Vec<libc::c_char>, Option<unsafe fn(f64 ,f64 ,) -> f64 >) >, ) -> *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___double__ptr__double__double___{
    let allocator = allocator.as_ptr()
        as *const CxxAllocator<(Vec<libc::c_char>, Option<unsafe fn(f64, f64) -> f64>)>;
    let args = args.as_ptr() as *mut (Vec<libc::c_char>, Option<unsafe fn(f64, f64) -> f64>);
    {
        return {
            let __p: *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___double__ptr__double__double___  = Box::leak(Box::new(<std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___double__ptr__double__double___ >::zero_init()));
            std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___double__ptr__double__double___::constructor_1_2(__p, RvalueRef::bind(args )) ;
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_delete_13(
    allocator: LvalueRef<Const<CxxAllocator<(Vec<libc::c_char>, Value_)>>>,
    mut object: *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___Value__,
) {
    let allocator = allocator.as_ptr() as *const CxxAllocator<(Vec<libc::c_char>, Value_)>;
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
pub unsafe fn __cpp2rust_delete_14(
    allocator: LvalueRef<
        Const<CxxAllocator<(Vec<libc::c_char>, Option<unsafe fn(f64, f64) -> f64>)>>,
    >,
    mut object : *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___double__ptr__double__double___,
) {
    let allocator = allocator.as_ptr()
        as *const CxxAllocator<(Vec<libc::c_char>, Option<unsafe fn(f64, f64) -> f64>)>;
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
pub unsafe fn __cpp2rust_copied_15(
    __return: *mut CxxAllocator<(Vec<libc::c_char>, Value_)>,
    allocator: LvalueRef<Const<CxxAllocator<(Vec<libc::c_char>, Value_)>>>,
) {
    let allocator = allocator.as_ptr() as *const CxxAllocator<(Vec<libc::c_char>, Value_)>;
    {
        __return.write(CxxAllocator::zero_init());
        return;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_copied_16(
    __return: *mut CxxAllocator<(Vec<libc::c_char>, Option<unsafe fn(f64, f64) -> f64>)>,
    allocator: LvalueRef<
        Const<CxxAllocator<(Vec<libc::c_char>, Option<unsafe fn(f64, f64) -> f64>)>>,
    >,
) {
    let allocator = allocator.as_ptr()
        as *const CxxAllocator<(Vec<libc::c_char>, Option<unsafe fn(f64, f64) -> f64>)>;
    {
        __return.write(CxxAllocator::zero_init());
        return;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_same_allocator_17(
    a: LvalueRef<Const<CxxAllocator<(Vec<libc::c_char>, Value_)>>>,
    b: LvalueRef<Const<CxxAllocator<(Vec<libc::c_char>, Value_)>>>,
) -> bool {
    let a = a.as_ptr() as *const CxxAllocator<(Vec<libc::c_char>, Value_)>;
    let b = b.as_ptr() as *const CxxAllocator<(Vec<libc::c_char>, Value_)>;
    {
        return true;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_same_allocator_18(
    a: LvalueRef<Const<CxxAllocator<(Vec<libc::c_char>, Option<unsafe fn(f64, f64) -> f64>)>>>,
    b: LvalueRef<Const<CxxAllocator<(Vec<libc::c_char>, Option<unsafe fn(f64, f64) -> f64>)>>>,
) -> bool {
    let a =
        a.as_ptr() as *const CxxAllocator<(Vec<libc::c_char>, Option<unsafe fn(f64, f64) -> f64>)>;
    let b =
        b.as_ptr() as *const CxxAllocator<(Vec<libc::c_char>, Option<unsafe fn(f64, f64) -> f64>)>;
    {
        return true;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_takes_memory_19(
    a: LvalueRef<Const<CxxAllocator<(Vec<libc::c_char>, Value_)>>>,
    b: LvalueRef<Const<CxxAllocator<(Vec<libc::c_char>, Value_)>>>,
) -> bool {
    let a = a.as_ptr() as *const CxxAllocator<(Vec<libc::c_char>, Value_)>;
    let b = b.as_ptr() as *const CxxAllocator<(Vec<libc::c_char>, Value_)>;
    {
        return true;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_takes_memory_20(
    a: LvalueRef<Const<CxxAllocator<(Vec<libc::c_char>, Option<unsafe fn(f64, f64) -> f64>)>>>,
    b: LvalueRef<Const<CxxAllocator<(Vec<libc::c_char>, Option<unsafe fn(f64, f64) -> f64>)>>>,
) -> bool {
    let a =
        a.as_ptr() as *const CxxAllocator<(Vec<libc::c_char>, Option<unsafe fn(f64, f64) -> f64>)>;
    let b =
        b.as_ptr() as *const CxxAllocator<(Vec<libc::c_char>, Option<unsafe fn(f64, f64) -> f64>)>;
    {
        return true;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_move_allocator_21(
    allocator: LvalueRef<CxxAllocator<(Vec<libc::c_char>, Value_)>>,
    other: LvalueRef<CxxAllocator<(Vec<libc::c_char>, Value_)>>,
) {
    let allocator = allocator.as_ptr() as *mut CxxAllocator<(Vec<libc::c_char>, Value_)>;
    let other = other.as_ptr() as *mut CxxAllocator<(Vec<libc::c_char>, Value_)>;
    {}
}
pub unsafe fn __cpp2rust_move_allocator_22(
    allocator: LvalueRef<CxxAllocator<(Vec<libc::c_char>, Option<unsafe fn(f64, f64) -> f64>)>>,
    other: LvalueRef<CxxAllocator<(Vec<libc::c_char>, Option<unsafe fn(f64, f64) -> f64>)>>,
) {
    let allocator = allocator.as_ptr()
        as *mut CxxAllocator<(Vec<libc::c_char>, Option<unsafe fn(f64, f64) -> f64>)>;
    let other = other.as_ptr()
        as *mut CxxAllocator<(Vec<libc::c_char>, Option<unsafe fn(f64, f64) -> f64>)>;
    {}
}
pub unsafe fn __cpp2rust_copy_allocator_23(
    allocator: LvalueRef<CxxAllocator<(Vec<libc::c_char>, Value_)>>,
    other: LvalueRef<Const<CxxAllocator<(Vec<libc::c_char>, Value_)>>>,
) {
    let allocator = allocator.as_ptr() as *mut CxxAllocator<(Vec<libc::c_char>, Value_)>;
    let other = other.as_ptr() as *const CxxAllocator<(Vec<libc::c_char>, Value_)>;
    {}
}
pub unsafe fn __cpp2rust_copy_allocator_24(
    allocator: LvalueRef<CxxAllocator<(Vec<libc::c_char>, Option<unsafe fn(f64, f64) -> f64>)>>,
    other: LvalueRef<Const<CxxAllocator<(Vec<libc::c_char>, Option<unsafe fn(f64, f64) -> f64>)>>>,
) {
    let allocator = allocator.as_ptr()
        as *mut CxxAllocator<(Vec<libc::c_char>, Option<unsafe fn(f64, f64) -> f64>)>;
    let other = other.as_ptr()
        as *const CxxAllocator<(Vec<libc::c_char>, Option<unsafe fn(f64, f64) -> f64>)>;
    {}
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_less_void_ {
    __empty: EmptyObject,
}
impl std_less_void_ {
    pub unsafe fn operator_call_1_const_class_std_basic_string_view_char__ref_const_class_std_basic_string_char__ref(
        this: LvalueRef<Const<Self>>,
        a: LvalueRef<Const<std_basic_string_view_char__std_char_traits_char__>>,
        b: LvalueRef<Const<Vec<libc::c_char>>>,
    ) -> bool {
        let this = this.as_ptr() as *const std_less_void_;
        let a = a.as_ptr() as *const std_basic_string_view_char__std_char_traits_char__;
        let b = b.as_ptr() as *const Vec<libc::c_char>;
        return {
            let _a: std_basic_string_view_char__std_char_traits_char__ = *a;
            operator_lt_25(_a, basic_string_convert_26(LvalueRef::bind(b)))
        };
    }
    pub unsafe fn operator_call_1_const_class_std_basic_string_char__ref_const_class_std_basic_string_view_char__ref(
        this: LvalueRef<Const<Self>>,
        a: LvalueRef<Const<Vec<libc::c_char>>>,
        b: LvalueRef<Const<std_basic_string_view_char__std_char_traits_char__>>,
    ) -> bool {
        let this = this.as_ptr() as *const std_less_void_;
        let a = a.as_ptr() as *const Vec<libc::c_char>;
        let b = b.as_ptr() as *const std_basic_string_view_char__std_char_traits_char__;
        return {
            let _a: std_basic_string_view_char__std_char_traits_char__ =
                basic_string_convert_26(LvalueRef::bind(a));
            operator_lt_27(_a, *b)
        };
    }
    pub unsafe fn operator_call_1_const_class_std_basic_string_char__ref_const_class_std_basic_string_char__ref(
        this: LvalueRef<Const<Self>>,
        a: LvalueRef<Const<Vec<libc::c_char>>>,
        b: LvalueRef<Const<Vec<libc::c_char>>>,
    ) -> bool {
        let this = this.as_ptr() as *const std_less_void_;
        let a = a.as_ptr() as *const Vec<libc::c_char>;
        let b = b.as_ptr() as *const Vec<libc::c_char>;
        return (*a).compare_chars((*b).chars()).is_lt();
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_less_std_basic_string_char__ {
    __empty: EmptyObject,
}
impl std_less_std_basic_string_char__ {
    pub unsafe fn operator_call(
        this: LvalueRef<Const<Self>>,
        a: LvalueRef<Const<Vec<libc::c_char>>>,
        b: LvalueRef<Const<Vec<libc::c_char>>>,
    ) -> bool {
        let this = this.as_ptr() as *const std_less_std_basic_string_char__;
        let a = a.as_ptr() as *const Vec<libc::c_char>;
        let b = b.as_ptr() as *const Vec<libc::c_char>;
        return (*a).compare_chars((*b).chars()).is_lt();
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___cpp2rust_key_of_map_std_basic_string_char___Value_ {
    __empty: EmptyObject,
}
impl std___cpp2rust_key_of_map_std_basic_string_char___Value_ {
    pub unsafe fn key(
        value: LvalueRef<Const<(Vec<libc::c_char>, Value_)>>,
    ) -> LvalueRef<Const<Vec<libc::c_char>>> {
        let value = value.as_ptr() as *const (Vec<libc::c_char>, Value_);
        return LvalueRef::bind(&(*value).0);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___cpp2rust_key_of_map_std_basic_string_char___double__ptr__double__double__ {
    __empty: EmptyObject,
}
impl std___cpp2rust_key_of_map_std_basic_string_char___double__ptr__double__double__ {
    pub unsafe fn key(
        value: LvalueRef<Const<(Vec<libc::c_char>, Option<unsafe fn(f64, f64) -> f64>)>>,
    ) -> LvalueRef<Const<Vec<libc::c_char>>> {
        let value =
            value.as_ptr() as *const (Vec<libc::c_char>, Option<unsafe fn(f64, f64) -> f64>);
        return LvalueRef::bind(&(*value).0);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
pub struct std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___Value____std_pair_const_std_basic_string_char___Value___std_allocator_std_pair_const_std_basic_string_char___Value___
{
    pub __node_: *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___Value__,
    pub __allocator_: *mut CxxAllocator<(Vec<libc::c_char>, Value_)>,
}
impl std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___Value____std_pair_const_std_basic_string_char___Value___std_allocator_std_pair_const_std_basic_string_char___Value___ { pub unsafe fn constructor_1(this: *mut Self, ) { this.write(<Self as Default>::default()); } pub unsafe fn constructor_3(this: *mut Self, other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___Value____std_pair_const_std_basic_string_char___Value___std_allocator_std_pair_const_std_basic_string_char___Value___ >, ) { let other =  other.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___Value____std_pair_const_std_basic_string_char___Value___std_allocator_std_pair_const_std_basic_string_char___Value___  ; (&raw mut (*this).__node_).write(( * other ) . __node_ ); (&raw mut (*this).__allocator_).write(( * other ) . __allocator_ ); ( * other ) . __node_ = std::ptr::null_mut() ;
( * other ) . __allocator_ = std::ptr::null_mut() ;
} pub unsafe fn swap ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___Value____std_pair_const_std_basic_string_char___Value___std_allocator_std_pair_const_std_basic_string_char___Value___ >, ) { let this =  this.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___Value____std_pair_const_std_basic_string_char___Value___std_allocator_std_pair_const_std_basic_string_char___Value___  ; let other =  other.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___Value____std_pair_const_std_basic_string_char___Value___std_allocator_std_pair_const_std_basic_string_char___Value___  ; let mut node : *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___Value__ = ( * this ) . __node_ ;
;
;
( * this ) . __node_ = ( * other ) . __node_ ;
( * other ) . __node_ = node ;
let mut allocator : *mut CxxAllocator<(Vec<libc::c_char>, Value_)> = ( * this ) . __allocator_ ;
;
;
( * this ) . __allocator_ = ( * other ) . __allocator_ ;
( * other ) . __allocator_ = allocator ;
} }
impl MoveAssignable for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___Value____std_pair_const_std_basic_string_char___Value___std_allocator_std_pair_const_std_basic_string_char___Value___ { unsafe fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___Value____std_pair_const_std_basic_string_char___Value___std_allocator_std_pair_const_std_basic_string_char___Value___ >, ) -> LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___Value____std_pair_const_std_basic_string_char___Value___std_allocator_std_pair_const_std_basic_string_char___Value___ > { let this =  this.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___Value____std_pair_const_std_basic_string_char___Value___std_allocator_std_pair_const_std_basic_string_char___Value___  ; let other =  other.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___Value____std_pair_const_std_basic_string_char___Value___std_allocator_std_pair_const_std_basic_string_char___Value___  ; object!(taken, std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___Value____std_pair_const_std_basic_string_char___Value___std_allocator_std_pair_const_std_basic_string_char___Value___::constructor_3(RvalueRef::bind(other ))); ;
;
if   ( this ) != (   other   )   { std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___Value____std_pair_const_std_basic_string_char___Value___std_allocator_std_pair_const_std_basic_string_char___Value___::swap ( LvalueRef::bind(this ) , LvalueRef ::bind ( & mut taken ) , ) ;
} return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
impl Destructible for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___Value____std_pair_const_std_basic_string_char___Value___std_allocator_std_pair_const_std_basic_string_char___Value___ { unsafe fn destroy ( this: LvalueRef<Self> , ) { let _noexcept = ::libcc2rs::NoExcept::new(); let this =  this.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___Value____std_pair_const_std_basic_string_char___Value___std_allocator_std_pair_const_std_basic_string_char___Value___  ; if ! ( ( ( * this ) . __node_ ).is_null() ) {   { let _allocator: *const CxxAllocator<(Vec<libc::c_char>, Value_)>  = & ( * ( * this ) . __allocator_ ) ; let _object: *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___Value__  = ( * this ) . __node_ ; __cpp2rust_delete_13 ( LvalueRef ::bind ( _allocator ) , _object , ) }   ;
} { let __p = ( * this ) . __allocator_ ;
if !__p.is_null() { Destructible::destroy(ReferenceBinding::bind_lvalue(__p)) ;
::std::mem::drop(Box::from_raw(__p)) } } ;
} }
impl Default for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___Value____std_pair_const_std_basic_string_char___Value___std_allocator_std_pair_const_std_basic_string_char___Value___ { fn default() -> Self { unsafe { std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___Value____std_pair_const_std_basic_string_char___Value___std_allocator_std_pair_const_std_basic_string_char___Value___ { __node_ : std::ptr::null_mut() , __allocator_ : std::ptr::null_mut() , } } } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
pub struct std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___double__ptr__double__double_____std_pair_const_std_basic_string_char___double__ptr__double__double____std_allocator_std_pair_const_std_basic_string_char___double__ptr__double__double____ { pub __node_ : *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___double__ptr__double__double___ , pub __allocator_ : *mut CxxAllocator<(Vec<libc::c_char>, Option<unsafe fn(f64 ,f64 ,) -> f64 >)> , }
impl std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___double__ptr__double__double_____std_pair_const_std_basic_string_char___double__ptr__double__double____std_allocator_std_pair_const_std_basic_string_char___double__ptr__double__double____ { pub unsafe fn constructor_1(this: *mut Self, ) { this.write(<Self as Default>::default()); } pub unsafe fn constructor_3(this: *mut Self, other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___double__ptr__double__double_____std_pair_const_std_basic_string_char___double__ptr__double__double____std_allocator_std_pair_const_std_basic_string_char___double__ptr__double__double____ >, ) { let other =  other.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___double__ptr__double__double_____std_pair_const_std_basic_string_char___double__ptr__double__double____std_allocator_std_pair_const_std_basic_string_char___double__ptr__double__double____  ; (&raw mut (*this).__node_).write(( * other ) . __node_ ); (&raw mut (*this).__allocator_).write(( * other ) . __allocator_ ); ( * other ) . __node_ = std::ptr::null_mut() ;
( * other ) . __allocator_ = std::ptr::null_mut() ;
} pub unsafe fn swap ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___double__ptr__double__double_____std_pair_const_std_basic_string_char___double__ptr__double__double____std_allocator_std_pair_const_std_basic_string_char___double__ptr__double__double____ >, ) { let this =  this.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___double__ptr__double__double_____std_pair_const_std_basic_string_char___double__ptr__double__double____std_allocator_std_pair_const_std_basic_string_char___double__ptr__double__double____  ; let other =  other.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___double__ptr__double__double_____std_pair_const_std_basic_string_char___double__ptr__double__double____std_allocator_std_pair_const_std_basic_string_char___double__ptr__double__double____  ; let mut node : *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___double__ptr__double__double___ = ( * this ) . __node_ ;
;
;
( * this ) . __node_ = ( * other ) . __node_ ;
( * other ) . __node_ = node ;
let mut allocator : *mut CxxAllocator<(Vec<libc::c_char>, Option<unsafe fn(f64 ,f64 ,) -> f64 >)> = ( * this ) . __allocator_ ;
;
;
( * this ) . __allocator_ = ( * other ) . __allocator_ ;
( * other ) . __allocator_ = allocator ;
} }
impl MoveAssignable for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___double__ptr__double__double_____std_pair_const_std_basic_string_char___double__ptr__double__double____std_allocator_std_pair_const_std_basic_string_char___double__ptr__double__double____ { unsafe fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___double__ptr__double__double_____std_pair_const_std_basic_string_char___double__ptr__double__double____std_allocator_std_pair_const_std_basic_string_char___double__ptr__double__double____ >, ) -> LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___double__ptr__double__double_____std_pair_const_std_basic_string_char___double__ptr__double__double____std_allocator_std_pair_const_std_basic_string_char___double__ptr__double__double____ > { let this =  this.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___double__ptr__double__double_____std_pair_const_std_basic_string_char___double__ptr__double__double____std_allocator_std_pair_const_std_basic_string_char___double__ptr__double__double____  ; let other =  other.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___double__ptr__double__double_____std_pair_const_std_basic_string_char___double__ptr__double__double____std_allocator_std_pair_const_std_basic_string_char___double__ptr__double__double____  ; object!(taken, std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___double__ptr__double__double_____std_pair_const_std_basic_string_char___double__ptr__double__double____std_allocator_std_pair_const_std_basic_string_char___double__ptr__double__double____::constructor_3(RvalueRef::bind(other ))); ;
;
if   ( this ) != (   other   )   { std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___double__ptr__double__double_____std_pair_const_std_basic_string_char___double__ptr__double__double____std_allocator_std_pair_const_std_basic_string_char___double__ptr__double__double____::swap ( LvalueRef::bind(this ) , LvalueRef ::bind ( & mut taken ) , ) ;
} return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
impl Destructible for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___double__ptr__double__double_____std_pair_const_std_basic_string_char___double__ptr__double__double____std_allocator_std_pair_const_std_basic_string_char___double__ptr__double__double____ { unsafe fn destroy ( this: LvalueRef<Self> , ) { let _noexcept = ::libcc2rs::NoExcept::new(); let this =  this.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___double__ptr__double__double_____std_pair_const_std_basic_string_char___double__ptr__double__double____std_allocator_std_pair_const_std_basic_string_char___double__ptr__double__double____  ; if ! ( ( ( * this ) . __node_ ).is_null() ) {   { let _allocator: *const CxxAllocator<(Vec<libc::c_char>, Option<unsafe fn(f64 ,f64 ,) -> f64 >)>  = & ( * ( * this ) . __allocator_ ) ; let _object: *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___double__ptr__double__double___  = ( * this ) . __node_ ; __cpp2rust_delete_14 ( LvalueRef ::bind ( _allocator ) , _object , ) }   ;
} { let __p = ( * this ) . __allocator_ ;
if !__p.is_null() { Destructible::destroy(ReferenceBinding::bind_lvalue(__p)) ;
::std::mem::drop(Box::from_raw(__p)) } } ;
} }
impl Default for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___double__ptr__double__double_____std_pair_const_std_basic_string_char___double__ptr__double__double____std_allocator_std_pair_const_std_basic_string_char___double__ptr__double__double____ { fn default() -> Self { unsafe { std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___double__ptr__double__double_____std_pair_const_std_basic_string_char___double__ptr__double__double____std_allocator_std_pair_const_std_basic_string_char___double__ptr__double__double____ { __node_ : std::ptr::null_mut() , __allocator_ : std::ptr::null_mut() , } } } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(move_assign)]
pub struct std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___Value___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___Value____std_pair_const_std_basic_string_char___Value___std_allocator_std_pair_const_std_basic_string_char___Value____ { pub position : std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___Value___false_ , pub inserted : bool , pub node : std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___Value____std_pair_const_std_basic_string_char___Value___std_allocator_std_pair_const_std_basic_string_char___Value___ , }
impl std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___Value___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___Value____std_pair_const_std_basic_string_char___Value___std_allocator_std_pair_const_std_basic_string_char___Value____ { pub unsafe fn constructor_3(this: *mut Self, _a0: RvalueRef<std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___Value___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___Value____std_pair_const_std_basic_string_char___Value___std_allocator_std_pair_const_std_basic_string_char___Value____ >, ) { let _a0 =  _a0.as_ptr() as *mut std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___Value___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___Value____std_pair_const_std_basic_string_char___Value___std_allocator_std_pair_const_std_basic_string_char___Value____  ; (&raw mut (*this).position).write(( * _a0 ) . position ); (&raw mut (*this).inserted).write(( * _a0 ) . inserted ); std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___Value____std_pair_const_std_basic_string_char___Value___std_allocator_std_pair_const_std_basic_string_char___Value___::constructor_3(&raw mut (*this).node, RvalueRef::bind(& mut ( * _a0 ) . node )) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).node));
 } }); } pub unsafe fn constructor_1(this: *mut Self, ) { this.write(<Self as Default>::default()); } }
impl Default for std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___Value___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___Value____std_pair_const_std_basic_string_char___Value___std_allocator_std_pair_const_std_basic_string_char___Value____ { fn default() -> Self { unsafe { std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___Value___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___Value____std_pair_const_std_basic_string_char___Value___std_allocator_std_pair_const_std_basic_string_char___Value____ { position : <std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___Value___false_ >::default() , inserted : false , node : <std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___Value____std_pair_const_std_basic_string_char___Value___std_allocator_std_pair_const_std_basic_string_char___Value___ >::default() , } } } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(move_assign)]
pub struct std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___double__ptr__double__double____false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___double__ptr__double__double_____std_pair_const_std_basic_string_char___double__ptr__double__double____std_allocator_std_pair_const_std_basic_string_char___double__ptr__double__double_____ { pub position : std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___double__ptr__double__double____false_ , pub inserted : bool , pub node : std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___double__ptr__double__double_____std_pair_const_std_basic_string_char___double__ptr__double__double____std_allocator_std_pair_const_std_basic_string_char___double__ptr__double__double____ , }
impl std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___double__ptr__double__double____false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___double__ptr__double__double_____std_pair_const_std_basic_string_char___double__ptr__double__double____std_allocator_std_pair_const_std_basic_string_char___double__ptr__double__double_____ { pub unsafe fn constructor_3(this: *mut Self, _a0: RvalueRef<std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___double__ptr__double__double____false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___double__ptr__double__double_____std_pair_const_std_basic_string_char___double__ptr__double__double____std_allocator_std_pair_const_std_basic_string_char___double__ptr__double__double_____ >, ) { let _a0 =  _a0.as_ptr() as *mut std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___double__ptr__double__double____false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___double__ptr__double__double_____std_pair_const_std_basic_string_char___double__ptr__double__double____std_allocator_std_pair_const_std_basic_string_char___double__ptr__double__double_____  ; (&raw mut (*this).position).write(( * _a0 ) . position ); (&raw mut (*this).inserted).write(( * _a0 ) . inserted ); std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___double__ptr__double__double_____std_pair_const_std_basic_string_char___double__ptr__double__double____std_allocator_std_pair_const_std_basic_string_char___double__ptr__double__double____::constructor_3(&raw mut (*this).node, RvalueRef::bind(& mut ( * _a0 ) . node )) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).node));
 } }); } pub unsafe fn constructor_1(this: *mut Self, ) { this.write(<Self as Default>::default()); } }
impl Default for std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___double__ptr__double__double____false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___double__ptr__double__double_____std_pair_const_std_basic_string_char___double__ptr__double__double____std_allocator_std_pair_const_std_basic_string_char___double__ptr__double__double_____ { fn default() -> Self { unsafe { std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___double__ptr__double__double____false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___double__ptr__double__double_____std_pair_const_std_basic_string_char___double__ptr__double__double____std_allocator_std_pair_const_std_basic_string_char___double__ptr__double__double_____ { position : <std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___double__ptr__double__double____false_ >::default() , inserted : false , node : <std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___double__ptr__double__double_____std_pair_const_std_basic_string_char___double__ptr__double__double____std_allocator_std_pair_const_std_basic_string_char___double__ptr__double__double____ >::default() , } } } }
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
impl std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___Value__ {
    pub unsafe fn constructor_1_2(
        this: *mut Self,
        args: LvalueRef<Const<(Vec<libc::c_char>, Value_)>>,
    ) {
        let args = args.as_ptr() as *const (Vec<libc::c_char>, Value_);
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
impl std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___Value__ {
    pub unsafe fn constructor_1_3(this: *mut Self, args: RvalueRef<(Vec<libc::c_char>, Value_)>) {
        let args = args.as_ptr() as *mut (Vec<libc::c_char>, Value_);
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
impl std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___Value__ {
    pub unsafe fn constructor_2_1(
        this: *mut Self,
        mut _a0: std___cpp2rust_mapped,
        key: LvalueRef<Const<Vec<libc::c_char>>>,
    ) {
        let key = key.as_ptr() as *const Vec<libc::c_char>;
        (&raw mut (*this).__base).write(<std___cpp2rust_tree_link>::default());
        {
            (&raw mut (*&raw mut (*this).value).0).write((*key).clone());
            Value_::constructor_1(&raw mut (*&raw mut (*this).value).1);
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
#[is_copy_constructible]
#[derive(CppRecord, Destructible)]
pub struct std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___Value__ {
    pub __base: std___cpp2rust_tree_link,
    pub value: (Vec<libc::c_char>, Value_),
}
impl std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___Value__ {
    pub unsafe fn constructor_5(
        this: *mut Self,
        _a0: LvalueRef<
            Const<std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___Value__>,
        >,
    ) {
        let _a0 = _a0.as_ptr()
            as *const std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___Value__;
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
        _a0: RvalueRef<std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___Value__>,
    ) {
        let _a0 = _a0.as_ptr()
            as *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___Value__;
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
impl
    std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___double__ptr__double__double___
{
    pub unsafe fn constructor_1_1(
        this: *mut Self,
        args: LvalueRef<Const<(Vec<libc::c_char>, Option<unsafe fn(f64, f64) -> f64>)>>,
    ) {
        let args = args.as_ptr() as *const (Vec<libc::c_char>, Option<unsafe fn(f64, f64) -> f64>);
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
impl
    std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___double__ptr__double__double___
{
    pub unsafe fn constructor_1_2(
        this: *mut Self,
        args: RvalueRef<(Vec<libc::c_char>, Option<unsafe fn(f64, f64) -> f64>)>,
    ) {
        let args = args.as_ptr() as *mut (Vec<libc::c_char>, Option<unsafe fn(f64, f64) -> f64>);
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
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, Destructible, CopyAssignable, MoveAssignable)]
pub struct std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___double__ptr__double__double___
{
    pub __base: std___cpp2rust_tree_link,
    pub value: (Vec<libc::c_char>, Option<unsafe fn(f64, f64) -> f64>),
}
impl
    std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___double__ptr__double__double___
{
    pub unsafe fn constructor_6(
        this: *mut Self,
        _a0: RvalueRef<std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___double__ptr__double__double___ >,
    ) {
        let _a0 =  _a0.as_ptr() as *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___double__ptr__double__double___  ;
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
pub unsafe fn __cpp2rust_tree_next_29(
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
pub unsafe fn __cpp2rust_tree_previous_30(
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
pub unsafe fn __cpp2rust_tree_replace_31(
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
pub unsafe fn __cpp2rust_tree_rotate_left_32(
    mut header: *mut std___cpp2rust_tree_link,
    mut link: *mut std___cpp2rust_tree_link,
) {
    let mut up: *mut std___cpp2rust_tree_link = (*link).right;
    (*link).right = (*up).left;
    if !(((*up).left).is_null()) {
        (*(*up).left).parent = link;
    }
    __cpp2rust_tree_replace_31(header, link, up);
    (*up).left = link;
    (*link).parent = up;
}
pub unsafe fn __cpp2rust_tree_rotate_right_33(
    mut header: *mut std___cpp2rust_tree_link,
    mut link: *mut std___cpp2rust_tree_link,
) {
    let mut up: *mut std___cpp2rust_tree_link = (*link).left;
    (*link).left = (*up).right;
    if !(((*up).right).is_null()) {
        (*(*up).right).parent = link;
    }
    __cpp2rust_tree_replace_31(header, link, up);
    (*up).right = link;
    (*link).parent = up;
}
pub unsafe fn __cpp2rust_tree_insert_34(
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
                __cpp2rust_tree_rotate_left_32(header, parent);
                link = parent;
                parent = (*link).parent;
            }
            (*parent).red = false;
            (*grandparent).red = true;
            __cpp2rust_tree_rotate_right_33(header, grandparent);
        } else {
            if (link) == ((*parent).left) {
                __cpp2rust_tree_rotate_right_33(header, parent);
                link = parent;
                parent = (*link).parent;
            }
            (*parent).red = false;
            (*grandparent).red = true;
            __cpp2rust_tree_rotate_left_32(header, grandparent);
        }
    }
    (*(*header).parent).red = false;
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___Value___false_ {
    pub __link_: *mut std___cpp2rust_tree_link,
}
impl std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___Value___false_ {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn constructor_2(this: *mut Self, mut link: *mut std___cpp2rust_tree_link) {
        (&raw mut (*this).__link_).write(link);
    }
    pub unsafe fn operator_deref(
        this: LvalueRef<Const<Self>>,
    ) -> LvalueRef<(Vec<libc::c_char>, Value_)> {
        let this =  this.as_ptr() as *const std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___Value___false_  ;
        return LvalueRef::bind(
            &mut (*(derived_ptr!(
                (*this).__link_,
                std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___Value__,
                __base
            )
                as *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___Value__))
                .value,
        );
    }
    pub unsafe fn operator_arrow(this: LvalueRef<Const<Self>>) -> *mut (Vec<libc::c_char>, Value_) {
        let this =  this.as_ptr() as *const std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___Value___false_  ;
        return &mut (*(derived_ptr!(
            (*this).__link_,
            std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___Value__,
            __base
        )
            as *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___Value__))
            .value as *mut (Vec<libc::c_char>, Value_);
    }
    pub unsafe fn operator_inc_6(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___Value___false_>
    {
        let this =  this.as_ptr() as *mut std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___Value___false_  ;
        (*this).__link_ = __cpp2rust_tree_next_29((*this).__link_);
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn operator_post_inc_7(
        this: LvalueRef<Self>,
        mut _a0: i32,
    ) -> std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___Value___false_ {
        let this =  this.as_ptr() as *mut std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___Value___false_  ;
        let mut old : std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___Value___false_ =   * this   ;
        (*this).__link_ = __cpp2rust_tree_next_29((*this).__link_);
        return old;
    }
}
impl IteratorTraits
    for std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___Value___false_
{
    type DifferenceType = isize;
    type ValueType = (Vec<libc::c_char>, Value_);
    type Pointer = *mut (Vec<libc::c_char>, Value_);
    type Reference = LvalueRef<(Vec<libc::c_char>, Value_)>;
    type IteratorCategory = BidirectionalIteratorTag;
}
impl Default
    for std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___Value___false_
{
    fn default() -> Self {
        unsafe {
            std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___Value___false_ {
                __link_: std::ptr::null_mut(),
            }
        }
    }
}
impl std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___Value___true_ {
    pub unsafe fn constructor_3_1(
        this: *mut Self,
        other: LvalueRef<
            Const<
                std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___Value___false_,
            >,
        >,
    ) {
        let other =  other.as_ptr() as *const std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___Value___false_  ;
        (&raw mut (*this).__link_).write((*other).__link_);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___Value___true_ {
    pub __link_: *mut std___cpp2rust_tree_link,
}
impl std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___Value___true_ {}
impl IteratorTraits
    for std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___Value___true_
{
    type DifferenceType = isize;
    type ValueType = (Vec<libc::c_char>, Value_);
    type Pointer = *const (Vec<libc::c_char>, Value_);
    type Reference = LvalueRef<Const<(Vec<libc::c_char>, Value_)>>;
    type IteratorCategory = BidirectionalIteratorTag;
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___double__ptr__double__double____false_
{
    pub __link_: *mut std___cpp2rust_tree_link,
}
impl std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___double__ptr__double__double____false_ { pub unsafe fn constructor_1(this: *mut Self, ) { this.write(<Self as Default>::default()); } pub unsafe fn constructor_2(this: *mut Self, mut link: *mut std___cpp2rust_tree_link , ) { (&raw mut (*this).__link_).write(link ); } pub unsafe fn operator_deref ( this: LvalueRef<Const<Self>> , ) -> LvalueRef<(Vec<libc::c_char>, Option<unsafe fn(f64 ,f64 ,) -> f64 >) > { let this =  this.as_ptr() as *const std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___double__ptr__double__double____false_  ; return LvalueRef ::bind ( & mut ( * (derived_ptr!(( * this ) . __link_ , std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___double__ptr__double__double___, __base) as *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___double__ptr__double__double___ ) ) . value ) ;
} pub unsafe fn operator_inc_6 ( this: LvalueRef<Self> , ) -> LvalueRef<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___double__ptr__double__double____false_ > { let this =  this.as_ptr() as *mut std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___double__ptr__double__double____false_  ; ( * this ) . __link_ = __cpp2rust_tree_next_29 ( ( * this ) . __link_ , ) ;
return LvalueRef ::bind ( & mut ( * this ) ) ;
} pub unsafe fn operator_post_inc_7 ( this: LvalueRef<Self> , mut _a0 : i32 , ) -> std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___double__ptr__double__double____false_ { let this =  this.as_ptr() as *mut std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___double__ptr__double__double____false_  ; let mut old : std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___double__ptr__double__double____false_ =   * this   ;
;
;
( * this ) . __link_ = __cpp2rust_tree_next_29 ( ( * this ) . __link_ , ) ;
return old ;
} }
impl IteratorTraits for std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___double__ptr__double__double____false_ { type DifferenceType = isize ; type ValueType = (Vec<libc::c_char>, Option<unsafe fn(f64 ,f64 ,) -> f64 >) ; type Pointer = *mut (Vec<libc::c_char>, Option<unsafe fn(f64 ,f64 ,) -> f64 >) ; type Reference = LvalueRef<(Vec<libc::c_char>, Option<unsafe fn(f64 ,f64 ,) -> f64 >) >; type IteratorCategory = BidirectionalIteratorTag ; }
impl Default for std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___double__ptr__double__double____false_ { fn default() -> Self { unsafe { std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___double__ptr__double__double____false_ { __link_ : std::ptr::null_mut() , } } } }
impl std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___double__ptr__double__double____true_ { pub unsafe fn constructor_3_1(this: *mut Self, other: LvalueRef<Const<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___double__ptr__double__double____false_ >>, ) { let other =  other.as_ptr() as *const std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___double__ptr__double__double____false_  ; (&raw mut (*this).__link_).write(( * other ) . __link_ ); } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___double__ptr__double__double____true_
{
    pub __link_: *mut std___cpp2rust_tree_link,
}
impl std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___double__ptr__double__double____true_ { pub unsafe fn constructor_2(this: *mut Self, mut link: *mut std___cpp2rust_tree_link , ) { (&raw mut (*this).__link_).write(link ); } pub unsafe fn operator_arrow ( this: LvalueRef<Const<Self>> , ) -> *const (Vec<libc::c_char>, Option<unsafe fn(f64 ,f64 ,) -> f64 >) { let this =  this.as_ptr() as *const std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___double__ptr__double__double____true_  ; return (   &raw mut ( * (derived_ptr!(( * this ) . __link_ , std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___double__ptr__double__double___, __base) as *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___double__ptr__double__double___ ) ) . value as *mut (Vec<libc::c_char>, Option<unsafe fn(f64 ,f64 ,) -> f64 >)   ) .cast_const() ;
} }
impl IteratorTraits for std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___double__ptr__double__double____true_ { type DifferenceType = isize ; type ValueType = (Vec<libc::c_char>, Option<unsafe fn(f64 ,f64 ,) -> f64 >) ; type Pointer = *const (Vec<libc::c_char>, Option<unsafe fn(f64 ,f64 ,) -> f64 >) ; type Reference = LvalueRef<Const<(Vec<libc::c_char>, Option<unsafe fn(f64 ,f64 ,) -> f64 >) >>; type IteratorCategory = BidirectionalIteratorTag ; }
pub unsafe fn operator_ne_35(
    a: LvalueRef<
        Const<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___Value___false_>,
    >,
    b: LvalueRef<
        Const<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___Value___false_>,
    >,
) -> bool {
    let a =  a.as_ptr() as *const std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___Value___false_  ;
    let b =  b.as_ptr() as *const std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___Value___false_  ;
    return ((*a).__link_) != ((*b).__link_);
}
pub unsafe fn operator_ne_36(
    a: LvalueRef<Const<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___double__ptr__double__double____true_ >>,
    b: LvalueRef<Const<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___double__ptr__double__double____true_ >>,
) -> bool {
    let a =  a.as_ptr() as *const std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___double__ptr__double__double____true_  ;
    let b =  b.as_ptr() as *const std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___double__ptr__double__double____true_  ;
    return ((*a).__link_) != ((*b).__link_);
}
pub unsafe fn operator_ne_37(
    a: LvalueRef<Const<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___double__ptr__double__double____false_ >>,
    b: LvalueRef<Const<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___double__ptr__double__double____false_ >>,
) -> bool {
    let a =  a.as_ptr() as *const std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___double__ptr__double__double____false_  ;
    let b =  b.as_ptr() as *const std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___double__ptr__double__double____false_  ;
    return ((*a).__link_) != ((*b).__link_);
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord)]
pub struct std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___Value___std___cpp2rust_key_of_map_std_basic_string_char___Value___std_less_void___std_allocator_std_pair_const_std_basic_string_char___Value____true_
{
    header_: *mut std___cpp2rust_tree_link,
    size_: usize,
    compare_: std_less_void_,
    allocator_: CxxAllocator<(Vec<libc::c_char>, Value_)>,
}
impl std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___Value___std___cpp2rust_key_of_map_std_basic_string_char___Value___std_less_void___std_allocator_std_pair_const_std_basic_string_char___Value____true_ { pub unsafe fn constructor_1(this: *mut Self, ) { (&raw mut (*this).header_).write( Box::leak(Box::<std___cpp2rust_tree_link >::new(<std___cpp2rust_tree_link >::default() )) as *mut std___cpp2rust_tree_link   ); (&raw mut (*this).size_).write(0_usize ); (&raw mut (*this).compare_).write(<std_less_void_ >::default() ); (&raw mut (*this).allocator_).write(CxxAllocator::zero_init() ); let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).allocator_));
 } }); std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___Value___std___cpp2rust_key_of_map_std_basic_string_char___Value___std_less_void___std_allocator_std_pair_const_std_basic_string_char___Value____true_::__reset ( LvalueRef::bind(this ) , ) ;
} pub unsafe fn constructor_10(this: *mut Self, other: LvalueRef<Const<std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___Value___std___cpp2rust_key_of_map_std_basic_string_char___Value___std_less_void___std_allocator_std_pair_const_std_basic_string_char___Value____true_ >>, ) { let other =  other.as_ptr() as *const std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___Value___std___cpp2rust_key_of_map_std_basic_string_char___Value___std_less_void___std_allocator_std_pair_const_std_basic_string_char___Value____true_  ; (&raw mut (*this).header_).write( Box::leak(Box::<std___cpp2rust_tree_link >::new(<std___cpp2rust_tree_link >::default() )) as *mut std___cpp2rust_tree_link   ); (&raw mut (*this).size_).write(0_usize ); (&raw mut (*this).compare_).write(( * other ) . compare_ ); __cpp2rust_copied_15 ( &raw mut (*this).allocator_ , LvalueRef ::bind ( & ( * other ) . allocator_ ) , ) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).allocator_));
 } }); std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___Value___std___cpp2rust_key_of_map_std_basic_string_char___Value___std_less_void___std_allocator_std_pair_const_std_basic_string_char___Value____true_::__reset ( LvalueRef::bind(this ) , ) ;
std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___Value___std___cpp2rust_key_of_map_std_basic_string_char___Value___std_less_void___std_allocator_std_pair_const_std_basic_string_char___Value____true_::__copy_from ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
} pub unsafe fn constructor_12(this: *mut Self, other: RvalueRef<std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___Value___std___cpp2rust_key_of_map_std_basic_string_char___Value___std_less_void___std_allocator_std_pair_const_std_basic_string_char___Value____true_ >, ) { let other =  other.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___Value___std___cpp2rust_key_of_map_std_basic_string_char___Value___std_less_void___std_allocator_std_pair_const_std_basic_string_char___Value____true_  ; (&raw mut (*this).header_).write(( * other ) . header_ ); (&raw mut (*this).size_).write(( * other ) . size_ ); (&raw mut (*this).compare_).write(( * other ) . compare_ ); (&raw mut (*this).allocator_).write(Default::default() ); let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).allocator_));
 } }); ( * other ) . header_ =  Box::leak(Box::<std___cpp2rust_tree_link >::new(<std___cpp2rust_tree_link >::default() )) as *mut std___cpp2rust_tree_link   ;
std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___Value___std___cpp2rust_key_of_map_std_basic_string_char___Value___std_less_void___std_allocator_std_pair_const_std_basic_string_char___Value____true_::__reset ( LvalueRef::bind(&raw mut ( * other ) ) , ) ;
} pub unsafe fn begin_18 ( this: LvalueRef<Self> , ) -> std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___Value___false_ { let this =  this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___Value___std___cpp2rust_key_of_map_std_basic_string_char___Value___std_less_void___std_allocator_std_pair_const_std_basic_string_char___Value____true_  ; return { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___Value___false_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___Value___false_::constructor_2(&raw mut __v, ( * ( * this ) . header_ ) . left ) ;
__v } ;
} pub unsafe fn end_21 ( this: LvalueRef<Self> , ) -> std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___Value___false_ { let this =  this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___Value___std___cpp2rust_key_of_map_std_basic_string_char___Value___std_less_void___std_allocator_std_pair_const_std_basic_string_char___Value____true_  ; return { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___Value___false_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___Value___false_::constructor_2(&raw mut __v, ( * this ) . header_ ) ;
__v } ;
} pub unsafe fn clear ( this: LvalueRef<Self> , ) { let _noexcept = ::libcc2rs::NoExcept::new(); let this =  this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___Value___std___cpp2rust_key_of_map_std_basic_string_char___Value___std_less_void___std_allocator_std_pair_const_std_basic_string_char___Value____true_  ;   { let _link: *mut std___cpp2rust_tree_link  = ( * ( * this ) . header_ ) . parent ; std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___Value___std___cpp2rust_key_of_map_std_basic_string_char___Value___std_less_void___std_allocator_std_pair_const_std_basic_string_char___Value____true_::__destroy ( LvalueRef::bind(this ) , _link , ) }   ;
std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___Value___std___cpp2rust_key_of_map_std_basic_string_char___Value___std_less_void___std_allocator_std_pair_const_std_basic_string_char___Value____true_::__reset ( LvalueRef::bind(this ) , ) ;
} pub unsafe fn lower_bound_60 ( this: LvalueRef<Self> , key: LvalueRef<Const<Vec<libc::c_char> >>, ) -> std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___Value___false_ { let this =  this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___Value___std___cpp2rust_key_of_map_std_basic_string_char___Value___std_less_void___std_allocator_std_pair_const_std_basic_string_char___Value____true_  ; let key =  key.as_ptr() as *const Vec<libc::c_char>  ; return { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___Value___false_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___Value___false_::constructor_2(&raw mut __v, std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___Value___std___cpp2rust_key_of_map_std_basic_string_char___Value___std_less_void___std_allocator_std_pair_const_std_basic_string_char___Value____true_::__lower_bound_81_class_std_basic_string_char_ ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind ( key ) , ) ) ;
__v } ;
} unsafe fn __delete ( this: LvalueRef<Const<Self>> , mut node : *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___Value__ , ) { let this =  this.as_ptr() as *const std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___Value___std___cpp2rust_key_of_map_std_basic_string_char___Value___std_less_void___std_allocator_std_pair_const_std_basic_string_char___Value____true_  ; __cpp2rust_delete_13 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , node , ) ;
} unsafe fn __take ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___Value___std___cpp2rust_key_of_map_std_basic_string_char___Value___std_less_void___std_allocator_std_pair_const_std_basic_string_char___Value____true_ >, ) { let this =  this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___Value___std___cpp2rust_key_of_map_std_basic_string_char___Value___std_less_void___std_allocator_std_pair_const_std_basic_string_char___Value____true_  ; let other =  other.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___Value___std___cpp2rust_key_of_map_std_basic_string_char___Value___std_less_void___std_allocator_std_pair_const_std_basic_string_char___Value____true_  ; if   { let _a: *const CxxAllocator<(Vec<libc::c_char>, Value_)>  = & ( * this ) . allocator_ ; let _b: *const CxxAllocator<(Vec<libc::c_char>, Value_)>  = & ( * other ) . allocator_ ; __cpp2rust_same_allocator_17 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( _b ) , ) }   { swap((& mut ( * this ) . header_ ).bind_lvalue(), (& mut ( * other ) . header_ ).bind_lvalue()) ;
swap(((& mut ( * this ) . size_  as *mut usize).cast::<u64>()).bind_lvalue(), ((& mut ( * other ) . size_  as *mut usize).cast::<u64>()).bind_lvalue()) ;
;
return ;
;
} { let mut position : std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___Value___false_ = std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___Value___std___cpp2rust_key_of_map_std_basic_string_char___Value___std_less_void___std_allocator_std_pair_const_std_basic_string_char___Value____true_::begin_18 ( LvalueRef::bind(&raw mut ( * other ) ) , ) ;
;
;
'loop_: while { temporary!(__tmp_0: std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___Value___false_ = ZeroInitialization::zero_init());  { let _a: *const std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___Value___false_  = & position ; temporary!(__tmp_0 = std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___Value___std___cpp2rust_key_of_map_std_basic_string_char___Value___std_less_void___std_allocator_std_pair_const_std_basic_string_char___Value____true_::end_21 ( LvalueRef::bind(&raw mut ( * other ) ) , ) ); operator_ne_35 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( & mut __tmp_0 ) , ) }   } { 'for_body: { { temporary!(__tmp_1: std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___Value___false_ = ZeroInitialization::zero_init());  { let __object = this ; let _hint: std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___Value___true_  = { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___Value___true_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___Value___true_::constructor_3_1(&raw mut __v, LvalueRef::bind(temporary!(__tmp_1 = std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___Value___std___cpp2rust_key_of_map_std_basic_string_char___Value___std_less_void___std_allocator_std_pair_const_std_basic_string_char___Value____true_::end_21 ( LvalueRef::bind(this ) , ) ) )) ;
__v } ; let _node: *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___Value__  = std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___Value___std___cpp2rust_key_of_map_std_basic_string_char___Value___std_less_void___std_allocator_std_pair_const_std_basic_string_char___Value____true_::__new_77_struct_std_pair_const_class_std_basic_string_char___struct_Value_ ( LvalueRef::bind(( this ) .cast_const() ) , RvalueRef ::bind ( & mut ( * ((std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___Value___false_ :: operator_deref ( LvalueRef::bind(&raw const position ) , ) ).as_ptr() as *mut (Vec<libc::c_char>, Value_) ) ) ) , ) ; std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___Value___std___cpp2rust_key_of_map_std_basic_string_char___Value___std_less_void___std_allocator_std_pair_const_std_basic_string_char___Value____true_::__insert_hint ( LvalueRef::bind(__object) , _hint , _node , ) }   } ;
} std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___Value___false_ :: operator_inc_6 ( LvalueRef::bind(&raw mut position ) , ) ;
} } std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___Value___std___cpp2rust_key_of_map_std_basic_string_char___Value___std_less_void___std_allocator_std_pair_const_std_basic_string_char___Value____true_::clear ( LvalueRef::bind(&raw mut ( * other ) ) , ) ;
} unsafe fn __key ( mut link : *const std___cpp2rust_tree_link , ) -> LvalueRef<Const<Vec<libc::c_char> >> { return LvalueRef ::bind (  (std___cpp2rust_key_of_map_std_basic_string_char___Value_::key ( LvalueRef ::bind ( & ( * (derived_ptr!(link , std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___Value__, __base) as *const std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___Value__ ) ) . value ) , ) ).as_ptr() as *const Vec<libc::c_char>   ) ;
} unsafe fn __unique_parent ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<Vec<libc::c_char> >>, ) -> *mut std___cpp2rust_tree_link { let this =  this.as_ptr() as *const std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___Value___std___cpp2rust_key_of_map_std_basic_string_char___Value___std_less_void___std_allocator_std_pair_const_std_basic_string_char___Value____true_  ; let key =  key.as_ptr() as *const Vec<libc::c_char>  ; let mut parent : *mut std___cpp2rust_tree_link = ( * this ) . header_ ;
;
;
let mut link : *mut std___cpp2rust_tree_link = ( * ( * this ) . header_ ) . parent ;
;
;
let mut left : bool = true ;
;
;
'loop_: while ! ( ( link ).is_null() ) { parent = link ;
left = std_less_void_ :: operator_call_1_const_class_std_basic_string_char__ref_const_class_std_basic_string_char__ref ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind ( key ) , LvalueRef ::bind (  (std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___Value___std___cpp2rust_key_of_map_std_basic_string_char___Value___std_less_void___std_allocator_std_pair_const_std_basic_string_char___Value____true_::__key ( ( link ) .cast_const() , ) ).as_ptr() as *const Vec<libc::c_char>   ) , ) ;
link = if left { ( * link ) . left } else { ( * link ) . right } ;
} let mut previous : *mut std___cpp2rust_tree_link = parent ;
;
;
if left { if   ( parent ) == ( ( * ( * this ) . header_ ) . left )   { return parent ;
} previous = __cpp2rust_tree_previous_30 ( parent , ) ;
} return if std_less_void_ :: operator_call_1_const_class_std_basic_string_char__ref_const_class_std_basic_string_char__ref ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind (  (std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___Value___std___cpp2rust_key_of_map_std_basic_string_char___Value___std_less_void___std_allocator_std_pair_const_std_basic_string_char___Value____true_::__key ( ( previous ) .cast_const() , ) ).as_ptr() as *const Vec<libc::c_char>   ) , LvalueRef ::bind ( key ) , ) { parent } else { std::ptr::null_mut() } ;
} unsafe fn __attach ( this: LvalueRef<Self> , mut parent : *mut std___cpp2rust_tree_link , mut node : *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___Value__ , ) -> std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___Value___false_ { let this =  this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___Value___std___cpp2rust_key_of_map_std_basic_string_char___Value___std_less_void___std_allocator_std_pair_const_std_basic_string_char___Value____true_  ; let mut left : bool = (   ( parent ) == ( ( * this ) . header_ )   ) || ( std_less_void_ :: operator_call_1_const_class_std_basic_string_char__ref_const_class_std_basic_string_char__ref ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind (  (std___cpp2rust_key_of_map_std_basic_string_char___Value_::key ( LvalueRef ::bind ( & ( * node ) . value ) , ) ).as_ptr() as *const Vec<libc::c_char>   ) , LvalueRef ::bind (  (std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___Value___std___cpp2rust_key_of_map_std_basic_string_char___Value___std_less_void___std_allocator_std_pair_const_std_basic_string_char___Value____true_::__key ( ( parent ) .cast_const() , ) ).as_ptr() as *const Vec<libc::c_char>   ) , ) ) ;
;
;
__cpp2rust_tree_insert_34 ( ( * this ) . header_ , parent , left ,  base_ptr!(node , __base) as *mut std___cpp2rust_tree_link   , ) ;
( * this ) . size_ .prefix_inc() ;
return { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___Value___false_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___Value___false_::constructor_2(&raw mut __v,  base_ptr!(node , __base) as *mut std___cpp2rust_tree_link   ) ;
__v } ;
} unsafe fn __insert_node ( this: LvalueRef<Self> , __return: *mut (std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___Value___false_, bool) , mut node : *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___Value__ , ) { let this =  this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___Value___std___cpp2rust_key_of_map_std_basic_string_char___Value___std_less_void___std_allocator_std_pair_const_std_basic_string_char___Value____true_  ; { let mut parent : *mut std___cpp2rust_tree_link = std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___Value___std___cpp2rust_key_of_map_std_basic_string_char___Value___std_less_void___std_allocator_std_pair_const_std_basic_string_char___Value____true_::__unique_parent ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind (  (std___cpp2rust_key_of_map_std_basic_string_char___Value_::key ( LvalueRef ::bind ( & ( * node ) . value ) , ) ).as_ptr() as *const Vec<libc::c_char>   ) , ) ;
;
;
if ( parent ).is_null() { let mut position : std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___Value___false_ = std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___Value___std___cpp2rust_key_of_map_std_basic_string_char___Value___std_less_void___std_allocator_std_pair_const_std_basic_string_char___Value____true_::lower_bound_60 ( LvalueRef::bind(this ) , LvalueRef ::bind (  (std___cpp2rust_key_of_map_std_basic_string_char___Value_::key ( LvalueRef ::bind ( & ( * node ) . value ) , ) ).as_ptr() as *const Vec<libc::c_char>   ) , ) ;
;
;
std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___Value___std___cpp2rust_key_of_map_std_basic_string_char___Value___std_less_void___std_allocator_std_pair_const_std_basic_string_char___Value____true_::__delete ( LvalueRef::bind(( this ) .cast_const() ) , node , ) ;
__return .write ( ( position  ,  false  ) ) ;
return ;
;
} __return .write ( ( std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___Value___std___cpp2rust_key_of_map_std_basic_string_char___Value___std_less_void___std_allocator_std_pair_const_std_basic_string_char___Value____true_::__attach ( LvalueRef::bind(this ) , parent , node , )  ,  true  ) ) ;
return ;
;
} panic!("ub: non-void function does not return a value") } unsafe fn __insert_hint ( this: LvalueRef<Self> , mut hint : std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___Value___true_ , mut node : *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___Value__ , ) -> std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___Value___false_ { let this =  this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___Value___std___cpp2rust_key_of_map_std_basic_string_char___Value___std_less_void___std_allocator_std_pair_const_std_basic_string_char___Value____true_  ; { return { temporary!(__tmp_2: (std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___Value___false_, bool) = ZeroInitialization::zero_init());( *temporary!(__tmp_2, std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___Value___std___cpp2rust_key_of_map_std_basic_string_char___Value___std_less_void___std_allocator_std_pair_const_std_basic_string_char___Value____true_::__insert_node ( LvalueRef::bind(this ) , &raw mut __tmp_2 , node , ) )   ).0 } ;
} panic!("ub: non-void function does not return a value") } unsafe fn __reset ( this: LvalueRef<Self> , ) { let this =  this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___Value___std___cpp2rust_key_of_map_std_basic_string_char___Value___std_less_void___std_allocator_std_pair_const_std_basic_string_char___Value____true_  ; ( * ( * this ) . header_ ) . parent = std::ptr::null_mut() ;
( * ( * this ) . header_ ) . left = ( * this ) . header_ ;
( * ( * this ) . header_ ) . right = ( * this ) . header_ ;
( * this ) . size_ = 0_usize ;
} unsafe fn __destroy ( this: LvalueRef<Self> , mut link : *mut std___cpp2rust_tree_link , ) { let this =  this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___Value___std___cpp2rust_key_of_map_std_basic_string_char___Value___std_less_void___std_allocator_std_pair_const_std_basic_string_char___Value____true_  ; 'loop_: while ! ( ( link ).is_null() ) { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___Value___std___cpp2rust_key_of_map_std_basic_string_char___Value___std_less_void___std_allocator_std_pair_const_std_basic_string_char___Value____true_::__destroy ( LvalueRef::bind(this ) , ( * link ) . right , ) ;
let mut left : *mut std___cpp2rust_tree_link = ( * link ) . left ;
;
;
std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___Value___std___cpp2rust_key_of_map_std_basic_string_char___Value___std_less_void___std_allocator_std_pair_const_std_basic_string_char___Value____true_::__delete ( LvalueRef::bind(( this ) .cast_const() ) ,  derived_ptr!(link , std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___Value__, __base) as *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___Value__   , ) ;
link = left ;
} } unsafe fn __copy ( this: LvalueRef<Self> , mut from : *const std___cpp2rust_tree_link , mut parent : *mut std___cpp2rust_tree_link , ) -> *mut std___cpp2rust_tree_link { let this =  this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___Value___std___cpp2rust_key_of_map_std_basic_string_char___Value___std_less_void___std_allocator_std_pair_const_std_basic_string_char___Value____true_  ; let mut top : *mut std___cpp2rust_tree_link = std::ptr::null_mut() ;
;
;
'loop_: while ! ( ( from ).is_null() ) { let mut link : *mut std___cpp2rust_tree_link =  base_ptr!(std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___Value___std___cpp2rust_key_of_map_std_basic_string_char___Value___std_less_void___std_allocator_std_pair_const_std_basic_string_char___Value____true_::__new_77_const_struct_std_pair_const_class_std_basic_string_char___struct_Value__ref ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind ( & ( * (derived_ptr!(from , std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___Value__, __base) as *const std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___Value__ ) ) . value ) , ) , __base) as *mut std___cpp2rust_tree_link   ;
;
;
( * link ) . red = ( * from ) . red ;
( * link ) . parent = parent ;
if ( top ).is_null() { top = link ;
} else { ( * parent ) . left = link ;
} ( * link ) . right = std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___Value___std___cpp2rust_key_of_map_std_basic_string_char___Value___std_less_void___std_allocator_std_pair_const_std_basic_string_char___Value____true_::__copy ( LvalueRef::bind(this ) , ( ( * from ) . right ) .cast_const() , link , ) ;
parent = link ;
from = ( ( * from ) . left ) .cast_const() ;
} return top ;
} unsafe fn __copy_from ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___Value___std___cpp2rust_key_of_map_std_basic_string_char___Value___std_less_void___std_allocator_std_pair_const_std_basic_string_char___Value____true_ >>, ) { let this =  this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___Value___std___cpp2rust_key_of_map_std_basic_string_char___Value___std_less_void___std_allocator_std_pair_const_std_basic_string_char___Value____true_  ; let other =  other.as_ptr() as *const std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___Value___std___cpp2rust_key_of_map_std_basic_string_char___Value___std_less_void___std_allocator_std_pair_const_std_basic_string_char___Value____true_  ; if   ( ( * other ) . size_ ) == ( 0_usize )   { ;
return ;
;
} ( * ( * this ) . header_ ) . parent =   { let _from: *const std___cpp2rust_tree_link  = ( ( * ( * other ) . header_ ) . parent ) .cast_const() ; let _parent: *mut std___cpp2rust_tree_link  = ( * this ) . header_ ; std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___Value___std___cpp2rust_key_of_map_std_basic_string_char___Value___std_less_void___std_allocator_std_pair_const_std_basic_string_char___Value____true_::__copy ( LvalueRef::bind(this ) , _from , _parent , ) }   ;
( * ( * this ) . header_ ) . left = ( * ( * this ) . header_ ) . parent ;
'loop_: while ! ( ( ( * ( * ( * this ) . header_ ) . left ) . left ).is_null() ) { ( * ( * this ) . header_ ) . left = ( * ( * ( * this ) . header_ ) . left ) . left ;
} ( * ( * this ) . header_ ) . right = ( * ( * this ) . header_ ) . parent ;
'loop_: while ! ( ( ( * ( * ( * this ) . header_ ) . right ) . right ).is_null() ) { ( * ( * this ) . header_ ) . right = ( * ( * ( * this ) . header_ ) . right ) . right ;
} ( * this ) . size_ = ( * other ) . size_ ;
} pub unsafe fn find_66_class_std_basic_string_view_char__struct_std_less_void__struct_std___is_transparent ( this: LvalueRef<Self> , key: LvalueRef<Const<std_basic_string_view_char__std_char_traits_char__ >>, ) -> std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___Value___false_ { let this =  this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___Value___std___cpp2rust_key_of_map_std_basic_string_char___Value___std_less_void___std_allocator_std_pair_const_std_basic_string_char___Value____true_  ; let key =  key.as_ptr() as *const std_basic_string_view_char__std_char_traits_char__  ; return { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___Value___false_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___Value___false_::constructor_2(&raw mut __v, std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___Value___std___cpp2rust_key_of_map_std_basic_string_char___Value___std_less_void___std_allocator_std_pair_const_std_basic_string_char___Value____true_::__find_83_class_std_basic_string_view_char_ ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind ( key ) , ) ) ;
__v } ;
} unsafe fn __new_77_struct_std___cpp2rust_mapped_const_class_std_basic_string_char__ref ( this: LvalueRef<Const<Self>> , args_0: RvalueRef<std___cpp2rust_mapped >, args_1: LvalueRef<Const<Vec<libc::c_char> >>, ) -> *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___Value__ { let this =  this.as_ptr() as *const std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___Value___std___cpp2rust_key_of_map_std_basic_string_char___Value___std_less_void___std_allocator_std_pair_const_std_basic_string_char___Value____true_  ; let args_0 =  args_0.as_ptr() as *mut std___cpp2rust_mapped  ; let args_1 =  args_1.as_ptr() as *const Vec<libc::c_char>  ; return __cpp2rust_new_node_8 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , RvalueRef ::bind ( args_0 ) , LvalueRef ::bind ( args_1 ) , ) ;
} unsafe fn __new_77_const_struct_std_pair_const_class_std_basic_string_char___struct_Value__ref ( this: LvalueRef<Const<Self>> , args: LvalueRef<Const<(Vec<libc::c_char>, Value_) >>, ) -> *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___Value__ { let this =  this.as_ptr() as *const std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___Value___std___cpp2rust_key_of_map_std_basic_string_char___Value___std_less_void___std_allocator_std_pair_const_std_basic_string_char___Value____true_  ; let args =  args.as_ptr() as *const (Vec<libc::c_char>, Value_)  ; return __cpp2rust_new_node_10 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , LvalueRef ::bind ( args ) , ) ;
} unsafe fn __new_77_struct_std_pair_const_class_std_basic_string_char___struct_Value_ ( this: LvalueRef<Const<Self>> , args: RvalueRef<(Vec<libc::c_char>, Value_) >, ) -> *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___Value__ { let this =  this.as_ptr() as *const std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___Value___std___cpp2rust_key_of_map_std_basic_string_char___Value___std_less_void___std_allocator_std_pair_const_std_basic_string_char___Value____true_  ; let args =  args.as_ptr() as *mut (Vec<libc::c_char>, Value_)  ; return __cpp2rust_new_node_11 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , RvalueRef ::bind ( args ) , ) ;
} unsafe fn __lower_bound_81_class_std_basic_string_view_char_ ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<std_basic_string_view_char__std_char_traits_char__ >>, ) -> *mut std___cpp2rust_tree_link { let this =  this.as_ptr() as *const std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___Value___std___cpp2rust_key_of_map_std_basic_string_char___Value___std_less_void___std_allocator_std_pair_const_std_basic_string_char___Value____true_  ; let key =  key.as_ptr() as *const std_basic_string_view_char__std_char_traits_char__  ; let mut bound : *mut std___cpp2rust_tree_link = ( * this ) . header_ ;
;
;
let mut link : *mut std___cpp2rust_tree_link = ( * ( * this ) . header_ ) . parent ;
;
;
'loop_: while ! ( ( link ).is_null() ) { if ! ( std_less_void_ :: operator_call_1_const_class_std_basic_string_char__ref_const_class_std_basic_string_view_char__ref ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind (  (std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___Value___std___cpp2rust_key_of_map_std_basic_string_char___Value___std_less_void___std_allocator_std_pair_const_std_basic_string_char___Value____true_::__key ( ( link ) .cast_const() , ) ).as_ptr() as *const Vec<libc::c_char>   ) , LvalueRef ::bind ( key ) , ) ) { bound = link ;
link = ( * link ) . left ;
} else { link = ( * link ) . right ;
} } return bound ;
} unsafe fn __lower_bound_81_class_std_basic_string_char_ ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<Vec<libc::c_char> >>, ) -> *mut std___cpp2rust_tree_link { let this =  this.as_ptr() as *const std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___Value___std___cpp2rust_key_of_map_std_basic_string_char___Value___std_less_void___std_allocator_std_pair_const_std_basic_string_char___Value____true_  ; let key =  key.as_ptr() as *const Vec<libc::c_char>  ; let mut bound : *mut std___cpp2rust_tree_link = ( * this ) . header_ ;
;
;
let mut link : *mut std___cpp2rust_tree_link = ( * ( * this ) . header_ ) . parent ;
;
;
'loop_: while ! ( ( link ).is_null() ) { if ! ( std_less_void_ :: operator_call_1_const_class_std_basic_string_char__ref_const_class_std_basic_string_char__ref ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind (  (std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___Value___std___cpp2rust_key_of_map_std_basic_string_char___Value___std_less_void___std_allocator_std_pair_const_std_basic_string_char___Value____true_::__key ( ( link ) .cast_const() , ) ).as_ptr() as *const Vec<libc::c_char>   ) , LvalueRef ::bind ( key ) , ) ) { bound = link ;
link = ( * link ) . left ;
} else { link = ( * link ) . right ;
} } return bound ;
} unsafe fn __find_83_class_std_basic_string_view_char_ ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<std_basic_string_view_char__std_char_traits_char__ >>, ) -> *mut std___cpp2rust_tree_link { let this =  this.as_ptr() as *const std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___Value___std___cpp2rust_key_of_map_std_basic_string_char___Value___std_less_void___std_allocator_std_pair_const_std_basic_string_char___Value____true_  ; let key =  key.as_ptr() as *const std_basic_string_view_char__std_char_traits_char__  ; let mut bound : *mut std___cpp2rust_tree_link = std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___Value___std___cpp2rust_key_of_map_std_basic_string_char___Value___std_less_void___std_allocator_std_pair_const_std_basic_string_char___Value____true_::__lower_bound_81_class_std_basic_string_view_char_ ( LvalueRef::bind(this ) , LvalueRef ::bind ( key ) , ) ;
;
;
return if (   ( bound ) == ( ( * this ) . header_ )   ) || ( std_less_void_ :: operator_call_1_const_class_std_basic_string_view_char__ref_const_class_std_basic_string_char__ref ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind ( key ) , LvalueRef ::bind (  (std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___Value___std___cpp2rust_key_of_map_std_basic_string_char___Value___std_less_void___std_allocator_std_pair_const_std_basic_string_char___Value____true_::__key ( ( bound ) .cast_const() , ) ).as_ptr() as *const Vec<libc::c_char>   ) , ) ) { ( * this ) . header_ } else { bound } ;
} }
impl Destructible for std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___Value___std___cpp2rust_key_of_map_std_basic_string_char___Value___std_less_void___std_allocator_std_pair_const_std_basic_string_char___Value____true_ { unsafe fn destroy ( this: LvalueRef<Self> , ) { let _noexcept = ::libcc2rs::NoExcept::new(); let this =  this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___Value___std___cpp2rust_key_of_map_std_basic_string_char___Value___std_less_void___std_allocator_std_pair_const_std_basic_string_char___Value____true_  ;   { let _link: *mut std___cpp2rust_tree_link  = ( * ( * this ) . header_ ) . parent ; std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___Value___std___cpp2rust_key_of_map_std_basic_string_char___Value___std_less_void___std_allocator_std_pair_const_std_basic_string_char___Value____true_::__destroy ( LvalueRef::bind(this ) , _link , ) }   ;
{ let __p = ( * this ) . header_ ;
if !__p.is_null() { ::std::mem::drop(Box::from_raw(__p)) } } ;
Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).allocator_));
} }
impl CopyAssignable for std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___Value___std___cpp2rust_key_of_map_std_basic_string_char___Value___std_less_void___std_allocator_std_pair_const_std_basic_string_char___Value____true_ { unsafe fn copy_assign ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___Value___std___cpp2rust_key_of_map_std_basic_string_char___Value___std_less_void___std_allocator_std_pair_const_std_basic_string_char___Value____true_ >>, ) -> LvalueRef<std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___Value___std___cpp2rust_key_of_map_std_basic_string_char___Value___std_less_void___std_allocator_std_pair_const_std_basic_string_char___Value____true_ > { let this =  this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___Value___std___cpp2rust_key_of_map_std_basic_string_char___Value___std_less_void___std_allocator_std_pair_const_std_basic_string_char___Value____true_  ; let other =  other.as_ptr() as *const std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___Value___std___cpp2rust_key_of_map_std_basic_string_char___Value___std_less_void___std_allocator_std_pair_const_std_basic_string_char___Value____true_  ; if   ( ( this ) .cast_const() ) != (   other   )   { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___Value___std___cpp2rust_key_of_map_std_basic_string_char___Value___std_less_void___std_allocator_std_pair_const_std_basic_string_char___Value____true_::clear ( LvalueRef::bind(this ) , ) ;
_ = ( &raw const ( * this ) . compare_ , ( * other ) . compare_ ) ;
  { let _allocator: *mut CxxAllocator<(Vec<libc::c_char>, Value_)>  = & mut ( * this ) . allocator_ ; let _other: *const CxxAllocator<(Vec<libc::c_char>, Value_)>  = & ( * other ) . allocator_ ; __cpp2rust_copy_allocator_23 ( LvalueRef ::bind ( _allocator ) , LvalueRef ::bind ( _other ) , ) }   ;
std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___Value___std___cpp2rust_key_of_map_std_basic_string_char___Value___std_less_void___std_allocator_std_pair_const_std_basic_string_char___Value____true_::__copy_from ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
} return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
impl MoveAssignable for std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___Value___std___cpp2rust_key_of_map_std_basic_string_char___Value___std_less_void___std_allocator_std_pair_const_std_basic_string_char___Value____true_ { unsafe fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___Value___std___cpp2rust_key_of_map_std_basic_string_char___Value___std_less_void___std_allocator_std_pair_const_std_basic_string_char___Value____true_ >, ) -> LvalueRef<std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___Value___std___cpp2rust_key_of_map_std_basic_string_char___Value___std_less_void___std_allocator_std_pair_const_std_basic_string_char___Value____true_ > { let this =  this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___Value___std___cpp2rust_key_of_map_std_basic_string_char___Value___std_less_void___std_allocator_std_pair_const_std_basic_string_char___Value____true_  ; let other =  other.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___Value___std___cpp2rust_key_of_map_std_basic_string_char___Value___std_less_void___std_allocator_std_pair_const_std_basic_string_char___Value____true_  ; if   ( this ) != (   other   )   { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___Value___std___cpp2rust_key_of_map_std_basic_string_char___Value___std_less_void___std_allocator_std_pair_const_std_basic_string_char___Value____true_::clear ( LvalueRef::bind(this ) , ) ;
if   { let _a: *const CxxAllocator<(Vec<libc::c_char>, Value_)>  = & ( * this ) . allocator_ ; let _b: *const CxxAllocator<(Vec<libc::c_char>, Value_)>  = & ( * other ) . allocator_ ; __cpp2rust_takes_memory_19 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( _b ) , ) }   {   { let _allocator: *mut CxxAllocator<(Vec<libc::c_char>, Value_)>  = & mut ( * this ) . allocator_ ; let _other: *mut CxxAllocator<(Vec<libc::c_char>, Value_)>  = & mut ( * other ) . allocator_ ; __cpp2rust_move_allocator_21 ( LvalueRef ::bind ( _allocator ) , LvalueRef ::bind ( _other ) , ) }   ;
swap((& mut ( * this ) . header_ ).bind_lvalue(), (& mut ( * other ) . header_ ).bind_lvalue()) ;
swap(((& mut ( * this ) . size_  as *mut usize).cast::<u64>()).bind_lvalue(), ((& mut ( * other ) . size_  as *mut usize).cast::<u64>()).bind_lvalue()) ;
} else { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___Value___std___cpp2rust_key_of_map_std_basic_string_char___Value___std_less_void___std_allocator_std_pair_const_std_basic_string_char___Value____true_::__take ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
} _ = ( &raw const ( * this ) . compare_ , ( * other ) . compare_ ) ;
} return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord)]
pub struct std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___double__ptr__double__double____std___cpp2rust_key_of_map_std_basic_string_char___double__ptr__double__double____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___double__ptr__double__double_____true_
{
    header_: *mut std___cpp2rust_tree_link,
    size_: usize,
    compare_: std_less_std_basic_string_char__,
    allocator_: CxxAllocator<(Vec<libc::c_char>, Option<unsafe fn(f64, f64) -> f64>)>,
}
impl std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___double__ptr__double__double____std___cpp2rust_key_of_map_std_basic_string_char___double__ptr__double__double____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___double__ptr__double__double_____true_ { pub unsafe fn constructor_7(this: *mut Self, values: ParameterObject<CxxInitializerList<(Vec<libc::c_char>, Option<unsafe fn(f64 ,f64 ,) -> f64 >)> >, ) { let values =  values.as_ptr() as *mut CxxInitializerList<(Vec<libc::c_char>, Option<unsafe fn(f64 ,f64 ,) -> f64 >)>  ; (&raw mut (*this).header_).write( Box::leak(Box::<std___cpp2rust_tree_link >::new(<std___cpp2rust_tree_link >::default() )) as *mut std___cpp2rust_tree_link   ); (&raw mut (*this).size_).write(0_usize ); (&raw mut (*this).compare_).write(<std_less_std_basic_string_char__ >::default() ); (&raw mut (*this).allocator_).write(CxxAllocator::zero_init() ); let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).allocator_));
 } }); std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___double__ptr__double__double____std___cpp2rust_key_of_map_std_basic_string_char___double__ptr__double__double____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___double__ptr__double__double_____true_::__reset ( LvalueRef::bind(this ) , ) ;
  { let _first: *const (Vec<libc::c_char>, Option<unsafe fn(f64 ,f64 ,) -> f64 >)  = (  * values   ).begin() ; let _last: *const (Vec<libc::c_char>, Option<unsafe fn(f64 ,f64 ,) -> f64 >)  = (  * values   ).end() ; std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___double__ptr__double__double____std___cpp2rust_key_of_map_std_basic_string_char___double__ptr__double__double____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___double__ptr__double__double_____true_::insert_43_const_struct_std_pair_const_class_std_basic_string_char___double__ptr__double__double___ptr_0 ( LvalueRef::bind(this ) , _first , _last , ) }   ;
} pub unsafe fn constructor_10(this: *mut Self, other: LvalueRef<Const<std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___double__ptr__double__double____std___cpp2rust_key_of_map_std_basic_string_char___double__ptr__double__double____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___double__ptr__double__double_____true_ >>, ) { let other =  other.as_ptr() as *const std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___double__ptr__double__double____std___cpp2rust_key_of_map_std_basic_string_char___double__ptr__double__double____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___double__ptr__double__double_____true_  ; (&raw mut (*this).header_).write( Box::leak(Box::<std___cpp2rust_tree_link >::new(<std___cpp2rust_tree_link >::default() )) as *mut std___cpp2rust_tree_link   ); (&raw mut (*this).size_).write(0_usize ); (&raw mut (*this).compare_).write(( * other ) . compare_ ); __cpp2rust_copied_16 ( &raw mut (*this).allocator_ , LvalueRef ::bind ( & ( * other ) . allocator_ ) , ) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).allocator_));
 } }); std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___double__ptr__double__double____std___cpp2rust_key_of_map_std_basic_string_char___double__ptr__double__double____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___double__ptr__double__double_____true_::__reset ( LvalueRef::bind(this ) , ) ;
std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___double__ptr__double__double____std___cpp2rust_key_of_map_std_basic_string_char___double__ptr__double__double____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___double__ptr__double__double_____true_::__copy_from ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
} pub unsafe fn constructor_12(this: *mut Self, other: RvalueRef<std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___double__ptr__double__double____std___cpp2rust_key_of_map_std_basic_string_char___double__ptr__double__double____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___double__ptr__double__double_____true_ >, ) { let other =  other.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___double__ptr__double__double____std___cpp2rust_key_of_map_std_basic_string_char___double__ptr__double__double____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___double__ptr__double__double_____true_  ; (&raw mut (*this).header_).write(( * other ) . header_ ); (&raw mut (*this).size_).write(( * other ) . size_ ); (&raw mut (*this).compare_).write(( * other ) . compare_ ); (&raw mut (*this).allocator_).write(Default::default() ); let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).allocator_));
 } }); ( * other ) . header_ =  Box::leak(Box::<std___cpp2rust_tree_link >::new(<std___cpp2rust_tree_link >::default() )) as *mut std___cpp2rust_tree_link   ;
std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___double__ptr__double__double____std___cpp2rust_key_of_map_std_basic_string_char___double__ptr__double__double____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___double__ptr__double__double_____true_::__reset ( LvalueRef::bind(&raw mut ( * other ) ) , ) ;
} pub unsafe fn begin_18 ( this: LvalueRef<Self> , ) -> std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___double__ptr__double__double____false_ { let this =  this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___double__ptr__double__double____std___cpp2rust_key_of_map_std_basic_string_char___double__ptr__double__double____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___double__ptr__double__double_____true_  ; return { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___double__ptr__double__double____false_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___double__ptr__double__double____false_::constructor_2(&raw mut __v, ( * ( * this ) . header_ ) . left ) ;
__v } ;
} pub unsafe fn end_21 ( this: LvalueRef<Self> , ) -> std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___double__ptr__double__double____false_ { let this =  this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___double__ptr__double__double____std___cpp2rust_key_of_map_std_basic_string_char___double__ptr__double__double____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___double__ptr__double__double_____true_  ; return { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___double__ptr__double__double____false_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___double__ptr__double__double____false_::constructor_2(&raw mut __v, ( * this ) . header_ ) ;
__v } ;
} pub unsafe fn end_22 ( this: LvalueRef<Const<Self>> , ) -> std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___double__ptr__double__double____true_ { let this =  this.as_ptr() as *const std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___double__ptr__double__double____std___cpp2rust_key_of_map_std_basic_string_char___double__ptr__double__double____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___double__ptr__double__double_____true_  ; return { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___double__ptr__double__double____true_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___double__ptr__double__double____true_::constructor_2(&raw mut __v, ( * this ) . header_ ) ;
__v } ;
} pub unsafe fn clear ( this: LvalueRef<Self> , ) { let _noexcept = ::libcc2rs::NoExcept::new(); let this =  this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___double__ptr__double__double____std___cpp2rust_key_of_map_std_basic_string_char___double__ptr__double__double____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___double__ptr__double__double_____true_  ;   { let _link: *mut std___cpp2rust_tree_link  = ( * ( * this ) . header_ ) . parent ; std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___double__ptr__double__double____std___cpp2rust_key_of_map_std_basic_string_char___double__ptr__double__double____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___double__ptr__double__double_____true_::__destroy ( LvalueRef::bind(this ) , _link , ) }   ;
std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___double__ptr__double__double____std___cpp2rust_key_of_map_std_basic_string_char___double__ptr__double__double____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___double__ptr__double__double_____true_::__reset ( LvalueRef::bind(this ) , ) ;
} pub unsafe fn insert_37 ( this: LvalueRef<Self> , __return: *mut (std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___double__ptr__double__double____false_, bool) , value: LvalueRef<Const<(Vec<libc::c_char>, Option<unsafe fn(f64 ,f64 ,) -> f64 >) >>, ) { let this =  this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___double__ptr__double__double____std___cpp2rust_key_of_map_std_basic_string_char___double__ptr__double__double____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___double__ptr__double__double_____true_  ; let value =  value.as_ptr() as *const (Vec<libc::c_char>, Option<unsafe fn(f64 ,f64 ,) -> f64 >)  ; { let mut parent : *mut std___cpp2rust_tree_link = std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___double__ptr__double__double____std___cpp2rust_key_of_map_std_basic_string_char___double__ptr__double__double____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___double__ptr__double__double_____true_::__unique_parent ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind (  (std___cpp2rust_key_of_map_std_basic_string_char___double__ptr__double__double__::key ( LvalueRef ::bind ( value ) , ) ).as_ptr() as *const Vec<libc::c_char>   ) , ) ;
;
;
if ( parent ).is_null() { __return .write ( ( std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___double__ptr__double__double____std___cpp2rust_key_of_map_std_basic_string_char___double__ptr__double__double____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___double__ptr__double__double_____true_::lower_bound_60 ( LvalueRef::bind(this ) , LvalueRef ::bind (  (std___cpp2rust_key_of_map_std_basic_string_char___double__ptr__double__double__::key ( LvalueRef ::bind ( value ) , ) ).as_ptr() as *const Vec<libc::c_char>   ) , )  ,  false  ) ) ;
return ;
;
} __return .write ( (   { let __object = this ; let _node: *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___double__ptr__double__double___  = std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___double__ptr__double__double____std___cpp2rust_key_of_map_std_basic_string_char___double__ptr__double__double____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___double__ptr__double__double_____true_::__new_77_const_struct_std_pair_const_class_std_basic_string_char___double__ptr__double__double___ref ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind ( value ) , ) ; std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___double__ptr__double__double____std___cpp2rust_key_of_map_std_basic_string_char___double__ptr__double__double____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___double__ptr__double__double_____true_::__attach ( LvalueRef::bind(__object) , parent , _node , ) }    ,  true  ) ) ;
return ;
;
} panic!("ub: non-void function does not return a value") } pub unsafe fn insert_40 ( this: LvalueRef<Self> , mut hint : std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___double__ptr__double__double____true_ , value: LvalueRef<Const<(Vec<libc::c_char>, Option<unsafe fn(f64 ,f64 ,) -> f64 >) >>, ) -> std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___double__ptr__double__double____false_ { let this =  this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___double__ptr__double__double____std___cpp2rust_key_of_map_std_basic_string_char___double__ptr__double__double____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___double__ptr__double__double_____true_  ; let value =  value.as_ptr() as *const (Vec<libc::c_char>, Option<unsafe fn(f64 ,f64 ,) -> f64 >)  ; { return { temporary!(__tmp_3: (std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___double__ptr__double__double____false_, bool) = ZeroInitialization::zero_init());( *temporary!(__tmp_3, std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___double__ptr__double__double____std___cpp2rust_key_of_map_std_basic_string_char___double__ptr__double__double____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___double__ptr__double__double_____true_::insert_37 ( LvalueRef::bind(this ) , &raw mut __tmp_3 , LvalueRef ::bind ( value ) , ) )   ).0 } ;
} panic!("ub: non-void function does not return a value") } pub unsafe fn find_57 ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<Vec<libc::c_char> >>, ) -> std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___double__ptr__double__double____true_ { let this =  this.as_ptr() as *const std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___double__ptr__double__double____std___cpp2rust_key_of_map_std_basic_string_char___double__ptr__double__double____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___double__ptr__double__double_____true_  ; let key =  key.as_ptr() as *const Vec<libc::c_char>  ; return { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___double__ptr__double__double____true_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___double__ptr__double__double____true_::constructor_2(&raw mut __v, std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___double__ptr__double__double____std___cpp2rust_key_of_map_std_basic_string_char___double__ptr__double__double____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___double__ptr__double__double_____true_::__find_83_class_std_basic_string_char_ ( LvalueRef::bind(this ) , LvalueRef ::bind ( key ) , ) ) ;
__v } ;
} pub unsafe fn lower_bound_60 ( this: LvalueRef<Self> , key: LvalueRef<Const<Vec<libc::c_char> >>, ) -> std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___double__ptr__double__double____false_ { let this =  this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___double__ptr__double__double____std___cpp2rust_key_of_map_std_basic_string_char___double__ptr__double__double____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___double__ptr__double__double_____true_  ; let key =  key.as_ptr() as *const Vec<libc::c_char>  ; return { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___double__ptr__double__double____false_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___double__ptr__double__double____false_::constructor_2(&raw mut __v, std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___double__ptr__double__double____std___cpp2rust_key_of_map_std_basic_string_char___double__ptr__double__double____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___double__ptr__double__double_____true_::__lower_bound_81_class_std_basic_string_char_ ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind ( key ) , ) ) ;
__v } ;
} unsafe fn __delete ( this: LvalueRef<Const<Self>> , mut node : *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___double__ptr__double__double___ , ) { let this =  this.as_ptr() as *const std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___double__ptr__double__double____std___cpp2rust_key_of_map_std_basic_string_char___double__ptr__double__double____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___double__ptr__double__double_____true_  ; __cpp2rust_delete_14 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , node , ) ;
} unsafe fn __take ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___double__ptr__double__double____std___cpp2rust_key_of_map_std_basic_string_char___double__ptr__double__double____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___double__ptr__double__double_____true_ >, ) { let this =  this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___double__ptr__double__double____std___cpp2rust_key_of_map_std_basic_string_char___double__ptr__double__double____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___double__ptr__double__double_____true_  ; let other =  other.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___double__ptr__double__double____std___cpp2rust_key_of_map_std_basic_string_char___double__ptr__double__double____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___double__ptr__double__double_____true_  ; if   { let _a: *const CxxAllocator<(Vec<libc::c_char>, Option<unsafe fn(f64 ,f64 ,) -> f64 >)>  = & ( * this ) . allocator_ ; let _b: *const CxxAllocator<(Vec<libc::c_char>, Option<unsafe fn(f64 ,f64 ,) -> f64 >)>  = & ( * other ) . allocator_ ; __cpp2rust_same_allocator_18 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( _b ) , ) }   { swap((& mut ( * this ) . header_ ).bind_lvalue(), (& mut ( * other ) . header_ ).bind_lvalue()) ;
swap(((& mut ( * this ) . size_  as *mut usize).cast::<u64>()).bind_lvalue(), ((& mut ( * other ) . size_  as *mut usize).cast::<u64>()).bind_lvalue()) ;
;
return ;
;
} { let mut position : std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___double__ptr__double__double____false_ = std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___double__ptr__double__double____std___cpp2rust_key_of_map_std_basic_string_char___double__ptr__double__double____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___double__ptr__double__double_____true_::begin_18 ( LvalueRef::bind(&raw mut ( * other ) ) , ) ;
;
;
'loop_: while { temporary!(__tmp_4: std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___double__ptr__double__double____false_ = ZeroInitialization::zero_init());  { let _a: *const std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___double__ptr__double__double____false_  = & position ; temporary!(__tmp_4 = std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___double__ptr__double__double____std___cpp2rust_key_of_map_std_basic_string_char___double__ptr__double__double____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___double__ptr__double__double_____true_::end_21 ( LvalueRef::bind(&raw mut ( * other ) ) , ) ); operator_ne_37 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( & mut __tmp_4 ) , ) }   } { 'for_body: { { temporary!(__tmp_5: std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___double__ptr__double__double____false_ = ZeroInitialization::zero_init());  { let __object = this ; let _hint: std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___double__ptr__double__double____true_  = { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___double__ptr__double__double____true_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___double__ptr__double__double____true_::constructor_3_1(&raw mut __v, LvalueRef::bind(temporary!(__tmp_5 = std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___double__ptr__double__double____std___cpp2rust_key_of_map_std_basic_string_char___double__ptr__double__double____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___double__ptr__double__double_____true_::end_21 ( LvalueRef::bind(this ) , ) ) )) ;
__v } ; let _node: *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___double__ptr__double__double___  = std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___double__ptr__double__double____std___cpp2rust_key_of_map_std_basic_string_char___double__ptr__double__double____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___double__ptr__double__double_____true_::__new_77_struct_std_pair_const_class_std_basic_string_char___double__ptr__double__double__ ( LvalueRef::bind(( this ) .cast_const() ) , RvalueRef ::bind ( & mut ( * ((std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___double__ptr__double__double____false_ :: operator_deref ( LvalueRef::bind(&raw const position ) , ) ).as_ptr() as *mut (Vec<libc::c_char>, Option<unsafe fn(f64 ,f64 ,) -> f64 >) ) ) ) , ) ; std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___double__ptr__double__double____std___cpp2rust_key_of_map_std_basic_string_char___double__ptr__double__double____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___double__ptr__double__double_____true_::__insert_hint ( LvalueRef::bind(__object) , _hint , _node , ) }   } ;
} std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___double__ptr__double__double____false_ :: operator_inc_6 ( LvalueRef::bind(&raw mut position ) , ) ;
} } std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___double__ptr__double__double____std___cpp2rust_key_of_map_std_basic_string_char___double__ptr__double__double____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___double__ptr__double__double_____true_::clear ( LvalueRef::bind(&raw mut ( * other ) ) , ) ;
} unsafe fn __key ( mut link : *const std___cpp2rust_tree_link , ) -> LvalueRef<Const<Vec<libc::c_char> >> { return LvalueRef ::bind (  (std___cpp2rust_key_of_map_std_basic_string_char___double__ptr__double__double__::key ( LvalueRef ::bind ( & ( * (derived_ptr!(link , std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___double__ptr__double__double___, __base) as *const std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___double__ptr__double__double___ ) ) . value ) , ) ).as_ptr() as *const Vec<libc::c_char>   ) ;
} unsafe fn __unique_parent ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<Vec<libc::c_char> >>, ) -> *mut std___cpp2rust_tree_link { let this =  this.as_ptr() as *const std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___double__ptr__double__double____std___cpp2rust_key_of_map_std_basic_string_char___double__ptr__double__double____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___double__ptr__double__double_____true_  ; let key =  key.as_ptr() as *const Vec<libc::c_char>  ; let mut parent : *mut std___cpp2rust_tree_link = ( * this ) . header_ ;
;
;
let mut link : *mut std___cpp2rust_tree_link = ( * ( * this ) . header_ ) . parent ;
;
;
let mut left : bool = true ;
;
;
'loop_: while ! ( ( link ).is_null() ) { parent = link ;
left = std_less_std_basic_string_char__ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind ( key ) , LvalueRef ::bind (  (std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___double__ptr__double__double____std___cpp2rust_key_of_map_std_basic_string_char___double__ptr__double__double____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___double__ptr__double__double_____true_::__key ( ( link ) .cast_const() , ) ).as_ptr() as *const Vec<libc::c_char>   ) , ) ;
link = if left { ( * link ) . left } else { ( * link ) . right } ;
} let mut previous : *mut std___cpp2rust_tree_link = parent ;
;
;
if left { if   ( parent ) == ( ( * ( * this ) . header_ ) . left )   { return parent ;
} previous = __cpp2rust_tree_previous_30 ( parent , ) ;
} return if std_less_std_basic_string_char__ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind (  (std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___double__ptr__double__double____std___cpp2rust_key_of_map_std_basic_string_char___double__ptr__double__double____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___double__ptr__double__double_____true_::__key ( ( previous ) .cast_const() , ) ).as_ptr() as *const Vec<libc::c_char>   ) , LvalueRef ::bind ( key ) , ) { parent } else { std::ptr::null_mut() } ;
} unsafe fn __attach ( this: LvalueRef<Self> , mut parent : *mut std___cpp2rust_tree_link , mut node : *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___double__ptr__double__double___ , ) -> std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___double__ptr__double__double____false_ { let this =  this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___double__ptr__double__double____std___cpp2rust_key_of_map_std_basic_string_char___double__ptr__double__double____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___double__ptr__double__double_____true_  ; let mut left : bool = (   ( parent ) == ( ( * this ) . header_ )   ) || ( std_less_std_basic_string_char__ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind (  (std___cpp2rust_key_of_map_std_basic_string_char___double__ptr__double__double__::key ( LvalueRef ::bind ( & ( * node ) . value ) , ) ).as_ptr() as *const Vec<libc::c_char>   ) , LvalueRef ::bind (  (std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___double__ptr__double__double____std___cpp2rust_key_of_map_std_basic_string_char___double__ptr__double__double____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___double__ptr__double__double_____true_::__key ( ( parent ) .cast_const() , ) ).as_ptr() as *const Vec<libc::c_char>   ) , ) ) ;
;
;
__cpp2rust_tree_insert_34 ( ( * this ) . header_ , parent , left ,  base_ptr!(node , __base) as *mut std___cpp2rust_tree_link   , ) ;
( * this ) . size_ .prefix_inc() ;
return { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___double__ptr__double__double____false_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___double__ptr__double__double____false_::constructor_2(&raw mut __v,  base_ptr!(node , __base) as *mut std___cpp2rust_tree_link   ) ;
__v } ;
} unsafe fn __insert_node ( this: LvalueRef<Self> , __return: *mut (std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___double__ptr__double__double____false_, bool) , mut node : *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___double__ptr__double__double___ , ) { let this =  this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___double__ptr__double__double____std___cpp2rust_key_of_map_std_basic_string_char___double__ptr__double__double____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___double__ptr__double__double_____true_  ; { let mut parent : *mut std___cpp2rust_tree_link = std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___double__ptr__double__double____std___cpp2rust_key_of_map_std_basic_string_char___double__ptr__double__double____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___double__ptr__double__double_____true_::__unique_parent ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind (  (std___cpp2rust_key_of_map_std_basic_string_char___double__ptr__double__double__::key ( LvalueRef ::bind ( & ( * node ) . value ) , ) ).as_ptr() as *const Vec<libc::c_char>   ) , ) ;
;
;
if ( parent ).is_null() { let mut position : std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___double__ptr__double__double____false_ = std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___double__ptr__double__double____std___cpp2rust_key_of_map_std_basic_string_char___double__ptr__double__double____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___double__ptr__double__double_____true_::lower_bound_60 ( LvalueRef::bind(this ) , LvalueRef ::bind (  (std___cpp2rust_key_of_map_std_basic_string_char___double__ptr__double__double__::key ( LvalueRef ::bind ( & ( * node ) . value ) , ) ).as_ptr() as *const Vec<libc::c_char>   ) , ) ;
;
;
std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___double__ptr__double__double____std___cpp2rust_key_of_map_std_basic_string_char___double__ptr__double__double____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___double__ptr__double__double_____true_::__delete ( LvalueRef::bind(( this ) .cast_const() ) , node , ) ;
__return .write ( ( position  ,  false  ) ) ;
return ;
;
} __return .write ( ( std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___double__ptr__double__double____std___cpp2rust_key_of_map_std_basic_string_char___double__ptr__double__double____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___double__ptr__double__double_____true_::__attach ( LvalueRef::bind(this ) , parent , node , )  ,  true  ) ) ;
return ;
;
} panic!("ub: non-void function does not return a value") } unsafe fn __insert_hint ( this: LvalueRef<Self> , mut hint : std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___double__ptr__double__double____true_ , mut node : *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___double__ptr__double__double___ , ) -> std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___double__ptr__double__double____false_ { let this =  this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___double__ptr__double__double____std___cpp2rust_key_of_map_std_basic_string_char___double__ptr__double__double____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___double__ptr__double__double_____true_  ; { return { temporary!(__tmp_6: (std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___double__ptr__double__double____false_, bool) = ZeroInitialization::zero_init());( *temporary!(__tmp_6, std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___double__ptr__double__double____std___cpp2rust_key_of_map_std_basic_string_char___double__ptr__double__double____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___double__ptr__double__double_____true_::__insert_node ( LvalueRef::bind(this ) , &raw mut __tmp_6 , node , ) )   ).0 } ;
} panic!("ub: non-void function does not return a value") } unsafe fn __reset ( this: LvalueRef<Self> , ) { let this =  this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___double__ptr__double__double____std___cpp2rust_key_of_map_std_basic_string_char___double__ptr__double__double____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___double__ptr__double__double_____true_  ; ( * ( * this ) . header_ ) . parent = std::ptr::null_mut() ;
( * ( * this ) . header_ ) . left = ( * this ) . header_ ;
( * ( * this ) . header_ ) . right = ( * this ) . header_ ;
( * this ) . size_ = 0_usize ;
} unsafe fn __destroy ( this: LvalueRef<Self> , mut link : *mut std___cpp2rust_tree_link , ) { let this =  this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___double__ptr__double__double____std___cpp2rust_key_of_map_std_basic_string_char___double__ptr__double__double____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___double__ptr__double__double_____true_  ; 'loop_: while ! ( ( link ).is_null() ) { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___double__ptr__double__double____std___cpp2rust_key_of_map_std_basic_string_char___double__ptr__double__double____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___double__ptr__double__double_____true_::__destroy ( LvalueRef::bind(this ) , ( * link ) . right , ) ;
let mut left : *mut std___cpp2rust_tree_link = ( * link ) . left ;
;
;
std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___double__ptr__double__double____std___cpp2rust_key_of_map_std_basic_string_char___double__ptr__double__double____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___double__ptr__double__double_____true_::__delete ( LvalueRef::bind(( this ) .cast_const() ) ,  derived_ptr!(link , std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___double__ptr__double__double___, __base) as *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___double__ptr__double__double___   , ) ;
link = left ;
} } unsafe fn __copy ( this: LvalueRef<Self> , mut from : *const std___cpp2rust_tree_link , mut parent : *mut std___cpp2rust_tree_link , ) -> *mut std___cpp2rust_tree_link { let this =  this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___double__ptr__double__double____std___cpp2rust_key_of_map_std_basic_string_char___double__ptr__double__double____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___double__ptr__double__double_____true_  ; let mut top : *mut std___cpp2rust_tree_link = std::ptr::null_mut() ;
;
;
'loop_: while ! ( ( from ).is_null() ) { let mut link : *mut std___cpp2rust_tree_link =  base_ptr!(std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___double__ptr__double__double____std___cpp2rust_key_of_map_std_basic_string_char___double__ptr__double__double____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___double__ptr__double__double_____true_::__new_77_const_struct_std_pair_const_class_std_basic_string_char___double__ptr__double__double___ref ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind ( & ( * (derived_ptr!(from , std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___double__ptr__double__double___, __base) as *const std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___double__ptr__double__double___ ) ) . value ) , ) , __base) as *mut std___cpp2rust_tree_link   ;
;
;
( * link ) . red = ( * from ) . red ;
( * link ) . parent = parent ;
if ( top ).is_null() { top = link ;
} else { ( * parent ) . left = link ;
} ( * link ) . right = std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___double__ptr__double__double____std___cpp2rust_key_of_map_std_basic_string_char___double__ptr__double__double____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___double__ptr__double__double_____true_::__copy ( LvalueRef::bind(this ) , ( ( * from ) . right ) .cast_const() , link , ) ;
parent = link ;
from = ( ( * from ) . left ) .cast_const() ;
} return top ;
} unsafe fn __copy_from ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___double__ptr__double__double____std___cpp2rust_key_of_map_std_basic_string_char___double__ptr__double__double____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___double__ptr__double__double_____true_ >>, ) { let this =  this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___double__ptr__double__double____std___cpp2rust_key_of_map_std_basic_string_char___double__ptr__double__double____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___double__ptr__double__double_____true_  ; let other =  other.as_ptr() as *const std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___double__ptr__double__double____std___cpp2rust_key_of_map_std_basic_string_char___double__ptr__double__double____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___double__ptr__double__double_____true_  ; if   ( ( * other ) . size_ ) == ( 0_usize )   { ;
return ;
;
} ( * ( * this ) . header_ ) . parent =   { let _from: *const std___cpp2rust_tree_link  = ( ( * ( * other ) . header_ ) . parent ) .cast_const() ; let _parent: *mut std___cpp2rust_tree_link  = ( * this ) . header_ ; std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___double__ptr__double__double____std___cpp2rust_key_of_map_std_basic_string_char___double__ptr__double__double____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___double__ptr__double__double_____true_::__copy ( LvalueRef::bind(this ) , _from , _parent , ) }   ;
( * ( * this ) . header_ ) . left = ( * ( * this ) . header_ ) . parent ;
'loop_: while ! ( ( ( * ( * ( * this ) . header_ ) . left ) . left ).is_null() ) { ( * ( * this ) . header_ ) . left = ( * ( * ( * this ) . header_ ) . left ) . left ;
} ( * ( * this ) . header_ ) . right = ( * ( * this ) . header_ ) . parent ;
'loop_: while ! ( ( ( * ( * ( * this ) . header_ ) . right ) . right ).is_null() ) { ( * ( * this ) . header_ ) . right = ( * ( * ( * this ) . header_ ) . right ) . right ;
} ( * this ) . size_ = ( * other ) . size_ ;
} pub unsafe fn insert_43_const_struct_std_pair_const_class_std_basic_string_char___double__ptr__double__double___ptr_0 ( this: LvalueRef<Self> , mut first : *const (Vec<libc::c_char>, Option<unsafe fn(f64 ,f64 ,) -> f64 >) , mut last : *const (Vec<libc::c_char>, Option<unsafe fn(f64 ,f64 ,) -> f64 >) , ) { let this =  this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___double__ptr__double__double____std___cpp2rust_key_of_map_std_basic_string_char___double__ptr__double__double____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___double__ptr__double__double_____true_  ; 'loop_: while   ( first ) != ( last )   { { { temporary!(__tmp_7: std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___double__ptr__double__double____false_ = ZeroInitialization::zero_init());  { let __object = this ; let _hint: std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___double__ptr__double__double____true_  = { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___double__ptr__double__double____true_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___double__ptr__double__double____true_::constructor_3_1(&raw mut __v, LvalueRef::bind(temporary!(__tmp_7 = std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___double__ptr__double__double____std___cpp2rust_key_of_map_std_basic_string_char___double__ptr__double__double____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___double__ptr__double__double_____true_::end_21 ( LvalueRef::bind(this ) , ) ) )) ;
__v } ; std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___double__ptr__double__double____std___cpp2rust_key_of_map_std_basic_string_char___double__ptr__double__double____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___double__ptr__double__double_____true_::insert_40 ( LvalueRef::bind(__object) , _hint , LvalueRef ::bind ( & ( * first ) ) , ) }   } ;
} first .prefix_inc() ;
} } unsafe fn __new_77_const_struct_std_pair_const_class_std_basic_string_char___double__ptr__double__double___ref ( this: LvalueRef<Const<Self>> , args: LvalueRef<Const<(Vec<libc::c_char>, Option<unsafe fn(f64 ,f64 ,) -> f64 >) >>, ) -> *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___double__ptr__double__double___ { let this =  this.as_ptr() as *const std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___double__ptr__double__double____std___cpp2rust_key_of_map_std_basic_string_char___double__ptr__double__double____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___double__ptr__double__double_____true_  ; let args =  args.as_ptr() as *const (Vec<libc::c_char>, Option<unsafe fn(f64 ,f64 ,) -> f64 >)  ; return __cpp2rust_new_node_9 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , LvalueRef ::bind ( args ) , ) ;
} unsafe fn __new_77_struct_std_pair_const_class_std_basic_string_char___double__ptr__double__double__ ( this: LvalueRef<Const<Self>> , args: RvalueRef<(Vec<libc::c_char>, Option<unsafe fn(f64 ,f64 ,) -> f64 >) >, ) -> *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___double__ptr__double__double___ { let this =  this.as_ptr() as *const std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___double__ptr__double__double____std___cpp2rust_key_of_map_std_basic_string_char___double__ptr__double__double____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___double__ptr__double__double_____true_  ; let args =  args.as_ptr() as *mut (Vec<libc::c_char>, Option<unsafe fn(f64 ,f64 ,) -> f64 >)  ; return __cpp2rust_new_node_12 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , RvalueRef ::bind ( args ) , ) ;
} unsafe fn __lower_bound_81_class_std_basic_string_char_ ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<Vec<libc::c_char> >>, ) -> *mut std___cpp2rust_tree_link { let this =  this.as_ptr() as *const std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___double__ptr__double__double____std___cpp2rust_key_of_map_std_basic_string_char___double__ptr__double__double____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___double__ptr__double__double_____true_  ; let key =  key.as_ptr() as *const Vec<libc::c_char>  ; let mut bound : *mut std___cpp2rust_tree_link = ( * this ) . header_ ;
;
;
let mut link : *mut std___cpp2rust_tree_link = ( * ( * this ) . header_ ) . parent ;
;
;
'loop_: while ! ( ( link ).is_null() ) { if ! ( std_less_std_basic_string_char__ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind (  (std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___double__ptr__double__double____std___cpp2rust_key_of_map_std_basic_string_char___double__ptr__double__double____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___double__ptr__double__double_____true_::__key ( ( link ) .cast_const() , ) ).as_ptr() as *const Vec<libc::c_char>   ) , LvalueRef ::bind ( key ) , ) ) { bound = link ;
link = ( * link ) . left ;
} else { link = ( * link ) . right ;
} } return bound ;
} unsafe fn __find_83_class_std_basic_string_char_ ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<Vec<libc::c_char> >>, ) -> *mut std___cpp2rust_tree_link { let this =  this.as_ptr() as *const std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___double__ptr__double__double____std___cpp2rust_key_of_map_std_basic_string_char___double__ptr__double__double____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___double__ptr__double__double_____true_  ; let key =  key.as_ptr() as *const Vec<libc::c_char>  ; let mut bound : *mut std___cpp2rust_tree_link = std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___double__ptr__double__double____std___cpp2rust_key_of_map_std_basic_string_char___double__ptr__double__double____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___double__ptr__double__double_____true_::__lower_bound_81_class_std_basic_string_char_ ( LvalueRef::bind(this ) , LvalueRef ::bind ( key ) , ) ;
;
;
return if (   ( bound ) == ( ( * this ) . header_ )   ) || ( std_less_std_basic_string_char__ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind ( key ) , LvalueRef ::bind (  (std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___double__ptr__double__double____std___cpp2rust_key_of_map_std_basic_string_char___double__ptr__double__double____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___double__ptr__double__double_____true_::__key ( ( bound ) .cast_const() , ) ).as_ptr() as *const Vec<libc::c_char>   ) , ) ) { ( * this ) . header_ } else { bound } ;
} }
impl Destructible for std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___double__ptr__double__double____std___cpp2rust_key_of_map_std_basic_string_char___double__ptr__double__double____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___double__ptr__double__double_____true_ { unsafe fn destroy ( this: LvalueRef<Self> , ) { let _noexcept = ::libcc2rs::NoExcept::new(); let this =  this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___double__ptr__double__double____std___cpp2rust_key_of_map_std_basic_string_char___double__ptr__double__double____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___double__ptr__double__double_____true_  ;   { let _link: *mut std___cpp2rust_tree_link  = ( * ( * this ) . header_ ) . parent ; std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___double__ptr__double__double____std___cpp2rust_key_of_map_std_basic_string_char___double__ptr__double__double____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___double__ptr__double__double_____true_::__destroy ( LvalueRef::bind(this ) , _link , ) }   ;
{ let __p = ( * this ) . header_ ;
if !__p.is_null() { ::std::mem::drop(Box::from_raw(__p)) } } ;
Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).allocator_));
} }
impl CopyAssignable for std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___double__ptr__double__double____std___cpp2rust_key_of_map_std_basic_string_char___double__ptr__double__double____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___double__ptr__double__double_____true_ { unsafe fn copy_assign ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___double__ptr__double__double____std___cpp2rust_key_of_map_std_basic_string_char___double__ptr__double__double____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___double__ptr__double__double_____true_ >>, ) -> LvalueRef<std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___double__ptr__double__double____std___cpp2rust_key_of_map_std_basic_string_char___double__ptr__double__double____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___double__ptr__double__double_____true_ > { let this =  this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___double__ptr__double__double____std___cpp2rust_key_of_map_std_basic_string_char___double__ptr__double__double____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___double__ptr__double__double_____true_  ; let other =  other.as_ptr() as *const std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___double__ptr__double__double____std___cpp2rust_key_of_map_std_basic_string_char___double__ptr__double__double____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___double__ptr__double__double_____true_  ; if   ( ( this ) .cast_const() ) != (   other   )   { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___double__ptr__double__double____std___cpp2rust_key_of_map_std_basic_string_char___double__ptr__double__double____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___double__ptr__double__double_____true_::clear ( LvalueRef::bind(this ) , ) ;
_ = ( &raw const ( * this ) . compare_ , ( * other ) . compare_ ) ;
  { let _allocator: *mut CxxAllocator<(Vec<libc::c_char>, Option<unsafe fn(f64 ,f64 ,) -> f64 >)>  = & mut ( * this ) . allocator_ ; let _other: *const CxxAllocator<(Vec<libc::c_char>, Option<unsafe fn(f64 ,f64 ,) -> f64 >)>  = & ( * other ) . allocator_ ; __cpp2rust_copy_allocator_24 ( LvalueRef ::bind ( _allocator ) , LvalueRef ::bind ( _other ) , ) }   ;
std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___double__ptr__double__double____std___cpp2rust_key_of_map_std_basic_string_char___double__ptr__double__double____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___double__ptr__double__double_____true_::__copy_from ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
} return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
impl MoveAssignable for std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___double__ptr__double__double____std___cpp2rust_key_of_map_std_basic_string_char___double__ptr__double__double____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___double__ptr__double__double_____true_ { unsafe fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___double__ptr__double__double____std___cpp2rust_key_of_map_std_basic_string_char___double__ptr__double__double____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___double__ptr__double__double_____true_ >, ) -> LvalueRef<std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___double__ptr__double__double____std___cpp2rust_key_of_map_std_basic_string_char___double__ptr__double__double____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___double__ptr__double__double_____true_ > { let this =  this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___double__ptr__double__double____std___cpp2rust_key_of_map_std_basic_string_char___double__ptr__double__double____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___double__ptr__double__double_____true_  ; let other =  other.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___double__ptr__double__double____std___cpp2rust_key_of_map_std_basic_string_char___double__ptr__double__double____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___double__ptr__double__double_____true_  ; if   ( this ) != (   other   )   { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___double__ptr__double__double____std___cpp2rust_key_of_map_std_basic_string_char___double__ptr__double__double____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___double__ptr__double__double_____true_::clear ( LvalueRef::bind(this ) , ) ;
if   { let _a: *const CxxAllocator<(Vec<libc::c_char>, Option<unsafe fn(f64 ,f64 ,) -> f64 >)>  = & ( * this ) . allocator_ ; let _b: *const CxxAllocator<(Vec<libc::c_char>, Option<unsafe fn(f64 ,f64 ,) -> f64 >)>  = & ( * other ) . allocator_ ; __cpp2rust_takes_memory_20 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( _b ) , ) }   {   { let _allocator: *mut CxxAllocator<(Vec<libc::c_char>, Option<unsafe fn(f64 ,f64 ,) -> f64 >)>  = & mut ( * this ) . allocator_ ; let _other: *mut CxxAllocator<(Vec<libc::c_char>, Option<unsafe fn(f64 ,f64 ,) -> f64 >)>  = & mut ( * other ) . allocator_ ; __cpp2rust_move_allocator_22 ( LvalueRef ::bind ( _allocator ) , LvalueRef ::bind ( _other ) , ) }   ;
swap((& mut ( * this ) . header_ ).bind_lvalue(), (& mut ( * other ) . header_ ).bind_lvalue()) ;
swap(((& mut ( * this ) . size_  as *mut usize).cast::<u64>()).bind_lvalue(), ((& mut ( * other ) . size_  as *mut usize).cast::<u64>()).bind_lvalue()) ;
} else { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___double__ptr__double__double____std___cpp2rust_key_of_map_std_basic_string_char___double__ptr__double__double____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___double__ptr__double__double_____true_::__take ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
} _ = ( &raw const ( * this ) . compare_ , ( * other ) . compare_ ) ;
} return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_map_std_basic_string_char___Value__std_less_void___value_compare {
    compare_: std_less_void_,
}
impl std_map_std_basic_string_char___Value__std_less_void___value_compare {}
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct std_map_std_basic_string_char___Value__std_less_void___std_allocator_std_pair_const_std_basic_string_char___Value___ { pub __base : std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___Value___std___cpp2rust_key_of_map_std_basic_string_char___Value___std_less_void___std_allocator_std_pair_const_std_basic_string_char___Value____true_ , }
impl std_map_std_basic_string_char___Value__std_less_void___std_allocator_std_pair_const_std_basic_string_char___Value___ { pub unsafe fn constructor_1(this: *mut Self, ) { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___Value___std___cpp2rust_key_of_map_std_basic_string_char___Value___std_less_void___std_allocator_std_pair_const_std_basic_string_char___Value____true_::constructor_1(&raw mut (*this).__base) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
 } }); } pub unsafe fn operator_index_4 ( this: LvalueRef<Self> , key: LvalueRef<Const<Vec<libc::c_char> >>, ) -> LvalueRef<Value_ > { let this =  this.as_ptr() as *mut std_map_std_basic_string_char___Value__std_less_void___std_allocator_std_pair_const_std_basic_string_char___Value___  ; let key =  key.as_ptr() as *const Vec<libc::c_char>  ; return LvalueRef ::bind ( { temporary!(__tmp_8: (std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___Value___false_, bool) = ZeroInitialization::zero_init());& mut (  * std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___Value___false_ :: operator_arrow ( LvalueRef::bind(& ( *temporary!(__tmp_8, std_map_std_basic_string_char___Value__std_less_void___std_allocator_std_pair_const_std_basic_string_char___Value___::try_emplace_10 ( LvalueRef::bind(this ) , &raw mut __tmp_8 , LvalueRef ::bind ( key ) , ) )   ).0 ) , )   ).1 } ) ;
} pub unsafe fn constructor_3(this: *mut Self, _a0: LvalueRef<Const<std_map_std_basic_string_char___Value__std_less_void___std_allocator_std_pair_const_std_basic_string_char___Value___ >>, ) { let _a0 =  _a0.as_ptr() as *const std_map_std_basic_string_char___Value__std_less_void___std_allocator_std_pair_const_std_basic_string_char___Value___  ; std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___Value___std___cpp2rust_key_of_map_std_basic_string_char___Value___std_less_void___std_allocator_std_pair_const_std_basic_string_char___Value____true_::constructor_10(&raw mut (*this).__base, LvalueRef::bind(& ( * _a0 ) . __base )) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
 } }); } pub unsafe fn constructor_4(this: *mut Self, _a0: RvalueRef<std_map_std_basic_string_char___Value__std_less_void___std_allocator_std_pair_const_std_basic_string_char___Value___ >, ) { let _a0 =  _a0.as_ptr() as *mut std_map_std_basic_string_char___Value__std_less_void___std_allocator_std_pair_const_std_basic_string_char___Value___  ; std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___Value___std___cpp2rust_key_of_map_std_basic_string_char___Value___std_less_void___std_allocator_std_pair_const_std_basic_string_char___Value____true_::constructor_12(&raw mut (*this).__base, RvalueRef::bind(& mut ( * _a0 ) . __base )) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
 } }); } pub unsafe fn try_emplace_10 ( this: LvalueRef<Self> , __return: *mut (std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___Value___false_, bool) , key: LvalueRef<Const<Vec<libc::c_char> >>, ) { let this =  this.as_ptr() as *mut std_map_std_basic_string_char___Value__std_less_void___std_allocator_std_pair_const_std_basic_string_char___Value___  ; let key =  key.as_ptr() as *const Vec<libc::c_char>  ; std_map_std_basic_string_char___Value__std_less_void___std_allocator_std_pair_const_std_basic_string_char___Value___::__try_emplace_18_const_class_std_basic_string_char__ref ( LvalueRef::bind(this ) , __return , LvalueRef ::bind ( key ) , ) ;
return ;
;
} unsafe fn __try_emplace_18_const_class_std_basic_string_char__ref ( this: LvalueRef<Self> , __return: *mut (std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___Value___false_, bool) , key: LvalueRef<Const<Vec<libc::c_char> >>, ) { let this =  this.as_ptr() as *mut std_map_std_basic_string_char___Value__std_less_void___std_allocator_std_pair_const_std_basic_string_char___Value___  ; let key =  key.as_ptr() as *const Vec<libc::c_char>  ; let mut parent : *mut std___cpp2rust_tree_link = std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___Value___std___cpp2rust_key_of_map_std_basic_string_char___Value___std_less_void___std_allocator_std_pair_const_std_basic_string_char___Value____true_::__unique_parent ( LvalueRef::bind(&raw const ( * this ) . __base ) , LvalueRef ::bind ( key ) , ) ;
;
;
if ( parent ).is_null() { __return .write ( ( std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___Value___std___cpp2rust_key_of_map_std_basic_string_char___Value___std_less_void___std_allocator_std_pair_const_std_basic_string_char___Value____true_::lower_bound_60 ( LvalueRef::bind(&raw mut ( * this ) . __base ) , LvalueRef ::bind ( key ) , )  ,  false  ) ) ;
return ;
;
} __return .write ( { temporary!(__tmp_9: std___cpp2rust_mapped = ZeroInitialization::zero_init());(   { let __object = &raw mut ( * this ) . __base ; let _node: *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___Value__  =   { temporary!(__tmp_9 = <std___cpp2rust_mapped >::default() ); std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___Value___std___cpp2rust_key_of_map_std_basic_string_char___Value___std_less_void___std_allocator_std_pair_const_std_basic_string_char___Value____true_::__new_77_struct_std___cpp2rust_mapped_const_class_std_basic_string_char__ref ( LvalueRef::bind(&raw const ( * this ) . __base ) , RvalueRef ::bind ( & mut __tmp_9 ) , LvalueRef ::bind ( key ) , ) }   ; std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___Value___std___cpp2rust_key_of_map_std_basic_string_char___Value___std_less_void___std_allocator_std_pair_const_std_basic_string_char___Value____true_::__attach ( LvalueRef::bind(__object) , parent , _node , ) }    ,  true  ) } ) ;
return ;
;
} }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_map_std_basic_string_char___double__ptr__double__double___value_compare {
    compare_: std_less_std_basic_string_char__,
}
impl std_map_std_basic_string_char___double__ptr__double__double___value_compare {}
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct std_map_std_basic_string_char___double__ptr__double__double___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___double__ptr__double__double____ { pub __base : std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___double__ptr__double__double____std___cpp2rust_key_of_map_std_basic_string_char___double__ptr__double__double____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___double__ptr__double__double_____true_ , }
impl std_map_std_basic_string_char___double__ptr__double__double___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___double__ptr__double__double____ { pub unsafe fn constructor_3(this: *mut Self, _a0: LvalueRef<Const<std_map_std_basic_string_char___double__ptr__double__double___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___double__ptr__double__double____ >>, ) { let _a0 =  _a0.as_ptr() as *const std_map_std_basic_string_char___double__ptr__double__double___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___double__ptr__double__double____  ; std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___double__ptr__double__double____std___cpp2rust_key_of_map_std_basic_string_char___double__ptr__double__double____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___double__ptr__double__double_____true_::constructor_10(&raw mut (*this).__base, LvalueRef::bind(& ( * _a0 ) . __base )) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
 } }); } pub unsafe fn constructor_4(this: *mut Self, _a0: RvalueRef<std_map_std_basic_string_char___double__ptr__double__double___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___double__ptr__double__double____ >, ) { let _a0 =  _a0.as_ptr() as *mut std_map_std_basic_string_char___double__ptr__double__double___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___double__ptr__double__double____  ; std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___double__ptr__double__double____std___cpp2rust_key_of_map_std_basic_string_char___double__ptr__double__double____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___double__ptr__double__double_____true_::constructor_12(&raw mut (*this).__base, RvalueRef::bind(& mut ( * _a0 ) . __base )) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
 } }); } pub unsafe fn constructor_11(this: *mut Self, __a0: ParameterObject<CxxInitializerList<(Vec<libc::c_char>, Option<unsafe fn(f64 ,f64 ,) -> f64 >)> >, ) { let __a0 =  __a0.as_ptr() as *mut CxxInitializerList<(Vec<libc::c_char>, Option<unsafe fn(f64 ,f64 ,) -> f64 >)>  ; std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___double__ptr__double__double____std___cpp2rust_key_of_map_std_basic_string_char___double__ptr__double__double____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___double__ptr__double__double_____true_::constructor_7(&raw mut (*this).__base, ParameterObject::bind(__a0) ) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
 } }); } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_default_delete_Node_ {
    __empty: EmptyObject,
}
impl std_default_delete_Node_ {
    pub unsafe fn operator_call(this: LvalueRef<Const<Self>>, mut p: *mut Node) {
        let this = this.as_ptr() as *const std_default_delete_Node_;
        const _: () = assert!(true, "!is_void<T>::value");;
        const _: () = assert!((::std::mem::size_of::<Node>()) > (0_usize), "sizeof(T) > 0");;
        {
            let __p = p;
            if !__p.is_null() {
                let __p = __p as *mut Node;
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
pub struct std_default_delete_List_ {
    __empty: EmptyObject,
}
impl std_default_delete_List_ {
    pub unsafe fn operator_call(this: LvalueRef<Const<Self>>, mut p: *mut List) {
        let this = this.as_ptr() as *const std_default_delete_List_;
        const _: () = assert!(true, "!is_void<T>::value");;
        const _: () = assert!((::std::mem::size_of::<List>()) > (0_usize), "sizeof(T) > 0");;
        {
            let __p = p;
            if !__p.is_null() {
                let __p = base_ptr!(__p, __base) as *mut Node;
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
pub struct std_default_delete_Str_ {
    __empty: EmptyObject,
}
impl std_default_delete_Str_ {
    pub unsafe fn operator_call(this: LvalueRef<Const<Self>>, mut p: *mut Str) {
        let this = this.as_ptr() as *const std_default_delete_Str_;
        const _: () = assert!(true, "!is_void<T>::value");;
        const _: () = assert!((::std::mem::size_of::<Str>()) > (0_usize), "sizeof(T) > 0");;
        {
            let __p = p;
            if !__p.is_null() {
                let __p = base_ptr!(__p, __base) as *mut Node;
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
pub struct std_default_delete_Num_ {
    __empty: EmptyObject,
}
impl std_default_delete_Num_ {
    pub unsafe fn operator_call(this: LvalueRef<Const<Self>>, mut p: *mut Num) {
        let this = this.as_ptr() as *const std_default_delete_Num_;
        const _: () = assert!(true, "!is_void<T>::value");;
        const _: () = assert!((::std::mem::size_of::<Num>()) > (0_usize), "sizeof(T) > 0");;
        {
            let __p = p;
            if !__p.is_null() {
                let __p = base_ptr!(__p, __base) as *mut Node;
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
pub struct std_default_delete_Var_ {
    __empty: EmptyObject,
}
impl std_default_delete_Var_ {
    pub unsafe fn operator_call(this: LvalueRef<Const<Self>>, mut p: *mut Var) {
        let this = this.as_ptr() as *const std_default_delete_Var_;
        const _: () = assert!(true, "!is_void<T>::value");;
        const _: () = assert!((::std::mem::size_of::<Var>()) > (0_usize), "sizeof(T) > 0");;
        {
            let __p = p;
            if !__p.is_null() {
                let __p = base_ptr!(__p, __base) as *mut Node;
                let __f = (*__p).__vptr.get().__delete;
                __f(__p);
            }
        };
    }
}
impl std___unique_ptr_data_Node_ptr__std_default_delete_Node___true_ {
    pub unsafe fn constructor_4_1(
        this: *mut Self,
        mut p: *mut Node,
        _a1: LvalueRef<std___unique_ptr_data_Node_ptr__std_default_delete_Node___true_>,
        mut _a2: TrueType,
    ) {
        let _a1 =
            _a1.as_ptr() as *mut std___unique_ptr_data_Node_ptr__std_default_delete_Node___true_;
        (&raw mut (*this).pointer_).write(p);
    }
}
impl std___unique_ptr_data_Node_ptr__std_default_delete_Node___true_ {
    pub unsafe fn constructor_4_2(
        this: *mut Self,
        mut p: *mut Node,
        _a1: LvalueRef<std___unique_ptr_data_List_ptr__std_default_delete_List___true_>,
        mut _a2: TrueType,
    ) {
        let _a1 =
            _a1.as_ptr() as *mut std___unique_ptr_data_List_ptr__std_default_delete_List___true_;
        (&raw mut (*this).pointer_).write(p);
    }
}
impl std___unique_ptr_data_Node_ptr__std_default_delete_Node___true_ {
    pub unsafe fn constructor_4_3(
        this: *mut Self,
        mut p: *mut Node,
        _a1: LvalueRef<std___unique_ptr_data_Str_ptr__std_default_delete_Str___true_>,
        mut _a2: TrueType,
    ) {
        let _a1 =
            _a1.as_ptr() as *mut std___unique_ptr_data_Str_ptr__std_default_delete_Str___true_;
        (&raw mut (*this).pointer_).write(p);
    }
}
impl std___unique_ptr_data_Node_ptr__std_default_delete_Node___true_ {
    pub unsafe fn constructor_4_4(
        this: *mut Self,
        mut p: *mut Node,
        _a1: LvalueRef<std___unique_ptr_data_Num_ptr__std_default_delete_Num___true_>,
        mut _a2: TrueType,
    ) {
        let _a1 =
            _a1.as_ptr() as *mut std___unique_ptr_data_Num_ptr__std_default_delete_Num___true_;
        (&raw mut (*this).pointer_).write(p);
    }
}
impl std___unique_ptr_data_Node_ptr__std_default_delete_Node___true_ {
    pub unsafe fn constructor_4_5(
        this: *mut Self,
        mut p: *mut Node,
        _a1: LvalueRef<std___unique_ptr_data_Var_ptr__std_default_delete_Var___true_>,
        mut _a2: TrueType,
    ) {
        let _a1 =
            _a1.as_ptr() as *mut std___unique_ptr_data_Var_ptr__std_default_delete_Var___true_;
        (&raw mut (*this).pointer_).write(p);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___unique_ptr_data_Node_ptr__std_default_delete_Node___true_ {
    pub pointer_: *mut Node,
}
impl std___unique_ptr_data_Node_ptr__std_default_delete_Node___true_ {
    pub unsafe fn __destroy(this: LvalueRef<Self>, mut p: *mut Node) {
        let this =
            this.as_ptr() as *mut std___unique_ptr_data_Node_ptr__std_default_delete_Node___true_;
        let mut deleter: std_default_delete_Node_ = <std_default_delete_Node_>::default();
        std_default_delete_Node_::operator_call(LvalueRef::bind(&raw const deleter), p);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___unique_ptr_data_List_ptr__std_default_delete_List___true_ {
    pub pointer_: *mut List,
}
impl std___unique_ptr_data_List_ptr__std_default_delete_List___true_ {
    pub unsafe fn constructor_2(this: *mut Self, mut p: *mut List) {
        (&raw mut (*this).pointer_).write(p);
    }
    pub unsafe fn __destroy(this: LvalueRef<Self>, mut p: *mut List) {
        let this =
            this.as_ptr() as *mut std___unique_ptr_data_List_ptr__std_default_delete_List___true_;
        let mut deleter: std_default_delete_List_ = <std_default_delete_List_>::default();
        std_default_delete_List_::operator_call(LvalueRef::bind(&raw const deleter), p);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___unique_ptr_data_Str_ptr__std_default_delete_Str___true_ {
    pub pointer_: *mut Str,
}
impl std___unique_ptr_data_Str_ptr__std_default_delete_Str___true_ {
    pub unsafe fn constructor_2(this: *mut Self, mut p: *mut Str) {
        (&raw mut (*this).pointer_).write(p);
    }
    pub unsafe fn __destroy(this: LvalueRef<Self>, mut p: *mut Str) {
        let this =
            this.as_ptr() as *mut std___unique_ptr_data_Str_ptr__std_default_delete_Str___true_;
        let mut deleter: std_default_delete_Str_ = <std_default_delete_Str_>::default();
        std_default_delete_Str_::operator_call(LvalueRef::bind(&raw const deleter), p);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___unique_ptr_data_Num_ptr__std_default_delete_Num___true_ {
    pub pointer_: *mut Num,
}
impl std___unique_ptr_data_Num_ptr__std_default_delete_Num___true_ {
    pub unsafe fn constructor_2(this: *mut Self, mut p: *mut Num) {
        (&raw mut (*this).pointer_).write(p);
    }
    pub unsafe fn __destroy(this: LvalueRef<Self>, mut p: *mut Num) {
        let this =
            this.as_ptr() as *mut std___unique_ptr_data_Num_ptr__std_default_delete_Num___true_;
        let mut deleter: std_default_delete_Num_ = <std_default_delete_Num_>::default();
        std_default_delete_Num_::operator_call(LvalueRef::bind(&raw const deleter), p);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___unique_ptr_data_Var_ptr__std_default_delete_Var___true_ {
    pub pointer_: *mut Var,
}
impl std___unique_ptr_data_Var_ptr__std_default_delete_Var___true_ {
    pub unsafe fn constructor_2(this: *mut Self, mut p: *mut Var) {
        (&raw mut (*this).pointer_).write(p);
    }
    pub unsafe fn __destroy(this: LvalueRef<Self>, mut p: *mut Var) {
        let this =
            this.as_ptr() as *mut std___unique_ptr_data_Var_ptr__std_default_delete_Var___true_;
        let mut deleter: std_default_delete_Var_ = <std_default_delete_Var_>::default();
        std_default_delete_Var_::operator_call(LvalueRef::bind(&raw const deleter), p);
    }
}
impl std_unique_ptr_Node__std_default_delete_Node__ {
    pub unsafe fn constructor_7_1(
        this: *mut Self,
        other: RvalueRef<std_unique_ptr_List__std_default_delete_List__>,
    ) {
        let other = other.as_ptr() as *mut std_unique_ptr_List__std_default_delete_List__;
        std___unique_ptr_data_Node_ptr__std_default_delete_Node___true_::constructor_4_2(
            &raw mut (*this).data_,
            base_ptr!(
                std_unique_ptr_List__std_default_delete_List__::release(LvalueRef::bind(
                    &raw mut (*other)
                ),),
                __base
            ) as *mut Node,
            LvalueRef::bind(&mut (*other).data_),
            TrueType,
        );
    }
}
impl std_unique_ptr_Node__std_default_delete_Node__ {
    pub unsafe fn constructor_7_2(
        this: *mut Self,
        other: RvalueRef<std_unique_ptr_Str__std_default_delete_Str__>,
    ) {
        let other = other.as_ptr() as *mut std_unique_ptr_Str__std_default_delete_Str__;
        std___unique_ptr_data_Node_ptr__std_default_delete_Node___true_::constructor_4_3(
            &raw mut (*this).data_,
            base_ptr!(
                std_unique_ptr_Str__std_default_delete_Str__::release(LvalueRef::bind(
                    &raw mut (*other)
                ),),
                __base
            ) as *mut Node,
            LvalueRef::bind(&mut (*other).data_),
            TrueType,
        );
    }
}
impl std_unique_ptr_Node__std_default_delete_Node__ {
    pub unsafe fn constructor_7_3(
        this: *mut Self,
        other: RvalueRef<std_unique_ptr_Num__std_default_delete_Num__>,
    ) {
        let other = other.as_ptr() as *mut std_unique_ptr_Num__std_default_delete_Num__;
        std___unique_ptr_data_Node_ptr__std_default_delete_Node___true_::constructor_4_4(
            &raw mut (*this).data_,
            base_ptr!(
                std_unique_ptr_Num__std_default_delete_Num__::release(LvalueRef::bind(
                    &raw mut (*other)
                ),),
                __base
            ) as *mut Node,
            LvalueRef::bind(&mut (*other).data_),
            TrueType,
        );
    }
}
impl std_unique_ptr_Node__std_default_delete_Node__ {
    pub unsafe fn constructor_7_4(
        this: *mut Self,
        other: RvalueRef<std_unique_ptr_Var__std_default_delete_Var__>,
    ) {
        let other = other.as_ptr() as *mut std_unique_ptr_Var__std_default_delete_Var__;
        std___unique_ptr_data_Node_ptr__std_default_delete_Node___true_::constructor_4_5(
            &raw mut (*this).data_,
            base_ptr!(
                std_unique_ptr_Var__std_default_delete_Var__::release(LvalueRef::bind(
                    &raw mut (*other)
                ),),
                __base
            ) as *mut Node,
            LvalueRef::bind(&mut (*other).data_),
            TrueType,
        );
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
pub struct std_unique_ptr_Node__std_default_delete_Node__ {
    data_: std___unique_ptr_data_Node_ptr__std_default_delete_Node___true_,
}
impl std_unique_ptr_Node__std_default_delete_Node__ {
    pub unsafe fn constructor_6(
        this: *mut Self,
        other: RvalueRef<std_unique_ptr_Node__std_default_delete_Node__>,
    ) {
        let other = other.as_ptr() as *mut std_unique_ptr_Node__std_default_delete_Node__;
        std___unique_ptr_data_Node_ptr__std_default_delete_Node___true_::constructor_4_1(
            &raw mut (*this).data_,
            std_unique_ptr_Node__std_default_delete_Node__::release(LvalueRef::bind(
                &raw mut (*other),
            )),
            LvalueRef::bind(&mut (*other).data_),
            TrueType,
        );
    }
    pub unsafe fn operator_deref(this: LvalueRef<Const<Self>>) -> LvalueRef<Node> {
        let this = this.as_ptr() as *const std_unique_ptr_Node__std_default_delete_Node__;
        return LvalueRef::bind(&mut (*(*this).data_.pointer_));
    }
    pub unsafe fn operator_arrow(this: LvalueRef<Const<Self>>) -> *mut Node {
        let this = this.as_ptr() as *const std_unique_ptr_Node__std_default_delete_Node__;
        return (*this).data_.pointer_;
    }
    pub unsafe fn get(this: LvalueRef<Const<Self>>) -> *mut Node {
        let this = this.as_ptr() as *const std_unique_ptr_Node__std_default_delete_Node__;
        return (*this).data_.pointer_;
    }
    pub unsafe fn release(this: LvalueRef<Self>) -> *mut Node {
        let this = this.as_ptr() as *mut std_unique_ptr_Node__std_default_delete_Node__;
        let mut p: *mut Node = (*this).data_.pointer_;
        (*this).data_.pointer_ = std::ptr::null_mut();
        return p;
    }
}
impl Destructible for std_unique_ptr_Node__std_default_delete_Node__ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.as_ptr() as *mut std_unique_ptr_Node__std_default_delete_Node__;
        if !(((*this).data_.pointer_).is_null()) {
            {
                let _p: *mut Node = (*this).data_.pointer_;
                std___unique_ptr_data_Node_ptr__std_default_delete_Node___true_::__destroy(
                    LvalueRef::bind(&raw mut (*this).data_),
                    _p,
                )
            };
        }
        (*this).data_.pointer_ = std::ptr::null_mut();
    }
}
impl std_unique_ptr_List__std_default_delete_List__ {
    pub unsafe fn constructor_3_1(this: *mut Self, mut p: *mut List) {
        std___unique_ptr_data_List_ptr__std_default_delete_List___true_::constructor_2(
            &raw mut (*this).data_,
            p,
        );
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
pub struct std_unique_ptr_List__std_default_delete_List__ {
    data_: std___unique_ptr_data_List_ptr__std_default_delete_List___true_,
}
impl std_unique_ptr_List__std_default_delete_List__ {
    pub unsafe fn operator_arrow(this: LvalueRef<Const<Self>>) -> *mut List {
        let this = this.as_ptr() as *const std_unique_ptr_List__std_default_delete_List__;
        return (*this).data_.pointer_;
    }
    pub unsafe fn release(this: LvalueRef<Self>) -> *mut List {
        let this = this.as_ptr() as *mut std_unique_ptr_List__std_default_delete_List__;
        let mut p: *mut List = (*this).data_.pointer_;
        (*this).data_.pointer_ = std::ptr::null_mut();
        return p;
    }
}
impl Destructible for std_unique_ptr_List__std_default_delete_List__ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.as_ptr() as *mut std_unique_ptr_List__std_default_delete_List__;
        if !(((*this).data_.pointer_).is_null()) {
            {
                let _p: *mut List = (*this).data_.pointer_;
                std___unique_ptr_data_List_ptr__std_default_delete_List___true_::__destroy(
                    LvalueRef::bind(&raw mut (*this).data_),
                    _p,
                )
            };
        }
        (*this).data_.pointer_ = std::ptr::null_mut();
    }
}
impl std_unique_ptr_Str__std_default_delete_Str__ {
    pub unsafe fn constructor_3_1(this: *mut Self, mut p: *mut Str) {
        std___unique_ptr_data_Str_ptr__std_default_delete_Str___true_::constructor_2(
            &raw mut (*this).data_,
            p,
        );
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
pub struct std_unique_ptr_Str__std_default_delete_Str__ {
    data_: std___unique_ptr_data_Str_ptr__std_default_delete_Str___true_,
}
impl std_unique_ptr_Str__std_default_delete_Str__ {
    pub unsafe fn release(this: LvalueRef<Self>) -> *mut Str {
        let this = this.as_ptr() as *mut std_unique_ptr_Str__std_default_delete_Str__;
        let mut p: *mut Str = (*this).data_.pointer_;
        (*this).data_.pointer_ = std::ptr::null_mut();
        return p;
    }
}
impl Destructible for std_unique_ptr_Str__std_default_delete_Str__ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.as_ptr() as *mut std_unique_ptr_Str__std_default_delete_Str__;
        if !(((*this).data_.pointer_).is_null()) {
            {
                let _p: *mut Str = (*this).data_.pointer_;
                std___unique_ptr_data_Str_ptr__std_default_delete_Str___true_::__destroy(
                    LvalueRef::bind(&raw mut (*this).data_),
                    _p,
                )
            };
        }
        (*this).data_.pointer_ = std::ptr::null_mut();
    }
}
impl std_unique_ptr_Num__std_default_delete_Num__ {
    pub unsafe fn constructor_3_1(this: *mut Self, mut p: *mut Num) {
        std___unique_ptr_data_Num_ptr__std_default_delete_Num___true_::constructor_2(
            &raw mut (*this).data_,
            p,
        );
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
pub struct std_unique_ptr_Num__std_default_delete_Num__ {
    data_: std___unique_ptr_data_Num_ptr__std_default_delete_Num___true_,
}
impl std_unique_ptr_Num__std_default_delete_Num__ {
    pub unsafe fn release(this: LvalueRef<Self>) -> *mut Num {
        let this = this.as_ptr() as *mut std_unique_ptr_Num__std_default_delete_Num__;
        let mut p: *mut Num = (*this).data_.pointer_;
        (*this).data_.pointer_ = std::ptr::null_mut();
        return p;
    }
}
impl Destructible for std_unique_ptr_Num__std_default_delete_Num__ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.as_ptr() as *mut std_unique_ptr_Num__std_default_delete_Num__;
        if !(((*this).data_.pointer_).is_null()) {
            {
                let _p: *mut Num = (*this).data_.pointer_;
                std___unique_ptr_data_Num_ptr__std_default_delete_Num___true_::__destroy(
                    LvalueRef::bind(&raw mut (*this).data_),
                    _p,
                )
            };
        }
        (*this).data_.pointer_ = std::ptr::null_mut();
    }
}
impl std_unique_ptr_Var__std_default_delete_Var__ {
    pub unsafe fn constructor_3_1(this: *mut Self, mut p: *mut Var) {
        std___unique_ptr_data_Var_ptr__std_default_delete_Var___true_::constructor_2(
            &raw mut (*this).data_,
            p,
        );
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
pub struct std_unique_ptr_Var__std_default_delete_Var__ {
    data_: std___unique_ptr_data_Var_ptr__std_default_delete_Var___true_,
}
impl std_unique_ptr_Var__std_default_delete_Var__ {
    pub unsafe fn release(this: LvalueRef<Self>) -> *mut Var {
        let this = this.as_ptr() as *mut std_unique_ptr_Var__std_default_delete_Var__;
        let mut p: *mut Var = (*this).data_.pointer_;
        (*this).data_.pointer_ = std::ptr::null_mut();
        return p;
    }
}
impl Destructible for std_unique_ptr_Var__std_default_delete_Var__ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.as_ptr() as *mut std_unique_ptr_Var__std_default_delete_Var__;
        if !(((*this).data_.pointer_).is_null()) {
            {
                let _p: *mut Var = (*this).data_.pointer_;
                std___unique_ptr_data_Var_ptr__std_default_delete_Var___true_::__destroy(
                    LvalueRef::bind(&raw mut (*this).data_),
                    _p,
                )
            };
        }
        (*this).data_.pointer_ = std::ptr::null_mut();
    }
}
pub unsafe fn make_unique_38(__return: *mut std_unique_ptr_List__std_default_delete_List__) {
    std_unique_ptr_List__std_default_delete_List__::constructor_3_1(__return, {
        let __p: *mut List = Box::leak(Box::new(<List>::zero_init()));
        List::constructor_1(__p);
        __p
    });
    return;
}
pub unsafe fn make_unique_39(
    __return: *mut std_unique_ptr_Str__std_default_delete_Str__,
    args: RvalueRef<Vec<libc::c_char>>,
) {
    let args = args.as_ptr() as *mut Vec<libc::c_char>;
    {
        temporary!(__tmp_10: Vec<libc::c_char> = ZeroInitialization::zero_init());
        std_unique_ptr_Str__std_default_delete_Str__::constructor_3_1(__return, {
            let __p: *mut Str = Box::leak(Box::new(<Str>::zero_init()));
            Str::constructor_1(
                __p,
                ParameterObject::bind(temporary!(
                    __tmp_10 = std::mem::replace(&mut (*args), vec![0])
                )),
            );
            __p
        })
    };
    return;
}
pub unsafe fn make_unique_40(
    __return: *mut std_unique_ptr_Num__std_default_delete_Num__,
    args: LvalueRef<f64>,
) {
    let args = args.as_ptr() as *mut f64;
    std_unique_ptr_Num__std_default_delete_Num__::constructor_3_1(__return, {
        let __p: *mut Num = Box::leak(Box::new(<Num>::zero_init()));
        Num::constructor_1(__p, *args);
        __p
    });
    return;
}
pub unsafe fn make_unique_41(
    __return: *mut std_unique_ptr_Var__std_default_delete_Var__,
    args: RvalueRef<Vec<libc::c_char>>,
) {
    let args = args.as_ptr() as *mut Vec<libc::c_char>;
    {
        temporary!(__tmp_11: Vec<libc::c_char> = ZeroInitialization::zero_init());
        std_unique_ptr_Var__std_default_delete_Var__::constructor_3_1(__return, {
            let __p: *mut Var = Box::leak(Box::new(<Var>::zero_init()));
            Var::constructor_1(
                __p,
                ParameterObject::bind(temporary!(
                    __tmp_11 = std::mem::replace(&mut (*args), vec![0])
                )),
            );
            __p
        })
    };
    return;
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
#[derive(CppRecord, Destructible, Memberwise)]
#[virtual_delete]
#[memberwise(copy_assign, move_assign)]
pub struct std_bad_cast {
    pub __base: std_exception,
}
impl std_bad_cast {
    const __VTABLE_0: std_exception_VTable = std_exception_VTable {
        __type: TypeInfo::of::<std_bad_cast>(c"St8bad_cast"),
        __cast: |__this, __type| unsafe {
            let __p = derived_ptr!(__this, std_bad_cast, __base) as *mut std_bad_cast;
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<std_bad_cast>() {
                return __p.cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |__this| unsafe {
            let __p = derived_ptr!(__this, std_bad_cast, __base) as *mut std_bad_cast;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
            ::std::mem::drop(Box::from_raw(__p));
        },
        __destroy: |__this| unsafe {
            let __p = derived_ptr!(__this, std_bad_cast, __base) as *mut std_bad_cast;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        what: |__this| unsafe {
            std_bad_cast::what(LvalueRef::bind(derived_ptr!(
                __this.as_ptr() as *const std_exception,
                std_bad_cast,
                __base
            ) as *const std_bad_cast))
        },
    };
    pub unsafe fn what_virtual(this: LvalueRef<Const<std_bad_cast>>) -> *const libc::c_char {
        std_exception::what_virtual(LvalueRef::bind(base_ptr!(
            this.as_ptr() as *const std_bad_cast,
            __base
        ) as *const std_exception))
    }
}
impl std_bad_cast {
    unsafe fn delete_virtual(__p: *mut std_bad_cast) {
        let __p = base_ptr!(__p, __base) as *mut std_exception;
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl std_bad_cast {
    unsafe fn destroy_virtual(this: LvalueRef<std_bad_cast>) {
        let __p = this.as_ptr() as *mut std_bad_cast;
        let __p = base_ptr!(__p, __base) as *mut std_exception;
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl std_bad_cast {
    pub unsafe fn what(this: LvalueRef<Const<Self>>) -> *const libc::c_char {
        let this = this.as_ptr() as *const std_bad_cast;
        return c"std::bad_cast".as_ptr();
    }
    pub unsafe fn constructor_2(this: *mut Self, _a0: LvalueRef<Const<std_bad_cast>>) {
        let _a0 = _a0.as_ptr() as *const std_bad_cast;
        std_exception::constructor_2(&raw mut (*this).__base, LvalueRef::bind(&(*_a0).__base));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&std_bad_cast::__VTABLE_0));
    }
    pub unsafe fn constructor_3(this: *mut Self, _a0: RvalueRef<std_bad_cast>) {
        let _a0 = _a0.as_ptr() as *mut std_bad_cast;
        std_exception::constructor_2(&raw mut (*this).__base, LvalueRef::bind(&mut (*_a0).__base));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&std_bad_cast::__VTABLE_0));
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        std_exception::constructor_1(&raw mut (*this).__base);
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&std_bad_cast::__VTABLE_0));
    }
}
impl std_shared_ptr_Env_ {
    pub unsafe fn constructor_3_1(this: *mut Self, mut p: *mut Env) {
        (&raw mut (*this).pointer_).write(p);
        (&raw mut (*this).block_)
            .write(std_shared_ptr_Env_::__new_block_39_struct_Env(p, FalseType));
        std_shared_ptr_Env_::__share_this_43_struct_Env(LvalueRef::bind(this), p);
    }
}
impl std_shared_ptr_Env_ {
    pub unsafe fn constructor_8_2(
        this: *mut Self,
        other: LvalueRef<Const<std_shared_ptr_Env_>>,
        mut p: *mut Env,
    ) {
        let other = other.as_ptr() as *const std_shared_ptr_Env_;
        (&raw mut (*this).pointer_).write(p);
        (&raw mut (*this).block_).write((*other).block_);
        std___control_block::acquire((*this).block_);
    }
}
impl std_shared_ptr_Env_ {
    pub unsafe fn constructor_13_3(this: *mut Self, other: LvalueRef<Const<std_weak_ptr_Env_>>) {
        let other = other.as_ptr() as *const std_weak_ptr_Env_;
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
#[derive(CppRecord)]
pub struct std_shared_ptr_Env_ {
    pointer_: *mut Env,
    block_: *mut std___control_block,
}
impl std_shared_ptr_Env_ {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn constructor_2(this: *mut Self, mut _a0: *mut ::libc::c_void) {
        (&raw mut (*this).pointer_).write(std::ptr::null_mut());
        (&raw mut (*this).block_).write(std::ptr::null_mut());
    }
    pub unsafe fn constructor_9(this: *mut Self, other: LvalueRef<Const<std_shared_ptr_Env_>>) {
        let other = other.as_ptr() as *const std_shared_ptr_Env_;
        (&raw mut (*this).pointer_).write((*other).pointer_);
        (&raw mut (*this).block_).write((*other).block_);
        std___control_block::acquire((*this).block_);
    }
    pub unsafe fn constructor_11(this: *mut Self, other: RvalueRef<std_shared_ptr_Env_>) {
        let other = other.as_ptr() as *mut std_shared_ptr_Env_;
        (&raw mut (*this).pointer_).write((*other).pointer_);
        (&raw mut (*this).block_).write((*other).block_);
        (*other).pointer_ = std::ptr::null_mut();
        (*other).block_ = std::ptr::null_mut();
    }
    pub unsafe fn swap(this: LvalueRef<Self>, other: LvalueRef<std_shared_ptr_Env_>) {
        let this = this.as_ptr() as *mut std_shared_ptr_Env_;
        let other = other.as_ptr() as *mut std_shared_ptr_Env_;
        swap(
            (&mut (*this).pointer_).bind_lvalue(),
            (&mut (*other).pointer_).bind_lvalue(),
        );
        swap(
            (&mut (*this).block_).bind_lvalue(),
            (&mut (*other).block_).bind_lvalue(),
        );
    }
    pub unsafe fn get(this: LvalueRef<Const<Self>>) -> *mut Env {
        let this = this.as_ptr() as *const std_shared_ptr_Env_;
        return (*this).pointer_;
    }
    pub unsafe fn operator_deref(this: LvalueRef<Const<Self>>) -> LvalueRef<Env> {
        let this = this.as_ptr() as *const std_shared_ptr_Env_;
        return LvalueRef::bind(&mut (*(*this).pointer_));
    }
    pub unsafe fn operator_arrow(this: LvalueRef<Const<Self>>) -> *mut Env {
        let this = this.as_ptr() as *const std_shared_ptr_Env_;
        return (*this).pointer_;
    }
    unsafe fn __new_block_39_struct_Env(
        mut p: *mut Env,
        mut _a1: FalseType,
    ) -> *mut std___control_block {
        const _: () = assert!(true, "!is_void<U>::value");;
        const _: () = assert!((::std::mem::size_of::<Env>()) > (0_usize), "sizeof(U) > 0");;
        match ::libcc2rs::catch::<*mut std___control_block>(&["..."], || unsafe {
            return ::libcc2rs::Flow::Return(base_ptr!(
                {
                    let __p: *mut std___pointer_block_Env_ =
                        Box::leak(Box::new(<std___pointer_block_Env_>::zero_init()));
                    std___pointer_block_Env_::constructor_1(__p, p);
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
                        Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
                        ::std::mem::drop(Box::from_raw(__p))
                    }
                };
                ::libcc2rs::rethrow();
            }
            _ => unreachable!(),
        };
        panic!("ub: non-void function does not return a value")
    }
    unsafe fn __share_41_struct_Env_class_std_enable_shared_from_this_struct_Env_(
        this: LvalueRef<Self>,
        mut p: *mut Env,
        mut _a1: FalseType,
        mut _a2: i32,
    ) {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.as_ptr() as *mut std_shared_ptr_Env_;
        let mut base: *const std_enable_shared_from_this_Env_ = __shared_from_this_base_42(
            base_ptr!(p, __base) as *const std_enable_shared_from_this_Env_,
        );
        if !((base).is_null()) {
            {
                temporary!(__tmp_12: std_shared_ptr_Env_ = ZeroInitialization::zero_init());
                {
                    let __object = &raw const (*base);
                    temporary!(
                        __tmp_12,
                        std_shared_ptr_Env_::constructor_8_2(
                            &raw mut __tmp_12,
                            LvalueRef::bind(&(*this)),
                            p
                        )
                    );
                    std_enable_shared_from_this_Env_::__share_5_struct_Env(
                        LvalueRef::bind(__object),
                        LvalueRef::bind(&mut __tmp_12),
                    )
                }
            };
        }
    }
    unsafe fn __share_this_43_struct_Env(this: LvalueRef<Self>, mut p: *mut Env) {
        let this = this.as_ptr() as *mut std_shared_ptr_Env_;
        std_shared_ptr_Env_::__share_41_struct_Env_class_std_enable_shared_from_this_struct_Env_(
            LvalueRef::bind(this),
            p,
            FalseType,
            0,
        );
    }
}
impl Destructible for std_shared_ptr_Env_ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std_shared_ptr_Env_;
        std___control_block::release((*this).block_);
    }
}
impl CopyAssignable for std_shared_ptr_Env_ {
    unsafe fn copy_assign(
        this: LvalueRef<Self>,
        other: LvalueRef<Const<std_shared_ptr_Env_>>,
    ) -> LvalueRef<std_shared_ptr_Env_> {
        let this = this.as_ptr() as *mut std_shared_ptr_Env_;
        let other = other.as_ptr() as *const std_shared_ptr_Env_;
        {
            temporary!(__tmp_13: std_shared_ptr_Env_ = ZeroInitialization::zero_init());
            std_shared_ptr_Env_::swap(
                LvalueRef::bind(
                    &mut (*(temporary!(
                        __tmp_13,
                        std_shared_ptr_Env_::constructor_9(
                            &raw mut __tmp_13,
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
impl MoveAssignable for std_shared_ptr_Env_ {
    unsafe fn move_assign(
        this: LvalueRef<Self>,
        other: RvalueRef<std_shared_ptr_Env_>,
    ) -> LvalueRef<std_shared_ptr_Env_> {
        let this = this.as_ptr() as *mut std_shared_ptr_Env_;
        let other = other.as_ptr() as *mut std_shared_ptr_Env_;
        {
            temporary!(__tmp_14: std_shared_ptr_Env_ = ZeroInitialization::zero_init());
            std_shared_ptr_Env_::swap(
                LvalueRef::bind(
                    &mut (*(temporary!(
                        __tmp_14,
                        std_shared_ptr_Env_::constructor_11(
                            &raw mut __tmp_14,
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
impl Default for std_shared_ptr_Env_ {
    fn default() -> Self {
        unsafe {
            std_shared_ptr_Env_ {
                pointer_: std::ptr::null_mut(),
                block_: std::ptr::null_mut(),
            }
        }
    }
}
impl std_shared_ptr_Closure_ {
    pub unsafe fn constructor_3_1(this: *mut Self, mut p: *mut Closure) {
        (&raw mut (*this).pointer_).write(p);
        (&raw mut (*this).block_).write(std_shared_ptr_Closure_::__new_block_39_struct_Closure(
            p, FalseType,
        ));
        std_shared_ptr_Closure_::__share_this_43_struct_Closure(LvalueRef::bind(this), p);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord)]
pub struct std_shared_ptr_Closure_ {
    pointer_: *mut Closure,
    block_: *mut std___control_block,
}
impl std_shared_ptr_Closure_ {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn constructor_9(this: *mut Self, other: LvalueRef<Const<std_shared_ptr_Closure_>>) {
        let other = other.as_ptr() as *const std_shared_ptr_Closure_;
        (&raw mut (*this).pointer_).write((*other).pointer_);
        (&raw mut (*this).block_).write((*other).block_);
        std___control_block::acquire((*this).block_);
    }
    pub unsafe fn constructor_11(this: *mut Self, other: RvalueRef<std_shared_ptr_Closure_>) {
        let other = other.as_ptr() as *mut std_shared_ptr_Closure_;
        (&raw mut (*this).pointer_).write((*other).pointer_);
        (&raw mut (*this).block_).write((*other).block_);
        (*other).pointer_ = std::ptr::null_mut();
        (*other).block_ = std::ptr::null_mut();
    }
    pub unsafe fn swap(this: LvalueRef<Self>, other: LvalueRef<std_shared_ptr_Closure_>) {
        let this = this.as_ptr() as *mut std_shared_ptr_Closure_;
        let other = other.as_ptr() as *mut std_shared_ptr_Closure_;
        swap(
            (&mut (*this).pointer_).bind_lvalue(),
            (&mut (*other).pointer_).bind_lvalue(),
        );
        swap(
            (&mut (*this).block_).bind_lvalue(),
            (&mut (*other).block_).bind_lvalue(),
        );
    }
    pub unsafe fn operator_arrow(this: LvalueRef<Const<Self>>) -> *mut Closure {
        let this = this.as_ptr() as *const std_shared_ptr_Closure_;
        return (*this).pointer_;
    }
    unsafe fn __new_block_39_struct_Closure(
        mut p: *mut Closure,
        mut _a1: FalseType,
    ) -> *mut std___control_block {
        const _: () = assert!(true, "!is_void<U>::value");;
        const _: () = assert!(
            (::std::mem::size_of::<Closure>()) > (0_usize),
            "sizeof(U) > 0"
        );;
        match ::libcc2rs::catch::<*mut std___control_block>(&["..."], || unsafe {
            return ::libcc2rs::Flow::Return(base_ptr!(
                {
                    let __p: *mut std___pointer_block_Closure_ =
                        Box::leak(Box::new(<std___pointer_block_Closure_>::zero_init()));
                    std___pointer_block_Closure_::constructor_1(__p, p);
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
                        Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
                        ::std::mem::drop(Box::from_raw(__p))
                    }
                };
                ::libcc2rs::rethrow();
            }
            _ => unreachable!(),
        };
        panic!("ub: non-void function does not return a value")
    }
    unsafe fn __share_42_struct_Closure_struct_std_integral_constant__Bool__false_(
        this: LvalueRef<Self>,
        mut _a0: *mut Closure,
        mut _a1: FalseType,
        mut _a2: i64,
    ) {
        let this = this.as_ptr() as *mut std_shared_ptr_Closure_;
    }
    unsafe fn __share_this_43_struct_Closure(this: LvalueRef<Self>, mut p: *mut Closure) {
        let this = this.as_ptr() as *mut std_shared_ptr_Closure_;
        std_shared_ptr_Closure_::__share_42_struct_Closure_struct_std_integral_constant__Bool__false_ ( LvalueRef::bind(this ) , p , FalseType , 0_i64 , ) ;
    }
}
impl Destructible for std_shared_ptr_Closure_ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std_shared_ptr_Closure_;
        std___control_block::release((*this).block_);
    }
}
impl CopyAssignable for std_shared_ptr_Closure_ {
    unsafe fn copy_assign(
        this: LvalueRef<Self>,
        other: LvalueRef<Const<std_shared_ptr_Closure_>>,
    ) -> LvalueRef<std_shared_ptr_Closure_> {
        let this = this.as_ptr() as *mut std_shared_ptr_Closure_;
        let other = other.as_ptr() as *const std_shared_ptr_Closure_;
        {
            temporary!(__tmp_15: std_shared_ptr_Closure_ = ZeroInitialization::zero_init());
            std_shared_ptr_Closure_::swap(
                LvalueRef::bind(
                    &mut (*(temporary!(
                        __tmp_15,
                        std_shared_ptr_Closure_::constructor_9(
                            &raw mut __tmp_15,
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
impl MoveAssignable for std_shared_ptr_Closure_ {
    unsafe fn move_assign(
        this: LvalueRef<Self>,
        other: RvalueRef<std_shared_ptr_Closure_>,
    ) -> LvalueRef<std_shared_ptr_Closure_> {
        let this = this.as_ptr() as *mut std_shared_ptr_Closure_;
        let other = other.as_ptr() as *mut std_shared_ptr_Closure_;
        {
            temporary!(__tmp_16: std_shared_ptr_Closure_ = ZeroInitialization::zero_init());
            std_shared_ptr_Closure_::swap(
                LvalueRef::bind(
                    &mut (*(temporary!(
                        __tmp_16,
                        std_shared_ptr_Closure_::constructor_11(
                            &raw mut __tmp_16,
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
impl Default for std_shared_ptr_Closure_ {
    fn default() -> Self {
        unsafe {
            std_shared_ptr_Closure_ {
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
pub struct std_shared_ptr_const_Env_ {
    pointer_: *const Env,
    block_: *mut std___control_block,
}
impl std_shared_ptr_const_Env_ {}
impl std_weak_ptr_Env_ {
    pub unsafe fn constructor_4_1(this: *mut Self, other: LvalueRef<Const<std_shared_ptr_Env_>>) {
        let other = other.as_ptr() as *const std_shared_ptr_Env_;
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
pub struct std_weak_ptr_Env_ {
    pointer_: *mut Env,
    block_: *mut std___control_block,
}
impl std_weak_ptr_Env_ {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn swap(this: LvalueRef<Self>, other: LvalueRef<std_weak_ptr_Env_>) {
        let this = this.as_ptr() as *mut std_weak_ptr_Env_;
        let other = other.as_ptr() as *mut std_weak_ptr_Env_;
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
        let this = this.as_ptr() as *const std_weak_ptr_Env_;
        return if ((*this).block_).is_null() {
            0_i64
        } else {
            ::libcc2rs::atomic_load_unsafe(&mut (*(*this).block_).uses as *mut i64)
        };
    }
    pub unsafe fn expired(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.as_ptr() as *const std_weak_ptr_Env_;
        return (std_weak_ptr_Env_::use_count(LvalueRef::bind(this))) == (0_i64);
    }
    pub unsafe fn operator_assign_10_struct_Env_void(
        this: LvalueRef<Self>,
        other: LvalueRef<Const<std_shared_ptr_Env_>>,
    ) -> LvalueRef<std_weak_ptr_Env_> {
        let this = this.as_ptr() as *mut std_weak_ptr_Env_;
        let other = other.as_ptr() as *const std_shared_ptr_Env_;
        {
            temporary!(__tmp_17: std_weak_ptr_Env_ = ZeroInitialization::zero_init());
            std_weak_ptr_Env_::swap(
                LvalueRef::bind(
                    &mut (*(temporary!(
                        __tmp_17,
                        std_weak_ptr_Env_::constructor_4_1(
                            &raw mut __tmp_17,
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
impl Destructible for std_weak_ptr_Env_ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std_weak_ptr_Env_;
        std___control_block::release_weak((*this).block_);
    }
}
impl Default for std_weak_ptr_Env_ {
    fn default() -> Self {
        unsafe {
            std_weak_ptr_Env_ {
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
pub struct std_weak_ptr_const_Env_ {
    pointer_: *const Env,
    block_: *mut std___control_block,
}
impl std_weak_ptr_const_Env_ {}
pub unsafe fn __shared_from_this_base_42(
    mut base: *const std_enable_shared_from_this_Env_,
) -> *const std_enable_shared_from_this_Env_ {
    return base;
}
#[repr(C)]
#[derive(TypeTraits, CppRecord, MoveAssignable)]
pub struct std_enable_shared_from_this_Env_ {
    weak_this_: std_weak_ptr_Env_,
}
impl std_enable_shared_from_this_Env_ {
    pub unsafe fn shared_from_this_1(this: LvalueRef<Self>, __return: *mut std_shared_ptr_Env_) {
        let this = this.as_ptr() as *mut std_enable_shared_from_this_Env_;
        std_shared_ptr_Env_::constructor_13_3(__return, LvalueRef::bind(&(*this).weak_this_));
        return;
    }
    unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    unsafe fn constructor_2(
        this: *mut Self,
        _a0: LvalueRef<Const<std_enable_shared_from_this_Env_>>,
    ) {
        let _a0 = _a0.as_ptr() as *const std_enable_shared_from_this_Env_;
        (&raw mut (*this).weak_this_).write(<std_weak_ptr_Env_>::default());
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).weak_this_));
            }
        });
    }
    pub unsafe fn __share_5_struct_Env(
        this: LvalueRef<Const<Self>>,
        p: LvalueRef<Const<std_shared_ptr_Env_>>,
    ) {
        let this = this.as_ptr() as *const std_enable_shared_from_this_Env_;
        let p = p.as_ptr() as *const std_shared_ptr_Env_;
        if std_weak_ptr_Env_::expired(LvalueRef::bind(
            &raw const (*(&raw const (*this).weak_this_).cast_mut()),
        )) {
            std_weak_ptr_Env_::operator_assign_10_struct_Env_void(
                LvalueRef::bind(&raw mut (*(&raw const (*this).weak_this_).cast_mut())),
                LvalueRef::bind(p),
            );
        }
    }
}
impl CopyAssignable for std_enable_shared_from_this_Env_ {
    unsafe fn copy_assign(
        this: LvalueRef<Self>,
        _a0: LvalueRef<Const<std_enable_shared_from_this_Env_>>,
    ) -> LvalueRef<std_enable_shared_from_this_Env_> {
        let this = this.as_ptr() as *mut std_enable_shared_from_this_Env_;
        let _a0 = _a0.as_ptr() as *const std_enable_shared_from_this_Env_;
        return LvalueRef::bind(&mut (*this));
    }
}
impl Destructible for std_enable_shared_from_this_Env_ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std_enable_shared_from_this_Env_;
        Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).weak_this_));
    }
}
impl Default for std_enable_shared_from_this_Env_ {
    fn default() -> Self {
        unsafe {
            std_enable_shared_from_this_Env_ {
                weak_this_: <std_weak_ptr_Env_>::default(),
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
pub struct std___pointer_block_Env_ {
    pub __base: std___control_block,
    pointer_: *mut Env,
}
impl std___pointer_block_Env_ {
    const __VTABLE_0: std___control_block_VTable = std___control_block_VTable {
        __type: TypeInfo::of::<std___pointer_block_Env_>(c"St15__pointer_blockI3EnvE"),
        __cast: |__this, __type| unsafe {
            let __p = derived_ptr!(__this, std___pointer_block_Env_, __base)
                as *mut std___pointer_block_Env_;
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<std___pointer_block_Env_>() {
                return __p.cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |__this| unsafe {
            let __p = derived_ptr!(__this, std___pointer_block_Env_, __base)
                as *mut std___pointer_block_Env_;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
            ::std::mem::drop(Box::from_raw(__p));
        },
        __destroy: |__this| unsafe {
            let __p = derived_ptr!(__this, std___pointer_block_Env_, __base)
                as *mut std___pointer_block_Env_;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        dispose: |__this| unsafe {
            std___pointer_block_Env_::dispose(LvalueRef::bind(derived_ptr!(
                __this.as_ptr() as *mut std___control_block,
                std___pointer_block_Env_,
                __base
            )
                as *mut std___pointer_block_Env_))
        },
        deleter: |__this, __a0| unsafe {
            std___control_block::deleter(
                LvalueRef::bind(__this.as_ptr() as *mut std___control_block),
                __a0,
            )
        },
    };
    pub unsafe fn dispose_virtual(this: LvalueRef<std___pointer_block_Env_>) {
        std___control_block::dispose_virtual(LvalueRef::bind(base_ptr!(
            this.as_ptr() as *mut std___pointer_block_Env_,
            __base
        ) as *mut std___control_block))
    }
}
impl std___pointer_block_Env_ {
    unsafe fn delete_virtual(__p: *mut std___pointer_block_Env_) {
        let __p = base_ptr!(__p, __base) as *mut std___control_block;
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl std___pointer_block_Env_ {
    unsafe fn destroy_virtual(this: LvalueRef<std___pointer_block_Env_>) {
        let __p = this.as_ptr() as *mut std___pointer_block_Env_;
        let __p = base_ptr!(__p, __base) as *mut std___control_block;
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl std___pointer_block_Env_ {
    pub unsafe fn constructor_1(this: *mut Self, mut p: *mut Env) {
        std___control_block::constructor_1(&raw mut (*this).__base);
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&std___pointer_block_Env_::__VTABLE_0));
        (&raw mut (*this).pointer_).write(p);
    }
    pub unsafe fn dispose(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std___pointer_block_Env_;
        {
            let __p = (*this).pointer_;
            if !__p.is_null() {
                Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
                ::std::mem::drop(Box::from_raw(__p))
            }
        };
    }
    pub unsafe fn constructor_3(this: *mut Self, _a0: LvalueRef<Const<std___pointer_block_Env_>>) {
        let _a0 = _a0.as_ptr() as *const std___pointer_block_Env_;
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
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&std___pointer_block_Env_::__VTABLE_0));
        (&raw mut (*this).pointer_).write((*_a0).pointer_);
    }
    pub unsafe fn constructor_4(this: *mut Self, _a0: RvalueRef<std___pointer_block_Env_>) {
        let _a0 = _a0.as_ptr() as *mut std___pointer_block_Env_;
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
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&std___pointer_block_Env_::__VTABLE_0));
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
pub struct std___pointer_block_Closure_ {
    pub __base: std___control_block,
    pointer_: *mut Closure,
}
impl std___pointer_block_Closure_ {
    const __VTABLE_0: std___control_block_VTable = std___control_block_VTable {
        __type: TypeInfo::of::<std___pointer_block_Closure_>(c"St15__pointer_blockI7ClosureE"),
        __cast: |__this, __type| unsafe {
            let __p = derived_ptr!(__this, std___pointer_block_Closure_, __base)
                as *mut std___pointer_block_Closure_;
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<std___pointer_block_Closure_>() {
                return __p.cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |__this| unsafe {
            let __p = derived_ptr!(__this, std___pointer_block_Closure_, __base)
                as *mut std___pointer_block_Closure_;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
            ::std::mem::drop(Box::from_raw(__p));
        },
        __destroy: |__this| unsafe {
            let __p = derived_ptr!(__this, std___pointer_block_Closure_, __base)
                as *mut std___pointer_block_Closure_;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        dispose: |__this| unsafe {
            std___pointer_block_Closure_::dispose(LvalueRef::bind(derived_ptr!(
                __this.as_ptr() as *mut std___control_block,
                std___pointer_block_Closure_,
                __base
            )
                as *mut std___pointer_block_Closure_))
        },
        deleter: |__this, __a0| unsafe {
            std___control_block::deleter(
                LvalueRef::bind(__this.as_ptr() as *mut std___control_block),
                __a0,
            )
        },
    };
    pub unsafe fn dispose_virtual(this: LvalueRef<std___pointer_block_Closure_>) {
        std___control_block::dispose_virtual(LvalueRef::bind(base_ptr!(
            this.as_ptr() as *mut std___pointer_block_Closure_,
            __base
        ) as *mut std___control_block))
    }
}
impl std___pointer_block_Closure_ {
    unsafe fn delete_virtual(__p: *mut std___pointer_block_Closure_) {
        let __p = base_ptr!(__p, __base) as *mut std___control_block;
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl std___pointer_block_Closure_ {
    unsafe fn destroy_virtual(this: LvalueRef<std___pointer_block_Closure_>) {
        let __p = this.as_ptr() as *mut std___pointer_block_Closure_;
        let __p = base_ptr!(__p, __base) as *mut std___control_block;
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl std___pointer_block_Closure_ {
    pub unsafe fn constructor_1(this: *mut Self, mut p: *mut Closure) {
        std___control_block::constructor_1(&raw mut (*this).__base);
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
        (&raw mut (*this).__base.__vptr)
            .write(VPtr::new(&std___pointer_block_Closure_::__VTABLE_0));
        (&raw mut (*this).pointer_).write(p);
    }
    pub unsafe fn dispose(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std___pointer_block_Closure_;
        {
            let __p = (*this).pointer_;
            if !__p.is_null() {
                Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
                ::std::mem::drop(Box::from_raw(__p))
            }
        };
    }
    pub unsafe fn constructor_3(
        this: *mut Self,
        _a0: LvalueRef<Const<std___pointer_block_Closure_>>,
    ) {
        let _a0 = _a0.as_ptr() as *const std___pointer_block_Closure_;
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
            .write(VPtr::new(&std___pointer_block_Closure_::__VTABLE_0));
        (&raw mut (*this).pointer_).write((*_a0).pointer_);
    }
    pub unsafe fn constructor_4(this: *mut Self, _a0: RvalueRef<std___pointer_block_Closure_>) {
        let _a0 = _a0.as_ptr() as *mut std___pointer_block_Closure_;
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
            .write(VPtr::new(&std___pointer_block_Closure_::__VTABLE_0));
        (&raw mut (*this).pointer_).write((*_a0).pointer_);
    }
}
impl std_shared_ptr_Env_ {}
impl std_shared_ptr_Env_ {}
impl std_shared_ptr_Env_ {}
impl std_shared_ptr_Closure_ {}
impl std_weak_ptr_Env_ {}
pub unsafe fn make_shared_43(
    __return: *mut std_shared_ptr_Env_,
    args: RvalueRef<std_shared_ptr_Env_>,
) {
    let args = args.as_ptr() as *mut std_shared_ptr_Env_;
    let mut p: *mut Env = {
        temporary!(__tmp_18: std_shared_ptr_Env_ = ZeroInitialization::zero_init());
        {
            let __p: *mut Env = Box::leak(Box::new(<Env>::zero_init()));
            Env::constructor_1(
                __p,
                ParameterObject::bind(temporary!(
                    __tmp_18,
                    std_shared_ptr_Env_::constructor_11(&raw mut __tmp_18, RvalueRef::bind(args))
                )),
            );
            __p
        }
    };
    std_shared_ptr_Env_::constructor_3_1(__return, p);
    return;
}
pub unsafe fn make_shared_44(__return: *mut std_shared_ptr_Closure_) {
    let mut p: *mut Closure = {
        let __p: *mut Closure = Box::leak(Box::new(<Closure>::zero_init()));
        Closure::constructor_1(__p);
        __p
    };
    std_shared_ptr_Closure_::constructor_3_1(__return, p);
    return;
}
pub unsafe fn make_shared_45(__return: *mut std_shared_ptr_Env_) {
    let mut p: *mut Env = {
        temporary!(__tmp_19: std_shared_ptr_Env_ = ZeroInitialization::zero_init());
        {
            let __p: *mut Env = Box::leak(Box::new(<Env>::zero_init()));
            Env::constructor_1(
                __p,
                ParameterObject::bind(temporary!(
                    __tmp_19,
                    std_shared_ptr_Env_::constructor_2(&raw mut __tmp_19, std::ptr::null_mut())
                )),
            );
            __p
        }
    };
    std_shared_ptr_Env_::constructor_3_1(__return, p);
    return;
}
pub static mut npos_46: std::cell::LazyCell<usize> =
    std::cell::LazyCell::new(|| unsafe { -1_i32 as usize });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_basic_string_view_char__std_char_traits_char__ {
    data_: *const libc::c_char,
    size_: usize,
}
impl std_basic_string_view_char__std_char_traits_char__ {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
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
    pub unsafe fn empty(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.as_ptr() as *const std_basic_string_view_char__std_char_traits_char__;
        return ((*this).size_) == (0_usize);
    }
    pub unsafe fn operator_index(
        this: LvalueRef<Const<Self>>,
        mut pos: usize,
    ) -> LvalueRef<Const<libc::c_char>> {
        let this = this.as_ptr() as *const std_basic_string_view_char__std_char_traits_char__;
        return LvalueRef::bind(&(*(*this).data_.offset((pos) as isize)));
    }
    pub unsafe fn data(this: LvalueRef<Const<Self>>) -> *const libc::c_char {
        let this = this.as_ptr() as *const std_basic_string_view_char__std_char_traits_char__;
        return (*this).data_;
    }
    pub unsafe fn remove_prefix(this: LvalueRef<Self>, mut n: usize) {
        let this = this.as_ptr() as *mut std_basic_string_view_char__std_char_traits_char__;
        (*this).data_ = ((*this).data_).wrapping_add(n as usize);
        (*this).size_ = ((*this).size_).wrapping_sub(n);
    }
    pub unsafe fn substr(
        this: LvalueRef<Const<Self>>,
        mut pos: usize,
        mut n: usize,
    ) -> std_basic_string_view_char__std_char_traits_char__ {
        let this = this.as_ptr() as *const std_basic_string_view_char__std_char_traits_char__;
        if (pos) > ((*this).size_) {
            throwing___throw_out_of_range_47(c"basic_string_view::substr".as_ptr());
        }
        return {
            let mut __v: std_basic_string_view_char__std_char_traits_char__ =
                ZeroInitialization::zero_init();
            std_basic_string_view_char__std_char_traits_char__::constructor_3(
                &raw mut __v,
                (*this).data_.offset((pos) as isize),
                if (n) < (((*this).size_).wrapping_sub(pos)) {
                    n
                } else {
                    ((*this).size_).wrapping_sub(pos)
                },
            );
            __v
        };
    }
    pub unsafe fn compare_28(
        this: LvalueRef<Const<Self>>,
        mut other: std_basic_string_view_char__std_char_traits_char__,
    ) -> i32 {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.as_ptr() as *const std_basic_string_view_char__std_char_traits_char__;
        {
            let mut i: usize = 0_usize;
            'loop_: while ((i) < ((*this).size_)) && ((i) < (other.size_)) {
                'for_body: {
                    if {
                        let _a: *const libc::c_char = &(*(*this).data_.offset((i) as isize));
                        let _b: *const libc::c_char = &(*other.data_.offset((i) as isize));
                        char_traits_lt_48(LvalueRef::bind(_a), LvalueRef::bind(_b))
                    } {
                        return -1_i32;
                    }
                    if {
                        let _a: *const libc::c_char = &(*other.data_.offset((i) as isize));
                        let _b: *const libc::c_char = &(*(*this).data_.offset((i) as isize));
                        char_traits_lt_48(LvalueRef::bind(_a), LvalueRef::bind(_b))
                    } {
                        return 1;
                    }
                }
                i.prefix_inc();
            }
        }
        return if ((*this).size_) < (other.size_) {
            -1_i32
        } else {
            if ((*this).size_) > (other.size_) {
                1
            } else {
                0
            }
        };
    }
    pub unsafe fn find_44(
        this: LvalueRef<Const<Self>>,
        mut c: libc::c_char,
        mut pos: usize,
    ) -> usize {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.as_ptr() as *const std_basic_string_view_char__std_char_traits_char__;
        'loop_: while (pos) < ((*this).size_) {
            'for_body: {
                if char_traits_eq_49(
                    LvalueRef::bind(&(*(*this).data_.offset((pos) as isize))),
                    LvalueRef::bind(&c),
                ) {
                    return pos;
                }
            }
            pos.prefix_inc();
        }
        return 18446744073709551615 as usize;
    }
    pub unsafe fn find_first_of_51(
        this: LvalueRef<Const<Self>>,
        mut chars: std_basic_string_view_char__std_char_traits_char__,
        mut pos: usize,
    ) -> usize {
        let this = this.as_ptr() as *const std_basic_string_view_char__std_char_traits_char__;
        {
            let mut i: usize = pos;
            'loop_: while (i) < ((*this).size_) {
                'for_body: {
                    if std_basic_string_view_char__std_char_traits_char__::__has(
                        LvalueRef::bind(&raw const chars),
                        *(*this).data_.offset((i) as isize),
                    ) {
                        return i;
                    }
                }
                i.prefix_inc();
            }
        }
        return 18446744073709551615 as usize;
    }
    pub unsafe fn find_first_of_54(
        this: LvalueRef<Const<Self>>,
        mut chars: *const libc::c_char,
        mut pos: usize,
    ) -> usize {
        let this = this.as_ptr() as *const std_basic_string_view_char__std_char_traits_char__;
        return std_basic_string_view_char__std_char_traits_char__::find_first_of_51(
            LvalueRef::bind(this),
            {
                let mut __v: std_basic_string_view_char__std_char_traits_char__ =
                    ZeroInitialization::zero_init();
                std_basic_string_view_char__std_char_traits_char__::constructor_4(
                    &raw mut __v,
                    chars,
                );
                __v
            },
            pos,
        );
    }
    unsafe fn __length(mut chars: *const libc::c_char) -> usize {
        let mut n: usize = 0_usize;
        'loop_: while {
            temporary!(__tmp_20: libc::c_char = ZeroInitialization::zero_init());
            !({
                temporary!(__tmp_20 = 0 as libc::c_char);
                char_traits_eq_49(
                    LvalueRef::bind(&(*chars.offset((n) as isize))),
                    LvalueRef::bind(&mut __tmp_20),
                )
            })
        } {
            n.prefix_inc();
        }
        return n;
    }
    unsafe fn __has(this: LvalueRef<Const<Self>>, mut c: libc::c_char) -> bool {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.as_ptr() as *const std_basic_string_view_char__std_char_traits_char__;
        {
            let mut i: usize = 0_usize;
            'loop_: while (i) < ((*this).size_) {
                'for_body: {
                    if char_traits_eq_49(
                        LvalueRef::bind(&(*(*this).data_.offset((i) as isize))),
                        LvalueRef::bind(&c),
                    ) {
                        return true;
                    }
                }
                i.prefix_inc();
            }
        }
        return false;
    }
}
impl Default for std_basic_string_view_char__std_char_traits_char__ {
    fn default() -> Self {
        unsafe {
            std_basic_string_view_char__std_char_traits_char__ {
                data_: std::ptr::null(),
                size_: 0_usize,
            }
        }
    }
}
pub unsafe fn operator_lt_25(
    mut a: std_basic_string_view_char__std_char_traits_char__,
    mut b: std_basic_string_view_char__std_char_traits_char__,
) -> bool {
    return (std_basic_string_view_char__std_char_traits_char__::compare_28(
        LvalueRef::bind(&raw const a),
        b,
    )) < (0);
}
pub unsafe fn operator_lt_27(
    mut a: std_basic_string_view_char__std_char_traits_char__,
    mut b: std_basic_string_view_char__std_char_traits_char__,
) -> bool {
    return (std_basic_string_view_char__std_char_traits_char__::compare_28(
        LvalueRef::bind(&raw const a),
        b,
    )) < (0);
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
pub unsafe fn __cpp2rust_construct_50(
    object: LvalueRef<std_monostate>,
    args: LvalueRef<Const<std_monostate>>,
) {
    let object = object.as_ptr() as *mut std_monostate;
    let args = args.as_ptr() as *const std_monostate;
    {
        let __p: *mut std_monostate = ((object) as *mut ::libc::c_void).cast();
        (__p).write(*args);
        __p
    };
}
pub unsafe fn __cpp2rust_construct_51(object: LvalueRef<f64>, args: LvalueRef<Const<f64>>) {
    let object = object.as_ptr() as *mut f64;
    let args = args.as_ptr() as *const f64;
    {
        let __p: *mut f64 = ((object) as *mut ::libc::c_void).cast();
        (__p).write(*args);
        __p
    };
}
pub unsafe fn __cpp2rust_construct_52(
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
pub unsafe fn __cpp2rust_construct_53(
    object: LvalueRef<std_shared_ptr_Closure_>,
    args: LvalueRef<Const<std_shared_ptr_Closure_>>,
) {
    let object = object.as_ptr() as *mut std_shared_ptr_Closure_;
    let args = args.as_ptr() as *const std_shared_ptr_Closure_;
    {
        let __p: *mut std_shared_ptr_Closure_ = ((object) as *mut ::libc::c_void).cast();
        std_shared_ptr_Closure_::constructor_9(__p, LvalueRef::bind(args));
        __p
    };
}
pub unsafe fn __cpp2rust_construct_54(
    object: LvalueRef<std_monostate>,
    args: RvalueRef<std_monostate>,
) {
    let object = object.as_ptr() as *mut std_monostate;
    let args = args.as_ptr() as *mut std_monostate;
    {
        let __p: *mut std_monostate = ((object) as *mut ::libc::c_void).cast();
        (__p).write(*args);
        __p
    };
}
pub unsafe fn __cpp2rust_construct_55(object: LvalueRef<f64>, args: RvalueRef<f64>) {
    let object = object.as_ptr() as *mut f64;
    let args = args.as_ptr() as *mut f64;
    {
        let __p: *mut f64 = ((object) as *mut ::libc::c_void).cast();
        (__p).write(*args);
        __p
    };
}
pub unsafe fn __cpp2rust_construct_56(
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
pub unsafe fn __cpp2rust_construct_57(
    object: LvalueRef<std_shared_ptr_Closure_>,
    args: RvalueRef<std_shared_ptr_Closure_>,
) {
    let object = object.as_ptr() as *mut std_shared_ptr_Closure_;
    let args = args.as_ptr() as *mut std_shared_ptr_Closure_;
    {
        let __p: *mut std_shared_ptr_Closure_ = ((object) as *mut ::libc::c_void).cast();
        std_shared_ptr_Closure_::constructor_11(__p, RvalueRef::bind(args));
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
pub static mut variant_npos_58: std::cell::LazyCell<usize> =
    std::cell::LazyCell::new(|| unsafe { -1_i32 as usize });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_monostate {
    __empty: EmptyObject,
}
impl std_variant_std_monostate__double__std_basic_string_char___std_shared_ptr_Closure__ {
    pub unsafe fn construct_1(this: *mut Self) {
        std___cpp2rust_variant_storage_false__std_monostate__double__std_basic_string_char___std_shared_ptr_Closure__::constructor_2_1(&raw mut (*this).__base,  *std::cell::LazyCell::force_mut(&mut *&raw mut in_place_index_0)  ) ;
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
    }
}
impl std_variant_std_monostate__double__std_basic_string_char___std_shared_ptr_Closure__ {
    pub unsafe fn constructor_4_2(this: *mut Self, value: LvalueRef<f64>) {
        let value = value.as_ptr() as *mut f64;
        std___cpp2rust_variant_storage_false__std_monostate__double__std_basic_string_char___std_shared_ptr_Closure__::constructor_2_2(&raw mut (*this).__base,  *std::cell::LazyCell::force_mut(&mut *&raw mut in_place_index_1)  , LvalueRef::bind(value )) ;
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
    }
}
impl std_variant_std_monostate__double__std_basic_string_char___std_shared_ptr_Closure__ {
    pub unsafe fn constructor_4_3(this: *mut Self, value: RvalueRef<Vec<libc::c_char>>) {
        let value = value.as_ptr() as *mut Vec<libc::c_char>;
        std___cpp2rust_variant_storage_false__std_monostate__double__std_basic_string_char___std_shared_ptr_Closure__::constructor_2_3(&raw mut (*this).__base,  *std::cell::LazyCell::force_mut(&mut *&raw mut in_place_index_2)  , RvalueRef::bind(value )) ;
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
    }
}
impl std_variant_std_monostate__double__std_basic_string_char___std_shared_ptr_Closure__ {
    pub unsafe fn constructor_4_4(this: *mut Self, value: RvalueRef<std_shared_ptr_Closure_>) {
        let value = value.as_ptr() as *mut std_shared_ptr_Closure_;
        std___cpp2rust_variant_storage_false__std_monostate__double__std_basic_string_char___std_shared_ptr_Closure__::constructor_2_4(&raw mut (*this).__base,  *std::cell::LazyCell::force_mut(&mut *&raw mut in_place_index_3)  , RvalueRef::bind(value )) ;
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
    }
}
static mut __trivial_59: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { (true) && ((true) && ((false) && (false))) });
static mut __copies_64: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { (true) && ((true) && ((true) && (true))) });
static mut __moves_69: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { (true) && ((true) && ((true) && (true))) });
static mut __copy_assigns_74: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { (true) && ((true) && ((true) && ((true) && (true)))) });
static mut __move_assigns_79: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { (true) && ((true) && ((true) && ((true) && (true)))) });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible)]
pub struct std_variant_std_monostate__double__std_basic_string_char___std_shared_ptr_Closure__ { pub __base : std___cpp2rust_variant_storage_false__std_monostate__double__std_basic_string_char___std_shared_ptr_Closure__ , }
impl std_variant_std_monostate__double__std_basic_string_char___std_shared_ptr_Closure__ {
    pub unsafe fn constructor_2(
        this: *mut Self,
        other: LvalueRef<
            Const<
                std_variant_std_monostate__double__std_basic_string_char___std_shared_ptr_Closure__,
            >,
        >,
    ) {
        let other =  other.as_ptr() as *const std_variant_std_monostate__double__std_basic_string_char___std_shared_ptr_Closure__  ;
        std___cpp2rust_variant_storage_false__std_monostate__double__std_basic_string_char___std_shared_ptr_Closure__::constructor_1(&raw mut (*this).__base) ;
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
        std_variant_std_monostate__double__std_basic_string_char___std_shared_ptr_Closure__::__copy_20_0 ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
    }
    pub unsafe fn constructor_3(
        this: *mut Self,
        other: RvalueRef<
            std_variant_std_monostate__double__std_basic_string_char___std_shared_ptr_Closure__,
        >,
    ) {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let other =  other.as_ptr() as *mut std_variant_std_monostate__double__std_basic_string_char___std_shared_ptr_Closure__  ;
        std___cpp2rust_variant_storage_false__std_monostate__double__std_basic_string_char___std_shared_ptr_Closure__::constructor_1(&raw mut (*this).__base) ;
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
        std_variant_std_monostate__double__std_basic_string_char___std_shared_ptr_Closure__::__move_21_0 ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
    }
    pub unsafe fn valueless_by_exception(this: LvalueRef<Const<Self>>) -> bool {
        let this =  this.as_ptr() as *const std_variant_std_monostate__double__std_basic_string_char___std_shared_ptr_Closure__  ;
        return ((*this).__base.__index as i32) == (((18446744073709551615 as usize) as u8) as i32);
    }
    pub unsafe fn index(this: LvalueRef<Const<Self>>) -> usize {
        let this =  this.as_ptr() as *const std_variant_std_monostate__double__std_basic_string_char___std_shared_ptr_Closure__  ;
        return if std_variant_std_monostate__double__std_basic_string_char___std_shared_ptr_Closure__::valueless_by_exception ( LvalueRef::bind(this ) , ) {  18446744073709551615 as usize   } else {   ( * this ) . __base . __index as usize   } ;
    }
    pub unsafe fn emplace_12_0_const_struct_std_monostate_ref_0(
        this: LvalueRef<Self>,
        args: LvalueRef<Const<std_monostate>>,
    ) -> LvalueRef<std_monostate> {
        let this =  this.as_ptr() as *mut std_variant_std_monostate__double__std_basic_string_char___std_shared_ptr_Closure__  ;
        let args = args.as_ptr() as *const std_monostate;
        {
            std___cpp2rust_variant_storage_false__std_monostate__double__std_basic_string_char___std_shared_ptr_Closure__::__reset ( LvalueRef::bind(&raw mut ( * this ) . __base ) , ) ;
            std_variant_std_monostate__double__std_basic_string_char___std_shared_ptr_Closure__::__construct_19_0_const_struct_std_monostate_ref ( LvalueRef::bind(this ) , LvalueRef ::bind ( args ) , ) ;
        }
        return LvalueRef::bind(
            (__cpp2rust_alternative_84(LvalueRef::bind(&mut (*this).__base.__all))).as_ptr()
                as *mut std_monostate,
        );
    }
    pub unsafe fn emplace_12_1_const_double_ref_0(
        this: LvalueRef<Self>,
        args: LvalueRef<Const<f64>>,
    ) -> LvalueRef<f64> {
        let this =  this.as_ptr() as *mut std_variant_std_monostate__double__std_basic_string_char___std_shared_ptr_Closure__  ;
        let args = args.as_ptr() as *const f64;
        {
            std___cpp2rust_variant_storage_false__std_monostate__double__std_basic_string_char___std_shared_ptr_Closure__::__reset ( LvalueRef::bind(&raw mut ( * this ) . __base ) , ) ;
            std_variant_std_monostate__double__std_basic_string_char___std_shared_ptr_Closure__::__construct_19_1_const_double_ref ( LvalueRef::bind(this ) , LvalueRef ::bind ( args ) , ) ;
        }
        return LvalueRef::bind(
            (__cpp2rust_alternative_85(LvalueRef::bind(&mut (*this).__base.__all))).as_ptr()
                as *mut f64,
        );
    }
    pub unsafe fn emplace_12_2_class_std_basic_string_char__0(
        this: LvalueRef<Self>,
        args: RvalueRef<Vec<libc::c_char>>,
    ) -> LvalueRef<Vec<libc::c_char>> {
        let this =  this.as_ptr() as *mut std_variant_std_monostate__double__std_basic_string_char___std_shared_ptr_Closure__  ;
        let args = args.as_ptr() as *mut Vec<libc::c_char>;
        {
            std___cpp2rust_variant_storage_false__std_monostate__double__std_basic_string_char___std_shared_ptr_Closure__::__reset ( LvalueRef::bind(&raw mut ( * this ) . __base ) , ) ;
            std_variant_std_monostate__double__std_basic_string_char___std_shared_ptr_Closure__::__construct_19_2_class_std_basic_string_char_ ( LvalueRef::bind(this ) , RvalueRef ::bind ( args ) , ) ;
        }
        return LvalueRef::bind(
            (__cpp2rust_alternative_86(LvalueRef::bind(&mut (*this).__base.__all))).as_ptr()
                as *mut Vec<libc::c_char>,
        );
    }
    pub unsafe fn emplace_12_3_const_class_std_shared_ptr_struct_Closure__ref_0(
        this: LvalueRef<Self>,
        args: LvalueRef<Const<std_shared_ptr_Closure_>>,
    ) -> LvalueRef<std_shared_ptr_Closure_> {
        let this =  this.as_ptr() as *mut std_variant_std_monostate__double__std_basic_string_char___std_shared_ptr_Closure__  ;
        let args = args.as_ptr() as *const std_shared_ptr_Closure_;
        {
            std___cpp2rust_variant_storage_false__std_monostate__double__std_basic_string_char___std_shared_ptr_Closure__::__reset ( LvalueRef::bind(&raw mut ( * this ) . __base ) , ) ;
            std_variant_std_monostate__double__std_basic_string_char___std_shared_ptr_Closure__::__construct_19_3_const_class_std_shared_ptr_struct_Closure__ref ( LvalueRef::bind(this ) , LvalueRef ::bind ( args ) , ) ;
        }
        return LvalueRef::bind(
            (__cpp2rust_alternative_87(LvalueRef::bind(&mut (*this).__base.__all))).as_ptr()
                as *mut std_shared_ptr_Closure_,
        );
    }
    unsafe fn __construct_19_0_const_struct_std_monostate_ref(
        this: LvalueRef<Self>,
        args: LvalueRef<Const<std_monostate>>,
    ) {
        let this =  this.as_ptr() as *mut std_variant_std_monostate__double__std_basic_string_char___std_shared_ptr_Closure__  ;
        let args = args.as_ptr() as *const std_monostate;
        __cpp2rust_construct_50(
            LvalueRef::bind(
                (__cpp2rust_alternative_84(LvalueRef::bind(&mut (*this).__base.__all))).as_ptr()
                    as *mut std_monostate,
            ),
            LvalueRef::bind(args),
        );
        (*this).__base.__index = 0_u64 as u8;
    }
    unsafe fn __construct_19_1_const_double_ref(
        this: LvalueRef<Self>,
        args: LvalueRef<Const<f64>>,
    ) {
        let this =  this.as_ptr() as *mut std_variant_std_monostate__double__std_basic_string_char___std_shared_ptr_Closure__  ;
        let args = args.as_ptr() as *const f64;
        __cpp2rust_construct_51(
            LvalueRef::bind(
                (__cpp2rust_alternative_85(LvalueRef::bind(&mut (*this).__base.__all))).as_ptr()
                    as *mut f64,
            ),
            LvalueRef::bind(args),
        );
        (*this).__base.__index = 1_u64 as u8;
    }
    unsafe fn __construct_19_2_const_class_std_basic_string_char__ref(
        this: LvalueRef<Self>,
        args: LvalueRef<Const<Vec<libc::c_char>>>,
    ) {
        let this =  this.as_ptr() as *mut std_variant_std_monostate__double__std_basic_string_char___std_shared_ptr_Closure__  ;
        let args = args.as_ptr() as *const Vec<libc::c_char>;
        __cpp2rust_construct_52(
            LvalueRef::bind(
                (__cpp2rust_alternative_86(LvalueRef::bind(&mut (*this).__base.__all))).as_ptr()
                    as *mut Vec<libc::c_char>,
            ),
            LvalueRef::bind(args),
        );
        (*this).__base.__index = 2_u64 as u8;
    }
    unsafe fn __construct_19_3_const_class_std_shared_ptr_struct_Closure__ref(
        this: LvalueRef<Self>,
        args: LvalueRef<Const<std_shared_ptr_Closure_>>,
    ) {
        let this =  this.as_ptr() as *mut std_variant_std_monostate__double__std_basic_string_char___std_shared_ptr_Closure__  ;
        let args = args.as_ptr() as *const std_shared_ptr_Closure_;
        __cpp2rust_construct_53(
            LvalueRef::bind(
                (__cpp2rust_alternative_87(LvalueRef::bind(&mut (*this).__base.__all))).as_ptr()
                    as *mut std_shared_ptr_Closure_,
            ),
            LvalueRef::bind(args),
        );
        (*this).__base.__index = 3_u64 as u8;
    }
    unsafe fn __construct_19_0_struct_std_monostate(
        this: LvalueRef<Self>,
        args: RvalueRef<std_monostate>,
    ) {
        let this =  this.as_ptr() as *mut std_variant_std_monostate__double__std_basic_string_char___std_shared_ptr_Closure__  ;
        let args = args.as_ptr() as *mut std_monostate;
        __cpp2rust_construct_54(
            LvalueRef::bind(
                (__cpp2rust_alternative_84(LvalueRef::bind(&mut (*this).__base.__all))).as_ptr()
                    as *mut std_monostate,
            ),
            RvalueRef::bind(args),
        );
        (*this).__base.__index = 0_u64 as u8;
    }
    unsafe fn __construct_19_1_double(this: LvalueRef<Self>, args: RvalueRef<f64>) {
        let this =  this.as_ptr() as *mut std_variant_std_monostate__double__std_basic_string_char___std_shared_ptr_Closure__  ;
        let args = args.as_ptr() as *mut f64;
        __cpp2rust_construct_55(
            LvalueRef::bind(
                (__cpp2rust_alternative_85(LvalueRef::bind(&mut (*this).__base.__all))).as_ptr()
                    as *mut f64,
            ),
            RvalueRef::bind(args),
        );
        (*this).__base.__index = 1_u64 as u8;
    }
    unsafe fn __construct_19_2_class_std_basic_string_char_(
        this: LvalueRef<Self>,
        args: RvalueRef<Vec<libc::c_char>>,
    ) {
        let this =  this.as_ptr() as *mut std_variant_std_monostate__double__std_basic_string_char___std_shared_ptr_Closure__  ;
        let args = args.as_ptr() as *mut Vec<libc::c_char>;
        __cpp2rust_construct_56(
            LvalueRef::bind(
                (__cpp2rust_alternative_86(LvalueRef::bind(&mut (*this).__base.__all))).as_ptr()
                    as *mut Vec<libc::c_char>,
            ),
            RvalueRef::bind(args),
        );
        (*this).__base.__index = 2_u64 as u8;
    }
    unsafe fn __construct_19_3_class_std_shared_ptr_struct_Closure_(
        this: LvalueRef<Self>,
        args: RvalueRef<std_shared_ptr_Closure_>,
    ) {
        let this =  this.as_ptr() as *mut std_variant_std_monostate__double__std_basic_string_char___std_shared_ptr_Closure__  ;
        let args = args.as_ptr() as *mut std_shared_ptr_Closure_;
        __cpp2rust_construct_57(
            LvalueRef::bind(
                (__cpp2rust_alternative_87(LvalueRef::bind(&mut (*this).__base.__all))).as_ptr()
                    as *mut std_shared_ptr_Closure_,
            ),
            RvalueRef::bind(args),
        );
        (*this).__base.__index = 3_u64 as u8;
    }
    unsafe fn __copy_20_0(
        this: LvalueRef<Self>,
        other: LvalueRef<
            Const<
                std_variant_std_monostate__double__std_basic_string_char___std_shared_ptr_Closure__,
            >,
        >,
    ) {
        let this =  this.as_ptr() as *mut std_variant_std_monostate__double__std_basic_string_char___std_shared_ptr_Closure__  ;
        let other =  other.as_ptr() as *const std_variant_std_monostate__double__std_basic_string_char___std_shared_ptr_Closure__  ;
        {
            if ((*other).__base.__index as u64) == (0_u64) {
                std_variant_std_monostate__double__std_basic_string_char___std_shared_ptr_Closure__::__construct_19_0_const_struct_std_monostate_ref ( LvalueRef::bind(this ) , LvalueRef ::bind (  (__cpp2rust_alternative_88 ( LvalueRef ::bind ( & ( * other ) . __base . __all ) , ) ).as_ptr() as *const std_monostate   ) , ) ;
            } else {
                std_variant_std_monostate__double__std_basic_string_char___std_shared_ptr_Closure__::__copy_20_1 ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
            }
        }
    }
    unsafe fn __copy_20_1(
        this: LvalueRef<Self>,
        other: LvalueRef<
            Const<
                std_variant_std_monostate__double__std_basic_string_char___std_shared_ptr_Closure__,
            >,
        >,
    ) {
        let this =  this.as_ptr() as *mut std_variant_std_monostate__double__std_basic_string_char___std_shared_ptr_Closure__  ;
        let other =  other.as_ptr() as *const std_variant_std_monostate__double__std_basic_string_char___std_shared_ptr_Closure__  ;
        {
            if ((*other).__base.__index as u64) == (1_u64) {
                std_variant_std_monostate__double__std_basic_string_char___std_shared_ptr_Closure__::__construct_19_1_const_double_ref ( LvalueRef::bind(this ) , LvalueRef ::bind (  (__cpp2rust_alternative_89 ( LvalueRef ::bind ( & ( * other ) . __base . __all ) , ) ).as_ptr() as *const f64   ) , ) ;
            } else {
                std_variant_std_monostate__double__std_basic_string_char___std_shared_ptr_Closure__::__copy_20_2 ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
            }
        }
    }
    unsafe fn __copy_20_2(
        this: LvalueRef<Self>,
        other: LvalueRef<
            Const<
                std_variant_std_monostate__double__std_basic_string_char___std_shared_ptr_Closure__,
            >,
        >,
    ) {
        let this =  this.as_ptr() as *mut std_variant_std_monostate__double__std_basic_string_char___std_shared_ptr_Closure__  ;
        let other =  other.as_ptr() as *const std_variant_std_monostate__double__std_basic_string_char___std_shared_ptr_Closure__  ;
        {
            if ((*other).__base.__index as u64) == (2_u64) {
                std_variant_std_monostate__double__std_basic_string_char___std_shared_ptr_Closure__::__construct_19_2_const_class_std_basic_string_char__ref ( LvalueRef::bind(this ) , LvalueRef ::bind (  (__cpp2rust_alternative_90 ( LvalueRef ::bind ( & ( * other ) . __base . __all ) , ) ).as_ptr() as *const Vec<libc::c_char>   ) , ) ;
            } else {
                std_variant_std_monostate__double__std_basic_string_char___std_shared_ptr_Closure__::__copy_20_3 ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
            }
        }
    }
    unsafe fn __copy_20_3(
        this: LvalueRef<Self>,
        other: LvalueRef<
            Const<
                std_variant_std_monostate__double__std_basic_string_char___std_shared_ptr_Closure__,
            >,
        >,
    ) {
        let this =  this.as_ptr() as *mut std_variant_std_monostate__double__std_basic_string_char___std_shared_ptr_Closure__  ;
        let other =  other.as_ptr() as *const std_variant_std_monostate__double__std_basic_string_char___std_shared_ptr_Closure__  ;
        {
            if ((*other).__base.__index as u64) == (3_u64) {
                std_variant_std_monostate__double__std_basic_string_char___std_shared_ptr_Closure__::__construct_19_3_const_class_std_shared_ptr_struct_Closure__ref ( LvalueRef::bind(this ) , LvalueRef ::bind (  (__cpp2rust_alternative_91 ( LvalueRef ::bind ( & ( * other ) . __base . __all ) , ) ).as_ptr() as *const std_shared_ptr_Closure_   ) , ) ;
            } else {
                std_variant_std_monostate__double__std_basic_string_char___std_shared_ptr_Closure__::__copy_20_4 ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
            }
        }
    }
    unsafe fn __copy_20_4(
        this: LvalueRef<Self>,
        other: LvalueRef<
            Const<
                std_variant_std_monostate__double__std_basic_string_char___std_shared_ptr_Closure__,
            >,
        >,
    ) {
        let this =  this.as_ptr() as *mut std_variant_std_monostate__double__std_basic_string_char___std_shared_ptr_Closure__  ;
        let other =  other.as_ptr() as *const std_variant_std_monostate__double__std_basic_string_char___std_shared_ptr_Closure__  ;
        {}
    }
    unsafe fn __move_21_0(
        this: LvalueRef<Self>,
        other: LvalueRef<
            std_variant_std_monostate__double__std_basic_string_char___std_shared_ptr_Closure__,
        >,
    ) {
        let this =  this.as_ptr() as *mut std_variant_std_monostate__double__std_basic_string_char___std_shared_ptr_Closure__  ;
        let other =  other.as_ptr() as *mut std_variant_std_monostate__double__std_basic_string_char___std_shared_ptr_Closure__  ;
        {
            if ((*other).__base.__index as u64) == (0_u64) {
                std_variant_std_monostate__double__std_basic_string_char___std_shared_ptr_Closure__::__construct_19_0_struct_std_monostate ( LvalueRef::bind(this ) , RvalueRef ::bind (  (__cpp2rust_alternative_84 ( LvalueRef ::bind ( & mut ( * other ) . __base . __all ) , ) ).as_ptr() as *mut std_monostate   ) , ) ;
            } else {
                std_variant_std_monostate__double__std_basic_string_char___std_shared_ptr_Closure__::__move_21_1 ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
            }
        }
    }
    unsafe fn __move_21_1(
        this: LvalueRef<Self>,
        other: LvalueRef<
            std_variant_std_monostate__double__std_basic_string_char___std_shared_ptr_Closure__,
        >,
    ) {
        let this =  this.as_ptr() as *mut std_variant_std_monostate__double__std_basic_string_char___std_shared_ptr_Closure__  ;
        let other =  other.as_ptr() as *mut std_variant_std_monostate__double__std_basic_string_char___std_shared_ptr_Closure__  ;
        {
            if ((*other).__base.__index as u64) == (1_u64) {
                std_variant_std_monostate__double__std_basic_string_char___std_shared_ptr_Closure__::__construct_19_1_double ( LvalueRef::bind(this ) , RvalueRef ::bind (  (__cpp2rust_alternative_85 ( LvalueRef ::bind ( & mut ( * other ) . __base . __all ) , ) ).as_ptr() as *mut f64   ) , ) ;
            } else {
                std_variant_std_monostate__double__std_basic_string_char___std_shared_ptr_Closure__::__move_21_2 ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
            }
        }
    }
    unsafe fn __move_21_2(
        this: LvalueRef<Self>,
        other: LvalueRef<
            std_variant_std_monostate__double__std_basic_string_char___std_shared_ptr_Closure__,
        >,
    ) {
        let this =  this.as_ptr() as *mut std_variant_std_monostate__double__std_basic_string_char___std_shared_ptr_Closure__  ;
        let other =  other.as_ptr() as *mut std_variant_std_monostate__double__std_basic_string_char___std_shared_ptr_Closure__  ;
        {
            if ((*other).__base.__index as u64) == (2_u64) {
                std_variant_std_monostate__double__std_basic_string_char___std_shared_ptr_Closure__::__construct_19_2_class_std_basic_string_char_ ( LvalueRef::bind(this ) , RvalueRef ::bind (  (__cpp2rust_alternative_86 ( LvalueRef ::bind ( & mut ( * other ) . __base . __all ) , ) ).as_ptr() as *mut Vec<libc::c_char>   ) , ) ;
            } else {
                std_variant_std_monostate__double__std_basic_string_char___std_shared_ptr_Closure__::__move_21_3 ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
            }
        }
    }
    unsafe fn __move_21_3(
        this: LvalueRef<Self>,
        other: LvalueRef<
            std_variant_std_monostate__double__std_basic_string_char___std_shared_ptr_Closure__,
        >,
    ) {
        let this =  this.as_ptr() as *mut std_variant_std_monostate__double__std_basic_string_char___std_shared_ptr_Closure__  ;
        let other =  other.as_ptr() as *mut std_variant_std_monostate__double__std_basic_string_char___std_shared_ptr_Closure__  ;
        {
            if ((*other).__base.__index as u64) == (3_u64) {
                std_variant_std_monostate__double__std_basic_string_char___std_shared_ptr_Closure__::__construct_19_3_class_std_shared_ptr_struct_Closure_ ( LvalueRef::bind(this ) , RvalueRef ::bind (  (__cpp2rust_alternative_87 ( LvalueRef ::bind ( & mut ( * other ) . __base . __all ) , ) ).as_ptr() as *mut std_shared_ptr_Closure_   ) , ) ;
            } else {
                std_variant_std_monostate__double__std_basic_string_char___std_shared_ptr_Closure__::__move_21_4 ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
            }
        }
    }
    unsafe fn __move_21_4(
        this: LvalueRef<Self>,
        other: LvalueRef<
            std_variant_std_monostate__double__std_basic_string_char___std_shared_ptr_Closure__,
        >,
    ) {
        let this =  this.as_ptr() as *mut std_variant_std_monostate__double__std_basic_string_char___std_shared_ptr_Closure__  ;
        let other =  other.as_ptr() as *mut std_variant_std_monostate__double__std_basic_string_char___std_shared_ptr_Closure__  ;
        {}
    }
    unsafe fn __emplace_copy_22_0(
        this: LvalueRef<Self>,
        other: LvalueRef<
            Const<
                std_variant_std_monostate__double__std_basic_string_char___std_shared_ptr_Closure__,
            >,
        >,
    ) {
        let this =  this.as_ptr() as *mut std_variant_std_monostate__double__std_basic_string_char___std_shared_ptr_Closure__  ;
        let other =  other.as_ptr() as *const std_variant_std_monostate__double__std_basic_string_char___std_shared_ptr_Closure__  ;
        {
            if ((*other).__base.__index as u64) != (0_u64) {
                std_variant_std_monostate__double__std_basic_string_char___std_shared_ptr_Closure__::__emplace_copy_22_1 ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
            } else {
                std_variant_std_monostate__double__std_basic_string_char___std_shared_ptr_Closure__::emplace_12_0_const_struct_std_monostate_ref_0 ( LvalueRef::bind(this ) , LvalueRef ::bind (  (__cpp2rust_alternative_88 ( LvalueRef ::bind ( & ( * other ) . __base . __all ) , ) ).as_ptr() as *const std_monostate   ) , ) ;
            }
        }
    }
    unsafe fn __emplace_copy_22_1(
        this: LvalueRef<Self>,
        other: LvalueRef<
            Const<
                std_variant_std_monostate__double__std_basic_string_char___std_shared_ptr_Closure__,
            >,
        >,
    ) {
        let this =  this.as_ptr() as *mut std_variant_std_monostate__double__std_basic_string_char___std_shared_ptr_Closure__  ;
        let other =  other.as_ptr() as *const std_variant_std_monostate__double__std_basic_string_char___std_shared_ptr_Closure__  ;
        {
            if ((*other).__base.__index as u64) != (1_u64) {
                std_variant_std_monostate__double__std_basic_string_char___std_shared_ptr_Closure__::__emplace_copy_22_2 ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
            } else {
                std_variant_std_monostate__double__std_basic_string_char___std_shared_ptr_Closure__::emplace_12_1_const_double_ref_0 ( LvalueRef::bind(this ) , LvalueRef ::bind (  (__cpp2rust_alternative_89 ( LvalueRef ::bind ( & ( * other ) . __base . __all ) , ) ).as_ptr() as *const f64   ) , ) ;
            }
        }
    }
    unsafe fn __emplace_copy_22_2(
        this: LvalueRef<Self>,
        other: LvalueRef<
            Const<
                std_variant_std_monostate__double__std_basic_string_char___std_shared_ptr_Closure__,
            >,
        >,
    ) {
        let this =  this.as_ptr() as *mut std_variant_std_monostate__double__std_basic_string_char___std_shared_ptr_Closure__  ;
        let other =  other.as_ptr() as *const std_variant_std_monostate__double__std_basic_string_char___std_shared_ptr_Closure__  ;
        {
            if ((*other).__base.__index as u64) != (2_u64) {
                std_variant_std_monostate__double__std_basic_string_char___std_shared_ptr_Closure__::__emplace_copy_22_3 ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
            } else {
                {
                    temporary!(__tmp_21: Vec<libc::c_char> = ZeroInitialization::zero_init());
                    {
                        let __object = this;
                        temporary!(
                            __tmp_21 = (*((__cpp2rust_alternative_90(LvalueRef::bind(
                                &(*other).__base.__all
                            ),))
                            .as_ptr()
                                as *const Vec<libc::c_char>))
                                .clone()
                        );
                        std_variant_std_monostate__double__std_basic_string_char___std_shared_ptr_Closure__::emplace_12_2_class_std_basic_string_char__0 ( LvalueRef::bind(__object) , RvalueRef ::bind ( & mut __tmp_21 ) , )
                    }
                };
            }
        }
    }
    unsafe fn __emplace_copy_22_3(
        this: LvalueRef<Self>,
        other: LvalueRef<
            Const<
                std_variant_std_monostate__double__std_basic_string_char___std_shared_ptr_Closure__,
            >,
        >,
    ) {
        let this =  this.as_ptr() as *mut std_variant_std_monostate__double__std_basic_string_char___std_shared_ptr_Closure__  ;
        let other =  other.as_ptr() as *const std_variant_std_monostate__double__std_basic_string_char___std_shared_ptr_Closure__  ;
        {
            if ((*other).__base.__index as u64) != (3_u64) {
                std_variant_std_monostate__double__std_basic_string_char___std_shared_ptr_Closure__::__emplace_copy_22_4 ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
            } else {
                std_variant_std_monostate__double__std_basic_string_char___std_shared_ptr_Closure__::emplace_12_3_const_class_std_shared_ptr_struct_Closure__ref_0 ( LvalueRef::bind(this ) , LvalueRef ::bind (  (__cpp2rust_alternative_91 ( LvalueRef ::bind ( & ( * other ) . __base . __all ) , ) ).as_ptr() as *const std_shared_ptr_Closure_   ) , ) ;
            }
        }
    }
    unsafe fn __emplace_copy_22_4(
        this: LvalueRef<Self>,
        other: LvalueRef<
            Const<
                std_variant_std_monostate__double__std_basic_string_char___std_shared_ptr_Closure__,
            >,
        >,
    ) {
        let this =  this.as_ptr() as *mut std_variant_std_monostate__double__std_basic_string_char___std_shared_ptr_Closure__  ;
        let other =  other.as_ptr() as *const std_variant_std_monostate__double__std_basic_string_char___std_shared_ptr_Closure__  ;
        {
            std___cpp2rust_variant_storage_false__std_monostate__double__std_basic_string_char___std_shared_ptr_Closure__::__reset ( LvalueRef::bind(&raw mut ( * this ) . __base ) , ) ;
        }
    }
    unsafe fn __assign_23_0(
        this: LvalueRef<Self>,
        other: LvalueRef<
            Const<
                std_variant_std_monostate__double__std_basic_string_char___std_shared_ptr_Closure__,
            >,
        >,
    ) {
        let this =  this.as_ptr() as *mut std_variant_std_monostate__double__std_basic_string_char___std_shared_ptr_Closure__  ;
        let other =  other.as_ptr() as *const std_variant_std_monostate__double__std_basic_string_char___std_shared_ptr_Closure__  ;
        {
            if ((*this).__base.__index as u64) == (0_u64) {
                _ = (
                    &raw const (*((__cpp2rust_alternative_84(LvalueRef::bind(
                        &mut (*this).__base.__all,
                    )))
                    .as_ptr() as *mut std_monostate)),
                    *((__cpp2rust_alternative_88(LvalueRef::bind(&(*other).__base.__all))).as_ptr()
                        as *const std_monostate),
                );
            } else {
                std_variant_std_monostate__double__std_basic_string_char___std_shared_ptr_Closure__::__assign_23_1 ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
            }
        }
    }
    unsafe fn __assign_23_1(
        this: LvalueRef<Self>,
        other: LvalueRef<
            Const<
                std_variant_std_monostate__double__std_basic_string_char___std_shared_ptr_Closure__,
            >,
        >,
    ) {
        let this =  this.as_ptr() as *mut std_variant_std_monostate__double__std_basic_string_char___std_shared_ptr_Closure__  ;
        let other =  other.as_ptr() as *const std_variant_std_monostate__double__std_basic_string_char___std_shared_ptr_Closure__  ;
        {
            if ((*this).__base.__index as u64) == (1_u64) {
                (*((__cpp2rust_alternative_85(LvalueRef::bind(&mut (*this).__base.__all))).as_ptr()
                    as *mut f64)) =
                    *((__cpp2rust_alternative_89(LvalueRef::bind(&(*other).__base.__all))).as_ptr()
                        as *const f64);
            } else {
                std_variant_std_monostate__double__std_basic_string_char___std_shared_ptr_Closure__::__assign_23_2 ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
            }
        }
    }
    unsafe fn __assign_23_2(
        this: LvalueRef<Self>,
        other: LvalueRef<
            Const<
                std_variant_std_monostate__double__std_basic_string_char___std_shared_ptr_Closure__,
            >,
        >,
    ) {
        let this =  this.as_ptr() as *mut std_variant_std_monostate__double__std_basic_string_char___std_shared_ptr_Closure__  ;
        let other =  other.as_ptr() as *const std_variant_std_monostate__double__std_basic_string_char___std_shared_ptr_Closure__  ;
        {
            if ((*this).__base.__index as u64) == (2_u64) {
                match (
                    ((__cpp2rust_alternative_90(LvalueRef::bind(&(*other).__base.__all))).as_ptr()
                        as *const Vec<libc::c_char>)
                        as *const Vec<libc::c_char>,
                    ((__cpp2rust_alternative_86(LvalueRef::bind(&mut (*this).__base.__all)))
                        .as_ptr() as *mut Vec<libc::c_char>)
                        as *mut Vec<libc::c_char>,
                ) {
                    (__tmp_22, __tmp_23) => {
                        (*__tmp_23) = (*__tmp_22).clone();
                    }
                };
            } else {
                std_variant_std_monostate__double__std_basic_string_char___std_shared_ptr_Closure__::__assign_23_3 ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
            }
        }
    }
    unsafe fn __assign_23_3(
        this: LvalueRef<Self>,
        other: LvalueRef<
            Const<
                std_variant_std_monostate__double__std_basic_string_char___std_shared_ptr_Closure__,
            >,
        >,
    ) {
        let this =  this.as_ptr() as *mut std_variant_std_monostate__double__std_basic_string_char___std_shared_ptr_Closure__  ;
        let other =  other.as_ptr() as *const std_variant_std_monostate__double__std_basic_string_char___std_shared_ptr_Closure__  ;
        {
            if ((*this).__base.__index as u64) == (3_u64) {
                {
                    let _other: *const std_shared_ptr_Closure_ =
                        (__cpp2rust_alternative_91(LvalueRef::bind(&(*other).__base.__all)))
                            .as_ptr() as *const std_shared_ptr_Closure_;
                    assign!(
                        (*((__cpp2rust_alternative_87(LvalueRef::bind(&mut (*this).__base.__all),))
                            .as_ptr()
                            as *mut std_shared_ptr_Closure_)) = *_other
                    )
                };
            } else {
                std_variant_std_monostate__double__std_basic_string_char___std_shared_ptr_Closure__::__assign_23_4 ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
            }
        }
    }
    unsafe fn __assign_23_4(
        this: LvalueRef<Self>,
        other: LvalueRef<
            Const<
                std_variant_std_monostate__double__std_basic_string_char___std_shared_ptr_Closure__,
            >,
        >,
    ) {
        let this =  this.as_ptr() as *mut std_variant_std_monostate__double__std_basic_string_char___std_shared_ptr_Closure__  ;
        let other =  other.as_ptr() as *const std_variant_std_monostate__double__std_basic_string_char___std_shared_ptr_Closure__  ;
        {}
    }
    unsafe fn __assign_moved_24_0(
        this: LvalueRef<Self>,
        other: LvalueRef<
            std_variant_std_monostate__double__std_basic_string_char___std_shared_ptr_Closure__,
        >,
    ) {
        let this =  this.as_ptr() as *mut std_variant_std_monostate__double__std_basic_string_char___std_shared_ptr_Closure__  ;
        let other =  other.as_ptr() as *mut std_variant_std_monostate__double__std_basic_string_char___std_shared_ptr_Closure__  ;
        {
            if ((*this).__base.__index as u64) == (0_u64) {
                _ = (
                    &raw const (*((__cpp2rust_alternative_84(LvalueRef::bind(
                        &mut (*this).__base.__all,
                    )))
                    .as_ptr() as *mut std_monostate)),
                    *((__cpp2rust_alternative_84(LvalueRef::bind(&mut (*other).__base.__all)))
                        .as_ptr() as *mut std_monostate),
                );
            } else {
                std_variant_std_monostate__double__std_basic_string_char___std_shared_ptr_Closure__::__assign_moved_24_1 ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
            }
        }
    }
    unsafe fn __assign_moved_24_1(
        this: LvalueRef<Self>,
        other: LvalueRef<
            std_variant_std_monostate__double__std_basic_string_char___std_shared_ptr_Closure__,
        >,
    ) {
        let this =  this.as_ptr() as *mut std_variant_std_monostate__double__std_basic_string_char___std_shared_ptr_Closure__  ;
        let other =  other.as_ptr() as *mut std_variant_std_monostate__double__std_basic_string_char___std_shared_ptr_Closure__  ;
        {
            if ((*this).__base.__index as u64) == (1_u64) {
                (*((__cpp2rust_alternative_85(LvalueRef::bind(&mut (*this).__base.__all))).as_ptr()
                    as *mut f64)) =
                    *((__cpp2rust_alternative_85(LvalueRef::bind(&mut (*other).__base.__all)))
                        .as_ptr() as *mut f64);
            } else {
                std_variant_std_monostate__double__std_basic_string_char___std_shared_ptr_Closure__::__assign_moved_24_2 ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
            }
        }
    }
    unsafe fn __assign_moved_24_2(
        this: LvalueRef<Self>,
        other: LvalueRef<
            std_variant_std_monostate__double__std_basic_string_char___std_shared_ptr_Closure__,
        >,
    ) {
        let this =  this.as_ptr() as *mut std_variant_std_monostate__double__std_basic_string_char___std_shared_ptr_Closure__  ;
        let other =  other.as_ptr() as *mut std_variant_std_monostate__double__std_basic_string_char___std_shared_ptr_Closure__  ;
        {
            if ((*this).__base.__index as u64) == (2_u64) {
                match (
                    ((__cpp2rust_alternative_86(LvalueRef::bind(&mut (*other).__base.__all)))
                        .as_ptr() as *mut Vec<libc::c_char>)
                        as *mut Vec<libc::c_char>,
                    ((__cpp2rust_alternative_86(LvalueRef::bind(&mut (*this).__base.__all)))
                        .as_ptr() as *mut Vec<libc::c_char>)
                        as *mut Vec<libc::c_char>,
                ) {
                    (__tmp_24, __tmp_25) => {
                        (*__tmp_25) = std::mem::replace(&mut (*__tmp_24), vec![0]);
                    }
                };
            } else {
                std_variant_std_monostate__double__std_basic_string_char___std_shared_ptr_Closure__::__assign_moved_24_3 ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
            }
        }
    }
    unsafe fn __assign_moved_24_3(
        this: LvalueRef<Self>,
        other: LvalueRef<
            std_variant_std_monostate__double__std_basic_string_char___std_shared_ptr_Closure__,
        >,
    ) {
        let this =  this.as_ptr() as *mut std_variant_std_monostate__double__std_basic_string_char___std_shared_ptr_Closure__  ;
        let other =  other.as_ptr() as *mut std_variant_std_monostate__double__std_basic_string_char___std_shared_ptr_Closure__  ;
        {
            if ((*this).__base.__index as u64) == (3_u64) {
                {
                    let _other: *mut std_shared_ptr_Closure_ =
                        (__cpp2rust_alternative_87(LvalueRef::bind(&mut (*other).__base.__all)))
                            .as_ptr() as *mut std_shared_ptr_Closure_;
                    assign!(
                        (*((__cpp2rust_alternative_87(LvalueRef::bind(&mut (*this).__base.__all),))
                            .as_ptr()
                            as *mut std_shared_ptr_Closure_)) = RvalueRef(*_other)
                    )
                };
            } else {
                std_variant_std_monostate__double__std_basic_string_char___std_shared_ptr_Closure__::__assign_moved_24_4 ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
            }
        }
    }
    unsafe fn __assign_moved_24_4(
        this: LvalueRef<Self>,
        other: LvalueRef<
            std_variant_std_monostate__double__std_basic_string_char___std_shared_ptr_Closure__,
        >,
    ) {
        let this =  this.as_ptr() as *mut std_variant_std_monostate__double__std_basic_string_char___std_shared_ptr_Closure__  ;
        let other =  other.as_ptr() as *mut std_variant_std_monostate__double__std_basic_string_char___std_shared_ptr_Closure__  ;
        {}
    }
}
impl CopyAssignable
    for std_variant_std_monostate__double__std_basic_string_char___std_shared_ptr_Closure__
{
    unsafe fn copy_assign(
        this: LvalueRef<Self>,
        other: LvalueRef<
            Const<
                std_variant_std_monostate__double__std_basic_string_char___std_shared_ptr_Closure__,
            >,
        >,
    ) -> LvalueRef<
        std_variant_std_monostate__double__std_basic_string_char___std_shared_ptr_Closure__,
    > {
        let this =  this.as_ptr() as *mut std_variant_std_monostate__double__std_basic_string_char___std_shared_ptr_Closure__  ;
        let other =  other.as_ptr() as *const std_variant_std_monostate__double__std_basic_string_char___std_shared_ptr_Closure__  ;
        if ((*this).__base.__index as i32) == ((*other).__base.__index as i32) {
            std_variant_std_monostate__double__std_basic_string_char___std_shared_ptr_Closure__::__assign_23_0 ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
        } else {
            std_variant_std_monostate__double__std_basic_string_char___std_shared_ptr_Closure__::__emplace_copy_22_0 ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
        }
        return LvalueRef::bind(&mut (*this));
    }
}
impl MoveAssignable
    for std_variant_std_monostate__double__std_basic_string_char___std_shared_ptr_Closure__
{
    unsafe fn move_assign(
        this: LvalueRef<Self>,
        other: RvalueRef<
            std_variant_std_monostate__double__std_basic_string_char___std_shared_ptr_Closure__,
        >,
    ) -> LvalueRef<
        std_variant_std_monostate__double__std_basic_string_char___std_shared_ptr_Closure__,
    > {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this =  this.as_ptr() as *mut std_variant_std_monostate__double__std_basic_string_char___std_shared_ptr_Closure__  ;
        let other =  other.as_ptr() as *mut std_variant_std_monostate__double__std_basic_string_char___std_shared_ptr_Closure__  ;
        if ((*this).__base.__index as i32) == ((*other).__base.__index as i32) {
            std_variant_std_monostate__double__std_basic_string_char___std_shared_ptr_Closure__::__assign_moved_24_0 ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
        } else {
            std___cpp2rust_variant_storage_false__std_monostate__double__std_basic_string_char___std_shared_ptr_Closure__::__reset ( LvalueRef::bind(&raw mut ( * this ) . __base ) , ) ;
            std_variant_std_monostate__double__std_basic_string_char___std_shared_ptr_Closure__::__move_21_0 ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
        }
        return LvalueRef::bind(&mut (*this));
    }
}
pub static mut variant_size_v_92: std::cell::LazyCell<usize> =
    std::cell::LazyCell::new(|| unsafe { (4 as u64) as usize });
pub static mut __cpp2rust_count_94: std::cell::LazyCell<usize> =
    std::cell::LazyCell::new(|| unsafe {
        ((true as usize) as usize).wrapping_add(
            ((false as usize) as usize).wrapping_add(
                ((false as usize) as usize)
                    .wrapping_add(((false as usize) as usize).wrapping_add(0_usize) as usize)
                    as usize,
            ) as usize,
        )
    });
pub unsafe fn __cpp2rust_index_among_99() -> usize {
    {
        return 0_usize;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_index_among_100() -> usize {
    {
        return (1_usize).wrapping_add(__cpp2rust_index_among_101() as usize);
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_index_among_101() -> usize {
    {
        return 0_usize;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_index_among_102() -> usize {
    {
        return (1_usize).wrapping_add(__cpp2rust_index_among_103() as usize);
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_index_among_103() -> usize {
    {
        return (1_usize).wrapping_add(__cpp2rust_index_among_104() as usize);
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_index_among_104() -> usize {
    {
        return (1_usize).wrapping_add(__cpp2rust_index_among_105() as usize);
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_index_among_105() -> usize {
    {
        return 0_usize;
    }
    panic!("ub: non-void function does not return a value")
}
pub static mut __cpp2rust_moves_into_variant_106: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { true });
pub static mut __cpp2rust_moves_into_variant_108: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { true });
pub static mut __cpp2rust_moves_into_variant_110: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { false });
pub static mut __cpp2rust_moves_into_variant_112: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { false });
pub static mut __cpp2rust_is_made_first_113: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe {
        (false)
            || ((((false) && ((::std::mem::size_of::<std_shared_ptr_Closure_>()) <= (256_usize)))
                || (true))
                && (true)
                && (((true) && (true))
                    && (((true) && (true)) && (((true) && (true)) && ((true) && (true))))))
    });
pub static mut __cpp2rust_is_made_first_117: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe {
        (false)
            || ((((false) && ((::std::mem::size_of::<Vec<libc::c_char>>()) <= (256_usize)))
                || (true))
                && (true)
                && (((true) && (true))
                    && (((true) && (true)) && (((true) && (true)) && ((true) && (true))))))
    });
pub static mut __cpp2rust_is_made_first_121: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe {
        (true)
            || ((((true) && ((::std::mem::size_of::<f64>()) <= (256_usize))) || (false))
                && (true)
                && (((true) && (true))
                    && (((true) && (true)) && (((true) && (true)) && ((true) && (true))))))
    });
pub static mut __cpp2rust_is_made_first_125: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe {
        (false)
            || ((((true) && ((::std::mem::size_of::<std_monostate>()) <= (256_usize))) || (false))
                && (true)
                && (((true) && (true))
                    && (((true) && (true)) && (((true) && (true)) && ((true) && (true))))))
    });
pub static mut __cpp2rust_is_trivial_alternative_63: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { (false) && (false) && (false) && (false) && (false) });
pub static mut __cpp2rust_is_trivial_alternative_62: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { (false) && (false) && (false) && (false) && (false) });
pub static mut __cpp2rust_is_trivial_alternative_61: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { (true) && (true) && (true) && (true) && (true) });
pub static mut __cpp2rust_is_trivial_alternative_60: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { (true) && (true) && (true) && (true) && (true) });
impl std___cpp2rust_union_false__std_monostate__double__std_basic_string_char___std_shared_ptr_Closure__ { pub unsafe fn construct_1(this: *mut Self, mut _a0 : std_in_place_index_t_0_ , ) { this.write(std___cpp2rust_union_false__std_monostate__double__std_basic_string_char___std_shared_ptr_Closure__ { first : <std_monostate >::default() } ); } }
impl std___cpp2rust_union_false__std_monostate__double__std_basic_string_char___std_shared_ptr_Closure__ { pub unsafe fn construct_2(this: *mut Self, mut _a0 : std_in_place_index_t_1_ , args: LvalueRef<f64 >, ) { let args =  args.as_ptr() as *mut f64  ; this.write(unsafe { std::mem::zeroed() }); std___cpp2rust_union_false__double__std_basic_string_char___std_shared_ptr_Closure__::construct_1((&raw const (*this).rest).cast_mut().cast::<std___cpp2rust_union_false__double__std_basic_string_char___std_shared_ptr_Closure__ >(),  *std::cell::LazyCell::force_mut(&mut *&raw mut in_place_index_0)  , LvalueRef::bind(args )) ;
} }
impl std___cpp2rust_union_false__std_monostate__double__std_basic_string_char___std_shared_ptr_Closure__ { pub unsafe fn construct_3(this: *mut Self, mut _a0 : std_in_place_index_t_2_ , args: RvalueRef<Vec<libc::c_char> >, ) { let args =  args.as_ptr() as *mut Vec<libc::c_char>  ; this.write(unsafe { std::mem::zeroed() }); std___cpp2rust_union_false__double__std_basic_string_char___std_shared_ptr_Closure__::construct_2((&raw const (*this).rest).cast_mut().cast::<std___cpp2rust_union_false__double__std_basic_string_char___std_shared_ptr_Closure__ >(),  *std::cell::LazyCell::force_mut(&mut *&raw mut in_place_index_1)  , RvalueRef::bind(args )) ;
} }
impl std___cpp2rust_union_false__std_monostate__double__std_basic_string_char___std_shared_ptr_Closure__ { pub unsafe fn construct_4(this: *mut Self, mut _a0 : std_in_place_index_t_3_ , args: RvalueRef<std_shared_ptr_Closure_ >, ) { let args =  args.as_ptr() as *mut std_shared_ptr_Closure_  ; this.write(unsafe { std::mem::zeroed() }); std___cpp2rust_union_false__double__std_basic_string_char___std_shared_ptr_Closure__::construct_3((&raw const (*this).rest).cast_mut().cast::<std___cpp2rust_union_false__double__std_basic_string_char___std_shared_ptr_Closure__ >(),  *std::cell::LazyCell::force_mut(&mut *&raw mut in_place_index_2)  , RvalueRef::bind(args )) ;
} }
#[repr(C)]
#[derive(TypeTraits, CppRecord)]
pub union std___cpp2rust_union_false__std_monostate__double__std_basic_string_char___std_shared_ptr_Closure__
{
    pub none: libc::c_char,
    pub first: std_monostate,
    pub rest: ::std::mem::ManuallyDrop<
        std___cpp2rust_union_false__double__std_basic_string_char___std_shared_ptr_Closure__,
    >,
}
impl std___cpp2rust_union_false__std_monostate__double__std_basic_string_char___std_shared_ptr_Closure__ { pub unsafe fn constructor_1(this: *mut Self, ) { this.write(std___cpp2rust_union_false__std_monostate__double__std_basic_string_char___std_shared_ptr_Closure__ { none : (0 as libc::c_char) } ); } }
impl Destructible for std___cpp2rust_union_false__std_monostate__double__std_basic_string_char___std_shared_ptr_Closure__ { unsafe fn destroy ( this: LvalueRef<Self> , ) { let this =  this.as_ptr() as *mut std___cpp2rust_union_false__std_monostate__double__std_basic_string_char___std_shared_ptr_Closure__  ; } }
impl std___cpp2rust_union_false__double__std_basic_string_char___std_shared_ptr_Closure__ {
    pub unsafe fn construct_1(
        this: *mut Self,
        mut _a0: std_in_place_index_t_0_,
        args: LvalueRef<f64>,
    ) {
        let args = args.as_ptr() as *mut f64;
        this.write(
            std___cpp2rust_union_false__double__std_basic_string_char___std_shared_ptr_Closure__ {
                first: (*args),
            },
        );
    }
}
impl std___cpp2rust_union_false__double__std_basic_string_char___std_shared_ptr_Closure__ {
    pub unsafe fn construct_2(
        this: *mut Self,
        mut _a0: std_in_place_index_t_1_,
        args: RvalueRef<Vec<libc::c_char>>,
    ) {
        let args = args.as_ptr() as *mut Vec<libc::c_char>;
        this.write(unsafe { std::mem::zeroed() });
        std___cpp2rust_union_false__std_basic_string_char___std_shared_ptr_Closure__::construct_1((&raw const (*this).rest).cast_mut().cast::<std___cpp2rust_union_false__std_basic_string_char___std_shared_ptr_Closure__ >(),  *std::cell::LazyCell::force_mut(&mut *&raw mut in_place_index_0)  , RvalueRef::bind(args )) ;
    }
}
impl std___cpp2rust_union_false__double__std_basic_string_char___std_shared_ptr_Closure__ {
    pub unsafe fn construct_3(
        this: *mut Self,
        mut _a0: std_in_place_index_t_2_,
        args: RvalueRef<std_shared_ptr_Closure_>,
    ) {
        let args = args.as_ptr() as *mut std_shared_ptr_Closure_;
        this.write(unsafe { std::mem::zeroed() });
        std___cpp2rust_union_false__std_basic_string_char___std_shared_ptr_Closure__::construct_2((&raw const (*this).rest).cast_mut().cast::<std___cpp2rust_union_false__std_basic_string_char___std_shared_ptr_Closure__ >(),  *std::cell::LazyCell::force_mut(&mut *&raw mut in_place_index_1)  , RvalueRef::bind(args )) ;
    }
}
#[repr(C)]
#[derive(TypeTraits, CppRecord)]
pub union std___cpp2rust_union_false__double__std_basic_string_char___std_shared_ptr_Closure__ {
    pub none: libc::c_char,
    pub first: f64,
    pub rest: ::std::mem::ManuallyDrop<
        std___cpp2rust_union_false__std_basic_string_char___std_shared_ptr_Closure__,
    >,
}
impl std___cpp2rust_union_false__double__std_basic_string_char___std_shared_ptr_Closure__ {}
impl Destructible
    for std___cpp2rust_union_false__double__std_basic_string_char___std_shared_ptr_Closure__
{
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this =  this.as_ptr() as *mut std___cpp2rust_union_false__double__std_basic_string_char___std_shared_ptr_Closure__  ;
    }
}
impl std___cpp2rust_union_false__std_basic_string_char___std_shared_ptr_Closure__ {
    pub unsafe fn construct_1(
        this: *mut Self,
        mut _a0: std_in_place_index_t_0_,
        args: RvalueRef<Vec<libc::c_char>>,
    ) {
        let args = args.as_ptr() as *mut Vec<libc::c_char>;
        this.write(
            std___cpp2rust_union_false__std_basic_string_char___std_shared_ptr_Closure__ {
                first: ::std::mem::ManuallyDrop::new(std::mem::replace(&mut (*args), vec![0])),
            },
        );
    }
}
impl std___cpp2rust_union_false__std_basic_string_char___std_shared_ptr_Closure__ {
    pub unsafe fn construct_2(
        this: *mut Self,
        mut _a0: std_in_place_index_t_1_,
        args: RvalueRef<std_shared_ptr_Closure_>,
    ) {
        let args = args.as_ptr() as *mut std_shared_ptr_Closure_;
        this.write(unsafe { std::mem::zeroed() });
        std___cpp2rust_union_false__std_shared_ptr_Closure__::construct_1(
            (&raw const (*this).rest)
                .cast_mut()
                .cast::<std___cpp2rust_union_false__std_shared_ptr_Closure__>(),
            *std::cell::LazyCell::force_mut(&mut *&raw mut in_place_index_0),
            RvalueRef::bind(args),
        );
    }
}
#[repr(C)]
#[derive(TypeTraits, CppRecord)]
pub union std___cpp2rust_union_false__std_basic_string_char___std_shared_ptr_Closure__ {
    pub none: libc::c_char,
    pub first: ::std::mem::ManuallyDrop<Vec<libc::c_char>>,
    pub rest: ::std::mem::ManuallyDrop<std___cpp2rust_union_false__std_shared_ptr_Closure__>,
}
impl std___cpp2rust_union_false__std_basic_string_char___std_shared_ptr_Closure__ {}
impl Destructible for std___cpp2rust_union_false__std_basic_string_char___std_shared_ptr_Closure__ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = this.as_ptr()
            as *mut std___cpp2rust_union_false__std_basic_string_char___std_shared_ptr_Closure__;
    }
}
impl std___cpp2rust_union_false__std_shared_ptr_Closure__ {
    pub unsafe fn construct_1(
        this: *mut Self,
        mut _a0: std_in_place_index_t_0_,
        args: RvalueRef<std_shared_ptr_Closure_>,
    ) {
        let args = args.as_ptr() as *mut std_shared_ptr_Closure_;
        this.write(unsafe { std::mem::zeroed() });
        std_shared_ptr_Closure_::constructor_11(
            (&raw const (*this).first)
                .cast_mut()
                .cast::<std_shared_ptr_Closure_>(),
            RvalueRef::bind(args),
        );
    }
}
#[repr(C)]
#[derive(TypeTraits, CppRecord)]
pub union std___cpp2rust_union_false__std_shared_ptr_Closure__ {
    pub none: libc::c_char,
    pub first: ::std::mem::ManuallyDrop<std_shared_ptr_Closure_>,
    pub rest: std___cpp2rust_union_false_,
}
impl std___cpp2rust_union_false__std_shared_ptr_Closure__ {}
impl Destructible for std___cpp2rust_union_false__std_shared_ptr_Closure__ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std___cpp2rust_union_false__std_shared_ptr_Closure__;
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
pub unsafe fn __cpp2rust_alternative_89(
    all: LvalueRef<Const<std___cpp2rust_union_false__std_monostate__double__std_basic_string_char___std_shared_ptr_Closure__ >>,
) -> LvalueRef<Const<f64>> {
    let all =  all.as_ptr() as *const std___cpp2rust_union_false__std_monostate__double__std_basic_string_char___std_shared_ptr_Closure__  ;
    {
        return LvalueRef ::bind (  (__cpp2rust_alternative_149 ( LvalueRef ::bind ( & (*(&raw const ( * all ) . rest ).cast_mut().cast::<std___cpp2rust_union_false__double__std_basic_string_char___std_shared_ptr_Closure__ >()) ) , ) ).as_ptr() as *const f64   ) ;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_alternative_149(
    all: LvalueRef<
        Const<std___cpp2rust_union_false__double__std_basic_string_char___std_shared_ptr_Closure__>,
    >,
) -> LvalueRef<Const<f64>> {
    let all =  all.as_ptr() as *const std___cpp2rust_union_false__double__std_basic_string_char___std_shared_ptr_Closure__  ;
    {
        return LvalueRef::bind(&(*all).first);
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_alternative_91(
    all: LvalueRef<Const<std___cpp2rust_union_false__std_monostate__double__std_basic_string_char___std_shared_ptr_Closure__ >>,
) -> LvalueRef<Const<std_shared_ptr_Closure_>> {
    let all =  all.as_ptr() as *const std___cpp2rust_union_false__std_monostate__double__std_basic_string_char___std_shared_ptr_Closure__  ;
    {
        return LvalueRef ::bind (  (__cpp2rust_alternative_150 ( LvalueRef ::bind ( & (*(&raw const ( * all ) . rest ).cast_mut().cast::<std___cpp2rust_union_false__double__std_basic_string_char___std_shared_ptr_Closure__ >()) ) , ) ).as_ptr() as *const std_shared_ptr_Closure_   ) ;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_alternative_150(
    all: LvalueRef<
        Const<std___cpp2rust_union_false__double__std_basic_string_char___std_shared_ptr_Closure__>,
    >,
) -> LvalueRef<Const<std_shared_ptr_Closure_>> {
    let all =  all.as_ptr() as *const std___cpp2rust_union_false__double__std_basic_string_char___std_shared_ptr_Closure__  ;
    {
        return LvalueRef ::bind (  (__cpp2rust_alternative_151 ( LvalueRef ::bind ( & (*(&raw const ( * all ) . rest ).cast_mut().cast::<std___cpp2rust_union_false__std_basic_string_char___std_shared_ptr_Closure__ >()) ) , ) ).as_ptr() as *const std_shared_ptr_Closure_   ) ;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_alternative_151(
    all: LvalueRef<
        Const<std___cpp2rust_union_false__std_basic_string_char___std_shared_ptr_Closure__>,
    >,
) -> LvalueRef<Const<std_shared_ptr_Closure_>> {
    let all = all.as_ptr()
        as *const std___cpp2rust_union_false__std_basic_string_char___std_shared_ptr_Closure__;
    {
        return LvalueRef::bind(
            (__cpp2rust_alternative_152(LvalueRef::bind(
                &(*(&raw const (*all).rest)
                    .cast_mut()
                    .cast::<std___cpp2rust_union_false__std_shared_ptr_Closure__>()),
            )))
            .as_ptr() as *const std_shared_ptr_Closure_,
        );
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_alternative_152(
    all: LvalueRef<Const<std___cpp2rust_union_false__std_shared_ptr_Closure__>>,
) -> LvalueRef<Const<std_shared_ptr_Closure_>> {
    let all = all.as_ptr() as *const std___cpp2rust_union_false__std_shared_ptr_Closure__;
    {
        return LvalueRef::bind(
            &(*(&raw const (*all).first)
                .cast_mut()
                .cast::<std_shared_ptr_Closure_>()),
        );
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_alternative_90(
    all: LvalueRef<Const<std___cpp2rust_union_false__std_monostate__double__std_basic_string_char___std_shared_ptr_Closure__ >>,
) -> LvalueRef<Const<Vec<libc::c_char>>> {
    let all =  all.as_ptr() as *const std___cpp2rust_union_false__std_monostate__double__std_basic_string_char___std_shared_ptr_Closure__  ;
    {
        return LvalueRef ::bind (  (__cpp2rust_alternative_153 ( LvalueRef ::bind ( & (*(&raw const ( * all ) . rest ).cast_mut().cast::<std___cpp2rust_union_false__double__std_basic_string_char___std_shared_ptr_Closure__ >()) ) , ) ).as_ptr() as *const Vec<libc::c_char>   ) ;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_alternative_153(
    all: LvalueRef<
        Const<std___cpp2rust_union_false__double__std_basic_string_char___std_shared_ptr_Closure__>,
    >,
) -> LvalueRef<Const<Vec<libc::c_char>>> {
    let all =  all.as_ptr() as *const std___cpp2rust_union_false__double__std_basic_string_char___std_shared_ptr_Closure__  ;
    {
        return LvalueRef ::bind (  (__cpp2rust_alternative_154 ( LvalueRef ::bind ( & (*(&raw const ( * all ) . rest ).cast_mut().cast::<std___cpp2rust_union_false__std_basic_string_char___std_shared_ptr_Closure__ >()) ) , ) ).as_ptr() as *const Vec<libc::c_char>   ) ;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_alternative_154(
    all: LvalueRef<
        Const<std___cpp2rust_union_false__std_basic_string_char___std_shared_ptr_Closure__>,
    >,
) -> LvalueRef<Const<Vec<libc::c_char>>> {
    let all = all.as_ptr()
        as *const std___cpp2rust_union_false__std_basic_string_char___std_shared_ptr_Closure__;
    {
        return LvalueRef::bind(
            &(*(&raw const (*all).first)
                .cast_mut()
                .cast::<Vec<libc::c_char>>()),
        );
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_alternative_88(
    all: LvalueRef<Const<std___cpp2rust_union_false__std_monostate__double__std_basic_string_char___std_shared_ptr_Closure__ >>,
) -> LvalueRef<Const<std_monostate>> {
    let all =  all.as_ptr() as *const std___cpp2rust_union_false__std_monostate__double__std_basic_string_char___std_shared_ptr_Closure__  ;
    {
        return LvalueRef::bind(&(*all).first);
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_alternative_87(
    all: LvalueRef<std___cpp2rust_union_false__std_monostate__double__std_basic_string_char___std_shared_ptr_Closure__ >,
) -> LvalueRef<std_shared_ptr_Closure_> {
    let all =  all.as_ptr() as *mut std___cpp2rust_union_false__std_monostate__double__std_basic_string_char___std_shared_ptr_Closure__  ;
    {
        return LvalueRef ::bind (  (__cpp2rust_alternative_155 ( LvalueRef ::bind ( & mut (*(&raw const ( * all ) . rest ).cast_mut().cast::<std___cpp2rust_union_false__double__std_basic_string_char___std_shared_ptr_Closure__ >()) ) , ) ).as_ptr() as *mut std_shared_ptr_Closure_   ) ;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_alternative_155(
    all: LvalueRef<
        std___cpp2rust_union_false__double__std_basic_string_char___std_shared_ptr_Closure__,
    >,
) -> LvalueRef<std_shared_ptr_Closure_> {
    let all =  all.as_ptr() as *mut std___cpp2rust_union_false__double__std_basic_string_char___std_shared_ptr_Closure__  ;
    {
        return LvalueRef ::bind (  (__cpp2rust_alternative_156 ( LvalueRef ::bind ( & mut (*(&raw const ( * all ) . rest ).cast_mut().cast::<std___cpp2rust_union_false__std_basic_string_char___std_shared_ptr_Closure__ >()) ) , ) ).as_ptr() as *mut std_shared_ptr_Closure_   ) ;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_alternative_156(
    all: LvalueRef<std___cpp2rust_union_false__std_basic_string_char___std_shared_ptr_Closure__>,
) -> LvalueRef<std_shared_ptr_Closure_> {
    let all = all.as_ptr()
        as *mut std___cpp2rust_union_false__std_basic_string_char___std_shared_ptr_Closure__;
    {
        return LvalueRef::bind(
            (__cpp2rust_alternative_157(LvalueRef::bind(
                &mut (*(&raw const (*all).rest)
                    .cast_mut()
                    .cast::<std___cpp2rust_union_false__std_shared_ptr_Closure__>()),
            )))
            .as_ptr() as *mut std_shared_ptr_Closure_,
        );
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_alternative_157(
    all: LvalueRef<std___cpp2rust_union_false__std_shared_ptr_Closure__>,
) -> LvalueRef<std_shared_ptr_Closure_> {
    let all = all.as_ptr() as *mut std___cpp2rust_union_false__std_shared_ptr_Closure__;
    {
        return LvalueRef::bind(
            &mut (*(&raw const (*all).first)
                .cast_mut()
                .cast::<std_shared_ptr_Closure_>()),
        );
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_alternative_84(
    all: LvalueRef<std___cpp2rust_union_false__std_monostate__double__std_basic_string_char___std_shared_ptr_Closure__ >,
) -> LvalueRef<std_monostate> {
    let all =  all.as_ptr() as *mut std___cpp2rust_union_false__std_monostate__double__std_basic_string_char___std_shared_ptr_Closure__  ;
    {
        return LvalueRef::bind(&mut (*all).first);
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_alternative_85(
    all: LvalueRef<std___cpp2rust_union_false__std_monostate__double__std_basic_string_char___std_shared_ptr_Closure__ >,
) -> LvalueRef<f64> {
    let all =  all.as_ptr() as *mut std___cpp2rust_union_false__std_monostate__double__std_basic_string_char___std_shared_ptr_Closure__  ;
    {
        return LvalueRef ::bind (  (__cpp2rust_alternative_158 ( LvalueRef ::bind ( & mut (*(&raw const ( * all ) . rest ).cast_mut().cast::<std___cpp2rust_union_false__double__std_basic_string_char___std_shared_ptr_Closure__ >()) ) , ) ).as_ptr() as *mut f64   ) ;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_alternative_158(
    all: LvalueRef<
        std___cpp2rust_union_false__double__std_basic_string_char___std_shared_ptr_Closure__,
    >,
) -> LvalueRef<f64> {
    let all =  all.as_ptr() as *mut std___cpp2rust_union_false__double__std_basic_string_char___std_shared_ptr_Closure__  ;
    {
        return LvalueRef::bind(&mut (*all).first);
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_alternative_86(
    all: LvalueRef<std___cpp2rust_union_false__std_monostate__double__std_basic_string_char___std_shared_ptr_Closure__ >,
) -> LvalueRef<Vec<libc::c_char>> {
    let all =  all.as_ptr() as *mut std___cpp2rust_union_false__std_monostate__double__std_basic_string_char___std_shared_ptr_Closure__  ;
    {
        return LvalueRef ::bind (  (__cpp2rust_alternative_159 ( LvalueRef ::bind ( & mut (*(&raw const ( * all ) . rest ).cast_mut().cast::<std___cpp2rust_union_false__double__std_basic_string_char___std_shared_ptr_Closure__ >()) ) , ) ).as_ptr() as *mut Vec<libc::c_char>   ) ;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_alternative_159(
    all: LvalueRef<
        std___cpp2rust_union_false__double__std_basic_string_char___std_shared_ptr_Closure__,
    >,
) -> LvalueRef<Vec<libc::c_char>> {
    let all =  all.as_ptr() as *mut std___cpp2rust_union_false__double__std_basic_string_char___std_shared_ptr_Closure__  ;
    {
        return LvalueRef ::bind (  (__cpp2rust_alternative_160 ( LvalueRef ::bind ( & mut (*(&raw const ( * all ) . rest ).cast_mut().cast::<std___cpp2rust_union_false__std_basic_string_char___std_shared_ptr_Closure__ >()) ) , ) ).as_ptr() as *mut Vec<libc::c_char>   ) ;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_alternative_160(
    all: LvalueRef<std___cpp2rust_union_false__std_basic_string_char___std_shared_ptr_Closure__>,
) -> LvalueRef<Vec<libc::c_char>> {
    let all = all.as_ptr()
        as *mut std___cpp2rust_union_false__std_basic_string_char___std_shared_ptr_Closure__;
    {
        return LvalueRef::bind(
            &mut (*(&raw const (*all).first)
                .cast_mut()
                .cast::<Vec<libc::c_char>>()),
        );
    }
    panic!("ub: non-void function does not return a value")
}
impl std___cpp2rust_variant_storage_false__std_monostate__double__std_basic_string_char___std_shared_ptr_Closure__ { pub unsafe fn constructor_2_2(this: *mut Self, mut index: std_in_place_index_t_1_ , args: LvalueRef<f64 >, ) { let args =  args.as_ptr() as *mut f64  ; std___cpp2rust_union_false__std_monostate__double__std_basic_string_char___std_shared_ptr_Closure__::construct_2(&raw mut (*this).__all, index , LvalueRef::bind(args )) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__all));
 } }); (&raw mut (*this).__index).write(  1_u64 as u8   ); } }
impl std___cpp2rust_variant_storage_false__std_monostate__double__std_basic_string_char___std_shared_ptr_Closure__ { pub unsafe fn constructor_2_3(this: *mut Self, mut index: std_in_place_index_t_2_ , args: RvalueRef<Vec<libc::c_char> >, ) { let args =  args.as_ptr() as *mut Vec<libc::c_char>  ; std___cpp2rust_union_false__std_monostate__double__std_basic_string_char___std_shared_ptr_Closure__::construct_3(&raw mut (*this).__all, index , RvalueRef::bind(args )) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__all));
 } }); (&raw mut (*this).__index).write(  2_u64 as u8   ); } }
impl std___cpp2rust_variant_storage_false__std_monostate__double__std_basic_string_char___std_shared_ptr_Closure__ { pub unsafe fn constructor_2_4(this: *mut Self, mut index: std_in_place_index_t_3_ , args: RvalueRef<std_shared_ptr_Closure_ >, ) { let args =  args.as_ptr() as *mut std_shared_ptr_Closure_  ; std___cpp2rust_union_false__std_monostate__double__std_basic_string_char___std_shared_ptr_Closure__::construct_4(&raw mut (*this).__all, index , RvalueRef::bind(args )) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__all));
 } }); (&raw mut (*this).__index).write(  3_u64 as u8   ); } }
impl std___cpp2rust_variant_storage_false__std_monostate__double__std_basic_string_char___std_shared_ptr_Closure__ { pub unsafe fn constructor_2_1(this: *mut Self, mut index: std_in_place_index_t_0_ , ) { std___cpp2rust_union_false__std_monostate__double__std_basic_string_char___std_shared_ptr_Closure__::construct_1(&raw mut (*this).__all, index ) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__all));
 } }); (&raw mut (*this).__index).write(  0_u64 as u8   ); } }
#[repr(C)]
#[derive(TypeTraits, CppRecord)]
pub struct std___cpp2rust_variant_storage_false__std_monostate__double__std_basic_string_char___std_shared_ptr_Closure__ { pub __all : std___cpp2rust_union_false__std_monostate__double__std_basic_string_char___std_shared_ptr_Closure__ , pub __index : u8 , }
impl std___cpp2rust_variant_storage_false__std_monostate__double__std_basic_string_char___std_shared_ptr_Closure__ { pub unsafe fn constructor_1(this: *mut Self, ) { std___cpp2rust_union_false__std_monostate__double__std_basic_string_char___std_shared_ptr_Closure__::constructor_1(&raw mut (*this).__all) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__all));
 } }); (&raw mut (*this).__index).write(  (18446744073709551615 as usize ) as u8   ); } pub unsafe fn __reset ( this: LvalueRef<Self> , ) { let this =  this.as_ptr() as *mut std___cpp2rust_variant_storage_false__std_monostate__double__std_basic_string_char___std_shared_ptr_Closure__  ; std___cpp2rust_variant_storage_false__std_monostate__double__std_basic_string_char___std_shared_ptr_Closure__::__destroy_7_0 ( LvalueRef::bind(this ) , ) ;
} pub unsafe fn __destroy_7_0 ( this: LvalueRef<Self> , ) { let this =  this.as_ptr() as *mut std___cpp2rust_variant_storage_false__std_monostate__double__std_basic_string_char___std_shared_ptr_Closure__  ; { if   (   ( * this ) . __index as u64   ) == ( 0_u64 )   { ;
;
( * this ) . __index =   (18446744073709551615 as usize ) as u8   ;
_ =  (__cpp2rust_alternative_84 ( LvalueRef ::bind ( & mut ( * this ) . __all ) , ) ).as_ptr() as *mut std_monostate   ;
} else { std___cpp2rust_variant_storage_false__std_monostate__double__std_basic_string_char___std_shared_ptr_Closure__::__destroy_7_1 ( LvalueRef::bind(this ) , ) ;
} } } pub unsafe fn __destroy_7_1 ( this: LvalueRef<Self> , ) { let this =  this.as_ptr() as *mut std___cpp2rust_variant_storage_false__std_monostate__double__std_basic_string_char___std_shared_ptr_Closure__  ; { if   (   ( * this ) . __index as u64   ) == ( 1_u64 )   { ;
;
( * this ) . __index =   (18446744073709551615 as usize ) as u8   ;
_ =  (__cpp2rust_alternative_85 ( LvalueRef ::bind ( & mut ( * this ) . __all ) , ) ).as_ptr() as *mut f64   ;
} else { std___cpp2rust_variant_storage_false__std_monostate__double__std_basic_string_char___std_shared_ptr_Closure__::__destroy_7_2 ( LvalueRef::bind(this ) , ) ;
} } } pub unsafe fn __destroy_7_2 ( this: LvalueRef<Self> , ) { let this =  this.as_ptr() as *mut std___cpp2rust_variant_storage_false__std_monostate__double__std_basic_string_char___std_shared_ptr_Closure__  ; { if   (   ( * this ) . __index as u64   ) == ( 2_u64 )   { ;
;
( * this ) . __index =   (18446744073709551615 as usize ) as u8   ;
Destructible::destroy(ReferenceBinding::bind_lvalue( (__cpp2rust_alternative_86 ( LvalueRef ::bind ( & mut ( * this ) . __all ) , ) ).as_ptr() as *mut Vec<libc::c_char>   )) ;
} else { std___cpp2rust_variant_storage_false__std_monostate__double__std_basic_string_char___std_shared_ptr_Closure__::__destroy_7_3 ( LvalueRef::bind(this ) , ) ;
} } } pub unsafe fn __destroy_7_3 ( this: LvalueRef<Self> , ) { let this =  this.as_ptr() as *mut std___cpp2rust_variant_storage_false__std_monostate__double__std_basic_string_char___std_shared_ptr_Closure__  ; { if   (   ( * this ) . __index as u64   ) == ( 3_u64 )   { ;
;
( * this ) . __index =   (18446744073709551615 as usize ) as u8   ;
<std_shared_ptr_Closure_ as Destructible>::destroy ( LvalueRef::bind(&raw mut ( * ((__cpp2rust_alternative_87 ( LvalueRef ::bind ( & mut ( * this ) . __all ) , ) ).as_ptr() as *mut std_shared_ptr_Closure_ ) ) ) , ) ;
} else { std___cpp2rust_variant_storage_false__std_monostate__double__std_basic_string_char___std_shared_ptr_Closure__::__destroy_7_4 ( LvalueRef::bind(this ) , ) ;
} } } pub unsafe fn __destroy_7_4 ( this: LvalueRef<Self> , ) { let this =  this.as_ptr() as *mut std___cpp2rust_variant_storage_false__std_monostate__double__std_basic_string_char___std_shared_ptr_Closure__  ; { } } }
impl Destructible for std___cpp2rust_variant_storage_false__std_monostate__double__std_basic_string_char___std_shared_ptr_Closure__ { unsafe fn destroy ( this: LvalueRef<Self> , ) { let _noexcept = ::libcc2rs::NoExcept::new(); let this =  this.as_ptr() as *mut std___cpp2rust_variant_storage_false__std_monostate__double__std_basic_string_char___std_shared_ptr_Closure__  ; std___cpp2rust_variant_storage_false__std_monostate__double__std_basic_string_char___std_shared_ptr_Closure__::__reset ( LvalueRef::bind(this ) , ) ;
Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__all));
} }
impl std_variant_std_monostate__double__std_basic_string_char___std_shared_ptr_Closure__ {}
impl std_variant_std_monostate__double__std_basic_string_char___std_shared_ptr_Closure__ {}
impl std_variant_std_monostate__double__std_basic_string_char___std_shared_ptr_Closure__ {}
impl std_variant_std_monostate__double__std_basic_string_char___std_shared_ptr_Closure__ {}
pub unsafe fn holds_alternative_161(
    v: LvalueRef<
        Const<std_variant_std_monostate__double__std_basic_string_char___std_shared_ptr_Closure__>,
    >,
) -> bool {
    let _noexcept = ::libcc2rs::NoExcept::new();
    let v =  v.as_ptr() as *const std_variant_std_monostate__double__std_basic_string_char___std_shared_ptr_Closure__  ;
    const _: () = assert!(true, "__cpp2rust_count<T, Ts...> == 1");;
    return   ( std_variant_std_monostate__double__std_basic_string_char___std_shared_ptr_Closure__::index ( LvalueRef::bind(&raw const ( * v ) ) , ) ) == ( __cpp2rust_index_among_99 ( ) )   ;
}
pub unsafe fn get_162(
    v: LvalueRef<
        Const<std_variant_std_monostate__double__std_basic_string_char___std_shared_ptr_Closure__>,
    >,
) -> LvalueRef<Const<std_monostate>> {
    let v =  v.as_ptr() as *const std_variant_std_monostate__double__std_basic_string_char___std_shared_ptr_Closure__  ;
    if (std_variant_std_monostate__double__std_basic_string_char___std_shared_ptr_Closure__::index(
        LvalueRef::bind(&raw const (*v)),
    )) != (0_u64 as usize)
    {
        throwing___throw_bad_variant_access_163();
    }
    return LvalueRef::bind(
        (__cpp2rust_alternative_88(LvalueRef::bind(&(*v).__base.__all))).as_ptr()
            as *const std_monostate,
    );
}
pub unsafe fn get_164(
    v: LvalueRef<
        Const<std_variant_std_monostate__double__std_basic_string_char___std_shared_ptr_Closure__>,
    >,
) -> LvalueRef<Const<std_shared_ptr_Closure_>> {
    let v =  v.as_ptr() as *const std_variant_std_monostate__double__std_basic_string_char___std_shared_ptr_Closure__  ;
    if (std_variant_std_monostate__double__std_basic_string_char___std_shared_ptr_Closure__::index(
        LvalueRef::bind(&raw const (*v)),
    )) != (3_u64 as usize)
    {
        throwing___throw_bad_variant_access_163();
    }
    return LvalueRef::bind(
        (__cpp2rust_alternative_91(LvalueRef::bind(&(*v).__base.__all))).as_ptr()
            as *const std_shared_ptr_Closure_,
    );
}
pub unsafe fn get_165(
    v: LvalueRef<
        Const<std_variant_std_monostate__double__std_basic_string_char___std_shared_ptr_Closure__>,
    >,
) -> LvalueRef<Const<Vec<libc::c_char>>> {
    let v =  v.as_ptr() as *const std_variant_std_monostate__double__std_basic_string_char___std_shared_ptr_Closure__  ;
    if (std_variant_std_monostate__double__std_basic_string_char___std_shared_ptr_Closure__::index(
        LvalueRef::bind(&raw const (*v)),
    )) != (2_u64 as usize)
    {
        throwing___throw_bad_variant_access_163();
    }
    return LvalueRef::bind(
        (__cpp2rust_alternative_90(LvalueRef::bind(&(*v).__base.__all))).as_ptr()
            as *const Vec<libc::c_char>,
    );
}
pub unsafe fn get_166(
    v: LvalueRef<
        Const<std_variant_std_monostate__double__std_basic_string_char___std_shared_ptr_Closure__>,
    >,
) -> LvalueRef<Const<f64>> {
    let v =  v.as_ptr() as *const std_variant_std_monostate__double__std_basic_string_char___std_shared_ptr_Closure__  ;
    if (std_variant_std_monostate__double__std_basic_string_char___std_shared_ptr_Closure__::index(
        LvalueRef::bind(&raw const (*v)),
    )) != (1_u64 as usize)
    {
        throwing___throw_bad_variant_access_163();
    }
    return LvalueRef::bind(
        (__cpp2rust_alternative_89(LvalueRef::bind(&(*v).__base.__all))).as_ptr() as *const f64,
    );
}
pub unsafe fn get_if_167(
    mut v: *mut std_variant_std_monostate__double__std_basic_string_char___std_shared_ptr_Closure__,
) -> *mut std_shared_ptr_Closure_ {
    return if ( ! ( ( v ).is_null() ) ) && (   ( std_variant_std_monostate__double__std_basic_string_char___std_shared_ptr_Closure__::index ( LvalueRef::bind(&raw const ( * ( v ) .cast_const() ) ) , ) ) == (   3_u64 as usize   )   ) {   (__cpp2rust_alternative_87 ( LvalueRef ::bind ( & mut ( * v ) . __base . __all ) , ) ).as_ptr() as *mut std_shared_ptr_Closure_     } else { std::ptr::null_mut() } ;
}
pub unsafe fn get_if_168(
    mut v : *const std_variant_std_monostate__double__std_basic_string_char___std_shared_ptr_Closure__,
) -> *const f64 {
    return if ( ! ( ( v ).is_null() ) ) && (   ( std_variant_std_monostate__double__std_basic_string_char___std_shared_ptr_Closure__::index ( LvalueRef::bind(&raw const ( * v ) ) , ) ) == (   1_u64 as usize   )   ) {   (__cpp2rust_alternative_89 ( LvalueRef ::bind ( & ( * v ) . __base . __all ) , ) ).as_ptr() as *const f64     } else { std::ptr::null() } ;
}
pub unsafe fn get_if_169(
    mut v: *mut std_variant_std_monostate__double__std_basic_string_char___std_shared_ptr_Closure__,
) -> *mut std_shared_ptr_Closure_ {
    return get_if_167(v);
}
pub unsafe fn get_if_170(
    mut v : *const std_variant_std_monostate__double__std_basic_string_char___std_shared_ptr_Closure__,
) -> *const f64 {
    return get_if_168(v);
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
    pub unsafe fn visit_1_class__lambda_at_script_interpreter_cpp_38_9__const_class_std_variant_struct_std_monostate__double__class_std_basic_string_char___class_std_shared_ptr_struct_Closure____ref(
        f: RvalueRef<FnPtr<Generic>>,
        v: LvalueRef<
            Const<
                std_variant_std_monostate__double__std_basic_string_char___std_shared_ptr_Closure__,
            >,
        >,
    ) {
        let f = f.as_ptr() as *mut FnPtr<Generic>;
        let v =  v.as_ptr() as *const std_variant_std_monostate__double__std_basic_string_char___std_shared_ptr_Closure__  ;
        std___cpp2rust_visitor_void__1_::visit_from_2_0_class__lambda_at_script_interpreter_cpp_38_9__const_class_std_variant_struct_std_monostate__double__class_std_basic_string_char___class_std_shared_ptr_struct_Closure____ref ( RvalueRef ::bind ( f ) , LvalueRef ::bind ( v ) , ) ;
        return;
    }
    pub unsafe fn visit_from_2_0_class__lambda_at_script_interpreter_cpp_38_9__const_class_std_variant_struct_std_monostate__double__class_std_basic_string_char___class_std_shared_ptr_struct_Closure____ref(
        f: RvalueRef<FnPtr<Generic>>,
        v: LvalueRef<
            Const<
                std_variant_std_monostate__double__std_basic_string_char___std_shared_ptr_Closure__,
            >,
        >,
    ) {
        let f = f.as_ptr() as *mut FnPtr<Generic>;
        let v =  v.as_ptr() as *const std_variant_std_monostate__double__std_basic_string_char___std_shared_ptr_Closure__  ;
        {
            if   ( std_variant_std_monostate__double__std_basic_string_char___std_shared_ptr_Closure__::index ( LvalueRef::bind(&raw const ( * v ) ) , ) ) != (   0_u64 as usize   )   { std___cpp2rust_visitor_void__1_::visit_from_2_1_class__lambda_at_script_interpreter_cpp_38_9__const_class_std_variant_struct_std_monostate__double__class_std_basic_string_char___class_std_shared_ptr_struct_Closure____ref ( RvalueRef ::bind ( f ) , LvalueRef ::bind ( v ) , ) ;
return ;
;
}
        }
        std___cpp2rust_visitor_void__0_::visit_1_class__lambda_at_script_interpreter_cpp_38_9__const_struct_std_monostate_ref ( RvalueRef ::bind ( f ) , LvalueRef ::bind (  (get_162 ( LvalueRef ::bind ( v ) , ) ).as_ptr() as *const std_monostate   ) , ) ;
        return;
    }
    pub unsafe fn visit_from_2_1_class__lambda_at_script_interpreter_cpp_38_9__const_class_std_variant_struct_std_monostate__double__class_std_basic_string_char___class_std_shared_ptr_struct_Closure____ref(
        f: RvalueRef<FnPtr<Generic>>,
        v: LvalueRef<
            Const<
                std_variant_std_monostate__double__std_basic_string_char___std_shared_ptr_Closure__,
            >,
        >,
    ) {
        let f = f.as_ptr() as *mut FnPtr<Generic>;
        let v =  v.as_ptr() as *const std_variant_std_monostate__double__std_basic_string_char___std_shared_ptr_Closure__  ;
        {
            if   ( std_variant_std_monostate__double__std_basic_string_char___std_shared_ptr_Closure__::index ( LvalueRef::bind(&raw const ( * v ) ) , ) ) != (   1_u64 as usize   )   { std___cpp2rust_visitor_void__1_::visit_from_2_2_class__lambda_at_script_interpreter_cpp_38_9__const_class_std_variant_struct_std_monostate__double__class_std_basic_string_char___class_std_shared_ptr_struct_Closure____ref ( RvalueRef ::bind ( f ) , LvalueRef ::bind ( v ) , ) ;
return ;
;
}
        }
        std___cpp2rust_visitor_void__0_::visit_1_class__lambda_at_script_interpreter_cpp_38_9__const_double_ref ( RvalueRef ::bind ( f ) , LvalueRef ::bind (  (get_166 ( LvalueRef ::bind ( v ) , ) ).as_ptr() as *const f64   ) , ) ;
        return;
    }
    pub unsafe fn visit_from_2_2_class__lambda_at_script_interpreter_cpp_38_9__const_class_std_variant_struct_std_monostate__double__class_std_basic_string_char___class_std_shared_ptr_struct_Closure____ref(
        f: RvalueRef<FnPtr<Generic>>,
        v: LvalueRef<
            Const<
                std_variant_std_monostate__double__std_basic_string_char___std_shared_ptr_Closure__,
            >,
        >,
    ) {
        let f = f.as_ptr() as *mut FnPtr<Generic>;
        let v =  v.as_ptr() as *const std_variant_std_monostate__double__std_basic_string_char___std_shared_ptr_Closure__  ;
        {
            if   ( std_variant_std_monostate__double__std_basic_string_char___std_shared_ptr_Closure__::index ( LvalueRef::bind(&raw const ( * v ) ) , ) ) != (   2_u64 as usize   )   { std___cpp2rust_visitor_void__1_::visit_from_2_3_class__lambda_at_script_interpreter_cpp_38_9__const_class_std_variant_struct_std_monostate__double__class_std_basic_string_char___class_std_shared_ptr_struct_Closure____ref ( RvalueRef ::bind ( f ) , LvalueRef ::bind ( v ) , ) ;
return ;
;
}
        }
        std___cpp2rust_visitor_void__0_::visit_1_class__lambda_at_script_interpreter_cpp_38_9__const_class_std_basic_string_char__ref ( RvalueRef ::bind ( f ) , LvalueRef ::bind (  (get_165 ( LvalueRef ::bind ( v ) , ) ).as_ptr() as *const Vec<libc::c_char>   ) , ) ;
        return;
    }
    pub unsafe fn visit_from_2_3_class__lambda_at_script_interpreter_cpp_38_9__const_class_std_variant_struct_std_monostate__double__class_std_basic_string_char___class_std_shared_ptr_struct_Closure____ref(
        f: RvalueRef<FnPtr<Generic>>,
        v: LvalueRef<
            Const<
                std_variant_std_monostate__double__std_basic_string_char___std_shared_ptr_Closure__,
            >,
        >,
    ) {
        let f = f.as_ptr() as *mut FnPtr<Generic>;
        let v =  v.as_ptr() as *const std_variant_std_monostate__double__std_basic_string_char___std_shared_ptr_Closure__  ;
        {}
        std___cpp2rust_visitor_void__0_::visit_1_class__lambda_at_script_interpreter_cpp_38_9__const_class_std_shared_ptr_struct_Closure__ref ( RvalueRef ::bind ( f ) , LvalueRef ::bind (  (get_164 ( LvalueRef ::bind ( v ) , ) ).as_ptr() as *const std_shared_ptr_Closure_   ) , ) ;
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
    pub unsafe fn visit_1_class__lambda_at_script_interpreter_cpp_38_9__const_class_std_shared_ptr_struct_Closure__ref(
        f: RvalueRef<FnPtr<Generic>>,
        args: LvalueRef<Const<std_shared_ptr_Closure_>>,
    ) {
        let f = f.as_ptr() as *mut FnPtr<Generic>;
        let args = args.as_ptr() as *const std_shared_ptr_Closure_;
        {
            __invoke_5(RvalueRef::bind(f), LvalueRef::bind(args));
        }
    }
    pub unsafe fn visit_1_class__lambda_at_script_interpreter_cpp_38_9__const_class_std_basic_string_char__ref(
        f: RvalueRef<FnPtr<Generic>>,
        args: LvalueRef<Const<Vec<libc::c_char>>>,
    ) {
        let f = f.as_ptr() as *mut FnPtr<Generic>;
        let args = args.as_ptr() as *const Vec<libc::c_char>;
        {
            __invoke_6(RvalueRef::bind(f), LvalueRef::bind(args));
        }
    }
    pub unsafe fn visit_1_class__lambda_at_script_interpreter_cpp_38_9__const_double_ref(
        f: RvalueRef<FnPtr<Generic>>,
        args: LvalueRef<Const<f64>>,
    ) {
        let f = f.as_ptr() as *mut FnPtr<Generic>;
        let args = args.as_ptr() as *const f64;
        {
            __invoke_7(RvalueRef::bind(f), LvalueRef::bind(args));
        }
    }
    pub unsafe fn visit_1_class__lambda_at_script_interpreter_cpp_38_9__const_struct_std_monostate_ref(
        f: RvalueRef<FnPtr<Generic>>,
        args: LvalueRef<Const<std_monostate>>,
    ) {
        let f = f.as_ptr() as *mut FnPtr<Generic>;
        let args = args.as_ptr() as *const std_monostate;
        {
            __invoke_4(RvalueRef::bind(f), LvalueRef::bind(args));
        }
    }
}
pub unsafe fn visit_171(
    f: RvalueRef<FnPtr<Generic>>,
    variants: LvalueRef<
        Const<std_variant_std_monostate__double__std_basic_string_char___std_shared_ptr_Closure__>,
    >,
) {
    let f = f.as_ptr() as *mut FnPtr<Generic>;
    let variants =  variants.as_ptr() as *const std_variant_std_monostate__double__std_basic_string_char___std_shared_ptr_Closure__  ;
    if ( std_variant_std_monostate__double__std_basic_string_char___std_shared_ptr_Closure__::valueless_by_exception ( LvalueRef::bind(&raw const ( * variants ) ) , ) ) || ( false ) { throwing___throw_bad_variant_access_163 ( ) ;
}
    std___cpp2rust_visitor_void__1_::visit_1_class__lambda_at_script_interpreter_cpp_38_9__const_class_std_variant_struct_std_monostate__double__class_std_basic_string_char___class_std_shared_ptr_struct_Closure____ref ( RvalueRef ::bind ( f ) , LvalueRef ::bind ( variants ) , ) ;
    return;
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct Closure {
    pub body: *const Node,
    pub params: CxxVector<Vec<libc::c_char>>,
    pub env: std_shared_ptr_Env_,
}
impl Closure {
    pub unsafe fn constructor_2(this: *mut Self, _a0: LvalueRef<Const<Closure>>) {
        let _a0 = _a0.as_ptr() as *const Closure;
        (&raw mut (*this).body).write((*_a0).body);
        Constructor::construct(
            &raw mut (*this).params,
            ((&(*_a0).params).bind_lvalue_const(),),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).params));
            }
        });
        std_shared_ptr_Env_::constructor_9(&raw mut (*this).env, LvalueRef::bind(&(*_a0).env));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).env));
            }
        });
    }
    pub unsafe fn constructor_3(this: *mut Self, _a0: RvalueRef<Closure>) {
        let _a0 = _a0.as_ptr() as *mut Closure;
        (&raw mut (*this).body).write((*_a0).body);
        Constructor::construct(
            &raw mut (*this).params,
            ((&mut (*_a0).params).bind_rvalue(),),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).params));
            }
        });
        std_shared_ptr_Env_::constructor_11(&raw mut (*this).env, RvalueRef::bind(&mut (*_a0).env));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).env));
            }
        });
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).body).write(std::ptr::null());
        Constructor::construct(&raw mut (*this).params, ());
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).params));
            }
        });
        (&raw mut (*this).env).write(<std_shared_ptr_Env_>::default());
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).env));
            }
        });
    }
}
pub unsafe fn operator_shl_172(
    o: LvalueRef<Stream>,
    x: LvalueRef<Const<Value_>>,
) -> LvalueRef<Stream> {
    let o = o.as_ptr() as *mut Stream;
    let x = x.as_ptr() as *const Value_;
    {
        temporary!(__tmp_26: FnPtr<Generic> = ZeroInitialization::zero_init());
        {
            temporary!(
                __tmp_26 = lambda!(
                    Generic,
                    {
                        let o: *mut Stream = o;
                    },
                    |a: LvalueRef<Const<std_monostate>>| {
                        let a = a.as_ptr() as *const std_monostate;
                        {
                            {
                                (*o).put_c_str((c"nil".as_ptr()) as *const libc::c_char);
                            };
                        }
                    },
                    |a: LvalueRef<Const<std_shared_ptr_Closure_>>| {
                        let a = a.as_ptr() as *const std_shared_ptr_Closure_;
                        {
                            {
                                match ({
                                    (*o).put_c_str((c"fn/".as_ptr()) as *const libc::c_char);
                                    &raw mut (*o)
                                } as *mut Stream,)
                                {
                                    (__tmp_27,) => {
                                        (*__tmp_27).put(
                                            (((*std_shared_ptr_Closure_::operator_arrow(
                                                LvalueRef::bind(&raw const (*a)),
                                            ))
                                            .params)
                                                .size())
                                                as u64,
                                        );
                                    }
                                };
                            }
                        }
                    },
                    |a: LvalueRef<Const<Vec<libc::c_char>>>| {
                        let a = a.as_ptr() as *const Vec<libc::c_char>;
                        {
                            {
                                {
                                    (*o).put_str(&string_bytes(&(*a)));
                                };
                            }
                        }
                    },
                    |a: LvalueRef<Const<f64>>| {
                        let a = a.as_ptr() as *const f64;
                        {
                            {
                                {
                                    (*o).put(*a);
                                };
                            }
                        }
                    }
                )
            );
            visit_171(RvalueRef::bind(&mut __tmp_26), LvalueRef::bind(&(*x).v))
        }
    };
    return LvalueRef::bind(o);
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct Value_ {
    pub v: std_variant_std_monostate__double__std_basic_string_char___std_shared_ptr_Closure__,
}
impl Value_ {
    pub unsafe fn constructor_1(this: *mut Self) {
        std_variant_std_monostate__double__std_basic_string_char___std_shared_ptr_Closure__::construct_1(&raw mut (*this).v) ;
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).v));
            }
        });
    }
    pub unsafe fn constructor_2(this: *mut Self, mut d: f64) {
        std_variant_std_monostate__double__std_basic_string_char___std_shared_ptr_Closure__::constructor_4_2(&raw mut (*this).v, LvalueRef::bind(& mut d )) ;
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).v));
            }
        });
    }
    pub unsafe fn constructor_3(this: *mut Self, s: ParameterObject<Vec<libc::c_char>>) {
        let s = s.as_ptr() as *mut Vec<libc::c_char>;
        std_variant_std_monostate__double__std_basic_string_char___std_shared_ptr_Closure__::constructor_4_3(&raw mut (*this).v, RvalueRef::bind(s )) ;
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).v));
            }
        });
    }
    pub unsafe fn constructor_4(this: *mut Self, c: ParameterObject<std_shared_ptr_Closure_>) {
        let c = c.as_ptr() as *mut std_shared_ptr_Closure_;
        std_variant_std_monostate__double__std_basic_string_char___std_shared_ptr_Closure__::constructor_4_4(&raw mut (*this).v, RvalueRef::bind(c )) ;
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).v));
            }
        });
    }
    pub unsafe fn truthy(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.as_ptr() as *const Value_;
        return ( ! ( holds_alternative_161 ( LvalueRef ::bind ( & ( * this ) . v ) , ) ) ) && ( ! (   ( ! ( get_if_170 (   & ( * this ) . v as *const std_variant_std_monostate__double__std_basic_string_char___std_shared_ptr_Closure__   , ) ).is_null() ) && (   (   * get_if_170 (   & ( * this ) . v as *const std_variant_std_monostate__double__std_basic_string_char___std_shared_ptr_Closure__   , )   ) == ( 0_f64 )   )   ) ) ;
    }
    pub unsafe fn constructor_6(this: *mut Self, _a0: LvalueRef<Const<Value_>>) {
        let _a0 = _a0.as_ptr() as *const Value_;
        std_variant_std_monostate__double__std_basic_string_char___std_shared_ptr_Closure__::constructor_2(&raw mut (*this).v, LvalueRef::bind(& ( * _a0 ) . v )) ;
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).v));
            }
        });
    }
    pub unsafe fn constructor_7(this: *mut Self, _a0: RvalueRef<Value_>) {
        let _a0 = _a0.as_ptr() as *mut Value_;
        std_variant_std_monostate__double__std_basic_string_char___std_shared_ptr_Closure__::constructor_3(&raw mut (*this).v, RvalueRef::bind(& mut ( * _a0 ) . v )) ;
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).v));
            }
        });
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct Env { pub __base : std_enable_shared_from_this_Env_ , pub vars : std_map_std_basic_string_char___Value__std_less_void___std_allocator_std_pair_const_std_basic_string_char___Value___ , pub up : std_shared_ptr_Env_ , }
impl Env {
    pub unsafe fn constructor_1(this: *mut Self, u: ParameterObject<std_shared_ptr_Env_>) {
        let u = u.as_ptr() as *mut std_shared_ptr_Env_;
        (&raw mut (*this).__base).write(<std_enable_shared_from_this_Env_>::default());
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
        std_map_std_basic_string_char___Value__std_less_void___std_allocator_std_pair_const_std_basic_string_char___Value___::constructor_1(&raw mut (*this).vars) ;
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).vars));
            }
        });
        std_shared_ptr_Env_::constructor_11(&raw mut (*this).up, RvalueRef::bind(u));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).up));
            }
        });
    }
    pub unsafe fn at(
        this: LvalueRef<Self>,
        mut n: std_basic_string_view_char__std_char_traits_char__,
    ) -> LvalueRef<Value_> {
        let this = this.as_ptr() as *mut Env;
        {
            let mut e: *mut Env = this;
            'loop_: while !(e).is_null() {
                'for_body: {
                    {
                        let mut it : std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___Value___false_ = std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___Value___std___cpp2rust_key_of_map_std_basic_string_char___Value___std_less_void___std_allocator_std_pair_const_std_basic_string_char___Value____true_::find_66_class_std_basic_string_view_char__struct_std_less_void__struct_std___is_transparent ( LvalueRef::bind(&raw mut ( * e ) . vars . __base ) , LvalueRef ::bind ( & n ) , ) ;
                        if {
                            temporary!(__tmp_28: std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___Value___false_ = ZeroInitialization::zero_init());
                            {
                                let _a: *const std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___Value___false_  = & it ;
                                temporary!(__tmp_28 = std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___Value___std___cpp2rust_key_of_map_std_basic_string_char___Value___std_less_void___std_allocator_std_pair_const_std_basic_string_char___Value____true_::end_21 ( LvalueRef::bind(&raw mut ( * e ) . vars . __base ) , ) );
                                operator_ne_35(LvalueRef::bind(_a), LvalueRef::bind(&mut __tmp_28))
                            }
                        } {
                            return LvalueRef ::bind ( & mut (  * std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___Value___false_ :: operator_arrow ( LvalueRef::bind(&raw const it ) , )   ).1 ) ;
                        }
                    }
                }
                e = std_shared_ptr_Env_::get(LvalueRef::bind(&raw const (*e).up));
            }
        }
        {
            temporary!(__tmp_31: CxxAllocator<libc::c_char> = ZeroInitialization::zero_init());
            temporary!(__tmp_30: Vec<libc::c_char> = ZeroInitialization::zero_init());
            temporary!(__tmp_29: Vec<libc::c_char> = ZeroInitialization::zero_init());
            ::libcc2rs::throw_unsafe(
                {
                    let __p: *mut std_runtime_error =
                        Box::leak(Box::new(<std_runtime_error>::zero_init()));
                    std_runtime_error::constructor_1(
                        __p,
                        LvalueRef::bind(temporary!(
                            __tmp_29 = {
                                let mut __s = ::std::slice::from_raw_parts(
                                    c"undefined ".as_ptr(),
                                    libc::strlen(c"undefined ".as_ptr()),
                                )
                                .to_vec();
                                __s.extend_from_slice(
                                    &(*temporary!(__tmp_30, {
                                        temporary!(__tmp_31 = CxxAllocator::zero_init());
                                        basic_string_construct_173(
                                            &raw mut __tmp_30,
                                            LvalueRef::bind(&n),
                                            LvalueRef::bind(&mut __tmp_31),
                                        )
                                    })),
                                );
                                __s
                            }
                        )),
                    );
                    __p
                },
                "std::runtime_error",
                [
                    ("St13runtime_error", |__p| Box::new(__p)),
                    ("St9exception", |__p| {
                        Box::new(base_ptr!(__p, __base) as *mut std_exception)
                    }),
                ],
            )
        };
        panic!("ub: non-void function does not return a value")
    }
    pub unsafe fn child(this: LvalueRef<Self>, __return: *mut std_shared_ptr_Env_) {
        let this = this.as_ptr() as *mut Env;
        {
            temporary!(__tmp_32: std_shared_ptr_Env_ = ZeroInitialization::zero_init());
            {
                temporary!(
                    __tmp_32,
                    std_enable_shared_from_this_Env_::shared_from_this_1(
                        LvalueRef::bind(&raw mut (*this).__base),
                        &raw mut __tmp_32,
                    )
                );
                make_shared_43(__return, RvalueRef::bind(&mut __tmp_32))
            }
        };
        return;
    }
    pub unsafe fn constructor_3(this: *mut Self, _a0: LvalueRef<Const<Env>>) {
        let _a0 = _a0.as_ptr() as *const Env;
        std_enable_shared_from_this_Env_::constructor_2(
            &raw mut (*this).__base,
            LvalueRef::bind(&(*_a0).__base),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
        std_map_std_basic_string_char___Value__std_less_void___std_allocator_std_pair_const_std_basic_string_char___Value___::constructor_3(&raw mut (*this).vars, LvalueRef::bind(& ( * _a0 ) . vars )) ;
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).vars));
            }
        });
        std_shared_ptr_Env_::constructor_9(&raw mut (*this).up, LvalueRef::bind(&(*_a0).up));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).up));
            }
        });
    }
    pub unsafe fn constructor_4(this: *mut Self, _a0: RvalueRef<Env>) {
        let _a0 = _a0.as_ptr() as *mut Env;
        std_enable_shared_from_this_Env_::constructor_2(
            &raw mut (*this).__base,
            LvalueRef::bind(&mut (*_a0).__base),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
        std_map_std_basic_string_char___Value__std_less_void___std_allocator_std_pair_const_std_basic_string_char___Value___::constructor_4(&raw mut (*this).vars, RvalueRef::bind(& mut ( * _a0 ) . vars )) ;
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).vars));
            }
        });
        std_shared_ptr_Env_::constructor_11(&raw mut (*this).up, RvalueRef::bind(&mut (*_a0).up));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).up));
            }
        });
    }
}
#[repr(C)]
#[derive(TypeTraits, CppRecord, Destructible, Memberwise, MoveAssignable)]
#[virtual_delete]
#[memberwise(copy_assign)]
pub struct Node {
    pub __vptr: VPtr<Node_VTable>,
}
pub struct Node_VTable {
    pub __type: TypeInfo,
    pub __cast: unsafe fn(*mut Node, ::std::any::TypeId) -> *mut (),
    pub __delete: unsafe fn(*mut Node),
    pub __destroy: unsafe fn(*mut Node),
    pub eval: unsafe fn(LvalueRef<Const<Node>>, *mut Value_, LvalueRef<Env>),
}
impl Node {
    const __VTABLE_0: Node_VTable = Node_VTable {
        __type: TypeInfo::of::<Node>(c"4Node"),
        __cast: |__this, __type| unsafe {
            let __p = __this;
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |_| pure_virtual_call(),
        __destroy: |_| pure_virtual_call(),
        eval: |__this, __a0, __a1| pure_virtual_call(),
    };
    pub unsafe fn eval_virtual(
        this: LvalueRef<Const<Node>>,
        __a0: *mut Value_,
        __a1: LvalueRef<Env>,
    ) {
        let __f = (*(this.as_ptr() as *const Node)).__vptr.get().eval;
        __f(this, __a0, __a1)
    }
}
impl Node {
    unsafe fn delete_virtual(__p: *mut Node) {
        let __p = __p as *mut Node;
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl Node {
    unsafe fn destroy_virtual(this: LvalueRef<Node>) {
        let __p = this.as_ptr() as *mut Node;
        let __p = __p as *mut Node;
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl Node {
    pub unsafe fn constructor_2(this: *mut Self, _a0: LvalueRef<Const<Node>>) {
        let _a0 = _a0.as_ptr() as *const Node;
        (&raw mut (*this).__vptr).write(VPtr::new(&Node::__VTABLE_0));
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).__vptr).write(VPtr::new(&Node::__VTABLE_0));
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[virtual_delete]
#[memberwise(copy_assign, move_assign)]
pub struct Num {
    pub __base: Node,
    pub d: f64,
}
impl Num {
    const __VTABLE_0: Node_VTable = Node_VTable {
        __type: TypeInfo::of::<Num>(c"3Num"),
        __cast: |__this, __type| unsafe {
            let __p = derived_ptr!(__this, Num, __base) as *mut Num;
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<Num>() {
                return __p.cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |__this| unsafe {
            let __p = derived_ptr!(__this, Num, __base) as *mut Num;
            ::std::mem::drop(Box::from_raw(__p));
        },
        __destroy: |__this| unsafe {
            let __p = derived_ptr!(__this, Num, __base) as *mut Num;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        eval: |__this, __a0, __a1| unsafe {
            Num::eval(
                LvalueRef::bind(
                    derived_ptr!(__this.as_ptr() as *const Node, Num, __base) as *const Num
                ),
                __a0,
                __a1,
            )
        },
    };
    pub unsafe fn eval_virtual(
        this: LvalueRef<Const<Num>>,
        __a0: *mut Value_,
        __a1: LvalueRef<Env>,
    ) {
        Node::eval_virtual(
            LvalueRef::bind(base_ptr!(this.as_ptr() as *const Num, __base) as *const Node),
            __a0,
            __a1,
        )
    }
}
impl Num {
    unsafe fn delete_virtual(__p: *mut Num) {
        let __p = base_ptr!(__p, __base) as *mut Node;
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl Num {
    unsafe fn destroy_virtual(this: LvalueRef<Num>) {
        let __p = this.as_ptr() as *mut Num;
        let __p = base_ptr!(__p, __base) as *mut Node;
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl Num {
    pub unsafe fn constructor_1(this: *mut Self, mut d: f64) {
        Node::constructor_1(&raw mut (*this).__base);
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&Num::__VTABLE_0));
        (&raw mut (*this).d).write(d);
    }
    pub unsafe fn eval(this: LvalueRef<Const<Self>>, __return: *mut Value_, _a0: LvalueRef<Env>) {
        let this = this.as_ptr() as *const Num;
        let _a0 = _a0.as_ptr() as *mut Env;
        Value_::constructor_2(__return, (*this).d);
        return;
    }
    pub unsafe fn constructor_3(this: *mut Self, _a0: LvalueRef<Const<Num>>) {
        let _a0 = _a0.as_ptr() as *const Num;
        Node::constructor_2(&raw mut (*this).__base, LvalueRef::bind(&(*_a0).__base));
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&Num::__VTABLE_0));
        (&raw mut (*this).d).write((*_a0).d);
    }
    pub unsafe fn constructor_4(this: *mut Self, _a0: RvalueRef<Num>) {
        let _a0 = _a0.as_ptr() as *mut Num;
        Node::constructor_2(&raw mut (*this).__base, LvalueRef::bind(&mut (*_a0).__base));
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&Num::__VTABLE_0));
        (&raw mut (*this).d).write((*_a0).d);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[virtual_delete]
#[memberwise(copy_assign, move_assign)]
pub struct Str {
    pub __base: Node,
    pub s: Vec<libc::c_char>,
}
impl Str {
    const __VTABLE_0: Node_VTable = Node_VTable {
        __type: TypeInfo::of::<Str>(c"3Str"),
        __cast: |__this, __type| unsafe {
            let __p = derived_ptr!(__this, Str, __base) as *mut Str;
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<Str>() {
                return __p.cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |__this| unsafe {
            let __p = derived_ptr!(__this, Str, __base) as *mut Str;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
            ::std::mem::drop(Box::from_raw(__p));
        },
        __destroy: |__this| unsafe {
            let __p = derived_ptr!(__this, Str, __base) as *mut Str;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        eval: |__this, __a0, __a1| unsafe {
            Str::eval(
                LvalueRef::bind(
                    derived_ptr!(__this.as_ptr() as *const Node, Str, __base) as *const Str
                ),
                __a0,
                __a1,
            )
        },
    };
    pub unsafe fn eval_virtual(
        this: LvalueRef<Const<Str>>,
        __a0: *mut Value_,
        __a1: LvalueRef<Env>,
    ) {
        Node::eval_virtual(
            LvalueRef::bind(base_ptr!(this.as_ptr() as *const Str, __base) as *const Node),
            __a0,
            __a1,
        )
    }
}
impl Str {
    unsafe fn delete_virtual(__p: *mut Str) {
        let __p = base_ptr!(__p, __base) as *mut Node;
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl Str {
    unsafe fn destroy_virtual(this: LvalueRef<Str>) {
        let __p = this.as_ptr() as *mut Str;
        let __p = base_ptr!(__p, __base) as *mut Node;
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl Str {
    pub unsafe fn constructor_1(this: *mut Self, s: ParameterObject<Vec<libc::c_char>>) {
        let s = s.as_ptr() as *mut Vec<libc::c_char>;
        Node::constructor_1(&raw mut (*this).__base);
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&Str::__VTABLE_0));
        (&raw mut (*this).s).write(std::mem::replace(&mut (*s), vec![0]));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).s));
            }
        });
    }
    pub unsafe fn eval(this: LvalueRef<Const<Self>>, __return: *mut Value_, _a0: LvalueRef<Env>) {
        let this = this.as_ptr() as *const Str;
        let _a0 = _a0.as_ptr() as *mut Env;
        {
            temporary!(__tmp_33: Vec<libc::c_char> = ZeroInitialization::zero_init());
            Value_::constructor_3(
                __return,
                ParameterObject::bind(temporary!(__tmp_33 = ((*this).s).clone())),
            )
        };
        return;
    }
    pub unsafe fn constructor_3(this: *mut Self, _a0: LvalueRef<Const<Str>>) {
        let _a0 = _a0.as_ptr() as *const Str;
        Node::constructor_2(&raw mut (*this).__base, LvalueRef::bind(&(*_a0).__base));
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&Str::__VTABLE_0));
        (&raw mut (*this).s).write(((*_a0).s).clone());
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).s));
            }
        });
    }
    pub unsafe fn constructor_4(this: *mut Self, _a0: RvalueRef<Str>) {
        let _a0 = _a0.as_ptr() as *mut Str;
        Node::constructor_2(&raw mut (*this).__base, LvalueRef::bind(&mut (*_a0).__base));
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&Str::__VTABLE_0));
        (&raw mut (*this).s).write(std::mem::replace(&mut (*_a0).s, vec![0]));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).s));
            }
        });
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[virtual_delete]
#[memberwise(copy_assign, move_assign)]
pub struct Var {
    pub __base: Node,
    pub n: Vec<libc::c_char>,
}
impl Var {
    const __VTABLE_0: Node_VTable = Node_VTable {
        __type: TypeInfo::of::<Var>(c"3Var"),
        __cast: |__this, __type| unsafe {
            let __p = derived_ptr!(__this, Var, __base) as *mut Var;
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<Var>() {
                return __p.cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |__this| unsafe {
            let __p = derived_ptr!(__this, Var, __base) as *mut Var;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
            ::std::mem::drop(Box::from_raw(__p));
        },
        __destroy: |__this| unsafe {
            let __p = derived_ptr!(__this, Var, __base) as *mut Var;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        eval: |__this, __a0, __a1| unsafe {
            Var::eval(
                LvalueRef::bind(
                    derived_ptr!(__this.as_ptr() as *const Node, Var, __base) as *const Var
                ),
                __a0,
                __a1,
            )
        },
    };
    pub unsafe fn eval_virtual(
        this: LvalueRef<Const<Var>>,
        __a0: *mut Value_,
        __a1: LvalueRef<Env>,
    ) {
        Node::eval_virtual(
            LvalueRef::bind(base_ptr!(this.as_ptr() as *const Var, __base) as *const Node),
            __a0,
            __a1,
        )
    }
}
impl Var {
    unsafe fn delete_virtual(__p: *mut Var) {
        let __p = base_ptr!(__p, __base) as *mut Node;
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl Var {
    unsafe fn destroy_virtual(this: LvalueRef<Var>) {
        let __p = this.as_ptr() as *mut Var;
        let __p = base_ptr!(__p, __base) as *mut Node;
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl Var {
    pub unsafe fn constructor_1(this: *mut Self, n: ParameterObject<Vec<libc::c_char>>) {
        let n = n.as_ptr() as *mut Vec<libc::c_char>;
        Node::constructor_1(&raw mut (*this).__base);
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&Var::__VTABLE_0));
        (&raw mut (*this).n).write(std::mem::replace(&mut (*n), vec![0]));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).n));
            }
        });
    }
    pub unsafe fn eval(this: LvalueRef<Const<Self>>, __return: *mut Value_, e: LvalueRef<Env>) {
        let this = this.as_ptr() as *const Var;
        let e = e.as_ptr() as *mut Env;
        Value_::constructor_6(
            __return,
            LvalueRef::bind(
                (Env::at(
                    LvalueRef::bind(&raw mut (*e)),
                    basic_string_convert_26(LvalueRef::bind(&(*this).n)),
                ))
                .as_ptr() as *mut Value_,
            ),
        );
        return;
    }
    pub unsafe fn constructor_3(this: *mut Self, _a0: LvalueRef<Const<Var>>) {
        let _a0 = _a0.as_ptr() as *const Var;
        Node::constructor_2(&raw mut (*this).__base, LvalueRef::bind(&(*_a0).__base));
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&Var::__VTABLE_0));
        (&raw mut (*this).n).write(((*_a0).n).clone());
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).n));
            }
        });
    }
    pub unsafe fn constructor_4(this: *mut Self, _a0: RvalueRef<Var>) {
        let _a0 = _a0.as_ptr() as *mut Var;
        Node::constructor_2(&raw mut (*this).__base, LvalueRef::bind(&mut (*_a0).__base));
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&Var::__VTABLE_0));
        (&raw mut (*this).n).write(std::mem::replace(&mut (*_a0).n, vec![0]));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).n));
            }
        });
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[virtual_delete]
#[memberwise(move_assign)]
pub struct List {
    pub __base: Node,
    pub c: CxxVector<std_unique_ptr_Node__std_default_delete_Node__>,
}
impl List {
    const __VTABLE_0: Node_VTable = Node_VTable {
        __type: TypeInfo::of::<List>(c"4List"),
        __cast: |__this, __type| unsafe {
            let __p = derived_ptr!(__this, List, __base) as *mut List;
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<List>() {
                return __p.cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |__this| unsafe {
            let __p = derived_ptr!(__this, List, __base) as *mut List;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
            ::std::mem::drop(Box::from_raw(__p));
        },
        __destroy: |__this| unsafe {
            let __p = derived_ptr!(__this, List, __base) as *mut List;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        eval: |__this, __a0, __a1| unsafe {
            List::eval(
                LvalueRef::bind(
                    derived_ptr!(__this.as_ptr() as *const Node, List, __base) as *const List
                ),
                __a0,
                __a1,
            )
        },
    };
    pub unsafe fn eval_virtual(
        this: LvalueRef<Const<List>>,
        __a0: *mut Value_,
        __a1: LvalueRef<Env>,
    ) {
        Node::eval_virtual(
            LvalueRef::bind(base_ptr!(this.as_ptr() as *const List, __base) as *const Node),
            __a0,
            __a1,
        )
    }
}
impl List {
    unsafe fn delete_virtual(__p: *mut List) {
        let __p = base_ptr!(__p, __base) as *mut Node;
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl List {
    unsafe fn destroy_virtual(this: LvalueRef<List>) {
        let __p = this.as_ptr() as *mut List;
        let __p = base_ptr!(__p, __base) as *mut Node;
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl List {
    pub unsafe fn constructor_3(this: *mut Self, _a0: RvalueRef<List>) {
        let _a0 = _a0.as_ptr() as *mut List;
        Node::constructor_2(&raw mut (*this).__base, LvalueRef::bind(&mut (*_a0).__base));
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&List::__VTABLE_0));
        Constructor::construct(&raw mut (*this).c, ((&mut (*_a0).c).bind_rvalue(),));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).c));
            }
        });
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        Node::constructor_1(&raw mut (*this).__base);
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&List::__VTABLE_0));
        Constructor::construct(&raw mut (*this).c, ());
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).c));
            }
        });
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct Parser {
    pub s: std_basic_string_view_char__std_char_traits_char__,
}
impl Parser {
    pub unsafe fn ws(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut Parser;
        'loop_: while (!(std_basic_string_view_char__std_char_traits_char__::empty(
            LvalueRef::bind(&raw const (*this).s),
        )))
            && ((((*((std_basic_string_view_char__std_char_traits_char__::operator_index(
                LvalueRef::bind(&raw const (*this).s),
                0_usize,
            ))
            .as_ptr() as *const libc::c_char)) as i32)
                == ((' ' as libc::c_char) as i32))
                || (((*((std_basic_string_view_char__std_char_traits_char__::operator_index(
                    LvalueRef::bind(&raw const (*this).s),
                    0_usize,
                ))
                .as_ptr() as *const libc::c_char)) as i32)
                    == (('\n' as libc::c_char) as i32)))
        {
            std_basic_string_view_char__std_char_traits_char__::remove_prefix(
                LvalueRef::bind(&raw mut (*this).s),
                1_usize,
            );
        }
    }
    pub unsafe fn parse(
        this: LvalueRef<Self>,
        __return: *mut std_unique_ptr_Node__std_default_delete_Node__,
    ) {
        let this = this.as_ptr() as *mut Parser;
        Parser::ws(LvalueRef::bind(this));
        if std_basic_string_view_char__std_char_traits_char__::empty(LvalueRef::bind(
            &raw const (*this).s,
        )) {
            ::libcc2rs::throw_unsafe(
                {
                    let __p: *mut std_runtime_error =
                        Box::leak(Box::new(<std_runtime_error>::zero_init()));
                    std_runtime_error::constructor_2(__p, c"eof".as_ptr());
                    __p
                },
                "std::runtime_error",
                [
                    ("St13runtime_error", |__p| Box::new(__p)),
                    ("St9exception", |__p| {
                        Box::new(base_ptr!(__p, __base) as *mut std_exception)
                    }),
                ],
            );
        }
        if ((*((std_basic_string_view_char__std_char_traits_char__::operator_index(
            LvalueRef::bind(&raw const (*this).s),
            0_usize,
        ))
        .as_ptr() as *const libc::c_char)) as i32)
            == (('(' as libc::c_char) as i32)
        {
            std_basic_string_view_char__std_char_traits_char__::remove_prefix(
                LvalueRef::bind(&raw mut (*this).s),
                1_usize,
            );
            object!(l, std_unique_ptr_List__std_default_delete_List__, |l| {
                make_unique_38(l)
            });
            Parser::ws(LvalueRef::bind(this));
            'loop_: while (!(std_basic_string_view_char__std_char_traits_char__::empty(
                LvalueRef::bind(&raw const (*this).s),
            )))
                && (((*((std_basic_string_view_char__std_char_traits_char__::operator_index(
                    LvalueRef::bind(&raw const (*this).s),
                    0_usize,
                ))
                .as_ptr() as *const libc::c_char)) as i32)
                    != ((')' as libc::c_char) as i32))
            {
                'for_body: {
                    {
                        temporary!(__tmp_34: std_unique_ptr_Node__std_default_delete_Node__ = ZeroInitialization::zero_init());
                        CxxVector::push_back((& mut ( * std_unique_ptr_List__std_default_delete_List__ :: operator_arrow ( LvalueRef::bind(&raw const l ) , ) ) . c ).bind_lvalue(), (temporary!(__tmp_34, Parser::parse ( LvalueRef::bind(this ) , &raw mut __tmp_34 , ) )).bind_rvalue())
                    };
                }
                Parser::ws(LvalueRef::bind(this));
            }
            if std_basic_string_view_char__std_char_traits_char__::empty(LvalueRef::bind(
                &raw const (*this).s,
            )) {
                ::libcc2rs::throw_unsafe(
                    {
                        let __p: *mut std_runtime_error =
                            Box::leak(Box::new(<std_runtime_error>::zero_init()));
                        std_runtime_error::constructor_2(__p, c"unclosed".as_ptr());
                        __p
                    },
                    "std::runtime_error",
                    [
                        ("St13runtime_error", |__p| Box::new(__p)),
                        ("St9exception", |__p| {
                            Box::new(base_ptr!(__p, __base) as *mut std_exception)
                        }),
                    ],
                );
            }
            std_basic_string_view_char__std_char_traits_char__::remove_prefix(
                LvalueRef::bind(&raw mut (*this).s),
                1_usize,
            );
            std_unique_ptr_Node__std_default_delete_Node__::constructor_7_1(
                __return,
                RvalueRef::bind(&mut l),
            );
            return;
        }
        if ((*((std_basic_string_view_char__std_char_traits_char__::operator_index(
            LvalueRef::bind(&raw const (*this).s),
            0_usize,
        ))
        .as_ptr() as *const libc::c_char)) as i32)
            == (('\"' as libc::c_char) as i32)
        {
            let mut e: usize = std_basic_string_view_char__std_char_traits_char__::find_44(
                LvalueRef::bind(&raw const (*this).s),
                '\"' as libc::c_char,
                1_usize,
            );
            object!(r, std_unique_ptr_Str__std_default_delete_Str__, |r| {
                temporary!(__tmp_36: std_basic_string_view_char__std_char_traits_char__ = ZeroInitialization::zero_init());
                temporary!(__tmp_37: CxxAllocator<libc::c_char> = ZeroInitialization::zero_init());
                temporary!(__tmp_35: Vec<libc::c_char> = ZeroInitialization::zero_init());
                {
                    temporary!(__tmp_35, {
                        temporary!(
                            __tmp_36 = std_basic_string_view_char__std_char_traits_char__::substr(
                                LvalueRef::bind(&raw const (*this).s),
                                1_usize,
                                (e).wrapping_sub(1_usize),
                            )
                        );
                        temporary!(__tmp_37 = CxxAllocator::zero_init());
                        basic_string_construct_173(
                            &raw mut __tmp_35,
                            LvalueRef::bind(&mut __tmp_36),
                            LvalueRef::bind(&mut __tmp_37),
                        )
                    });
                    make_unique_39(r, RvalueRef::bind(&mut __tmp_35))
                }
            });
            std_basic_string_view_char__std_char_traits_char__::remove_prefix(
                LvalueRef::bind(&raw mut (*this).s),
                (e).wrapping_add(1_usize),
            );
            std_unique_ptr_Node__std_default_delete_Node__::constructor_7_2(
                __return,
                RvalueRef::bind(&mut r),
            );
            return;
        }
        let mut e: usize = std_basic_string_view_char__std_char_traits_char__::find_first_of_54(
            LvalueRef::bind(&raw const (*this).s),
            c" ()\n".as_ptr(),
            0_usize,
        );
        object!(t, Vec<libc::c_char>, |t| {
            temporary!(__tmp_38: std_basic_string_view_char__std_char_traits_char__ = ZeroInitialization::zero_init());
            temporary!(__tmp_39: CxxAllocator<libc::c_char> = ZeroInitialization::zero_init());
            {
                temporary!(
                    __tmp_38 = std_basic_string_view_char__std_char_traits_char__::substr(
                        LvalueRef::bind(&raw const (*this).s),
                        0_usize,
                        e,
                    )
                );
                temporary!(__tmp_39 = CxxAllocator::zero_init());
                basic_string_construct_173(
                    t,
                    LvalueRef::bind(&mut __tmp_38),
                    LvalueRef::bind(&mut __tmp_39),
                )
            }
        });
        std_basic_string_view_char__std_char_traits_char__::remove_prefix(
            LvalueRef::bind(&raw mut (*this).s),
            (t).len() - 1,
        );
        let mut end: *mut libc::c_char = std::ptr::null_mut();
        let mut d: f64 = libc::strtod((t).as_ptr(), &mut end as *mut *mut libc::c_char);
        if ((*end) as i32) == (0) {
            {
                temporary!(__tmp_40: std_unique_ptr_Num__std_default_delete_Num__ = ZeroInitialization::zero_init());
                std_unique_ptr_Node__std_default_delete_Node__::constructor_7_3(
                    __return,
                    RvalueRef::bind(temporary!(
                        __tmp_40,
                        make_unique_40(&raw mut __tmp_40, LvalueRef::bind(&mut d),)
                    )),
                )
            };
            return;
        }
        {
            temporary!(__tmp_41: std_unique_ptr_Var__std_default_delete_Var__ = ZeroInitialization::zero_init());
            std_unique_ptr_Node__std_default_delete_Node__::constructor_7_4(
                __return,
                RvalueRef::bind(temporary!(
                    __tmp_41,
                    make_unique_41(&raw mut __tmp_41, RvalueRef::bind(&mut t),)
                )),
            )
        };
        return;
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
}
impl Default for Parser {
    fn default() -> Self {
        unsafe {
            Parser {
                s: <std_basic_string_view_char__std_char_traits_char__>::default(),
            }
        }
    }
}
pub unsafe fn num_174(v: LvalueRef<Const<Value_>>) -> f64 {
    let v = v.as_ptr() as *const Value_;
    {
        let mut d : *const f64 = get_if_170 (   & ( * v ) . v as *const std_variant_std_monostate__double__std_basic_string_char___std_shared_ptr_Closure__   , ) ;
        if !(d).is_null() {
            return *d;
        }
    }
    ::libcc2rs::throw_unsafe(
        {
            let __p: *mut std_runtime_error = Box::leak(Box::new(<std_runtime_error>::zero_init()));
            std_runtime_error::constructor_2(__p, c"not a number".as_ptr());
            __p
        },
        "std::runtime_error",
        [
            ("St13runtime_error", |__p| Box::new(__p)),
            ("St9exception", |__p| {
                Box::new(base_ptr!(__p, __base) as *mut std_exception)
            }),
        ],
    );
    panic!("ub: non-void function does not return a value")
}
impl List {
    pub unsafe fn eval(this: LvalueRef<Const<Self>>, __return: *mut Value_, e: LvalueRef<Env>) {
        let this = this.as_ptr() as *const List;
        let e = e.as_ptr() as *mut Env;
        if ((*this).c).empty() {
            Value_::constructor_1(__return);
            return;
        }
        {
            let mut v: *const Var = {
                let __p = std_unique_ptr_Node__std_default_delete_Node__::get(LvalueRef::bind(
                    &raw const (*((*this).c).element(0_usize)),
                ));
                if __p.is_null() {
                    std::ptr::null()
                } else {
                    let __p = __p as *mut Node;
                    let __f = (*__p).__vptr.get().__cast;
                    __f(__p, ::std::any::TypeId::of::<Var>()) as *const Var
                }
            };
            if !(v).is_null() {
                let n: *const Vec<libc::c_char> = &(*v).n;
                if (*n) == {
                    std::slice::from_raw_parts(
                        c"def".as_ptr(),
                        (0..)
                            .take_while(|&i| *(c"def".as_ptr()).add(i) != 0)
                            .count()
                            + 1,
                    )
                    .to_vec()
                } {
                    {
                        temporary!(__tmp_42: Value_ = ZeroInitialization::zero_init());
                        Value_::constructor_6(__return, LvalueRef::bind(& ( * ((  { temporary!(__tmp_42, Node::eval_virtual ( LvalueRef::bind(&raw const ( * ( std_unique_ptr_Node__std_default_delete_Node__ :: operator_arrow ( LvalueRef::bind(&raw const ( * ((throwing_vector_at_175 ( LvalueRef ::bind ( & ( * this ) . c ) , 2_usize , ) ).as_ptr() as *const std_unique_ptr_Node__std_default_delete_Node__ ) ) ) , ) ) .cast_const() ) ) , &raw mut __tmp_42 , LvalueRef ::bind ( e ) , ) ); assign!(( * ((std_map_std_basic_string_char___Value__std_less_void___std_allocator_std_pair_const_std_basic_string_char___Value___ :: operator_index_4 ( LvalueRef::bind(&raw mut ( * e ) . vars ) , LvalueRef ::bind ( & ( * ((dynamic_cast_or_throw_176 ( LvalueRef ::bind ( & mut ( * ((std_unique_ptr_Node__std_default_delete_Node__ :: operator_deref ( LvalueRef::bind(&raw const ( * ((throwing_vector_at_175 ( LvalueRef ::bind ( & ( * this ) . c ) , 1_usize , ) ).as_ptr() as *const std_unique_ptr_Node__std_default_delete_Node__ ) ) ) , ) ).as_ptr() as *mut Node ) ) ) , ) ).as_ptr() as *const Var ) ) . n ) , ) ).as_ptr() as *mut Value_ ) )  = RvalueRef(__tmp_42)) }   ).as_ptr() as *mut Value_ ) ) ))
                    };
                    return;
                }
                if (*n) == {
                    std::slice::from_raw_parts(
                        c"if".as_ptr(),
                        (0..).take_while(|&i| *(c"if".as_ptr()).add(i) != 0).count() + 1,
                    )
                    .to_vec()
                } {
                    if {
                        temporary!(__tmp_43: Value_ = ZeroInitialization::zero_init());
                        Value_::truthy ( LvalueRef::bind(& ( * (temporary!(__tmp_43, Node::eval_virtual ( LvalueRef::bind(&raw const ( * ( std_unique_ptr_Node__std_default_delete_Node__ :: operator_arrow ( LvalueRef::bind(&raw const ( * ((throwing_vector_at_175 ( LvalueRef ::bind ( & ( * this ) . c ) , 1_usize , ) ).as_ptr() as *const std_unique_ptr_Node__std_default_delete_Node__ ) ) ) , ) ) .cast_const() ) ) , &raw mut __tmp_43 , LvalueRef ::bind ( e ) , ) ) ) ) ) , )
                    } {
                        Node::eval_virtual ( LvalueRef::bind(&raw const ( * ( std_unique_ptr_Node__std_default_delete_Node__ :: operator_arrow ( LvalueRef::bind(&raw const ( * ((throwing_vector_at_175 ( LvalueRef ::bind ( & ( * this ) . c ) , 2_usize , ) ).as_ptr() as *const std_unique_ptr_Node__std_default_delete_Node__ ) ) ) , ) ) .cast_const() ) ) , __return , LvalueRef ::bind ( e ) , ) ;
                    } else {
                        if (((*this).c).size()) > (3_usize) {
                            Node::eval_virtual ( LvalueRef::bind(&raw const ( * ( std_unique_ptr_Node__std_default_delete_Node__ :: operator_arrow ( LvalueRef::bind(&raw const (*(( * this ) . c ).element( 3_usize  )) ) , ) ) .cast_const() ) ) , __return , LvalueRef ::bind ( e ) , ) ;
                        } else {
                            Value_::constructor_1(__return);
                        };
                    };
                    return;
                }
                if (*n) == {
                    std::slice::from_raw_parts(
                        c"fn".as_ptr(),
                        (0..).take_while(|&i| *(c"fn".as_ptr()).add(i) != 0).count() + 1,
                    )
                    .to_vec()
                } {
                    object!(cl, std_shared_ptr_Closure_, |cl| make_shared_44(cl,));
                    {
                        let __range3: *const CxxVector<
                            std_unique_ptr_Node__std_default_delete_Node__,
                        > = &(*(derived_ptr!(
                            (std_unique_ptr_Node__std_default_delete_Node__::operator_deref(
                                LvalueRef::bind(
                                    &raw const (*((throwing_vector_at_175(
                                        LvalueRef::bind(&(*this).c),
                                        1_usize,
                                    ))
                                    .as_ptr()
                                        as *const std_unique_ptr_Node__std_default_delete_Node__))
                                ),
                            ))
                            .as_ptr() as *mut Node,
                            List,
                            __base
                        ) as *const List))
                            .c;
                        let mut __begin3: RandomAccessIterator<
                            std_unique_ptr_Node__std_default_delete_Node__,
                        > = (*__range3).begin();
                        let mut __end3: RandomAccessIterator<
                            std_unique_ptr_Node__std_default_delete_Node__,
                        > = (*__range3).end();
                        'loop_: for _ in Iterator::new(
                            (&mut __begin3).bind_lvalue(),
                            (&mut __end3).bind_lvalue_const(),
                        ) {
                            let p: *const std_unique_ptr_Node__std_default_delete_Node__ =
                                &(*((Indirection::indirection((&mut __begin3).bind_lvalue_const()))
                                    .as_ptr()
                                    as *const std_unique_ptr_Node__std_default_delete_Node__));
                            CxxVector::push_back((& mut ( * std_shared_ptr_Closure_ :: operator_arrow ( LvalueRef::bind(&raw const cl ) , ) ) . params ).bind_lvalue(), (& ( * ((dynamic_cast_or_throw_176 ( LvalueRef ::bind ( & mut ( * ((std_unique_ptr_Node__std_default_delete_Node__ :: operator_deref ( LvalueRef::bind(&raw const ( * p ) ) , ) ).as_ptr() as *mut Node ) ) ) , ) ).as_ptr() as *const Var ) ) . n ).bind_lvalue_const()) ;
                        }
                    }
                    (*std_shared_ptr_Closure_::operator_arrow(LvalueRef::bind(&raw const cl)))
                        .body =
                        (std_unique_ptr_Node__std_default_delete_Node__::get(LvalueRef::bind(
                            &raw const (*((throwing_vector_at_175(
                                LvalueRef::bind(&(*this).c),
                                2_usize,
                            ))
                            .as_ptr()
                                as *const std_unique_ptr_Node__std_default_delete_Node__)),
                        )))
                        .cast_const();
                    {
                        temporary!(__tmp_44: std_shared_ptr_Env_ = ZeroInitialization::zero_init());
                        {
                            temporary!(
                                __tmp_44,
                                std_enable_shared_from_this_Env_::shared_from_this_1(
                                    LvalueRef::bind(&raw mut (*e).__base),
                                    &raw mut __tmp_44,
                                )
                            );
                            assign!(
                                (*std_shared_ptr_Closure_::operator_arrow(LvalueRef::bind(
                                    &raw const cl
                                ),))
                                .env = RvalueRef(__tmp_44)
                            )
                        }
                    };
                    {
                        temporary!(__tmp_45: std_shared_ptr_Closure_ = ZeroInitialization::zero_init());
                        Value_::constructor_4(
                            __return,
                            ParameterObject::bind(temporary!(
                                __tmp_45,
                                std_shared_ptr_Closure_::constructor_11(
                                    &raw mut __tmp_45,
                                    RvalueRef::bind(&mut cl)
                                )
                            )),
                        )
                    };
                    return;
                }
                if (*n) == {
                    std::slice::from_raw_parts(
                        c"do".as_ptr(),
                        (0..).take_while(|&i| *(c"do".as_ptr()).add(i) != 0).count() + 1,
                    )
                    .to_vec()
                } {
                    let r: *mut Value_ = __return as *mut Value_;
                    Value_::constructor_1(__return);
                    let _returned_r = ::libcc2rs::ReturnGuard::new({
                        let __object = __return;
                        move || {
                            Destructible::destroy(ReferenceBinding::bind_lvalue(__object.add(0)));
                        }
                    });
                    {
                        let mut i: usize = 1_usize;
                        'loop_: while (i) < (((*this).c).size()) {
                            'for_body: {
                                {
                                    temporary!(__tmp_46: Value_ = ZeroInitialization::zero_init());
                                    {
                                        temporary!(__tmp_46, Node::eval_virtual ( LvalueRef::bind(&raw const ( * ( std_unique_ptr_Node__std_default_delete_Node__ :: operator_arrow ( LvalueRef::bind(&raw const (*(( * this ) . c ).element( i  )) ) , ) ) .cast_const() ) ) , &raw mut __tmp_46 , LvalueRef ::bind ( e ) , ) );
                                        assign!((*r) = RvalueRef(__tmp_46))
                                    }
                                };
                            }
                            i.prefix_inc();
                        }
                    }
                    _returned_r.release();
                    return;
                }
                ops_177_guard.init_unsafe(|| unsafe { let __static: Box<std_map_std_basic_string_char___double__ptr__double__double___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___double__ptr__double__double____ > = { let mut __v: Box<std_map_std_basic_string_char___double__ptr__double__double___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___double__ptr__double__double____ > = Box::new(ZeroInitialization::zero_init()); { temporary!(__tmp_48: [ (Vec<libc::c_char>, Option<unsafe fn(f64 ,f64 ,) -> f64 >) ; 5] = ZeroInitialization::zero_init());temporary!(__tmp_47: CxxInitializerList<(Vec<libc::c_char>, Option<unsafe fn(f64 ,f64 ,) -> f64 >)> = ZeroInitialization::zero_init());std_map_std_basic_string_char___double__ptr__double__double___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___double__ptr__double__double____::constructor_11(&raw mut *__v, ParameterObject::bind(temporary!(__tmp_47 = CxxInitializerList::new(  temporary!(__tmp_48 = [ ( std::slice::from_raw_parts( c"+" .as_ptr()  , (0..).take_while(|&i| *(c"+" .as_ptr() ).add(i) != 0).count() + 1).to_vec()  ,  Some ( | mut a : f64 , mut b : f64 , | -> f64 { unsafe { return   ( a ) + ( b )   ;
} } )  ) , ( std::slice::from_raw_parts( c"-" .as_ptr()  , (0..).take_while(|&i| *(c"-" .as_ptr() ).add(i) != 0).count() + 1).to_vec()  ,  Some ( | mut a : f64 , mut b : f64 , | -> f64 { unsafe { return   ( a ) - ( b )   ;
} } )  ) , ( std::slice::from_raw_parts( c"*" .as_ptr()  , (0..).take_while(|&i| *(c"*" .as_ptr() ).add(i) != 0).count() + 1).to_vec()  ,  Some ( | mut a : f64 , mut b : f64 , | -> f64 { unsafe { return   ( a ) * ( b )   ;
} } )  ) , ( std::slice::from_raw_parts( c"<" .as_ptr()  , (0..).take_while(|&i| *(c"<" .as_ptr() ).add(i) != 0).count() + 1).to_vec()  ,  Some ( | mut a : f64 , mut b : f64 , | -> f64 { unsafe { return   (   ( a ) < ( b )   ) as u8 as f64   ;
} } )  ) , ( std::slice::from_raw_parts( c"pow" .as_ptr()  , (0..).take_while(|&i| *(c"pow" .as_ptr() ).add(i) != 0).count() + 1).to_vec()  ,  Some ( | mut a : f64 , mut b : f64 , | -> f64 { unsafe { return (a ).powf( b  ) ;
} } )  ) , ] )  as *const (Vec<libc::c_char>, Option<unsafe fn(f64 ,f64 ,) -> f64 >)   , 5) )) ) } ;
__v } ; libcc2rs::put_static_value(__static); std::cell::LazyCell::force(&*&raw const ops_177); });
                {
                    let mut it : std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___double__ptr__double__double____true_ = std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___double__ptr__double__double____std___cpp2rust_key_of_map_std_basic_string_char___double__ptr__double__double____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___double__ptr__double__double_____true_::find_57 ( LvalueRef::bind(&raw const (*&mut **std::cell::LazyCell::force_mut(&mut *&raw mut ops_177)) . __base ) , LvalueRef ::bind ( n ) , ) ;
                    if {
                        temporary!(__tmp_49: std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___double__ptr__double__double____true_ = ZeroInitialization::zero_init());
                        {
                            let _a: *const std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___double__ptr__double__double____true_  = & it ;
                            temporary!(__tmp_49 = std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___double__ptr__double__double____std___cpp2rust_key_of_map_std_basic_string_char___double__ptr__double__double____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___double__ptr__double__double_____true_::end_22 ( LvalueRef::bind(&raw const (*&mut **std::cell::LazyCell::force_mut(&mut *&raw mut ops_177)) . __base ) , ) );
                            operator_ne_36(LvalueRef::bind(_a), LvalueRef::bind(&mut __tmp_49))
                        }
                    } {
                        let mut r: f64 = {
                            temporary!(__tmp_50: Value_ = ZeroInitialization::zero_init());
                            {
                                temporary!(__tmp_50, Node::eval_virtual ( LvalueRef::bind(&raw const ( * ( std_unique_ptr_Node__std_default_delete_Node__ :: operator_arrow ( LvalueRef::bind(&raw const ( * ((throwing_vector_at_175 ( LvalueRef ::bind ( & ( * this ) . c ) , 1_usize , ) ).as_ptr() as *const std_unique_ptr_Node__std_default_delete_Node__ ) ) ) , ) ) .cast_const() ) ) , &raw mut __tmp_50 , LvalueRef ::bind ( e ) , ) );
                                num_174(LvalueRef::bind(&mut __tmp_50))
                            }
                        };
                        {
                            let mut i: usize = 2_usize;
                            'loop_: while (i) < (((*this).c).size()) {
                                'for_body: {
                                    {
                                        temporary!(__tmp_51: Value_ = ZeroInitialization::zero_init());
                                        r = (   (  * std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___double__ptr__double__double____true_ :: operator_arrow ( LvalueRef::bind(&raw const it ) , )   ).1   ) .unwrap() ( r ,   { temporary!(__tmp_51, Node::eval_virtual ( LvalueRef::bind(&raw const ( * ( std_unique_ptr_Node__std_default_delete_Node__ :: operator_arrow ( LvalueRef::bind(&raw const (*(( * this ) . c ).element( i  )) ) , ) ) .cast_const() ) ) , &raw mut __tmp_51 , LvalueRef ::bind ( e ) , ) ); num_174 ( LvalueRef ::bind ( & mut __tmp_51 ) , ) }   , )
                                    };
                                }
                                i.prefix_inc();
                            }
                        }
                        Value_::constructor_2(__return, r);
                        return;
                    }
                }
                if (*n) == {
                    std::slice::from_raw_parts(
                        c"str".as_ptr(),
                        (0..)
                            .take_while(|&i| *(c"str".as_ptr()).add(i) != 0)
                            .count()
                            + 1,
                    )
                    .to_vec()
                } {
                    let mut o: Stream = Stream::from_bytes(Vec::new(), Stream::OUT);
                    let _dtor_o = DestroyGuard::new(&raw mut o);
                    {
                        let mut i: usize = 1_usize;
                        'loop_: while (i) < (((*this).c).size()) {
                            'for_body: {
                                {
                                    temporary!(__tmp_52: Value_ = ZeroInitialization::zero_init());
                                    {
                                        let _o: *mut Stream = &mut o;
                                        temporary!(__tmp_52, Node::eval_virtual ( LvalueRef::bind(&raw const ( * ( std_unique_ptr_Node__std_default_delete_Node__ :: operator_arrow ( LvalueRef::bind(&raw const (*(( * this ) . c ).element( i  )) ) , ) ) .cast_const() ) ) , &raw mut __tmp_52 , LvalueRef ::bind ( e ) , ) );
                                        operator_shl_172(
                                            LvalueRef::bind(_o),
                                            LvalueRef::bind(&mut __tmp_52),
                                        )
                                    }
                                };
                            }
                            i.prefix_inc();
                        }
                    }
                    {
                        temporary!(__tmp_53: Vec<libc::c_char> = ZeroInitialization::zero_init());
                        Value_::constructor_3(
                            __return,
                            ParameterObject::bind(temporary!(
                                __tmp_53 = bytes_to_string((o).contents().to_vec())
                            )),
                        )
                    };
                    return;
                }
            }
        }
        object!(f, Value_, |f| Node::eval_virtual(
            LvalueRef::bind(
                &raw const (*(std_unique_ptr_Node__std_default_delete_Node__::operator_arrow(
                    LvalueRef::bind(&raw const (*((*this).c).element(0_usize))),
                ))
                .cast_const())
            ),
            f,
            LvalueRef::bind(e),
        ));
        let mut cl : *mut std_shared_ptr_Closure_ = get_if_169 (   & mut f . v as *mut std_variant_std_monostate__double__std_basic_string_char___std_shared_ptr_Closure__   , ) ;
        if !(!(cl).is_null()) {
            ::libcc2rs::throw_unsafe(
                {
                    let __p: *mut std_runtime_error =
                        Box::leak(Box::new(<std_runtime_error>::zero_init()));
                    std_runtime_error::constructor_2(__p, c"not callable".as_ptr());
                    __p
                },
                "std::runtime_error",
                [
                    ("St13runtime_error", |__p| Box::new(__p)),
                    ("St9exception", |__p| {
                        Box::new(base_ptr!(__p, __base) as *mut std_exception)
                    }),
                ],
            );
        }
        object!(env, std_shared_ptr_Env_, |env| Env::child(
            LvalueRef::bind(
                &raw mut (*std_shared_ptr_Env_::operator_arrow(LvalueRef::bind(
                    &raw const (*std_shared_ptr_Closure_::operator_arrow(LvalueRef::bind(
                        &raw const (*cl)
                    ),))
                    .env
                ),))
            ),
            env,
        ));
        {
            let mut i: usize = 0_usize;
            'loop_: while (i)
                < (((*std_shared_ptr_Closure_::operator_arrow(LvalueRef::bind(&raw const (*cl))))
                    .params)
                    .size())
            {
                'for_body: {
                    {
                        temporary!(__tmp_54: Value_ = ZeroInitialization::zero_init());
                        {
                            temporary!(__tmp_54, Node::eval_virtual ( LvalueRef::bind(&raw const ( * ( std_unique_ptr_Node__std_default_delete_Node__ :: operator_arrow ( LvalueRef::bind(&raw const ( * ((throwing_vector_at_175 ( LvalueRef ::bind ( & ( * this ) . c ) , ( i ) . wrapping_add ( 1_usize ) , ) ).as_ptr() as *const std_unique_ptr_Node__std_default_delete_Node__ ) ) ) , ) ) .cast_const() ) ) , &raw mut __tmp_54 , LvalueRef ::bind ( e ) , ) );
                            assign!(( * ((std_map_std_basic_string_char___Value__std_less_void___std_allocator_std_pair_const_std_basic_string_char___Value___ :: operator_index_4 ( LvalueRef::bind(&raw mut ( * std_shared_ptr_Env_ :: operator_arrow ( LvalueRef::bind(&raw const env ) , ) ) . vars ) , LvalueRef ::bind ( & (*(( * std_shared_ptr_Closure_ :: operator_arrow ( LvalueRef::bind(&raw const (   * cl   ) ) , ) ) . params ).element( i  )) ) , ) ).as_ptr() as *mut Value_ ) )  = RvalueRef(__tmp_54))
                        }
                    };
                }
                i.prefix_inc();
            }
        }
        Node::eval_virtual(
            LvalueRef::bind(
                &raw const (*(*std_shared_ptr_Closure_::operator_arrow(LvalueRef::bind(
                    &raw const (*cl),
                )))
                .body),
            ),
            __return,
            LvalueRef::bind(
                &mut (*((std_shared_ptr_Env_::operator_deref(LvalueRef::bind(&raw const env)))
                    .as_ptr() as *mut Env)),
            ),
        );
        return;
    }
}
static mut ops_177 : std::cell::LazyCell < Box<std_map_std_basic_string_char___double__ptr__double__double___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___double__ptr__double__double____ > > = std::cell::LazyCell ::new(|| unsafe { { let __static: Box<std_map_std_basic_string_char___double__ptr__double__double___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___double__ptr__double__double____ > = libcc2rs::take_static_value() ; libcc2rs::register_static_destructor(|| Destructible::destroy(ReferenceBinding::bind_lvalue(&mut **std::cell::LazyCell::force_mut(&mut *&raw mut ops_177)))); __static } } ) ;
static ops_177_guard: libcc2rs::StaticGuard = libcc2rs::StaticGuard::new();
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    object!(g, std_shared_ptr_Env_, |g| make_shared_45(g,));
    object!(
        keep,
        CxxVector<std_unique_ptr_Node__std_default_delete_Node__>,
        |keep| Constructor::construct(keep, ())
    );
    {
        temporary!(__tmp_56: [ *const libc::c_char ; 10] = ZeroInitialization::zero_init());
        temporary!(__tmp_55: CxxInitializerList<*const libc::c_char> = ZeroInitialization::zero_init());
        let __range1: *mut CxxInitializerList<*const libc::c_char> = temporary!(
            __tmp_55 = CxxInitializerList::new(
                temporary!(
                    __tmp_56 = [
                        c"(def fact (fn (n) (if (< n 2) 1 (* n (fact (- n 1))))))".as_ptr(),
                        c"(fact 10)".as_ptr(),
                        c"(do (def add (fn (a) (fn (b) (+ a b)))) ((add 3) 4))".as_ptr(),
                        c"(str \"x=\" (pow 2 10) \" \" fact)".as_ptr(),
                        c"(nope)".as_ptr(),
                        c"(1 2)".as_ptr(),
                        c"(+ 1 \"a\")".as_ptr(),
                        c"(".as_ptr(),
                        c"(if 0 1)".as_ptr(),
                        c"(def)".as_ptr(),
                    ]
                ) as *const *const libc::c_char,
                10
            )
        );
        let mut __begin1: *const *const libc::c_char = (*__range1).begin();
        let mut __end1: *const *const libc::c_char = (*__range1).end();
        'loop_: for _ in Iterator::new(
            (&mut __begin1).bind_lvalue(),
            (&mut __end1).bind_lvalue_const(),
        ) {
            let mut src: *const libc::c_char = *__begin1;
            let mut o: Stream = Stream::from_bytes(Vec::new(), Stream::OUT);
            let _dtor_o = DestroyGuard::new(&raw mut o);
            match ::libcc2rs::catch::<()>(
                &["St12out_of_range", "St8bad_cast", "St13runtime_error"],
                || unsafe {
                    object!(p, Parser, |p| {
                        std_basic_string_view_char__std_char_traits_char__::constructor_4(
                            &raw mut (*p).s,
                            src,
                        );
                    });
                    {
                        temporary!(__tmp_57: std_unique_ptr_Node__std_default_delete_Node__ = ZeroInitialization::zero_init());
                        CxxVector::push_back(
                            (&mut keep).bind_lvalue(),
                            (temporary!(
                                __tmp_57,
                                Parser::parse(LvalueRef::bind(&raw mut p), &raw mut __tmp_57,)
                            ))
                            .bind_rvalue(),
                        )
                    };
                    {
                        temporary!(__tmp_58: Value_ = ZeroInitialization::zero_init());
                        {
                            let _o: *mut Stream = &mut o;
                            temporary!(__tmp_58, Node::eval_virtual ( LvalueRef::bind(&raw const ( * ( std_unique_ptr_Node__std_default_delete_Node__ :: operator_arrow ( LvalueRef::bind(&raw const (*(keep ).back()) ) , ) ) .cast_const() ) ) , &raw mut __tmp_58 , LvalueRef ::bind ( & mut ( * ((std_shared_ptr_Env_ :: operator_deref ( LvalueRef::bind(&raw const g ) , ) ).as_ptr() as *mut Env ) ) ) , ) );
                            operator_shl_172(LvalueRef::bind(_o), LvalueRef::bind(&mut __tmp_58))
                        }
                    };
                    ::libcc2rs::Flow::Next
                },
            ) {
                Ok(::libcc2rs::Flow::Next) => {}
                Err(__caught) => {
                    if let Some(__thrown) =
                        __caught.get::<*mut std_out_of_range>("St12out_of_range")
                    {
                        {
                            (o).put_c_str((c"arity".as_ptr()) as *const libc::c_char);
                        };
                    } else if let Some(__thrown) = __caught.get::<*mut std_bad_cast>("St8bad_cast")
                    {
                        {
                            (o).put_c_str((c"cast".as_ptr()) as *const libc::c_char);
                        };
                    } else if let Some(__thrown) =
                        __caught.get::<*mut std_runtime_error>("St13runtime_error")
                    {
                        let e: *const std_runtime_error = __thrown;
                        match ({
                            (o).put_c_str((c"error: ".as_ptr()) as *const libc::c_char);
                            &raw mut (o)
                        } as *mut Stream,)
                        {
                            (__tmp_59,) => {
                                (*__tmp_59).put_c_str(
                                    (std_runtime_error::what_virtual(LvalueRef::bind(
                                        &raw const (*e),
                                    ))) as *const libc::c_char,
                                );
                            }
                        };
                    } else {
                        unreachable!()
                    }
                }
                _ => unreachable!(),
            };
            {
                temporary!(__tmp_60: Vec<libc::c_char> = ZeroInitialization::zero_init());
                libc::printf(
                    c"%s\n".as_ptr() as *const libc::c_char,
                    (*temporary!(__tmp_60 = bytes_to_string((o).contents().to_vec()))).as_ptr(),
                )
            };
        }
    }
    std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___Value___std___cpp2rust_key_of_map_std_basic_string_char___Value___std_less_void___std_allocator_std_pair_const_std_basic_string_char___Value____true_::clear ( LvalueRef::bind(&raw mut ( * std_shared_ptr_Env_ :: operator_arrow ( LvalueRef::bind(&raw const g ) , ) ) . vars . __base ) , ) ;
    0
}
pub unsafe fn allocator_max_size_178(
    _a0: LvalueRef<Const<CxxAllocator<std_unique_ptr_Node__std_default_delete_Node__>>>,
) -> usize {
    let _a0 = _a0.as_ptr() as *const CxxAllocator<std_unique_ptr_Node__std_default_delete_Node__>;
    return (((-1_i32 as usize) as usize).wrapping_div(2_usize) as u64).wrapping_div(
        ::std::mem::size_of::<std_unique_ptr_Node__std_default_delete_Node__>() as u64,
    ) as usize;
}
pub unsafe fn allocator_max_size_179(
    _a0: LvalueRef<Const<CxxAllocator<Vec<libc::c_char>>>>,
) -> usize {
    let _a0 = _a0.as_ptr() as *const CxxAllocator<Vec<libc::c_char>>;
    return (((-1_i32 as usize) as usize).wrapping_div(2_usize) as u64)
        .wrapping_div(::std::mem::size_of::<Vec<libc::c_char>>() as u64) as usize;
}
pub unsafe fn allocator_construct_180(
    _a0: LvalueRef<CxxAllocator<Vec<libc::c_char>>>,
    mut object: *mut Vec<libc::c_char>,
    args: LvalueRef<Const<Vec<libc::c_char>>>,
) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<Vec<libc::c_char>>;
    let args = args.as_ptr() as *const Vec<libc::c_char>;
    {
        let __p: *mut Vec<libc::c_char> = (object as *mut ::libc::c_void).cast();
        (__p).write((*args).clone());
        __p
    };
}
pub unsafe fn allocator_construct_181(
    _a0: LvalueRef<CxxAllocator<std_unique_ptr_Node__std_default_delete_Node__>>,
    mut object: *mut std_unique_ptr_Node__std_default_delete_Node__,
    args: RvalueRef<std_unique_ptr_Node__std_default_delete_Node__>,
) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<std_unique_ptr_Node__std_default_delete_Node__>;
    let args = args.as_ptr() as *mut std_unique_ptr_Node__std_default_delete_Node__;
    {
        let __p: *mut std_unique_ptr_Node__std_default_delete_Node__ =
            (object as *mut ::libc::c_void).cast();
        std_unique_ptr_Node__std_default_delete_Node__::constructor_6(__p, RvalueRef::bind(args));
        __p
    };
}
pub unsafe fn allocator_construct_182(
    _a0: LvalueRef<CxxAllocator<Vec<libc::c_char>>>,
    mut object: *mut Vec<libc::c_char>,
    args: RvalueRef<Vec<libc::c_char>>,
) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<Vec<libc::c_char>>;
    let args = args.as_ptr() as *mut Vec<libc::c_char>;
    {
        let __p: *mut Vec<libc::c_char> = (object as *mut ::libc::c_void).cast();
        (__p).write(std::mem::replace(&mut (*args), vec![0]));
        __p
    };
}
pub unsafe fn allocator_destroy_183(
    _a0: LvalueRef<CxxAllocator<std_unique_ptr_Node__std_default_delete_Node__>>,
    mut object: *mut std_unique_ptr_Node__std_default_delete_Node__,
) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<std_unique_ptr_Node__std_default_delete_Node__>;
    <std_unique_ptr_Node__std_default_delete_Node__ as Destructible>::destroy(LvalueRef::bind(
        &raw mut (*object),
    ));
}
pub unsafe fn allocator_destroy_184(
    _a0: LvalueRef<CxxAllocator<Vec<libc::c_char>>>,
    mut object: *mut Vec<libc::c_char>,
) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<Vec<libc::c_char>>;
    Destructible::destroy(ReferenceBinding::bind_lvalue(object));
}
pub unsafe fn throwing_allocator_allocate_185(
    self_: LvalueRef<CxxAllocator<std_unique_ptr_Node__std_default_delete_Node__>>,
    mut n: usize,
    mut _a2: *const ::libc::c_void,
) -> *mut std_unique_ptr_Node__std_default_delete_Node__ {
    let self_ = self_.as_ptr() as *mut CxxAllocator<std_unique_ptr_Node__std_default_delete_Node__>;
    if (n)
        > ((9223372036854775807_usize as u64).wrapping_div(::std::mem::size_of::<
            std_unique_ptr_Node__std_default_delete_Node__,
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
            std_unique_ptr_Node__std_default_delete_Node__,
        >() as u64) as usize)
    {
        throwing___throw_bad_alloc_186();
    }
    return <CxxAllocator<std_unique_ptr_Node__std_default_delete_Node__ > as Cpp17Allocator>::allocate((self_ ).bind_lvalue(),  n  ) ;
}
pub unsafe fn throwing_allocator_allocate_187(
    self_: LvalueRef<CxxAllocator<Vec<libc::c_char>>>,
    mut n: usize,
    mut _a2: *const ::libc::c_void,
) -> *mut Vec<libc::c_char> {
    let self_ = self_.as_ptr() as *mut CxxAllocator<Vec<libc::c_char>>;
    if (n)
        > ((9223372036854775807_usize as u64)
            .wrapping_div(::std::mem::size_of::<Vec<libc::c_char>>() as u64) as usize)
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
            .wrapping_div(::std::mem::size_of::<Vec<libc::c_char>>() as u64) as usize)
    {
        throwing___throw_bad_alloc_186();
    }
    return <CxxAllocator<Vec<libc::c_char>> as Cpp17Allocator>::allocate((self_).bind_lvalue(), n);
}
pub unsafe fn dynamic_cast_or_throw_176(object: LvalueRef<Node>) -> LvalueRef<Const<Var>> {
    let object = object.as_ptr() as *mut Node;
    {
        let mut p: *const Var = {
            let __p = object;
            if __p.is_null() {
                std::ptr::null()
            } else {
                let __p = __p as *mut Node;
                let __f = (*__p).__vptr.get().__cast;
                __f(__p, ::std::any::TypeId::of::<Var>()) as *const Var
            }
        };
        if !(p).is_null() {
            return LvalueRef::bind(&(*p));
        }
    }
    throwing___throw_bad_cast_188();
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn throwing___throw_out_of_range_47(mut what: *const libc::c_char) {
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
pub unsafe fn throwing___throw_bad_alloc_186() {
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
pub unsafe fn throwing___throw_bad_cast_188() {
    ::libcc2rs::throw_unsafe(
        {
            let __p: *mut std_bad_cast = Box::leak(Box::new(<std_bad_cast>::zero_init()));
            std_bad_cast::constructor_1(__p);
            __p
        },
        "std::bad_cast",
        [
            ("St8bad_cast", |__p| Box::new(__p)),
            ("St9exception", |__p| {
                Box::new(base_ptr!(__p, __base) as *mut std_exception)
            }),
        ],
    );
}
pub unsafe fn throwing___throw_bad_variant_access_163() {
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
pub unsafe fn allocator_operator_EqualEqual_189(
    _a0: LvalueRef<Const<CxxAllocator<Vec<libc::c_char>>>>,
    _a1: LvalueRef<Const<CxxAllocator<Vec<libc::c_char>>>>,
) -> bool {
    let _a0 = _a0.as_ptr() as *const CxxAllocator<Vec<libc::c_char>>;
    let _a1 = _a1.as_ptr() as *const CxxAllocator<Vec<libc::c_char>>;
    return true;
}
pub unsafe fn allocator_operator_EqualEqual_190(
    _a0: LvalueRef<Const<CxxAllocator<std_unique_ptr_Node__std_default_delete_Node__>>>,
    _a1: LvalueRef<Const<CxxAllocator<std_unique_ptr_Node__std_default_delete_Node__>>>,
) -> bool {
    let _a0 = _a0.as_ptr() as *const CxxAllocator<std_unique_ptr_Node__std_default_delete_Node__>;
    let _a1 = _a1.as_ptr() as *const CxxAllocator<std_unique_ptr_Node__std_default_delete_Node__>;
    return true;
}
pub unsafe fn basic_string_convert_26(
    self_: LvalueRef<Const<Vec<libc::c_char>>>,
) -> std_basic_string_view_char__std_char_traits_char__ {
    let self_ = self_.as_ptr() as *const Vec<libc::c_char>;
    return {
        let mut __v: std_basic_string_view_char__std_char_traits_char__ =
            ZeroInitialization::zero_init();
        std_basic_string_view_char__std_char_traits_char__::constructor_3(
            &raw mut __v,
            (*self_).as_ptr(),
            (*self_).len() - 1,
        );
        __v
    };
}
pub unsafe fn basic_string_construct_173(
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
pub unsafe fn char_traits_eq_49(
    a: LvalueRef<Const<libc::c_char>>,
    b: LvalueRef<Const<libc::c_char>>,
) -> bool {
    let a = a.as_ptr() as *const libc::c_char;
    let b = b.as_ptr() as *const libc::c_char;
    return ((*a) as i32) == ((*b) as i32);
}
pub unsafe fn char_traits_lt_48(
    a: LvalueRef<Const<libc::c_char>>,
    b: LvalueRef<Const<libc::c_char>>,
) -> bool {
    let a = a.as_ptr() as *const libc::c_char;
    let b = b.as_ptr() as *const libc::c_char;
    {
        return (((*a) as u8) as i32) < (((*b) as u8) as i32);
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn throwing_vector_at_175(
    self_: LvalueRef<Const<CxxVector<std_unique_ptr_Node__std_default_delete_Node__>>>,
    mut n: usize,
) -> LvalueRef<Const<std_unique_ptr_Node__std_default_delete_Node__>> {
    let self_ = self_.as_ptr() as *const CxxVector<std_unique_ptr_Node__std_default_delete_Node__>;
    if (n) >= ((*self_).size()) {
        {
            temporary!(__tmp_62: Vec<libc::c_char> = ZeroInitialization::zero_init());
            temporary!(__tmp_63: Vec<libc::c_char> = ZeroInitialization::zero_init());
            temporary!(__tmp_61: Vec<libc::c_char> = ZeroInitialization::zero_init());
            throwing___throw_out_of_range_47(
                (*temporary!(
                    __tmp_61 = {
                        let mut __tmp2 = {
                            let mut __s = {
                                let mut __tmp2 = {
                                    let mut __s = ::std::slice::from_raw_parts(
                                        c"vector::_M_range_check: __n (which is ".as_ptr(),
                                        libc::strlen(
                                            c"vector::_M_range_check: __n (which is ".as_ptr(),
                                        ),
                                    )
                                    .to_vec();
                                    __s.extend_from_slice(
                                        &(*temporary!(
                                            __tmp_62 = u64::format_into(
                                                n as u64,
                                                &mut std::fmt::NumBuffer::new()
                                            )
                                            .bytes()
                                            .map(|__b| __b as libc::c_char)
                                            .chain([0])
                                            .collect::<Vec<_>>()
                                        )),
                                    );
                                    __s
                                };
                                __tmp2.pop();
                                __tmp2.extend_from_slice(::std::slice::from_raw_parts(
                                    c") >= this->size() (which is ".as_ptr(),
                                    (0..)
                                        .position(|i| {
                                            *(c") >= this->size() (which is ".as_ptr()).add(i) == 0
                                        })
                                        .unwrap(),
                                ));
                                __tmp2.push(0);
                                __tmp2
                            };
                            __s.append_chars(
                                (*temporary!(
                                    __tmp_63 = u64::format_into(
                                        ((*self_).size()) as u64,
                                        &mut std::fmt::NumBuffer::new()
                                    )
                                    .bytes()
                                    .map(|__b| __b as libc::c_char)
                                    .chain([0])
                                    .collect::<Vec<_>>()
                                ))
                                .chars(),
                            );
                            __s
                        };
                        __tmp2.pop();
                        __tmp2.extend_from_slice(::std::slice::from_raw_parts(
                            c")".as_ptr(),
                            (0..).position(|i| *(c")".as_ptr()).add(i) == 0).unwrap(),
                        ));
                        __tmp2.push(0);
                        __tmp2
                    }
                ))
                .as_ptr(),
            )
        };
    }
    return LvalueRef::bind(&(*(*self_).element(n)));
}
impl Swappable
    for std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___Value___false_
{
    unsafe fn swap(t: LvalueRef<Self>, u: LvalueRef<Self>) {
        let t = t.as_ptr() as *mut Self;
        let u = u.as_ptr() as *mut Self;
        swap((t).bind_lvalue(), (u).bind_lvalue());
    }
}
impl Indirection<LvalueRef<Const<Self>>>
    for std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___Value___false_
{
    type IndirectionResult = LvalueRef<(Vec<libc::c_char>, Value_)>;
    unsafe fn indirection(a: LvalueRef<Const<Self>>) -> LvalueRef<(Vec<libc::c_char>, Value_)> {
        let a = a.as_ptr() as *const Self;
        LvalueRef::bind(
            &mut (*((Self::operator_deref(LvalueRef::bind(&raw const (*a)))).as_ptr()
                as *mut (Vec<libc::c_char>, Value_))),
        )
    }
}
impl PrefixIncrement<LvalueRef<Self>>
    for std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___Value___false_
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
    for std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___Value___false_
{
    type PostfixIncrementResult = Self;
    unsafe fn postfix_increment(__return: *mut Self, a: LvalueRef<Self>) {
        let a = a.as_ptr() as *mut Self;
        __return.write(Self::operator_post_inc_7(LvalueRef::bind(&raw mut (*a)), 0));
    }
}
impl Swappable for std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___double__ptr__double__double____false_ { unsafe fn swap ( t: LvalueRef<Self >, u: LvalueRef<Self >, ) { let t =  t.as_ptr() as *mut Self  ; let u =  u.as_ptr() as *mut Self  ; swap((t ).bind_lvalue(), (u ).bind_lvalue()) ;
} }
impl Indirection<LvalueRef<Const<Self >>> for std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___double__ptr__double__double____false_ { type IndirectionResult = LvalueRef<(Vec<libc::c_char>, Option<unsafe fn(f64 ,f64 ,) -> f64 >) >; unsafe fn indirection ( a: LvalueRef<Const<Self >>, ) -> LvalueRef<(Vec<libc::c_char>, Option<unsafe fn(f64 ,f64 ,) -> f64 >) > { let a =  a.as_ptr() as *const Self  ; LvalueRef ::bind ( & mut ( * ((Self :: operator_deref ( LvalueRef::bind(&raw const ( * a ) ) , ) ).as_ptr() as *mut (Vec<libc::c_char>, Option<unsafe fn(f64 ,f64 ,) -> f64 >) ) ) ) } }
impl PrefixIncrement<LvalueRef<Self >> for std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___double__ptr__double__double____false_ { type PrefixIncrementResult = LvalueRef<Self >; unsafe fn prefix_increment ( a: LvalueRef<Self >, ) -> LvalueRef<Self > { let a =  a.as_ptr() as *mut Self  ; LvalueRef ::bind ( & mut ( * ((Self :: operator_inc_6 ( LvalueRef::bind(&raw mut ( * a ) ) , ) ).as_ptr() as *mut Self ) ) ) } }
impl PostfixIncrement<LvalueRef<Self >> for std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___double__ptr__double__double____false_ { type PostfixIncrementResult = Self ; unsafe fn postfix_increment ( __return: *mut Self , a: LvalueRef<Self >, ) { let a =  a.as_ptr() as *mut Self  ; __return .write ( Self :: operator_post_inc_7 ( LvalueRef::bind(&raw mut ( * a ) ) , 0 , ) ) ;
} }
impl Constructor<(LvalueRef<Const<Self>>,)> for Value_ {
    unsafe fn construct(__return: *mut Self, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.as_ptr() as *const Self;
        Value_::constructor_6(__return, LvalueRef::bind(args));
    }
}
impl Constructor<(RvalueRef<Self>,)> for Value_ {
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_ptr() as *mut Self;
        Value_::constructor_7(__return, RvalueRef::bind(args));
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)>
    for std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___Value___false_
{
    unsafe fn construct(__return: *mut Self, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.as_ptr() as *const Self;
        __return.write(*args);
    }
}
impl Constructor<(LvalueRef<Const<Self >>,)> for std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___double__ptr__double__double____false_ { unsafe fn construct ( __return: *mut Self , __args: (LvalueRef<Const<Self >>,) ) { let (args,) = __args; let args =  args.as_ptr() as *const Self  ; __return .write (   * args   ) ;
} }
impl Constructor<(RvalueRef<Self>,)> for std_unique_ptr_Node__std_default_delete_Node__ {
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_ptr() as *mut Self;
        std_unique_ptr_Node__std_default_delete_Node__::constructor_6(
            __return,
            RvalueRef::bind(args),
        );
    }
}
impl Constructor<(RvalueRef<Self>,)>
    for std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___Value___false_
{
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_ptr() as *mut Self;
        __return.write(*args);
    }
}
impl Constructor<(RvalueRef<Self >,)> for std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___double__ptr__double__double____false_ { unsafe fn construct ( __return: *mut Self , __args: (RvalueRef<Self >,) ) { let (args,) = __args; let args =  args.as_ptr() as *mut Self  ; __return .write (   * args   ) ;
} }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_is_array_Env_ {
    __empty: EmptyObject,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_is_array_Closure_ {
    __empty: EmptyObject,
}
impl CopyAssignable for std_shared_ptr_const_Env_ {
    unsafe fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        unreachable!("std_shared_ptr_const_Env_::copy_assign is never defined")
    }
}
impl Destructible for std_shared_ptr_const_Env_ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        unreachable!("std_shared_ptr_const_Env_::destroy is never defined")
    }
}
impl MoveAssignable for std_shared_ptr_const_Env_ {
    unsafe fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!("std_shared_ptr_const_Env_::move_assign is never defined")
    }
}
impl MoveAssignable for std_unique_ptr_List__std_default_delete_List__ {
    unsafe fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!("std_unique_ptr_List__std_default_delete_List__::move_assign is never defined")
    }
}
impl MoveAssignable for std_unique_ptr_Node__std_default_delete_Node__ {
    unsafe fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!("std_unique_ptr_Node__std_default_delete_Node__::move_assign is never defined")
    }
}
impl MoveAssignable for std_unique_ptr_Num__std_default_delete_Num__ {
    unsafe fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!("std_unique_ptr_Num__std_default_delete_Num__::move_assign is never defined")
    }
}
impl MoveAssignable for std_unique_ptr_Str__std_default_delete_Str__ {
    unsafe fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!("std_unique_ptr_Str__std_default_delete_Str__::move_assign is never defined")
    }
}
impl MoveAssignable for std_unique_ptr_Var__std_default_delete_Var__ {
    unsafe fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!("std_unique_ptr_Var__std_default_delete_Var__::move_assign is never defined")
    }
}
impl CopyAssignable for std_weak_ptr_Env_ {
    unsafe fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        unreachable!("std_weak_ptr_Env_::copy_assign is never defined")
    }
}
impl MoveAssignable for std_weak_ptr_Env_ {
    unsafe fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!("std_weak_ptr_Env_::move_assign is never defined")
    }
}
impl CopyAssignable for std_weak_ptr_const_Env_ {
    unsafe fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        unreachable!("std_weak_ptr_const_Env_::copy_assign is never defined")
    }
}
impl Destructible for std_weak_ptr_const_Env_ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        unreachable!("std_weak_ptr_const_Env_::destroy is never defined")
    }
}
impl MoveAssignable for std_weak_ptr_const_Env_ {
    unsafe fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!("std_weak_ptr_const_Env_::move_assign is never defined")
    }
}
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const in_place_index_0);
    std::cell::LazyCell::force(&*&raw const in_place_index_1);
    std::cell::LazyCell::force(&*&raw const in_place_index_2);
    std::cell::LazyCell::force(&*&raw const in_place_index_3);
    std::cell::LazyCell::force(&*&raw const npos_46);
    std::cell::LazyCell::force(&*&raw const variant_npos_58);
    std::cell::LazyCell::force(&*&raw const __trivial_59);
    std::cell::LazyCell::force(&*&raw const __copies_64);
    std::cell::LazyCell::force(&*&raw const __moves_69);
    std::cell::LazyCell::force(&*&raw const __copy_assigns_74);
    std::cell::LazyCell::force(&*&raw const __move_assigns_79);
    std::cell::LazyCell::force(&*&raw const variant_size_v_92);
    std::cell::LazyCell::force(&*&raw const __cpp2rust_count_94);
    std::cell::LazyCell::force(&*&raw const __cpp2rust_moves_into_variant_106);
    std::cell::LazyCell::force(&*&raw const __cpp2rust_moves_into_variant_108);
    std::cell::LazyCell::force(&*&raw const __cpp2rust_moves_into_variant_110);
    std::cell::LazyCell::force(&*&raw const __cpp2rust_moves_into_variant_112);
    std::cell::LazyCell::force(&*&raw const __cpp2rust_is_made_first_113);
    std::cell::LazyCell::force(&*&raw const __cpp2rust_is_made_first_117);
    std::cell::LazyCell::force(&*&raw const __cpp2rust_is_made_first_121);
    std::cell::LazyCell::force(&*&raw const __cpp2rust_is_made_first_125);
    std::cell::LazyCell::force(&*&raw const __cpp2rust_is_trivial_alternative_63);
    std::cell::LazyCell::force(&*&raw const __cpp2rust_is_trivial_alternative_62);
    std::cell::LazyCell::force(&*&raw const __cpp2rust_is_trivial_alternative_61);
    std::cell::LazyCell::force(&*&raw const __cpp2rust_is_trivial_alternative_60);
}
