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
pub struct std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____false__ { base_ : std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____false_ , }
impl std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____false__ { }
impl IteratorTraits for std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____false__ { type DifferenceType = i64 ; type ValueType = (i32, Vec<libc::c_char>) ; type Pointer = *mut (i32, Vec<libc::c_char>) ; type Reference = LvalueRef<(i32, Vec<libc::c_char>) >; type IteratorCategory = BidirectionalIteratorTag ; }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____true__ { base_ : std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____true_ , }
impl std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____true__ { }
impl IteratorTraits for std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____true__ { type DifferenceType = i64 ; type ValueType = (i32, Vec<libc::c_char>) ; type Pointer = *const (i32, Vec<libc::c_char>) ; type Reference = LvalueRef<Const<(i32, Vec<libc::c_char>) >>; type IteratorCategory = BidirectionalIteratorTag ; }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_reverse_iterator_std___cpp2rust_list_iterator_int__false__ {
    base_: std___cpp2rust_list_iterator_int__false_,
}
impl std_reverse_iterator_std___cpp2rust_list_iterator_int__false__ {}
impl IteratorTraits for std_reverse_iterator_std___cpp2rust_list_iterator_int__false__ {
    type DifferenceType = i64;
    type ValueType = i32;
    type Pointer = *mut i32;
    type Reference = LvalueRef<i32>;
    type IteratorCategory = BidirectionalIteratorTag;
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_reverse_iterator_std___cpp2rust_list_iterator_int__true__ {
    base_: std___cpp2rust_list_iterator_int__true_,
}
impl std_reverse_iterator_std___cpp2rust_list_iterator_int__true__ {}
impl IteratorTraits for std_reverse_iterator_std___cpp2rust_list_iterator_int__true__ {
    type DifferenceType = i64;
    type ValueType = i32;
    type Pointer = *const i32;
    type Reference = LvalueRef<Const<i32>>;
    type IteratorCategory = BidirectionalIteratorTag;
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_reverse_iterator_std___cpp2rust_deque_iterator_int__false__ {
    base_: std___cpp2rust_deque_iterator_int__false_,
}
impl std_reverse_iterator_std___cpp2rust_deque_iterator_int__false__ {
    pub unsafe fn constructor_2(
        this: *mut Self,
        mut base: std___cpp2rust_deque_iterator_int__false_,
    ) {
        (&raw mut (*this).base_).write(base);
    }
    pub unsafe fn base(this: LvalueRef<Const<Self>>) -> std___cpp2rust_deque_iterator_int__false_ {
        let this =
            this.as_ptr() as *const std_reverse_iterator_std___cpp2rust_deque_iterator_int__false__;
        return (*this).base_;
    }
}
impl IteratorTraits for std_reverse_iterator_std___cpp2rust_deque_iterator_int__false__ {
    type DifferenceType = i64;
    type ValueType = i32;
    type Pointer = *mut i32;
    type Reference = LvalueRef<i32>;
    type IteratorCategory = RandomAccessIteratorTag;
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_reverse_iterator_std___cpp2rust_deque_iterator_int__true__ {
    base_: std___cpp2rust_deque_iterator_int__true_,
}
impl std_reverse_iterator_std___cpp2rust_deque_iterator_int__true__ {
    pub unsafe fn constructor_2(
        this: *mut Self,
        mut base: std___cpp2rust_deque_iterator_int__true_,
    ) {
        (&raw mut (*this).base_).write(base);
    }
    pub unsafe fn base(this: LvalueRef<Const<Self>>) -> std___cpp2rust_deque_iterator_int__true_ {
        let this =
            this.as_ptr() as *const std_reverse_iterator_std___cpp2rust_deque_iterator_int__true__;
        return (*this).base_;
    }
}
impl IteratorTraits for std_reverse_iterator_std___cpp2rust_deque_iterator_int__true__ {
    type DifferenceType = i64;
    type ValueType = i32;
    type Pointer = *const i32;
    type Reference = LvalueRef<Const<i32>>;
    type IteratorCategory = RandomAccessIteratorTag;
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_reverse_iterator_std___cpp2rust_tree_iterator_int__true__ {
    base_: std___cpp2rust_tree_iterator_int__true_,
}
impl std_reverse_iterator_std___cpp2rust_tree_iterator_int__true__ {}
impl IteratorTraits for std_reverse_iterator_std___cpp2rust_tree_iterator_int__true__ {
    type DifferenceType = i64;
    type ValueType = i32;
    type Pointer = *const i32;
    type Reference = LvalueRef<Const<i32>>;
    type IteratorCategory = BidirectionalIteratorTag;
}
pub unsafe fn operator_cmp_0(
    a: LvalueRef<Const<std_reverse_iterator_std___cpp2rust_deque_iterator_int__true__>>,
    b: LvalueRef<Const<std_reverse_iterator_std___cpp2rust_deque_iterator_int__false__>>,
) -> libcc2rs::StrongOrdering {
    let a = a.as_ptr() as *const std_reverse_iterator_std___cpp2rust_deque_iterator_int__true__;
    let b = b.as_ptr() as *const std_reverse_iterator_std___cpp2rust_deque_iterator_int__false__;
    return {
        temporary!(__tmp_0: std___cpp2rust_deque_iterator_int__false_ = ZeroInitialization::zero_init());
        temporary!(__tmp_1: std___cpp2rust_deque_iterator_int__true_ = ZeroInitialization::zero_init());
        {
            temporary!(
                __tmp_0 = std_reverse_iterator_std___cpp2rust_deque_iterator_int__false__::base(
                    LvalueRef::bind(&raw const (*b)),
                )
            );
            temporary!(
                __tmp_1 = std_reverse_iterator_std___cpp2rust_deque_iterator_int__true__::base(
                    LvalueRef::bind(&raw const (*a)),
                )
            );
            operator_cmp_1(LvalueRef::bind(&mut __tmp_0), LvalueRef::bind(&mut __tmp_1))
        }
    };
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
}pub unsafe fn __cpp2rust_new_node_2 ( allocator: LvalueRef<Const<CxxAllocator<(i32, Vec<libc::c_char>)> >>, args: LvalueRef<Const<(i32, Vec<libc::c_char>) >>, ) -> *mut std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char____{
    let allocator = allocator.as_ptr() as *const CxxAllocator<(i32, Vec<libc::c_char>)>;
    let args = args.as_ptr() as *const (i32, Vec<libc::c_char>);
    {
        return {
            let __p: *mut std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char____  = Box::leak(Box::new(<std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char____ >::zero_init()));
            std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char____::constructor_1_1(__p, LvalueRef::bind(args )) ;
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}pub unsafe fn __cpp2rust_new_node_3 ( allocator: LvalueRef<Const<CxxAllocator<(i32, Vec<libc::c_char>)> >>, args_1: RvalueRef<std___cpp2rust_mapped >, args_2: RvalueRef<i32 >, args_3 : *const [ libc::c_char ; 2] , ) -> *mut std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char____{
    let allocator = allocator.as_ptr() as *const CxxAllocator<(i32, Vec<libc::c_char>)>;
    let args_1 = args_1.as_ptr() as *mut std___cpp2rust_mapped;
    let args_2 = args_2.as_ptr() as *mut i32;
    {
        return {
            let __p: *mut std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char____  = Box::leak(Box::new(<std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char____ >::zero_init()));
            std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char____::constructor_2_2(__p,   * args_1   , RvalueRef::bind(args_2 ), args_3 ) ;
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_new_node_4(
    allocator: LvalueRef<Const<CxxAllocator<(i32, i32)>>>,
    args: RvalueRef<(i32, i32)>,
) -> *mut std___cpp2rust_hash_node_std_pair_const_int__int__ {
    let allocator = allocator.as_ptr() as *const CxxAllocator<(i32, i32)>;
    let args = args.as_ptr() as *mut (i32, i32);
    {
        return {
            let __p: *mut std___cpp2rust_hash_node_std_pair_const_int__int__ = Box::leak(Box::new(
                <std___cpp2rust_hash_node_std_pair_const_int__int__>::zero_init(),
            ));
            std___cpp2rust_hash_node_std_pair_const_int__int__::constructor_1_1(
                __p,
                RvalueRef::bind(args),
            );
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_new_node_5(
    allocator: LvalueRef<Const<CxxAllocator<(i32, i32)>>>,
    args: LvalueRef<(i32, i32)>,
) -> *mut std___cpp2rust_hash_node_std_pair_const_int__int__ {
    let allocator = allocator.as_ptr() as *const CxxAllocator<(i32, i32)>;
    let args = args.as_ptr() as *mut (i32, i32);
    {
        return {
            let __p: *mut std___cpp2rust_hash_node_std_pair_const_int__int__ = Box::leak(Box::new(
                <std___cpp2rust_hash_node_std_pair_const_int__int__>::zero_init(),
            ));
            std___cpp2rust_hash_node_std_pair_const_int__int__::constructor_1_2(
                __p,
                LvalueRef::bind(args),
            );
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_new_node_6(
    allocator: LvalueRef<Const<CxxAllocator<(i32, i32)>>>,
    args: RvalueRef<(i64, i64)>,
) -> *mut std___cpp2rust_hash_node_std_pair_const_int__int__ {
    let allocator = allocator.as_ptr() as *const CxxAllocator<(i32, i32)>;
    let args = args.as_ptr() as *mut (i64, i64);
    {
        return {
            let __p: *mut std___cpp2rust_hash_node_std_pair_const_int__int__ = Box::leak(Box::new(
                <std___cpp2rust_hash_node_std_pair_const_int__int__>::zero_init(),
            ));
            std___cpp2rust_hash_node_std_pair_const_int__int__::constructor_1_3(
                __p,
                RvalueRef::bind(args),
            );
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_new_node_7(
    allocator: LvalueRef<Const<CxxAllocator<(i32, i32)>>>,
    args_1: RvalueRef<std___cpp2rust_mapped>,
    args_2: RvalueRef<i32>,
    args_3: RvalueRef<i32>,
) -> *mut std___cpp2rust_hash_node_std_pair_const_int__int__ {
    let allocator = allocator.as_ptr() as *const CxxAllocator<(i32, i32)>;
    let args_1 = args_1.as_ptr() as *mut std___cpp2rust_mapped;
    let args_2 = args_2.as_ptr() as *mut i32;
    let args_3 = args_3.as_ptr() as *mut i32;
    {
        return {
            let __p: *mut std___cpp2rust_hash_node_std_pair_const_int__int__ = Box::leak(Box::new(
                <std___cpp2rust_hash_node_std_pair_const_int__int__>::zero_init(),
            ));
            std___cpp2rust_hash_node_std_pair_const_int__int__::constructor_2_4(
                __p,
                *args_1,
                RvalueRef::bind(args_2),
                RvalueRef::bind(args_3),
            );
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_new_node_8(
    allocator: LvalueRef<Const<CxxAllocator<(i32, i32)>>>,
    args_1: RvalueRef<i32>,
    args_2: RvalueRef<i32>,
) -> *mut std___cpp2rust_hash_node_std_pair_const_int__int__ {
    let allocator = allocator.as_ptr() as *const CxxAllocator<(i32, i32)>;
    let args_1 = args_1.as_ptr() as *mut i32;
    let args_2 = args_2.as_ptr() as *mut i32;
    {
        return {
            let __p: *mut std___cpp2rust_hash_node_std_pair_const_int__int__ = Box::leak(Box::new(
                <std___cpp2rust_hash_node_std_pair_const_int__int__>::zero_init(),
            ));
            std___cpp2rust_hash_node_std_pair_const_int__int__::constructor_1_5(
                __p,
                RvalueRef::bind(args_1),
                RvalueRef::bind(args_2),
            );
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_new_node_9(
    allocator: LvalueRef<Const<CxxAllocator<(i32, i32)>>>,
    args_1: RvalueRef<std___cpp2rust_mapped>,
    args_2: RvalueRef<i32>,
) -> *mut std___cpp2rust_hash_node_std_pair_const_int__int__ {
    let allocator = allocator.as_ptr() as *const CxxAllocator<(i32, i32)>;
    let args_1 = args_1.as_ptr() as *mut std___cpp2rust_mapped;
    let args_2 = args_2.as_ptr() as *mut i32;
    {
        return {
            let __p: *mut std___cpp2rust_hash_node_std_pair_const_int__int__ = Box::leak(Box::new(
                <std___cpp2rust_hash_node_std_pair_const_int__int__>::zero_init(),
            ));
            std___cpp2rust_hash_node_std_pair_const_int__int__::constructor_2_6(
                __p,
                *args_1,
                RvalueRef::bind(args_2),
            );
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_new_node_10(
    allocator: LvalueRef<Const<CxxAllocator<i32>>>,
    args: LvalueRef<Const<i32>>,
) -> *mut std___cpp2rust_list_node_int_ {
    let allocator = allocator.as_ptr() as *const CxxAllocator<i32>;
    let args = args.as_ptr() as *const i32;
    {
        return {
            let __p: *mut std___cpp2rust_list_node_int_ =
                Box::leak(Box::new(<std___cpp2rust_list_node_int_>::zero_init()));
            std___cpp2rust_list_node_int_::constructor_1_1(__p, LvalueRef::bind(args));
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_new_node_11(
    allocator: LvalueRef<Const<CxxAllocator<i32>>>,
    args: RvalueRef<i32>,
) -> *mut i32 {
    let allocator = allocator.as_ptr() as *const CxxAllocator<i32>;
    let args = args.as_ptr() as *mut i32;
    {
        return Box::leak(Box::new(*args)) as *mut i32;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_new_node_12(allocator: LvalueRef<Const<CxxAllocator<i32>>>) -> *mut i32 {
    let allocator = allocator.as_ptr() as *const CxxAllocator<i32>;
    {
        return Box::leak(Box::new(0_i32)) as *mut i32;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_new_node_13(
    allocator: LvalueRef<Const<CxxAllocator<i32>>>,
    args: LvalueRef<Const<i32>>,
) -> *mut std___cpp2rust_tree_node_int_ {
    let allocator = allocator.as_ptr() as *const CxxAllocator<i32>;
    let args = args.as_ptr() as *const i32;
    {
        return {
            let __p: *mut std___cpp2rust_tree_node_int_ =
                Box::leak(Box::new(<std___cpp2rust_tree_node_int_>::zero_init()));
            std___cpp2rust_tree_node_int_::constructor_1_1(__p, LvalueRef::bind(args));
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_new_node_14(
    allocator: LvalueRef<Const<CxxAllocator<i32>>>,
    args: LvalueRef<Const<i32>>,
) -> *mut i32 {
    let allocator = allocator.as_ptr() as *const CxxAllocator<i32>;
    let args = args.as_ptr() as *const i32;
    {
        return Box::leak(Box::new(*args)) as *mut i32;
    }
    panic!("ub: non-void function does not return a value")
}pub unsafe fn __cpp2rust_new_node_15 ( allocator: LvalueRef<Const<CxxAllocator<(i32, Vec<libc::c_char>)> >>, args: RvalueRef<(i32, Vec<libc::c_char>) >, ) -> *mut std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char____{
    let allocator = allocator.as_ptr() as *const CxxAllocator<(i32, Vec<libc::c_char>)>;
    let args = args.as_ptr() as *mut (i32, Vec<libc::c_char>);
    {
        return {
            let __p: *mut std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char____  = Box::leak(Box::new(<std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char____ >::zero_init()));
            std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char____::constructor_1_3(__p, RvalueRef::bind(args )) ;
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_new_node_16(
    allocator: LvalueRef<Const<CxxAllocator<i32>>>,
    args: RvalueRef<i32>,
) -> *mut std___cpp2rust_tree_node_int_ {
    let allocator = allocator.as_ptr() as *const CxxAllocator<i32>;
    let args = args.as_ptr() as *mut i32;
    {
        return {
            let __p: *mut std___cpp2rust_tree_node_int_ =
                Box::leak(Box::new(<std___cpp2rust_tree_node_int_>::zero_init()));
            std___cpp2rust_tree_node_int_::constructor_1_2(__p, RvalueRef::bind(args));
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_new_element_17(
    allocator: LvalueRef<Const<CxxAllocator<i32>>>,
    args: RvalueRef<i32>,
) -> *mut i32 {
    let allocator = allocator.as_ptr() as *const CxxAllocator<i32>;
    let args = args.as_ptr() as *mut i32;
    {
        return __cpp2rust_new_node_11(LvalueRef::bind(allocator), RvalueRef::bind(args));
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_new_element_18(
    allocator: LvalueRef<Const<CxxAllocator<i32>>>,
) -> *mut i32 {
    let allocator = allocator.as_ptr() as *const CxxAllocator<i32>;
    {
        return __cpp2rust_new_node_12(LvalueRef::bind(allocator));
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_new_element_19(
    allocator: LvalueRef<Const<CxxAllocator<i32>>>,
    args: LvalueRef<Const<i32>>,
) -> *mut i32 {
    let allocator = allocator.as_ptr() as *const CxxAllocator<i32>;
    let args = args.as_ptr() as *const i32;
    {
        return __cpp2rust_new_node_14(LvalueRef::bind(allocator), LvalueRef::bind(args));
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_delete_20(
    allocator: LvalueRef<Const<CxxAllocator<(i32, Vec<libc::c_char>)>>>,
    mut object : *mut std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char____,
) {
    let allocator = allocator.as_ptr() as *const CxxAllocator<(i32, Vec<libc::c_char>)>;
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
pub unsafe fn __cpp2rust_delete_21(
    allocator: LvalueRef<Const<CxxAllocator<(i32, i32)>>>,
    mut object: *mut std___cpp2rust_hash_node_std_pair_const_int__int__,
) {
    let allocator = allocator.as_ptr() as *const CxxAllocator<(i32, i32)>;
    {
        {
            let __p = object;
            if !__p.is_null() {
                ::std::mem::drop(Box::from_raw(__p))
            }
        };
    }
}
pub unsafe fn __cpp2rust_delete_22(
    allocator: LvalueRef<Const<CxxAllocator<i32>>>,
    mut object: *mut std___cpp2rust_list_node_int_,
) {
    let allocator = allocator.as_ptr() as *const CxxAllocator<i32>;
    {
        {
            let __p = object;
            if !__p.is_null() {
                ::std::mem::drop(Box::from_raw(__p))
            }
        };
    }
}
pub unsafe fn __cpp2rust_delete_23(
    allocator: LvalueRef<Const<CxxAllocator<i32>>>,
    mut object: *mut i32,
) {
    let allocator = allocator.as_ptr() as *const CxxAllocator<i32>;
    {
        {
            let __p = object;
            if !__p.is_null() {
                ::std::mem::drop(Box::from_raw(__p))
            }
        };
    }
}
pub unsafe fn __cpp2rust_delete_24(
    allocator: LvalueRef<Const<CxxAllocator<i32>>>,
    mut object: *mut std___cpp2rust_tree_node_int_,
) {
    let allocator = allocator.as_ptr() as *const CxxAllocator<i32>;
    {
        {
            let __p = object;
            if !__p.is_null() {
                ::std::mem::drop(Box::from_raw(__p))
            }
        };
    }
}
pub unsafe fn __cpp2rust_copied_25(
    __return: *mut CxxAllocator<i32>,
    allocator: LvalueRef<Const<CxxAllocator<i32>>>,
) {
    let allocator = allocator.as_ptr() as *const CxxAllocator<i32>;
    {
        __return.write(CxxAllocator::zero_init());
        return;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_copied_26(
    __return: *mut CxxAllocator<(i32, Vec<libc::c_char>)>,
    allocator: LvalueRef<Const<CxxAllocator<(i32, Vec<libc::c_char>)>>>,
) {
    let allocator = allocator.as_ptr() as *const CxxAllocator<(i32, Vec<libc::c_char>)>;
    {
        __return.write(CxxAllocator::zero_init());
        return;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_copied_27(
    __return: *mut CxxAllocator<(i32, i32)>,
    allocator: LvalueRef<Const<CxxAllocator<(i32, i32)>>>,
) {
    let allocator = allocator.as_ptr() as *const CxxAllocator<(i32, i32)>;
    {
        __return.write(CxxAllocator::zero_init());
        return;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_same_allocator_28(
    a: LvalueRef<Const<CxxAllocator<i32>>>,
    b: LvalueRef<Const<CxxAllocator<i32>>>,
) -> bool {
    let a = a.as_ptr() as *const CxxAllocator<i32>;
    let b = b.as_ptr() as *const CxxAllocator<i32>;
    {
        return true;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_same_allocator_29(
    a: LvalueRef<Const<CxxAllocator<(i32, Vec<libc::c_char>)>>>,
    b: LvalueRef<Const<CxxAllocator<(i32, Vec<libc::c_char>)>>>,
) -> bool {
    let a = a.as_ptr() as *const CxxAllocator<(i32, Vec<libc::c_char>)>;
    let b = b.as_ptr() as *const CxxAllocator<(i32, Vec<libc::c_char>)>;
    {
        return true;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_same_allocator_30(
    a: LvalueRef<Const<CxxAllocator<(i32, i32)>>>,
    b: LvalueRef<Const<CxxAllocator<(i32, i32)>>>,
) -> bool {
    let a = a.as_ptr() as *const CxxAllocator<(i32, i32)>;
    let b = b.as_ptr() as *const CxxAllocator<(i32, i32)>;
    {
        return true;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_takes_memory_31(
    a: LvalueRef<Const<CxxAllocator<i32>>>,
    b: LvalueRef<Const<CxxAllocator<i32>>>,
) -> bool {
    let a = a.as_ptr() as *const CxxAllocator<i32>;
    let b = b.as_ptr() as *const CxxAllocator<i32>;
    {
        return true;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_takes_memory_32(
    a: LvalueRef<Const<CxxAllocator<(i32, Vec<libc::c_char>)>>>,
    b: LvalueRef<Const<CxxAllocator<(i32, Vec<libc::c_char>)>>>,
) -> bool {
    let a = a.as_ptr() as *const CxxAllocator<(i32, Vec<libc::c_char>)>;
    let b = b.as_ptr() as *const CxxAllocator<(i32, Vec<libc::c_char>)>;
    {
        return true;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_takes_memory_33(
    a: LvalueRef<Const<CxxAllocator<(i32, i32)>>>,
    b: LvalueRef<Const<CxxAllocator<(i32, i32)>>>,
) -> bool {
    let a = a.as_ptr() as *const CxxAllocator<(i32, i32)>;
    let b = b.as_ptr() as *const CxxAllocator<(i32, i32)>;
    {
        return true;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_move_allocator_34(
    allocator: LvalueRef<CxxAllocator<i32>>,
    other: LvalueRef<CxxAllocator<i32>>,
) {
    let allocator = allocator.as_ptr() as *mut CxxAllocator<i32>;
    let other = other.as_ptr() as *mut CxxAllocator<i32>;
    {}
}
pub unsafe fn __cpp2rust_move_allocator_35(
    allocator: LvalueRef<CxxAllocator<(i32, Vec<libc::c_char>)>>,
    other: LvalueRef<CxxAllocator<(i32, Vec<libc::c_char>)>>,
) {
    let allocator = allocator.as_ptr() as *mut CxxAllocator<(i32, Vec<libc::c_char>)>;
    let other = other.as_ptr() as *mut CxxAllocator<(i32, Vec<libc::c_char>)>;
    {}
}
pub unsafe fn __cpp2rust_move_allocator_36(
    allocator: LvalueRef<CxxAllocator<(i32, i32)>>,
    other: LvalueRef<CxxAllocator<(i32, i32)>>,
) {
    let allocator = allocator.as_ptr() as *mut CxxAllocator<(i32, i32)>;
    let other = other.as_ptr() as *mut CxxAllocator<(i32, i32)>;
    {}
}
pub unsafe fn __cpp2rust_replaces_allocator_37(
    a: LvalueRef<Const<CxxAllocator<i32>>>,
    b: LvalueRef<Const<CxxAllocator<i32>>>,
) -> bool {
    let a = a.as_ptr() as *const CxxAllocator<i32>;
    let b = b.as_ptr() as *const CxxAllocator<i32>;
    {
        return false;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_copy_allocator_38(
    allocator: LvalueRef<CxxAllocator<i32>>,
    other: LvalueRef<Const<CxxAllocator<i32>>>,
) {
    let allocator = allocator.as_ptr() as *mut CxxAllocator<i32>;
    let other = other.as_ptr() as *const CxxAllocator<i32>;
    {}
}
pub unsafe fn __cpp2rust_copy_allocator_39(
    allocator: LvalueRef<CxxAllocator<(i32, Vec<libc::c_char>)>>,
    other: LvalueRef<Const<CxxAllocator<(i32, Vec<libc::c_char>)>>>,
) {
    let allocator = allocator.as_ptr() as *mut CxxAllocator<(i32, Vec<libc::c_char>)>;
    let other = other.as_ptr() as *const CxxAllocator<(i32, Vec<libc::c_char>)>;
    {}
}
pub unsafe fn __cpp2rust_copy_allocator_40(
    allocator: LvalueRef<CxxAllocator<(i32, i32)>>,
    other: LvalueRef<Const<CxxAllocator<(i32, i32)>>>,
) {
    let allocator = allocator.as_ptr() as *mut CxxAllocator<(i32, i32)>;
    let other = other.as_ptr() as *const CxxAllocator<(i32, i32)>;
    {}
}
pub unsafe fn __cpp2rust_swap_allocators_41(
    a: LvalueRef<CxxAllocator<i32>>,
    b: LvalueRef<CxxAllocator<i32>>,
) {
    let a = a.as_ptr() as *mut CxxAllocator<i32>;
    let b = b.as_ptr() as *mut CxxAllocator<i32>;
    {}
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_equal_to_int_ {
    __empty: EmptyObject,
}
impl std_equal_to_int_ {
    pub unsafe fn operator_call(
        this: LvalueRef<Const<Self>>,
        a: LvalueRef<Const<i32>>,
        b: LvalueRef<Const<i32>>,
    ) -> bool {
        let this = this.as_ptr() as *const std_equal_to_int_;
        let a = a.as_ptr() as *const i32;
        let b = b.as_ptr() as *const i32;
        return (*a) == (*b);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_less_int_ {
    __empty: EmptyObject,
}
impl std_less_int_ {
    pub unsafe fn operator_call(
        this: LvalueRef<Const<Self>>,
        a: LvalueRef<Const<i32>>,
        b: LvalueRef<Const<i32>>,
    ) -> bool {
        let this = this.as_ptr() as *const std_less_int_;
        let a = a.as_ptr() as *const i32;
        let b = b.as_ptr() as *const i32;
        return (*a) < (*b);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___cpp2rust_key_of_set_int_ {
    __empty: EmptyObject,
}
impl std___cpp2rust_key_of_set_int_ {
    pub unsafe fn key(value: LvalueRef<Const<i32>>) -> LvalueRef<Const<i32>> {
        let value = value.as_ptr() as *const i32;
        return LvalueRef::bind(value);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_allocator_char___
{
    __empty: EmptyObject,
}
impl std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_allocator_char___ { pub unsafe fn key ( value: LvalueRef<Const<(i32, Vec<libc::c_char>) >>, ) -> LvalueRef<Const<i32 >> { let value =  value.as_ptr() as *const (i32, Vec<libc::c_char>)  ; return LvalueRef ::bind ( & (  * value   ).0 ) ;
} }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___cpp2rust_key_of_map_int__int_ {
    __empty: EmptyObject,
}
impl std___cpp2rust_key_of_map_int__int_ {
    pub unsafe fn key(value: LvalueRef<Const<(i32, i32)>>) -> LvalueRef<Const<i32>> {
        let value = value.as_ptr() as *const (i32, i32);
        return LvalueRef::bind(&(*value).0);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
pub struct std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char______std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____ { pub __node_ : *mut std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char____ , pub __allocator_ : *mut CxxAllocator<(i32, Vec<libc::c_char>)> , }
impl std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char______std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____ { pub unsafe fn constructor_1(this: *mut Self, ) { this.write(<Self as Default>::default()); } pub unsafe fn constructor_2(this: *mut Self, mut node: *mut std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char____ , allocator: LvalueRef<Const<CxxAllocator<(i32, Vec<libc::c_char>)> >>, ) { let allocator =  allocator.as_ptr() as *const CxxAllocator<(i32, Vec<libc::c_char>)>  ; (&raw mut (*this).__node_).write(node ); (&raw mut (*this).__allocator_).write( Box::leak(Box::new(Default::default() )) as *mut CxxAllocator<(i32, Vec<libc::c_char>)>   ); } pub unsafe fn constructor_3(this: *mut Self, other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char______std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____ >, ) { let other =  other.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char______std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____  ; (&raw mut (*this).__node_).write(( * other ) . __node_ ); (&raw mut (*this).__allocator_).write(( * other ) . __allocator_ ); ( * other ) . __node_ = std::ptr::null_mut() ;
( * other ) . __allocator_ = std::ptr::null_mut() ;
} pub unsafe fn empty ( this: LvalueRef<Const<Self>> , ) -> bool { let this =  this.as_ptr() as *const std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char______std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____  ; return ( ( * this ) . __node_ ).is_null() ;
} pub unsafe fn value ( this: LvalueRef<Const<Self>> , ) -> LvalueRef<(i32, Vec<libc::c_char>) > { let this =  this.as_ptr() as *const std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char______std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____  ; return LvalueRef ::bind ( & mut ( * ( * this ) . __node_ ) . value ) ;
} pub unsafe fn swap ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char______std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____ >, ) { let this =  this.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char______std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____  ; let other =  other.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char______std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____  ; let mut node : *mut std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char____ = ( * this ) . __node_ ;
;
;
( * this ) . __node_ = ( * other ) . __node_ ;
( * other ) . __node_ = node ;
let mut allocator : *mut CxxAllocator<(i32, Vec<libc::c_char>)> = ( * this ) . __allocator_ ;
;
;
( * this ) . __allocator_ = ( * other ) . __allocator_ ;
( * other ) . __allocator_ = allocator ;
} pub unsafe fn __release ( this: LvalueRef<Self> , ) -> *mut std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char____ { let this =  this.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char______std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____  ; let mut node : *mut std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char____ = ( * this ) . __node_ ;
;
;
( * this ) . __node_ = std::ptr::null_mut() ;
return node ;
} pub unsafe fn key_10_struct_std_pair_const_int__class_std_basic_string_char___ ( this: LvalueRef<Const<Self>> , ) -> LvalueRef<i32 > { let this =  this.as_ptr() as *const std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char______std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____  ; return LvalueRef ::bind ( & mut ( * (&raw const (( * ( * this ) . __node_ ) . value ).0  as *mut i32) ) ) ;
} }
impl MoveAssignable for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char______std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____ { unsafe fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char______std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____ >, ) -> LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char______std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____ > { let this =  this.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char______std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____  ; let other =  other.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char______std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____  ; object!(taken, std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char______std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____::constructor_3(RvalueRef::bind(other ))); ;
;
if   ( this ) != (   other   )   { std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char______std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____::swap ( LvalueRef::bind(this ) , LvalueRef ::bind ( & mut taken ) , ) ;
} return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
impl Destructible for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char______std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____ { unsafe fn destroy ( this: LvalueRef<Self> , ) { let _noexcept = ::libcc2rs::NoExcept::new(); let this =  this.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char______std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____  ; if ! ( ( ( * this ) . __node_ ).is_null() ) {   { let _allocator: *const CxxAllocator<(i32, Vec<libc::c_char>)>  = & ( * ( * this ) . __allocator_ ) ; let _object: *mut std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char____  = ( * this ) . __node_ ; __cpp2rust_delete_20 ( LvalueRef ::bind ( _allocator ) , _object , ) }   ;
} { let __p = ( * this ) . __allocator_ ;
if !__p.is_null() { Destructible::destroy(ReferenceBinding::bind_lvalue(__p)) ;
::std::mem::drop(Box::from_raw(__p)) } } ;
} }
impl Default for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char______std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____ { fn default() -> Self { unsafe { std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char______std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____ { __node_ : std::ptr::null_mut() , __allocator_ : std::ptr::null_mut() , } } } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
pub struct std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int___
{
    pub __node_: *mut std___cpp2rust_hash_node_std_pair_const_int__int__,
    pub __allocator_: *mut CxxAllocator<(i32, i32)>,
}
impl std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int___ { pub unsafe fn constructor_1(this: *mut Self, ) { this.write(<Self as Default>::default()); } pub unsafe fn constructor_2(this: *mut Self, mut node: *mut std___cpp2rust_hash_node_std_pair_const_int__int__ , allocator: LvalueRef<Const<CxxAllocator<(i32, i32)> >>, ) { let allocator =  allocator.as_ptr() as *const CxxAllocator<(i32, i32)>  ; (&raw mut (*this).__node_).write(node ); (&raw mut (*this).__allocator_).write( Box::leak(Box::new(Default::default() )) as *mut CxxAllocator<(i32, i32)>   ); } pub unsafe fn constructor_3(this: *mut Self, other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int___ >, ) { let other =  other.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int___  ; (&raw mut (*this).__node_).write(( * other ) . __node_ ); (&raw mut (*this).__allocator_).write(( * other ) . __allocator_ ); ( * other ) . __node_ = std::ptr::null_mut() ;
( * other ) . __allocator_ = std::ptr::null_mut() ;
} pub unsafe fn empty ( this: LvalueRef<Const<Self>> , ) -> bool { let this =  this.as_ptr() as *const std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int___  ; return ( ( * this ) . __node_ ).is_null() ;
} pub unsafe fn swap ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int___ >, ) { let this =  this.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int___  ; let other =  other.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int___  ; let mut node : *mut std___cpp2rust_hash_node_std_pair_const_int__int__ = ( * this ) . __node_ ;
;
;
( * this ) . __node_ = ( * other ) . __node_ ;
( * other ) . __node_ = node ;
let mut allocator : *mut CxxAllocator<(i32, i32)> = ( * this ) . __allocator_ ;
;
;
( * this ) . __allocator_ = ( * other ) . __allocator_ ;
( * other ) . __allocator_ = allocator ;
} pub unsafe fn __release ( this: LvalueRef<Self> , ) -> *mut std___cpp2rust_hash_node_std_pair_const_int__int__ { let this =  this.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int___  ; let mut node : *mut std___cpp2rust_hash_node_std_pair_const_int__int__ = ( * this ) . __node_ ;
;
;
( * this ) . __node_ = std::ptr::null_mut() ;
return node ;
} }
impl MoveAssignable for std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int___ { unsafe fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int___ >, ) -> LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int___ > { let this =  this.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int___  ; let other =  other.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int___  ; object!(taken, std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int___::constructor_3(RvalueRef::bind(other ))); ;
;
if   ( this ) != (   other   )   { std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int___::swap ( LvalueRef::bind(this ) , LvalueRef ::bind ( & mut taken ) , ) ;
} return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
impl Destructible for std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int___ { unsafe fn destroy ( this: LvalueRef<Self> , ) { let _noexcept = ::libcc2rs::NoExcept::new(); let this =  this.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int___  ; if ! ( ( ( * this ) . __node_ ).is_null() ) {   { let _allocator: *const CxxAllocator<(i32, i32)>  = & ( * ( * this ) . __allocator_ ) ; let _object: *mut std___cpp2rust_hash_node_std_pair_const_int__int__  = ( * this ) . __node_ ; __cpp2rust_delete_21 ( LvalueRef ::bind ( _allocator ) , _object , ) }   ;
} { let __p = ( * this ) . __allocator_ ;
if !__p.is_null() { Destructible::destroy(ReferenceBinding::bind_lvalue(__p)) ;
::std::mem::drop(Box::from_raw(__p)) } } ;
} }
impl Default for std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int___ { fn default() -> Self { unsafe { std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int___ { __node_ : std::ptr::null_mut() , __allocator_ : std::ptr::null_mut() , } } } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
pub struct std___cpp2rust_node_handle_std___cpp2rust_tree_node_int___int__std_allocator_int__ {
    pub __node_: *mut std___cpp2rust_tree_node_int_,
    pub __allocator_: *mut CxxAllocator<i32>,
}
impl std___cpp2rust_node_handle_std___cpp2rust_tree_node_int___int__std_allocator_int__ {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn constructor_3(
        this: *mut Self,
        other: RvalueRef<
            std___cpp2rust_node_handle_std___cpp2rust_tree_node_int___int__std_allocator_int__,
        >,
    ) {
        let other =  other.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_int___int__std_allocator_int__  ;
        (&raw mut (*this).__node_).write((*other).__node_);
        (&raw mut (*this).__allocator_).write((*other).__allocator_);
        (*other).__node_ = std::ptr::null_mut();
        (*other).__allocator_ = std::ptr::null_mut();
    }
    pub unsafe fn swap(
        this: LvalueRef<Self>,
        other: LvalueRef<
            std___cpp2rust_node_handle_std___cpp2rust_tree_node_int___int__std_allocator_int__,
        >,
    ) {
        let this =  this.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_int___int__std_allocator_int__  ;
        let other =  other.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_int___int__std_allocator_int__  ;
        let mut node: *mut std___cpp2rust_tree_node_int_ = (*this).__node_;
        (*this).__node_ = (*other).__node_;
        (*other).__node_ = node;
        let mut allocator: *mut CxxAllocator<i32> = (*this).__allocator_;
        (*this).__allocator_ = (*other).__allocator_;
        (*other).__allocator_ = allocator;
    }
}
impl MoveAssignable
    for std___cpp2rust_node_handle_std___cpp2rust_tree_node_int___int__std_allocator_int__
{
    unsafe fn move_assign(
        this: LvalueRef<Self>,
        other: RvalueRef<
            std___cpp2rust_node_handle_std___cpp2rust_tree_node_int___int__std_allocator_int__,
        >,
    ) -> LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_int___int__std_allocator_int__>
    {
        let this =  this.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_int___int__std_allocator_int__  ;
        let other =  other.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_int___int__std_allocator_int__  ;
        object!(taken, std___cpp2rust_node_handle_std___cpp2rust_tree_node_int___int__std_allocator_int__::constructor_3(RvalueRef::bind(other )));
        if (this) != (other) {
            std___cpp2rust_node_handle_std___cpp2rust_tree_node_int___int__std_allocator_int__::swap ( LvalueRef::bind(this ) , LvalueRef ::bind ( & mut taken ) , ) ;
        }
        return LvalueRef::bind(&mut (*this));
    }
}
impl Destructible
    for std___cpp2rust_node_handle_std___cpp2rust_tree_node_int___int__std_allocator_int__
{
    unsafe fn destroy(this: LvalueRef<Self>) {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this =  this.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_int___int__std_allocator_int__  ;
        if !(((*this).__node_).is_null()) {
            {
                let _allocator: *const CxxAllocator<i32> = &(*(*this).__allocator_);
                let _object: *mut std___cpp2rust_tree_node_int_ = (*this).__node_;
                __cpp2rust_delete_24(LvalueRef::bind(_allocator), _object)
            };
        }
        {
            let __p = (*this).__allocator_;
            if !__p.is_null() {
                Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
                ::std::mem::drop(Box::from_raw(__p))
            }
        };
    }
}
impl Default
    for std___cpp2rust_node_handle_std___cpp2rust_tree_node_int___int__std_allocator_int__
{
    fn default() -> Self {
        unsafe {
            std___cpp2rust_node_handle_std___cpp2rust_tree_node_int___int__std_allocator_int__ {
                __node_: std::ptr::null_mut(),
                __allocator_: std::ptr::null_mut(),
            }
        }
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(move_assign)]
pub struct std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char______std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char______ { pub position : std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____false_ , pub inserted : bool , pub node : std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char______std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____ , }
impl std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char______std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char______ { pub unsafe fn constructor_3(this: *mut Self, _a0: RvalueRef<std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char______std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char______ >, ) { let _a0 =  _a0.as_ptr() as *mut std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char______std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char______  ; (&raw mut (*this).position).write(( * _a0 ) . position ); (&raw mut (*this).inserted).write(( * _a0 ) . inserted ); std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char______std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____::constructor_3(&raw mut (*this).node, RvalueRef::bind(& mut ( * _a0 ) . node )) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).node));
 } }); } pub unsafe fn constructor_1(this: *mut Self, ) { this.write(<Self as Default>::default()); } }
impl Default for std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char______std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char______ { fn default() -> Self { unsafe { std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char______std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char______ { position : <std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____false_ >::default() , inserted : false , node : <std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char______std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____ >::default() , } } } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(move_assign)]
pub struct std___cpp2rust_insert_return_std___cpp2rust_hash_iterator_std_pair_const_int__int___false___std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int____ { pub position : std___cpp2rust_hash_iterator_std_pair_const_int__int___false_ , pub inserted : bool , pub node : std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int___ , }
impl std___cpp2rust_insert_return_std___cpp2rust_hash_iterator_std_pair_const_int__int___false___std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int____ { pub unsafe fn constructor_3(this: *mut Self, _a0: RvalueRef<std___cpp2rust_insert_return_std___cpp2rust_hash_iterator_std_pair_const_int__int___false___std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int____ >, ) { let _a0 =  _a0.as_ptr() as *mut std___cpp2rust_insert_return_std___cpp2rust_hash_iterator_std_pair_const_int__int___false___std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int____  ; (&raw mut (*this).position).write(( * _a0 ) . position ); (&raw mut (*this).inserted).write(( * _a0 ) . inserted ); std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int___::constructor_3(&raw mut (*this).node, RvalueRef::bind(& mut ( * _a0 ) . node )) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).node));
 } }); } pub unsafe fn constructor_1(this: *mut Self, ) { this.write(<Self as Default>::default()); } }
impl Default for std___cpp2rust_insert_return_std___cpp2rust_hash_iterator_std_pair_const_int__int___false___std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int____ { fn default() -> Self { unsafe { std___cpp2rust_insert_return_std___cpp2rust_hash_iterator_std_pair_const_int__int___false___std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int____ { position : <std___cpp2rust_hash_iterator_std_pair_const_int__int___false_ >::default() , inserted : false , node : <std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int___ >::default() , } } } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(move_assign)]
pub struct std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_int__true___std___cpp2rust_node_handle_std___cpp2rust_tree_node_int___int__std_allocator_int___
{
    pub position: std___cpp2rust_tree_iterator_int__true_,
    pub inserted: bool,
    pub node: std___cpp2rust_node_handle_std___cpp2rust_tree_node_int___int__std_allocator_int__,
}
impl std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_int__true___std___cpp2rust_node_handle_std___cpp2rust_tree_node_int___int__std_allocator_int___ { pub unsafe fn constructor_3(this: *mut Self, _a0: RvalueRef<std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_int__true___std___cpp2rust_node_handle_std___cpp2rust_tree_node_int___int__std_allocator_int___ >, ) { let _a0 =  _a0.as_ptr() as *mut std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_int__true___std___cpp2rust_node_handle_std___cpp2rust_tree_node_int___int__std_allocator_int___  ; (&raw mut (*this).position).write(( * _a0 ) . position ); (&raw mut (*this).inserted).write(( * _a0 ) . inserted ); std___cpp2rust_node_handle_std___cpp2rust_tree_node_int___int__std_allocator_int__::constructor_3(&raw mut (*this).node, RvalueRef::bind(& mut ( * _a0 ) . node )) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).node));
 } }); } pub unsafe fn constructor_1(this: *mut Self, ) { this.write(<Self as Default>::default()); } }
impl Default for std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_int__true___std___cpp2rust_node_handle_std___cpp2rust_tree_node_int___int__std_allocator_int___ { fn default() -> Self { unsafe { std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_int__true___std___cpp2rust_node_handle_std___cpp2rust_tree_node_int___int__std_allocator_int___ { position : <std___cpp2rust_tree_iterator_int__true_ >::default() , inserted : false , node : <std___cpp2rust_node_handle_std___cpp2rust_tree_node_int___int__std_allocator_int__ >::default() , } } } }
pub unsafe fn __cpp2rust_equal_42(
    a: LvalueRef<Const<std_deque_int__std_allocator_int__>>,
    b: LvalueRef<Const<std_deque_int__std_allocator_int__>>,
) -> bool {
    let a = a.as_ptr() as *const std_deque_int__std_allocator_int__;
    let b = b.as_ptr() as *const std_deque_int__std_allocator_int__;
    let mut i: std___cpp2rust_deque_iterator_int__true_ =
        std_deque_int__std_allocator_int__::begin_20(LvalueRef::bind(&raw const (*a)));
    let mut j: std___cpp2rust_deque_iterator_int__true_ =
        std_deque_int__std_allocator_int__::begin_20(LvalueRef::bind(&raw const (*b)));
    'loop_: while {
        temporary!(__tmp_2: std___cpp2rust_deque_iterator_int__true_ = ZeroInitialization::zero_init());
        temporary!(__tmp_3: std___cpp2rust_deque_iterator_int__true_ = ZeroInitialization::zero_init());
        (!({
            let _a: *const std___cpp2rust_deque_iterator_int__true_ = &i;
            temporary!(
                __tmp_2 =
                    std_deque_int__std_allocator_int__::end_23(LvalueRef::bind(&raw const (*a)),)
            );
            operator_eq_43(LvalueRef::bind(_a), LvalueRef::bind(&mut __tmp_2))
        })) && (!({
            let _a: *const std___cpp2rust_deque_iterator_int__true_ = &j;
            temporary!(
                __tmp_3 =
                    std_deque_int__std_allocator_int__::end_23(LvalueRef::bind(&raw const (*b)),)
            );
            operator_eq_43(LvalueRef::bind(_a), LvalueRef::bind(&mut __tmp_3))
        }))
    } {
        if !((*((std___cpp2rust_deque_iterator_int__true_::operator_deref(LvalueRef::bind(
            &raw const i,
        )))
        .as_ptr() as *const i32))
            == (*((std___cpp2rust_deque_iterator_int__true_::operator_deref(LvalueRef::bind(
                &raw const j,
            )))
            .as_ptr() as *const i32)))
        {
            return false;
        }
        std___cpp2rust_deque_iterator_int__true_::operator_inc_7(LvalueRef::bind(&raw mut i));
        std___cpp2rust_deque_iterator_int__true_::operator_inc_7(LvalueRef::bind(&raw mut j));
    }
    return {
        temporary!(__tmp_4: std___cpp2rust_deque_iterator_int__true_ = ZeroInitialization::zero_init());
        temporary!(__tmp_5: std___cpp2rust_deque_iterator_int__true_ = ZeroInitialization::zero_init());
        ({
            let _a: *const std___cpp2rust_deque_iterator_int__true_ = &i;
            temporary!(
                __tmp_4 =
                    std_deque_int__std_allocator_int__::end_23(LvalueRef::bind(&raw const (*a)),)
            );
            operator_eq_43(LvalueRef::bind(_a), LvalueRef::bind(&mut __tmp_4))
        }) && ({
            let _a: *const std___cpp2rust_deque_iterator_int__true_ = &j;
            temporary!(
                __tmp_5 =
                    std_deque_int__std_allocator_int__::end_23(LvalueRef::bind(&raw const (*b)),)
            );
            operator_eq_43(LvalueRef::bind(_a), LvalueRef::bind(&mut __tmp_5))
        })
    };
}
pub unsafe fn __cpp2rust_three_way_44(
    a: LvalueRef<Const<i32>>,
    b: LvalueRef<Const<i32>>,
) -> libcc2rs::StrongOrdering {
    let a = a.as_ptr() as *const i32;
    let b = b.as_ptr() as *const i32;
    {
        return libcc2rs::StrongOrdering::from(std::cmp::Ord::cmp(&(*a), &(*b)));
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_compare_45(
    a: LvalueRef<Const<std_deque_int__std_allocator_int__>>,
    b: LvalueRef<Const<std_deque_int__std_allocator_int__>>,
) -> libcc2rs::StrongOrdering {
    let a = a.as_ptr() as *const std_deque_int__std_allocator_int__;
    let b = b.as_ptr() as *const std_deque_int__std_allocator_int__;
    let mut i: std___cpp2rust_deque_iterator_int__true_ =
        std_deque_int__std_allocator_int__::begin_20(LvalueRef::bind(&raw const (*a)));
    let mut j: std___cpp2rust_deque_iterator_int__true_ =
        std_deque_int__std_allocator_int__::begin_20(LvalueRef::bind(&raw const (*b)));
    'loop_: while {
        temporary!(__tmp_6: std___cpp2rust_deque_iterator_int__true_ = ZeroInitialization::zero_init());
        temporary!(__tmp_7: std___cpp2rust_deque_iterator_int__true_ = ZeroInitialization::zero_init());
        (!({
            let _a: *const std___cpp2rust_deque_iterator_int__true_ = &i;
            temporary!(
                __tmp_6 =
                    std_deque_int__std_allocator_int__::end_23(LvalueRef::bind(&raw const (*a)),)
            );
            operator_eq_43(LvalueRef::bind(_a), LvalueRef::bind(&mut __tmp_6))
        })) && (!({
            let _a: *const std___cpp2rust_deque_iterator_int__true_ = &j;
            temporary!(
                __tmp_7 =
                    std_deque_int__std_allocator_int__::end_23(LvalueRef::bind(&raw const (*b)),)
            );
            operator_eq_43(LvalueRef::bind(_a), LvalueRef::bind(&mut __tmp_7))
        }))
    } {
        let mut order: libcc2rs::StrongOrdering = {
            let _a: *const i32 = &(*((std___cpp2rust_deque_iterator_int__true_::operator_deref(
                LvalueRef::bind(&raw const i),
            ))
            .as_ptr() as *const i32));
            let _b: *const i32 = &(*((std___cpp2rust_deque_iterator_int__true_::operator_deref(
                LvalueRef::bind(&raw const j),
            ))
            .as_ptr() as *const i32));
            __cpp2rust_three_way_44(LvalueRef::bind(_a), LvalueRef::bind(_b))
        };
        if !(libcc2rs::is_eq(order)) {
            return order;
        }
        std___cpp2rust_deque_iterator_int__true_::operator_inc_7(LvalueRef::bind(&raw mut i));
        std___cpp2rust_deque_iterator_int__true_::operator_inc_7(LvalueRef::bind(&raw mut j));
    }
    return if {
        temporary!(__tmp_8: std___cpp2rust_deque_iterator_int__true_ = ZeroInitialization::zero_init());
        !({
            let _a: *const std___cpp2rust_deque_iterator_int__true_ = &i;
            temporary!(
                __tmp_8 =
                    std_deque_int__std_allocator_int__::end_23(LvalueRef::bind(&raw const (*a)),)
            );
            operator_eq_43(LvalueRef::bind(_a), LvalueRef::bind(&mut __tmp_8))
        })
    } {
        libcc2rs::STRONG_ORDERING_GREATER
    } else {
        if {
            temporary!(__tmp_9: std___cpp2rust_deque_iterator_int__true_ = ZeroInitialization::zero_init());
            !({
                let _a: *const std___cpp2rust_deque_iterator_int__true_ = &j;
                temporary!(
                    __tmp_9 = std_deque_int__std_allocator_int__::end_23(LvalueRef::bind(
                        &raw const (*b)
                    ),)
                );
                operator_eq_43(LvalueRef::bind(_a), LvalueRef::bind(&mut __tmp_9))
            })
        } {
            libcc2rs::STRONG_ORDERING_LESS
        } else {
            libcc2rs::STRONG_ORDERING_EQUAL
        }
    };
}
pub unsafe fn __cpp2rust_erase_nodes_if_46(
    container: LvalueRef<std_map_int__std_basic_string_char__std_char_traits_char___std_allocator_char____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____ >,
    pred: LvalueRef<FnPtr<Generic>>,
) -> usize {
    let container =  container.as_ptr() as *mut std_map_int__std_basic_string_char__std_char_traits_char___std_allocator_char____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____  ;
    let pred = pred.as_ptr() as *mut FnPtr<Generic>;
    let mut old_size : usize = std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char______true_::size ( LvalueRef::bind(&raw const ( * container ) . __base ) , ) ;
    {
        let mut position : std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____false_ = std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char______true_::begin_18 ( LvalueRef::bind(&raw mut ( * container ) . __base ) , ) ;
        'loop_: while {
            temporary!(__tmp_10: std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____false_ = ZeroInitialization::zero_init());
            !({
                let _a: *const std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____false_  = & position ;
                temporary!(__tmp_10 = std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char______true_::end_21 ( LvalueRef::bind(&raw mut ( * container ) . __base ) , ) );
                operator_eq_47(LvalueRef::bind(_a), LvalueRef::bind(&mut __tmp_10))
            })
        } {
            if ( * pred ) .spec::<fn(LvalueRef<(i32, Vec<libc::c_char>) >,) -> bool >(0) .call ( LvalueRef ::bind ( & mut ( * ((std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____false_ :: operator_deref ( LvalueRef::bind(&raw const position ) , ) ).as_ptr() as *mut (i32, Vec<libc::c_char>) ) ) ) , ) { MoveAssignable::move_assign((& mut position ).bind_lvalue(), (& mut (std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char______true_::erase_47 ( LvalueRef::bind(&raw mut ( * container ) . __base ) , { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____true_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____true_::constructor_3_1(&raw mut __v, LvalueRef::bind(& position )) ;
__v } , ) )).bind_rvalue()).as_ptr() ;
} else { std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____false_ :: operator_inc_6 ( LvalueRef::bind(&raw mut position ) , ) ;
} ;
        }
    }
    return ( old_size ) . wrapping_sub ( std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char______true_::size ( LvalueRef::bind(&raw const ( * container ) . __base ) , ) ) ;
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_deque_iterator_int__false_ {
    pub __slots_: *mut *mut i32,
    pub __mask_: usize,
    pub __position_: usize,
}
impl std___cpp2rust_deque_iterator_int__false_ {
    pub unsafe fn constructor_2(
        this: *mut Self,
        mut slots: *mut *mut i32,
        mut mask: usize,
        mut position: usize,
    ) {
        (&raw mut (*this).__slots_).write(slots);
        (&raw mut (*this).__mask_).write(mask);
        (&raw mut (*this).__position_).write(position);
    }
    pub unsafe fn operator_deref(this: LvalueRef<Const<Self>>) -> LvalueRef<i32> {
        let this = this.as_ptr() as *const std___cpp2rust_deque_iterator_int__false_;
        return LvalueRef::bind(
            &mut (*(*(*this)
                .__slots_
                .offset((((*this).__position_) & ((*this).__mask_)) as isize))),
        );
    }
    pub unsafe fn operator_inc_7(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std___cpp2rust_deque_iterator_int__false_> {
        let this = this.as_ptr() as *mut std___cpp2rust_deque_iterator_int__false_;
        (*this).__position_.prefix_inc();
        return LvalueRef::bind(&mut (*this));
    }
}
impl IteratorTraits for std___cpp2rust_deque_iterator_int__false_ {
    type DifferenceType = isize;
    type ValueType = i32;
    type Pointer = *mut i32;
    type Reference = LvalueRef<i32>;
    type IteratorCategory = RandomAccessIteratorTag;
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_deque_iterator_int__true_ {
    pub __slots_: *mut *mut i32,
    pub __mask_: usize,
    pub __position_: usize,
}
impl std___cpp2rust_deque_iterator_int__true_ {
    pub unsafe fn constructor_2(
        this: *mut Self,
        mut slots: *mut *mut i32,
        mut mask: usize,
        mut position: usize,
    ) {
        (&raw mut (*this).__slots_).write(slots);
        (&raw mut (*this).__mask_).write(mask);
        (&raw mut (*this).__position_).write(position);
    }
    pub unsafe fn operator_deref(this: LvalueRef<Const<Self>>) -> LvalueRef<Const<i32>> {
        let this = this.as_ptr() as *const std___cpp2rust_deque_iterator_int__true_;
        return LvalueRef::bind(
            &(*(*(*this)
                .__slots_
                .offset((((*this).__position_) & ((*this).__mask_)) as isize))),
        );
    }
    pub unsafe fn operator_inc_7(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std___cpp2rust_deque_iterator_int__true_> {
        let this = this.as_ptr() as *mut std___cpp2rust_deque_iterator_int__true_;
        (*this).__position_.prefix_inc();
        return LvalueRef::bind(&mut (*this));
    }
}
impl IteratorTraits for std___cpp2rust_deque_iterator_int__true_ {
    type DifferenceType = isize;
    type ValueType = i32;
    type Pointer = *const i32;
    type Reference = LvalueRef<Const<i32>>;
    type IteratorCategory = RandomAccessIteratorTag;
}
pub unsafe fn operator_sub_48(
    a: LvalueRef<Const<std___cpp2rust_deque_iterator_int__false_>>,
    b: LvalueRef<Const<std___cpp2rust_deque_iterator_int__true_>>,
) -> isize {
    let a = a.as_ptr() as *const std___cpp2rust_deque_iterator_int__false_;
    let b = b.as_ptr() as *const std___cpp2rust_deque_iterator_int__true_;
    return (((*a).__position_).wrapping_sub((*b).__position_)) as isize;
}
pub unsafe fn operator_eq_43(
    a: LvalueRef<Const<std___cpp2rust_deque_iterator_int__true_>>,
    b: LvalueRef<Const<std___cpp2rust_deque_iterator_int__true_>>,
) -> bool {
    let a = a.as_ptr() as *const std___cpp2rust_deque_iterator_int__true_;
    let b = b.as_ptr() as *const std___cpp2rust_deque_iterator_int__true_;
    return ((*a).__position_) == ((*b).__position_);
}
pub unsafe fn operator_eq_49(
    a: LvalueRef<Const<std___cpp2rust_deque_iterator_int__false_>>,
    b: LvalueRef<Const<std___cpp2rust_deque_iterator_int__false_>>,
) -> bool {
    let a = a.as_ptr() as *const std___cpp2rust_deque_iterator_int__false_;
    let b = b.as_ptr() as *const std___cpp2rust_deque_iterator_int__false_;
    return ((*a).__position_) == ((*b).__position_);
}
pub unsafe fn operator_cmp_1(
    a: LvalueRef<Const<std___cpp2rust_deque_iterator_int__false_>>,
    b: LvalueRef<Const<std___cpp2rust_deque_iterator_int__true_>>,
) -> libcc2rs::StrongOrdering {
    let a = a.as_ptr() as *const std___cpp2rust_deque_iterator_int__false_;
    let b = b.as_ptr() as *const std___cpp2rust_deque_iterator_int__true_;
    return libcc2rs::StrongOrdering::from(std::cmp::Ord::cmp(
        &({
            let _a: *const std___cpp2rust_deque_iterator_int__false_ = a;
            operator_sub_48(LvalueRef::bind(_a), LvalueRef::bind(b))
        }),
        &(0_isize),
    ));
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(CppRecord)]
pub struct std_deque_int__std_allocator_int__ {
    slots_: *mut *mut i32,
    capacity_: usize,
    first_: usize,
    size_: usize,
    allocator_: CxxAllocator<i32>,
}
impl std_deque_int__std_allocator_int__ {
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).slots_).write(std::ptr::null_mut());
        (&raw mut (*this).capacity_).write(0_usize);
        (&raw mut (*this).first_).write(0_usize);
        (&raw mut (*this).size_).write(0_usize);
        (&raw mut (*this).allocator_).write(CxxAllocator::zero_init());
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).allocator_));
            }
        });
    }
    pub unsafe fn constructor_7(
        this: *mut Self,
        other: LvalueRef<Const<std_deque_int__std_allocator_int__>>,
    ) {
        let other = other.as_ptr() as *const std_deque_int__std_allocator_int__;
        (&raw mut (*this).slots_).write(std::ptr::null_mut());
        (&raw mut (*this).capacity_).write(0_usize);
        (&raw mut (*this).first_).write(0_usize);
        (&raw mut (*this).size_).write(0_usize);
        __cpp2rust_copied_25(
            &raw mut (*this).allocator_,
            LvalueRef::bind(&(*other).allocator_),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).allocator_));
            }
        });
        {
            let __object = this;
            let _first: std___cpp2rust_deque_iterator_int__true_ =
                std_deque_int__std_allocator_int__::begin_20(LvalueRef::bind(&raw const (*other)));
            let _last: std___cpp2rust_deque_iterator_int__true_ =
                std_deque_int__std_allocator_int__::end_23(LvalueRef::bind(&raw const (*other)));
            std_deque_int__std_allocator_int__::__append_70_class_std___cpp2rust_deque_iterator_int__true_ ( LvalueRef::bind(__object) , _first , _last , )
        };
    }
    pub unsafe fn constructor_9(
        this: *mut Self,
        other: RvalueRef<std_deque_int__std_allocator_int__>,
    ) {
        let other = other.as_ptr() as *mut std_deque_int__std_allocator_int__;
        (&raw mut (*this).slots_).write((*other).slots_);
        (&raw mut (*this).capacity_).write((*other).capacity_);
        (&raw mut (*this).first_).write((*other).first_);
        (&raw mut (*this).size_).write((*other).size_);
        (&raw mut (*this).allocator_).write(Default::default());
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).allocator_));
            }
        });
        (*other).slots_ = std::ptr::null_mut();
        (*other).capacity_ = 0_usize;
        (*other).first_ = 0_usize;
        (*other).size_ = 0_usize;
    }
    pub unsafe fn begin_19(this: LvalueRef<Self>) -> std___cpp2rust_deque_iterator_int__false_ {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.as_ptr() as *mut std_deque_int__std_allocator_int__;
        return std_deque_int__std_allocator_int__::__iterator(
            LvalueRef::bind((this).cast_const()),
            0_usize,
        );
    }
    pub unsafe fn begin_20(
        this: LvalueRef<Const<Self>>,
    ) -> std___cpp2rust_deque_iterator_int__true_ {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.as_ptr() as *const std_deque_int__std_allocator_int__;
        return std_deque_int__std_allocator_int__::__const_iterator(
            LvalueRef::bind(this),
            0_usize,
        );
    }
    pub unsafe fn end_22(this: LvalueRef<Self>) -> std___cpp2rust_deque_iterator_int__false_ {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.as_ptr() as *mut std_deque_int__std_allocator_int__;
        return {
            let _index: usize = (*this).size_;
            std_deque_int__std_allocator_int__::__iterator(
                LvalueRef::bind((this).cast_const()),
                _index,
            )
        };
    }
    pub unsafe fn end_23(this: LvalueRef<Const<Self>>) -> std___cpp2rust_deque_iterator_int__true_ {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.as_ptr() as *const std_deque_int__std_allocator_int__;
        return {
            let _index: usize = (*this).size_;
            std_deque_int__std_allocator_int__::__const_iterator(LvalueRef::bind(this), _index)
        };
    }
    pub unsafe fn rbegin_25(
        this: LvalueRef<Self>,
    ) -> std_reverse_iterator_std___cpp2rust_deque_iterator_int__false__ {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.as_ptr() as *mut std_deque_int__std_allocator_int__;
        return {
            let mut __v: std_reverse_iterator_std___cpp2rust_deque_iterator_int__false__ =
                ZeroInitialization::zero_init();
            std_reverse_iterator_std___cpp2rust_deque_iterator_int__false__::constructor_2(
                &raw mut __v,
                std_deque_int__std_allocator_int__::end_22(LvalueRef::bind(this)),
            );
            __v
        };
    }
    pub unsafe fn crbegin(
        this: LvalueRef<Const<Self>>,
    ) -> std_reverse_iterator_std___cpp2rust_deque_iterator_int__true__ {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.as_ptr() as *const std_deque_int__std_allocator_int__;
        return {
            let mut __v: std_reverse_iterator_std___cpp2rust_deque_iterator_int__true__ =
                ZeroInitialization::zero_init();
            std_reverse_iterator_std___cpp2rust_deque_iterator_int__true__::constructor_2(
                &raw mut __v,
                std_deque_int__std_allocator_int__::end_23(LvalueRef::bind(this)),
            );
            __v
        };
    }
    pub unsafe fn size(this: LvalueRef<Const<Self>>) -> usize {
        let this = this.as_ptr() as *const std_deque_int__std_allocator_int__;
        return (*this).size_;
    }
    pub unsafe fn max_size(this: LvalueRef<Const<Self>>) -> usize {
        let this = this.as_ptr() as *const std_deque_int__std_allocator_int__;
        return (((-1_i32 as usize) as usize).wrapping_div(2_usize) as u64)
            .wrapping_div(::std::mem::size_of::<i32>() as u64) as usize;
    }
    pub unsafe fn resize_35(this: LvalueRef<Self>, mut count: usize) {
        let this = this.as_ptr() as *mut std_deque_int__std_allocator_int__;
        if (count)
            > (std_deque_int__std_allocator_int__::max_size(LvalueRef::bind((this).cast_const())))
        {
            throwing___throw_length_error_50(c"deque::resize".as_ptr());
        }
        'loop_: while ((*this).size_) > (count) {
            std_deque_int__std_allocator_int__::pop_back(LvalueRef::bind(this));
        }
        'loop_: while ((*this).size_) < (count) {
            std_deque_int__std_allocator_int__::emplace_back_47(LvalueRef::bind(this));
        }
    }
    pub unsafe fn operator_index_37(this: LvalueRef<Self>, mut i: usize) -> LvalueRef<i32> {
        let this = this.as_ptr() as *mut std_deque_int__std_allocator_int__;
        return LvalueRef::bind(
            &mut (*(*(*this).slots_.offset(
                ((((*this).first_).wrapping_add(i)) & (((*this).capacity_).wrapping_sub(1_usize)))
                    as isize,
            ))),
        );
    }
    pub unsafe fn back_43(this: LvalueRef<Self>) -> LvalueRef<i32> {
        let this = this.as_ptr() as *mut std_deque_int__std_allocator_int__;
        return LvalueRef::bind(
            &mut (*(({
                let _i: usize = ((*this).size_).wrapping_sub(1_usize);
                std_deque_int__std_allocator_int__::operator_index_37(
                    LvalueRef::bind(&raw mut (*this)),
                    _i,
                )
            })
            .as_ptr() as *mut i32)),
        );
    }
    pub unsafe fn push_back_45(this: LvalueRef<Self>, value: LvalueRef<Const<i32>>) {
        let this = this.as_ptr() as *mut std_deque_int__std_allocator_int__;
        let value = value.as_ptr() as *const i32;
        {
            let __object = this;
            let _value: *mut i32 = std_deque_int__std_allocator_int__::__new_63_const_int_ref(
                LvalueRef::bind(this),
                LvalueRef::bind(value),
            );
            std_deque_int__std_allocator_int__::__link_back(LvalueRef::bind(__object), _value)
        };
    }
    pub unsafe fn push_back_46(this: LvalueRef<Self>, value: RvalueRef<i32>) {
        let this = this.as_ptr() as *mut std_deque_int__std_allocator_int__;
        let value = value.as_ptr() as *mut i32;
        {
            let __object = this;
            let _value: *mut i32 = std_deque_int__std_allocator_int__::__new_63_int(
                LvalueRef::bind(this),
                RvalueRef::bind(value),
            );
            std_deque_int__std_allocator_int__::__link_back(LvalueRef::bind(__object), _value)
        };
    }
    pub unsafe fn pop_back(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std_deque_int__std_allocator_int__;
        (*this).size_.prefix_dec();
        {
            let _value: *mut i32 = *(*this).slots_.offset(
                ((((*this).first_).wrapping_add((*this).size_))
                    & (((*this).capacity_).wrapping_sub(1_usize))) as isize,
            );
            std_deque_int__std_allocator_int__::__delete(LvalueRef::bind(this), _value)
        };
    }
    pub unsafe fn pop_front(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std_deque_int__std_allocator_int__;
        {
            let _value: *mut i32 = *(*this)
                .slots_
                .offset((((*this).first_) & (((*this).capacity_).wrapping_sub(1_usize))) as isize);
            std_deque_int__std_allocator_int__::__delete(LvalueRef::bind(this), _value)
        };
        (*this).first_.prefix_inc();
        (*this).size_.prefix_dec();
    }
    pub unsafe fn clear(this: LvalueRef<Self>) {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.as_ptr() as *mut std_deque_int__std_allocator_int__;
        'loop_: while ((*this).size_) > (0_usize) {
            std_deque_int__std_allocator_int__::pop_front(LvalueRef::bind(this));
        }
    }
    unsafe fn __delete(this: LvalueRef<Self>, mut value: *mut i32) {
        let this = this.as_ptr() as *mut std_deque_int__std_allocator_int__;
        __cpp2rust_delete_23(LvalueRef::bind(&(*this).allocator_), value);
    }
    unsafe fn __swap(this: LvalueRef<Self>, other: LvalueRef<std_deque_int__std_allocator_int__>) {
        let this = this.as_ptr() as *mut std_deque_int__std_allocator_int__;
        let other = other.as_ptr() as *mut std_deque_int__std_allocator_int__;
        swap(
            (&mut (*this).slots_).bind_lvalue(),
            (&mut (*other).slots_).bind_lvalue(),
        );
        swap(
            ((&mut (*this).capacity_ as *mut usize).cast::<u64>()).bind_lvalue(),
            ((&mut (*other).capacity_ as *mut usize).cast::<u64>()).bind_lvalue(),
        );
        swap(
            ((&mut (*this).first_ as *mut usize).cast::<u64>()).bind_lvalue(),
            ((&mut (*other).first_ as *mut usize).cast::<u64>()).bind_lvalue(),
        );
        swap(
            ((&mut (*this).size_ as *mut usize).cast::<u64>()).bind_lvalue(),
            ((&mut (*other).size_ as *mut usize).cast::<u64>()).bind_lvalue(),
        );
    }
    unsafe fn __take(this: LvalueRef<Self>, other: LvalueRef<std_deque_int__std_allocator_int__>) {
        let this = this.as_ptr() as *mut std_deque_int__std_allocator_int__;
        let other = other.as_ptr() as *mut std_deque_int__std_allocator_int__;
        if {
            let _a: *const CxxAllocator<i32> = &(*this).allocator_;
            let _b: *const CxxAllocator<i32> = &(*other).allocator_;
            __cpp2rust_same_allocator_28(LvalueRef::bind(_a), LvalueRef::bind(_b))
        } {
            std_deque_int__std_allocator_int__::__swap(
                LvalueRef::bind(this),
                LvalueRef::bind(other),
            );
        } else {
            {
                let mut position: std___cpp2rust_deque_iterator_int__false_ =
                    std_deque_int__std_allocator_int__::begin_19(LvalueRef::bind(
                        &raw mut (*other),
                    ));
                'loop_: while {
                    temporary!(__tmp_11: std___cpp2rust_deque_iterator_int__false_ = ZeroInitialization::zero_init());
                    !({
                        let _a: *const std___cpp2rust_deque_iterator_int__false_ = &position;
                        temporary!(
                            __tmp_11 = std_deque_int__std_allocator_int__::end_22(LvalueRef::bind(
                                &raw mut (*other)
                            ),)
                        );
                        operator_eq_49(LvalueRef::bind(_a), LvalueRef::bind(&mut __tmp_11))
                    })
                } {
                    'for_body: {
                        std_deque_int__std_allocator_int__::push_back_46(
                            LvalueRef::bind(this),
                            RvalueRef::bind(
                                &mut (*((std___cpp2rust_deque_iterator_int__false_::operator_deref(
                                    LvalueRef::bind(&raw const position),
                                ))
                                .as_ptr() as *mut i32)),
                            ),
                        );
                    }
                    std___cpp2rust_deque_iterator_int__false_::operator_inc_7(LvalueRef::bind(
                        &raw mut position,
                    ));
                }
            }
            std_deque_int__std_allocator_int__::clear(LvalueRef::bind(&raw mut (*other)));
        }
    }
    unsafe fn __iterator(
        this: LvalueRef<Const<Self>>,
        mut index: usize,
    ) -> std___cpp2rust_deque_iterator_int__false_ {
        let this = this.as_ptr() as *const std_deque_int__std_allocator_int__;
        return {
            let mut __v: std___cpp2rust_deque_iterator_int__false_ =
                ZeroInitialization::zero_init();
            std___cpp2rust_deque_iterator_int__false_::constructor_2(
                &raw mut __v,
                (*this).slots_,
                ((*this).capacity_).wrapping_sub(1_usize),
                ((*this).first_).wrapping_add(index),
            );
            __v
        };
    }
    unsafe fn __const_iterator(
        this: LvalueRef<Const<Self>>,
        mut index: usize,
    ) -> std___cpp2rust_deque_iterator_int__true_ {
        let this = this.as_ptr() as *const std_deque_int__std_allocator_int__;
        return {
            let mut __v: std___cpp2rust_deque_iterator_int__true_ = ZeroInitialization::zero_init();
            std___cpp2rust_deque_iterator_int__true_::constructor_2(
                &raw mut __v,
                (*this).slots_,
                ((*this).capacity_).wrapping_sub(1_usize),
                ((*this).first_).wrapping_add(index),
            );
            __v
        };
    }
    unsafe fn __reserve_one(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std_deque_int__std_allocator_int__;
        if ((*this).size_) < ((*this).capacity_) {
            return;
        }
        let mut capacity: usize = if ((*this).capacity_) == (0_usize) {
            8_usize
        } else {
            ((*this).capacity_).wrapping_mul(2_usize)
        };
        let mut slots: *mut *mut i32 = Box::leak(
            (0..checked_array_size_51(capacity))
                .map(|_| std::ptr::null_mut())
                .collect::<Box<[*mut i32]>>(),
        )
        .as_mut_ptr();
        {
            let mut i: usize = 0_usize;
            'loop_: while (i) < ((*this).size_) {
                'for_body: {
                    (*slots.offset((i) as isize)) = *(*this).slots_.offset(
                        ((((*this).first_).wrapping_add(i))
                            & (((*this).capacity_).wrapping_sub(1_usize)))
                            as isize,
                    );
                }
                i.prefix_inc();
            }
        }
        {
            let __p = (*this).slots_;
            if !__p.is_null() {
                ::std::mem::drop(Box::from_raw(::std::slice::from_raw_parts_mut(
                    __p,
                    libcc2rs::malloc_usable_size(__p as *mut ::libc::c_void)
                        / ::std::mem::size_of::<*mut i32>(),
                )))
            }
        };
        (*this).slots_ = slots;
        (*this).capacity_ = capacity;
        (*this).first_ = 0_usize;
    }
    unsafe fn __link_back(this: LvalueRef<Self>, mut value: *mut i32) {
        let this = this.as_ptr() as *mut std_deque_int__std_allocator_int__;
        std_deque_int__std_allocator_int__::__reserve_one(LvalueRef::bind(this));
        (*(*this).slots_.offset(
            ((((*this).first_).wrapping_add((*this).size_))
                & (((*this).capacity_).wrapping_sub(1_usize))) as isize,
        )) = value;
        (*this).size_.prefix_inc();
    }
    pub unsafe fn assign_15_class_std___cpp2rust_deque_iterator_int__true__0(
        this: LvalueRef<Self>,
        mut first: std___cpp2rust_deque_iterator_int__true_,
        mut last: std___cpp2rust_deque_iterator_int__true_,
    ) {
        let this = this.as_ptr() as *mut std_deque_int__std_allocator_int__;
        let mut assigned: usize = 0_usize;
        'loop_: while ((assigned) < ((*this).size_))
            && (!({
                let _a: *const std___cpp2rust_deque_iterator_int__true_ = &first;
                operator_eq_43(LvalueRef::bind(_a), LvalueRef::bind(&last))
            }))
        {
            (*((std_deque_int__std_allocator_int__::operator_index_37(
                LvalueRef::bind(&raw mut (*this)),
                assigned,
            ))
            .as_ptr() as *mut i32)) = *((std___cpp2rust_deque_iterator_int__true_::operator_deref(
                LvalueRef::bind(&raw const first),
            ))
            .as_ptr() as *const i32);
            assigned.prefix_inc();
            std___cpp2rust_deque_iterator_int__true_::operator_inc_7(LvalueRef::bind(
                &raw mut first,
            ));
        }
        'loop_: while ((*this).size_) > (assigned) {
            std_deque_int__std_allocator_int__::pop_back(LvalueRef::bind(this));
        }
        std_deque_int__std_allocator_int__::__append_70_class_std___cpp2rust_deque_iterator_int__true_ ( LvalueRef::bind(this ) , first , last , ) ;
    }
    pub unsafe fn emplace_back_47(this: LvalueRef<Self>) -> LvalueRef<i32> {
        let this = this.as_ptr() as *mut std_deque_int__std_allocator_int__;
        {
            let __object = this;
            let _value: *mut i32 =
                std_deque_int__std_allocator_int__::__new_63(LvalueRef::bind(this));
            std_deque_int__std_allocator_int__::__link_back(LvalueRef::bind(__object), _value)
        };
        return LvalueRef::bind(
            (std_deque_int__std_allocator_int__::back_43(LvalueRef::bind(this))).as_ptr()
                as *mut i32,
        );
    }
    unsafe fn __new_63_int(this: LvalueRef<Self>, args: RvalueRef<i32>) -> *mut i32 {
        let this = this.as_ptr() as *mut std_deque_int__std_allocator_int__;
        let args = args.as_ptr() as *mut i32;
        return __cpp2rust_new_element_17(
            LvalueRef::bind(&(*this).allocator_),
            RvalueRef::bind(args),
        );
    }
    unsafe fn __new_63(this: LvalueRef<Self>) -> *mut i32 {
        let this = this.as_ptr() as *mut std_deque_int__std_allocator_int__;
        return __cpp2rust_new_element_18(LvalueRef::bind(&(*this).allocator_));
    }
    unsafe fn __new_63_const_int_ref(
        this: LvalueRef<Self>,
        args: LvalueRef<Const<i32>>,
    ) -> *mut i32 {
        let this = this.as_ptr() as *mut std_deque_int__std_allocator_int__;
        let args = args.as_ptr() as *const i32;
        return __cpp2rust_new_element_19(
            LvalueRef::bind(&(*this).allocator_),
            LvalueRef::bind(args),
        );
    }
    unsafe fn __append_70_class_std___cpp2rust_deque_iterator_int__true_(
        this: LvalueRef<Self>,
        mut first: std___cpp2rust_deque_iterator_int__true_,
        mut last: std___cpp2rust_deque_iterator_int__true_,
    ) {
        let this = this.as_ptr() as *mut std_deque_int__std_allocator_int__;
        'loop_: while !({
            let _a: *const std___cpp2rust_deque_iterator_int__true_ = &first;
            operator_eq_43(LvalueRef::bind(_a), LvalueRef::bind(&last))
        }) {
            std_deque_int__std_allocator_int__::push_back_45(
                LvalueRef::bind(this),
                LvalueRef::bind(
                    &(*((std___cpp2rust_deque_iterator_int__true_::operator_deref(LvalueRef::bind(
                        &raw const first,
                    )))
                    .as_ptr() as *const i32)),
                ),
            );
            std___cpp2rust_deque_iterator_int__true_::operator_inc_7(LvalueRef::bind(
                &raw mut first,
            ));
        }
    }
}
impl Destructible for std_deque_int__std_allocator_int__ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std_deque_int__std_allocator_int__;
        std_deque_int__std_allocator_int__::clear(LvalueRef::bind(this));
        {
            let __p = (*this).slots_;
            if !__p.is_null() {
                ::std::mem::drop(Box::from_raw(::std::slice::from_raw_parts_mut(
                    __p,
                    libcc2rs::malloc_usable_size(__p as *mut ::libc::c_void)
                        / ::std::mem::size_of::<*mut i32>(),
                )))
            }
        };
        Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).allocator_));
    }
}
impl CopyAssignable for std_deque_int__std_allocator_int__ {
    unsafe fn copy_assign(
        this: LvalueRef<Self>,
        other: LvalueRef<Const<std_deque_int__std_allocator_int__>>,
    ) -> LvalueRef<std_deque_int__std_allocator_int__> {
        let this = this.as_ptr() as *mut std_deque_int__std_allocator_int__;
        let other = other.as_ptr() as *const std_deque_int__std_allocator_int__;
        if ((this).cast_const()) != (other) {
            if {
                let _a: *const CxxAllocator<i32> = &(*this).allocator_;
                let _b: *const CxxAllocator<i32> = &(*other).allocator_;
                __cpp2rust_replaces_allocator_37(LvalueRef::bind(_a), LvalueRef::bind(_b))
            } {
                std_deque_int__std_allocator_int__::clear(LvalueRef::bind(this));
            }
            ({
                let _allocator: *mut CxxAllocator<i32> = &mut (*this).allocator_;
                let _other: *const CxxAllocator<i32> = &(*other).allocator_;
                __cpp2rust_copy_allocator_38(LvalueRef::bind(_allocator), LvalueRef::bind(_other))
            });
            {
                let __object = this;
                let _first: std___cpp2rust_deque_iterator_int__true_ =
                    std_deque_int__std_allocator_int__::begin_20(LvalueRef::bind(
                        &raw const (*other),
                    ));
                let _last: std___cpp2rust_deque_iterator_int__true_ =
                    std_deque_int__std_allocator_int__::end_23(LvalueRef::bind(
                        &raw const (*other),
                    ));
                std_deque_int__std_allocator_int__::assign_15_class_std___cpp2rust_deque_iterator_int__true__0 ( LvalueRef::bind(__object) , _first , _last , )
            };
        }
        return LvalueRef::bind(&mut (*this));
    }
}
impl MoveAssignable for std_deque_int__std_allocator_int__ {
    unsafe fn move_assign(
        this: LvalueRef<Self>,
        other: RvalueRef<std_deque_int__std_allocator_int__>,
    ) -> LvalueRef<std_deque_int__std_allocator_int__> {
        let this = this.as_ptr() as *mut std_deque_int__std_allocator_int__;
        let other = other.as_ptr() as *mut std_deque_int__std_allocator_int__;
        if (this) != (other) {
            std_deque_int__std_allocator_int__::clear(LvalueRef::bind(this));
            if {
                let _a: *const CxxAllocator<i32> = &(*this).allocator_;
                let _b: *const CxxAllocator<i32> = &(*other).allocator_;
                __cpp2rust_takes_memory_31(LvalueRef::bind(_a), LvalueRef::bind(_b))
            } {
                {
                    let _allocator: *mut CxxAllocator<i32> = &mut (*this).allocator_;
                    let _other: *mut CxxAllocator<i32> = &mut (*other).allocator_;
                    __cpp2rust_move_allocator_34(
                        LvalueRef::bind(_allocator),
                        LvalueRef::bind(_other),
                    )
                };
                std_deque_int__std_allocator_int__::__swap(
                    LvalueRef::bind(this),
                    LvalueRef::bind(other),
                );
            } else {
                std_deque_int__std_allocator_int__::__take(
                    LvalueRef::bind(this),
                    LvalueRef::bind(other),
                );
            }
        }
        return LvalueRef::bind(&mut (*this));
    }
}
pub unsafe fn operator_eq_52(
    a: LvalueRef<Const<std_deque_int__std_allocator_int__>>,
    b: LvalueRef<Const<std_deque_int__std_allocator_int__>>,
) -> bool {
    let a = a.as_ptr() as *const std_deque_int__std_allocator_int__;
    let b = b.as_ptr() as *const std_deque_int__std_allocator_int__;
    return ((std_deque_int__std_allocator_int__::size(LvalueRef::bind(&raw const (*a))))
        == (std_deque_int__std_allocator_int__::size(LvalueRef::bind(&raw const (*b)))))
        && (__cpp2rust_equal_42(LvalueRef::bind(a), LvalueRef::bind(b)));
}
pub unsafe fn operator_cmp_53(
    a: LvalueRef<Const<std_deque_int__std_allocator_int__>>,
    b: LvalueRef<Const<std_deque_int__std_allocator_int__>>,
) -> libcc2rs::StrongOrdering {
    let a = a.as_ptr() as *const std_deque_int__std_allocator_int__;
    let b = b.as_ptr() as *const std_deque_int__std_allocator_int__;
    return __cpp2rust_compare_45(LvalueRef::bind(a), LvalueRef::bind(b));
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
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_list_link {
    pub next: *mut std___cpp2rust_list_link,
    pub previous: *mut std___cpp2rust_list_link,
}
impl std___cpp2rust_list_link {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
}
impl Default for std___cpp2rust_list_link {
    fn default() -> Self {
        unsafe {
            std___cpp2rust_list_link {
                next: std::ptr::null_mut(),
                previous: std::ptr::null_mut(),
            }
        }
    }
}
impl std___cpp2rust_list_node_int_ {
    pub unsafe fn constructor_1_1(this: *mut Self, args: LvalueRef<Const<i32>>) {
        let args = args.as_ptr() as *const i32;
        (&raw mut (*this).__base).write(<std___cpp2rust_list_link>::default());
        (&raw mut (*this).value).write(*args);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_list_node_int_ {
    pub __base: std___cpp2rust_list_link,
    pub value: i32,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_list_iterator_int__false_ {
    pub __link_: *mut std___cpp2rust_list_link,
}
impl std___cpp2rust_list_iterator_int__false_ {
    pub unsafe fn constructor_2(this: *mut Self, mut link: *mut std___cpp2rust_list_link) {
        (&raw mut (*this).__link_).write(link);
    }
    pub unsafe fn operator_deref(this: LvalueRef<Const<Self>>) -> LvalueRef<i32> {
        let this = this.as_ptr() as *const std___cpp2rust_list_iterator_int__false_;
        return LvalueRef::bind(
            &mut (*(derived_ptr!((*this).__link_, std___cpp2rust_list_node_int_, __base)
                as *mut std___cpp2rust_list_node_int_))
                .value,
        );
    }
    pub unsafe fn operator_inc_6(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std___cpp2rust_list_iterator_int__false_> {
        let this = this.as_ptr() as *mut std___cpp2rust_list_iterator_int__false_;
        (*this).__link_ = (*(*this).__link_).next;
        return LvalueRef::bind(&mut (*this));
    }
}
impl IteratorTraits for std___cpp2rust_list_iterator_int__false_ {
    type DifferenceType = isize;
    type ValueType = i32;
    type Pointer = *mut i32;
    type Reference = LvalueRef<i32>;
    type IteratorCategory = BidirectionalIteratorTag;
}
impl std___cpp2rust_list_iterator_int__true_ {
    pub unsafe fn constructor_3_1(
        this: *mut Self,
        other: LvalueRef<Const<std___cpp2rust_list_iterator_int__false_>>,
    ) {
        let other = other.as_ptr() as *const std___cpp2rust_list_iterator_int__false_;
        (&raw mut (*this).__link_).write((*other).__link_);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_list_iterator_int__true_ {
    pub __link_: *mut std___cpp2rust_list_link,
}
impl std___cpp2rust_list_iterator_int__true_ {
    pub unsafe fn operator_inc_6(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std___cpp2rust_list_iterator_int__true_> {
        let this = this.as_ptr() as *mut std___cpp2rust_list_iterator_int__true_;
        (*this).__link_ = (*(*this).__link_).next;
        return LvalueRef::bind(&mut (*this));
    }
}
impl IteratorTraits for std___cpp2rust_list_iterator_int__true_ {
    type DifferenceType = isize;
    type ValueType = i32;
    type Pointer = *const i32;
    type Reference = LvalueRef<Const<i32>>;
    type IteratorCategory = BidirectionalIteratorTag;
}
pub unsafe fn operator_eq_55(
    a: LvalueRef<Const<std___cpp2rust_list_iterator_int__true_>>,
    b: LvalueRef<Const<std___cpp2rust_list_iterator_int__true_>>,
) -> bool {
    let a = a.as_ptr() as *const std___cpp2rust_list_iterator_int__true_;
    let b = b.as_ptr() as *const std___cpp2rust_list_iterator_int__true_;
    return ((*a).__link_) == ((*b).__link_);
}
pub unsafe fn operator_eq_56(
    a: LvalueRef<Const<std___cpp2rust_list_iterator_int__false_>>,
    b: LvalueRef<Const<std___cpp2rust_list_iterator_int__false_>>,
) -> bool {
    let a = a.as_ptr() as *const std___cpp2rust_list_iterator_int__false_;
    let b = b.as_ptr() as *const std___cpp2rust_list_iterator_int__false_;
    return ((*a).__link_) == ((*b).__link_);
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(CppRecord)]
pub struct std_list_int__std_allocator_int__ {
    end_: *mut std___cpp2rust_list_link,
    size_: usize,
    allocator_: CxxAllocator<i32>,
}
impl std_list_int__std_allocator_int__ {
    pub unsafe fn constructor_2(this: *mut Self, allocator: LvalueRef<Const<CxxAllocator<i32>>>) {
        let allocator = allocator.as_ptr() as *const CxxAllocator<i32>;
        (&raw mut (*this).end_).write(Box::leak(Box::<std___cpp2rust_list_link>::new(
            <std___cpp2rust_list_link>::default(),
        )) as *mut std___cpp2rust_list_link);
        (&raw mut (*this).size_).write(0_usize);
        (&raw mut (*this).allocator_).write(Default::default());
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).allocator_));
            }
        });
        std_list_int__std_allocator_int__::__reset(LvalueRef::bind(this));
    }
    pub unsafe fn constructor_6(
        this: *mut Self,
        values: ParameterObject<CxxInitializerList<i32>>,
        allocator: LvalueRef<Const<CxxAllocator<i32>>>,
    ) {
        let values = values.as_ptr() as *mut CxxInitializerList<i32>;
        let allocator = allocator.as_ptr() as *const CxxAllocator<i32>;
        (&raw mut (*this).end_).write(Box::leak(Box::<std___cpp2rust_list_link>::new(
            <std___cpp2rust_list_link>::default(),
        )) as *mut std___cpp2rust_list_link);
        (&raw mut (*this).size_).write(0_usize);
        (&raw mut (*this).allocator_).write(Default::default());
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).allocator_));
            }
        });
        std_list_int__std_allocator_int__::__reset(LvalueRef::bind(this));
        {
            temporary!(__tmp_12: std___cpp2rust_list_iterator_int__false_ = ZeroInitialization::zero_init());
            {
                let __object = this;
                let _position: std___cpp2rust_list_iterator_int__true_ = {
                    let mut __v: std___cpp2rust_list_iterator_int__true_ =
                        ZeroInitialization::zero_init();
                    std___cpp2rust_list_iterator_int__true_::constructor_3_1(
                        &raw mut __v,
                        LvalueRef::bind(temporary!(
                            __tmp_12 =
                                std_list_int__std_allocator_int__::end_22(LvalueRef::bind(this),)
                        )),
                    );
                    __v
                };
                let _first: *const i32 = (*values).begin();
                let _last: *const i32 = (*values).end();
                std_list_int__std_allocator_int__::insert_52_const_int_ptr_0(
                    LvalueRef::bind(__object),
                    _position,
                    _first,
                    _last,
                )
            }
        };
    }
    pub unsafe fn begin_19(this: LvalueRef<Self>) -> std___cpp2rust_list_iterator_int__false_ {
        let this = this.as_ptr() as *mut std_list_int__std_allocator_int__;
        return {
            let mut __v: std___cpp2rust_list_iterator_int__false_ = ZeroInitialization::zero_init();
            std___cpp2rust_list_iterator_int__false_::constructor_2(
                &raw mut __v,
                (*(*this).end_).next,
            );
            __v
        };
    }
    pub unsafe fn end_22(this: LvalueRef<Self>) -> std___cpp2rust_list_iterator_int__false_ {
        let this = this.as_ptr() as *mut std_list_int__std_allocator_int__;
        return {
            let mut __v: std___cpp2rust_list_iterator_int__false_ = ZeroInitialization::zero_init();
            std___cpp2rust_list_iterator_int__false_::constructor_2(&raw mut __v, (*this).end_);
            __v
        };
    }
    pub unsafe fn empty(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.as_ptr() as *const std_list_int__std_allocator_int__;
        return ((*this).size_) == (0_usize);
    }
    pub unsafe fn size(this: LvalueRef<Const<Self>>) -> usize {
        let this = this.as_ptr() as *const std_list_int__std_allocator_int__;
        return (*this).size_;
    }
    pub unsafe fn front_36(this: LvalueRef<Self>) -> LvalueRef<i32> {
        let this = this.as_ptr() as *mut std_list_int__std_allocator_int__;
        return LvalueRef::bind(
            &mut (*(derived_ptr!((*(*this).end_).next, std___cpp2rust_list_node_int_, __base)
                as *mut std___cpp2rust_list_node_int_))
                .value,
        );
    }
    pub unsafe fn clear(this: LvalueRef<Self>) {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.as_ptr() as *mut std_list_int__std_allocator_int__;
        let mut link: *mut std___cpp2rust_list_link = (*(*this).end_).next;
        'loop_: while (link) != ((*this).end_) {
            let mut next: *mut std___cpp2rust_list_link = (*link).next;
            std_list_int__std_allocator_int__::__delete(
                LvalueRef::bind(this),
                derived_ptr!(link, std___cpp2rust_list_node_int_, __base)
                    as *mut std___cpp2rust_list_node_int_,
            );
            link = next;
        }
        std_list_int__std_allocator_int__::__reset(LvalueRef::bind(this));
    }
    pub unsafe fn splice_58(
        this: LvalueRef<Self>,
        mut position: std___cpp2rust_list_iterator_int__true_,
        other: LvalueRef<std_list_int__std_allocator_int__>,
    ) {
        let this = this.as_ptr() as *mut std_list_int__std_allocator_int__;
        let other = other.as_ptr() as *mut std_list_int__std_allocator_int__;
        if (this) != (other) {
            {
                temporary!(__tmp_13: std___cpp2rust_list_iterator_int__false_ = ZeroInitialization::zero_init());
                temporary!(__tmp_14: std___cpp2rust_list_iterator_int__false_ = ZeroInitialization::zero_init());
                {
                    let __object = this;
                    let _other: *mut std_list_int__std_allocator_int__ = other;
                    let _first: std___cpp2rust_list_iterator_int__true_ = {
                        let mut __v: std___cpp2rust_list_iterator_int__true_ =
                            ZeroInitialization::zero_init();
                        std___cpp2rust_list_iterator_int__true_::constructor_3_1(
                            &raw mut __v,
                            LvalueRef::bind(temporary!(
                                __tmp_13 = std_list_int__std_allocator_int__::begin_19(
                                    LvalueRef::bind(&raw mut (*other)),
                                )
                            )),
                        );
                        __v
                    };
                    let _last: std___cpp2rust_list_iterator_int__true_ = {
                        let mut __v: std___cpp2rust_list_iterator_int__true_ =
                            ZeroInitialization::zero_init();
                        std___cpp2rust_list_iterator_int__true_::constructor_3_1(
                            &raw mut __v,
                            LvalueRef::bind(temporary!(
                                __tmp_14 = std_list_int__std_allocator_int__::end_22(
                                    LvalueRef::bind(&raw mut (*other)),
                                )
                            )),
                        );
                        __v
                    };
                    std_list_int__std_allocator_int__::splice_62(
                        LvalueRef::bind(__object),
                        position,
                        LvalueRef::bind(_other),
                        _first,
                        _last,
                    )
                }
            };
        }
    }
    pub unsafe fn splice_60(
        this: LvalueRef<Self>,
        mut position: std___cpp2rust_list_iterator_int__true_,
        other: LvalueRef<std_list_int__std_allocator_int__>,
        mut element: std___cpp2rust_list_iterator_int__true_,
    ) {
        let this = this.as_ptr() as *mut std_list_int__std_allocator_int__;
        let other = other.as_ptr() as *mut std_list_int__std_allocator_int__;
        if ((position.__link_) != (element.__link_))
            && ((position.__link_) != ((*element.__link_).next))
        {
            {
                let __object = this;
                let _next: *mut std___cpp2rust_list_link = position.__link_;
                let _link: *mut std___cpp2rust_list_link = base_ptr!(
                    std_list_int__std_allocator_int__::__unlink(
                        LvalueRef::bind(&raw mut (*other)),
                        element.__link_,
                    ),
                    __base
                )
                    as *mut std___cpp2rust_list_link;
                std_list_int__std_allocator_int__::__link(LvalueRef::bind(__object), _next, _link)
            };
        }
    }
    pub unsafe fn splice_62(
        this: LvalueRef<Self>,
        mut position: std___cpp2rust_list_iterator_int__true_,
        other: LvalueRef<std_list_int__std_allocator_int__>,
        mut first: std___cpp2rust_list_iterator_int__true_,
        mut last: std___cpp2rust_list_iterator_int__true_,
    ) {
        let this = this.as_ptr() as *mut std_list_int__std_allocator_int__;
        let other = other.as_ptr() as *mut std_list_int__std_allocator_int__;
        if {
            let _a: *const std___cpp2rust_list_iterator_int__true_ = &position;
            operator_eq_55(LvalueRef::bind(_a), LvalueRef::bind(&last))
        } {
            return;
        }
        'loop_: while !({
            let _a: *const std___cpp2rust_list_iterator_int__true_ = &first;
            operator_eq_55(LvalueRef::bind(_a), LvalueRef::bind(&last))
        }) {
            let mut link: *mut std___cpp2rust_list_link = first.__link_;
            std___cpp2rust_list_iterator_int__true_::operator_inc_6(LvalueRef::bind(
                &raw mut first,
            ));
            std_list_int__std_allocator_int__::__link(
                LvalueRef::bind(this),
                position.__link_,
                base_ptr!(
                    std_list_int__std_allocator_int__::__unlink(
                        LvalueRef::bind(&raw mut (*other)),
                        link,
                    ),
                    __base
                ) as *mut std___cpp2rust_list_link,
            );
        }
    }
    unsafe fn __delete(this: LvalueRef<Self>, mut node: *mut std___cpp2rust_list_node_int_) {
        let this = this.as_ptr() as *mut std_list_int__std_allocator_int__;
        __cpp2rust_delete_22(LvalueRef::bind(&(*this).allocator_), node);
    }
    unsafe fn __reset(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std_list_int__std_allocator_int__;
        (*(*this).end_).next = (*this).end_;
        (*(*this).end_).previous = (*this).end_;
        (*this).size_ = 0_usize;
    }
    unsafe fn __link(
        this: LvalueRef<Self>,
        mut next: *mut std___cpp2rust_list_link,
        mut link: *mut std___cpp2rust_list_link,
    ) -> std___cpp2rust_list_iterator_int__false_ {
        let this = this.as_ptr() as *mut std_list_int__std_allocator_int__;
        (*link).next = next;
        (*link).previous = (*next).previous;
        (*(*next).previous).next = link;
        (*next).previous = link;
        (*this).size_.prefix_inc();
        return {
            let mut __v: std___cpp2rust_list_iterator_int__false_ = ZeroInitialization::zero_init();
            std___cpp2rust_list_iterator_int__false_::constructor_2(&raw mut __v, link);
            __v
        };
    }
    unsafe fn __unlink(
        this: LvalueRef<Self>,
        mut link: *mut std___cpp2rust_list_link,
    ) -> *mut std___cpp2rust_list_node_int_ {
        let this = this.as_ptr() as *mut std_list_int__std_allocator_int__;
        (*(*link).previous).next = (*link).next;
        (*(*link).next).previous = (*link).previous;
        (*this).size_.prefix_dec();
        return derived_ptr!(link, std___cpp2rust_list_node_int_, __base)
            as *mut std___cpp2rust_list_node_int_;
    }
    pub unsafe fn insert_52_const_int_ptr_0(
        this: LvalueRef<Self>,
        mut position: std___cpp2rust_list_iterator_int__true_,
        mut first: *const i32,
        mut last: *const i32,
    ) -> std___cpp2rust_list_iterator_int__false_ {
        let this = this.as_ptr() as *mut std_list_int__std_allocator_int__;
        let mut before: *mut std___cpp2rust_list_link = (*position.__link_).previous;
        'loop_: while (first) != (last) {
            {
                let __object = this;
                let _link: *mut std___cpp2rust_list_link = base_ptr!(
                    std_list_int__std_allocator_int__::__new_75_const_int_ref(
                        LvalueRef::bind(this),
                        LvalueRef::bind(&(*first)),
                    ),
                    __base
                )
                    as *mut std___cpp2rust_list_link;
                std_list_int__std_allocator_int__::__link(
                    LvalueRef::bind(__object),
                    position.__link_,
                    _link,
                )
            };
            first.prefix_inc();
        }
        return {
            let mut __v: std___cpp2rust_list_iterator_int__false_ = ZeroInitialization::zero_init();
            std___cpp2rust_list_iterator_int__false_::constructor_2(&raw mut __v, (*before).next);
            __v
        };
    }
    pub unsafe fn merge_70_struct_Throws(
        this: LvalueRef<Self>,
        other: LvalueRef<std_list_int__std_allocator_int__>,
        mut compare: Throws,
    ) {
        let this = this.as_ptr() as *mut std_list_int__std_allocator_int__;
        let other = other.as_ptr() as *mut std_list_int__std_allocator_int__;
        if (this) == (other) {
            return;
        }
        let mut position: std___cpp2rust_list_iterator_int__false_ =
            std_list_int__std_allocator_int__::begin_19(LvalueRef::bind(this));
        'loop_: while {
            temporary!(__tmp_15: std___cpp2rust_list_iterator_int__false_ = ZeroInitialization::zero_init());
            (!({
                let _a: *const std___cpp2rust_list_iterator_int__false_ = &position;
                temporary!(
                    __tmp_15 = std_list_int__std_allocator_int__::end_22(LvalueRef::bind(this),)
                );
                operator_eq_56(LvalueRef::bind(_a), LvalueRef::bind(&mut __tmp_15))
            })) && (!(std_list_int__std_allocator_int__::empty(LvalueRef::bind(
                &raw const (*other),
            ))))
        } {
            if Throws::operator_call(
                LvalueRef::bind(&raw const compare),
                *((std_list_int__std_allocator_int__::front_36(LvalueRef::bind(&raw mut (*other))))
                    .as_ptr() as *mut i32),
                *((std___cpp2rust_list_iterator_int__false_::operator_deref(LvalueRef::bind(
                    &raw const position,
                )))
                .as_ptr() as *mut i32),
            ) {
                {
                    temporary!(__tmp_16: std___cpp2rust_list_iterator_int__false_ = ZeroInitialization::zero_init());
                    {
                        let __object = this;
                        let _other: *mut std_list_int__std_allocator_int__ = other;
                        let _element: std___cpp2rust_list_iterator_int__true_ = {
                            let mut __v: std___cpp2rust_list_iterator_int__true_ =
                                ZeroInitialization::zero_init();
                            std___cpp2rust_list_iterator_int__true_::constructor_3_1(
                                &raw mut __v,
                                LvalueRef::bind(temporary!(
                                    __tmp_16 = std_list_int__std_allocator_int__::begin_19(
                                        LvalueRef::bind(&raw mut (*other)),
                                    )
                                )),
                            );
                            __v
                        };
                        std_list_int__std_allocator_int__::splice_60(
                            LvalueRef::bind(__object),
                            {
                                let mut __v: std___cpp2rust_list_iterator_int__true_ =
                                    ZeroInitialization::zero_init();
                                std___cpp2rust_list_iterator_int__true_::constructor_3_1(
                                    &raw mut __v,
                                    LvalueRef::bind(&position),
                                );
                                __v
                            },
                            LvalueRef::bind(_other),
                            _element,
                        )
                    }
                };
            } else {
                std___cpp2rust_list_iterator_int__false_::operator_inc_6(LvalueRef::bind(
                    &raw mut position,
                ));
            }
        }
        {
            temporary!(__tmp_17: std___cpp2rust_list_iterator_int__false_ = ZeroInitialization::zero_init());
            {
                let __object = this;
                let _position: std___cpp2rust_list_iterator_int__true_ = {
                    let mut __v: std___cpp2rust_list_iterator_int__true_ =
                        ZeroInitialization::zero_init();
                    std___cpp2rust_list_iterator_int__true_::constructor_3_1(
                        &raw mut __v,
                        LvalueRef::bind(temporary!(
                            __tmp_17 =
                                std_list_int__std_allocator_int__::end_22(LvalueRef::bind(this),)
                        )),
                    );
                    __v
                };
                std_list_int__std_allocator_int__::splice_58(
                    LvalueRef::bind(__object),
                    _position,
                    LvalueRef::bind(other),
                )
            }
        };
    }
    pub unsafe fn sort_73_struct_Throws(this: LvalueRef<Self>, mut compare: Throws) {
        let this = this.as_ptr() as *mut std_list_int__std_allocator_int__;
        if ((*this).size_) < (2_usize) {
            return;
        }
        object!(
            half,
            std_list_int__std_allocator_int__::constructor_2(LvalueRef::bind(&(*this).allocator_))
        );
        let mut middle: std___cpp2rust_list_iterator_int__false_ =
            std_list_int__std_allocator_int__::begin_19(LvalueRef::bind(this));
        {
            let mut i: usize = ((*this).size_).wrapping_div(2_usize);
            'loop_: while (i) > (0_usize) {
                'for_body: {
                    std___cpp2rust_list_iterator_int__false_::operator_inc_6(LvalueRef::bind(
                        &raw mut middle,
                    ));
                }
                i.prefix_dec();
            }
        }
        {
            temporary!(__tmp_18: std___cpp2rust_list_iterator_int__false_ = ZeroInitialization::zero_init());
            temporary!(__tmp_19: std___cpp2rust_list_iterator_int__false_ = ZeroInitialization::zero_init());
            {
                let __object = &raw mut half;
                let _position: std___cpp2rust_list_iterator_int__true_ = {
                    let mut __v: std___cpp2rust_list_iterator_int__true_ =
                        ZeroInitialization::zero_init();
                    std___cpp2rust_list_iterator_int__true_::constructor_3_1(
                        &raw mut __v,
                        LvalueRef::bind(temporary!(
                            __tmp_18 = std_list_int__std_allocator_int__::end_22(LvalueRef::bind(
                                &raw mut half
                            ),)
                        )),
                    );
                    __v
                };
                let _other: *mut std_list_int__std_allocator_int__ = &mut (*this);
                let _last: std___cpp2rust_list_iterator_int__true_ = {
                    let mut __v: std___cpp2rust_list_iterator_int__true_ =
                        ZeroInitialization::zero_init();
                    std___cpp2rust_list_iterator_int__true_::constructor_3_1(
                        &raw mut __v,
                        LvalueRef::bind(temporary!(
                            __tmp_19 =
                                std_list_int__std_allocator_int__::end_22(LvalueRef::bind(this),)
                        )),
                    );
                    __v
                };
                std_list_int__std_allocator_int__::splice_62(
                    LvalueRef::bind(__object),
                    _position,
                    LvalueRef::bind(_other),
                    {
                        let mut __v: std___cpp2rust_list_iterator_int__true_ =
                            ZeroInitialization::zero_init();
                        std___cpp2rust_list_iterator_int__true_::constructor_3_1(
                            &raw mut __v,
                            LvalueRef::bind(&middle),
                        );
                        __v
                    },
                    _last,
                )
            }
        };
        let mut rest: Rest_57 = Rest_57 {
            self_: &mut (*this),
            half: &mut half,
        };
        let _dtor_rest = DestroyGuard::new(&raw mut rest);
        std_list_int__std_allocator_int__::sort_73_struct_Throws(LvalueRef::bind(this), compare);
        std_list_int__std_allocator_int__::sort_73_struct_Throws(
            LvalueRef::bind(&raw mut half),
            compare,
        );
        std_list_int__std_allocator_int__::merge_70_struct_Throws(
            LvalueRef::bind(this),
            LvalueRef::bind(&mut half),
            compare,
        );
    }
    unsafe fn __new_75_const_int_ref(
        this: LvalueRef<Self>,
        args: LvalueRef<Const<i32>>,
    ) -> *mut std___cpp2rust_list_node_int_ {
        let this = this.as_ptr() as *mut std_list_int__std_allocator_int__;
        let args = args.as_ptr() as *const i32;
        return __cpp2rust_new_node_10(LvalueRef::bind(&(*this).allocator_), LvalueRef::bind(args));
    }
}
impl Destructible for std_list_int__std_allocator_int__ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std_list_int__std_allocator_int__;
        std_list_int__std_allocator_int__::clear(LvalueRef::bind(this));
        {
            let __p = (*this).end_;
            if !__p.is_null() {
                ::std::mem::drop(Box::from_raw(__p))
            }
        };
        Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).allocator_));
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(
    Clone, VaArg, CppRecord, TriviallyDefaultConstructible, CopyAssignable, MoveAssignable,
)]
pub struct Rest_57 {
    pub self_: *mut std_list_int__std_allocator_int__,
    pub half: *mut std_list_int__std_allocator_int__,
}
impl Destructible for Rest_57 {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.as_ptr() as *mut Rest_57;
        {
            temporary!(__tmp_20: std___cpp2rust_list_iterator_int__false_ = ZeroInitialization::zero_init());
            {
                let __object = &raw mut (*(*this).self_);
                let _position: std___cpp2rust_list_iterator_int__true_ = {
                    let mut __v: std___cpp2rust_list_iterator_int__true_ =
                        ZeroInitialization::zero_init();
                    std___cpp2rust_list_iterator_int__true_::constructor_3_1(
                        &raw mut __v,
                        LvalueRef::bind(temporary!(
                            __tmp_20 = std_list_int__std_allocator_int__::end_22(LvalueRef::bind(
                                &raw mut (*(*this).self_)
                            ),)
                        )),
                    );
                    __v
                };
                let _other: *mut std_list_int__std_allocator_int__ = (*this).half;
                std_list_int__std_allocator_int__::splice_58(
                    LvalueRef::bind(__object),
                    _position,
                    LvalueRef::bind(_other),
                )
            }
        };
    }
}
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
impl std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char____ { pub unsafe fn constructor_1_1(this: *mut Self, args: LvalueRef<Const<(i32, Vec<libc::c_char>) >>, ) { let args =  args.as_ptr() as *const (i32, Vec<libc::c_char>)  ; (&raw mut (*this).__base).write(<std___cpp2rust_tree_link >::default() ); Constructor::construct( &raw mut (*this).value , ((args ).bind_lvalue_const(),)) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).value));
 } }); } }
impl std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char____ { pub unsafe fn constructor_1_3(this: *mut Self, args: RvalueRef<(i32, Vec<libc::c_char>) >, ) { let args =  args.as_ptr() as *mut (i32, Vec<libc::c_char>)  ; (&raw mut (*this).__base).write(<std___cpp2rust_tree_link >::default() ); move_keyed_pair( &raw mut (*this).value , (args ).bind_rvalue()) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).value));
 } }); } }
impl std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char____ { pub unsafe fn constructor_2_2(this: *mut Self, mut _a0: std___cpp2rust_mapped , key: RvalueRef<i32 >, args: *const [ libc::c_char ; 2] , ) { let key =  key.as_ptr() as *mut i32  ; (&raw mut (*this).__base).write(<std___cpp2rust_tree_link >::default() ); { (&raw mut (*&raw mut (*this).value).0).write(  * key   ) ;
(&raw mut (*&raw mut (*this).value).1).write({ let mut __tmp_21 = { ( * args ) .as_ptr()  }; std::slice::from_raw_parts( __tmp_21  , (0..).take_while(|&i| *(__tmp_21 ).add(i) != 0).count() + 1).to_vec() } ) ;
} ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).value));
 } }); } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, Destructible, CopyAssignable, MoveAssignable)]
pub struct std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char____
{
    pub __base: std___cpp2rust_tree_link,
    pub value: (i32, Vec<libc::c_char>),
}
impl std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char____ { pub unsafe fn constructor_6(this: *mut Self, _a0: RvalueRef<std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char____ >, ) { let _a0 =  _a0.as_ptr() as *mut std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char____  ; (&raw mut (*this).__base).write(( * _a0 ) . __base ); move_keyed_pair( &raw mut (*this).value , (& mut ( * _a0 ) . value ).bind_rvalue()) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).value));
 } }); } }
impl std___cpp2rust_tree_node_int_ {
    pub unsafe fn constructor_1_1(this: *mut Self, args: LvalueRef<Const<i32>>) {
        let args = args.as_ptr() as *const i32;
        (&raw mut (*this).__base).write(<std___cpp2rust_tree_link>::default());
        (&raw mut (*this).value).write(*args);
    }
}
impl std___cpp2rust_tree_node_int_ {
    pub unsafe fn constructor_1_2(this: *mut Self, args: RvalueRef<i32>) {
        let args = args.as_ptr() as *mut i32;
        (&raw mut (*this).__base).write(<std___cpp2rust_tree_link>::default());
        (&raw mut (*this).value).write(*args);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_tree_node_int_ {
    pub __base: std___cpp2rust_tree_link,
    pub value: i32,
}
pub unsafe fn __cpp2rust_tree_next_58(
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
pub unsafe fn __cpp2rust_tree_previous_59(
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
pub unsafe fn __cpp2rust_tree_replace_60(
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
pub unsafe fn __cpp2rust_tree_rotate_left_61(
    mut header: *mut std___cpp2rust_tree_link,
    mut link: *mut std___cpp2rust_tree_link,
) {
    let mut up: *mut std___cpp2rust_tree_link = (*link).right;
    (*link).right = (*up).left;
    if !(((*up).left).is_null()) {
        (*(*up).left).parent = link;
    }
    __cpp2rust_tree_replace_60(header, link, up);
    (*up).left = link;
    (*link).parent = up;
}
pub unsafe fn __cpp2rust_tree_rotate_right_62(
    mut header: *mut std___cpp2rust_tree_link,
    mut link: *mut std___cpp2rust_tree_link,
) {
    let mut up: *mut std___cpp2rust_tree_link = (*link).left;
    (*link).left = (*up).right;
    if !(((*up).right).is_null()) {
        (*(*up).right).parent = link;
    }
    __cpp2rust_tree_replace_60(header, link, up);
    (*up).right = link;
    (*link).parent = up;
}
pub unsafe fn __cpp2rust_tree_insert_63(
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
                __cpp2rust_tree_rotate_left_61(header, parent);
                link = parent;
                parent = (*link).parent;
            }
            (*parent).red = false;
            (*grandparent).red = true;
            __cpp2rust_tree_rotate_right_62(header, grandparent);
        } else {
            if (link) == ((*parent).left) {
                __cpp2rust_tree_rotate_right_62(header, parent);
                link = parent;
                parent = (*link).parent;
            }
            (*parent).red = false;
            (*grandparent).red = true;
            __cpp2rust_tree_rotate_left_61(header, grandparent);
        }
    }
    (*(*header).parent).red = false;
}
pub unsafe fn __cpp2rust_tree_is_black_64(mut link: *const std___cpp2rust_tree_link) -> bool {
    return ((link).is_null()) || (!((*link).red));
}
pub unsafe fn __cpp2rust_tree_erase_65(
    mut header: *mut std___cpp2rust_tree_link,
    mut link: *mut std___cpp2rust_tree_link,
) {
    if (link) == ((*header).left) {
        (*header).left = if ((*header).left) == ((*header).right) {
            header
        } else {
            __cpp2rust_tree_next_58(link)
        };
        if ((*header).left) == (header) {
            (*header).right = header;
        }
    } else if (link) == ((*header).right) {
        (*header).right = __cpp2rust_tree_previous_59(link);
    }
    let mut child: *mut std___cpp2rust_tree_link = std::ptr::null_mut();
    let mut parent: *mut std___cpp2rust_tree_link = std::ptr::null_mut();
    let mut was_black: bool = false;
    if (((*link).left).is_null()) || (((*link).right).is_null()) {
        child = if !(((*link).left).is_null()) {
            (*link).left
        } else {
            (*link).right
        };
        parent = (*link).parent;
        was_black = !((*link).red);
        __cpp2rust_tree_replace_60(header, link, child);
    } else {
        let mut next: *mut std___cpp2rust_tree_link = (*link).right;
        'loop_: while !(((*next).left).is_null()) {
            next = (*next).left;
        }
        child = (*next).right;
        was_black = !((*next).red);
        if ((*next).parent) == (link) {
            parent = next;
        } else {
            parent = (*next).parent;
            __cpp2rust_tree_replace_60(header, next, child);
            (*next).right = (*link).right;
            (*(*next).right).parent = next;
        }
        __cpp2rust_tree_replace_60(header, link, next);
        (*next).left = (*link).left;
        (*(*next).left).parent = next;
        (*next).red = (*link).red;
    }
    if !(was_black) {
        return;
    }
    'loop_: while ((child) != ((*header).parent))
        && (__cpp2rust_tree_is_black_64((child).cast_const()))
    {
        if (child) == ((*parent).left) {
            let mut sibling: *mut std___cpp2rust_tree_link = (*parent).right;
            if (*sibling).red {
                (*sibling).red = false;
                (*parent).red = true;
                __cpp2rust_tree_rotate_left_61(header, parent);
                sibling = (*parent).right;
            }
            if (__cpp2rust_tree_is_black_64(((*sibling).left).cast_const()))
                && (__cpp2rust_tree_is_black_64(((*sibling).right).cast_const()))
            {
                (*sibling).red = true;
                child = parent;
                parent = (*parent).parent;
                continue 'loop_;
            }
            if __cpp2rust_tree_is_black_64(((*sibling).right).cast_const()) {
                (*(*sibling).left).red = false;
                (*sibling).red = true;
                __cpp2rust_tree_rotate_right_62(header, sibling);
                sibling = (*parent).right;
            }
            (*sibling).red = (*parent).red;
            (*parent).red = false;
            (*(*sibling).right).red = false;
            __cpp2rust_tree_rotate_left_61(header, parent);
        } else {
            let mut sibling: *mut std___cpp2rust_tree_link = (*parent).left;
            if (*sibling).red {
                (*sibling).red = false;
                (*parent).red = true;
                __cpp2rust_tree_rotate_right_62(header, parent);
                sibling = (*parent).left;
            }
            if (__cpp2rust_tree_is_black_64(((*sibling).left).cast_const()))
                && (__cpp2rust_tree_is_black_64(((*sibling).right).cast_const()))
            {
                (*sibling).red = true;
                child = parent;
                parent = (*parent).parent;
                continue 'loop_;
            }
            if __cpp2rust_tree_is_black_64(((*sibling).left).cast_const()) {
                (*(*sibling).right).red = false;
                (*sibling).red = true;
                __cpp2rust_tree_rotate_left_61(header, sibling);
                sibling = (*parent).left;
            }
            (*sibling).red = (*parent).red;
            (*parent).red = false;
            (*(*sibling).left).red = false;
            __cpp2rust_tree_rotate_right_62(header, parent);
        }
        break;
    }
    if !((child).is_null()) {
        (*child).red = false;
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____false_
{
    pub __link_: *mut std___cpp2rust_tree_link,
}
impl std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____false_ { pub unsafe fn constructor_1(this: *mut Self, ) { this.write(<Self as Default>::default()); } pub unsafe fn constructor_2(this: *mut Self, mut link: *mut std___cpp2rust_tree_link , ) { (&raw mut (*this).__link_).write(link ); } pub unsafe fn operator_deref ( this: LvalueRef<Const<Self>> , ) -> LvalueRef<(i32, Vec<libc::c_char>) > { let this =  this.as_ptr() as *const std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____false_  ; return LvalueRef ::bind ( & mut ( * (derived_ptr!(( * this ) . __link_ , std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char____, __base) as *mut std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char____ ) ) . value ) ;
} pub unsafe fn operator_arrow ( this: LvalueRef<Const<Self>> , ) -> *mut (i32, Vec<libc::c_char>) { let this =  this.as_ptr() as *const std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____false_  ; return   & mut ( * (derived_ptr!(( * this ) . __link_ , std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char____, __base) as *mut std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char____ ) ) . value as *mut (i32, Vec<libc::c_char>)   ;
} pub unsafe fn operator_inc_6 ( this: LvalueRef<Self> , ) -> LvalueRef<std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____false_ > { let this =  this.as_ptr() as *mut std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____false_  ; ( * this ) . __link_ = __cpp2rust_tree_next_58 ( ( * this ) . __link_ , ) ;
return LvalueRef ::bind ( & mut ( * this ) ) ;
} pub unsafe fn operator_post_inc_7 ( this: LvalueRef<Self> , mut _a0 : i32 , ) -> std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____false_ { let this =  this.as_ptr() as *mut std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____false_  ; let mut old : std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____false_ =   * this   ;
;
;
( * this ) . __link_ = __cpp2rust_tree_next_58 ( ( * this ) . __link_ , ) ;
return old ;
} }
impl IteratorTraits for std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____false_ { type DifferenceType = isize ; type ValueType = (i32, Vec<libc::c_char>) ; type Pointer = *mut (i32, Vec<libc::c_char>) ; type Reference = LvalueRef<(i32, Vec<libc::c_char>) >; type IteratorCategory = BidirectionalIteratorTag ; }
impl Default for std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____false_ { fn default() -> Self { unsafe { std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____false_ { __link_ : std::ptr::null_mut() , } } } }
impl std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____true_ { pub unsafe fn constructor_3_1(this: *mut Self, other: LvalueRef<Const<std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____false_ >>, ) { let other =  other.as_ptr() as *const std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____false_  ; (&raw mut (*this).__link_).write(( * other ) . __link_ ); } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____true_
{
    pub __link_: *mut std___cpp2rust_tree_link,
}
impl std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____true_ { }
impl IteratorTraits for std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____true_ { type DifferenceType = isize ; type ValueType = (i32, Vec<libc::c_char>) ; type Pointer = *const (i32, Vec<libc::c_char>) ; type Reference = LvalueRef<Const<(i32, Vec<libc::c_char>) >>; type IteratorCategory = BidirectionalIteratorTag ; }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_tree_iterator_int__true_ {
    pub __link_: *mut std___cpp2rust_tree_link,
}
impl std___cpp2rust_tree_iterator_int__true_ {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn constructor_2(this: *mut Self, mut link: *mut std___cpp2rust_tree_link) {
        (&raw mut (*this).__link_).write(link);
    }
    pub unsafe fn operator_deref(this: LvalueRef<Const<Self>>) -> LvalueRef<Const<i32>> {
        let this = this.as_ptr() as *const std___cpp2rust_tree_iterator_int__true_;
        return LvalueRef::bind(
            &(*(derived_ptr!((*this).__link_, std___cpp2rust_tree_node_int_, __base)
                as *mut std___cpp2rust_tree_node_int_))
                .value,
        );
    }
    pub unsafe fn operator_inc_6(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std___cpp2rust_tree_iterator_int__true_> {
        let this = this.as_ptr() as *mut std___cpp2rust_tree_iterator_int__true_;
        (*this).__link_ = __cpp2rust_tree_next_58((*this).__link_);
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn operator_post_inc_7(
        this: LvalueRef<Self>,
        mut _a0: i32,
    ) -> std___cpp2rust_tree_iterator_int__true_ {
        let this = this.as_ptr() as *mut std___cpp2rust_tree_iterator_int__true_;
        let mut old: std___cpp2rust_tree_iterator_int__true_ = *this;
        (*this).__link_ = __cpp2rust_tree_next_58((*this).__link_);
        return old;
    }
}
impl IteratorTraits for std___cpp2rust_tree_iterator_int__true_ {
    type DifferenceType = isize;
    type ValueType = i32;
    type Pointer = *const i32;
    type Reference = LvalueRef<Const<i32>>;
    type IteratorCategory = BidirectionalIteratorTag;
}
impl Default for std___cpp2rust_tree_iterator_int__true_ {
    fn default() -> Self {
        unsafe {
            std___cpp2rust_tree_iterator_int__true_ {
                __link_: std::ptr::null_mut(),
            }
        }
    }
}
pub unsafe fn operator_eq_47(
    a: LvalueRef<Const<std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____false_ >>,
    b: LvalueRef<Const<std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____false_ >>,
) -> bool {
    let a =  a.as_ptr() as *const std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____false_  ;
    let b =  b.as_ptr() as *const std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____false_  ;
    return ((*a).__link_) == ((*b).__link_);
}
pub unsafe fn operator_eq_66(
    a: LvalueRef<Const<std___cpp2rust_tree_iterator_int__true_>>,
    b: LvalueRef<Const<std___cpp2rust_tree_iterator_int__true_>>,
) -> bool {
    let a = a.as_ptr() as *const std___cpp2rust_tree_iterator_int__true_;
    let b = b.as_ptr() as *const std___cpp2rust_tree_iterator_int__true_;
    return ((*a).__link_) == ((*b).__link_);
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord)]
pub struct std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char______true_
{
    header_: *mut std___cpp2rust_tree_link,
    size_: usize,
    compare_: std_less_int_,
    allocator_: CxxAllocator<(i32, Vec<libc::c_char>)>,
}
impl std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char______true_ { pub unsafe fn constructor_7(this: *mut Self, values: ParameterObject<CxxInitializerList<(i32, Vec<libc::c_char>)> >, ) { let values =  values.as_ptr() as *mut CxxInitializerList<(i32, Vec<libc::c_char>)>  ; (&raw mut (*this).header_).write( Box::leak(Box::<std___cpp2rust_tree_link >::new(<std___cpp2rust_tree_link >::default() )) as *mut std___cpp2rust_tree_link   ); (&raw mut (*this).size_).write(0_usize ); (&raw mut (*this).compare_).write(<std_less_int_ >::default() ); (&raw mut (*this).allocator_).write(CxxAllocator::zero_init() ); let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).allocator_));
 } }); std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char______true_::__reset ( LvalueRef::bind(this ) , ) ;
  { let _first: *const (i32, Vec<libc::c_char>)  = (  * values   ).begin() ; let _last: *const (i32, Vec<libc::c_char>)  = (  * values   ).end() ; std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char______true_::insert_43_const_struct_std_pair_const_int__class_std_basic_string_char____ptr_0 ( LvalueRef::bind(this ) , _first , _last , ) }   ;
} pub unsafe fn constructor_10(this: *mut Self, other: LvalueRef<Const<std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char______true_ >>, ) { let other =  other.as_ptr() as *const std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char______true_  ; (&raw mut (*this).header_).write( Box::leak(Box::<std___cpp2rust_tree_link >::new(<std___cpp2rust_tree_link >::default() )) as *mut std___cpp2rust_tree_link   ); (&raw mut (*this).size_).write(0_usize ); (&raw mut (*this).compare_).write(( * other ) . compare_ ); __cpp2rust_copied_26 ( &raw mut (*this).allocator_ , LvalueRef ::bind ( & ( * other ) . allocator_ ) , ) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).allocator_));
 } }); std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char______true_::__reset ( LvalueRef::bind(this ) , ) ;
std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char______true_::__copy_from ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
} pub unsafe fn constructor_12(this: *mut Self, other: RvalueRef<std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char______true_ >, ) { let other =  other.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char______true_  ; (&raw mut (*this).header_).write(( * other ) . header_ ); (&raw mut (*this).size_).write(( * other ) . size_ ); (&raw mut (*this).compare_).write(( * other ) . compare_ ); (&raw mut (*this).allocator_).write(Default::default() ); let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).allocator_));
 } }); ( * other ) . header_ =  Box::leak(Box::<std___cpp2rust_tree_link >::new(<std___cpp2rust_tree_link >::default() )) as *mut std___cpp2rust_tree_link   ;
std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char______true_::__reset ( LvalueRef::bind(&raw mut ( * other ) ) , ) ;
} pub unsafe fn begin_18 ( this: LvalueRef<Self> , ) -> std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____false_ { let this =  this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char______true_  ; return { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____false_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____false_::constructor_2(&raw mut __v, ( * ( * this ) . header_ ) . left ) ;
__v } ;
} pub unsafe fn end_21 ( this: LvalueRef<Self> , ) -> std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____false_ { let this =  this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char______true_  ; return { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____false_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____false_::constructor_2(&raw mut __v, ( * this ) . header_ ) ;
__v } ;
} pub unsafe fn size ( this: LvalueRef<Const<Self>> , ) -> usize { let this =  this.as_ptr() as *const std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char______true_  ; return ( * this ) . size_ ;
} pub unsafe fn clear ( this: LvalueRef<Self> , ) { let _noexcept = ::libcc2rs::NoExcept::new(); let this =  this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char______true_  ;   { let _link: *mut std___cpp2rust_tree_link  = ( * ( * this ) . header_ ) . parent ; std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char______true_::__destroy ( LvalueRef::bind(this ) , _link , ) }   ;
std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char______true_::__reset ( LvalueRef::bind(this ) , ) ;
} pub unsafe fn insert_37 ( this: LvalueRef<Self> , __return: *mut (std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____false_, bool) , value: LvalueRef<Const<(i32, Vec<libc::c_char>) >>, ) { let this =  this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char______true_  ; let value =  value.as_ptr() as *const (i32, Vec<libc::c_char>)  ; { let mut parent : *mut std___cpp2rust_tree_link = std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char______true_::__unique_parent ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind (  (std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_allocator_char___::key ( LvalueRef ::bind ( value ) , ) ).as_ptr() as *const i32   ) , ) ;
;
;
if ( parent ).is_null() { __return .write ( ( std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char______true_::lower_bound_60 ( LvalueRef::bind(this ) , LvalueRef ::bind (  (std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_allocator_char___::key ( LvalueRef ::bind ( value ) , ) ).as_ptr() as *const i32   ) , )  ,  false  ) ) ;
return ;
;
} __return .write ( (   { let __object = this ; let _node: *mut std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char____  = std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char______true_::__new_77_const_struct_std_pair_const_int__class_std_basic_string_char____ref ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind ( value ) , ) ; std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char______true_::__attach ( LvalueRef::bind(__object) , parent , _node , ) }    ,  true  ) ) ;
return ;
;
} panic!("ub: non-void function does not return a value") } pub unsafe fn insert_40 ( this: LvalueRef<Self> , mut hint : std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____true_ , value: LvalueRef<Const<(i32, Vec<libc::c_char>) >>, ) -> std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____false_ { let this =  this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char______true_  ; let value =  value.as_ptr() as *const (i32, Vec<libc::c_char>)  ; { return { temporary!(__tmp_22: (std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____false_, bool) = ZeroInitialization::zero_init());( *temporary!(__tmp_22, std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char______true_::insert_37 ( LvalueRef::bind(this ) , &raw mut __tmp_22 , LvalueRef ::bind ( value ) , ) )   ).0 } ;
} panic!("ub: non-void function does not return a value") } pub unsafe fn erase_47 ( this: LvalueRef<Self> , mut position : std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____true_ , ) -> std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____false_ { let this =  this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char______true_  ; let mut next : *mut std___cpp2rust_tree_link = __cpp2rust_tree_next_58 ( position . __link_ , ) ;
;
;
  { let __object = ( this ) .cast_const() ; let _node: *mut std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char____  = std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char______true_::__detach ( LvalueRef::bind(this ) , position . __link_ , ) ; std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char______true_::__delete ( LvalueRef::bind(__object) , _node , ) }   ;
return { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____false_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____false_::constructor_2(&raw mut __v, next ) ;
__v } ;
} pub unsafe fn extract_51 ( this: LvalueRef<Self> , __return: *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char______std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____ , key: LvalueRef<Const<i32 >>, ) { let this =  this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char______true_  ; let key =  key.as_ptr() as *const i32  ; let mut position : std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____false_ = std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char______true_::find_56 ( LvalueRef::bind(this ) , LvalueRef ::bind ( key ) , ) ;
;
;
if { temporary!(__tmp_23: std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____false_ = ZeroInitialization::zero_init());  { let _a: *const std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____false_  = & position ; temporary!(__tmp_23 = std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char______true_::end_21 ( LvalueRef::bind(this ) , ) ); operator_eq_47 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( & mut __tmp_23 ) , ) }   } { __return .write ( <std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char______std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____ >::default() ) ;
return ;
;
} std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char______std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____::constructor_2(__return, std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char______true_::__detach ( LvalueRef::bind(this ) , position . __link_ , ) , LvalueRef::bind(& ( * this ) . allocator_ )) ;
return ;
;
} pub unsafe fn insert_53 ( this: LvalueRef<Self> , mut hint : std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____true_ , node: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char______std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____ >, ) -> std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____false_ { let this =  this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char______true_  ; let node =  node.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char______std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____  ; if std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char______std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____::empty ( LvalueRef::bind(&raw const ( * node ) ) , ) { return std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char______true_::end_21 ( LvalueRef::bind(this ) , ) ;
} { let mut parent : *mut std___cpp2rust_tree_link = std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char______true_::__unique_parent ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind (  (std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_allocator_char___::key ( LvalueRef ::bind (  (std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char______std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____::value ( LvalueRef::bind(&raw const ( * node ) ) , ) ).as_ptr() as *mut (i32, Vec<libc::c_char>)   ) , ) ).as_ptr() as *const i32   ) , ) ;
;
;
if ( parent ).is_null() { return std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char______true_::lower_bound_60 ( LvalueRef::bind(this ) , LvalueRef ::bind (  (std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_allocator_char___::key ( LvalueRef ::bind (  (std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char______std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____::value ( LvalueRef::bind(&raw const ( * node ) ) , ) ).as_ptr() as *mut (i32, Vec<libc::c_char>)   ) , ) ).as_ptr() as *const i32   ) , ) ;
} return std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char______true_::__attach ( LvalueRef::bind(this ) , parent , std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char______std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____::__release ( LvalueRef::bind(&raw mut ( * node ) ) , ) , ) ;
} panic!("ub: non-void function does not return a value") } pub unsafe fn find_56 ( this: LvalueRef<Self> , key: LvalueRef<Const<i32 >>, ) -> std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____false_ { let this =  this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char______true_  ; let key =  key.as_ptr() as *const i32  ; return { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____false_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____false_::constructor_2(&raw mut __v, std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char______true_::__find_83_int ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind ( key ) , ) ) ;
__v } ;
} pub unsafe fn lower_bound_60 ( this: LvalueRef<Self> , key: LvalueRef<Const<i32 >>, ) -> std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____false_ { let this =  this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char______true_  ; let key =  key.as_ptr() as *const i32  ; return { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____false_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____false_::constructor_2(&raw mut __v, std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char______true_::__lower_bound_81_int ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind ( key ) , ) ) ;
__v } ;
} pub unsafe fn __detach ( this: LvalueRef<Self> , mut link : *mut std___cpp2rust_tree_link , ) -> *mut std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char____ { let this =  this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char______true_  ; __cpp2rust_tree_erase_65 ( ( * this ) . header_ , link , ) ;
( * this ) . size_ .prefix_dec() ;
return  derived_ptr!(link , std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char____, __base) as *mut std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char____   ;
} unsafe fn __delete ( this: LvalueRef<Const<Self>> , mut node : *mut std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char____ , ) { let this =  this.as_ptr() as *const std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char______true_  ; __cpp2rust_delete_20 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , node , ) ;
} unsafe fn __take ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char______true_ >, ) { let this =  this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char______true_  ; let other =  other.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char______true_  ; if   { let _a: *const CxxAllocator<(i32, Vec<libc::c_char>)>  = & ( * this ) . allocator_ ; let _b: *const CxxAllocator<(i32, Vec<libc::c_char>)>  = & ( * other ) . allocator_ ; __cpp2rust_same_allocator_29 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( _b ) , ) }   { swap((& mut ( * this ) . header_ ).bind_lvalue(), (& mut ( * other ) . header_ ).bind_lvalue()) ;
swap(((& mut ( * this ) . size_  as *mut usize).cast::<u64>()).bind_lvalue(), ((& mut ( * other ) . size_  as *mut usize).cast::<u64>()).bind_lvalue()) ;
;
return ;
;
} { let mut position : std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____false_ = std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char______true_::begin_18 ( LvalueRef::bind(&raw mut ( * other ) ) , ) ;
;
;
'loop_: while { temporary!(__tmp_24: std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____false_ = ZeroInitialization::zero_init());! (   { let _a: *const std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____false_  = & position ; temporary!(__tmp_24 = std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char______true_::end_21 ( LvalueRef::bind(&raw mut ( * other ) ) , ) ); operator_eq_47 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( & mut __tmp_24 ) , ) }   ) } { 'for_body: { { temporary!(__tmp_25: std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____false_ = ZeroInitialization::zero_init());  { let __object = this ; let _hint: std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____true_  = { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____true_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____true_::constructor_3_1(&raw mut __v, LvalueRef::bind(temporary!(__tmp_25 = std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char______true_::end_21 ( LvalueRef::bind(this ) , ) ) )) ;
__v } ; let _node: *mut std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char____  = std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char______true_::__new_77_struct_std_pair_const_int__class_std_basic_string_char___ ( LvalueRef::bind(( this ) .cast_const() ) , RvalueRef ::bind ( & mut ( * ((std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____false_ :: operator_deref ( LvalueRef::bind(&raw const position ) , ) ).as_ptr() as *mut (i32, Vec<libc::c_char>) ) ) ) , ) ; std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char______true_::__insert_hint ( LvalueRef::bind(__object) , _hint , _node , ) }   } ;
} std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____false_ :: operator_inc_6 ( LvalueRef::bind(&raw mut position ) , ) ;
} } std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char______true_::clear ( LvalueRef::bind(&raw mut ( * other ) ) , ) ;
} unsafe fn __key ( mut link : *const std___cpp2rust_tree_link , ) -> LvalueRef<Const<i32 >> { return LvalueRef ::bind (  (std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_allocator_char___::key ( LvalueRef ::bind ( & ( * (derived_ptr!(link , std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char____, __base) as *const std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char____ ) ) . value ) , ) ).as_ptr() as *const i32   ) ;
} unsafe fn __unique_parent ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<i32 >>, ) -> *mut std___cpp2rust_tree_link { let this =  this.as_ptr() as *const std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char______true_  ; let key =  key.as_ptr() as *const i32  ; let mut parent : *mut std___cpp2rust_tree_link = ( * this ) . header_ ;
;
;
let mut link : *mut std___cpp2rust_tree_link = ( * ( * this ) . header_ ) . parent ;
;
;
let mut left : bool = true ;
;
;
'loop_: while ! ( ( link ).is_null() ) { parent = link ;
left = std_less_int_ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind ( key ) , LvalueRef ::bind (  (std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char______true_::__key ( ( link ) .cast_const() , ) ).as_ptr() as *const i32   ) , ) ;
link = if left { ( * link ) . left } else { ( * link ) . right } ;
} let mut previous : *mut std___cpp2rust_tree_link = parent ;
;
;
if left { if   ( parent ) == ( ( * ( * this ) . header_ ) . left )   { return parent ;
} previous = __cpp2rust_tree_previous_59 ( parent , ) ;
} return if std_less_int_ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind (  (std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char______true_::__key ( ( previous ) .cast_const() , ) ).as_ptr() as *const i32   ) , LvalueRef ::bind ( key ) , ) { parent } else { std::ptr::null_mut() } ;
} unsafe fn __attach ( this: LvalueRef<Self> , mut parent : *mut std___cpp2rust_tree_link , mut node : *mut std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char____ , ) -> std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____false_ { let this =  this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char______true_  ; let mut left : bool = (   ( parent ) == ( ( * this ) . header_ )   ) || ( std_less_int_ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind (  (std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_allocator_char___::key ( LvalueRef ::bind ( & ( * node ) . value ) , ) ).as_ptr() as *const i32   ) , LvalueRef ::bind (  (std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char______true_::__key ( ( parent ) .cast_const() , ) ).as_ptr() as *const i32   ) , ) ) ;
;
;
__cpp2rust_tree_insert_63 ( ( * this ) . header_ , parent , left ,  base_ptr!(node , __base) as *mut std___cpp2rust_tree_link   , ) ;
( * this ) . size_ .prefix_inc() ;
return { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____false_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____false_::constructor_2(&raw mut __v,  base_ptr!(node , __base) as *mut std___cpp2rust_tree_link   ) ;
__v } ;
} unsafe fn __insert_node ( this: LvalueRef<Self> , __return: *mut (std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____false_, bool) , mut node : *mut std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char____ , ) { let this =  this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char______true_  ; { let mut parent : *mut std___cpp2rust_tree_link = std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char______true_::__unique_parent ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind (  (std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_allocator_char___::key ( LvalueRef ::bind ( & ( * node ) . value ) , ) ).as_ptr() as *const i32   ) , ) ;
;
;
if ( parent ).is_null() { let mut position : std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____false_ = std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char______true_::lower_bound_60 ( LvalueRef::bind(this ) , LvalueRef ::bind (  (std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_allocator_char___::key ( LvalueRef ::bind ( & ( * node ) . value ) , ) ).as_ptr() as *const i32   ) , ) ;
;
;
std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char______true_::__delete ( LvalueRef::bind(( this ) .cast_const() ) , node , ) ;
__return .write ( ( position  ,  false  ) ) ;
return ;
;
} __return .write ( ( std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char______true_::__attach ( LvalueRef::bind(this ) , parent , node , )  ,  true  ) ) ;
return ;
;
} panic!("ub: non-void function does not return a value") } unsafe fn __insert_hint ( this: LvalueRef<Self> , mut hint : std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____true_ , mut node : *mut std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char____ , ) -> std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____false_ { let this =  this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char______true_  ; { return { temporary!(__tmp_26: (std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____false_, bool) = ZeroInitialization::zero_init());( *temporary!(__tmp_26, std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char______true_::__insert_node ( LvalueRef::bind(this ) , &raw mut __tmp_26 , node , ) )   ).0 } ;
} panic!("ub: non-void function does not return a value") } unsafe fn __reset ( this: LvalueRef<Self> , ) { let this =  this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char______true_  ; ( * ( * this ) . header_ ) . parent = std::ptr::null_mut() ;
( * ( * this ) . header_ ) . left = ( * this ) . header_ ;
( * ( * this ) . header_ ) . right = ( * this ) . header_ ;
( * this ) . size_ = 0_usize ;
} unsafe fn __destroy ( this: LvalueRef<Self> , mut link : *mut std___cpp2rust_tree_link , ) { let this =  this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char______true_  ; 'loop_: while ! ( ( link ).is_null() ) { std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char______true_::__destroy ( LvalueRef::bind(this ) , ( * link ) . right , ) ;
let mut left : *mut std___cpp2rust_tree_link = ( * link ) . left ;
;
;
std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char______true_::__delete ( LvalueRef::bind(( this ) .cast_const() ) ,  derived_ptr!(link , std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char____, __base) as *mut std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char____   , ) ;
link = left ;
} } unsafe fn __copy ( this: LvalueRef<Self> , mut from : *const std___cpp2rust_tree_link , mut parent : *mut std___cpp2rust_tree_link , ) -> *mut std___cpp2rust_tree_link { let this =  this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char______true_  ; let mut top : *mut std___cpp2rust_tree_link = std::ptr::null_mut() ;
;
;
'loop_: while ! ( ( from ).is_null() ) { let mut link : *mut std___cpp2rust_tree_link =  base_ptr!(std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char______true_::__new_77_const_struct_std_pair_const_int__class_std_basic_string_char____ref ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind ( & ( * (derived_ptr!(from , std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char____, __base) as *const std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char____ ) ) . value ) , ) , __base) as *mut std___cpp2rust_tree_link   ;
;
;
( * link ) . red = ( * from ) . red ;
( * link ) . parent = parent ;
if ( top ).is_null() { top = link ;
} else { ( * parent ) . left = link ;
} ( * link ) . right = std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char______true_::__copy ( LvalueRef::bind(this ) , ( ( * from ) . right ) .cast_const() , link , ) ;
parent = link ;
from = ( ( * from ) . left ) .cast_const() ;
} return top ;
} unsafe fn __copy_from ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char______true_ >>, ) { let this =  this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char______true_  ; let other =  other.as_ptr() as *const std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char______true_  ; if   ( ( * other ) . size_ ) == ( 0_usize )   { ;
return ;
;
} ( * ( * this ) . header_ ) . parent =   { let _from: *const std___cpp2rust_tree_link  = ( ( * ( * other ) . header_ ) . parent ) .cast_const() ; let _parent: *mut std___cpp2rust_tree_link  = ( * this ) . header_ ; std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char______true_::__copy ( LvalueRef::bind(this ) , _from , _parent , ) }   ;
( * ( * this ) . header_ ) . left = ( * ( * this ) . header_ ) . parent ;
'loop_: while ! ( ( ( * ( * ( * this ) . header_ ) . left ) . left ).is_null() ) { ( * ( * this ) . header_ ) . left = ( * ( * ( * this ) . header_ ) . left ) . left ;
} ( * ( * this ) . header_ ) . right = ( * ( * this ) . header_ ) . parent ;
'loop_: while ! ( ( ( * ( * ( * this ) . header_ ) . right ) . right ).is_null() ) { ( * ( * this ) . header_ ) . right = ( * ( * ( * this ) . header_ ) . right ) . right ;
} ( * this ) . size_ = ( * other ) . size_ ;
} pub unsafe fn insert_43_const_struct_std_pair_const_int__class_std_basic_string_char____ptr_0 ( this: LvalueRef<Self> , mut first : *const (i32, Vec<libc::c_char>) , mut last : *const (i32, Vec<libc::c_char>) , ) { let this =  this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char______true_  ; 'loop_: while   ( first ) != ( last )   { { { temporary!(__tmp_27: std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____false_ = ZeroInitialization::zero_init());  { let __object = this ; let _hint: std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____true_  = { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____true_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____true_::constructor_3_1(&raw mut __v, LvalueRef::bind(temporary!(__tmp_27 = std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char______true_::end_21 ( LvalueRef::bind(this ) , ) ) )) ;
__v } ; std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char______true_::insert_40 ( LvalueRef::bind(__object) , _hint , LvalueRef ::bind ( & ( * first ) ) , ) }   } ;
} first .prefix_inc() ;
} } unsafe fn __new_77_const_struct_std_pair_const_int__class_std_basic_string_char____ref ( this: LvalueRef<Const<Self>> , args: LvalueRef<Const<(i32, Vec<libc::c_char>) >>, ) -> *mut std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char____ { let this =  this.as_ptr() as *const std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char______true_  ; let args =  args.as_ptr() as *const (i32, Vec<libc::c_char>)  ; return __cpp2rust_new_node_2 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , LvalueRef ::bind ( args ) , ) ;
} unsafe fn __new_77_struct_std___cpp2rust_mapped_int_const_char__ref_arr2arr ( this: LvalueRef<Const<Self>> , args_0: RvalueRef<std___cpp2rust_mapped >, args_1: RvalueRef<i32 >, args_2 : *const [ libc::c_char ; 2] , ) -> *mut std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char____ { let this =  this.as_ptr() as *const std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char______true_  ; let args_0 =  args_0.as_ptr() as *mut std___cpp2rust_mapped  ; let args_1 =  args_1.as_ptr() as *mut i32  ; return __cpp2rust_new_node_3 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , RvalueRef ::bind ( args_0 ) , RvalueRef ::bind ( args_1 ) , args_2 , ) ;
} unsafe fn __new_77_struct_std_pair_const_int__class_std_basic_string_char___ ( this: LvalueRef<Const<Self>> , args: RvalueRef<(i32, Vec<libc::c_char>) >, ) -> *mut std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char____ { let this =  this.as_ptr() as *const std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char______true_  ; let args =  args.as_ptr() as *mut (i32, Vec<libc::c_char>)  ; return __cpp2rust_new_node_15 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , RvalueRef ::bind ( args ) , ) ;
} unsafe fn __lower_bound_81_int ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<i32 >>, ) -> *mut std___cpp2rust_tree_link { let this =  this.as_ptr() as *const std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char______true_  ; let key =  key.as_ptr() as *const i32  ; let mut bound : *mut std___cpp2rust_tree_link = ( * this ) . header_ ;
;
;
let mut link : *mut std___cpp2rust_tree_link = ( * ( * this ) . header_ ) . parent ;
;
;
'loop_: while ! ( ( link ).is_null() ) { if ! ( std_less_int_ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind (  (std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char______true_::__key ( ( link ) .cast_const() , ) ).as_ptr() as *const i32   ) , LvalueRef ::bind ( key ) , ) ) { bound = link ;
link = ( * link ) . left ;
} else { link = ( * link ) . right ;
} } return bound ;
} unsafe fn __find_83_int ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<i32 >>, ) -> *mut std___cpp2rust_tree_link { let this =  this.as_ptr() as *const std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char______true_  ; let key =  key.as_ptr() as *const i32  ; let mut bound : *mut std___cpp2rust_tree_link = std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char______true_::__lower_bound_81_int ( LvalueRef::bind(this ) , LvalueRef ::bind ( key ) , ) ;
;
;
return if (   ( bound ) == ( ( * this ) . header_ )   ) || ( std_less_int_ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind ( key ) , LvalueRef ::bind (  (std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char______true_::__key ( ( bound ) .cast_const() , ) ).as_ptr() as *const i32   ) , ) ) { ( * this ) . header_ } else { bound } ;
} }
impl Destructible for std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char______true_ { unsafe fn destroy ( this: LvalueRef<Self> , ) { let _noexcept = ::libcc2rs::NoExcept::new(); let this =  this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char______true_  ;   { let _link: *mut std___cpp2rust_tree_link  = ( * ( * this ) . header_ ) . parent ; std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char______true_::__destroy ( LvalueRef::bind(this ) , _link , ) }   ;
{ let __p = ( * this ) . header_ ;
if !__p.is_null() { ::std::mem::drop(Box::from_raw(__p)) } } ;
Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).allocator_));
} }
impl CopyAssignable for std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char______true_ { unsafe fn copy_assign ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char______true_ >>, ) -> LvalueRef<std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char______true_ > { let this =  this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char______true_  ; let other =  other.as_ptr() as *const std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char______true_  ; if   ( ( this ) .cast_const() ) != (   other   )   { std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char______true_::clear ( LvalueRef::bind(this ) , ) ;
_ = ( &raw const ( * this ) . compare_ , ( * other ) . compare_ ) ;
  { let _allocator: *mut CxxAllocator<(i32, Vec<libc::c_char>)>  = & mut ( * this ) . allocator_ ; let _other: *const CxxAllocator<(i32, Vec<libc::c_char>)>  = & ( * other ) . allocator_ ; __cpp2rust_copy_allocator_39 ( LvalueRef ::bind ( _allocator ) , LvalueRef ::bind ( _other ) , ) }   ;
std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char______true_::__copy_from ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
} return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
impl MoveAssignable for std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char______true_ { unsafe fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char______true_ >, ) -> LvalueRef<std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char______true_ > { let this =  this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char______true_  ; let other =  other.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char______true_  ; if   ( this ) != (   other   )   { std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char______true_::clear ( LvalueRef::bind(this ) , ) ;
if   { let _a: *const CxxAllocator<(i32, Vec<libc::c_char>)>  = & ( * this ) . allocator_ ; let _b: *const CxxAllocator<(i32, Vec<libc::c_char>)>  = & ( * other ) . allocator_ ; __cpp2rust_takes_memory_32 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( _b ) , ) }   {   { let _allocator: *mut CxxAllocator<(i32, Vec<libc::c_char>)>  = & mut ( * this ) . allocator_ ; let _other: *mut CxxAllocator<(i32, Vec<libc::c_char>)>  = & mut ( * other ) . allocator_ ; __cpp2rust_move_allocator_35 ( LvalueRef ::bind ( _allocator ) , LvalueRef ::bind ( _other ) , ) }   ;
swap((& mut ( * this ) . header_ ).bind_lvalue(), (& mut ( * other ) . header_ ).bind_lvalue()) ;
swap(((& mut ( * this ) . size_  as *mut usize).cast::<u64>()).bind_lvalue(), ((& mut ( * other ) . size_  as *mut usize).cast::<u64>()).bind_lvalue()) ;
} else { std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char______true_::__take ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
} _ = ( &raw const ( * this ) . compare_ , ( * other ) . compare_ ) ;
} return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord)]
pub struct std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_
{
    header_: *mut std___cpp2rust_tree_link,
    size_: usize,
    compare_: std_less_int_,
    allocator_: CxxAllocator<i32>,
}
impl std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_ { pub unsafe fn constructor_7(this: *mut Self, values: ParameterObject<CxxInitializerList<i32> >, ) { let values =  values.as_ptr() as *mut CxxInitializerList<i32>  ; (&raw mut (*this).header_).write( Box::leak(Box::<std___cpp2rust_tree_link >::new(<std___cpp2rust_tree_link >::default() )) as *mut std___cpp2rust_tree_link   ); (&raw mut (*this).size_).write(0_usize ); (&raw mut (*this).compare_).write(<std_less_int_ >::default() ); (&raw mut (*this).allocator_).write(CxxAllocator::zero_init() ); let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).allocator_));
 } }); std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::__reset ( LvalueRef::bind(this ) , ) ;
  { let _first: *const i32  = (  * values   ).begin() ; let _last: *const i32  = (  * values   ).end() ; std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::insert_43_const_int_ptr_0 ( LvalueRef::bind(this ) , _first , _last , ) }   ;
} pub unsafe fn constructor_10(this: *mut Self, other: LvalueRef<Const<std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_ >>, ) { let other =  other.as_ptr() as *const std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_  ; (&raw mut (*this).header_).write( Box::leak(Box::<std___cpp2rust_tree_link >::new(<std___cpp2rust_tree_link >::default() )) as *mut std___cpp2rust_tree_link   ); (&raw mut (*this).size_).write(0_usize ); (&raw mut (*this).compare_).write(( * other ) . compare_ ); __cpp2rust_copied_25 ( &raw mut (*this).allocator_ , LvalueRef ::bind ( & ( * other ) . allocator_ ) , ) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).allocator_));
 } }); std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::__reset ( LvalueRef::bind(this ) , ) ;
std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::__copy_from ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
} pub unsafe fn constructor_12(this: *mut Self, other: RvalueRef<std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_ >, ) { let other =  other.as_ptr() as *mut std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_  ; (&raw mut (*this).header_).write(( * other ) . header_ ); (&raw mut (*this).size_).write(( * other ) . size_ ); (&raw mut (*this).compare_).write(( * other ) . compare_ ); (&raw mut (*this).allocator_).write(Default::default() ); let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).allocator_));
 } }); ( * other ) . header_ =  Box::leak(Box::<std___cpp2rust_tree_link >::new(<std___cpp2rust_tree_link >::default() )) as *mut std___cpp2rust_tree_link   ;
std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::__reset ( LvalueRef::bind(&raw mut ( * other ) ) , ) ;
} pub unsafe fn begin_18 ( this: LvalueRef<Self> , ) -> std___cpp2rust_tree_iterator_int__true_ { let this =  this.as_ptr() as *mut std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_  ; return { let mut __v: std___cpp2rust_tree_iterator_int__true_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_int__true_::constructor_2(&raw mut __v, ( * ( * this ) . header_ ) . left ) ;
__v } ;
} pub unsafe fn end_21 ( this: LvalueRef<Self> , ) -> std___cpp2rust_tree_iterator_int__true_ { let this =  this.as_ptr() as *mut std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_  ; return { let mut __v: std___cpp2rust_tree_iterator_int__true_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_int__true_::constructor_2(&raw mut __v, ( * this ) . header_ ) ;
__v } ;
} pub unsafe fn size ( this: LvalueRef<Const<Self>> , ) -> usize { let this =  this.as_ptr() as *const std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_  ; return ( * this ) . size_ ;
} pub unsafe fn clear ( this: LvalueRef<Self> , ) { let _noexcept = ::libcc2rs::NoExcept::new(); let this =  this.as_ptr() as *mut std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_  ;   { let _link: *mut std___cpp2rust_tree_link  = ( * ( * this ) . header_ ) . parent ; std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::__destroy ( LvalueRef::bind(this ) , _link , ) }   ;
std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::__reset ( LvalueRef::bind(this ) , ) ;
} pub unsafe fn swap ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_ >, ) { let this =  this.as_ptr() as *mut std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_  ; let other =  other.as_ptr() as *mut std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_  ; swap((& mut ( * this ) . header_ ).bind_lvalue(), (& mut ( * other ) . header_ ).bind_lvalue()) ;
swap(((& mut ( * this ) . size_  as *mut usize).cast::<u64>()).bind_lvalue(), ((& mut ( * other ) . size_  as *mut usize).cast::<u64>()).bind_lvalue()) ;
swap((& mut ( * this ) . compare_ ).bind_lvalue(), (& mut ( * other ) . compare_ ).bind_lvalue()) ;
  { let _a: *mut CxxAllocator<i32>  = & mut ( * this ) . allocator_ ; let _b: *mut CxxAllocator<i32>  = & mut ( * other ) . allocator_ ; __cpp2rust_swap_allocators_41 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( _b ) , ) }   ;
} pub unsafe fn insert_37 ( this: LvalueRef<Self> , __return: *mut (std___cpp2rust_tree_iterator_int__true_, bool) , value: LvalueRef<Const<i32 >>, ) { let this =  this.as_ptr() as *mut std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_  ; let value =  value.as_ptr() as *const i32  ; { let mut parent : *mut std___cpp2rust_tree_link = std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::__unique_parent ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind (  (std___cpp2rust_key_of_set_int_::key ( LvalueRef ::bind ( value ) , ) ).as_ptr() as *const i32   ) , ) ;
;
;
if ( parent ).is_null() { __return .write ( ( std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::lower_bound_60 ( LvalueRef::bind(this ) , LvalueRef ::bind (  (std___cpp2rust_key_of_set_int_::key ( LvalueRef ::bind ( value ) , ) ).as_ptr() as *const i32   ) , )  ,  false  ) ) ;
return ;
;
} __return .write ( (   { let __object = this ; let _node: *mut std___cpp2rust_tree_node_int_  = std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::__new_77_const_int_ref ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind ( value ) , ) ; std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::__attach ( LvalueRef::bind(__object) , parent , _node , ) }    ,  true  ) ) ;
return ;
;
} panic!("ub: non-void function does not return a value") } pub unsafe fn insert_40 ( this: LvalueRef<Self> , mut hint : std___cpp2rust_tree_iterator_int__true_ , value: LvalueRef<Const<i32 >>, ) -> std___cpp2rust_tree_iterator_int__true_ { let this =  this.as_ptr() as *mut std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_  ; let value =  value.as_ptr() as *const i32  ; { return { temporary!(__tmp_28: (std___cpp2rust_tree_iterator_int__true_, bool) = ZeroInitialization::zero_init());( *temporary!(__tmp_28, std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::insert_37 ( LvalueRef::bind(this ) , &raw mut __tmp_28 , LvalueRef ::bind ( value ) , ) )   ).0 } ;
} panic!("ub: non-void function does not return a value") } pub unsafe fn lower_bound_60 ( this: LvalueRef<Self> , key: LvalueRef<Const<i32 >>, ) -> std___cpp2rust_tree_iterator_int__true_ { let this =  this.as_ptr() as *mut std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_  ; let key =  key.as_ptr() as *const i32  ; return { let mut __v: std___cpp2rust_tree_iterator_int__true_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_int__true_::constructor_2(&raw mut __v, std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::__lower_bound_81_int ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind ( key ) , ) ) ;
__v } ;
} unsafe fn __delete ( this: LvalueRef<Const<Self>> , mut node : *mut std___cpp2rust_tree_node_int_ , ) { let this =  this.as_ptr() as *const std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_  ; __cpp2rust_delete_24 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , node , ) ;
} unsafe fn __take ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_ >, ) { let this =  this.as_ptr() as *mut std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_  ; let other =  other.as_ptr() as *mut std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_  ; if   { let _a: *const CxxAllocator<i32>  = & ( * this ) . allocator_ ; let _b: *const CxxAllocator<i32>  = & ( * other ) . allocator_ ; __cpp2rust_same_allocator_28 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( _b ) , ) }   { swap((& mut ( * this ) . header_ ).bind_lvalue(), (& mut ( * other ) . header_ ).bind_lvalue()) ;
swap(((& mut ( * this ) . size_  as *mut usize).cast::<u64>()).bind_lvalue(), ((& mut ( * other ) . size_  as *mut usize).cast::<u64>()).bind_lvalue()) ;
;
return ;
;
} { let mut position : std___cpp2rust_tree_iterator_int__true_ = std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::begin_18 ( LvalueRef::bind(&raw mut ( * other ) ) , ) ;
;
;
'loop_: while { temporary!(__tmp_29: std___cpp2rust_tree_iterator_int__true_ = ZeroInitialization::zero_init());! (   { let _a: *const std___cpp2rust_tree_iterator_int__true_  = & position ; temporary!(__tmp_29 = std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::end_21 ( LvalueRef::bind(&raw mut ( * other ) ) , ) ); operator_eq_66 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( & mut __tmp_29 ) , ) }   ) } { 'for_body: {   { let __object = this ; let _hint: std___cpp2rust_tree_iterator_int__true_  = std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::end_21 ( LvalueRef::bind(this ) , ) ; let _node: *mut std___cpp2rust_tree_node_int_  = std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::__new_77_int ( LvalueRef::bind(( this ) .cast_const() ) , RvalueRef ::bind ( & mut ( * (&raw const ( * ((std___cpp2rust_tree_iterator_int__true_ :: operator_deref ( LvalueRef::bind(&raw const position ) , ) ).as_ptr() as *const i32 ) )  as *mut i32) ) ) , ) ; std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::__insert_hint ( LvalueRef::bind(__object) , _hint , _node , ) }   ;
} std___cpp2rust_tree_iterator_int__true_ :: operator_inc_6 ( LvalueRef::bind(&raw mut position ) , ) ;
} } std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::clear ( LvalueRef::bind(&raw mut ( * other ) ) , ) ;
} unsafe fn __key ( mut link : *const std___cpp2rust_tree_link , ) -> LvalueRef<Const<i32 >> { return LvalueRef ::bind (  (std___cpp2rust_key_of_set_int_::key ( LvalueRef ::bind ( & ( * (derived_ptr!(link , std___cpp2rust_tree_node_int_, __base) as *const std___cpp2rust_tree_node_int_ ) ) . value ) , ) ).as_ptr() as *const i32   ) ;
} unsafe fn __unique_parent ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<i32 >>, ) -> *mut std___cpp2rust_tree_link { let this =  this.as_ptr() as *const std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_  ; let key =  key.as_ptr() as *const i32  ; let mut parent : *mut std___cpp2rust_tree_link = ( * this ) . header_ ;
;
;
let mut link : *mut std___cpp2rust_tree_link = ( * ( * this ) . header_ ) . parent ;
;
;
let mut left : bool = true ;
;
;
'loop_: while ! ( ( link ).is_null() ) { parent = link ;
left = std_less_int_ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind ( key ) , LvalueRef ::bind (  (std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::__key ( ( link ) .cast_const() , ) ).as_ptr() as *const i32   ) , ) ;
link = if left { ( * link ) . left } else { ( * link ) . right } ;
} let mut previous : *mut std___cpp2rust_tree_link = parent ;
;
;
if left { if   ( parent ) == ( ( * ( * this ) . header_ ) . left )   { return parent ;
} previous = __cpp2rust_tree_previous_59 ( parent , ) ;
} return if std_less_int_ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind (  (std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::__key ( ( previous ) .cast_const() , ) ).as_ptr() as *const i32   ) , LvalueRef ::bind ( key ) , ) { parent } else { std::ptr::null_mut() } ;
} unsafe fn __attach ( this: LvalueRef<Self> , mut parent : *mut std___cpp2rust_tree_link , mut node : *mut std___cpp2rust_tree_node_int_ , ) -> std___cpp2rust_tree_iterator_int__true_ { let this =  this.as_ptr() as *mut std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_  ; let mut left : bool = (   ( parent ) == ( ( * this ) . header_ )   ) || ( std_less_int_ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind (  (std___cpp2rust_key_of_set_int_::key ( LvalueRef ::bind ( & ( * node ) . value ) , ) ).as_ptr() as *const i32   ) , LvalueRef ::bind (  (std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::__key ( ( parent ) .cast_const() , ) ).as_ptr() as *const i32   ) , ) ) ;
;
;
__cpp2rust_tree_insert_63 ( ( * this ) . header_ , parent , left ,  base_ptr!(node , __base) as *mut std___cpp2rust_tree_link   , ) ;
( * this ) . size_ .prefix_inc() ;
return { let mut __v: std___cpp2rust_tree_iterator_int__true_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_int__true_::constructor_2(&raw mut __v,  base_ptr!(node , __base) as *mut std___cpp2rust_tree_link   ) ;
__v } ;
} unsafe fn __insert_node ( this: LvalueRef<Self> , __return: *mut (std___cpp2rust_tree_iterator_int__true_, bool) , mut node : *mut std___cpp2rust_tree_node_int_ , ) { let this =  this.as_ptr() as *mut std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_  ; { let mut parent : *mut std___cpp2rust_tree_link = std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::__unique_parent ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind (  (std___cpp2rust_key_of_set_int_::key ( LvalueRef ::bind ( & ( * node ) . value ) , ) ).as_ptr() as *const i32   ) , ) ;
;
;
if ( parent ).is_null() { let mut position : std___cpp2rust_tree_iterator_int__true_ = std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::lower_bound_60 ( LvalueRef::bind(this ) , LvalueRef ::bind (  (std___cpp2rust_key_of_set_int_::key ( LvalueRef ::bind ( & ( * node ) . value ) , ) ).as_ptr() as *const i32   ) , ) ;
;
;
std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::__delete ( LvalueRef::bind(( this ) .cast_const() ) , node , ) ;
__return .write ( ( position  ,  false  ) ) ;
return ;
;
} __return .write ( ( std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::__attach ( LvalueRef::bind(this ) , parent , node , )  ,  true  ) ) ;
return ;
;
} panic!("ub: non-void function does not return a value") } unsafe fn __insert_hint ( this: LvalueRef<Self> , mut hint : std___cpp2rust_tree_iterator_int__true_ , mut node : *mut std___cpp2rust_tree_node_int_ , ) -> std___cpp2rust_tree_iterator_int__true_ { let this =  this.as_ptr() as *mut std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_  ; { return { temporary!(__tmp_30: (std___cpp2rust_tree_iterator_int__true_, bool) = ZeroInitialization::zero_init());( *temporary!(__tmp_30, std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::__insert_node ( LvalueRef::bind(this ) , &raw mut __tmp_30 , node , ) )   ).0 } ;
} panic!("ub: non-void function does not return a value") } unsafe fn __reset ( this: LvalueRef<Self> , ) { let this =  this.as_ptr() as *mut std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_  ; ( * ( * this ) . header_ ) . parent = std::ptr::null_mut() ;
( * ( * this ) . header_ ) . left = ( * this ) . header_ ;
( * ( * this ) . header_ ) . right = ( * this ) . header_ ;
( * this ) . size_ = 0_usize ;
} unsafe fn __destroy ( this: LvalueRef<Self> , mut link : *mut std___cpp2rust_tree_link , ) { let this =  this.as_ptr() as *mut std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_  ; 'loop_: while ! ( ( link ).is_null() ) { std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::__destroy ( LvalueRef::bind(this ) , ( * link ) . right , ) ;
let mut left : *mut std___cpp2rust_tree_link = ( * link ) . left ;
;
;
std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::__delete ( LvalueRef::bind(( this ) .cast_const() ) ,  derived_ptr!(link , std___cpp2rust_tree_node_int_, __base) as *mut std___cpp2rust_tree_node_int_   , ) ;
link = left ;
} } unsafe fn __copy ( this: LvalueRef<Self> , mut from : *const std___cpp2rust_tree_link , mut parent : *mut std___cpp2rust_tree_link , ) -> *mut std___cpp2rust_tree_link { let this =  this.as_ptr() as *mut std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_  ; let mut top : *mut std___cpp2rust_tree_link = std::ptr::null_mut() ;
;
;
'loop_: while ! ( ( from ).is_null() ) { let mut link : *mut std___cpp2rust_tree_link =  base_ptr!(std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::__new_77_const_int_ref ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind ( & ( * (derived_ptr!(from , std___cpp2rust_tree_node_int_, __base) as *const std___cpp2rust_tree_node_int_ ) ) . value ) , ) , __base) as *mut std___cpp2rust_tree_link   ;
;
;
( * link ) . red = ( * from ) . red ;
( * link ) . parent = parent ;
if ( top ).is_null() { top = link ;
} else { ( * parent ) . left = link ;
} ( * link ) . right = std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::__copy ( LvalueRef::bind(this ) , ( ( * from ) . right ) .cast_const() , link , ) ;
parent = link ;
from = ( ( * from ) . left ) .cast_const() ;
} return top ;
} unsafe fn __copy_from ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_ >>, ) { let this =  this.as_ptr() as *mut std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_  ; let other =  other.as_ptr() as *const std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_  ; if   ( ( * other ) . size_ ) == ( 0_usize )   { ;
return ;
;
} ( * ( * this ) . header_ ) . parent =   { let _from: *const std___cpp2rust_tree_link  = ( ( * ( * other ) . header_ ) . parent ) .cast_const() ; let _parent: *mut std___cpp2rust_tree_link  = ( * this ) . header_ ; std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::__copy ( LvalueRef::bind(this ) , _from , _parent , ) }   ;
( * ( * this ) . header_ ) . left = ( * ( * this ) . header_ ) . parent ;
'loop_: while ! ( ( ( * ( * ( * this ) . header_ ) . left ) . left ).is_null() ) { ( * ( * this ) . header_ ) . left = ( * ( * ( * this ) . header_ ) . left ) . left ;
} ( * ( * this ) . header_ ) . right = ( * ( * this ) . header_ ) . parent ;
'loop_: while ! ( ( ( * ( * ( * this ) . header_ ) . right ) . right ).is_null() ) { ( * ( * this ) . header_ ) . right = ( * ( * ( * this ) . header_ ) . right ) . right ;
} ( * this ) . size_ = ( * other ) . size_ ;
} pub unsafe fn insert_43_const_int_ptr_0 ( this: LvalueRef<Self> , mut first : *const i32 , mut last : *const i32 , ) { let this =  this.as_ptr() as *mut std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_  ; 'loop_: while   ( first ) != ( last )   { {   { let __object = this ; let _hint: std___cpp2rust_tree_iterator_int__true_  = std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::end_21 ( LvalueRef::bind(this ) , ) ; std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::insert_40 ( LvalueRef::bind(__object) , _hint , LvalueRef ::bind ( & ( * first ) ) , ) }   ;
} first .prefix_inc() ;
} } unsafe fn __new_77_const_int_ref ( this: LvalueRef<Const<Self>> , args: LvalueRef<Const<i32 >>, ) -> *mut std___cpp2rust_tree_node_int_ { let this =  this.as_ptr() as *const std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_  ; let args =  args.as_ptr() as *const i32  ; return __cpp2rust_new_node_13 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , LvalueRef ::bind ( args ) , ) ;
} unsafe fn __new_77_int ( this: LvalueRef<Const<Self>> , args: RvalueRef<i32 >, ) -> *mut std___cpp2rust_tree_node_int_ { let this =  this.as_ptr() as *const std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_  ; let args =  args.as_ptr() as *mut i32  ; return __cpp2rust_new_node_16 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , RvalueRef ::bind ( args ) , ) ;
} unsafe fn __lower_bound_81_int ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<i32 >>, ) -> *mut std___cpp2rust_tree_link { let this =  this.as_ptr() as *const std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_  ; let key =  key.as_ptr() as *const i32  ; let mut bound : *mut std___cpp2rust_tree_link = ( * this ) . header_ ;
;
;
let mut link : *mut std___cpp2rust_tree_link = ( * ( * this ) . header_ ) . parent ;
;
;
'loop_: while ! ( ( link ).is_null() ) { if ! ( std_less_int_ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind (  (std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::__key ( ( link ) .cast_const() , ) ).as_ptr() as *const i32   ) , LvalueRef ::bind ( key ) , ) ) { bound = link ;
link = ( * link ) . left ;
} else { link = ( * link ) . right ;
} } return bound ;
} }
impl Destructible for std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_ { unsafe fn destroy ( this: LvalueRef<Self> , ) { let _noexcept = ::libcc2rs::NoExcept::new(); let this =  this.as_ptr() as *mut std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_  ;   { let _link: *mut std___cpp2rust_tree_link  = ( * ( * this ) . header_ ) . parent ; std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::__destroy ( LvalueRef::bind(this ) , _link , ) }   ;
{ let __p = ( * this ) . header_ ;
if !__p.is_null() { ::std::mem::drop(Box::from_raw(__p)) } } ;
Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).allocator_));
} }
impl CopyAssignable for std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_ { unsafe fn copy_assign ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_ >>, ) -> LvalueRef<std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_ > { let this =  this.as_ptr() as *mut std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_  ; let other =  other.as_ptr() as *const std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_  ; if   ( ( this ) .cast_const() ) != (   other   )   { std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::clear ( LvalueRef::bind(this ) , ) ;
_ = ( &raw const ( * this ) . compare_ , ( * other ) . compare_ ) ;
  { let _allocator: *mut CxxAllocator<i32>  = & mut ( * this ) . allocator_ ; let _other: *const CxxAllocator<i32>  = & ( * other ) . allocator_ ; __cpp2rust_copy_allocator_38 ( LvalueRef ::bind ( _allocator ) , LvalueRef ::bind ( _other ) , ) }   ;
std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::__copy_from ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
} return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
impl MoveAssignable for std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_ { unsafe fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_ >, ) -> LvalueRef<std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_ > { let this =  this.as_ptr() as *mut std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_  ; let other =  other.as_ptr() as *mut std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_  ; if   ( this ) != (   other   )   { std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::clear ( LvalueRef::bind(this ) , ) ;
if   { let _a: *const CxxAllocator<i32>  = & ( * this ) . allocator_ ; let _b: *const CxxAllocator<i32>  = & ( * other ) . allocator_ ; __cpp2rust_takes_memory_31 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( _b ) , ) }   {   { let _allocator: *mut CxxAllocator<i32>  = & mut ( * this ) . allocator_ ; let _other: *mut CxxAllocator<i32>  = & mut ( * other ) . allocator_ ; __cpp2rust_move_allocator_34 ( LvalueRef ::bind ( _allocator ) , LvalueRef ::bind ( _other ) , ) }   ;
swap((& mut ( * this ) . header_ ).bind_lvalue(), (& mut ( * other ) . header_ ).bind_lvalue()) ;
swap(((& mut ( * this ) . size_  as *mut usize).cast::<u64>()).bind_lvalue(), ((& mut ( * other ) . size_  as *mut usize).cast::<u64>()).bind_lvalue()) ;
} else { std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::__take ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
} _ = ( &raw const ( * this ) . compare_ , ( * other ) . compare_ ) ;
} return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_map_int__std_basic_string_char___value_compare {
    compare_: std_less_int_,
}
impl std_map_int__std_basic_string_char___value_compare {}
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct std_map_int__std_basic_string_char__std_char_traits_char___std_allocator_char____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____ { pub __base : std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char______true_ , }
impl std_map_int__std_basic_string_char__std_char_traits_char___std_allocator_char____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____ { pub unsafe fn constructor_3(this: *mut Self, _a0: LvalueRef<Const<std_map_int__std_basic_string_char__std_char_traits_char___std_allocator_char____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____ >>, ) { let _a0 =  _a0.as_ptr() as *const std_map_int__std_basic_string_char__std_char_traits_char___std_allocator_char____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____  ; std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char______true_::constructor_10(&raw mut (*this).__base, LvalueRef::bind(& ( * _a0 ) . __base )) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
 } }); } pub unsafe fn constructor_4(this: *mut Self, _a0: RvalueRef<std_map_int__std_basic_string_char__std_char_traits_char___std_allocator_char____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____ >, ) { let _a0 =  _a0.as_ptr() as *mut std_map_int__std_basic_string_char__std_char_traits_char___std_allocator_char____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____  ; std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char______true_::constructor_12(&raw mut (*this).__base, RvalueRef::bind(& mut ( * _a0 ) . __base )) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
 } }); } pub unsafe fn constructor_11(this: *mut Self, __a0: ParameterObject<CxxInitializerList<(i32, Vec<libc::c_char>)> >, ) { let __a0 =  __a0.as_ptr() as *mut CxxInitializerList<(i32, Vec<libc::c_char>)>  ; std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char______true_::constructor_7(&raw mut (*this).__base, ParameterObject::bind(__a0) ) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
 } }); } pub unsafe fn emplace_8_int_const_char__ref_arr2arr_0 ( this: LvalueRef<Self> , __return: *mut (std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____false_, bool) , key: RvalueRef<i32 >, value : *const [ libc::c_char ; 2] , ) { let this =  this.as_ptr() as *mut std_map_int__std_basic_string_char__std_char_traits_char___std_allocator_char____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____  ; let key =  key.as_ptr() as *mut i32  ; std_map_int__std_basic_string_char__std_char_traits_char___std_allocator_char____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____::__try_emplace_18_int_const_char__ref_arr2arr ( LvalueRef::bind(this ) , __return , RvalueRef ::bind ( key ) , value , ) ;
return ;
;
} pub unsafe fn insert_or_assign_13_const_char__ref_arr2arr ( this: LvalueRef<Self> , __return: *mut (std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____false_, bool) , key: RvalueRef<i32 >, value : *const [ libc::c_char ; 2] , ) { let this =  this.as_ptr() as *mut std_map_int__std_basic_string_char__std_char_traits_char___std_allocator_char____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____  ; let key =  key.as_ptr() as *mut i32  ; let mut position : std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____false_ = std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char______true_::find_56 ( LvalueRef::bind(&raw mut ( * this ) . __base ) , LvalueRef ::bind ( key ) , ) ;
;
;
if { temporary!(__tmp_31: std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____false_ = ZeroInitialization::zero_init());! (   { let _a: *const std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____false_  = & position ; temporary!(__tmp_31 = std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char______true_::end_21 ( LvalueRef::bind(&raw mut ( * this ) . __base ) , ) ); operator_eq_47 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( & mut __tmp_31 ) , ) }   ) } { match ({ ( * value ) .as_ptr()  },  & mut (  * std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____false_ :: operator_arrow ( LvalueRef::bind(&raw const position ) , )   ).1  as *mut Vec<libc::c_char>  ,) { (mut __tmp_32, __tmp_33,) => { {let mut __s = ::std::slice::from_raw_parts( __tmp_32  , libc::strlen( __tmp_32  )).to_vec(); __s.push(0); (  * __tmp_33   ) = __s;} } } ;
__return .write ( ( position  ,  false  ) ) ;
return ;
;
} std_map_int__std_basic_string_char__std_char_traits_char___std_allocator_char____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____::emplace_8_int_const_char__ref_arr2arr_0 ( LvalueRef::bind(this ) , __return , RvalueRef ::bind ( key ) , value , ) ;
return ;
;
} pub unsafe fn try_emplace_15_const_char__ref_arr2arr ( this: LvalueRef<Self> , mut _a0 : std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____true_ , key: RvalueRef<i32 >, args : *const [ libc::c_char ; 2] , ) -> std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____false_ { let this =  this.as_ptr() as *mut std_map_int__std_basic_string_char__std_char_traits_char___std_allocator_char____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____  ; let key =  key.as_ptr() as *mut i32  ; return { temporary!(__tmp_34: (std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____false_, bool) = ZeroInitialization::zero_init());( *temporary!(__tmp_34, std_map_int__std_basic_string_char__std_char_traits_char___std_allocator_char____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____::__try_emplace_18_int_const_char__ref_arr2arr ( LvalueRef::bind(this ) , &raw mut __tmp_34 , RvalueRef ::bind ( key ) , args , ) )   ).0 } ;
} pub unsafe fn insert_or_assign_17_const_char__ref_arr2arr ( this: LvalueRef<Self> , mut _a0 : std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____true_ , key: RvalueRef<i32 >, value : *const [ libc::c_char ; 2] , ) -> std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____false_ { let this =  this.as_ptr() as *mut std_map_int__std_basic_string_char__std_char_traits_char___std_allocator_char____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____  ; let key =  key.as_ptr() as *mut i32  ; return { temporary!(__tmp_35: (std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____false_, bool) = ZeroInitialization::zero_init());( *temporary!(__tmp_35, std_map_int__std_basic_string_char__std_char_traits_char___std_allocator_char____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____::insert_or_assign_13_const_char__ref_arr2arr ( LvalueRef::bind(this ) , &raw mut __tmp_35 , RvalueRef ::bind ( key ) , value , ) )   ).0 } ;
} unsafe fn __try_emplace_18_int_const_char__ref_arr2arr ( this: LvalueRef<Self> , __return: *mut (std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____false_, bool) , key: RvalueRef<i32 >, args : *const [ libc::c_char ; 2] , ) { let this =  this.as_ptr() as *mut std_map_int__std_basic_string_char__std_char_traits_char___std_allocator_char____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____  ; let key =  key.as_ptr() as *mut i32  ; let mut parent : *mut std___cpp2rust_tree_link = std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char______true_::__unique_parent ( LvalueRef::bind(&raw const ( * this ) . __base ) , LvalueRef ::bind ( key ) , ) ;
;
;
if ( parent ).is_null() { __return .write ( ( std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char______true_::lower_bound_60 ( LvalueRef::bind(&raw mut ( * this ) . __base ) , LvalueRef ::bind ( key ) , )  ,  false  ) ) ;
return ;
;
} __return .write ( { temporary!(__tmp_36: std___cpp2rust_mapped = ZeroInitialization::zero_init());(   { let __object = &raw mut ( * this ) . __base ; let _node: *mut std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char____  =   { temporary!(__tmp_36 = <std___cpp2rust_mapped >::default() ); std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char______true_::__new_77_struct_std___cpp2rust_mapped_int_const_char__ref_arr2arr ( LvalueRef::bind(&raw const ( * this ) . __base ) , RvalueRef ::bind ( & mut __tmp_36 ) , RvalueRef ::bind ( key ) , args , ) }   ; std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char______true_::__attach ( LvalueRef::bind(__object) , parent , _node , ) }    ,  true  ) } ) ;
return ;
;
} }
pub unsafe fn erase_if_67(
    container: LvalueRef<std_map_int__std_basic_string_char__std_char_traits_char___std_allocator_char____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____ >,
    mut predicate: FnPtr<Generic>,
) -> usize {
    let container =  container.as_ptr() as *mut std_map_int__std_basic_string_char__std_char_traits_char___std_allocator_char____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____  ;
    return __cpp2rust_erase_nodes_if_46(
        LvalueRef::bind(container),
        LvalueRef::bind(&mut predicate),
    );
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct std_queue_int__std_deque_int__std_allocator_int___ {
    c: std_deque_int__std_allocator_int__,
}
impl std_queue_int__std_deque_int__std_allocator_int___ {
    pub unsafe fn constructor_1(this: *mut Self) {
        std_deque_int__std_allocator_int__::constructor_1(&raw mut (*this).c);
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).c));
            }
        });
    }
    pub unsafe fn push_16(this: LvalueRef<Self>, value: RvalueRef<i32>) {
        let this = this.as_ptr() as *mut std_queue_int__std_deque_int__std_allocator_int___;
        let value = value.as_ptr() as *mut i32;
        std_deque_int__std_allocator_int__::push_back_46(
            LvalueRef::bind(&raw mut (*this).c),
            RvalueRef::bind(value),
        );
    }
    pub unsafe fn __container(
        this: LvalueRef<Const<Self>>,
    ) -> LvalueRef<Const<std_deque_int__std_allocator_int__>> {
        let this = this.as_ptr() as *const std_queue_int__std_deque_int__std_allocator_int___;
        return LvalueRef::bind(&(*this).c);
    }
    pub unsafe fn constructor_10(
        this: *mut Self,
        _a0: LvalueRef<Const<std_queue_int__std_deque_int__std_allocator_int___>>,
    ) {
        let _a0 = _a0.as_ptr() as *const std_queue_int__std_deque_int__std_allocator_int___;
        std_deque_int__std_allocator_int__::constructor_7(
            &raw mut (*this).c,
            LvalueRef::bind(&(*_a0).c),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).c));
            }
        });
    }
    pub unsafe fn constructor_11(
        this: *mut Self,
        _a0: RvalueRef<std_queue_int__std_deque_int__std_allocator_int___>,
    ) {
        let _a0 = _a0.as_ptr() as *mut std_queue_int__std_deque_int__std_allocator_int___;
        std_deque_int__std_allocator_int__::constructor_9(
            &raw mut (*this).c,
            RvalueRef::bind(&mut (*_a0).c),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).c));
            }
        });
    }
}
pub unsafe fn operator_eq_68(
    a: LvalueRef<Const<std_queue_int__std_deque_int__std_allocator_int___>>,
    b: LvalueRef<Const<std_queue_int__std_deque_int__std_allocator_int___>>,
) -> bool {
    let a = a.as_ptr() as *const std_queue_int__std_deque_int__std_allocator_int___;
    let b = b.as_ptr() as *const std_queue_int__std_deque_int__std_allocator_int___;
    return {
        let _a: *const std_deque_int__std_allocator_int__ =
            (std_queue_int__std_deque_int__std_allocator_int___::__container(LvalueRef::bind(
                &raw const (*a),
            )))
            .as_ptr() as *const std_deque_int__std_allocator_int__;
        let _b: *const std_deque_int__std_allocator_int__ =
            (std_queue_int__std_deque_int__std_allocator_int___::__container(LvalueRef::bind(
                &raw const (*b),
            )))
            .as_ptr() as *const std_deque_int__std_allocator_int__;
        operator_eq_52(LvalueRef::bind(_a), LvalueRef::bind(_b))
    };
}
pub unsafe fn operator_cmp_69(
    a: LvalueRef<Const<std_queue_int__std_deque_int__std_allocator_int___>>,
    b: LvalueRef<Const<std_queue_int__std_deque_int__std_allocator_int___>>,
) -> libcc2rs::StrongOrdering {
    let a = a.as_ptr() as *const std_queue_int__std_deque_int__std_allocator_int___;
    let b = b.as_ptr() as *const std_queue_int__std_deque_int__std_allocator_int___;
    return {
        let _a: *const std_deque_int__std_allocator_int__ =
            (std_queue_int__std_deque_int__std_allocator_int___::__container(LvalueRef::bind(
                &raw const (*a),
            )))
            .as_ptr() as *const std_deque_int__std_allocator_int__;
        let _b: *const std_deque_int__std_allocator_int__ =
            (std_queue_int__std_deque_int__std_allocator_int___::__container(LvalueRef::bind(
                &raw const (*b),
            )))
            .as_ptr() as *const std_deque_int__std_allocator_int__;
        operator_cmp_53(LvalueRef::bind(_a), LvalueRef::bind(_b))
    };
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct std_set_int__std_less_int___std_allocator_int__ { pub __base : std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_ , }
impl std_set_int__std_less_int___std_allocator_int__ {
    pub unsafe fn swap(
        this: LvalueRef<Self>,
        other: LvalueRef<std_set_int__std_less_int___std_allocator_int__>,
    ) {
        let this = this.as_ptr() as *mut std_set_int__std_less_int___std_allocator_int__;
        let other = other.as_ptr() as *mut std_set_int__std_less_int___std_allocator_int__;
        std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::swap ( LvalueRef::bind(&raw mut ( * this ) . __base ) , LvalueRef ::bind ( & mut ( * other ) . __base ) , ) ;
    }
    pub unsafe fn constructor_3(
        this: *mut Self,
        _a0: LvalueRef<Const<std_set_int__std_less_int___std_allocator_int__>>,
    ) {
        let _a0 = _a0.as_ptr() as *const std_set_int__std_less_int___std_allocator_int__;
        std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::constructor_10(&raw mut (*this).__base, LvalueRef::bind(& ( * _a0 ) . __base )) ;
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
    }
    pub unsafe fn constructor_4(
        this: *mut Self,
        _a0: RvalueRef<std_set_int__std_less_int___std_allocator_int__>,
    ) {
        let _a0 = _a0.as_ptr() as *mut std_set_int__std_less_int___std_allocator_int__;
        std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::constructor_12(&raw mut (*this).__base, RvalueRef::bind(& mut ( * _a0 ) . __base )) ;
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
    }
    pub unsafe fn constructor_11(this: *mut Self, __a0: ParameterObject<CxxInitializerList<i32>>) {
        let __a0 = __a0.as_ptr() as *mut CxxInitializerList<i32>;
        std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::constructor_7(&raw mut (*this).__base, ParameterObject::bind(__a0) ) ;
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct std_stack_int__std_deque_int__std_allocator_int___ {
    c: std_deque_int__std_allocator_int__,
}
impl std_stack_int__std_deque_int__std_allocator_int___ {
    pub unsafe fn constructor_1(this: *mut Self) {
        std_deque_int__std_allocator_int__::constructor_1(&raw mut (*this).c);
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).c));
            }
        });
    }
    pub unsafe fn push_14(this: LvalueRef<Self>, value: RvalueRef<i32>) {
        let this = this.as_ptr() as *mut std_stack_int__std_deque_int__std_allocator_int___;
        let value = value.as_ptr() as *mut i32;
        std_deque_int__std_allocator_int__::push_back_46(
            LvalueRef::bind(&raw mut (*this).c),
            RvalueRef::bind(value),
        );
    }
    pub unsafe fn __container(
        this: LvalueRef<Const<Self>>,
    ) -> LvalueRef<Const<std_deque_int__std_allocator_int__>> {
        let this = this.as_ptr() as *const std_stack_int__std_deque_int__std_allocator_int___;
        return LvalueRef::bind(&(*this).c);
    }
    pub unsafe fn constructor_10(
        this: *mut Self,
        _a0: LvalueRef<Const<std_stack_int__std_deque_int__std_allocator_int___>>,
    ) {
        let _a0 = _a0.as_ptr() as *const std_stack_int__std_deque_int__std_allocator_int___;
        std_deque_int__std_allocator_int__::constructor_7(
            &raw mut (*this).c,
            LvalueRef::bind(&(*_a0).c),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).c));
            }
        });
    }
    pub unsafe fn constructor_11(
        this: *mut Self,
        _a0: RvalueRef<std_stack_int__std_deque_int__std_allocator_int___>,
    ) {
        let _a0 = _a0.as_ptr() as *mut std_stack_int__std_deque_int__std_allocator_int___;
        std_deque_int__std_allocator_int__::constructor_9(
            &raw mut (*this).c,
            RvalueRef::bind(&mut (*_a0).c),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).c));
            }
        });
    }
}
pub unsafe fn operator_cmp_70(
    a: LvalueRef<Const<std_stack_int__std_deque_int__std_allocator_int___>>,
    b: LvalueRef<Const<std_stack_int__std_deque_int__std_allocator_int___>>,
) -> libcc2rs::StrongOrdering {
    let a = a.as_ptr() as *const std_stack_int__std_deque_int__std_allocator_int___;
    let b = b.as_ptr() as *const std_stack_int__std_deque_int__std_allocator_int___;
    return {
        let _a: *const std_deque_int__std_allocator_int__ =
            (std_stack_int__std_deque_int__std_allocator_int___::__container(LvalueRef::bind(
                &raw const (*a),
            )))
            .as_ptr() as *const std_deque_int__std_allocator_int__;
        let _b: *const std_deque_int__std_allocator_int__ =
            (std_stack_int__std_deque_int__std_allocator_int___::__container(LvalueRef::bind(
                &raw const (*b),
            )))
            .as_ptr() as *const std_deque_int__std_allocator_int__;
        operator_cmp_53(LvalueRef::bind(_a), LvalueRef::bind(_b))
    };
}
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
impl std___cpp2rust_hash_node_std_pair_const_int__int__ {
    pub unsafe fn constructor_1_1(this: *mut Self, args: RvalueRef<(i32, i32)>) {
        let args = args.as_ptr() as *mut (i32, i32);
        (&raw mut (*this).__base).write(<std___cpp2rust_hash_link>::default());
        (&raw mut (*this).code).write(0_usize);
        move_keyed_pair(&raw mut (*this).value, (args).bind_rvalue());
    }
}
impl std___cpp2rust_hash_node_std_pair_const_int__int__ {
    pub unsafe fn constructor_1_2(this: *mut Self, args: LvalueRef<(i32, i32)>) {
        let args = args.as_ptr() as *mut (i32, i32);
        (&raw mut (*this).__base).write(<std___cpp2rust_hash_link>::default());
        (&raw mut (*this).code).write(0_usize);
        Constructor::construct(&raw mut (*this).value, ((args).bind_lvalue_const(),));
    }
}
impl std___cpp2rust_hash_node_std_pair_const_int__int__ {
    pub unsafe fn constructor_1_3(this: *mut Self, args: RvalueRef<(i64, i64)>) {
        let args = args.as_ptr() as *mut (i64, i64);
        (&raw mut (*this).__base).write(<std___cpp2rust_hash_link>::default());
        (&raw mut (*this).code).write(0_usize);
        Constructor::construct(&raw mut (*this).value, ((args).bind_rvalue(),));
    }
}
impl std___cpp2rust_hash_node_std_pair_const_int__int__ {
    pub unsafe fn constructor_1_5(this: *mut Self, args_0: RvalueRef<i32>, args_1: RvalueRef<i32>) {
        let args_0 = args_0.as_ptr() as *mut i32;
        let args_1 = args_1.as_ptr() as *mut i32;
        (&raw mut (*this).__base).write(<std___cpp2rust_hash_link>::default());
        (&raw mut (*this).code).write(0_usize);
        (&raw mut (*this).value).write((*args_0, *args_1));
    }
}
impl std___cpp2rust_hash_node_std_pair_const_int__int__ {
    pub unsafe fn constructor_2_4(
        this: *mut Self,
        mut _a0: std___cpp2rust_mapped,
        key: RvalueRef<i32>,
        args: RvalueRef<i32>,
    ) {
        let key = key.as_ptr() as *mut i32;
        let args = args.as_ptr() as *mut i32;
        (&raw mut (*this).__base).write(<std___cpp2rust_hash_link>::default());
        (&raw mut (*this).code).write(0_usize);
        {
            (&raw mut (*&raw mut (*this).value).0).write(*key);
            (&raw mut (*&raw mut (*this).value).1).write(*args);
        };
    }
}
impl std___cpp2rust_hash_node_std_pair_const_int__int__ {
    pub unsafe fn constructor_2_6(
        this: *mut Self,
        mut _a0: std___cpp2rust_mapped,
        key: RvalueRef<i32>,
    ) {
        let key = key.as_ptr() as *mut i32;
        (&raw mut (*this).__base).write(<std___cpp2rust_hash_link>::default());
        (&raw mut (*this).code).write(0_usize);
        {
            (&raw mut (*&raw mut (*this).value).0).write(*key);
            (&raw mut (*&raw mut (*this).value).1).write(0_i32);
        };
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_hash_node_std_pair_const_int__int__ {
    pub __base: std___cpp2rust_hash_link,
    pub code: usize,
    pub value: (i32, i32),
}
pub unsafe fn __cpp2rust_next_bucket_count_71(mut n: usize) -> usize {
    if (n) < (14_usize) {
        return (*std::cell::LazyCell::force_mut(&mut *&raw mut small_72))[n] as usize;
    }
    let mut count: usize = (::std::mem::size_of::<[u32; 239]>() as usize)
        .wrapping_div(::std::mem::size_of::<u32>() as usize);
    let mut first: usize = 0_usize;
    'loop_: while (count) > (0_usize) {
        let mut half: usize = (count).wrapping_div(2_usize);
        if ((*std::cell::LazyCell::force_mut(&mut *&raw mut primes_73))[(first).wrapping_add(half)]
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
        (*std::cell::LazyCell::force_mut(&mut *&raw mut primes_73))[first] as usize
    } else {
        (n) | (1_usize)
    };
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_hash_iterator_std_pair_const_int__int___false_ {
    pub __link_: *mut std___cpp2rust_hash_link,
}
impl std___cpp2rust_hash_iterator_std_pair_const_int__int___false_ {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn constructor_2(this: *mut Self, mut link: *mut std___cpp2rust_hash_link) {
        (&raw mut (*this).__link_).write(link);
    }
    pub unsafe fn operator_deref(this: LvalueRef<Const<Self>>) -> LvalueRef<(i32, i32)> {
        let this =
            this.as_ptr() as *const std___cpp2rust_hash_iterator_std_pair_const_int__int___false_;
        return LvalueRef::bind(
            &mut (*(derived_ptr!(
                (*this).__link_,
                std___cpp2rust_hash_node_std_pair_const_int__int__,
                __base
            ) as *mut std___cpp2rust_hash_node_std_pair_const_int__int__))
                .value,
        );
    }
    pub unsafe fn operator_arrow(this: LvalueRef<Const<Self>>) -> *mut (i32, i32) {
        let this =
            this.as_ptr() as *const std___cpp2rust_hash_iterator_std_pair_const_int__int___false_;
        return &mut (*(derived_ptr!(
            (*this).__link_,
            std___cpp2rust_hash_node_std_pair_const_int__int__,
            __base
        ) as *mut std___cpp2rust_hash_node_std_pair_const_int__int__))
            .value as *mut (i32, i32);
    }
    pub unsafe fn operator_inc_6(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std___cpp2rust_hash_iterator_std_pair_const_int__int___false_> {
        let this =
            this.as_ptr() as *mut std___cpp2rust_hash_iterator_std_pair_const_int__int___false_;
        (*this).__link_ = (*(*this).__link_).next;
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn operator_post_inc_7(
        this: LvalueRef<Self>,
        mut _a0: i32,
    ) -> std___cpp2rust_hash_iterator_std_pair_const_int__int___false_ {
        let this =
            this.as_ptr() as *mut std___cpp2rust_hash_iterator_std_pair_const_int__int___false_;
        let mut old: std___cpp2rust_hash_iterator_std_pair_const_int__int___false_ = *this;
        (*this).__link_ = (*(*this).__link_).next;
        return old;
    }
}
impl IteratorTraits for std___cpp2rust_hash_iterator_std_pair_const_int__int___false_ {
    type DifferenceType = isize;
    type ValueType = (i32, i32);
    type Pointer = *mut (i32, i32);
    type Reference = LvalueRef<(i32, i32)>;
    type IteratorCategory = ForwardIteratorTag;
}
impl Default for std___cpp2rust_hash_iterator_std_pair_const_int__int___false_ {
    fn default() -> Self {
        unsafe {
            std___cpp2rust_hash_iterator_std_pair_const_int__int___false_ {
                __link_: std::ptr::null_mut(),
            }
        }
    }
}
impl std___cpp2rust_hash_iterator_std_pair_const_int__int___true_ {
    pub unsafe fn constructor_3_1(
        this: *mut Self,
        other: LvalueRef<Const<std___cpp2rust_hash_iterator_std_pair_const_int__int___false_>>,
    ) {
        let other =
            other.as_ptr() as *const std___cpp2rust_hash_iterator_std_pair_const_int__int___false_;
        (&raw mut (*this).__link_).write((*other).__link_);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_hash_iterator_std_pair_const_int__int___true_ {
    pub __link_: *mut std___cpp2rust_hash_link,
}
impl std___cpp2rust_hash_iterator_std_pair_const_int__int___true_ {}
impl IteratorTraits for std___cpp2rust_hash_iterator_std_pair_const_int__int___true_ {
    type DifferenceType = isize;
    type ValueType = (i32, i32);
    type Pointer = *const (i32, i32);
    type Reference = LvalueRef<Const<(i32, i32)>>;
    type IteratorCategory = ForwardIteratorTag;
}
pub unsafe fn operator_eq_74(
    a: LvalueRef<Const<std___cpp2rust_hash_iterator_std_pair_const_int__int___false_>>,
    b: LvalueRef<Const<std___cpp2rust_hash_iterator_std_pair_const_int__int___false_>>,
) -> bool {
    let a = a.as_ptr() as *const std___cpp2rust_hash_iterator_std_pair_const_int__int___false_;
    let b = b.as_ptr() as *const std___cpp2rust_hash_iterator_std_pair_const_int__int___false_;
    return ((*a).__link_) == ((*b).__link_);
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_hash_local_iterator_std_pair_const_int__int___false_ {
    pub __base: std___cpp2rust_hash_iterator_std_pair_const_int__int___false_,
    pub __bucket_: usize,
    pub __bucket_count_: usize,
}
impl std___cpp2rust_hash_local_iterator_std_pair_const_int__int___false_ {}
impl IteratorTraits for std___cpp2rust_hash_local_iterator_std_pair_const_int__int___false_ {
    type DifferenceType = isize;
    type ValueType = (i32, i32);
    type Pointer = *mut (i32, i32);
    type Reference = LvalueRef<(i32, i32)>;
    type IteratorCategory = ForwardIteratorTag;
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_hash_local_iterator_std_pair_const_int__int___true_ {
    pub __base: std___cpp2rust_hash_iterator_std_pair_const_int__int___true_,
    pub __bucket_: usize,
    pub __bucket_count_: usize,
}
impl std___cpp2rust_hash_local_iterator_std_pair_const_int__int___true_ {}
impl IteratorTraits for std___cpp2rust_hash_local_iterator_std_pair_const_int__int___true_ {
    type DifferenceType = isize;
    type ValueType = (i32, i32);
    type Pointer = *const (i32, i32);
    type Reference = LvalueRef<Const<(i32, i32)>>;
    type IteratorCategory = ForwardIteratorTag;
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord)]
pub struct std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____false_
{
    head_: *mut std___cpp2rust_hash_link,
    buckets_: *mut *mut std___cpp2rust_hash_link,
    bucket_count_: usize,
    size_: usize,
    max_load_factor_: f32,
    next_resize_: usize,
    hash_: std_hash_int_,
    equal_: std_equal_to_int_,
    allocator_: CxxAllocator<(i32, i32)>,
}
impl std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____false_ { pub unsafe fn constructor_1(this: *mut Self, mut buckets: usize , hash: LvalueRef<Const<std_hash_int_ >>, equal: LvalueRef<Const<std_equal_to_int_ >>, allocator: LvalueRef<Const<CxxAllocator<(i32, i32)> >>, ) { let hash =  hash.as_ptr() as *const std_hash_int_  ; let equal =  equal.as_ptr() as *const std_equal_to_int_  ; let allocator =  allocator.as_ptr() as *const CxxAllocator<(i32, i32)>  ; (&raw mut (*this).head_).write( Box::leak(Box::<std___cpp2rust_hash_link >::new(<std___cpp2rust_hash_link >::default() )) as *mut std___cpp2rust_hash_link   ); (&raw mut (*this).buckets_).write(std::ptr::null_mut() ); (&raw mut (*this).bucket_count_).write(0_usize ); (&raw mut (*this).size_).write(0_usize ); (&raw mut (*this).max_load_factor_).write(1_f32 ); (&raw mut (*this).next_resize_).write(0_usize ); (&raw mut (*this).hash_).write(  * hash   ); (&raw mut (*this).equal_).write(  * equal   ); (&raw mut (*this).allocator_).write(Default::default() ); let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).allocator_));
 } }); std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____false_::__reset ( LvalueRef::bind(this ) , 1_usize , ) ;
  { let __object = this ; let _count: usize  = std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____false_::__next_bucket_count ( LvalueRef::bind(this ) , buckets , ) ; std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____false_::__reset ( LvalueRef::bind(__object) , _count , ) }   ;
} pub unsafe fn constructor_13(this: *mut Self, other: LvalueRef<Const<std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____false_ >>, ) { let other =  other.as_ptr() as *const std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____false_  ; (&raw mut (*this).head_).write( Box::leak(Box::<std___cpp2rust_hash_link >::new(<std___cpp2rust_hash_link >::default() )) as *mut std___cpp2rust_hash_link   ); (&raw mut (*this).buckets_).write(std::ptr::null_mut() ); (&raw mut (*this).bucket_count_).write(0_usize ); (&raw mut (*this).size_).write(0_usize ); (&raw mut (*this).max_load_factor_).write(1_f32 ); (&raw mut (*this).next_resize_).write(0_usize ); (&raw mut (*this).hash_).write(( * other ) . hash_ ); (&raw mut (*this).equal_).write(( * other ) . equal_ ); __cpp2rust_copied_27 ( &raw mut (*this).allocator_ , LvalueRef ::bind ( & ( * other ) . allocator_ ) , ) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).allocator_));
 } }); std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____false_::__copy_from ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
} pub unsafe fn constructor_15(this: *mut Self, other: RvalueRef<std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____false_ >, ) { let other =  other.as_ptr() as *mut std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____false_  ; (&raw mut (*this).head_).write(( * other ) . head_ ); (&raw mut (*this).buckets_).write(( * other ) . buckets_ ); (&raw mut (*this).bucket_count_).write(( * other ) . bucket_count_ ); (&raw mut (*this).size_).write(( * other ) . size_ ); (&raw mut (*this).max_load_factor_).write(( * other ) . max_load_factor_ ); (&raw mut (*this).next_resize_).write(( * other ) . next_resize_ ); (&raw mut (*this).hash_).write(( * other ) . hash_ ); (&raw mut (*this).equal_).write(( * other ) . equal_ ); (&raw mut (*this).allocator_).write(Default::default() ); let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).allocator_));
 } }); ( * other ) . head_ =  Box::leak(Box::<std___cpp2rust_hash_link >::new(<std___cpp2rust_hash_link >::default() )) as *mut std___cpp2rust_hash_link   ;
( * other ) . buckets_ = std::ptr::null_mut() ;
( * other ) . size_ = 0_usize ;
( * other ) . next_resize_ = 0_usize ;
std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____false_::__reset ( LvalueRef::bind(&raw mut ( * other ) ) , 1_usize , ) ;
} pub unsafe fn begin_21 ( this: LvalueRef<Self> , ) -> std___cpp2rust_hash_iterator_std_pair_const_int__int___false_ { let this =  this.as_ptr() as *mut std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____false_  ; return { let mut __v: std___cpp2rust_hash_iterator_std_pair_const_int__int___false_  = ZeroInitialization::zero_init(); std___cpp2rust_hash_iterator_std_pair_const_int__int___false_::constructor_2(&raw mut __v, ( * ( * this ) . head_ ) . next ) ;
__v } ;
} pub unsafe fn end_24 ( this: LvalueRef<Self> , ) -> std___cpp2rust_hash_iterator_std_pair_const_int__int___false_ { let this =  this.as_ptr() as *mut std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____false_  ; return { let mut __v: std___cpp2rust_hash_iterator_std_pair_const_int__int___false_  = ZeroInitialization::zero_init(); std___cpp2rust_hash_iterator_std_pair_const_int__int___false_::constructor_2(&raw mut __v, std::ptr::null_mut() ) ;
__v } ;
} pub unsafe fn size ( this: LvalueRef<Const<Self>> , ) -> usize { let this =  this.as_ptr() as *const std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____false_  ; return ( * this ) . size_ ;
} pub unsafe fn clear ( this: LvalueRef<Self> , ) { let _noexcept = ::libcc2rs::NoExcept::new(); let this =  this.as_ptr() as *mut std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____false_  ; std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____false_::__destroy ( LvalueRef::bind(this ) , ) ;
  { let _count: usize  = ( * this ) . bucket_count_ ; std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____false_::__reset ( LvalueRef::bind(this ) , _count , ) }   ;
} pub unsafe fn insert_42 ( this: LvalueRef<Self> , value: RvalueRef<(i32, i32) >, ) -> std___cpp2rust_hash_iterator_std_pair_const_int__int___false_ { let this =  this.as_ptr() as *mut std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____false_  ; let value =  value.as_ptr() as *mut (i32, i32)  ; { return   { let __object = this ; let _node: *mut std___cpp2rust_hash_node_std_pair_const_int__int__  = std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____false_::__new_83_struct_std_pair_const_int__int_ ( LvalueRef::bind(( this ) .cast_const() ) , RvalueRef ::bind ( value ) , ) ; std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____false_::__insert_node ( LvalueRef::bind(__object) , _node , ) }   ;
} panic!("ub: non-void function does not return a value") } pub unsafe fn insert_45 ( this: LvalueRef<Self> , mut hint : std___cpp2rust_hash_iterator_std_pair_const_int__int___true_ , value: RvalueRef<(i32, i32) >, ) -> std___cpp2rust_hash_iterator_std_pair_const_int__int___false_ { let this =  this.as_ptr() as *mut std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____false_  ; let value =  value.as_ptr() as *mut (i32, i32)  ; { return   { let __object = this ; let _node: *mut std___cpp2rust_hash_node_std_pair_const_int__int__  = std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____false_::__new_83_struct_std_pair_const_int__int_ ( LvalueRef::bind(( this ) .cast_const() ) , RvalueRef ::bind ( value ) , ) ; std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____false_::__insert_hint ( LvalueRef::bind(__object) , hint , _node , ) }   ;
} panic!("ub: non-void function does not return a value") } pub unsafe fn extract_54 ( this: LvalueRef<Self> , __return: *mut std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int___ , mut position : std___cpp2rust_hash_iterator_std_pair_const_int__int___true_ , ) { let this =  this.as_ptr() as *mut std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____false_  ; std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int___::constructor_2(__return, std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____false_::__detach ( LvalueRef::bind(this ) , position . __link_ , ) , LvalueRef::bind(& ( * this ) . allocator_ )) ;
return ;
;
} pub unsafe fn insert_57 ( this: LvalueRef<Self> , mut hint : std___cpp2rust_hash_iterator_std_pair_const_int__int___true_ , node: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int___ >, ) -> std___cpp2rust_hash_iterator_std_pair_const_int__int___false_ { let this =  this.as_ptr() as *mut std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____false_  ; let node =  node.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int___  ; { return if std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int___::empty ( LvalueRef::bind(&raw const ( * node ) ) , ) { std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____false_::end_24 ( LvalueRef::bind(this ) , ) } else { std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____false_::__insert_hint ( LvalueRef::bind(this ) , hint , std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int___::__release ( LvalueRef::bind(&raw mut ( * node ) ) , ) , ) } ;
} panic!("ub: non-void function does not return a value") } pub unsafe fn rehash ( this: LvalueRef<Self> , mut count : usize , ) { let this =  this.as_ptr() as *mut std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____false_  ; let mut needed : usize =   { let _size: usize  = ( ( * this ) . size_ ) . wrapping_add ( 1_usize ) ; std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____false_::__buckets_for ( LvalueRef::bind(( this ) .cast_const() ) , _size , ) }   ;
;
;
count = std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____false_::__next_bucket_count ( LvalueRef::bind(this ) , if   ( count ) < ( needed )   { needed } else { count } , ) ;
if   ( count ) != ( ( * this ) . bucket_count_ )   { std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____false_::__rehash ( LvalueRef::bind(this ) , count , ) ;
} } pub unsafe fn reserve ( this: LvalueRef<Self> , mut size : usize , ) { let this =  this.as_ptr() as *mut std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____false_  ;   { let __object = this ; let _count: usize  = std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____false_::__buckets_for ( LvalueRef::bind(( this ) .cast_const() ) , size , ) ; std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____false_::rehash ( LvalueRef::bind(__object) , _count , ) }   ;
} pub unsafe fn __detach ( this: LvalueRef<Self> , mut link : *mut std___cpp2rust_hash_link , ) -> *mut std___cpp2rust_hash_node_std_pair_const_int__int__ { let this =  this.as_ptr() as *mut std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____false_  ; let mut bucket : usize = std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____false_::__bucket ( LvalueRef::bind(( this ) .cast_const() ) , ( link ) .cast_const() , ) ;
;
;
let mut previous : *mut std___cpp2rust_hash_link =   * ( * this ) . buckets_ . offset ( ( bucket ) as isize )   ;
;
;
'loop_: while   ( ( * previous ) . next ) != ( link )   { previous = ( * previous ) . next ;
} let mut next : *mut std___cpp2rust_hash_link = ( * link ) . next ;
;
;
let mut next_bucket : usize = if ! ( ( next ).is_null() ) { std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____false_::__bucket ( LvalueRef::bind(( this ) .cast_const() ) , ( next ) .cast_const() , ) } else { bucket } ;
;
;
if   ( next_bucket ) != ( bucket )   { ( * ( * this ) . buckets_ . offset ( ( next_bucket ) as isize ) ) = previous ;
} if (   ( previous ) == (   * ( * this ) . buckets_ . offset ( ( bucket ) as isize )   )   ) && (   ( ( next ).is_null() ) || (   ( next_bucket ) != ( bucket )   )   ) { ( * ( * this ) . buckets_ . offset ( ( bucket ) as isize ) ) = std::ptr::null_mut() ;
} ( * previous ) . next = next ;
( * link ) . next = std::ptr::null_mut() ;
( * this ) . size_ .prefix_dec() ;
return  derived_ptr!(link , std___cpp2rust_hash_node_std_pair_const_int__int__, __base) as *mut std___cpp2rust_hash_node_std_pair_const_int__int__   ;
} unsafe fn __delete ( this: LvalueRef<Const<Self>> , mut node : *mut std___cpp2rust_hash_node_std_pair_const_int__int__ , ) { let this =  this.as_ptr() as *const std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____false_  ; __cpp2rust_delete_21 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , node , ) ;
} unsafe fn __swap ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____false_ >, ) { let this =  this.as_ptr() as *mut std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____false_  ; let other =  other.as_ptr() as *mut std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____false_  ; swap((& mut ( * this ) . head_ ).bind_lvalue(), (& mut ( * other ) . head_ ).bind_lvalue()) ;
swap((& mut ( * this ) . buckets_ ).bind_lvalue(), (& mut ( * other ) . buckets_ ).bind_lvalue()) ;
swap(((& mut ( * this ) . bucket_count_  as *mut usize).cast::<u64>()).bind_lvalue(), ((& mut ( * other ) . bucket_count_  as *mut usize).cast::<u64>()).bind_lvalue()) ;
swap(((& mut ( * this ) . size_  as *mut usize).cast::<u64>()).bind_lvalue(), ((& mut ( * other ) . size_  as *mut usize).cast::<u64>()).bind_lvalue()) ;
swap((& mut ( * this ) . max_load_factor_ ).bind_lvalue(), (& mut ( * other ) . max_load_factor_ ).bind_lvalue()) ;
swap(((& mut ( * this ) . next_resize_  as *mut usize).cast::<u64>()).bind_lvalue(), ((& mut ( * other ) . next_resize_  as *mut usize).cast::<u64>()).bind_lvalue()) ;
swap((& mut ( * this ) . hash_ ).bind_lvalue(), (& mut ( * other ) . hash_ ).bind_lvalue()) ;
swap((& mut ( * this ) . equal_ ).bind_lvalue(), (& mut ( * other ) . equal_ ).bind_lvalue()) ;
} unsafe fn __take ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____false_ >, ) { let this =  this.as_ptr() as *mut std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____false_  ; let other =  other.as_ptr() as *mut std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____false_  ; if   { let _a: *const CxxAllocator<(i32, i32)>  = & ( * this ) . allocator_ ; let _b: *const CxxAllocator<(i32, i32)>  = & ( * other ) . allocator_ ; __cpp2rust_same_allocator_30 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( _b ) , ) }   { std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____false_::__swap ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
} else { { let mut position : std___cpp2rust_hash_iterator_std_pair_const_int__int___false_ = std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____false_::begin_21 ( LvalueRef::bind(&raw mut ( * other ) ) , ) ;
;
;
'loop_: while { temporary!(__tmp_37: std___cpp2rust_hash_iterator_std_pair_const_int__int___false_ = ZeroInitialization::zero_init());! (   { let _a: *const std___cpp2rust_hash_iterator_std_pair_const_int__int___false_  = & position ; temporary!(__tmp_37 = std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____false_::end_24 ( LvalueRef::bind(&raw mut ( * other ) ) , ) ); operator_eq_74 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( & mut __tmp_37 ) , ) }   ) } { 'for_body: {   { let __object = this ; let _node: *mut std___cpp2rust_hash_node_std_pair_const_int__int__  = std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____false_::__new_83_struct_std_pair_const_int__int_ ( LvalueRef::bind(( this ) .cast_const() ) , RvalueRef ::bind ( & mut ( * ((std___cpp2rust_hash_iterator_std_pair_const_int__int___false_ :: operator_deref ( LvalueRef::bind(&raw const position ) , ) ).as_ptr() as *mut (i32, i32) ) ) ) , ) ; std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____false_::__insert_node ( LvalueRef::bind(__object) , _node , ) }   ;
} std___cpp2rust_hash_iterator_std_pair_const_int__int___false_ :: operator_inc_6 ( LvalueRef::bind(&raw mut position ) , ) ;
} } std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____false_::clear ( LvalueRef::bind(&raw mut ( * other ) ) , ) ;
} } unsafe fn __key ( mut link : *const std___cpp2rust_hash_link , ) -> LvalueRef<Const<i32 >> { return LvalueRef ::bind (  (std___cpp2rust_key_of_map_int__int_::key ( LvalueRef ::bind ( & ( * (derived_ptr!(link , std___cpp2rust_hash_node_std_pair_const_int__int__, __base) as *const std___cpp2rust_hash_node_std_pair_const_int__int__ ) ) . value ) , ) ).as_ptr() as *const i32   ) ;
} unsafe fn __bucket ( this: LvalueRef<Const<Self>> , mut link : *const std___cpp2rust_hash_link , ) -> usize { let this =  this.as_ptr() as *const std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____false_  ; return ( ( * (derived_ptr!(link , std___cpp2rust_hash_node_std_pair_const_int__int__, __base) as *const std___cpp2rust_hash_node_std_pair_const_int__int__ ) ) . code ) . wrapping_rem ( ( * this ) . bucket_count_ ) ;
} unsafe fn __next_bucket_count ( this: LvalueRef<Self> , mut n : usize , ) -> usize { let this =  this.as_ptr() as *mut std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____false_  ; let mut count : usize = __cpp2rust_next_bucket_count_71 ( n , ) ;
;
;
if   ( n ) != ( 0_usize )   { ( * this ) . next_resize_ =   (   (   count as f64   ) * (   ( * this ) . max_load_factor_ as f64   )   ) as usize   ;
} return count ;
} unsafe fn __buckets_for ( this: LvalueRef<Const<Self>> , mut size : usize , ) -> usize { let this =  this.as_ptr() as *const std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____false_  ; let mut count : f64 =   (   size as f64   ) / (   ( * this ) . max_load_factor_ as f64   )   ;
;
;
let mut buckets : usize =   count as usize   ;
;
;
return if   (   buckets as f64   ) < ( count )   { ( buckets ) . wrapping_add ( 1_usize ) } else { buckets } ;
} unsafe fn __grow ( this: LvalueRef<Self> , mut n : usize , ) { let this =  this.as_ptr() as *mut std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____false_  ; if   ( ( ( * this ) . size_ ) . wrapping_add ( n ) ) <= ( ( * this ) . next_resize_ )   { ;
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
} ( { let __object = this ; let _count: usize  = std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____false_::__next_bucket_count ( LvalueRef::bind(this ) , count , ) ; std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____false_::__rehash ( LvalueRef::bind(__object) , _count , ) } ) ;
} else { ( * this ) . next_resize_ =   (   (   ( * this ) . bucket_count_ as f64   ) * (   ( * this ) . max_load_factor_ as f64   )   ) as usize   ;
} } unsafe fn __attach ( this: LvalueRef<Self> , mut node : *mut std___cpp2rust_hash_node_std_pair_const_int__int__ , mut code : usize , mut hint : *mut std___cpp2rust_hash_link , ) -> std___cpp2rust_hash_iterator_std_pair_const_int__int___false_ { let this =  this.as_ptr() as *mut std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____false_  ; { let mut after : bool = ( ! ( true ) ) && (   ( ( * this ) . size_ ) <= ( 20_usize )   ) ;
;
;
let key : *const i32 =  (std___cpp2rust_key_of_map_int__int_::key ( LvalueRef ::bind ( & ( * node ) . value ) , ) ).as_ptr() as *const i32   ;
;
;
'loop_: while ( ! ( ( hint ).is_null() ) ) && ( ! ( std_equal_to_int_ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . equal_ ) , LvalueRef ::bind ( key ) , LvalueRef ::bind (  (std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____false_::__key ( ( hint ) .cast_const() , ) ).as_ptr() as *const i32   ) , ) ) ) { hint = if after { ( * hint ) . next } else { std::ptr::null_mut() } ;
} std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____false_::__grow ( LvalueRef::bind(this ) , 1_usize , ) ;
( * node ) . code = code ;
let mut bucket : usize = ( code ) . wrapping_rem ( ( * this ) . bucket_count_ ) ;
;
;
let mut previous : *mut std___cpp2rust_hash_link = if ! ( ( hint ).is_null() ) { hint } else { std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____false_::__before ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind ( key ) , code , ) } ;
;
;
if ( previous ).is_null() { std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____false_::__link_first ( LvalueRef::bind(this ) ,  base_ptr!(node , __base) as *mut std___cpp2rust_hash_link   , bucket , ) ;
} else { if ( after ) && ( ( hint ).is_null() ) { previous = ( * previous ) . next ;
} ( * node ) . __base . next = ( * previous ) . next ;
( * previous ) . next =  base_ptr!(node , __base) as *mut std___cpp2rust_hash_link   ;
if ( ! ( ( ( * node ) . __base . next ).is_null() ) ) && (   ( std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____false_::__bucket ( LvalueRef::bind(( this ) .cast_const() ) , ( ( * node ) . __base . next ) .cast_const() , ) ) != ( bucket )   ) { ( * ( * this ) . buckets_ . offset ( ( std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____false_::__bucket ( LvalueRef::bind(( this ) .cast_const() ) , ( ( * node ) . __base . next ) .cast_const() , ) ) as isize ) ) =  base_ptr!(node , __base) as *mut std___cpp2rust_hash_link   ;
} } } ( * this ) . size_ .prefix_inc() ;
return { let mut __v: std___cpp2rust_hash_iterator_std_pair_const_int__int___false_  = ZeroInitialization::zero_init(); std___cpp2rust_hash_iterator_std_pair_const_int__int___false_::constructor_2(&raw mut __v,  base_ptr!(node , __base) as *mut std___cpp2rust_hash_link   ) ;
__v } ;
} unsafe fn __before ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<i32 >>, mut code : usize , ) -> *mut std___cpp2rust_hash_link { let this =  this.as_ptr() as *const std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____false_  ; let key =  key.as_ptr() as *const i32  ; let mut bucket : usize = ( code ) . wrapping_rem ( ( * this ) . bucket_count_ ) ;
;
;
let mut previous : *mut std___cpp2rust_hash_link =   * ( * this ) . buckets_ . offset ( ( bucket ) as isize )   ;
;
;
if ( previous ).is_null() { return std::ptr::null_mut() ;
} 'loop_: while ( ! ( ( ( * previous ) . next ).is_null() ) ) && (   ( std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____false_::__bucket ( LvalueRef::bind(this ) , ( ( * previous ) . next ) .cast_const() , ) ) == ( bucket )   ) { if (   ( ( * (derived_ptr!(( * previous ) . next , std___cpp2rust_hash_node_std_pair_const_int__int__, __base) as *mut std___cpp2rust_hash_node_std_pair_const_int__int__ ) ) . code ) == ( code )   ) && ( std_equal_to_int_ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . equal_ ) , LvalueRef ::bind ( key ) , LvalueRef ::bind (  (std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____false_::__key ( ( ( * previous ) . next ) .cast_const() , ) ).as_ptr() as *const i32   ) , ) ) { return previous ;
} previous = ( * previous ) . next ;
} return std::ptr::null_mut() ;
} unsafe fn __link_first ( this: LvalueRef<Self> , mut link : *mut std___cpp2rust_hash_link , mut bucket : usize , ) { let this =  this.as_ptr() as *mut std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____false_  ; if ! ( (   * ( * this ) . buckets_ . offset ( ( bucket ) as isize )   ).is_null() ) { ( * link ) . next = ( * ( * ( * this ) . buckets_ . offset ( ( bucket ) as isize ) ) ) . next ;
( * ( * ( * this ) . buckets_ . offset ( ( bucket ) as isize ) ) ) . next = link ;
;
return ;
;
} ( * link ) . next = ( * ( * this ) . head_ ) . next ;
( * ( * this ) . head_ ) . next = link ;
if ! ( ( ( * link ) . next ).is_null() ) { ( * ( * this ) . buckets_ . offset ( ( std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____false_::__bucket ( LvalueRef::bind(( this ) .cast_const() ) , ( ( * link ) . next ) .cast_const() , ) ) as isize ) ) = link ;
} ( * ( * this ) . buckets_ . offset ( ( bucket ) as isize ) ) = ( * this ) . head_ ;
} unsafe fn __insert_node ( this: LvalueRef<Self> , mut node : *mut std___cpp2rust_hash_node_std_pair_const_int__int__ , ) -> std___cpp2rust_hash_iterator_std_pair_const_int__int___false_ { let this =  this.as_ptr() as *mut std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____false_  ; let mut code : usize = std_hash_int_ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . hash_ ) ,   * ((std___cpp2rust_key_of_map_int__int_::key ( LvalueRef ::bind ( & ( * node ) . value ) , ) ).as_ptr() as *const i32 )   , ) ;
;
;
{ return std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____false_::__attach ( LvalueRef::bind(this ) , node , code , std::ptr::null_mut() , ) ;
} panic!("ub: non-void function does not return a value") } unsafe fn __insert_hint ( this: LvalueRef<Self> , mut hint : std___cpp2rust_hash_iterator_std_pair_const_int__int___true_ , mut node : *mut std___cpp2rust_hash_node_std_pair_const_int__int__ , ) -> std___cpp2rust_hash_iterator_std_pair_const_int__int___false_ { let this =  this.as_ptr() as *mut std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____false_  ; { let mut code : usize = std_hash_int_ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . hash_ ) ,   * ((std___cpp2rust_key_of_map_int__int_::key ( LvalueRef ::bind ( & ( * node ) . value ) , ) ).as_ptr() as *const i32 )   , ) ;
;
;
return std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____false_::__attach ( LvalueRef::bind(this ) , node , code , hint . __link_ , ) ;
} panic!("ub: non-void function does not return a value") } unsafe fn __rehash ( this: LvalueRef<Self> , mut count : usize , ) { let this =  this.as_ptr() as *mut std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____false_  ; let mut link : *mut std___cpp2rust_hash_link = ( * ( * this ) . head_ ) . next ;
;
;
( * ( * this ) . head_ ) . next = std::ptr::null_mut() ;
std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____false_::__reset_buckets ( LvalueRef::bind(this ) , count , ) ;
let mut previous : *mut std___cpp2rust_hash_link = std::ptr::null_mut() ;
;
;
let mut previous_bucket : usize = 0_usize ;
;
;
'loop_: while ! ( ( link ).is_null() ) { let mut next : *mut std___cpp2rust_hash_link = ( * link ) . next ;
;
;
let mut bucket : usize = std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____false_::__bucket ( LvalueRef::bind(( this ) .cast_const() ) , ( link ) .cast_const() , ) ;
;
;
if ( ! ( false ) ) && ( ! ( ( previous ).is_null() ) ) && (   ( previous_bucket ) == ( bucket )   ) { ( * link ) . next = ( * previous ) . next ;
( * previous ) . next = link ;
if ( ! ( ( ( * link ) . next ).is_null() ) ) && (   ( std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____false_::__bucket ( LvalueRef::bind(( this ) .cast_const() ) , ( ( * link ) . next ) .cast_const() , ) ) != ( bucket )   ) { ( * ( * this ) . buckets_ . offset ( ( std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____false_::__bucket ( LvalueRef::bind(( this ) .cast_const() ) , ( ( * link ) . next ) .cast_const() , ) ) as isize ) ) = link ;
} } else { std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____false_::__link_first ( LvalueRef::bind(this ) , link , bucket , ) ;
} previous = link ;
previous_bucket = bucket ;
link = next ;
} } unsafe fn __reset_buckets ( this: LvalueRef<Self> , mut count : usize , ) { let this =  this.as_ptr() as *mut std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____false_  ; if (   ( count ) != ( ( * this ) . bucket_count_ )   ) || ( ( ( * this ) . buckets_ ).is_null() ) { { let __p = ( * this ) . buckets_ ;
if !__p.is_null() { ::std::mem::drop(Box::from_raw(
          ::std::slice::from_raw_parts_mut(__p,
            libcc2rs::malloc_usable_size(__p as *mut ::libc::c_void) /
            ::std::mem::size_of::<*mut std___cpp2rust_hash_link >()))) } } ;
( * this ) . buckets_ = Box::leak((0..checked_array_size_75 ( count , ) ).map(|_| std::ptr::null_mut()).collect::<Box<[*mut std___cpp2rust_hash_link ]>>()) .as_mut_ptr() ;
( * this ) . bucket_count_ = count ;
} { let mut i : usize = 0_usize ;
;
;
'loop_: while   ( i ) < ( count )   { 'for_body: { ( * ( * this ) . buckets_ . offset ( ( i ) as isize ) ) = std::ptr::null_mut() ;
} i .prefix_inc() ;
} } } unsafe fn __reset ( this: LvalueRef<Self> , mut count : usize , ) { let this =  this.as_ptr() as *mut std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____false_  ; ( * ( * this ) . head_ ) . next = std::ptr::null_mut() ;
( * this ) . size_ = 0_usize ;
std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____false_::__reset_buckets ( LvalueRef::bind(this ) , count , ) ;
} unsafe fn __destroy ( this: LvalueRef<Self> , ) { let this =  this.as_ptr() as *mut std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____false_  ; let mut link : *mut std___cpp2rust_hash_link = ( * ( * this ) . head_ ) . next ;
;
;
'loop_: while ! ( ( link ).is_null() ) { let mut next : *mut std___cpp2rust_hash_link = ( * link ) . next ;
;
;
std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____false_::__delete ( LvalueRef::bind(( this ) .cast_const() ) ,  derived_ptr!(link , std___cpp2rust_hash_node_std_pair_const_int__int__, __base) as *mut std___cpp2rust_hash_node_std_pair_const_int__int__   , ) ;
link = next ;
} ( * ( * this ) . head_ ) . next = std::ptr::null_mut() ;
} unsafe fn __copy_from ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____false_ >>, ) { let this =  this.as_ptr() as *mut std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____false_  ; let other =  other.as_ptr() as *const std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____false_  ; std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____false_::__reset ( LvalueRef::bind(this ) , ( * other ) . bucket_count_ , ) ;
let mut last : *mut std___cpp2rust_hash_link = ( * this ) . head_ ;
;
;
{ let mut link : *mut std___cpp2rust_hash_link = ( * ( * other ) . head_ ) . next ;
;
;
'loop_: while ! ( ( link ).is_null() ) { 'for_body: { let mut node : *mut std___cpp2rust_hash_node_std_pair_const_int__int__ = std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____false_::__new_83_struct_std_pair_const_int__int__ref ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind ( & mut ( * (derived_ptr!(link , std___cpp2rust_hash_node_std_pair_const_int__int__, __base) as *mut std___cpp2rust_hash_node_std_pair_const_int__int__ ) ) . value ) , ) ;
;
;
( * node ) . code = ( * (derived_ptr!(link , std___cpp2rust_hash_node_std_pair_const_int__int__, __base) as *mut std___cpp2rust_hash_node_std_pair_const_int__int__ ) ) . code ;
( * last ) . next =  base_ptr!(node , __base) as *mut std___cpp2rust_hash_link   ;
let mut bucket : usize = std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____false_::__bucket ( LvalueRef::bind(( this ) .cast_const() ) ,  base_ptr!(node , __base) as *const std___cpp2rust_hash_link   , ) ;
;
;
if (   * ( * this ) . buckets_ . offset ( ( bucket ) as isize )   ).is_null() { ( * ( * this ) . buckets_ . offset ( ( bucket ) as isize ) ) = last ;
} last =  base_ptr!(node , __base) as *mut std___cpp2rust_hash_link   ;
} link = ( * link ) . next ;
} } ( * this ) . size_ = ( * other ) . size_ ;
( * this ) . max_load_factor_ = ( * other ) . max_load_factor_ ;
( * this ) . next_resize_ = ( * other ) . next_resize_ ;
} pub unsafe fn insert_46_struct_std_pair_const_int__int__ref_0 ( this: LvalueRef<Self> , mut hint : std___cpp2rust_hash_iterator_std_pair_const_int__int___true_ , value: LvalueRef<(i32, i32) >, ) -> std___cpp2rust_hash_iterator_std_pair_const_int__int___false_ { let this =  this.as_ptr() as *mut std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____false_  ; let value =  value.as_ptr() as *mut (i32, i32)  ; return   { let __object = this ; let _node: *mut std___cpp2rust_hash_node_std_pair_const_int__int__  = std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____false_::__new_83_struct_std_pair_const_int__int__ref ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind ( value ) , ) ; std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____false_::__insert_hint ( LvalueRef::bind(__object) , hint , _node , ) }   ;
} unsafe fn __new_83_struct_std_pair_const_int__int_ ( this: LvalueRef<Const<Self>> , args: RvalueRef<(i32, i32) >, ) -> *mut std___cpp2rust_hash_node_std_pair_const_int__int__ { let this =  this.as_ptr() as *const std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____false_  ; let args =  args.as_ptr() as *mut (i32, i32)  ; return __cpp2rust_new_node_4 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , RvalueRef ::bind ( args ) , ) ;
} unsafe fn __new_83_struct_std_pair_const_int__int__ref ( this: LvalueRef<Const<Self>> , args: LvalueRef<(i32, i32) >, ) -> *mut std___cpp2rust_hash_node_std_pair_const_int__int__ { let this =  this.as_ptr() as *const std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____false_  ; let args =  args.as_ptr() as *mut (i32, i32)  ; return __cpp2rust_new_node_5 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , LvalueRef ::bind ( args ) , ) ;
} }
impl Destructible for std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____false_ { unsafe fn destroy ( this: LvalueRef<Self> , ) { let _noexcept = ::libcc2rs::NoExcept::new(); let this =  this.as_ptr() as *mut std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____false_  ; std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____false_::__destroy ( LvalueRef::bind(this ) , ) ;
{ let __p = ( * this ) . buckets_ ;
if !__p.is_null() { ::std::mem::drop(Box::from_raw(
          ::std::slice::from_raw_parts_mut(__p,
            libcc2rs::malloc_usable_size(__p as *mut ::libc::c_void) /
            ::std::mem::size_of::<*mut std___cpp2rust_hash_link >()))) } } ;
{ let __p = ( * this ) . head_ ;
if !__p.is_null() { ::std::mem::drop(Box::from_raw(__p)) } } ;
Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).allocator_));
} }
impl CopyAssignable for std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____false_ { unsafe fn copy_assign ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____false_ >>, ) -> LvalueRef<std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____false_ > { let this =  this.as_ptr() as *mut std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____false_  ; let other =  other.as_ptr() as *const std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____false_  ; if   ( ( this ) .cast_const() ) != (   other   )   { std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____false_::__destroy ( LvalueRef::bind(this ) , ) ;
_ = ( &raw const ( * this ) . hash_ , ( * other ) . hash_ ) ;
_ = ( &raw const ( * this ) . equal_ , ( * other ) . equal_ ) ;
  { let _allocator: *mut CxxAllocator<(i32, i32)>  = & mut ( * this ) . allocator_ ; let _other: *const CxxAllocator<(i32, i32)>  = & ( * other ) . allocator_ ; __cpp2rust_copy_allocator_40 ( LvalueRef ::bind ( _allocator ) , LvalueRef ::bind ( _other ) , ) }   ;
std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____false_::__copy_from ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
} return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
impl MoveAssignable for std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____false_ { unsafe fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____false_ >, ) -> LvalueRef<std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____false_ > { let this =  this.as_ptr() as *mut std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____false_  ; let other =  other.as_ptr() as *mut std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____false_  ; if   ( this ) != (   other   )   { std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____false_::clear ( LvalueRef::bind(this ) , ) ;
if   { let _a: *const CxxAllocator<(i32, i32)>  = & ( * this ) . allocator_ ; let _b: *const CxxAllocator<(i32, i32)>  = & ( * other ) . allocator_ ; __cpp2rust_takes_memory_33 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( _b ) , ) }   {   { let _allocator: *mut CxxAllocator<(i32, i32)>  = & mut ( * this ) . allocator_ ; let _other: *mut CxxAllocator<(i32, i32)>  = & mut ( * other ) . allocator_ ; __cpp2rust_move_allocator_36 ( LvalueRef ::bind ( _allocator ) , LvalueRef ::bind ( _other ) , ) }   ;
std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____false_::__swap ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
( * other ) . next_resize_ = 0_usize ;
std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____false_::__reset ( LvalueRef::bind(&raw mut ( * other ) ) , 1_usize , ) ;
} else { std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____false_::__take ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
} } return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord)]
pub struct std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_
{
    head_: *mut std___cpp2rust_hash_link,
    buckets_: *mut *mut std___cpp2rust_hash_link,
    bucket_count_: usize,
    size_: usize,
    max_load_factor_: f32,
    next_resize_: usize,
    hash_: std_hash_int_,
    equal_: std_equal_to_int_,
    allocator_: CxxAllocator<(i32, i32)>,
}
impl std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_ { pub unsafe fn constructor_1(this: *mut Self, mut buckets: usize , hash: LvalueRef<Const<std_hash_int_ >>, equal: LvalueRef<Const<std_equal_to_int_ >>, allocator: LvalueRef<Const<CxxAllocator<(i32, i32)> >>, ) { let hash =  hash.as_ptr() as *const std_hash_int_  ; let equal =  equal.as_ptr() as *const std_equal_to_int_  ; let allocator =  allocator.as_ptr() as *const CxxAllocator<(i32, i32)>  ; (&raw mut (*this).head_).write( Box::leak(Box::<std___cpp2rust_hash_link >::new(<std___cpp2rust_hash_link >::default() )) as *mut std___cpp2rust_hash_link   ); (&raw mut (*this).buckets_).write(std::ptr::null_mut() ); (&raw mut (*this).bucket_count_).write(0_usize ); (&raw mut (*this).size_).write(0_usize ); (&raw mut (*this).max_load_factor_).write(1_f32 ); (&raw mut (*this).next_resize_).write(0_usize ); (&raw mut (*this).hash_).write(  * hash   ); (&raw mut (*this).equal_).write(  * equal   ); (&raw mut (*this).allocator_).write(Default::default() ); let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).allocator_));
 } }); std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_::__reset ( LvalueRef::bind(this ) , 1_usize , ) ;
  { let __object = this ; let _count: usize  = std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_::__next_bucket_count ( LvalueRef::bind(this ) , buckets , ) ; std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_::__reset ( LvalueRef::bind(__object) , _count , ) }   ;
} pub unsafe fn constructor_13(this: *mut Self, other: LvalueRef<Const<std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_ >>, ) { let other =  other.as_ptr() as *const std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_  ; (&raw mut (*this).head_).write( Box::leak(Box::<std___cpp2rust_hash_link >::new(<std___cpp2rust_hash_link >::default() )) as *mut std___cpp2rust_hash_link   ); (&raw mut (*this).buckets_).write(std::ptr::null_mut() ); (&raw mut (*this).bucket_count_).write(0_usize ); (&raw mut (*this).size_).write(0_usize ); (&raw mut (*this).max_load_factor_).write(1_f32 ); (&raw mut (*this).next_resize_).write(0_usize ); (&raw mut (*this).hash_).write(( * other ) . hash_ ); (&raw mut (*this).equal_).write(( * other ) . equal_ ); __cpp2rust_copied_27 ( &raw mut (*this).allocator_ , LvalueRef ::bind ( & ( * other ) . allocator_ ) , ) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).allocator_));
 } }); std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_::__copy_from ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
} pub unsafe fn constructor_15(this: *mut Self, other: RvalueRef<std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_ >, ) { let other =  other.as_ptr() as *mut std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_  ; (&raw mut (*this).head_).write(( * other ) . head_ ); (&raw mut (*this).buckets_).write(( * other ) . buckets_ ); (&raw mut (*this).bucket_count_).write(( * other ) . bucket_count_ ); (&raw mut (*this).size_).write(( * other ) . size_ ); (&raw mut (*this).max_load_factor_).write(( * other ) . max_load_factor_ ); (&raw mut (*this).next_resize_).write(( * other ) . next_resize_ ); (&raw mut (*this).hash_).write(( * other ) . hash_ ); (&raw mut (*this).equal_).write(( * other ) . equal_ ); (&raw mut (*this).allocator_).write(Default::default() ); let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).allocator_));
 } }); ( * other ) . head_ =  Box::leak(Box::<std___cpp2rust_hash_link >::new(<std___cpp2rust_hash_link >::default() )) as *mut std___cpp2rust_hash_link   ;
( * other ) . buckets_ = std::ptr::null_mut() ;
( * other ) . size_ = 0_usize ;
( * other ) . next_resize_ = 0_usize ;
std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_::__reset ( LvalueRef::bind(&raw mut ( * other ) ) , 1_usize , ) ;
} pub unsafe fn begin_21 ( this: LvalueRef<Self> , ) -> std___cpp2rust_hash_iterator_std_pair_const_int__int___false_ { let this =  this.as_ptr() as *mut std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_  ; return { let mut __v: std___cpp2rust_hash_iterator_std_pair_const_int__int___false_  = ZeroInitialization::zero_init(); std___cpp2rust_hash_iterator_std_pair_const_int__int___false_::constructor_2(&raw mut __v, ( * ( * this ) . head_ ) . next ) ;
__v } ;
} pub unsafe fn end_24 ( this: LvalueRef<Self> , ) -> std___cpp2rust_hash_iterator_std_pair_const_int__int___false_ { let this =  this.as_ptr() as *mut std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_  ; return { let mut __v: std___cpp2rust_hash_iterator_std_pair_const_int__int___false_  = ZeroInitialization::zero_init(); std___cpp2rust_hash_iterator_std_pair_const_int__int___false_::constructor_2(&raw mut __v, std::ptr::null_mut() ) ;
__v } ;
} pub unsafe fn clear ( this: LvalueRef<Self> , ) { let _noexcept = ::libcc2rs::NoExcept::new(); let this =  this.as_ptr() as *mut std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_  ; std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_::__destroy ( LvalueRef::bind(this ) , ) ;
  { let _count: usize  = ( * this ) . bucket_count_ ; std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_::__reset ( LvalueRef::bind(this ) , _count , ) }   ;
} unsafe fn __delete ( this: LvalueRef<Const<Self>> , mut node : *mut std___cpp2rust_hash_node_std_pair_const_int__int__ , ) { let this =  this.as_ptr() as *const std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_  ; __cpp2rust_delete_21 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , node , ) ;
} unsafe fn __swap ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_ >, ) { let this =  this.as_ptr() as *mut std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_  ; let other =  other.as_ptr() as *mut std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_  ; swap((& mut ( * this ) . head_ ).bind_lvalue(), (& mut ( * other ) . head_ ).bind_lvalue()) ;
swap((& mut ( * this ) . buckets_ ).bind_lvalue(), (& mut ( * other ) . buckets_ ).bind_lvalue()) ;
swap(((& mut ( * this ) . bucket_count_  as *mut usize).cast::<u64>()).bind_lvalue(), ((& mut ( * other ) . bucket_count_  as *mut usize).cast::<u64>()).bind_lvalue()) ;
swap(((& mut ( * this ) . size_  as *mut usize).cast::<u64>()).bind_lvalue(), ((& mut ( * other ) . size_  as *mut usize).cast::<u64>()).bind_lvalue()) ;
swap((& mut ( * this ) . max_load_factor_ ).bind_lvalue(), (& mut ( * other ) . max_load_factor_ ).bind_lvalue()) ;
swap(((& mut ( * this ) . next_resize_  as *mut usize).cast::<u64>()).bind_lvalue(), ((& mut ( * other ) . next_resize_  as *mut usize).cast::<u64>()).bind_lvalue()) ;
swap((& mut ( * this ) . hash_ ).bind_lvalue(), (& mut ( * other ) . hash_ ).bind_lvalue()) ;
swap((& mut ( * this ) . equal_ ).bind_lvalue(), (& mut ( * other ) . equal_ ).bind_lvalue()) ;
} unsafe fn __take ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_ >, ) { let this =  this.as_ptr() as *mut std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_  ; let other =  other.as_ptr() as *mut std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_  ; if   { let _a: *const CxxAllocator<(i32, i32)>  = & ( * this ) . allocator_ ; let _b: *const CxxAllocator<(i32, i32)>  = & ( * other ) . allocator_ ; __cpp2rust_same_allocator_30 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( _b ) , ) }   { std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_::__swap ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
} else { { let mut position : std___cpp2rust_hash_iterator_std_pair_const_int__int___false_ = std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_::begin_21 ( LvalueRef::bind(&raw mut ( * other ) ) , ) ;
;
;
'loop_: while { temporary!(__tmp_38: std___cpp2rust_hash_iterator_std_pair_const_int__int___false_ = ZeroInitialization::zero_init());! (   { let _a: *const std___cpp2rust_hash_iterator_std_pair_const_int__int___false_  = & position ; temporary!(__tmp_38 = std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_::end_24 ( LvalueRef::bind(&raw mut ( * other ) ) , ) ); operator_eq_74 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( & mut __tmp_38 ) , ) }   ) } { 'for_body: { { let mut __v: (std___cpp2rust_hash_iterator_std_pair_const_int__int___false_, bool)  = ZeroInitialization::zero_init();   { let __object = this ; let _node: *mut std___cpp2rust_hash_node_std_pair_const_int__int__  = std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_::__new_83_struct_std_pair_const_int__int_ ( LvalueRef::bind(( this ) .cast_const() ) , RvalueRef ::bind ( & mut ( * ((std___cpp2rust_hash_iterator_std_pair_const_int__int___false_ :: operator_deref ( LvalueRef::bind(&raw const position ) , ) ).as_ptr() as *mut (i32, i32) ) ) ) , ) ; std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_::__insert_node ( LvalueRef::bind(__object) , &raw mut __v , _node , ) }   ;
} ;
} std___cpp2rust_hash_iterator_std_pair_const_int__int___false_ :: operator_inc_6 ( LvalueRef::bind(&raw mut position ) , ) ;
} } std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_::clear ( LvalueRef::bind(&raw mut ( * other ) ) , ) ;
} } unsafe fn __key ( mut link : *const std___cpp2rust_hash_link , ) -> LvalueRef<Const<i32 >> { return LvalueRef ::bind (  (std___cpp2rust_key_of_map_int__int_::key ( LvalueRef ::bind ( & ( * (derived_ptr!(link , std___cpp2rust_hash_node_std_pair_const_int__int__, __base) as *const std___cpp2rust_hash_node_std_pair_const_int__int__ ) ) . value ) , ) ).as_ptr() as *const i32   ) ;
} unsafe fn __bucket ( this: LvalueRef<Const<Self>> , mut link : *const std___cpp2rust_hash_link , ) -> usize { let this =  this.as_ptr() as *const std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_  ; return ( ( * (derived_ptr!(link , std___cpp2rust_hash_node_std_pair_const_int__int__, __base) as *const std___cpp2rust_hash_node_std_pair_const_int__int__ ) ) . code ) . wrapping_rem ( ( * this ) . bucket_count_ ) ;
} unsafe fn __next_bucket_count ( this: LvalueRef<Self> , mut n : usize , ) -> usize { let this =  this.as_ptr() as *mut std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_  ; let mut count : usize = __cpp2rust_next_bucket_count_71 ( n , ) ;
;
;
if   ( n ) != ( 0_usize )   { ( * this ) . next_resize_ =   (   (   count as f64   ) * (   ( * this ) . max_load_factor_ as f64   )   ) as usize   ;
} return count ;
} unsafe fn __grow ( this: LvalueRef<Self> , mut n : usize , ) { let this =  this.as_ptr() as *mut std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_  ; if   ( ( ( * this ) . size_ ) . wrapping_add ( n ) ) <= ( ( * this ) . next_resize_ )   { ;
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
} ( { let __object = this ; let _count: usize  = std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_::__next_bucket_count ( LvalueRef::bind(this ) , count , ) ; std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_::__rehash ( LvalueRef::bind(__object) , _count , ) } ) ;
} else { ( * this ) . next_resize_ =   (   (   ( * this ) . bucket_count_ as f64   ) * (   ( * this ) . max_load_factor_ as f64   )   ) as usize   ;
} } unsafe fn __attach ( this: LvalueRef<Self> , mut node : *mut std___cpp2rust_hash_node_std_pair_const_int__int__ , mut code : usize , mut hint : *mut std___cpp2rust_hash_link , ) -> std___cpp2rust_hash_iterator_std_pair_const_int__int___false_ { let this =  this.as_ptr() as *mut std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_  ; { std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_::__grow ( LvalueRef::bind(this ) , 1_usize , ) ;
( * node ) . code = code ;
  { let _bucket: usize  = ( code ) . wrapping_rem ( ( * this ) . bucket_count_ ) ; std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_::__link_first ( LvalueRef::bind(this ) ,  base_ptr!(node , __base) as *mut std___cpp2rust_hash_link   , _bucket , ) }   ;
} ( * this ) . size_ .prefix_inc() ;
return { let mut __v: std___cpp2rust_hash_iterator_std_pair_const_int__int___false_  = ZeroInitialization::zero_init(); std___cpp2rust_hash_iterator_std_pair_const_int__int___false_::constructor_2(&raw mut __v,  base_ptr!(node , __base) as *mut std___cpp2rust_hash_link   ) ;
__v } ;
} unsafe fn __link_first ( this: LvalueRef<Self> , mut link : *mut std___cpp2rust_hash_link , mut bucket : usize , ) { let this =  this.as_ptr() as *mut std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_  ; if ! ( (   * ( * this ) . buckets_ . offset ( ( bucket ) as isize )   ).is_null() ) { ( * link ) . next = ( * ( * ( * this ) . buckets_ . offset ( ( bucket ) as isize ) ) ) . next ;
( * ( * ( * this ) . buckets_ . offset ( ( bucket ) as isize ) ) ) . next = link ;
;
return ;
;
} ( * link ) . next = ( * ( * this ) . head_ ) . next ;
( * ( * this ) . head_ ) . next = link ;
if ! ( ( ( * link ) . next ).is_null() ) { ( * ( * this ) . buckets_ . offset ( ( std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_::__bucket ( LvalueRef::bind(( this ) .cast_const() ) , ( ( * link ) . next ) .cast_const() , ) ) as isize ) ) = link ;
} ( * ( * this ) . buckets_ . offset ( ( bucket ) as isize ) ) = ( * this ) . head_ ;
} unsafe fn __insert_node ( this: LvalueRef<Self> , __return: *mut (std___cpp2rust_hash_iterator_std_pair_const_int__int___false_, bool) , mut node : *mut std___cpp2rust_hash_node_std_pair_const_int__int__ , ) { let this =  this.as_ptr() as *mut std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_  ; let mut code : usize = std_hash_int_ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . hash_ ) ,   * ((std___cpp2rust_key_of_map_int__int_::key ( LvalueRef ::bind ( & ( * node ) . value ) , ) ).as_ptr() as *const i32 )   , ) ;
;
;
{ { let mut found : *mut std___cpp2rust_hash_node_std_pair_const_int__int__ = std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_::__find_97_int ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind (  (std___cpp2rust_key_of_map_int__int_::key ( LvalueRef ::bind ( & ( * node ) . value ) , ) ).as_ptr() as *const i32   ) , code , ) ;
;
;
if ! ( found ).is_null() { std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_::__delete ( LvalueRef::bind(( this ) .cast_const() ) , node , ) ;
__return .write ( ( { let mut __v: std___cpp2rust_hash_iterator_std_pair_const_int__int___false_  = ZeroInitialization::zero_init(); std___cpp2rust_hash_iterator_std_pair_const_int__int___false_::constructor_2(&raw mut __v,  base_ptr!(found , __base) as *mut std___cpp2rust_hash_link   ) ;
__v }  ,  false  ) ) ;
return ;
;
} } __return .write ( ( std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_::__attach ( LvalueRef::bind(this ) , node , code , std::ptr::null_mut() , )  ,  true  ) ) ;
return ;
;
} panic!("ub: non-void function does not return a value") } unsafe fn __insert_hint ( this: LvalueRef<Self> , mut hint : std___cpp2rust_hash_iterator_std_pair_const_int__int___true_ , mut node : *mut std___cpp2rust_hash_node_std_pair_const_int__int__ , ) -> std___cpp2rust_hash_iterator_std_pair_const_int__int___false_ { let this =  this.as_ptr() as *mut std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_  ; { return { temporary!(__tmp_39: (std___cpp2rust_hash_iterator_std_pair_const_int__int___false_, bool) = ZeroInitialization::zero_init());( *temporary!(__tmp_39, std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_::__insert_node ( LvalueRef::bind(this ) , &raw mut __tmp_39 , node , ) )   ).0 } ;
} panic!("ub: non-void function does not return a value") } unsafe fn __rehash ( this: LvalueRef<Self> , mut count : usize , ) { let this =  this.as_ptr() as *mut std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_  ; let mut link : *mut std___cpp2rust_hash_link = ( * ( * this ) . head_ ) . next ;
;
;
( * ( * this ) . head_ ) . next = std::ptr::null_mut() ;
std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_::__reset_buckets ( LvalueRef::bind(this ) , count , ) ;
let mut previous : *mut std___cpp2rust_hash_link = std::ptr::null_mut() ;
;
;
let mut previous_bucket : usize = 0_usize ;
;
;
'loop_: while ! ( ( link ).is_null() ) { let mut next : *mut std___cpp2rust_hash_link = ( * link ) . next ;
;
;
let mut bucket : usize = std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_::__bucket ( LvalueRef::bind(( this ) .cast_const() ) , ( link ) .cast_const() , ) ;
;
;
{ std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_::__link_first ( LvalueRef::bind(this ) , link , bucket , ) ;
} previous = link ;
previous_bucket = bucket ;
link = next ;
} } unsafe fn __reset_buckets ( this: LvalueRef<Self> , mut count : usize , ) { let this =  this.as_ptr() as *mut std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_  ; if (   ( count ) != ( ( * this ) . bucket_count_ )   ) || ( ( ( * this ) . buckets_ ).is_null() ) { { let __p = ( * this ) . buckets_ ;
if !__p.is_null() { ::std::mem::drop(Box::from_raw(
          ::std::slice::from_raw_parts_mut(__p,
            libcc2rs::malloc_usable_size(__p as *mut ::libc::c_void) /
            ::std::mem::size_of::<*mut std___cpp2rust_hash_link >()))) } } ;
( * this ) . buckets_ = Box::leak((0..checked_array_size_75 ( count , ) ).map(|_| std::ptr::null_mut()).collect::<Box<[*mut std___cpp2rust_hash_link ]>>()) .as_mut_ptr() ;
( * this ) . bucket_count_ = count ;
} { let mut i : usize = 0_usize ;
;
;
'loop_: while   ( i ) < ( count )   { 'for_body: { ( * ( * this ) . buckets_ . offset ( ( i ) as isize ) ) = std::ptr::null_mut() ;
} i .prefix_inc() ;
} } } unsafe fn __reset ( this: LvalueRef<Self> , mut count : usize , ) { let this =  this.as_ptr() as *mut std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_  ; ( * ( * this ) . head_ ) . next = std::ptr::null_mut() ;
( * this ) . size_ = 0_usize ;
std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_::__reset_buckets ( LvalueRef::bind(this ) , count , ) ;
} unsafe fn __destroy ( this: LvalueRef<Self> , ) { let this =  this.as_ptr() as *mut std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_  ; let mut link : *mut std___cpp2rust_hash_link = ( * ( * this ) . head_ ) . next ;
;
;
'loop_: while ! ( ( link ).is_null() ) { let mut next : *mut std___cpp2rust_hash_link = ( * link ) . next ;
;
;
std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_::__delete ( LvalueRef::bind(( this ) .cast_const() ) ,  derived_ptr!(link , std___cpp2rust_hash_node_std_pair_const_int__int__, __base) as *mut std___cpp2rust_hash_node_std_pair_const_int__int__   , ) ;
link = next ;
} ( * ( * this ) . head_ ) . next = std::ptr::null_mut() ;
} unsafe fn __copy_from ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_ >>, ) { let this =  this.as_ptr() as *mut std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_  ; let other =  other.as_ptr() as *const std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_  ; std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_::__reset ( LvalueRef::bind(this ) , ( * other ) . bucket_count_ , ) ;
let mut last : *mut std___cpp2rust_hash_link = ( * this ) . head_ ;
;
;
{ let mut link : *mut std___cpp2rust_hash_link = ( * ( * other ) . head_ ) . next ;
;
;
'loop_: while ! ( ( link ).is_null() ) { 'for_body: { let mut node : *mut std___cpp2rust_hash_node_std_pair_const_int__int__ = std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_::__new_83_struct_std_pair_const_int__int__ref ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind ( & mut ( * (derived_ptr!(link , std___cpp2rust_hash_node_std_pair_const_int__int__, __base) as *mut std___cpp2rust_hash_node_std_pair_const_int__int__ ) ) . value ) , ) ;
;
;
( * node ) . code = ( * (derived_ptr!(link , std___cpp2rust_hash_node_std_pair_const_int__int__, __base) as *mut std___cpp2rust_hash_node_std_pair_const_int__int__ ) ) . code ;
( * last ) . next =  base_ptr!(node , __base) as *mut std___cpp2rust_hash_link   ;
let mut bucket : usize = std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_::__bucket ( LvalueRef::bind(( this ) .cast_const() ) ,  base_ptr!(node , __base) as *const std___cpp2rust_hash_link   , ) ;
;
;
if (   * ( * this ) . buckets_ . offset ( ( bucket ) as isize )   ).is_null() { ( * ( * this ) . buckets_ . offset ( ( bucket ) as isize ) ) = last ;
} last =  base_ptr!(node , __base) as *mut std___cpp2rust_hash_link   ;
} link = ( * link ) . next ;
} } ( * this ) . size_ = ( * other ) . size_ ;
( * this ) . max_load_factor_ = ( * other ) . max_load_factor_ ;
( * this ) . next_resize_ = ( * other ) . next_resize_ ;
} pub unsafe fn insert_46_struct_std_pair_long__long__0 ( this: LvalueRef<Self> , mut hint : std___cpp2rust_hash_iterator_std_pair_const_int__int___true_ , value: RvalueRef<(i64, i64) >, ) -> std___cpp2rust_hash_iterator_std_pair_const_int__int___false_ { let this =  this.as_ptr() as *mut std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_  ; let value =  value.as_ptr() as *mut (i64, i64)  ; return   { let __object = this ; let _node: *mut std___cpp2rust_hash_node_std_pair_const_int__int__  = std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_::__new_83_struct_std_pair_long__long_ ( LvalueRef::bind(( this ) .cast_const() ) , RvalueRef ::bind ( value ) , ) ; std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_::__insert_hint ( LvalueRef::bind(__object) , hint , _node , ) }   ;
} unsafe fn __new_83_struct_std_pair_long__long_ ( this: LvalueRef<Const<Self>> , args: RvalueRef<(i64, i64) >, ) -> *mut std___cpp2rust_hash_node_std_pair_const_int__int__ { let this =  this.as_ptr() as *const std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_  ; let args =  args.as_ptr() as *mut (i64, i64)  ; return __cpp2rust_new_node_6 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , RvalueRef ::bind ( args ) , ) ;
} unsafe fn __new_83_struct_std___cpp2rust_mapped_int_int ( this: LvalueRef<Const<Self>> , args_0: RvalueRef<std___cpp2rust_mapped >, args_1: RvalueRef<i32 >, args_2: RvalueRef<i32 >, ) -> *mut std___cpp2rust_hash_node_std_pair_const_int__int__ { let this =  this.as_ptr() as *const std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_  ; let args_0 =  args_0.as_ptr() as *mut std___cpp2rust_mapped  ; let args_1 =  args_1.as_ptr() as *mut i32  ; let args_2 =  args_2.as_ptr() as *mut i32  ; return   { let _args_2: *mut i32  = args_1 ; let _args_3: *mut i32  = args_2 ; __cpp2rust_new_node_7 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , RvalueRef ::bind ( args_0 ) , RvalueRef ::bind ( _args_2 ) , RvalueRef ::bind ( _args_3 ) , ) }   ;
} unsafe fn __new_83_int_int ( this: LvalueRef<Const<Self>> , args_0: RvalueRef<i32 >, args_1: RvalueRef<i32 >, ) -> *mut std___cpp2rust_hash_node_std_pair_const_int__int__ { let this =  this.as_ptr() as *const std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_  ; let args_0 =  args_0.as_ptr() as *mut i32  ; let args_1 =  args_1.as_ptr() as *mut i32  ; return   { let _args_1: *mut i32  = args_0 ; let _args_2: *mut i32  = args_1 ; __cpp2rust_new_node_8 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , RvalueRef ::bind ( _args_1 ) , RvalueRef ::bind ( _args_2 ) , ) }   ;
} unsafe fn __new_83_struct_std___cpp2rust_mapped_int ( this: LvalueRef<Const<Self>> , args_0: RvalueRef<std___cpp2rust_mapped >, args_1: RvalueRef<i32 >, ) -> *mut std___cpp2rust_hash_node_std_pair_const_int__int__ { let this =  this.as_ptr() as *const std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_  ; let args_0 =  args_0.as_ptr() as *mut std___cpp2rust_mapped  ; let args_1 =  args_1.as_ptr() as *mut i32  ; return __cpp2rust_new_node_9 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , RvalueRef ::bind ( args_0 ) , RvalueRef ::bind ( args_1 ) , ) ;
} unsafe fn __new_83_struct_std_pair_const_int__int__ref ( this: LvalueRef<Const<Self>> , args: LvalueRef<(i32, i32) >, ) -> *mut std___cpp2rust_hash_node_std_pair_const_int__int__ { let this =  this.as_ptr() as *const std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_  ; let args =  args.as_ptr() as *mut (i32, i32)  ; return __cpp2rust_new_node_5 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , LvalueRef ::bind ( args ) , ) ;
} unsafe fn __new_83_struct_std_pair_const_int__int_ ( this: LvalueRef<Const<Self>> , args: RvalueRef<(i32, i32) >, ) -> *mut std___cpp2rust_hash_node_std_pair_const_int__int__ { let this =  this.as_ptr() as *const std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_  ; let args =  args.as_ptr() as *mut (i32, i32)  ; return __cpp2rust_new_node_4 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , RvalueRef ::bind ( args ) , ) ;
} unsafe fn __find_97_int ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<i32 >>, mut code : usize , ) -> *mut std___cpp2rust_hash_node_std_pair_const_int__int__ { let this =  this.as_ptr() as *const std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_  ; let key =  key.as_ptr() as *const i32  ; let mut bucket : usize = ( code ) . wrapping_rem ( ( * this ) . bucket_count_ ) ;
;
;
if (   * ( * this ) . buckets_ . offset ( ( bucket ) as isize )   ).is_null() { return std::ptr::null_mut() ;
} let mut link : *mut std___cpp2rust_hash_link = ( * ( * ( * this ) . buckets_ . offset ( ( bucket ) as isize ) ) ) . next ;
;
;
'loop_: while ( ! ( ( link ).is_null() ) ) && (   ( std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_::__bucket ( LvalueRef::bind(this ) , ( link ) .cast_const() , ) ) == ( bucket )   ) { let mut node : *mut std___cpp2rust_hash_node_std_pair_const_int__int__ =  derived_ptr!(link , std___cpp2rust_hash_node_std_pair_const_int__int__, __base) as *mut std___cpp2rust_hash_node_std_pair_const_int__int__   ;
;
;
if (   ( ( * node ) . code ) == ( code )   ) && ( std_equal_to_int_ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . equal_ ) , LvalueRef ::bind ( key ) , LvalueRef ::bind (  (std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_::__key ( ( link ) .cast_const() , ) ).as_ptr() as *const i32   ) , ) ) { return node ;
} link = ( * link ) . next ;
} return std::ptr::null_mut() ;
} }
impl Destructible for std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_ { unsafe fn destroy ( this: LvalueRef<Self> , ) { let _noexcept = ::libcc2rs::NoExcept::new(); let this =  this.as_ptr() as *mut std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_  ; std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_::__destroy ( LvalueRef::bind(this ) , ) ;
{ let __p = ( * this ) . buckets_ ;
if !__p.is_null() { ::std::mem::drop(Box::from_raw(
          ::std::slice::from_raw_parts_mut(__p,
            libcc2rs::malloc_usable_size(__p as *mut ::libc::c_void) /
            ::std::mem::size_of::<*mut std___cpp2rust_hash_link >()))) } } ;
{ let __p = ( * this ) . head_ ;
if !__p.is_null() { ::std::mem::drop(Box::from_raw(__p)) } } ;
Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).allocator_));
} }
impl CopyAssignable for std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_ { unsafe fn copy_assign ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_ >>, ) -> LvalueRef<std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_ > { let this =  this.as_ptr() as *mut std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_  ; let other =  other.as_ptr() as *const std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_  ; if   ( ( this ) .cast_const() ) != (   other   )   { std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_::__destroy ( LvalueRef::bind(this ) , ) ;
_ = ( &raw const ( * this ) . hash_ , ( * other ) . hash_ ) ;
_ = ( &raw const ( * this ) . equal_ , ( * other ) . equal_ ) ;
  { let _allocator: *mut CxxAllocator<(i32, i32)>  = & mut ( * this ) . allocator_ ; let _other: *const CxxAllocator<(i32, i32)>  = & ( * other ) . allocator_ ; __cpp2rust_copy_allocator_40 ( LvalueRef ::bind ( _allocator ) , LvalueRef ::bind ( _other ) , ) }   ;
std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_::__copy_from ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
} return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
impl MoveAssignable for std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_ { unsafe fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_ >, ) -> LvalueRef<std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_ > { let this =  this.as_ptr() as *mut std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_  ; let other =  other.as_ptr() as *mut std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_  ; if   ( this ) != (   other   )   { std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_::clear ( LvalueRef::bind(this ) , ) ;
if   { let _a: *const CxxAllocator<(i32, i32)>  = & ( * this ) . allocator_ ; let _b: *const CxxAllocator<(i32, i32)>  = & ( * other ) . allocator_ ; __cpp2rust_takes_memory_33 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( _b ) , ) }   {   { let _allocator: *mut CxxAllocator<(i32, i32)>  = & mut ( * this ) . allocator_ ; let _other: *mut CxxAllocator<(i32, i32)>  = & mut ( * other ) . allocator_ ; __cpp2rust_move_allocator_36 ( LvalueRef ::bind ( _allocator ) , LvalueRef ::bind ( _other ) , ) }   ;
std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_::__swap ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
( * other ) . next_resize_ = 0_usize ;
std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_::__reset ( LvalueRef::bind(&raw mut ( * other ) ) , 1_usize , ) ;
} else { std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_::__take ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
} } return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
static mut small_72: std::cell::LazyCell<[u32; 14]> = std::cell::LazyCell::new(|| unsafe {
    [
        1_u32, 2_u32, 2_u32, 3_u32, 5_u32, 5_u32, 7_u32, 7_u32, 11_u32, 11_u32, 11_u32, 11_u32,
        13_u32, 13_u32,
    ]
});
static mut primes_73: std::cell::LazyCell<[u32; 239]> = std::cell::LazyCell::new(|| unsafe {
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
pub struct std_unordered_map_int__int__std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int___ { pub __base : std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_ , }
impl std_unordered_map_int__int__std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int___ { pub unsafe fn constructor_1(this: *mut Self, ) { { temporary!(__tmp_40: std_hash_int_ = ZeroInitialization::zero_init());temporary!(__tmp_41: std_equal_to_int_ = ZeroInitialization::zero_init());temporary!(__tmp_42: CxxAllocator<(i32, i32)> = ZeroInitialization::zero_init());std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_::constructor_1(&raw mut (*this).__base, 0_usize , LvalueRef::bind(temporary!(__tmp_40 = <std_hash_int_ >::default() ) ), LvalueRef::bind(temporary!(__tmp_41 = <std_equal_to_int_ >::default() ) ), LvalueRef::bind(temporary!(__tmp_42 = CxxAllocator::zero_init() ) )) } ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
 } }); } pub unsafe fn operator_index_4 ( this: LvalueRef<Self> , key: RvalueRef<i32 >, ) -> LvalueRef<i32 > { let this =  this.as_ptr() as *mut std_unordered_map_int__int__std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int___  ; let key =  key.as_ptr() as *mut i32  ; let mut code : usize = std_hash_int_ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . __base . hash_ ) ,   * key   , ) ;
;
;
let mut node : *mut std___cpp2rust_hash_node_std_pair_const_int__int__ = std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_::__find_97_int ( LvalueRef::bind(&raw const ( * this ) . __base ) , LvalueRef ::bind ( key ) , code , ) ;
;
;
if ( node ).is_null() { { temporary!(__tmp_43: std___cpp2rust_mapped = ZeroInitialization::zero_init());node =   { temporary!(__tmp_43 = <std___cpp2rust_mapped >::default() ); std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_::__new_83_struct_std___cpp2rust_mapped_int ( LvalueRef::bind(&raw const ( * this ) . __base ) , RvalueRef ::bind ( & mut __tmp_43 ) , RvalueRef ::bind ( key ) , ) }   } ;
std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_::__attach ( LvalueRef::bind(&raw mut ( * this ) . __base ) , node , code , std::ptr::null_mut() , ) ;
} return LvalueRef ::bind ( & mut (( * node ) . value ).1 ) ;
} pub unsafe fn constructor_3(this: *mut Self, _a0: LvalueRef<Const<std_unordered_map_int__int__std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int___ >>, ) { let _a0 =  _a0.as_ptr() as *const std_unordered_map_int__int__std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int___  ; std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_::constructor_13(&raw mut (*this).__base, LvalueRef::bind(& ( * _a0 ) . __base )) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
 } }); } pub unsafe fn constructor_4(this: *mut Self, _a0: RvalueRef<std_unordered_map_int__int__std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int___ >, ) { let _a0 =  _a0.as_ptr() as *mut std_unordered_map_int__int__std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int___  ; std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_::constructor_15(&raw mut (*this).__base, RvalueRef::bind(& mut ( * _a0 ) . __base )) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
 } }); } pub unsafe fn try_emplace_9_int ( this: LvalueRef<Self> , __return: *mut (std___cpp2rust_hash_iterator_std_pair_const_int__int___false_, bool) , key: RvalueRef<i32 >, args: RvalueRef<i32 >, ) { let this =  this.as_ptr() as *mut std_unordered_map_int__int__std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int___  ; let key =  key.as_ptr() as *mut i32  ; let args =  args.as_ptr() as *mut i32  ; let mut code : usize = std_hash_int_ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . __base . hash_ ) ,   * key   , ) ;
;
;
{ let mut node : *mut std___cpp2rust_hash_node_std_pair_const_int__int__ = std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_::__find_97_int ( LvalueRef::bind(&raw const ( * this ) . __base ) , LvalueRef ::bind ( key ) , code , ) ;
;
;
if ! ( node ).is_null() { __return .write ( ( { let mut __v: std___cpp2rust_hash_iterator_std_pair_const_int__int___false_  = ZeroInitialization::zero_init(); std___cpp2rust_hash_iterator_std_pair_const_int__int___false_::constructor_2(&raw mut __v,  base_ptr!(node , __base) as *mut std___cpp2rust_hash_link   ) ;
__v }  ,  false  ) ) ;
return ;
;
} } __return .write ( { temporary!(__tmp_44: std___cpp2rust_mapped = ZeroInitialization::zero_init());(   { let __object = &raw mut ( * this ) . __base ; let _node: *mut std___cpp2rust_hash_node_std_pair_const_int__int__  =   { temporary!(__tmp_44 = <std___cpp2rust_mapped >::default() ); std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_::__new_83_struct_std___cpp2rust_mapped_int_int ( LvalueRef::bind(&raw const ( * this ) . __base ) , RvalueRef ::bind ( & mut __tmp_44 ) , RvalueRef ::bind ( key ) , RvalueRef ::bind ( args ) , ) }   ; std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_::__attach ( LvalueRef::bind(__object) , _node , code , std::ptr::null_mut() , ) }    ,  true  ) } ) ;
return ;
;
} pub unsafe fn insert_or_assign_10_int ( this: LvalueRef<Self> , __return: *mut (std___cpp2rust_hash_iterator_std_pair_const_int__int___false_, bool) , key: RvalueRef<i32 >, value: RvalueRef<i32 >, ) { let this =  this.as_ptr() as *mut std_unordered_map_int__int__std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int___  ; let key =  key.as_ptr() as *mut i32  ; let value =  value.as_ptr() as *mut i32  ; let mut code : usize = std_hash_int_ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . __base . hash_ ) ,   * key   , ) ;
;
;
{ let mut node : *mut std___cpp2rust_hash_node_std_pair_const_int__int__ = std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_::__find_97_int ( LvalueRef::bind(&raw const ( * this ) . __base ) , LvalueRef ::bind ( key ) , code , ) ;
;
;
if ! ( node ).is_null() { (( * node ) . value ).1 =   * value   ;
__return .write ( ( { let mut __v: std___cpp2rust_hash_iterator_std_pair_const_int__int___false_  = ZeroInitialization::zero_init(); std___cpp2rust_hash_iterator_std_pair_const_int__int___false_::constructor_2(&raw mut __v,  base_ptr!(node , __base) as *mut std___cpp2rust_hash_link   ) ;
__v }  ,  false  ) ) ;
return ;
;
} } __return .write ( (   { let __object = &raw mut ( * this ) . __base ; let _node: *mut std___cpp2rust_hash_node_std_pair_const_int__int__  = std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_::__new_83_int_int ( LvalueRef::bind(&raw const ( * this ) . __base ) , RvalueRef ::bind ( key ) , RvalueRef ::bind ( value ) , ) ; std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_::__attach ( LvalueRef::bind(__object) , _node , code , std::ptr::null_mut() , ) }    ,  true  ) ) ;
return ;
;
} pub unsafe fn try_emplace_12_int ( this: LvalueRef<Self> , mut _a0 : std___cpp2rust_hash_iterator_std_pair_const_int__int___true_ , key: RvalueRef<i32 >, args: RvalueRef<i32 >, ) -> std___cpp2rust_hash_iterator_std_pair_const_int__int___false_ { let this =  this.as_ptr() as *mut std_unordered_map_int__int__std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int___  ; let key =  key.as_ptr() as *mut i32  ; let args =  args.as_ptr() as *mut i32  ; return { temporary!(__tmp_45: (std___cpp2rust_hash_iterator_std_pair_const_int__int___false_, bool) = ZeroInitialization::zero_init());( *temporary!(__tmp_45, std_unordered_map_int__int__std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int___::try_emplace_9_int ( LvalueRef::bind(this ) , &raw mut __tmp_45 , RvalueRef ::bind ( key ) , RvalueRef ::bind ( args ) , ) )   ).0 } ;
} pub unsafe fn insert_or_assign_14_int ( this: LvalueRef<Self> , mut _a0 : std___cpp2rust_hash_iterator_std_pair_const_int__int___true_ , key: RvalueRef<i32 >, value: RvalueRef<i32 >, ) -> std___cpp2rust_hash_iterator_std_pair_const_int__int___false_ { let this =  this.as_ptr() as *mut std_unordered_map_int__int__std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int___  ; let key =  key.as_ptr() as *mut i32  ; let value =  value.as_ptr() as *mut i32  ; return { temporary!(__tmp_46: (std___cpp2rust_hash_iterator_std_pair_const_int__int___false_, bool) = ZeroInitialization::zero_init());( *temporary!(__tmp_46, std_unordered_map_int__int__std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int___::insert_or_assign_10_int ( LvalueRef::bind(this ) , &raw mut __tmp_46 , RvalueRef ::bind ( key ) , RvalueRef ::bind ( value ) , ) )   ).0 } ;
} }
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct std_unordered_multimap_int__int__std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int___ { pub __base : std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____false_ , }
impl std_unordered_multimap_int__int__std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int___ { pub unsafe fn constructor_1(this: *mut Self, ) { { temporary!(__tmp_47: std_hash_int_ = ZeroInitialization::zero_init());temporary!(__tmp_48: std_equal_to_int_ = ZeroInitialization::zero_init());temporary!(__tmp_49: CxxAllocator<(i32, i32)> = ZeroInitialization::zero_init());std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____false_::constructor_1(&raw mut (*this).__base, 0_usize , LvalueRef::bind(temporary!(__tmp_47 = <std_hash_int_ >::default() ) ), LvalueRef::bind(temporary!(__tmp_48 = <std_equal_to_int_ >::default() ) ), LvalueRef::bind(temporary!(__tmp_49 = CxxAllocator::zero_init() ) )) } ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
 } }); } pub unsafe fn constructor_3(this: *mut Self, _a0: LvalueRef<Const<std_unordered_multimap_int__int__std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int___ >>, ) { let _a0 =  _a0.as_ptr() as *const std_unordered_multimap_int__int__std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int___  ; std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____false_::constructor_13(&raw mut (*this).__base, LvalueRef::bind(& ( * _a0 ) . __base )) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
 } }); } pub unsafe fn constructor_4(this: *mut Self, _a0: RvalueRef<std_unordered_multimap_int__int__std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int___ >, ) { let _a0 =  _a0.as_ptr() as *mut std_unordered_multimap_int__int__std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int___  ; std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____false_::constructor_15(&raw mut (*this).__base, RvalueRef::bind(& mut ( * _a0 ) . __base )) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
 } }); } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct H {
    __empty: EmptyObject,
}
impl H {
    pub unsafe fn operator_call(this: LvalueRef<Const<Self>>, mut v: i32) -> usize {
        let this = this.as_ptr() as *const H;
        return ((v) / (2)) as usize;
    }
}
pub static mut calls_76: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0_i32 });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct Throws {
    __empty: EmptyObject,
}
impl Throws {
    pub unsafe fn operator_call(this: LvalueRef<Const<Self>>, mut a: i32, mut b: i32) -> bool {
        let this = this.as_ptr() as *const Throws;
        if (*(*std::cell::LazyCell::force_mut(&mut *&raw mut calls_76)).prefix_inc()) > (5) {
            ::libcc2rs::throw_unsafe(
                Box::leak(Box::new(1)) as *mut i32,
                "int",
                [("i", |__p| Box::new(__p))],
            );
        }
        return (a) < (b);
    }
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    object!(m,  std_map_int__std_basic_string_char__std_char_traits_char___std_allocator_char____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____  , |m| { temporary!(__tmp_51: [ (i32, Vec<libc::c_char>) ; 3] = ZeroInitialization::zero_init());temporary!(__tmp_50: CxxInitializerList<(i32, Vec<libc::c_char>)> = ZeroInitialization::zero_init());std_map_int__std_basic_string_char__std_char_traits_char___std_allocator_char____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____::constructor_11(m, ParameterObject::bind(temporary!(__tmp_50 = CxxInitializerList::new(  temporary!(__tmp_51 = [ ( 1  ,  std::slice::from_raw_parts( c"a" .as_ptr()  , (0..).take_while(|&i| *(c"a" .as_ptr() ).add(i) != 0).count() + 1).to_vec()  ) , ( 2  ,  std::slice::from_raw_parts( c"b" .as_ptr()  , (0..).take_while(|&i| *(c"b" .as_ptr() ).add(i) != 0).count() + 1).to_vec()  ) , ( 3  ,  std::slice::from_raw_parts( c"c" .as_ptr()  , (0..).take_while(|&i| *(c"c" .as_ptr() ).add(i) != 0).count() + 1).to_vec()  ) , ] )  as *const (i32, Vec<libc::c_char>)   , 3) )) )  });
    object!(n,  std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char______std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____  , |n| { temporary!(__tmp_52: i32 = ZeroInitialization::zero_init());  { temporary!(__tmp_52 = 2 ); std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char______true_::extract_51 ( LvalueRef::bind(&raw mut m . __base ) , n , LvalueRef ::bind ( & mut __tmp_52 ) , ) }    });
    ( * ((std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char______std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____::key_10_struct_std_pair_const_int__class_std_basic_string_char___ ( LvalueRef::bind(&raw const n ) , ) ).as_ptr() as *mut i32 ) ) = 5 ;
    let mut it : std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____false_ = { temporary!(__tmp_53: std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____false_ = ZeroInitialization::zero_init());  { let __object = &raw mut m . __base ; let _hint: std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____true_  = { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____true_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____true_::constructor_3_1(&raw mut __v, LvalueRef::bind(temporary!(__tmp_53 = std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char______true_::begin_18 ( LvalueRef::bind(&raw mut m . __base ) , ) ) )) ;
__v } ; std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char______true_::insert_53 ( LvalueRef::bind(__object) , _hint , RvalueRef ::bind ( & mut n ) , ) }   } ;
    {
        match (match (match ({
            let mut __tmp_57 = {
                (  * std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____false_ :: operator_arrow ( LvalueRef::bind(&raw const it ) , )   ).0
            };
            {
                (*libcc2rs::cout_unsafe()).put(__tmp_57);
                &raw mut (*libcc2rs::cout_unsafe())
            }
        } as *mut Stream,)
        {
            (__tmp_56,) => {
                (  * __tmp_56   ).put_str(&string_bytes( &(  * std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____false_ :: operator_arrow ( LvalueRef::bind(&raw const it ) , )   ).1  ));
                &raw mut (*__tmp_56)
            }
        } as *mut Stream,)
        {
            (__tmp_55,) => {
                (  * __tmp_55   ).put(   std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char______true_::size ( LvalueRef::bind(&raw const m . __base ) , ) as u64    );
                &raw mut (*__tmp_55)
            }
        } as *mut Stream,)
        {
            (__tmp_54,) => {
                (  * __tmp_54   ).put( std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char______std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____::empty ( LvalueRef::bind(&raw const n ) , )  );
            }
        };
        {
            (*libcc2rs::cout_unsafe()).put('\n' as libc::c_char);
        }
    };
    {
        temporary!(__tmp_58: std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____false_ = ZeroInitialization::zero_init());
        temporary!(__tmp_59: i32 = ZeroInitialization::zero_init());
        MoveAssignable::move_assign((& mut it ).bind_lvalue(), (& mut (  { let __object = &raw mut m ; let _arg0: std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____true_  = { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____true_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____true_::constructor_3_1(&raw mut __v, LvalueRef::bind(temporary!(__tmp_58 = std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char______true_::begin_18 ( LvalueRef::bind(&raw mut m . __base ) , ) ) )) ;
__v } ; temporary!(__tmp_59 = 5 ); std_map_int__std_basic_string_char__std_char_traits_char___std_allocator_char____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____::try_emplace_15_const_char__ref_arr2arr ( LvalueRef::bind(__object) , _arg0 , RvalueRef ::bind ( & mut __tmp_59 ) , & std::mem::transmute(*b"x\0") , ) }   )).bind_rvalue()).as_ptr()
    };
    {
        ( *libcc2rs::cout_unsafe()  ).put_str(&string_bytes( &(  * std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____false_ :: operator_arrow ( LvalueRef::bind(&raw const it ) , )   ).1  ));
    };
    {
        temporary!(__tmp_60: std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____false_ = ZeroInitialization::zero_init());
        temporary!(__tmp_61: i32 = ZeroInitialization::zero_init());
        MoveAssignable::move_assign((& mut it ).bind_lvalue(), (& mut (  { let __object = &raw mut m ; let _arg0: std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____true_  = { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____true_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____true_::constructor_3_1(&raw mut __v, LvalueRef::bind(temporary!(__tmp_60 = std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char______true_::end_21 ( LvalueRef::bind(&raw mut m . __base ) , ) ) )) ;
__v } ; temporary!(__tmp_61 = 5 ); std_map_int__std_basic_string_char__std_char_traits_char___std_allocator_char____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____::insert_or_assign_17_const_char__ref_arr2arr ( LvalueRef::bind(__object) , _arg0 , RvalueRef ::bind ( & mut __tmp_61 ) , & std::mem::transmute(*b"y\0") , ) }   )).bind_rvalue()).as_ptr()
    };
    {
        {
            ( *libcc2rs::cout_unsafe()  ).put_str(&string_bytes( &(  * std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____false_ :: operator_arrow ( LvalueRef::bind(&raw const it ) , )   ).1  ));
        };
        {
            (*libcc2rs::cout_unsafe()).put('\n' as libc::c_char);
        }
    };
    object!(um, std_unordered_multimap_int__int__std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int___::constructor_1());
    std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____false_::reserve ( LvalueRef::bind(&raw mut um . __base ) , 3_usize , ) ;
    let mut i1: std___cpp2rust_hash_iterator_std_pair_const_int__int___false_ = {
        temporary!(__tmp_62: (i32, i32) = ZeroInitialization::zero_init());
        {
            temporary!(__tmp_62 = (0, 0));
            std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____false_::insert_42 ( LvalueRef::bind(&raw mut um . __base ) , RvalueRef ::bind ( & mut __tmp_62 ) , )
        }
    };
    let mut i2: std___cpp2rust_hash_iterator_std_pair_const_int__int___false_ = {
        temporary!(__tmp_63: (i32, i32) = ZeroInitialization::zero_init());
        {
            let __object = &raw mut um.__base;
            temporary!(__tmp_63 = (0, 2));
            std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____false_::insert_45 ( LvalueRef::bind(__object) , { let mut __v: std___cpp2rust_hash_iterator_std_pair_const_int__int___true_  = ZeroInitialization::zero_init(); std___cpp2rust_hash_iterator_std_pair_const_int__int___true_::constructor_3_1(&raw mut __v, LvalueRef::bind(& i1 )) ;
__v } , RvalueRef ::bind ( & mut __tmp_63 ) , )
        }
    };
    {
        temporary!(__tmp_65: std___cpp2rust_hash_iterator_std_pair_const_int__int___false_ = ZeroInitialization::zero_init());
        {
            let mut __tmp_64 = {
                {
                    let _a: *const std___cpp2rust_hash_iterator_std_pair_const_int__int___false_ =
                        &i2;
                    temporary!(__tmp_65 = next_77(i1, 1_isize,));
                    operator_eq_74(LvalueRef::bind(_a), LvalueRef::bind(&mut __tmp_65))
                }
            };
            (*libcc2rs::cout_unsafe()).put(__tmp_64);
        }
    };
    let mut p: (i32, i32) = (0, 1);
    MoveAssignable::move_assign((& mut i2 ).bind_lvalue(), (& mut (std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____false_::insert_46_struct_std_pair_const_int__int__ref_0 ( LvalueRef::bind(&raw mut um . __base ) , { let mut __v: std___cpp2rust_hash_iterator_std_pair_const_int__int___true_  = ZeroInitialization::zero_init(); std___cpp2rust_hash_iterator_std_pair_const_int__int___true_::constructor_3_1(&raw mut __v, LvalueRef::bind(& i1 )) ;
__v } , LvalueRef ::bind ( & mut p ) , ) )).bind_rvalue()).as_ptr() ;
    {
        temporary!(__tmp_67: std___cpp2rust_hash_iterator_std_pair_const_int__int___false_ = ZeroInitialization::zero_init());
        {
            let mut __tmp_66 = {
                {
                    let _a: *const std___cpp2rust_hash_iterator_std_pair_const_int__int___false_ =
                        &i2;
                    temporary!(__tmp_67 = next_77(i1, 1_isize,));
                    operator_eq_74(LvalueRef::bind(_a), LvalueRef::bind(&mut __tmp_67))
                }
            };
            (*libcc2rs::cout_unsafe()).put(__tmp_66);
        }
    };
    object!(un,  std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int___  , |un| std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____false_::extract_54 ( LvalueRef::bind(&raw mut um . __base ) , un , { let mut __v: std___cpp2rust_hash_iterator_std_pair_const_int__int___true_  = ZeroInitialization::zero_init(); std___cpp2rust_hash_iterator_std_pair_const_int__int___true_::constructor_3_1(&raw mut __v, LvalueRef::bind(& i2 )) ;
__v } , ) );
    MoveAssignable::move_assign((& mut i2 ).bind_lvalue(), (& mut (std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____false_::insert_57 ( LvalueRef::bind(&raw mut um . __base ) , { let mut __v: std___cpp2rust_hash_iterator_std_pair_const_int__int___true_  = ZeroInitialization::zero_init(); std___cpp2rust_hash_iterator_std_pair_const_int__int___true_::constructor_3_1(&raw mut __v, LvalueRef::bind(& i1 )) ;
__v } , RvalueRef ::bind ( & mut un ) , ) )).bind_rvalue()).as_ptr() ;
    {
        match ({
            let mut __tmp_69 = {
                (*std___cpp2rust_hash_iterator_std_pair_const_int__int___false_::operator_arrow(
                    LvalueRef::bind(&raw const i2),
                ))
                .1
            };
            {
                (*libcc2rs::cout_unsafe()).put(__tmp_69);
                &raw mut (*libcc2rs::cout_unsafe())
            }
        } as *mut Stream,)
        {
            (__tmp_68,) => {
                (  * __tmp_68   ).put(   std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____false_::size ( LvalueRef::bind(&raw const um . __base ) , ) as u64    );
            }
        };
        {
            (*libcc2rs::cout_unsafe()).put('\n' as libc::c_char);
        }
    };
    object!(uu, std_unordered_map_int__int__std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int___::constructor_1());
    {
        temporary!(__tmp_70: std___cpp2rust_hash_iterator_std_pair_const_int__int___false_ = ZeroInitialization::zero_init());
        temporary!(__tmp_71: (i64, i64) = ZeroInitialization::zero_init());
        {
            let __object = &raw mut uu.__base;
            let _hint: std___cpp2rust_hash_iterator_std_pair_const_int__int___true_ = {
                let mut __v: std___cpp2rust_hash_iterator_std_pair_const_int__int___true_ =
                    ZeroInitialization::zero_init();
                std___cpp2rust_hash_iterator_std_pair_const_int__int___true_::constructor_3_1(&raw mut __v, LvalueRef::bind(temporary!(__tmp_70 = std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_::begin_21 ( LvalueRef::bind(&raw mut uu . __base ) , ) ) )) ;
                __v
            };
            temporary!(__tmp_71 = (1_i64, 2_i64));
            std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_::insert_46_struct_std_pair_long__long__0 ( LvalueRef::bind(__object) , _hint , RvalueRef ::bind ( & mut __tmp_71 ) , )
        }
    };
    {
        temporary!(__tmp_72: std___cpp2rust_hash_iterator_std_pair_const_int__int___false_ = ZeroInitialization::zero_init());
        temporary!(__tmp_73: i32 = ZeroInitialization::zero_init());
        temporary!(__tmp_74: i32 = ZeroInitialization::zero_init());
        {
            let __object = &raw mut uu;
            let _arg0: std___cpp2rust_hash_iterator_std_pair_const_int__int___true_ = {
                let mut __v: std___cpp2rust_hash_iterator_std_pair_const_int__int___true_ =
                    ZeroInitialization::zero_init();
                std___cpp2rust_hash_iterator_std_pair_const_int__int___true_::constructor_3_1(&raw mut __v, LvalueRef::bind(temporary!(__tmp_72 = std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_::begin_21 ( LvalueRef::bind(&raw mut uu . __base ) , ) ) )) ;
                __v
            };
            temporary!(__tmp_73 = 4);
            temporary!(__tmp_74 = 5);
            std_unordered_map_int__int__std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int___::try_emplace_12_int ( LvalueRef::bind(__object) , _arg0 , RvalueRef ::bind ( & mut __tmp_73 ) , RvalueRef ::bind ( & mut __tmp_74 ) , )
        }
    };
    {
        temporary!(__tmp_75: std___cpp2rust_hash_iterator_std_pair_const_int__int___false_ = ZeroInitialization::zero_init());
        temporary!(__tmp_76: i32 = ZeroInitialization::zero_init());
        temporary!(__tmp_77: i32 = ZeroInitialization::zero_init());
        {
            let __object = &raw mut uu;
            let _arg0: std___cpp2rust_hash_iterator_std_pair_const_int__int___true_ = {
                let mut __v: std___cpp2rust_hash_iterator_std_pair_const_int__int___true_ =
                    ZeroInitialization::zero_init();
                std___cpp2rust_hash_iterator_std_pair_const_int__int___true_::constructor_3_1(&raw mut __v, LvalueRef::bind(temporary!(__tmp_75 = std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_::begin_21 ( LvalueRef::bind(&raw mut uu . __base ) , ) ) )) ;
                __v
            };
            temporary!(__tmp_76 = 1);
            temporary!(__tmp_77 = 7);
            std_unordered_map_int__int__std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int___::insert_or_assign_14_int ( LvalueRef::bind(__object) , _arg0 , RvalueRef ::bind ( & mut __tmp_76 ) , RvalueRef ::bind ( & mut __tmp_77 ) , )
        }
    };
    {
        temporary!(__tmp_80: i32 = ZeroInitialization::zero_init());
        temporary!(__tmp_81: i32 = ZeroInitialization::zero_init());
        {
            match ({
                let mut __tmp_79 = {
                    * ((  { temporary!(__tmp_80 = 1 ); std_unordered_map_int__int__std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int___ :: operator_index_4 ( LvalueRef::bind(&raw mut uu ) , RvalueRef ::bind ( & mut __tmp_80 ) , ) }   ).as_ptr() as *mut i32 )
                };
                {
                    (*libcc2rs::cout_unsafe()).put(__tmp_79);
                    &raw mut (*libcc2rs::cout_unsafe())
                }
            } as *mut Stream,)
            {
                (__tmp_78,) => {
                    (  * __tmp_78   ).put(   * ((  { temporary!(__tmp_81 = 4 ); std_unordered_map_int__int__std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int___ :: operator_index_4 ( LvalueRef::bind(&raw mut uu ) , RvalueRef ::bind ( & mut __tmp_81 ) , ) }   ).as_ptr() as *mut i32 )    );
                }
            };
            {
                (*libcc2rs::cout_unsafe()).put('\n' as libc::c_char);
            }
        }
    };
    object!(l, std_list_int__std_allocator_int__, |l| {
        temporary!(__tmp_83: [ i32 ; 8] = ZeroInitialization::zero_init());
        temporary!(__tmp_82: CxxInitializerList<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_84: CxxAllocator<i32> = ZeroInitialization::zero_init());
        std_list_int__std_allocator_int__::constructor_6(
            l,
            ParameterObject::bind(temporary!(
                __tmp_82 = CxxInitializerList::new(
                    temporary!(__tmp_83 = [5, 6, 7, 1, 2, 3, 9, 8,]) as *const i32,
                    8
                )
            )),
            LvalueRef::bind(temporary!(__tmp_84 = CxxAllocator::zero_init())),
        )
    });
    match ::libcc2rs::catch::<()>(&["i"], || unsafe {
        std_list_int__std_allocator_int__::sort_73_struct_Throws(
            LvalueRef::bind(&raw mut l),
            <Throws>::default(),
        );
        ::libcc2rs::Flow::Next
    }) {
        Ok(::libcc2rs::Flow::Next) => {}
        Err(__caught) => {
            if let Some(__thrown) = __caught.get::<*mut i32>("i") {
                {
                    (*libcc2rs::cout_unsafe())
                        .put_c_str((c"thrown ".as_ptr()) as *const libc::c_char);
                };
            } else {
                unreachable!()
            }
        }
        _ => unreachable!(),
    };
    {
        {
            let mut __tmp_85 =
                { std_list_int__std_allocator_int__::size(LvalueRef::bind(&raw const l)) as u64 };
            (*libcc2rs::cout_unsafe()).put(__tmp_85);
        };
        {
            (*libcc2rs::cout_unsafe()).put('\n' as libc::c_char);
        }
    };
    object!(
        s1,
        std_stack_int__std_deque_int__std_allocator_int___::constructor_1()
    );
    object!(
        s2,
        std_stack_int__std_deque_int__std_allocator_int___::constructor_1()
    );
    {
        temporary!(__tmp_86: i32 = ZeroInitialization::zero_init());
        {
            temporary!(__tmp_86 = 1);
            std_stack_int__std_deque_int__std_allocator_int___::push_14(
                LvalueRef::bind(&raw mut s1),
                RvalueRef::bind(&mut __tmp_86),
            )
        }
    };
    match (match (match ({
        let mut __tmp_90 = {
            libcc2rs::is_lt({
                let _a: *const std_stack_int__std_deque_int__std_allocator_int___ = &s1;
                operator_cmp_70(LvalueRef::bind(_a), LvalueRef::bind(&s2))
            })
        };
        {
            (*libcc2rs::cout_unsafe()).put(__tmp_90);
            &raw mut (*libcc2rs::cout_unsafe())
        }
    } as *mut Stream,)
    {
        (__tmp_89,) => {
            (*__tmp_89).put(libcc2rs::is_gteq({
                let _a: *const std_stack_int__std_deque_int__std_allocator_int___ = &s1;
                operator_cmp_70(LvalueRef::bind(_a), LvalueRef::bind(&s2))
            }));
            &raw mut (*__tmp_89)
        }
    } as *mut Stream,)
    {
        (__tmp_88,) => {
            (*__tmp_88).put(libcc2rs::is_gt({
                let _a: *const std_stack_int__std_deque_int__std_allocator_int___ = &s1;
                operator_cmp_70(LvalueRef::bind(_a), LvalueRef::bind(&s2))
            }));
            &raw mut (*__tmp_88)
        }
    } as *mut Stream,)
    {
        (__tmp_87,) => {
            (*__tmp_87).put(libcc2rs::is_lteq({
                let _a: *const std_stack_int__std_deque_int__std_allocator_int___ = &s1;
                operator_cmp_70(LvalueRef::bind(_a), LvalueRef::bind(&s2))
            }));
        }
    };
    object!(
        q1,
        std_queue_int__std_deque_int__std_allocator_int___::constructor_1()
    );
    object!(
        q2,
        std_queue_int__std_deque_int__std_allocator_int___::constructor_1()
    );
    {
        temporary!(__tmp_91: i32 = ZeroInitialization::zero_init());
        {
            temporary!(__tmp_91 = 1);
            std_queue_int__std_deque_int__std_allocator_int___::push_16(
                LvalueRef::bind(&raw mut q2),
                RvalueRef::bind(&mut __tmp_91),
            )
        }
    };
    {
        match ({
            let mut __tmp_93 = {
                !({
                    let _a: *const std_queue_int__std_deque_int__std_allocator_int___ = &q1;
                    operator_eq_68(LvalueRef::bind(_a), LvalueRef::bind(&q2))
                })
            };
            {
                (*libcc2rs::cout_unsafe()).put(__tmp_93);
                &raw mut (*libcc2rs::cout_unsafe())
            }
        } as *mut Stream,)
        {
            (__tmp_92,) => {
                (*__tmp_92).put(libcc2rs::is_lteq({
                    let _a: *const std_queue_int__std_deque_int__std_allocator_int___ = &q1;
                    operator_cmp_69(LvalueRef::bind(_a), LvalueRef::bind(&q2))
                }));
            }
        };
        {
            (*libcc2rs::cout_unsafe()).put('\n' as libc::c_char);
        }
    };
    object!(d, std_deque_int__std_allocator_int__::constructor_1());
    match ::libcc2rs::catch::<()>(&["St12length_error"], || unsafe {
        std_deque_int__std_allocator_int__::resize_35(LvalueRef::bind(&raw mut d), -1_i32 as usize);
        ::libcc2rs::Flow::Next
    }) {
        Ok(::libcc2rs::Flow::Next) => {}
        Err(__caught) => {
            if let Some(__thrown) = __caught.get::<*mut std_length_error>("St12length_error") {
                {
                    (*libcc2rs::cout_unsafe())
                        .put_c_str((c"length_error\n".as_ptr()) as *const libc::c_char);
                };
            } else {
                unreachable!()
            }
        }
        _ => unreachable!(),
    };
    {
        temporary!(__tmp_98: std_reverse_iterator_std___cpp2rust_deque_iterator_int__true__ = ZeroInitialization::zero_init());
        temporary!(__tmp_99: std_reverse_iterator_std___cpp2rust_deque_iterator_int__false__ = ZeroInitialization::zero_init());
        {
            match (match (match ({
                let mut __tmp_97 = {
                    libcc2rs::is_lt({
                        let _a: *const std_queue_int__std_deque_int__std_allocator_int___ = &q1;
                        operator_cmp_69(LvalueRef::bind(_a), LvalueRef::bind(&q2))
                    })
                };
                {
                    (*libcc2rs::cout_unsafe()).put(__tmp_97);
                    &raw mut (*libcc2rs::cout_unsafe())
                }
            } as *mut Stream,)
            {
                (__tmp_96,) => {
                    (*__tmp_96).put(libcc2rs::is_eq({
                        temporary!(
                            __tmp_98 = std_deque_int__std_allocator_int__::crbegin(
                                LvalueRef::bind(&raw const d),
                            )
                        );
                        temporary!(
                            __tmp_99 = std_deque_int__std_allocator_int__::rbegin_25(
                                LvalueRef::bind(&raw mut d),
                            )
                        );
                        operator_cmp_0(
                            LvalueRef::bind(&mut __tmp_98),
                            LvalueRef::bind(&mut __tmp_99),
                        )
                    }));
                    &raw mut (*__tmp_96)
                }
            } as *mut Stream,)
            {
                (__tmp_95,) => {
                    (*__tmp_95).put(erase_if_67(
                        LvalueRef::bind(&mut m),
                        lambda!(
                            Generic,
                            {},
                            |e: LvalueRef<(i32, Vec<libc::c_char>)>| -> bool {
                                let e = e.as_ptr() as *mut (i32, Vec<libc::c_char>);
                                return ((*e).0) > (1);
                            }
                        ),
                    ) as u64);
                    &raw mut (*__tmp_95)
                }
            } as *mut Stream,)
            {
                (__tmp_94,) => {
                    (  * __tmp_94   ).put(   std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char______true_::size ( LvalueRef::bind(&raw const m . __base ) , ) as u64    );
                }
            };
            {
                (*libcc2rs::cout_unsafe()).put_c_str((c"\n".as_ptr()) as *const libc::c_char);
            }
        }
    };
    object!(a, std_set_int__std_less_int___std_allocator_int__, |a| {
        temporary!(__tmp_101: [ i32 ; 1] = ZeroInitialization::zero_init());
        temporary!(__tmp_100: CxxInitializerList<i32> = ZeroInitialization::zero_init());
        std_set_int__std_less_int___std_allocator_int__::constructor_11(
            a,
            ParameterObject::bind(temporary!(
                __tmp_100 = CxxInitializerList::new(temporary!(__tmp_101 = [1,]) as *const i32, 1)
            )),
        )
    });
    object!(b, std_set_int__std_less_int___std_allocator_int__, |b| {
        temporary!(__tmp_103: [ i32 ; 2] = ZeroInitialization::zero_init());
        temporary!(__tmp_102: CxxInitializerList<i32> = ZeroInitialization::zero_init());
        std_set_int__std_less_int___std_allocator_int__::constructor_11(
            b,
            ParameterObject::bind(temporary!(
                __tmp_102 =
                    CxxInitializerList::new(temporary!(__tmp_103 = [2, 3,]) as *const i32, 2)
            )),
        )
    });
    std_set_int__std_less_int___std_allocator_int__::swap(
        LvalueRef::bind(&raw mut a),
        LvalueRef::bind(&mut b),
    );
    {
        match ({
            let mut __tmp_105 = {
                std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::size ( LvalueRef::bind(&raw const a . __base ) , ) as u64
            };
            {
                (*libcc2rs::cout_unsafe()).put(__tmp_105);
                &raw mut (*libcc2rs::cout_unsafe())
            }
        } as *mut Stream,)
        {
            (__tmp_104,) => {
                (  * __tmp_104   ).put(   std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::size ( LvalueRef::bind(&raw const b . __base ) , ) as u64    );
            }
        };
        {
            (*libcc2rs::cout_unsafe()).put('\n' as libc::c_char);
        }
    };
    0
}
pub unsafe fn advance_by_78(
    it: LvalueRef<std___cpp2rust_hash_iterator_std_pair_const_int__int___false_>,
    mut n: i64,
    mut _a2: InputIteratorTag,
) {
    let it = it.as_ptr() as *mut std___cpp2rust_hash_iterator_std_pair_const_int__int___false_;
    'loop_: while (n) > (0_i64) {
        'for_body: {
            std___cpp2rust_hash_iterator_std_pair_const_int__int___false_::operator_inc_6(
                LvalueRef::bind(&raw mut (*it)),
            );
        }
        n.prefix_dec();
    }
}
pub unsafe fn advance_79(
    it: LvalueRef<std___cpp2rust_hash_iterator_std_pair_const_int__int___false_>,
    mut n: i64,
) {
    let it = it.as_ptr() as *mut std___cpp2rust_hash_iterator_std_pair_const_int__int___false_;
    advance_by_78(LvalueRef::bind(it), n, InputIteratorTag);
}
pub unsafe fn next_77(
    mut it: std___cpp2rust_hash_iterator_std_pair_const_int__int___false_,
    mut n: isize,
) -> std___cpp2rust_hash_iterator_std_pair_const_int__int___false_ {
    advance_79(LvalueRef::bind(&mut it), n as i64);
    return it;
}
pub unsafe fn throwing___throw_length_error_50(mut what: *const libc::c_char) {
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
pub unsafe fn throwing___throw_bad_alloc_80() {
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
pub unsafe fn throwing___throw_bad_array_new_length_81() {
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
pub unsafe fn checked_array_size_51(mut n: usize) -> usize {
    if (n)
        > (((-1_i32 as usize) as u64).wrapping_div(::std::mem::size_of::<*mut i32>() as u64)
            as usize)
    {
        throwing___throw_bad_array_new_length_81();
    }
    if (((n as u64).wrapping_mul(::std::mem::size_of::<*mut i32>() as u64)) >> (47)) != (0_u64) {
        throwing___throw_bad_alloc_80();
    }
    return n;
}
pub unsafe fn checked_array_size_75(mut n: usize) -> usize {
    if (n)
        > (((-1_i32 as usize) as u64)
            .wrapping_div(::std::mem::size_of::<*mut std___cpp2rust_hash_link>() as u64)
            as usize)
    {
        throwing___throw_bad_array_new_length_81();
    }
    if (((n as u64).wrapping_mul(::std::mem::size_of::<*mut std___cpp2rust_hash_link>() as u64))
        >> (47))
        != (0_u64)
    {
        throwing___throw_bad_alloc_80();
    }
    return n;
}
impl Swappable for std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____false_ { unsafe fn swap ( t: LvalueRef<Self >, u: LvalueRef<Self >, ) { let t =  t.as_ptr() as *mut Self  ; let u =  u.as_ptr() as *mut Self  ; swap((t ).bind_lvalue(), (u ).bind_lvalue()) ;
} }
impl Indirection<LvalueRef<Const<Self >>> for std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____false_ { type IndirectionResult = LvalueRef<(i32, Vec<libc::c_char>) >; unsafe fn indirection ( a: LvalueRef<Const<Self >>, ) -> LvalueRef<(i32, Vec<libc::c_char>) > { let a =  a.as_ptr() as *const Self  ; LvalueRef ::bind ( & mut ( * ((Self :: operator_deref ( LvalueRef::bind(&raw const ( * a ) ) , ) ).as_ptr() as *mut (i32, Vec<libc::c_char>) ) ) ) } }
impl PrefixIncrement<LvalueRef<Self >> for std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____false_ { type PrefixIncrementResult = LvalueRef<Self >; unsafe fn prefix_increment ( a: LvalueRef<Self >, ) -> LvalueRef<Self > { let a =  a.as_ptr() as *mut Self  ; LvalueRef ::bind ( & mut ( * ((Self :: operator_inc_6 ( LvalueRef::bind(&raw mut ( * a ) ) , ) ).as_ptr() as *mut Self ) ) ) } }
impl PostfixIncrement<LvalueRef<Self >> for std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____false_ { type PostfixIncrementResult = Self ; unsafe fn postfix_increment ( __return: *mut Self , a: LvalueRef<Self >, ) { let a =  a.as_ptr() as *mut Self  ; __return .write ( Self :: operator_post_inc_7 ( LvalueRef::bind(&raw mut ( * a ) ) , 0 , ) ) ;
} }
impl Swappable for std___cpp2rust_hash_iterator_std_pair_const_int__int___false_ {
    unsafe fn swap(t: LvalueRef<Self>, u: LvalueRef<Self>) {
        let t = t.as_ptr() as *mut Self;
        let u = u.as_ptr() as *mut Self;
        swap((t).bind_lvalue(), (u).bind_lvalue());
    }
}
impl Indirection<LvalueRef<Const<Self>>>
    for std___cpp2rust_hash_iterator_std_pair_const_int__int___false_
{
    type IndirectionResult = LvalueRef<(i32, i32)>;
    unsafe fn indirection(a: LvalueRef<Const<Self>>) -> LvalueRef<(i32, i32)> {
        let a = a.as_ptr() as *const Self;
        LvalueRef::bind(
            &mut (*((Self::operator_deref(LvalueRef::bind(&raw const (*a)))).as_ptr()
                as *mut (i32, i32))),
        )
    }
}
impl PrefixIncrement<LvalueRef<Self>>
    for std___cpp2rust_hash_iterator_std_pair_const_int__int___false_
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
    for std___cpp2rust_hash_iterator_std_pair_const_int__int___false_
{
    type PostfixIncrementResult = Self;
    unsafe fn postfix_increment(__return: *mut Self, a: LvalueRef<Self>) {
        let a = a.as_ptr() as *mut Self;
        __return.write(Self::operator_post_inc_7(LvalueRef::bind(&raw mut (*a)), 0));
    }
}
impl Swappable for std___cpp2rust_tree_iterator_int__true_ {
    unsafe fn swap(t: LvalueRef<Self>, u: LvalueRef<Self>) {
        let t = t.as_ptr() as *mut Self;
        let u = u.as_ptr() as *mut Self;
        swap((t).bind_lvalue(), (u).bind_lvalue());
    }
}
impl Indirection<LvalueRef<Const<Self>>> for std___cpp2rust_tree_iterator_int__true_ {
    type IndirectionResult = LvalueRef<Const<i32>>;
    unsafe fn indirection(a: LvalueRef<Const<Self>>) -> LvalueRef<Const<i32>> {
        let a = a.as_ptr() as *const Self;
        LvalueRef::bind(
            &(*((Self::operator_deref(LvalueRef::bind(&raw const (*a)))).as_ptr() as *const i32)),
        )
    }
}
impl PrefixIncrement<LvalueRef<Self>> for std___cpp2rust_tree_iterator_int__true_ {
    type PrefixIncrementResult = LvalueRef<Self>;
    unsafe fn prefix_increment(a: LvalueRef<Self>) -> LvalueRef<Self> {
        let a = a.as_ptr() as *mut Self;
        LvalueRef::bind(
            &mut (*((Self::operator_inc_6(LvalueRef::bind(&raw mut (*a)))).as_ptr() as *mut Self)),
        )
    }
}
impl PostfixIncrement<LvalueRef<Self>> for std___cpp2rust_tree_iterator_int__true_ {
    type PostfixIncrementResult = Self;
    unsafe fn postfix_increment(__return: *mut Self, a: LvalueRef<Self>) {
        let a = a.as_ptr() as *mut Self;
        __return.write(Self::operator_post_inc_7(LvalueRef::bind(&raw mut (*a)), 0));
    }
}
impl Constructor<(RvalueRef<Self>,)> for std_less_int_ {
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_ptr() as *mut Self;
        __return.write(*args);
    }
}
impl Constructor<(RvalueRef<Self>,)> for std_hash_int_ {
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_ptr() as *mut Self;
        __return.write(*args);
    }
}
impl Constructor<(RvalueRef<Self>,)> for std_equal_to_int_ {
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_ptr() as *mut Self;
        __return.write(*args);
    }
}
impl Constructor<(LvalueRef<Const<Self >>,)> for std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____false_ { unsafe fn construct ( __return: *mut Self , __args: (LvalueRef<Const<Self >>,) ) { let (args,) = __args; let args =  args.as_ptr() as *const Self  ; __return .write (   * args   ) ;
} }
impl Constructor<(LvalueRef<Const<Self>>,)>
    for std___cpp2rust_hash_iterator_std_pair_const_int__int___false_
{
    unsafe fn construct(__return: *mut Self, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.as_ptr() as *const Self;
        __return.write(*args);
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)> for std___cpp2rust_tree_iterator_int__true_ {
    unsafe fn construct(__return: *mut Self, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.as_ptr() as *const Self;
        __return.write(*args);
    }
}
impl Constructor<(RvalueRef<Self >,)> for std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____false_ { unsafe fn construct ( __return: *mut Self , __args: (RvalueRef<Self >,) ) { let (args,) = __args; let args =  args.as_ptr() as *mut Self  ; __return .write (   * args   ) ;
} }
impl Constructor<(RvalueRef<Self>,)>
    for std___cpp2rust_hash_iterator_std_pair_const_int__int___false_
{
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_ptr() as *mut Self;
        __return.write(*args);
    }
}
impl Constructor<(RvalueRef<Self>,)> for std___cpp2rust_tree_iterator_int__true_ {
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_ptr() as *mut Self;
        __return.write(*args);
    }
}
impl CopyAssignable for std_list_int__std_allocator_int__ {
    unsafe fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        unreachable!("std_list_int__std_allocator_int__::copy_assign is never defined")
    }
}
impl MoveAssignable for std_list_int__std_allocator_int__ {
    unsafe fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!("std_list_int__std_allocator_int__::move_assign is never defined")
    }
}
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const calls_76);
}
