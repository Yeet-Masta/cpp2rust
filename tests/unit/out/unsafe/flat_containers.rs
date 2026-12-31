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
            if __type == ::std::any::TypeId::of::<std_exception>() {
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
            std_exception::what(LvalueRef::bind((__this.as_ptr() as *const std_exception)))
        },
    };
    pub unsafe fn what_virtual(this: LvalueRef<Const<std_exception>>) -> *const libc::c_char {
        let __f = (*(this.as_ptr() as *const std_exception)).__vptr.get().what;
        __f(this)
    }
}
impl Polymorphic for std_exception {
    unsafe fn dynamic_cast<__D: 'static>(__p: *mut std_exception) -> *mut __D {
        if __p.is_null() {
            return ::std::ptr::null_mut();
        }
        let __p = (__p as *mut std_exception);
        let __f = (*__p).__vptr.get().__cast;
        __f(__p, ::std::any::TypeId::of::<__D>()) as *mut __D
    }
}
impl std_exception {
    unsafe fn delete_virtual(__p: *mut std_exception) {
        let __p = (__p as *mut std_exception);
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl std_exception {
    unsafe fn destroy_virtual(this: LvalueRef<std_exception>) {
        let __p = (this.as_ptr() as *mut std_exception);
        let __p = (__p as *mut std_exception);
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl std_exception {
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).__vptr).write(VPtr::new(&std_exception::__VTABLE_0));
    }
    pub unsafe fn constructor_2(this: *mut Self, _a0: LvalueRef<Const<std_exception>>) {
        let _a0 = (_a0.as_ptr() as *const std_exception);
        (&raw mut (*this).__vptr).write(VPtr::new(&std_exception::__VTABLE_0));
    }
    pub unsafe fn what(this: LvalueRef<Const<Self>>) -> *const libc::c_char {
        let this = (this.as_ptr() as *const std_exception);
        return c"std::exception".as_ptr();
    }
}
impl Destructible for std_exception {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut std_exception);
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
#[derive(Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_reverse_iterator___gnu_cxx___normal_iterator_const_std_basic_string_char__std_char_traits_char___std_allocator_char___ptr__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______
{
    base_: RandomAccessIterator<Vec<libc::c_char>>,
}
impl std_reverse_iterator___gnu_cxx___normal_iterator_const_std_basic_string_char__std_char_traits_char___std_allocator_char___ptr__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______ { }
impl IteratorTraits for std_reverse_iterator___gnu_cxx___normal_iterator_const_std_basic_string_char__std_char_traits_char___std_allocator_char___ptr__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______ { type DifferenceType = isize ; type ValueType = Vec<libc::c_char> ; type Pointer = *const Vec<libc::c_char> ; type Reference = LvalueRef<Const<Vec<libc::c_char> >>; type IteratorCategory = RandomAccessIteratorTag ; }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_reverse_iterator___gnu_cxx___normal_iterator_const_int_ptr__std_vector_int__std_allocator_int____
{
    base_: RandomAccessIterator<i32>,
}
impl std_reverse_iterator___gnu_cxx___normal_iterator_const_int_ptr__std_vector_int__std_allocator_int____ { pub unsafe fn constructor_2(this: *mut Self, base: ParameterObject<RandomAccessIterator<i32> >, ) { let base = (base.as_ptr() as *mut RandomAccessIterator<i32> ); Constructor::construct((&raw mut (*this).base_), ((base ).bind_lvalue_const(),)) ;
} pub unsafe fn operator_deref ( this: LvalueRef<Const<Self>> , ) -> LvalueRef<Const<i32 >> { let this = (this.as_ptr() as *const std_reverse_iterator___gnu_cxx___normal_iterator_const_int_ptr__std_vector_int__std_allocator_int____ ); object!(position, (RandomAccessIterator<i32> ), |position| Constructor::construct((position), ((& ( * this ) . base_ ).bind_lvalue_const(),)) ); ;
;
PrefixDecrement::prefix_decrement((& mut position ).bind_lvalue()).as_ptr() ;
return LvalueRef ::bind ( & ( * ((Indirection::indirection((& mut position ).bind_lvalue_const())).as_ptr() as *const i32 ) ) ) ;
} }
impl IteratorTraits for std_reverse_iterator___gnu_cxx___normal_iterator_const_int_ptr__std_vector_int__std_allocator_int____ { type DifferenceType = isize ; type ValueType = i32 ; type Pointer = *const i32 ; type Reference = LvalueRef<Const<i32 >>; type IteratorCategory = RandomAccessIteratorTag ; }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_reverse_iterator_std___cpp2rust_flat_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____int____gnu_cxx___normal_iterator_const_std_basic_string_char__std_char_traits_char___std_allocator_char___ptr__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_________gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_____ { base_ : std___cpp2rust_flat_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____int____gnu_cxx___normal_iterator_const_std_basic_string_char__std_char_traits_char___std_allocator_char___ptr__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_________gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____ , }
impl std_reverse_iterator_std___cpp2rust_flat_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____int____gnu_cxx___normal_iterator_const_std_basic_string_char__std_char_traits_char___std_allocator_char___ptr__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_________gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_____ { }
impl IteratorTraits for std_reverse_iterator_std___cpp2rust_flat_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____int____gnu_cxx___normal_iterator_const_std_basic_string_char__std_char_traits_char___std_allocator_char___ptr__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_________gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_____ { type DifferenceType = isize ; type ValueType = (Vec<libc::c_char>, i32) ; type Pointer = std___cpp2rust_flat_iterator_std_basic_string_char___int____gnu_cxx___normal_iterator_const_std_basic_string_char__ptr__std_vector_std_basic_string_char_______gnu_cxx___normal_iterator_int_ptr__std_vector_int____pointer ; type Reference = (LvalueRef<Const<Vec<libc::c_char> >>, LvalueRef<i32 >) ; type IteratorCategory = InputIteratorTag ; }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_reverse_iterator_std___cpp2rust_flat_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____const_int____gnu_cxx___normal_iterator_const_std_basic_string_char__std_char_traits_char___std_allocator_char___ptr__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_________gnu_cxx___normal_iterator_const_int_ptr__std_vector_int__std_allocator_int_____ { base_ : std___cpp2rust_flat_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____const_int____gnu_cxx___normal_iterator_const_std_basic_string_char__std_char_traits_char___std_allocator_char___ptr__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_________gnu_cxx___normal_iterator_const_int_ptr__std_vector_int__std_allocator_int____ , }
impl std_reverse_iterator_std___cpp2rust_flat_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____const_int____gnu_cxx___normal_iterator_const_std_basic_string_char__std_char_traits_char___std_allocator_char___ptr__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_________gnu_cxx___normal_iterator_const_int_ptr__std_vector_int__std_allocator_int_____ { }
impl IteratorTraits for std_reverse_iterator_std___cpp2rust_flat_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____const_int____gnu_cxx___normal_iterator_const_std_basic_string_char__std_char_traits_char___std_allocator_char___ptr__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_________gnu_cxx___normal_iterator_const_int_ptr__std_vector_int__std_allocator_int_____ { type DifferenceType = isize ; type ValueType = (Vec<libc::c_char>, i32) ; type Pointer = std___cpp2rust_flat_iterator_std_basic_string_char___const_int____gnu_cxx___normal_iterator_const_std_basic_string_char__ptr__std_vector_std_basic_string_char_______gnu_cxx___normal_iterator_const_int_ptr__std_vector_int____pointer ; type Reference = (LvalueRef<Const<Vec<libc::c_char> >>, LvalueRef<Const<i32 >>) ; type IteratorCategory = InputIteratorTag ; }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_reverse_iterator_std___cpp2rust_flat_iterator_int__char____gnu_cxx___normal_iterator_const_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_char_ptr__std_vector_char__std_allocator_char_____ { base_ : std___cpp2rust_flat_iterator_int__char____gnu_cxx___normal_iterator_const_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_char_ptr__std_vector_char__std_allocator_char____ , }
impl std_reverse_iterator_std___cpp2rust_flat_iterator_int__char____gnu_cxx___normal_iterator_const_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_char_ptr__std_vector_char__std_allocator_char_____ { }
impl IteratorTraits for std_reverse_iterator_std___cpp2rust_flat_iterator_int__char____gnu_cxx___normal_iterator_const_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_char_ptr__std_vector_char__std_allocator_char_____ { type DifferenceType = isize ; type ValueType = (i32, libc::c_char) ; type Pointer = std___cpp2rust_flat_iterator_int__char____gnu_cxx___normal_iterator_const_int_ptr__std_vector_int______gnu_cxx___normal_iterator_char_ptr__std_vector_char____pointer ; type Reference = (LvalueRef<Const<i32 >>, LvalueRef<libc::c_char >) ; type IteratorCategory = InputIteratorTag ; }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_reverse_iterator_std___cpp2rust_flat_iterator_int__const_char____gnu_cxx___normal_iterator_const_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_const_char_ptr__std_vector_char__std_allocator_char_____ { base_ : std___cpp2rust_flat_iterator_int__const_char____gnu_cxx___normal_iterator_const_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_const_char_ptr__std_vector_char__std_allocator_char____ , }
impl std_reverse_iterator_std___cpp2rust_flat_iterator_int__const_char____gnu_cxx___normal_iterator_const_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_const_char_ptr__std_vector_char__std_allocator_char_____ { }
impl IteratorTraits for std_reverse_iterator_std___cpp2rust_flat_iterator_int__const_char____gnu_cxx___normal_iterator_const_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_const_char_ptr__std_vector_char__std_allocator_char_____ { type DifferenceType = isize ; type ValueType = (i32, libc::c_char) ; type Pointer = std___cpp2rust_flat_iterator_int__const_char____gnu_cxx___normal_iterator_const_int_ptr__std_vector_int______gnu_cxx___normal_iterator_const_char_ptr__std_vector_char____pointer ; type Reference = (LvalueRef<Const<i32 >>, LvalueRef<Const<libc::c_char >>) ; type IteratorCategory = InputIteratorTag ; }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_int__int___false__ {
    base_: std___cpp2rust_tree_iterator_std_pair_const_int__int___false_,
}
impl std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_int__int___false__ {}
impl IteratorTraits
    for std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_int__int___false__
{
    type DifferenceType = isize;
    type ValueType = (i32, i32);
    type Pointer = *mut (i32, i32);
    type Reference = LvalueRef<(i32, i32)>;
    type IteratorCategory = BidirectionalIteratorTag;
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_int__int___true__ {
    base_: std___cpp2rust_tree_iterator_std_pair_const_int__int___true_,
}
impl std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_int__int___true__ {}
impl IteratorTraits
    for std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_int__int___true__
{
    type DifferenceType = isize;
    type ValueType = (i32, i32);
    type Pointer = *const (i32, i32);
    type Reference = LvalueRef<Const<(i32, i32)>>;
    type IteratorCategory = BidirectionalIteratorTag;
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_reverse_iterator_std___cpp2rust_flat_iterator_int__int____gnu_cxx___normal_iterator_const_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_____ { base_ : std___cpp2rust_flat_iterator_int__int____gnu_cxx___normal_iterator_const_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____ , }
impl std_reverse_iterator_std___cpp2rust_flat_iterator_int__int____gnu_cxx___normal_iterator_const_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_____ { }
impl IteratorTraits for std_reverse_iterator_std___cpp2rust_flat_iterator_int__int____gnu_cxx___normal_iterator_const_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_____ { type DifferenceType = isize ; type ValueType = (i32, i32) ; type Pointer = std___cpp2rust_flat_iterator_int__int____gnu_cxx___normal_iterator_const_int_ptr__std_vector_int______gnu_cxx___normal_iterator_int_ptr__std_vector_int____pointer ; type Reference = (LvalueRef<Const<i32 >>, LvalueRef<i32 >) ; type IteratorCategory = InputIteratorTag ; }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_reverse_iterator_std___cpp2rust_flat_iterator_int__const_int____gnu_cxx___normal_iterator_const_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_const_int_ptr__std_vector_int__std_allocator_int_____ { base_ : std___cpp2rust_flat_iterator_int__const_int____gnu_cxx___normal_iterator_const_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_const_int_ptr__std_vector_int__std_allocator_int____ , }
impl std_reverse_iterator_std___cpp2rust_flat_iterator_int__const_int____gnu_cxx___normal_iterator_const_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_const_int_ptr__std_vector_int__std_allocator_int_____ { }
impl IteratorTraits for std_reverse_iterator_std___cpp2rust_flat_iterator_int__const_int____gnu_cxx___normal_iterator_const_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_const_int_ptr__std_vector_int__std_allocator_int_____ { type DifferenceType = isize ; type ValueType = (i32, i32) ; type Pointer = std___cpp2rust_flat_iterator_int__const_int____gnu_cxx___normal_iterator_const_int_ptr__std_vector_int______gnu_cxx___normal_iterator_const_int_ptr__std_vector_int____pointer ; type Reference = (LvalueRef<Const<i32 >>, LvalueRef<Const<i32 >>) ; type IteratorCategory = InputIteratorTag ; }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_reverse_iterator_std___cpp2rust_deque_iterator_int__false__ {
    base_: std___cpp2rust_deque_iterator_int__false_,
}
impl std_reverse_iterator_std___cpp2rust_deque_iterator_int__false__ {}
impl IteratorTraits for std_reverse_iterator_std___cpp2rust_deque_iterator_int__false__ {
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
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_reverse_iterator_std___cpp2rust_deque_iterator_int__true__ {
    base_: std___cpp2rust_deque_iterator_int__true_,
}
impl std_reverse_iterator_std___cpp2rust_deque_iterator_int__true__ {}
impl IteratorTraits for std_reverse_iterator_std___cpp2rust_deque_iterator_int__true__ {
    type DifferenceType = isize;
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
pub struct std_reverse_iterator_std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false__ { base_ : std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_ , }
impl std_reverse_iterator_std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false__ { }
impl IteratorTraits for std_reverse_iterator_std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false__ { type DifferenceType = isize ; type ValueType = Vec<libc::c_char> ; type Pointer = *mut Vec<libc::c_char> ; type Reference = LvalueRef<Vec<libc::c_char> >; type IteratorCategory = RandomAccessIteratorTag ; }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_reverse_iterator_std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true__ { base_ : std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ , }
impl std_reverse_iterator_std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true__ { }
impl IteratorTraits for std_reverse_iterator_std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true__ { type DifferenceType = isize ; type ValueType = Vec<libc::c_char> ; type Pointer = *const Vec<libc::c_char> ; type Reference = LvalueRef<Const<Vec<libc::c_char> >>; type IteratorCategory = RandomAccessIteratorTag ; }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_reverse_iterator_std___cpp2rust_flat_iterator_int__std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_deque_iterator_int__true___std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false___ { base_ : std___cpp2rust_flat_iterator_int__std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_deque_iterator_int__true___std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false__ , }
impl std_reverse_iterator_std___cpp2rust_flat_iterator_int__std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_deque_iterator_int__true___std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false___ { }
impl IteratorTraits for std_reverse_iterator_std___cpp2rust_flat_iterator_int__std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_deque_iterator_int__true___std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false___ { type DifferenceType = isize ; type ValueType = (i32, Vec<libc::c_char>) ; type Pointer = std___cpp2rust_flat_iterator_int__std_basic_string_char___std___cpp2rust_deque_iterator_int__true___std___cpp2rust_deque_iterator_std_basic_string_char___false___pointer ; type Reference = (LvalueRef<Const<i32 >>, LvalueRef<Vec<libc::c_char> >) ; type IteratorCategory = InputIteratorTag ; }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_reverse_iterator_std___cpp2rust_flat_iterator_int__const_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_deque_iterator_int__true___std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true___ { base_ : std___cpp2rust_flat_iterator_int__const_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_deque_iterator_int__true___std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true__ , }
impl std_reverse_iterator_std___cpp2rust_flat_iterator_int__const_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_deque_iterator_int__true___std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true___ { }
impl IteratorTraits for std_reverse_iterator_std___cpp2rust_flat_iterator_int__const_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_deque_iterator_int__true___std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true___ { type DifferenceType = isize ; type ValueType = (i32, Vec<libc::c_char>) ; type Pointer = std___cpp2rust_flat_iterator_int__const_std_basic_string_char___std___cpp2rust_deque_iterator_int__true___std___cpp2rust_deque_iterator_std_basic_string_char___true___pointer ; type Reference = (LvalueRef<Const<i32 >>, LvalueRef<Const<Vec<libc::c_char> >>) ; type IteratorCategory = InputIteratorTag ; }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_allocator_arg_t {
    __empty: u8,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___cpp2rust_mapped {
    __empty: u8,
}
pub unsafe fn __cpp2rust_new_node_0(
    allocator: LvalueRef<Const<CxxAllocator<(i32, i32)>>>,
    args: LvalueRef<Const<(i32, i32)>>,
) -> *mut std___cpp2rust_tree_node_std_pair_const_int__int__ {
    let allocator = (allocator.as_ptr() as *const CxxAllocator<(i32, i32)>);
    let args = (args.as_ptr() as *const (i32, i32));
    {
        return {
            let __p: *mut std___cpp2rust_tree_node_std_pair_const_int__int__ = Box::leak(Box::new(
                <std___cpp2rust_tree_node_std_pair_const_int__int__>::zero_init(),
            ));
            std___cpp2rust_tree_node_std_pair_const_int__int__::constructor_1_1(
                __p,
                LvalueRef::bind(args),
            );
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_new_node_1(
    allocator: LvalueRef<Const<CxxAllocator<i32>>>,
    args: LvalueRef<Const<i32>>,
) -> *mut i32 {
    let allocator = (allocator.as_ptr() as *const CxxAllocator<i32>);
    let args = (args.as_ptr() as *const i32);
    {
        return (Box::leak(Box::new((*args))) as *mut i32);
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_new_node_2(
    allocator: LvalueRef<Const<CxxAllocator<Vec<libc::c_char>>>>,
    args: LvalueRef<Const<Vec<libc::c_char>>>,
) -> *mut Vec<libc::c_char> {
    let allocator = (allocator.as_ptr() as *const CxxAllocator<Vec<libc::c_char>>);
    let args = (args.as_ptr() as *const Vec<libc::c_char>);
    {
        return (Box::leak(Box::new((*args).clone())) as *mut Vec<libc::c_char>);
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_new_node_3(
    allocator: LvalueRef<Const<CxxAllocator<i32>>>,
    args: RvalueRef<i32>,
) -> *mut i32 {
    let allocator = (allocator.as_ptr() as *const CxxAllocator<i32>);
    let args = (args.as_ptr() as *mut i32);
    {
        return (Box::leak(Box::new((*args))) as *mut i32);
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_new_node_4(
    allocator: LvalueRef<Const<CxxAllocator<Vec<libc::c_char>>>>,
    args: RvalueRef<Vec<libc::c_char>>,
) -> *mut Vec<libc::c_char> {
    let allocator = (allocator.as_ptr() as *const CxxAllocator<Vec<libc::c_char>>);
    let args = (args.as_ptr() as *mut Vec<libc::c_char>);
    {
        return (Box::leak(Box::new(std::mem::replace((&mut (*args)), vec![0])))
            as *mut Vec<libc::c_char>);
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_new_node_5(
    allocator: LvalueRef<Const<CxxAllocator<(i32, i32)>>>,
    args: RvalueRef<(i32, i32)>,
) -> *mut std___cpp2rust_tree_node_std_pair_const_int__int__ {
    let allocator = (allocator.as_ptr() as *const CxxAllocator<(i32, i32)>);
    let args = (args.as_ptr() as *mut (i32, i32));
    {
        return {
            let __p: *mut std___cpp2rust_tree_node_std_pair_const_int__int__ = Box::leak(Box::new(
                <std___cpp2rust_tree_node_std_pair_const_int__int__>::zero_init(),
            ));
            std___cpp2rust_tree_node_std_pair_const_int__int__::constructor_1_2(
                __p,
                RvalueRef::bind(args),
            );
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_new_element_6(
    allocator: LvalueRef<Const<CxxAllocator<i32>>>,
    args: LvalueRef<Const<i32>>,
) -> *mut i32 {
    let allocator = (allocator.as_ptr() as *const CxxAllocator<i32>);
    let args = (args.as_ptr() as *const i32);
    {
        return __cpp2rust_new_node_1(LvalueRef::bind(allocator), LvalueRef::bind(args));
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_new_element_7(
    allocator: LvalueRef<Const<CxxAllocator<Vec<libc::c_char>>>>,
    args: LvalueRef<Const<Vec<libc::c_char>>>,
) -> *mut Vec<libc::c_char> {
    let allocator = (allocator.as_ptr() as *const CxxAllocator<Vec<libc::c_char>>);
    let args = (args.as_ptr() as *const Vec<libc::c_char>);
    {
        return __cpp2rust_new_node_2(LvalueRef::bind(allocator), LvalueRef::bind(args));
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_new_element_8(
    allocator: LvalueRef<Const<CxxAllocator<i32>>>,
    args: RvalueRef<i32>,
) -> *mut i32 {
    let allocator = (allocator.as_ptr() as *const CxxAllocator<i32>);
    let args = (args.as_ptr() as *mut i32);
    {
        return __cpp2rust_new_node_3(LvalueRef::bind(allocator), RvalueRef::bind(args));
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_new_element_9(
    allocator: LvalueRef<Const<CxxAllocator<Vec<libc::c_char>>>>,
    args: RvalueRef<Vec<libc::c_char>>,
) -> *mut Vec<libc::c_char> {
    let allocator = (allocator.as_ptr() as *const CxxAllocator<Vec<libc::c_char>>);
    let args = (args.as_ptr() as *mut Vec<libc::c_char>);
    {
        return __cpp2rust_new_node_4(LvalueRef::bind(allocator), RvalueRef::bind(args));
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_delete_10(
    allocator: LvalueRef<Const<CxxAllocator<(i32, i32)>>>,
    mut object: *mut std___cpp2rust_tree_node_std_pair_const_int__int__,
) {
    let allocator = (allocator.as_ptr() as *const CxxAllocator<(i32, i32)>);
    {
        {
            let __p = object;
            if !__p.is_null() {
                ::std::mem::drop(Box::from_raw(__p))
            }
        };
    }
}
pub unsafe fn __cpp2rust_delete_11(
    allocator: LvalueRef<Const<CxxAllocator<i32>>>,
    mut object: *mut i32,
) {
    let allocator = (allocator.as_ptr() as *const CxxAllocator<i32>);
    {
        {
            let __p = object;
            if !__p.is_null() {
                ::std::mem::drop(Box::from_raw(__p))
            }
        };
    }
}
pub unsafe fn __cpp2rust_delete_12(
    allocator: LvalueRef<Const<CxxAllocator<Vec<libc::c_char>>>>,
    mut object: *mut Vec<libc::c_char>,
) {
    let allocator = (allocator.as_ptr() as *const CxxAllocator<Vec<libc::c_char>>);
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
pub unsafe fn __cpp2rust_copied_13(
    __return: *mut CxxAllocator<i32>,
    allocator: LvalueRef<Const<CxxAllocator<i32>>>,
) {
    let allocator = (allocator.as_ptr() as *const CxxAllocator<i32>);
    {
        __return.write(CxxAllocator::zero_init());
        return;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_copied_14(
    __return: *mut CxxAllocator<Vec<libc::c_char>>,
    allocator: LvalueRef<Const<CxxAllocator<Vec<libc::c_char>>>>,
) {
    let allocator = (allocator.as_ptr() as *const CxxAllocator<Vec<libc::c_char>>);
    {
        __return.write(CxxAllocator::zero_init());
        return;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_copied_15(
    __return: *mut CxxAllocator<(i32, i32)>,
    allocator: LvalueRef<Const<CxxAllocator<(i32, i32)>>>,
) {
    let allocator = (allocator.as_ptr() as *const CxxAllocator<(i32, i32)>);
    {
        __return.write(CxxAllocator::zero_init());
        return;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_same_allocator_16(
    a: LvalueRef<Const<CxxAllocator<i32>>>,
    b: LvalueRef<Const<CxxAllocator<i32>>>,
) -> bool {
    let a = (a.as_ptr() as *const CxxAllocator<i32>);
    let b = (b.as_ptr() as *const CxxAllocator<i32>);
    {
        return true;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_same_allocator_17(
    a: LvalueRef<Const<CxxAllocator<Vec<libc::c_char>>>>,
    b: LvalueRef<Const<CxxAllocator<Vec<libc::c_char>>>>,
) -> bool {
    let a = (a.as_ptr() as *const CxxAllocator<Vec<libc::c_char>>);
    let b = (b.as_ptr() as *const CxxAllocator<Vec<libc::c_char>>);
    {
        return true;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_same_allocator_18(
    a: LvalueRef<Const<CxxAllocator<(i32, i32)>>>,
    b: LvalueRef<Const<CxxAllocator<(i32, i32)>>>,
) -> bool {
    let a = (a.as_ptr() as *const CxxAllocator<(i32, i32)>);
    let b = (b.as_ptr() as *const CxxAllocator<(i32, i32)>);
    {
        return true;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_takes_memory_19(
    a: LvalueRef<Const<CxxAllocator<i32>>>,
    b: LvalueRef<Const<CxxAllocator<i32>>>,
) -> bool {
    let a = (a.as_ptr() as *const CxxAllocator<i32>);
    let b = (b.as_ptr() as *const CxxAllocator<i32>);
    {
        return true;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_takes_memory_20(
    a: LvalueRef<Const<CxxAllocator<Vec<libc::c_char>>>>,
    b: LvalueRef<Const<CxxAllocator<Vec<libc::c_char>>>>,
) -> bool {
    let a = (a.as_ptr() as *const CxxAllocator<Vec<libc::c_char>>);
    let b = (b.as_ptr() as *const CxxAllocator<Vec<libc::c_char>>);
    {
        return true;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_takes_memory_21(
    a: LvalueRef<Const<CxxAllocator<(i32, i32)>>>,
    b: LvalueRef<Const<CxxAllocator<(i32, i32)>>>,
) -> bool {
    let a = (a.as_ptr() as *const CxxAllocator<(i32, i32)>);
    let b = (b.as_ptr() as *const CxxAllocator<(i32, i32)>);
    {
        return true;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_move_allocator_22(
    allocator: LvalueRef<CxxAllocator<i32>>,
    other: LvalueRef<CxxAllocator<i32>>,
) {
    let allocator = (allocator.as_ptr() as *mut CxxAllocator<i32>);
    let other = (other.as_ptr() as *mut CxxAllocator<i32>);
    {}
}
pub unsafe fn __cpp2rust_move_allocator_23(
    allocator: LvalueRef<CxxAllocator<Vec<libc::c_char>>>,
    other: LvalueRef<CxxAllocator<Vec<libc::c_char>>>,
) {
    let allocator = (allocator.as_ptr() as *mut CxxAllocator<Vec<libc::c_char>>);
    let other = (other.as_ptr() as *mut CxxAllocator<Vec<libc::c_char>>);
    {}
}
pub unsafe fn __cpp2rust_move_allocator_24(
    allocator: LvalueRef<CxxAllocator<(i32, i32)>>,
    other: LvalueRef<CxxAllocator<(i32, i32)>>,
) {
    let allocator = (allocator.as_ptr() as *mut CxxAllocator<(i32, i32)>);
    let other = (other.as_ptr() as *mut CxxAllocator<(i32, i32)>);
    {}
}
pub unsafe fn __cpp2rust_replaces_allocator_25(
    a: LvalueRef<Const<CxxAllocator<i32>>>,
    b: LvalueRef<Const<CxxAllocator<i32>>>,
) -> bool {
    let a = (a.as_ptr() as *const CxxAllocator<i32>);
    let b = (b.as_ptr() as *const CxxAllocator<i32>);
    {
        return false;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_replaces_allocator_26(
    a: LvalueRef<Const<CxxAllocator<Vec<libc::c_char>>>>,
    b: LvalueRef<Const<CxxAllocator<Vec<libc::c_char>>>>,
) -> bool {
    let a = (a.as_ptr() as *const CxxAllocator<Vec<libc::c_char>>);
    let b = (b.as_ptr() as *const CxxAllocator<Vec<libc::c_char>>);
    {
        return false;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_copy_allocator_27(
    allocator: LvalueRef<CxxAllocator<i32>>,
    other: LvalueRef<Const<CxxAllocator<i32>>>,
) {
    let allocator = (allocator.as_ptr() as *mut CxxAllocator<i32>);
    let other = (other.as_ptr() as *const CxxAllocator<i32>);
    {}
}
pub unsafe fn __cpp2rust_copy_allocator_28(
    allocator: LvalueRef<CxxAllocator<Vec<libc::c_char>>>,
    other: LvalueRef<Const<CxxAllocator<Vec<libc::c_char>>>>,
) {
    let allocator = (allocator.as_ptr() as *mut CxxAllocator<Vec<libc::c_char>>);
    let other = (other.as_ptr() as *const CxxAllocator<Vec<libc::c_char>>);
    {}
}
pub unsafe fn __cpp2rust_copy_allocator_29(
    allocator: LvalueRef<CxxAllocator<(i32, i32)>>,
    other: LvalueRef<Const<CxxAllocator<(i32, i32)>>>,
) {
    let allocator = (allocator.as_ptr() as *mut CxxAllocator<(i32, i32)>);
    let other = (other.as_ptr() as *const CxxAllocator<(i32, i32)>);
    {}
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_greater_int_ {
    __empty: u8,
}
impl std_greater_int_ {
    pub unsafe fn operator_call(
        this: LvalueRef<Const<Self>>,
        a: LvalueRef<Const<i32>>,
        b: LvalueRef<Const<i32>>,
    ) -> bool {
        let this = (this.as_ptr() as *const std_greater_int_);
        let a = (a.as_ptr() as *const i32);
        let b = (b.as_ptr() as *const i32);
        return ((*a) > (*b));
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_less_void_ {
    __empty: u8,
}
impl std_less_void_ {
    pub unsafe fn operator_call_1_const_class_std_basic_string_char__ref_const_class_std_basic_string_char__ref(
        this: LvalueRef<Const<Self>>,
        a: LvalueRef<Const<Vec<libc::c_char>>>,
        b: LvalueRef<Const<Vec<libc::c_char>>>,
    ) -> bool {
        let this = (this.as_ptr() as *const std_less_void_);
        let a = (a.as_ptr() as *const Vec<libc::c_char>);
        let b = (b.as_ptr() as *const Vec<libc::c_char>);
        return libcc2rs::is_lt((StrongOrdering::from((*a).compare_chars((*b).chars()))));
    }
    pub unsafe fn operator_call_1_const_char__ref_arr2arr_const_class_std_basic_string_char__ref(
        this: LvalueRef<Const<Self>>,
        a: *const [libc::c_char; 2],
        b: LvalueRef<Const<Vec<libc::c_char>>>,
    ) -> bool {
        let this = (this.as_ptr() as *const std_less_void_);
        let b = (b.as_ptr() as *const Vec<libc::c_char>);
        return libcc2rs::is_gt(
            ({
                let mut __tmp_0 = { (*a).as_ptr() };
                StrongOrdering::from((*b).compare_chars(
                    &::std::slice::from_raw_parts((__tmp_0), libc::strlen((__tmp_0))).to_vec(),
                ))
            }),
        );
    }
    pub unsafe fn operator_call_1_const_class_std_basic_string_char__ref_const_char__ref_arr2arr(
        this: LvalueRef<Const<Self>>,
        a: LvalueRef<Const<Vec<libc::c_char>>>,
        b: *const [libc::c_char; 2],
    ) -> bool {
        let this = (this.as_ptr() as *const std_less_void_);
        let a = (a.as_ptr() as *const Vec<libc::c_char>);
        return libcc2rs::is_lt(
            ({
                let mut __tmp_1 = { (*b).as_ptr() };
                StrongOrdering::from((*a).compare_chars(
                    &::std::slice::from_raw_parts((__tmp_1), libc::strlen((__tmp_1))).to_vec(),
                ))
            }),
        );
    }
    pub unsafe fn operator_call_1_const_class_std_basic_string_view_char__ref_const_class_std_basic_string_char__ref(
        this: LvalueRef<Const<Self>>,
        a: LvalueRef<Const<std_basic_string_view_char__std_char_traits_char__>>,
        b: LvalueRef<Const<Vec<libc::c_char>>>,
    ) -> bool {
        let this = (this.as_ptr() as *const std_less_void_);
        let a = (a.as_ptr() as *const std_basic_string_view_char__std_char_traits_char__);
        let b = (b.as_ptr() as *const Vec<libc::c_char>);
        return libcc2rs::is_lt(
            ({
                let _a: std_basic_string_view_char__std_char_traits_char__ = (*a);
                operator_cmp_30(_a, basic_string_convert_31(LvalueRef::bind(b)))
            }),
        );
    }
    pub unsafe fn operator_call_1_const_class_std_basic_string_char__ref_const_class_std_basic_string_view_char__ref(
        this: LvalueRef<Const<Self>>,
        a: LvalueRef<Const<Vec<libc::c_char>>>,
        b: LvalueRef<Const<std_basic_string_view_char__std_char_traits_char__>>,
    ) -> bool {
        let this = (this.as_ptr() as *const std_less_void_);
        let a = (a.as_ptr() as *const Vec<libc::c_char>);
        let b = (b.as_ptr() as *const std_basic_string_view_char__std_char_traits_char__);
        return libcc2rs::is_gt(
            ({
                let _a: std_basic_string_view_char__std_char_traits_char__ = (*b);
                operator_cmp_30(_a, basic_string_convert_31(LvalueRef::bind(a)))
            }),
        );
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_less_std_basic_string_char__std_char_traits_char___std_allocator_char___ {
    __empty: u8,
}
impl std_less_std_basic_string_char__std_char_traits_char___std_allocator_char___ {
    pub unsafe fn operator_call(
        this: LvalueRef<Const<Self>>,
        a: LvalueRef<Const<Vec<libc::c_char>>>,
        b: LvalueRef<Const<Vec<libc::c_char>>>,
    ) -> bool {
        let this = (this.as_ptr()
            as *const std_less_std_basic_string_char__std_char_traits_char___std_allocator_char___);
        let a = (a.as_ptr() as *const Vec<libc::c_char>);
        let b = (b.as_ptr() as *const Vec<libc::c_char>);
        return libcc2rs::is_lt((StrongOrdering::from((*a).compare_chars((*b).chars()))));
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_less_int_ {
    __empty: u8,
}
impl std_less_int_ {
    pub unsafe fn operator_call(
        this: LvalueRef<Const<Self>>,
        a: LvalueRef<Const<i32>>,
        b: LvalueRef<Const<i32>>,
    ) -> bool {
        let this = (this.as_ptr() as *const std_less_int_);
        let a = (a.as_ptr() as *const i32);
        let b = (b.as_ptr() as *const i32);
        return ((*a) < (*b));
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___cpp2rust_key_of_map_int__int_ {
    __empty: u8,
}
impl std___cpp2rust_key_of_map_int__int_ {
    pub unsafe fn key(value: LvalueRef<Const<(i32, i32)>>) -> LvalueRef<Const<i32>> {
        let value = (value.as_ptr() as *const (i32, i32));
        return LvalueRef::bind(&(*value).0);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
pub struct std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int___
{
    pub __node_: *mut std___cpp2rust_tree_node_std_pair_const_int__int__,
    pub __allocator_: *mut CxxAllocator<(i32, i32)>,
}
impl std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int___ { pub unsafe fn constructor_1(this: *mut Self, ) { this.write(<Self as Default>::default()); } pub unsafe fn constructor_3(this: *mut Self, other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int___ >, ) { let other = (other.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int___ ); (&raw mut (*this).__node_).write(( * other ) . __node_ ); (&raw mut (*this).__allocator_).write(( * other ) . __allocator_ ); ( * other ) . __node_ = std::ptr::null_mut() ;
( * other ) . __allocator_ = std::ptr::null_mut() ;
} pub unsafe fn swap ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int___ >, ) { let this = (this.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int___ ); let other = (other.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int___ ); let mut node : *mut std___cpp2rust_tree_node_std_pair_const_int__int__ = ( * this ) . __node_ ;
;
;
( * this ) . __node_ = ( * other ) . __node_ ;
( * other ) . __node_ = node ;
let mut allocator : *mut CxxAllocator<(i32, i32)> = ( * this ) . __allocator_ ;
;
;
( * this ) . __allocator_ = ( * other ) . __allocator_ ;
( * other ) . __allocator_ = allocator ;
} }
impl MoveAssignable for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int___ { unsafe fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int___ >, ) -> LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int___ > { let this = (this.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int___ ); let other = (other.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int___ ); object!(taken, std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int___::constructor_3(RvalueRef::bind(other ))); ;
;
std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int___::swap ( LvalueRef::bind(this ) , LvalueRef ::bind ( & mut taken ) , ) ;
return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
impl Destructible for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int___ { unsafe fn destroy ( this: LvalueRef<Self> , ) { let _noexcept = ::libcc2rs::NoExcept::new(); let this = (this.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int___ ); if ! ( ( ( * this ) . __node_ ).is_null() ) { ( { let _allocator: *const CxxAllocator<(i32, i32)>  = & ( * ( * this ) . __allocator_ ) ; let _object: *mut std___cpp2rust_tree_node_std_pair_const_int__int__  = ( * this ) . __node_ ; __cpp2rust_delete_10 ( LvalueRef ::bind ( _allocator ) , _object , ) } ) ;
} { let __p = ( * this ) . __allocator_ ;
if !__p.is_null() { Destructible::destroy(ReferenceBinding::bind_lvalue(__p)) ;
::std::mem::drop(Box::from_raw(__p)) } } ;
} }
impl Default for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int___ { fn default() -> Self { unsafe { std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int___ { __node_ : std::ptr::null_mut() , __allocator_ : std::ptr::null_mut() , } } } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(move_assign)]
pub struct std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_int__int___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int____ { pub position : std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ , pub inserted : bool , pub node : std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int___ , }
impl std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_int__int___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int____ { pub unsafe fn constructor_3(this: *mut Self, _a0: RvalueRef<std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_int__int___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int____ >, ) { let _a0 = (_a0.as_ptr() as *mut std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_int__int___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int____ ); (&raw mut (*this).position).write(( * _a0 ) . position ); (&raw mut (*this).inserted).write(( * _a0 ) . inserted ); std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int___::constructor_3(&raw mut (*this).node, RvalueRef::bind(& mut ( * _a0 ) . node )) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).node));
 } }); } pub unsafe fn constructor_1(this: *mut Self, ) { this.write(<Self as Default>::default()); } }
impl Default for std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_int__int___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int____ { fn default() -> Self { unsafe { std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_int__int___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int____ { position : <std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ >::default() , inserted : false , node : <std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int___ >::default() , } } } }
pub unsafe fn __cpp2rust_three_way_32(
    a: LvalueRef<Const<i32>>,
    b: LvalueRef<Const<i32>>,
) -> libcc2rs::StrongOrdering {
    let a = (a.as_ptr() as *const i32);
    let b = (b.as_ptr() as *const i32);
    {
        return libcc2rs::StrongOrdering::from(std::cmp::Ord::cmp(&(*a), &(*b)));
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_three_way_33(
    a: LvalueRef<Const<Vec<libc::c_char>>>,
    b: LvalueRef<Const<Vec<libc::c_char>>>,
) -> libcc2rs::StrongOrdering {
    let a = (a.as_ptr() as *const Vec<libc::c_char>);
    let b = (b.as_ptr() as *const Vec<libc::c_char>);
    {
        return StrongOrdering::from((*a).compare_chars((*b).chars()));
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_three_way_34(
    a: LvalueRef<Const<libc::c_char>>,
    b: LvalueRef<Const<libc::c_char>>,
) -> libcc2rs::StrongOrdering {
    let a = (a.as_ptr() as *const libc::c_char);
    let b = (b.as_ptr() as *const libc::c_char);
    {
        return libcc2rs::StrongOrdering::from(std::cmp::Ord::cmp(&((*a) as i32), &((*b) as i32)));
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_compare_35(
    a: LvalueRef<Const<std_flat_set_int__std_less_int___std_vector_int__std_allocator_int___>>,
    b: LvalueRef<Const<std_flat_set_int__std_less_int___std_vector_int__std_allocator_int___>>,
) -> libcc2rs::StrongOrdering {
    let a = (a.as_ptr()
        as *const std_flat_set_int__std_less_int___std_vector_int__std_allocator_int___);
    let b = (b.as_ptr()
        as *const std_flat_set_int__std_less_int___std_vector_int__std_allocator_int___);
    object!(i, (RandomAccessIterator<i32>), |i| {
        std___cpp2rust_flat_set_int__std_less_int___std_vector_int__std_allocator_int____true_::begin ( LvalueRef::bind(&raw const ( * a ) . __base ) , i , )
    });
    object!(j, (RandomAccessIterator<i32>), |j| {
        std___cpp2rust_flat_set_int__std_less_int___std_vector_int__std_allocator_int____true_::begin ( LvalueRef::bind(&raw const ( * b ) . __base ) , j , )
    });
    'loop_: while {
        temporary!(__tmp_2: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_3: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        ( NotEqualComparable::is_not_equal((& mut i ).bind_lvalue_const(), (temporary!(__tmp_2, std___cpp2rust_flat_set_int__std_less_int___std_vector_int__std_allocator_int____true_::end ( LvalueRef::bind(&raw const ( * a ) . __base ) , &raw mut __tmp_2 , ) )).bind_lvalue_const()) ) && ( NotEqualComparable::is_not_equal((& mut j ).bind_lvalue_const(), (temporary!(__tmp_3, std___cpp2rust_flat_set_int__std_less_int___std_vector_int__std_allocator_int____true_::end ( LvalueRef::bind(&raw const ( * b ) . __base ) , &raw mut __tmp_3 , ) )).bind_lvalue_const()) )
    } {
        let mut order: libcc2rs::StrongOrdering = ({
            let _a: *const i32 = &(*((Indirection::indirection((&mut i).bind_lvalue_const()))
                .as_ptr() as *const i32));
            let _b: *const i32 = &(*((Indirection::indirection((&mut j).bind_lvalue_const()))
                .as_ptr() as *const i32));
            __cpp2rust_three_way_32(LvalueRef::bind(_a), LvalueRef::bind(_b))
        });
        if !(libcc2rs::is_eq((order))) {
            return order;
        }
        PrefixIncrement::prefix_increment((&mut i).bind_lvalue()).as_ptr();
        PrefixIncrement::prefix_increment((&mut j).bind_lvalue()).as_ptr();
    }
    return if {
        temporary!(__tmp_4: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        NotEqualComparable::is_not_equal((& mut i ).bind_lvalue_const(), (temporary!(__tmp_4, std___cpp2rust_flat_set_int__std_less_int___std_vector_int__std_allocator_int____true_::end ( LvalueRef::bind(&raw const ( * a ) . __base ) , &raw mut __tmp_4 , ) )).bind_lvalue_const())
    } {
        (libcc2rs::STRONG_ORDERING_GREATER)
    } else {
        if {
            temporary!(__tmp_5: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
            NotEqualComparable::is_not_equal((& mut j ).bind_lvalue_const(), (temporary!(__tmp_5, std___cpp2rust_flat_set_int__std_less_int___std_vector_int__std_allocator_int____true_::end ( LvalueRef::bind(&raw const ( * b ) . __base ) , &raw mut __tmp_5 , ) )).bind_lvalue_const())
        } {
            (libcc2rs::STRONG_ORDERING_LESS)
        } else {
            (libcc2rs::STRONG_ORDERING_EQUAL)
        }
    };
}
pub unsafe fn __cpp2rust_compare_36(
    a: LvalueRef<Const<std_flat_multiset_std_basic_string_char__std_char_traits_char___std_allocator_char____std_less_void___std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____ >>,
    b: LvalueRef<Const<std_flat_multiset_std_basic_string_char__std_char_traits_char___std_allocator_char____std_less_void___std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____ >>,
) -> libcc2rs::StrongOrdering {
    let a = (a.as_ptr() as *const std_flat_multiset_std_basic_string_char__std_char_traits_char___std_allocator_char____std_less_void___std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____ );
    let b = (b.as_ptr() as *const std_flat_multiset_std_basic_string_char__std_char_traits_char___std_allocator_char____std_less_void___std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____ );
    object!(i, (RandomAccessIterator<Vec<libc::c_char>>), |i| {
        std___cpp2rust_flat_set_std_basic_string_char__std_char_traits_char___std_allocator_char____std_less_void___std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______false_::begin ( LvalueRef::bind(&raw const ( * a ) . __base ) , i , )
    });
    object!(j, (RandomAccessIterator<Vec<libc::c_char>>), |j| {
        std___cpp2rust_flat_set_std_basic_string_char__std_char_traits_char___std_allocator_char____std_less_void___std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______false_::begin ( LvalueRef::bind(&raw const ( * b ) . __base ) , j , )
    });
    'loop_: while {
        temporary!(__tmp_6: RandomAccessIterator<Vec<libc::c_char>> = ZeroInitialization::zero_init());
        temporary!(__tmp_7: RandomAccessIterator<Vec<libc::c_char>> = ZeroInitialization::zero_init());
        ( NotEqualComparable::is_not_equal((& mut i ).bind_lvalue_const(), (temporary!(__tmp_6, std___cpp2rust_flat_set_std_basic_string_char__std_char_traits_char___std_allocator_char____std_less_void___std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______false_::end ( LvalueRef::bind(&raw const ( * a ) . __base ) , &raw mut __tmp_6 , ) )).bind_lvalue_const()) ) && ( NotEqualComparable::is_not_equal((& mut j ).bind_lvalue_const(), (temporary!(__tmp_7, std___cpp2rust_flat_set_std_basic_string_char__std_char_traits_char___std_allocator_char____std_less_void___std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______false_::end ( LvalueRef::bind(&raw const ( * b ) . __base ) , &raw mut __tmp_7 , ) )).bind_lvalue_const()) )
    } {
        let mut order: libcc2rs::StrongOrdering = ({
            let _a: *const Vec<libc::c_char> =
                &(*((Indirection::indirection((&mut i).bind_lvalue_const())).as_ptr()
                    as *const Vec<libc::c_char>));
            let _b: *const Vec<libc::c_char> =
                &(*((Indirection::indirection((&mut j).bind_lvalue_const())).as_ptr()
                    as *const Vec<libc::c_char>));
            __cpp2rust_three_way_33(LvalueRef::bind(_a), LvalueRef::bind(_b))
        });
        if !(libcc2rs::is_eq((order))) {
            return order;
        }
        PrefixIncrement::prefix_increment((&mut i).bind_lvalue()).as_ptr();
        PrefixIncrement::prefix_increment((&mut j).bind_lvalue()).as_ptr();
    }
    return if {
        temporary!(__tmp_8: RandomAccessIterator<Vec<libc::c_char>> = ZeroInitialization::zero_init());
        NotEqualComparable::is_not_equal((& mut i ).bind_lvalue_const(), (temporary!(__tmp_8, std___cpp2rust_flat_set_std_basic_string_char__std_char_traits_char___std_allocator_char____std_less_void___std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______false_::end ( LvalueRef::bind(&raw const ( * a ) . __base ) , &raw mut __tmp_8 , ) )).bind_lvalue_const())
    } {
        (libcc2rs::STRONG_ORDERING_GREATER)
    } else {
        if {
            temporary!(__tmp_9: RandomAccessIterator<Vec<libc::c_char>> = ZeroInitialization::zero_init());
            NotEqualComparable::is_not_equal((& mut j ).bind_lvalue_const(), (temporary!(__tmp_9, std___cpp2rust_flat_set_std_basic_string_char__std_char_traits_char___std_allocator_char____std_less_void___std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______false_::end ( LvalueRef::bind(&raw const ( * b ) . __base ) , &raw mut __tmp_9 , ) )).bind_lvalue_const())
        } {
            (libcc2rs::STRONG_ORDERING_LESS)
        } else {
            (libcc2rs::STRONG_ORDERING_EQUAL)
        }
    };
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
        let this = (this.as_ptr() as *const std___cpp2rust_deque_iterator_int__false_);
        return LvalueRef::bind(
            &mut (*(*(*this)
                .__slots_
                .offset((((*this).__position_) & ((*this).__mask_)) as isize))),
        );
    }
    pub unsafe fn operator_inc_7(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std___cpp2rust_deque_iterator_int__false_> {
        let this = (this.as_ptr() as *mut std___cpp2rust_deque_iterator_int__false_);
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
impl std___cpp2rust_deque_iterator_int__true_ {
    pub unsafe fn constructor_3_1(
        this: *mut Self,
        other: LvalueRef<Const<std___cpp2rust_deque_iterator_int__false_>>,
    ) {
        let other = (other.as_ptr() as *const std___cpp2rust_deque_iterator_int__false_);
        (&raw mut (*this).__slots_).write((*other).__slots_);
        (&raw mut (*this).__mask_).write((*other).__mask_);
        (&raw mut (*this).__position_).write((*other).__position_);
    }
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
        let this = (this.as_ptr() as *const std___cpp2rust_deque_iterator_int__true_);
        return LvalueRef::bind(
            &(*(*(*this)
                .__slots_
                .offset((((*this).__position_) & ((*this).__mask_)) as isize))),
        );
    }
    pub unsafe fn operator_inc_7(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std___cpp2rust_deque_iterator_int__true_> {
        let this = (this.as_ptr() as *mut std___cpp2rust_deque_iterator_int__true_);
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
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_
{
    pub __slots_: *mut *mut Vec<libc::c_char>,
    pub __mask_: usize,
    pub __position_: usize,
}
impl std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_ { pub unsafe fn constructor_2(this: *mut Self, mut slots: *mut *mut Vec<libc::c_char> , mut mask: usize , mut position: usize , ) { (&raw mut (*this).__slots_).write(slots ); (&raw mut (*this).__mask_).write(mask ); (&raw mut (*this).__position_).write(position ); } pub unsafe fn operator_deref ( this: LvalueRef<Const<Self>> , ) -> LvalueRef<Vec<libc::c_char> > { let this = (this.as_ptr() as *const std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_ ); return LvalueRef ::bind ( & mut ( * ( * ( * this ) . __slots_ . offset ( ( ( ( ( * this ) . __position_ ) & ( ( * this ) . __mask_ ) ) ) as isize ) ) ) ) ;
} pub unsafe fn operator_inc_7 ( this: LvalueRef<Self> , ) -> LvalueRef<std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_ > { let this = (this.as_ptr() as *mut std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_ ); ( * this ) . __position_ .prefix_inc() ;
return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
impl IteratorTraits for std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_ { type DifferenceType = isize ; type ValueType = Vec<libc::c_char> ; type Pointer = *mut Vec<libc::c_char> ; type Reference = LvalueRef<Vec<libc::c_char> >; type IteratorCategory = RandomAccessIteratorTag ; }
impl std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ { pub unsafe fn constructor_3_1(this: *mut Self, other: LvalueRef<Const<std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_ >>, ) { let other = (other.as_ptr() as *const std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_ ); (&raw mut (*this).__slots_).write(( * other ) . __slots_ ); (&raw mut (*this).__mask_).write(( * other ) . __mask_ ); (&raw mut (*this).__position_).write(( * other ) . __position_ ); } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_
{
    pub __slots_: *mut *mut Vec<libc::c_char>,
    pub __mask_: usize,
    pub __position_: usize,
}
impl std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ { pub unsafe fn constructor_2(this: *mut Self, mut slots: *mut *mut Vec<libc::c_char> , mut mask: usize , mut position: usize , ) { (&raw mut (*this).__slots_).write(slots ); (&raw mut (*this).__mask_).write(mask ); (&raw mut (*this).__position_).write(position ); } pub unsafe fn operator_deref ( this: LvalueRef<Const<Self>> , ) -> LvalueRef<Const<Vec<libc::c_char> >> { let this = (this.as_ptr() as *const std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ ); return LvalueRef ::bind ( & ( * ( * ( * this ) . __slots_ . offset ( ( ( ( ( * this ) . __position_ ) & ( ( * this ) . __mask_ ) ) ) as isize ) ) ) ) ;
} pub unsafe fn operator_inc_7 ( this: LvalueRef<Self> , ) -> LvalueRef<std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ > { let this = (this.as_ptr() as *mut std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ ); ( * this ) . __position_ .prefix_inc() ;
return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
impl IteratorTraits for std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ { type DifferenceType = isize ; type ValueType = Vec<libc::c_char> ; type Pointer = *const Vec<libc::c_char> ; type Reference = LvalueRef<Const<Vec<libc::c_char> >>; type IteratorCategory = RandomAccessIteratorTag ; }
pub unsafe fn operator_eq_37(
    a: LvalueRef<Const<std___cpp2rust_deque_iterator_int__true_>>,
    b: LvalueRef<Const<std___cpp2rust_deque_iterator_int__true_>>,
) -> bool {
    let a = (a.as_ptr() as *const std___cpp2rust_deque_iterator_int__true_);
    let b = (b.as_ptr() as *const std___cpp2rust_deque_iterator_int__true_);
    return (((*a).__position_) == ((*b).__position_));
}
pub unsafe fn operator_eq_38(
    a: LvalueRef<Const<std___cpp2rust_deque_iterator_int__false_>>,
    b: LvalueRef<Const<std___cpp2rust_deque_iterator_int__false_>>,
) -> bool {
    let a = (a.as_ptr() as *const std___cpp2rust_deque_iterator_int__false_);
    let b = (b.as_ptr() as *const std___cpp2rust_deque_iterator_int__false_);
    return (((*a).__position_) == ((*b).__position_));
}
pub unsafe fn operator_eq_39(
    a: LvalueRef<Const<std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_ >>,
    b: LvalueRef<Const<std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_ >>,
) -> bool {
    let a = (a.as_ptr() as *const std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_ );
    let b = (b.as_ptr() as *const std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_ );
    return (((*a).__position_) == ((*b).__position_));
}
pub unsafe fn operator_eq_40(
    a: LvalueRef<Const<std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ >>,
    b: LvalueRef<Const<std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ >>,
) -> bool {
    let a = (a.as_ptr() as *const std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ );
    let b = (b.as_ptr() as *const std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ );
    return (((*a).__position_) == ((*b).__position_));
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
    pub unsafe fn constructor_6(
        this: *mut Self,
        values: ParameterObject<CxxInitializerList<i32>>,
        allocator: LvalueRef<Const<CxxAllocator<i32>>>,
    ) {
        let values = (values.as_ptr() as *mut CxxInitializerList<i32>);
        let allocator = (allocator.as_ptr() as *const CxxAllocator<i32>);
        (&raw mut (*this).slots_).write(std::ptr::null_mut());
        (&raw mut (*this).capacity_).write(0_usize);
        (&raw mut (*this).first_).write(0_usize);
        (&raw mut (*this).size_).write(0_usize);
        (&raw mut (*this).allocator_).write(Default::default());
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).allocator_));
            }
        });
        ({
            let _first: *const i32 = (*values).begin();
            let _last: *const i32 = (*values).end();
            std_deque_int__std_allocator_int__::__append_70_const_int_ptr(
                LvalueRef::bind(this),
                _first,
                _last,
            )
        });
    }
    pub unsafe fn constructor_7(
        this: *mut Self,
        other: LvalueRef<Const<std_deque_int__std_allocator_int__>>,
    ) {
        let other = (other.as_ptr() as *const std_deque_int__std_allocator_int__);
        (&raw mut (*this).slots_).write(std::ptr::null_mut());
        (&raw mut (*this).capacity_).write(0_usize);
        (&raw mut (*this).first_).write(0_usize);
        (&raw mut (*this).size_).write(0_usize);
        __cpp2rust_copied_13(
            &raw mut (*this).allocator_,
            LvalueRef::bind(&(*other).allocator_),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).allocator_));
            }
        });
        ({
            let _first: std___cpp2rust_deque_iterator_int__true_ =
                std_deque_int__std_allocator_int__::begin_20(LvalueRef::bind(&raw const (*other)));
            let _last: std___cpp2rust_deque_iterator_int__true_ =
                std_deque_int__std_allocator_int__::end_23(LvalueRef::bind(&raw const (*other)));
            std_deque_int__std_allocator_int__::__append_70_class_std___cpp2rust_deque_iterator_int__true_ ( LvalueRef::bind(this ) , _first , _last , )
        });
    }
    pub unsafe fn constructor_9(
        this: *mut Self,
        other: RvalueRef<std_deque_int__std_allocator_int__>,
    ) {
        let other = (other.as_ptr() as *mut std_deque_int__std_allocator_int__);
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
        let this = (this.as_ptr() as *mut std_deque_int__std_allocator_int__);
        return std_deque_int__std_allocator_int__::__iterator(
            LvalueRef::bind((this).cast_const()),
            0_usize,
        );
    }
    pub unsafe fn begin_20(
        this: LvalueRef<Const<Self>>,
    ) -> std___cpp2rust_deque_iterator_int__true_ {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = (this.as_ptr() as *const std_deque_int__std_allocator_int__);
        return std_deque_int__std_allocator_int__::__const_iterator(
            LvalueRef::bind(this),
            0_usize,
        );
    }
    pub unsafe fn cbegin(this: LvalueRef<Const<Self>>) -> std___cpp2rust_deque_iterator_int__true_ {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = (this.as_ptr() as *const std_deque_int__std_allocator_int__);
        return std_deque_int__std_allocator_int__::__const_iterator(
            LvalueRef::bind(this),
            0_usize,
        );
    }
    pub unsafe fn end_22(this: LvalueRef<Self>) -> std___cpp2rust_deque_iterator_int__false_ {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = (this.as_ptr() as *mut std_deque_int__std_allocator_int__);
        return ({
            let _index: usize = (*this).size_;
            std_deque_int__std_allocator_int__::__iterator(
                LvalueRef::bind((this).cast_const()),
                _index,
            )
        });
    }
    pub unsafe fn end_23(this: LvalueRef<Const<Self>>) -> std___cpp2rust_deque_iterator_int__true_ {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = (this.as_ptr() as *const std_deque_int__std_allocator_int__);
        return ({
            let _index: usize = (*this).size_;
            std_deque_int__std_allocator_int__::__const_iterator(LvalueRef::bind(this), _index)
        });
    }
    pub unsafe fn cend(this: LvalueRef<Const<Self>>) -> std___cpp2rust_deque_iterator_int__true_ {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = (this.as_ptr() as *const std_deque_int__std_allocator_int__);
        return ({
            let _index: usize = (*this).size_;
            std_deque_int__std_allocator_int__::__const_iterator(LvalueRef::bind(this), _index)
        });
    }
    pub unsafe fn size(this: LvalueRef<Const<Self>>) -> usize {
        let this = (this.as_ptr() as *const std_deque_int__std_allocator_int__);
        return (*this).size_;
    }
    pub unsafe fn operator_index_37(this: LvalueRef<Self>, mut i: usize) -> LvalueRef<i32> {
        let this = (this.as_ptr() as *mut std_deque_int__std_allocator_int__);
        return LvalueRef::bind(
            &mut (*(*(*this).slots_.offset(
                ((((*this).first_).wrapping_add(i)) & (((*this).capacity_).wrapping_sub(1_usize)))
                    as isize,
            ))),
        );
    }
    pub unsafe fn operator_index_38(
        this: LvalueRef<Const<Self>>,
        mut i: usize,
    ) -> LvalueRef<Const<i32>> {
        let this = (this.as_ptr() as *const std_deque_int__std_allocator_int__);
        return LvalueRef::bind(
            &(*(*(*this).slots_.offset(
                ((((*this).first_).wrapping_add(i)) & (((*this).capacity_).wrapping_sub(1_usize)))
                    as isize,
            ))),
        );
    }
    pub unsafe fn front_42(this: LvalueRef<Const<Self>>) -> LvalueRef<Const<i32>> {
        let this = (this.as_ptr() as *const std_deque_int__std_allocator_int__);
        return LvalueRef::bind(
            &(*((std_deque_int__std_allocator_int__::operator_index_38(
                LvalueRef::bind(&raw const (*this)),
                0_usize,
            ))
            .as_ptr() as *const i32)),
        );
    }
    pub unsafe fn push_back_45(this: LvalueRef<Self>, value: LvalueRef<Const<i32>>) {
        let this = (this.as_ptr() as *mut std_deque_int__std_allocator_int__);
        let value = (value.as_ptr() as *const i32);
        ({
            let _value: *mut i32 = std_deque_int__std_allocator_int__::__new_63_const_int_ref(
                LvalueRef::bind(this),
                LvalueRef::bind(value),
            );
            std_deque_int__std_allocator_int__::__link_back(LvalueRef::bind(this), _value)
        });
    }
    pub unsafe fn push_back_46(this: LvalueRef<Self>, value: RvalueRef<i32>) {
        let this = (this.as_ptr() as *mut std_deque_int__std_allocator_int__);
        let value = (value.as_ptr() as *mut i32);
        ({
            let _value: *mut i32 = std_deque_int__std_allocator_int__::__new_63_int(
                LvalueRef::bind(this),
                RvalueRef::bind(value),
            );
            std_deque_int__std_allocator_int__::__link_back(LvalueRef::bind(this), _value)
        });
    }
    pub unsafe fn pop_back(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut std_deque_int__std_allocator_int__);
        (*this).size_.prefix_dec();
        ({
            let _value: *mut i32 = (*(*this).slots_.offset(
                ((((*this).first_).wrapping_add((*this).size_))
                    & (((*this).capacity_).wrapping_sub(1_usize))) as isize,
            ));
            std_deque_int__std_allocator_int__::__delete(LvalueRef::bind(this), _value)
        });
    }
    pub unsafe fn pop_front(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut std_deque_int__std_allocator_int__);
        ({
            let _value: *mut i32 = (*(*this)
                .slots_
                .offset((((*this).first_) & (((*this).capacity_).wrapping_sub(1_usize))) as isize));
            std_deque_int__std_allocator_int__::__delete(LvalueRef::bind(this), _value)
        });
        (*this).first_.prefix_inc();
        (*this).size_.prefix_dec();
    }
    pub unsafe fn insert_55(
        this: LvalueRef<Self>,
        mut position: std___cpp2rust_deque_iterator_int__true_,
        value: RvalueRef<i32>,
    ) -> std___cpp2rust_deque_iterator_int__false_ {
        let this = (this.as_ptr() as *mut std_deque_int__std_allocator_int__);
        let value = (value.as_ptr() as *mut i32);
        let mut index: usize = std_deque_int__std_allocator_int__::__index(
            LvalueRef::bind((this).cast_const()),
            position,
        );
        ({
            let _value: *mut i32 = std_deque_int__std_allocator_int__::__new_63_int(
                LvalueRef::bind(this),
                RvalueRef::bind(value),
            );
            std_deque_int__std_allocator_int__::__link(LvalueRef::bind(this), index, _value)
        });
        return std_deque_int__std_allocator_int__::__iterator(
            LvalueRef::bind((this).cast_const()),
            index,
        );
    }
    pub unsafe fn clear(this: LvalueRef<Self>) {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = (this.as_ptr() as *mut std_deque_int__std_allocator_int__);
        'loop_: while (((*this).size_) > (0_usize)) {
            std_deque_int__std_allocator_int__::pop_front(LvalueRef::bind(this));
        }
    }
    unsafe fn __delete(this: LvalueRef<Self>, mut value: *mut i32) {
        let this = (this.as_ptr() as *mut std_deque_int__std_allocator_int__);
        __cpp2rust_delete_11(LvalueRef::bind(&(*this).allocator_), value);
    }
    unsafe fn __swap(this: LvalueRef<Self>, other: LvalueRef<std_deque_int__std_allocator_int__>) {
        let this = (this.as_ptr() as *mut std_deque_int__std_allocator_int__);
        let other = (other.as_ptr() as *mut std_deque_int__std_allocator_int__);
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
        let this = (this.as_ptr() as *mut std_deque_int__std_allocator_int__);
        let other = (other.as_ptr() as *mut std_deque_int__std_allocator_int__);
        if ({
            let _a: *const CxxAllocator<i32> = &(*this).allocator_;
            let _b: *const CxxAllocator<i32> = &(*other).allocator_;
            __cpp2rust_same_allocator_16(LvalueRef::bind(_a), LvalueRef::bind(_b))
        }) {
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
                    temporary!(__tmp_10: std___cpp2rust_deque_iterator_int__false_ = ZeroInitialization::zero_init());
                    !({
                        let _a: *const std___cpp2rust_deque_iterator_int__false_ = &position;
                        temporary!(
                            __tmp_10 = std_deque_int__std_allocator_int__::end_22(LvalueRef::bind(
                                &raw mut (*other)
                            ),)
                        );
                        operator_eq_38(LvalueRef::bind(_a), LvalueRef::bind(&mut __tmp_10))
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
        let this = (this.as_ptr() as *const std_deque_int__std_allocator_int__);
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
        let this = (this.as_ptr() as *const std_deque_int__std_allocator_int__);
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
    unsafe fn __index(
        this: LvalueRef<Const<Self>>,
        mut position: std___cpp2rust_deque_iterator_int__true_,
    ) -> usize {
        let this = (this.as_ptr() as *const std_deque_int__std_allocator_int__);
        return (position.__position_).wrapping_sub((*this).first_);
    }
    unsafe fn __reserve_one(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut std_deque_int__std_allocator_int__);
        if (((*this).size_) < ((*this).capacity_)) {
            return;
        }
        let mut capacity: usize = if (((*this).capacity_) == (0_usize)) {
            8_usize
        } else {
            ((*this).capacity_).wrapping_mul(2_usize)
        };
        let mut slots: *mut *mut i32 = Box::leak(
            (0..capacity)
                .map(|_| std::ptr::null_mut())
                .collect::<Box<[*mut i32]>>(),
        )
        .as_mut_ptr();
        {
            let mut i: usize = 0_usize;
            'loop_: while ((i) < ((*this).size_)) {
                'for_body: {
                    (*slots.offset((i) as isize)) = (*(*this).slots_.offset(
                        ((((*this).first_).wrapping_add(i))
                            & (((*this).capacity_).wrapping_sub(1_usize)))
                            as isize,
                    ));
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
        let this = (this.as_ptr() as *mut std_deque_int__std_allocator_int__);
        std_deque_int__std_allocator_int__::__reserve_one(LvalueRef::bind(this));
        (*(*this).slots_.offset(
            ((((*this).first_).wrapping_add((*this).size_))
                & (((*this).capacity_).wrapping_sub(1_usize))) as isize,
        )) = value;
        (*this).size_.prefix_inc();
    }
    unsafe fn __link(this: LvalueRef<Self>, mut index: usize, mut value: *mut i32) {
        let this = (this.as_ptr() as *mut std_deque_int__std_allocator_int__);
        std_deque_int__std_allocator_int__::__link_back(LvalueRef::bind(this), value);
        ({
            let _middle: usize = ((*this).size_).wrapping_sub(1_usize);
            std_deque_int__std_allocator_int__::__rotate(LvalueRef::bind(this), index, _middle)
        });
    }
    unsafe fn __rotate(this: LvalueRef<Self>, mut first: usize, mut middle: usize) {
        let this = (this.as_ptr() as *mut std_deque_int__std_allocator_int__);
        if ((first) == (middle)) || ((middle) == ((*this).size_)) {
            return;
        }
        std_deque_int__std_allocator_int__::__reverse(LvalueRef::bind(this), first, middle);
        ({
            let _last: usize = (*this).size_;
            std_deque_int__std_allocator_int__::__reverse(LvalueRef::bind(this), middle, _last)
        });
        ({
            let _last: usize = (*this).size_;
            std_deque_int__std_allocator_int__::__reverse(LvalueRef::bind(this), first, _last)
        });
    }
    unsafe fn __reverse(this: LvalueRef<Self>, mut first: usize, mut last: usize) {
        let this = (this.as_ptr() as *mut std_deque_int__std_allocator_int__);
        'loop_: while (((first).wrapping_add(1_usize)) < (last)) {
            last.prefix_dec();
            swap(
                ((*this).slots_.offset(
                    ((((*this).first_).wrapping_add(first))
                        & (((*this).capacity_).wrapping_sub(1_usize))) as isize,
                ))
                .bind_lvalue(),
                ((*this).slots_.offset(
                    ((((*this).first_).wrapping_add(last))
                        & (((*this).capacity_).wrapping_sub(1_usize))) as isize,
                ))
                .bind_lvalue(),
            );
            first.prefix_inc();
        }
    }
    pub unsafe fn assign_15_class_std___cpp2rust_deque_iterator_int__true__0(
        this: LvalueRef<Self>,
        mut first: std___cpp2rust_deque_iterator_int__true_,
        mut last: std___cpp2rust_deque_iterator_int__true_,
    ) {
        let this = (this.as_ptr() as *mut std_deque_int__std_allocator_int__);
        let mut assigned: usize = 0_usize;
        'loop_: while ((assigned) < ((*this).size_))
            && (!({
                let _a: *const std___cpp2rust_deque_iterator_int__true_ = &first;
                operator_eq_37(LvalueRef::bind(_a), LvalueRef::bind(&last))
            }))
        {
            (*((std_deque_int__std_allocator_int__::operator_index_37(
                LvalueRef::bind(&raw mut (*this)),
                assigned,
            ))
            .as_ptr() as *mut i32)) = (*((std___cpp2rust_deque_iterator_int__true_::operator_deref(
                LvalueRef::bind(&raw const first),
            ))
            .as_ptr() as *const i32));
            assigned.prefix_inc();
            std___cpp2rust_deque_iterator_int__true_::operator_inc_7(LvalueRef::bind(
                &raw mut first,
            ));
        }
        'loop_: while (((*this).size_) > (assigned)) {
            std_deque_int__std_allocator_int__::pop_back(LvalueRef::bind(this));
        }
        std_deque_int__std_allocator_int__::__append_70_class_std___cpp2rust_deque_iterator_int__true_ ( LvalueRef::bind(this ) , first , last , ) ;
    }
    unsafe fn __new_63_const_int_ref(
        this: LvalueRef<Self>,
        args: LvalueRef<Const<i32>>,
    ) -> *mut i32 {
        let this = (this.as_ptr() as *mut std_deque_int__std_allocator_int__);
        let args = (args.as_ptr() as *const i32);
        return __cpp2rust_new_element_6(
            LvalueRef::bind(&(*this).allocator_),
            LvalueRef::bind(args),
        );
    }
    unsafe fn __new_63_int(this: LvalueRef<Self>, args: RvalueRef<i32>) -> *mut i32 {
        let this = (this.as_ptr() as *mut std_deque_int__std_allocator_int__);
        let args = (args.as_ptr() as *mut i32);
        return __cpp2rust_new_element_8(
            LvalueRef::bind(&(*this).allocator_),
            RvalueRef::bind(args),
        );
    }
    unsafe fn __append_70_const_int_ptr(
        this: LvalueRef<Self>,
        mut first: *const i32,
        mut last: *const i32,
    ) {
        let this = (this.as_ptr() as *mut std_deque_int__std_allocator_int__);
        'loop_: while ((first) != (last)) {
            std_deque_int__std_allocator_int__::push_back_45(
                LvalueRef::bind(this),
                LvalueRef::bind(&(*first)),
            );
            first.prefix_inc();
        }
    }
    unsafe fn __append_70_class_std___cpp2rust_deque_iterator_int__true_(
        this: LvalueRef<Self>,
        mut first: std___cpp2rust_deque_iterator_int__true_,
        mut last: std___cpp2rust_deque_iterator_int__true_,
    ) {
        let this = (this.as_ptr() as *mut std_deque_int__std_allocator_int__);
        'loop_: while !({
            let _a: *const std___cpp2rust_deque_iterator_int__true_ = &first;
            operator_eq_37(LvalueRef::bind(_a), LvalueRef::bind(&last))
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
        let this = (this.as_ptr() as *mut std_deque_int__std_allocator_int__);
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
        let this = (this.as_ptr() as *mut std_deque_int__std_allocator_int__);
        let other = (other.as_ptr() as *const std_deque_int__std_allocator_int__);
        if (((this).cast_const()) != (other)) {
            if ({
                let _a: *const CxxAllocator<i32> = &(*this).allocator_;
                let _b: *const CxxAllocator<i32> = &(*other).allocator_;
                __cpp2rust_replaces_allocator_25(LvalueRef::bind(_a), LvalueRef::bind(_b))
            }) {
                std_deque_int__std_allocator_int__::clear(LvalueRef::bind(this));
            }
            ({
                let _allocator: *mut CxxAllocator<i32> = &mut (*this).allocator_;
                let _other: *const CxxAllocator<i32> = &(*other).allocator_;
                __cpp2rust_copy_allocator_27(LvalueRef::bind(_allocator), LvalueRef::bind(_other))
            });
            ({
                let _first: std___cpp2rust_deque_iterator_int__true_ =
                    std_deque_int__std_allocator_int__::begin_20(LvalueRef::bind(
                        &raw const (*other),
                    ));
                let _last: std___cpp2rust_deque_iterator_int__true_ =
                    std_deque_int__std_allocator_int__::end_23(LvalueRef::bind(
                        &raw const (*other),
                    ));
                std_deque_int__std_allocator_int__::assign_15_class_std___cpp2rust_deque_iterator_int__true__0 ( LvalueRef::bind(this ) , _first , _last , )
            });
        }
        return LvalueRef::bind(&mut (*this));
    }
}
impl MoveAssignable for std_deque_int__std_allocator_int__ {
    unsafe fn move_assign(
        this: LvalueRef<Self>,
        other: RvalueRef<std_deque_int__std_allocator_int__>,
    ) -> LvalueRef<std_deque_int__std_allocator_int__> {
        let this = (this.as_ptr() as *mut std_deque_int__std_allocator_int__);
        let other = (other.as_ptr() as *mut std_deque_int__std_allocator_int__);
        if ((this) != (other)) {
            std_deque_int__std_allocator_int__::clear(LvalueRef::bind(this));
            if ({
                let _a: *const CxxAllocator<i32> = &(*this).allocator_;
                let _b: *const CxxAllocator<i32> = &(*other).allocator_;
                __cpp2rust_takes_memory_19(LvalueRef::bind(_a), LvalueRef::bind(_b))
            }) {
                ({
                    let _allocator: *mut CxxAllocator<i32> = &mut (*this).allocator_;
                    let _other: *mut CxxAllocator<i32> = &mut (*other).allocator_;
                    __cpp2rust_move_allocator_22(
                        LvalueRef::bind(_allocator),
                        LvalueRef::bind(_other),
                    )
                });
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
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(CppRecord)]
pub struct std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____
{
    slots_: *mut *mut Vec<libc::c_char>,
    capacity_: usize,
    first_: usize,
    size_: usize,
    allocator_: CxxAllocator<Vec<libc::c_char>>,
}
impl std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ { pub unsafe fn constructor_1(this: *mut Self, ) { (&raw mut (*this).slots_).write(std::ptr::null_mut() ); (&raw mut (*this).capacity_).write(0_usize ); (&raw mut (*this).first_).write(0_usize ); (&raw mut (*this).size_).write(0_usize ); (&raw mut (*this).allocator_).write(CxxAllocator::zero_init() ); let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).allocator_));
 } }); } pub unsafe fn constructor_6(this: *mut Self, values: ParameterObject<CxxInitializerList<Vec<libc::c_char>> >, allocator: LvalueRef<Const<CxxAllocator<Vec<libc::c_char>> >>, ) { let values = (values.as_ptr() as *mut CxxInitializerList<Vec<libc::c_char>> ); let allocator = (allocator.as_ptr() as *const CxxAllocator<Vec<libc::c_char>> ); (&raw mut (*this).slots_).write(std::ptr::null_mut() ); (&raw mut (*this).capacity_).write(0_usize ); (&raw mut (*this).first_).write(0_usize ); (&raw mut (*this).size_).write(0_usize ); (&raw mut (*this).allocator_).write(Default::default() ); let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).allocator_));
 } }); ( { let _first: *const Vec<libc::c_char>  = (( * values ) ).begin() ; let _last: *const Vec<libc::c_char>  = (( * values ) ).end() ; std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::__append_70_const_class_std_basic_string_char__ptr ( LvalueRef::bind(this ) , _first , _last , ) } ) ;
} pub unsafe fn constructor_7(this: *mut Self, other: LvalueRef<Const<std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ >>, ) { let other = (other.as_ptr() as *const std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ ); (&raw mut (*this).slots_).write(std::ptr::null_mut() ); (&raw mut (*this).capacity_).write(0_usize ); (&raw mut (*this).first_).write(0_usize ); (&raw mut (*this).size_).write(0_usize ); __cpp2rust_copied_14 ( &raw mut (*this).allocator_ , LvalueRef ::bind ( & ( * other ) . allocator_ ) , ) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).allocator_));
 } }); ( { let _first: std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_  = std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::begin_20 ( LvalueRef::bind(&raw const ( * other ) ) , ) ; let _last: std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_  = std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::end_23 ( LvalueRef::bind(&raw const ( * other ) ) , ) ; std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::__append_70_class_std___cpp2rust_deque_iterator_class_std_basic_string_char___true_ ( LvalueRef::bind(this ) , _first , _last , ) } ) ;
} pub unsafe fn constructor_9(this: *mut Self, other: RvalueRef<std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ >, ) { let other = (other.as_ptr() as *mut std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ ); (&raw mut (*this).slots_).write(( * other ) . slots_ ); (&raw mut (*this).capacity_).write(( * other ) . capacity_ ); (&raw mut (*this).first_).write(( * other ) . first_ ); (&raw mut (*this).size_).write(( * other ) . size_ ); (&raw mut (*this).allocator_).write(Default::default() ); let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).allocator_));
 } }); ( * other ) . slots_ = std::ptr::null_mut() ;
( * other ) . capacity_ = 0_usize ;
( * other ) . first_ = 0_usize ;
( * other ) . size_ = 0_usize ;
} pub unsafe fn begin_19 ( this: LvalueRef<Self> , ) -> std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_ { let _noexcept = ::libcc2rs::NoExcept::new(); let this = (this.as_ptr() as *mut std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ ); return std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::__iterator ( LvalueRef::bind(( this ) .cast_const() ) , 0_usize , ) ;
} pub unsafe fn begin_20 ( this: LvalueRef<Const<Self>> , ) -> std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ { let _noexcept = ::libcc2rs::NoExcept::new(); let this = (this.as_ptr() as *const std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ ); return std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::__const_iterator ( LvalueRef::bind(this ) , 0_usize , ) ;
} pub unsafe fn cbegin ( this: LvalueRef<Const<Self>> , ) -> std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ { let _noexcept = ::libcc2rs::NoExcept::new(); let this = (this.as_ptr() as *const std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ ); return std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::__const_iterator ( LvalueRef::bind(this ) , 0_usize , ) ;
} pub unsafe fn end_22 ( this: LvalueRef<Self> , ) -> std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_ { let _noexcept = ::libcc2rs::NoExcept::new(); let this = (this.as_ptr() as *mut std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ ); return ( { let _index: usize  = ( * this ) . size_ ; std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::__iterator ( LvalueRef::bind(( this ) .cast_const() ) , _index , ) } ) ;
} pub unsafe fn end_23 ( this: LvalueRef<Const<Self>> , ) -> std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ { let _noexcept = ::libcc2rs::NoExcept::new(); let this = (this.as_ptr() as *const std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ ); return ( { let _index: usize  = ( * this ) . size_ ; std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::__const_iterator ( LvalueRef::bind(this ) , _index , ) } ) ;
} pub unsafe fn cend ( this: LvalueRef<Const<Self>> , ) -> std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ { let _noexcept = ::libcc2rs::NoExcept::new(); let this = (this.as_ptr() as *const std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ ); return ( { let _index: usize  = ( * this ) . size_ ; std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::__const_iterator ( LvalueRef::bind(this ) , _index , ) } ) ;
} pub unsafe fn size ( this: LvalueRef<Const<Self>> , ) -> usize { let this = (this.as_ptr() as *const std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ ); return ( * this ) . size_ ;
} pub unsafe fn operator_index_37 ( this: LvalueRef<Self> , mut i : usize , ) -> LvalueRef<Vec<libc::c_char> > { let this = (this.as_ptr() as *mut std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ ); return LvalueRef ::bind ( & mut ( * ( * ( * this ) . slots_ . offset ( ( ( ( ( ( ( * this ) . first_ ) . wrapping_add ( i ) ) ) & ( ( ( ( * this ) . capacity_ ) . wrapping_sub ( 1_usize ) ) ) ) ) as isize ) ) ) ) ;
} pub unsafe fn operator_index_38 ( this: LvalueRef<Const<Self>> , mut i : usize , ) -> LvalueRef<Const<Vec<libc::c_char> >> { let this = (this.as_ptr() as *const std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ ); return LvalueRef ::bind ( & ( * ( * ( * this ) . slots_ . offset ( ( ( ( ( ( ( * this ) . first_ ) . wrapping_add ( i ) ) ) & ( ( ( ( * this ) . capacity_ ) . wrapping_sub ( 1_usize ) ) ) ) ) as isize ) ) ) ) ;
} pub unsafe fn back_44 ( this: LvalueRef<Const<Self>> , ) -> LvalueRef<Const<Vec<libc::c_char> >> { let this = (this.as_ptr() as *const std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ ); return LvalueRef ::bind ( & ( * ((( { let _i: usize  = ( ( * this ) . size_ ) . wrapping_sub ( 1_usize ) ; std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ :: operator_index_38 ( LvalueRef::bind(&raw const ( ( * this ) ) ) , _i , ) } ) ).as_ptr() as *const Vec<libc::c_char> ) ) ) ;
} pub unsafe fn push_back_45 ( this: LvalueRef<Self> , value: LvalueRef<Const<Vec<libc::c_char> >>, ) { let this = (this.as_ptr() as *mut std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ ); let value = (value.as_ptr() as *const Vec<libc::c_char> ); ( { let _value: *mut Vec<libc::c_char>  = std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::__new_63_const_class_std_basic_string_char__ref ( LvalueRef::bind(this ) , LvalueRef ::bind ( value ) , ) ; std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::__link_back ( LvalueRef::bind(this ) , _value , ) } ) ;
} pub unsafe fn push_back_46 ( this: LvalueRef<Self> , value: RvalueRef<Vec<libc::c_char> >, ) { let this = (this.as_ptr() as *mut std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ ); let value = (value.as_ptr() as *mut Vec<libc::c_char> ); ( { let _value: *mut Vec<libc::c_char>  = std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::__new_63_class_std_basic_string_char_ ( LvalueRef::bind(this ) , RvalueRef ::bind ( value ) , ) ; std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::__link_back ( LvalueRef::bind(this ) , _value , ) } ) ;
} pub unsafe fn pop_back ( this: LvalueRef<Self> , ) { let this = (this.as_ptr() as *mut std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ ); ( * this ) . size_ .prefix_dec() ;
( { let _value: *mut Vec<libc::c_char>  = ( * ( * this ) . slots_ . offset ( ( ( ( ( ( ( * this ) . first_ ) . wrapping_add ( ( * this ) . size_ ) ) ) & ( ( ( ( * this ) . capacity_ ) . wrapping_sub ( 1_usize ) ) ) ) ) as isize ) ) ; std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::__delete ( LvalueRef::bind(this ) , _value , ) } ) ;
} pub unsafe fn pop_front ( this: LvalueRef<Self> , ) { let this = (this.as_ptr() as *mut std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ ); ( { let _value: *mut Vec<libc::c_char>  = ( * ( * this ) . slots_ . offset ( ( ( ( ( * this ) . first_ ) & ( ( ( ( * this ) . capacity_ ) . wrapping_sub ( 1_usize ) ) ) ) ) as isize ) ) ; std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::__delete ( LvalueRef::bind(this ) , _value , ) } ) ;
( * this ) . first_ .prefix_inc() ;
( * this ) . size_ .prefix_dec() ;
} pub unsafe fn insert_55 ( this: LvalueRef<Self> , mut position : std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ , value: RvalueRef<Vec<libc::c_char> >, ) -> std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_ { let this = (this.as_ptr() as *mut std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ ); let value = (value.as_ptr() as *mut Vec<libc::c_char> ); let mut index : usize = std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::__index ( LvalueRef::bind(( this ) .cast_const() ) , position , ) ;
;
;
( { let _value: *mut Vec<libc::c_char>  = std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::__new_63_class_std_basic_string_char_ ( LvalueRef::bind(this ) , RvalueRef ::bind ( value ) , ) ; std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::__link ( LvalueRef::bind(this ) , index , _value , ) } ) ;
return std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::__iterator ( LvalueRef::bind(( this ) .cast_const() ) , index , ) ;
} pub unsafe fn clear ( this: LvalueRef<Self> , ) { let _noexcept = ::libcc2rs::NoExcept::new(); let this = (this.as_ptr() as *mut std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ ); 'loop_: while ( ( ( * this ) . size_ ) > ( 0_usize ) ) { std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::pop_front ( LvalueRef::bind(this ) , ) ;
} } unsafe fn __delete ( this: LvalueRef<Self> , mut value : *mut Vec<libc::c_char> , ) { let this = (this.as_ptr() as *mut std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ ); __cpp2rust_delete_12 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , value , ) ;
} unsafe fn __swap ( this: LvalueRef<Self> , other: LvalueRef<std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ >, ) { let this = (this.as_ptr() as *mut std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ ); let other = (other.as_ptr() as *mut std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ ); swap((& mut ( * this ) . slots_ ).bind_lvalue(), (& mut ( * other ) . slots_ ).bind_lvalue()) ;
swap(((& mut ( * this ) . capacity_  as *mut usize).cast::<u64>()).bind_lvalue(), ((& mut ( * other ) . capacity_  as *mut usize).cast::<u64>()).bind_lvalue()) ;
swap(((& mut ( * this ) . first_  as *mut usize).cast::<u64>()).bind_lvalue(), ((& mut ( * other ) . first_  as *mut usize).cast::<u64>()).bind_lvalue()) ;
swap(((& mut ( * this ) . size_  as *mut usize).cast::<u64>()).bind_lvalue(), ((& mut ( * other ) . size_  as *mut usize).cast::<u64>()).bind_lvalue()) ;
} unsafe fn __take ( this: LvalueRef<Self> , other: LvalueRef<std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ >, ) { let this = (this.as_ptr() as *mut std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ ); let other = (other.as_ptr() as *mut std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ ); if ( { let _a: *const CxxAllocator<Vec<libc::c_char>>  = & ( * this ) . allocator_ ; let _b: *const CxxAllocator<Vec<libc::c_char>>  = & ( * other ) . allocator_ ; __cpp2rust_same_allocator_17 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( _b ) , ) } ) { std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::__swap ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
} else { { let mut position : std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_ = std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::begin_19 ( LvalueRef::bind(&raw mut ( * other ) ) , ) ;
;
;
'loop_: while { temporary!(__tmp_11: std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_ = ZeroInitialization::zero_init());! ( ( { let _a: *const std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_  = & position ; temporary!(__tmp_11 = std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::end_22 ( LvalueRef::bind(&raw mut ( * other ) ) , ) ); operator_eq_39 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( & mut __tmp_11 ) , ) } ) ) } { 'for_body: { std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::push_back_46 ( LvalueRef::bind(this ) , RvalueRef ::bind ( & mut ( * ((std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_ :: operator_deref ( LvalueRef::bind(&raw const position ) , ) ).as_ptr() as *mut Vec<libc::c_char> ) ) ) , ) ;
} std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_ :: operator_inc_7 ( LvalueRef::bind(&raw mut position ) , ) ;
} } std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::clear ( LvalueRef::bind(&raw mut ( * other ) ) , ) ;
} } unsafe fn __iterator ( this: LvalueRef<Const<Self>> , mut index : usize , ) -> std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_ { let this = (this.as_ptr() as *const std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ ); return { let mut __v: std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_  = ZeroInitialization::zero_init(); std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_::constructor_2(&raw mut __v, ( * this ) . slots_ , ( ( * this ) . capacity_ ) . wrapping_sub ( 1_usize ) , ( ( * this ) . first_ ) . wrapping_add ( index ) ) ;
__v } ;
} unsafe fn __const_iterator ( this: LvalueRef<Const<Self>> , mut index : usize , ) -> std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ { let this = (this.as_ptr() as *const std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ ); return { let mut __v: std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_  = ZeroInitialization::zero_init(); std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_::constructor_2(&raw mut __v, ( * this ) . slots_ , ( ( * this ) . capacity_ ) . wrapping_sub ( 1_usize ) , ( ( * this ) . first_ ) . wrapping_add ( index ) ) ;
__v } ;
} unsafe fn __index ( this: LvalueRef<Const<Self>> , mut position : std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ , ) -> usize { let this = (this.as_ptr() as *const std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ ); return ( position . __position_ ) . wrapping_sub ( ( * this ) . first_ ) ;
} unsafe fn __reserve_one ( this: LvalueRef<Self> , ) { let this = (this.as_ptr() as *mut std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ ); if ( ( ( * this ) . size_ ) < ( ( * this ) . capacity_ ) ) { ;
return ;
;
} let mut capacity : usize = if ( ( ( * this ) . capacity_ ) == ( 0_usize ) ) { 8_usize } else { ( ( * this ) . capacity_ ) . wrapping_mul ( 2_usize ) } ;
;
;
let mut slots : *mut *mut Vec<libc::c_char> = Box::leak((0..capacity ).map(|_| std::ptr::null_mut()).collect::<Box<[*mut Vec<libc::c_char> ]>>()) .as_mut_ptr() ;
;
;
{ let mut i : usize = 0_usize ;
;
;
'loop_: while ( ( i ) < ( ( * this ) . size_ ) ) { 'for_body: { ( * slots . offset ( ( i ) as isize ) ) = ( * ( * this ) . slots_ . offset ( ( ( ( ( ( ( * this ) . first_ ) . wrapping_add ( i ) ) ) & ( ( ( ( * this ) . capacity_ ) . wrapping_sub ( 1_usize ) ) ) ) ) as isize ) ) ;
} i .prefix_inc() ;
} } { let __p = ( * this ) . slots_ ;
if !__p.is_null() { ::std::mem::drop(Box::from_raw(
          ::std::slice::from_raw_parts_mut(__p,
            libcc2rs::malloc_usable_size(__p as *mut ::libc::c_void) /
            ::std::mem::size_of::<*mut Vec<libc::c_char> >()))) } } ;
( * this ) . slots_ = slots ;
( * this ) . capacity_ = capacity ;
( * this ) . first_ = 0_usize ;
} unsafe fn __link_back ( this: LvalueRef<Self> , mut value : *mut Vec<libc::c_char> , ) { let this = (this.as_ptr() as *mut std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ ); std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::__reserve_one ( LvalueRef::bind(this ) , ) ;
( * ( * this ) . slots_ . offset ( ( ( ( ( ( ( * this ) . first_ ) . wrapping_add ( ( * this ) . size_ ) ) ) & ( ( ( ( * this ) . capacity_ ) . wrapping_sub ( 1_usize ) ) ) ) ) as isize ) ) = value ;
( * this ) . size_ .prefix_inc() ;
} unsafe fn __link ( this: LvalueRef<Self> , mut index : usize , mut value : *mut Vec<libc::c_char> , ) { let this = (this.as_ptr() as *mut std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ ); std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::__link_back ( LvalueRef::bind(this ) , value , ) ;
( { let _middle: usize  = ( ( * this ) . size_ ) . wrapping_sub ( 1_usize ) ; std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::__rotate ( LvalueRef::bind(this ) , index , _middle , ) } ) ;
} unsafe fn __rotate ( this: LvalueRef<Self> , mut first : usize , mut middle : usize , ) { let this = (this.as_ptr() as *mut std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ ); if ( ( ( first ) == ( middle ) ) ) || ( ( ( middle ) == ( ( * this ) . size_ ) ) ) { ;
return ;
;
} std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::__reverse ( LvalueRef::bind(this ) , first , middle , ) ;
( { let _last: usize  = ( * this ) . size_ ; std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::__reverse ( LvalueRef::bind(this ) , middle , _last , ) } ) ;
( { let _last: usize  = ( * this ) . size_ ; std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::__reverse ( LvalueRef::bind(this ) , first , _last , ) } ) ;
} unsafe fn __reverse ( this: LvalueRef<Self> , mut first : usize , mut last : usize , ) { let this = (this.as_ptr() as *mut std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ ); 'loop_: while ( ( ( first ) . wrapping_add ( 1_usize ) ) < ( last ) ) { last .prefix_dec() ;
swap((( * this ) . slots_ . offset ( ( ( ( ( ( ( * this ) . first_ ) . wrapping_add ( first ) ) ) & ( ( ( ( * this ) . capacity_ ) . wrapping_sub ( 1_usize ) ) ) ) ) as isize ) ).bind_lvalue(), (( * this ) . slots_ . offset ( ( ( ( ( ( ( * this ) . first_ ) . wrapping_add ( last ) ) ) & ( ( ( ( * this ) . capacity_ ) . wrapping_sub ( 1_usize ) ) ) ) ) as isize ) ).bind_lvalue()) ;
first .prefix_inc() ;
} } pub unsafe fn assign_15_class_std___cpp2rust_deque_iterator_class_std_basic_string_char___true__0 ( this: LvalueRef<Self> , mut first : std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ , mut last : std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ , ) { let this = (this.as_ptr() as *mut std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ ); let mut assigned : usize = 0_usize ;
;
;
'loop_: while ( ( ( assigned ) < ( ( * this ) . size_ ) ) ) && ( ! ( ( { let _a: *const std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_  = & first ; operator_eq_40 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( & last ) , ) } ) ) ) { match ((((std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ :: operator_index_37 ( LvalueRef::bind(&raw mut ( ( * this ) ) ) , assigned , ) ).as_ptr() as *mut Vec<libc::c_char> )  as *mut Vec<libc::c_char> ), (((std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ :: operator_deref ( LvalueRef::bind(&raw const first ) , ) ).as_ptr() as *const Vec<libc::c_char> )  as *const Vec<libc::c_char> ),) { (__tmp_12, __tmp_13,) => { {( * __tmp_12 ) = ((( * __tmp_13 ) ).clone()) ;
} } } ;
assigned .prefix_inc() ;
std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ :: operator_inc_7 ( LvalueRef::bind(&raw mut first ) , ) ;
} 'loop_: while ( ( ( * this ) . size_ ) > ( assigned ) ) { std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::pop_back ( LvalueRef::bind(this ) , ) ;
} std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::__append_70_class_std___cpp2rust_deque_iterator_class_std_basic_string_char___true_ ( LvalueRef::bind(this ) , first , last , ) ;
} unsafe fn __new_63_const_class_std_basic_string_char__ref ( this: LvalueRef<Self> , args: LvalueRef<Const<Vec<libc::c_char> >>, ) -> *mut Vec<libc::c_char> { let this = (this.as_ptr() as *mut std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ ); let args = (args.as_ptr() as *const Vec<libc::c_char> ); return __cpp2rust_new_element_7 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , LvalueRef ::bind ( args ) , ) ;
} unsafe fn __new_63_class_std_basic_string_char_ ( this: LvalueRef<Self> , args: RvalueRef<Vec<libc::c_char> >, ) -> *mut Vec<libc::c_char> { let this = (this.as_ptr() as *mut std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ ); let args = (args.as_ptr() as *mut Vec<libc::c_char> ); return __cpp2rust_new_element_9 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , RvalueRef ::bind ( args ) , ) ;
} unsafe fn __append_70_const_class_std_basic_string_char__ptr ( this: LvalueRef<Self> , mut first : *const Vec<libc::c_char> , mut last : *const Vec<libc::c_char> , ) { let this = (this.as_ptr() as *mut std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ ); 'loop_: while ( ( first ) != ( last ) ) { std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::push_back_45 ( LvalueRef::bind(this ) , LvalueRef ::bind ( & ( * first ) ) , ) ;
first .prefix_inc() ;
} } unsafe fn __append_70_class_std___cpp2rust_deque_iterator_class_std_basic_string_char___true_ ( this: LvalueRef<Self> , mut first : std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ , mut last : std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ , ) { let this = (this.as_ptr() as *mut std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ ); 'loop_: while ! ( ( { let _a: *const std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_  = & first ; operator_eq_40 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( & last ) , ) } ) ) { std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::push_back_45 ( LvalueRef::bind(this ) , LvalueRef ::bind ( & ( * ((std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ :: operator_deref ( LvalueRef::bind(&raw const first ) , ) ).as_ptr() as *const Vec<libc::c_char> ) ) ) , ) ;
std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ :: operator_inc_7 ( LvalueRef::bind(&raw mut first ) , ) ;
} } }
impl Destructible for std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ { unsafe fn destroy ( this: LvalueRef<Self> , ) { let this = (this.as_ptr() as *mut std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ ); std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::clear ( LvalueRef::bind(this ) , ) ;
{ let __p = ( * this ) . slots_ ;
if !__p.is_null() { ::std::mem::drop(Box::from_raw(
          ::std::slice::from_raw_parts_mut(__p,
            libcc2rs::malloc_usable_size(__p as *mut ::libc::c_void) /
            ::std::mem::size_of::<*mut Vec<libc::c_char> >()))) } } ;
Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).allocator_));
} }
impl CopyAssignable for std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ { unsafe fn copy_assign ( this: LvalueRef<Self> , other: LvalueRef<Const<std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ >>, ) -> LvalueRef<std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ > { let this = (this.as_ptr() as *mut std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ ); let other = (other.as_ptr() as *const std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ ); if ( ( ( this ) .cast_const() ) != ( ( other ) ) ) { if ( { let _a: *const CxxAllocator<Vec<libc::c_char>>  = & ( * this ) . allocator_ ; let _b: *const CxxAllocator<Vec<libc::c_char>>  = & ( * other ) . allocator_ ; __cpp2rust_replaces_allocator_26 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( _b ) , ) } ) { std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::clear ( LvalueRef::bind(this ) , ) ;
} ( { let _allocator: *mut CxxAllocator<Vec<libc::c_char>>  = & mut ( * this ) . allocator_ ; let _other: *const CxxAllocator<Vec<libc::c_char>>  = & ( * other ) . allocator_ ; __cpp2rust_copy_allocator_28 ( LvalueRef ::bind ( _allocator ) , LvalueRef ::bind ( _other ) , ) } ) ;
( { let _first: std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_  = std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::begin_20 ( LvalueRef::bind(&raw const ( * other ) ) , ) ; let _last: std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_  = std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::end_23 ( LvalueRef::bind(&raw const ( * other ) ) , ) ; std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::assign_15_class_std___cpp2rust_deque_iterator_class_std_basic_string_char___true__0 ( LvalueRef::bind(this ) , _first , _last , ) } ) ;
} return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
impl MoveAssignable for std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ { unsafe fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ >, ) -> LvalueRef<std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ > { let this = (this.as_ptr() as *mut std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ ); let other = (other.as_ptr() as *mut std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ ); if ( ( this ) != ( ( other ) ) ) { std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::clear ( LvalueRef::bind(this ) , ) ;
if ( { let _a: *const CxxAllocator<Vec<libc::c_char>>  = & ( * this ) . allocator_ ; let _b: *const CxxAllocator<Vec<libc::c_char>>  = & ( * other ) . allocator_ ; __cpp2rust_takes_memory_20 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( _b ) , ) } ) { ( { let _allocator: *mut CxxAllocator<Vec<libc::c_char>>  = & mut ( * this ) . allocator_ ; let _other: *mut CxxAllocator<Vec<libc::c_char>>  = & mut ( * other ) . allocator_ ; __cpp2rust_move_allocator_23 ( LvalueRef ::bind ( _allocator ) , LvalueRef ::bind ( _other ) , ) } ) ;
std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::__swap ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
} else { std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::__take ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
} } return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_from_range_t {
    __empty: u8,
}
impl std_basic_string_view_char__std_char_traits_char__ {
    pub unsafe fn constructor_5_1(
        this: *mut Self,
        mut first: *const libc::c_char,
        mut last: *const libc::c_char,
    ) {
        (&raw mut (*this).data_).write(if ((first) == (last)) {
            std::ptr::null()
        } else {
            (&(*first) as *const libc::c_char)
        });
        (&raw mut (*this).size_).write(
            ((((last as usize).wrapping_sub(first as usize).cast_signed()
                / ::std::mem::size_of::<libc::c_char>().cast_signed()) as i64)
                as usize),
        );
    }
}
pub static mut npos_41: std::cell::LazyCell<usize> =
    std::cell::LazyCell::new(|| unsafe { (-1_i32 as usize) });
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
    pub unsafe fn begin(this: LvalueRef<Const<Self>>) -> *const libc::c_char {
        let this = (this.as_ptr() as *const std_basic_string_view_char__std_char_traits_char__);
        return (*this).data_;
    }
    pub unsafe fn end(this: LvalueRef<Const<Self>>) -> *const libc::c_char {
        let this = (this.as_ptr() as *const std_basic_string_view_char__std_char_traits_char__);
        return (*this).data_.offset(((*this).size_) as isize);
    }
    pub unsafe fn size(this: LvalueRef<Const<Self>>) -> usize {
        let this = (this.as_ptr() as *const std_basic_string_view_char__std_char_traits_char__);
        return (*this).size_;
    }
    pub unsafe fn operator_index(
        this: LvalueRef<Const<Self>>,
        mut pos: usize,
    ) -> LvalueRef<Const<libc::c_char>> {
        let this = (this.as_ptr() as *const std_basic_string_view_char__std_char_traits_char__);
        return LvalueRef::bind(&(*(*this).data_.offset((pos) as isize)));
    }
    pub unsafe fn data(this: LvalueRef<Const<Self>>) -> *const libc::c_char {
        let this = (this.as_ptr() as *const std_basic_string_view_char__std_char_traits_char__);
        return (*this).data_;
    }
    pub unsafe fn substr(
        this: LvalueRef<Const<Self>>,
        mut pos: usize,
        mut n: usize,
    ) -> std_basic_string_view_char__std_char_traits_char__ {
        let this = (this.as_ptr() as *const std_basic_string_view_char__std_char_traits_char__);
        if ((pos) > ((*this).size_)) {
            throwing___throw_out_of_range_42(c"basic_string_view::substr".as_ptr());
        }
        return {
            let mut __v: std_basic_string_view_char__std_char_traits_char__ =
                ZeroInitialization::zero_init();
            std_basic_string_view_char__std_char_traits_char__::constructor_3(
                &raw mut __v,
                (*this).data_.offset((pos) as isize),
                if ((n) < (((*this).size_).wrapping_sub(pos))) {
                    n
                } else {
                    ((*this).size_).wrapping_sub(pos)
                },
            );
            __v
        };
    }
    pub unsafe fn compare_30(
        this: LvalueRef<Const<Self>>,
        mut other: std_basic_string_view_char__std_char_traits_char__,
    ) -> i32 {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = (this.as_ptr() as *const std_basic_string_view_char__std_char_traits_char__);
        {
            let mut i: usize = 0_usize;
            'loop_: while ((i) < ((*this).size_)) && ((i) < (other.size_)) {
                'for_body: {
                    if ({
                        let _a: *const libc::c_char = &(*(*this).data_.offset((i) as isize));
                        let _b: *const libc::c_char = &(*other.data_.offset((i) as isize));
                        char_traits_lt_43(LvalueRef::bind(_a), LvalueRef::bind(_b))
                    }) {
                        return -1_i32;
                    }
                    if ({
                        let _a: *const libc::c_char = &(*other.data_.offset((i) as isize));
                        let _b: *const libc::c_char = &(*(*this).data_.offset((i) as isize));
                        char_traits_lt_43(LvalueRef::bind(_a), LvalueRef::bind(_b))
                    }) {
                        return 1;
                    }
                }
                i.prefix_inc();
            }
        }
        return if (((*this).size_) < (other.size_)) {
            -1_i32
        } else {
            if (((*this).size_) > (other.size_)) {
                1
            } else {
                0
            }
        };
    }
    pub unsafe fn find_46(
        this: LvalueRef<Const<Self>>,
        mut c: libc::c_char,
        mut pos: usize,
    ) -> usize {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = (this.as_ptr() as *const std_basic_string_view_char__std_char_traits_char__);
        'loop_: while ((pos) < ((*this).size_)) {
            'for_body: {
                if char_traits_eq_44(
                    LvalueRef::bind(&(*(*this).data_.offset((pos) as isize))),
                    LvalueRef::bind(&c),
                ) {
                    return pos;
                }
            }
            pos.prefix_inc();
        }
        return (18446744073709551615 as usize);
    }
    unsafe fn __length(mut chars: *const libc::c_char) -> usize {
        let mut n: usize = 0_usize;
        'loop_: while {
            temporary!(__tmp_14: libc::c_char = ZeroInitialization::zero_init());
            !({
                temporary!(__tmp_14 = (0 as libc::c_char));
                char_traits_eq_44(
                    LvalueRef::bind(&(*chars.offset((n) as isize))),
                    LvalueRef::bind(&mut __tmp_14),
                )
            })
        } {
            n.prefix_inc();
        }
        return n;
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
pub unsafe fn operator_cmp_30(
    mut a: std_basic_string_view_char__std_char_traits_char__,
    mut b: std_basic_string_view_char__std_char_traits_char__,
) -> libcc2rs::StrongOrdering {
    let mut order: i32 = std_basic_string_view_char__std_char_traits_char__::compare_30(
        LvalueRef::bind(&raw const a),
        b,
    );
    return if ((order) < (0)) {
        (libcc2rs::STRONG_ORDERING_LESS)
    } else {
        if ((order) > (0)) {
            (libcc2rs::STRONG_ORDERING_GREATER)
        } else {
            (libcc2rs::STRONG_ORDERING_EQUIVALENT)
        }
    };
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[virtual_delete]
#[memberwise(copy_assign, move_assign)]
pub struct std_logic_error {
    pub __base: std_exception,
    __what: Vec<libc::c_char>,
}
impl std_logic_error {
    const __VTABLE_0: std_exception_VTable = std_exception_VTable {
        __type: TypeInfo::of::<std_logic_error>(c"St11logic_error"),
        __cast: |__this, __type| unsafe {
            let __p = (derived_ptr!(__this, std_logic_error, __base) as *mut std_logic_error);
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<std_logic_error>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<std_exception>() {
                return (base_ptr!(__p, __base) as *mut std_exception).cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |__this| unsafe {
            let __p = (derived_ptr!(__this, std_logic_error, __base) as *mut std_logic_error);
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
            ::std::mem::drop(Box::from_raw(__p));
        },
        __destroy: |__this| unsafe {
            let __p = (derived_ptr!(__this, std_logic_error, __base) as *mut std_logic_error);
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        what: |__this| unsafe {
            std_logic_error::what(LvalueRef::bind(
                (derived_ptr!(
                    (__this.as_ptr() as *const std_exception),
                    std_logic_error,
                    __base
                ) as *const std_logic_error),
            ))
        },
    };
    pub unsafe fn what_virtual(this: LvalueRef<Const<std_logic_error>>) -> *const libc::c_char {
        std_exception::what_virtual(LvalueRef::bind(
            (base_ptr!((this.as_ptr() as *const std_logic_error), __base) as *const std_exception),
        ))
    }
}
impl Upcast<std_exception> for std_logic_error {
    unsafe fn upcast(__p: *mut std_logic_error) -> *mut std_exception {
        (base_ptr!(__p, __base) as *mut std_exception)
    }
}
impl Downcast<std_logic_error> for std_exception {
    unsafe fn downcast(__p: *mut std_exception) -> *mut std_logic_error {
        (derived_ptr!(__p, std_logic_error, __base) as *mut std_logic_error)
    }
}
impl Polymorphic for std_logic_error {
    unsafe fn dynamic_cast<__D: 'static>(__p: *mut std_logic_error) -> *mut __D {
        if __p.is_null() {
            return ::std::ptr::null_mut();
        }
        let __p = (base_ptr!(__p, __base) as *mut std_exception);
        let __f = (*__p).__vptr.get().__cast;
        __f(__p, ::std::any::TypeId::of::<__D>()) as *mut __D
    }
}
impl std_logic_error {
    unsafe fn delete_virtual(__p: *mut std_logic_error) {
        let __p = (base_ptr!(__p, __base) as *mut std_exception);
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl std_logic_error {
    unsafe fn destroy_virtual(this: LvalueRef<std_logic_error>) {
        let __p = (this.as_ptr() as *mut std_logic_error);
        let __p = (base_ptr!(__p, __base) as *mut std_exception);
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl std_logic_error {
    pub unsafe fn constructor_1(this: *mut Self, what: LvalueRef<Const<Vec<libc::c_char>>>) {
        let what = (what.as_ptr() as *const Vec<libc::c_char>);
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
                (what),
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
    pub unsafe fn what(this: LvalueRef<Const<Self>>) -> *const libc::c_char {
        let this = (this.as_ptr() as *const std_logic_error);
        return ((*this).__what).as_ptr();
    }
    pub unsafe fn constructor_4(this: *mut Self, _a0: LvalueRef<Const<std_logic_error>>) {
        let _a0 = (_a0.as_ptr() as *const std_logic_error);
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
    pub unsafe fn constructor_5(this: *mut Self, _a0: RvalueRef<std_logic_error>) {
        let _a0 = (_a0.as_ptr() as *mut std_logic_error);
        std_exception::constructor_2(&raw mut (*this).__base, LvalueRef::bind(&mut (*_a0).__base));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&std_logic_error::__VTABLE_0));
        (&raw mut (*this).__what).write(std::mem::replace((&mut (*_a0).__what), vec![0]));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__what));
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
pub struct std_length_error {
    pub __base: std_logic_error,
}
impl std_length_error {
    const __VTABLE_0: std_exception_VTable = std_exception_VTable {
        __type: TypeInfo::of::<std_length_error>(c"St12length_error"),
        __cast: |__this, __type| unsafe {
            let __p =
                (derived_ptr!(__this, std_length_error, __base.__base) as *mut std_length_error);
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<std_length_error>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<std_logic_error>() {
                return (base_ptr!(__p, __base) as *mut std_logic_error).cast();
            }
            if __type == ::std::any::TypeId::of::<std_exception>() {
                return (base_ptr!(__p, __base.__base) as *mut std_exception).cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |__this| unsafe {
            let __p =
                (derived_ptr!(__this, std_length_error, __base.__base) as *mut std_length_error);
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
            ::std::mem::drop(Box::from_raw(__p));
        },
        __destroy: |__this| unsafe {
            let __p =
                (derived_ptr!(__this, std_length_error, __base.__base) as *mut std_length_error);
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        what: |__this| unsafe {
            std_logic_error::what(LvalueRef::bind(
                (derived_ptr!(
                    (__this.as_ptr() as *const std_exception),
                    std_logic_error,
                    __base
                ) as *const std_logic_error),
            ))
        },
    };
}
impl Upcast<std_logic_error> for std_length_error {
    unsafe fn upcast(__p: *mut std_length_error) -> *mut std_logic_error {
        (base_ptr!(__p, __base) as *mut std_logic_error)
    }
}
impl Downcast<std_length_error> for std_logic_error {
    unsafe fn downcast(__p: *mut std_logic_error) -> *mut std_length_error {
        (derived_ptr!(__p, std_length_error, __base) as *mut std_length_error)
    }
}
impl Upcast<std_exception> for std_length_error {
    unsafe fn upcast(__p: *mut std_length_error) -> *mut std_exception {
        (base_ptr!(__p, __base.__base) as *mut std_exception)
    }
}
impl Downcast<std_length_error> for std_exception {
    unsafe fn downcast(__p: *mut std_exception) -> *mut std_length_error {
        (derived_ptr!(__p, std_length_error, __base.__base) as *mut std_length_error)
    }
}
impl Polymorphic for std_length_error {
    unsafe fn dynamic_cast<__D: 'static>(__p: *mut std_length_error) -> *mut __D {
        if __p.is_null() {
            return ::std::ptr::null_mut();
        }
        let __p = (base_ptr!(__p, __base.__base) as *mut std_exception);
        let __f = (*__p).__vptr.get().__cast;
        __f(__p, ::std::any::TypeId::of::<__D>()) as *mut __D
    }
}
impl std_length_error {
    unsafe fn delete_virtual(__p: *mut std_length_error) {
        let __p = (base_ptr!(__p, __base.__base) as *mut std_exception);
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl std_length_error {
    unsafe fn destroy_virtual(this: LvalueRef<std_length_error>) {
        let __p = (this.as_ptr() as *mut std_length_error);
        let __p = (base_ptr!(__p, __base.__base) as *mut std_exception);
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl std_length_error {
    pub unsafe fn constructor_1(this: *mut Self, what: LvalueRef<Const<Vec<libc::c_char>>>) {
        let what = (what.as_ptr() as *const Vec<libc::c_char>);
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
        let _a0 = (_a0.as_ptr() as *const std_length_error);
        std_logic_error::constructor_4(&raw mut (*this).__base, LvalueRef::bind(&(*_a0).__base));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
        (&raw mut (*this).__base.__base.__vptr).write(VPtr::new(&std_length_error::__VTABLE_0));
    }
    pub unsafe fn constructor_5(this: *mut Self, _a0: RvalueRef<std_length_error>) {
        let _a0 = (_a0.as_ptr() as *mut std_length_error);
        std_logic_error::constructor_5(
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
                (derived_ptr!(__this, std_out_of_range, __base.__base) as *mut std_out_of_range);
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<std_out_of_range>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<std_logic_error>() {
                return (base_ptr!(__p, __base) as *mut std_logic_error).cast();
            }
            if __type == ::std::any::TypeId::of::<std_exception>() {
                return (base_ptr!(__p, __base.__base) as *mut std_exception).cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |__this| unsafe {
            let __p =
                (derived_ptr!(__this, std_out_of_range, __base.__base) as *mut std_out_of_range);
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
            ::std::mem::drop(Box::from_raw(__p));
        },
        __destroy: |__this| unsafe {
            let __p =
                (derived_ptr!(__this, std_out_of_range, __base.__base) as *mut std_out_of_range);
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        what: |__this| unsafe {
            std_logic_error::what(LvalueRef::bind(
                (derived_ptr!(
                    (__this.as_ptr() as *const std_exception),
                    std_logic_error,
                    __base
                ) as *const std_logic_error),
            ))
        },
    };
}
impl Upcast<std_logic_error> for std_out_of_range {
    unsafe fn upcast(__p: *mut std_out_of_range) -> *mut std_logic_error {
        (base_ptr!(__p, __base) as *mut std_logic_error)
    }
}
impl Downcast<std_out_of_range> for std_logic_error {
    unsafe fn downcast(__p: *mut std_logic_error) -> *mut std_out_of_range {
        (derived_ptr!(__p, std_out_of_range, __base) as *mut std_out_of_range)
    }
}
impl Upcast<std_exception> for std_out_of_range {
    unsafe fn upcast(__p: *mut std_out_of_range) -> *mut std_exception {
        (base_ptr!(__p, __base.__base) as *mut std_exception)
    }
}
impl Downcast<std_out_of_range> for std_exception {
    unsafe fn downcast(__p: *mut std_exception) -> *mut std_out_of_range {
        (derived_ptr!(__p, std_out_of_range, __base.__base) as *mut std_out_of_range)
    }
}
impl Polymorphic for std_out_of_range {
    unsafe fn dynamic_cast<__D: 'static>(__p: *mut std_out_of_range) -> *mut __D {
        if __p.is_null() {
            return ::std::ptr::null_mut();
        }
        let __p = (base_ptr!(__p, __base.__base) as *mut std_exception);
        let __f = (*__p).__vptr.get().__cast;
        __f(__p, ::std::any::TypeId::of::<__D>()) as *mut __D
    }
}
impl std_out_of_range {
    unsafe fn delete_virtual(__p: *mut std_out_of_range) {
        let __p = (base_ptr!(__p, __base.__base) as *mut std_exception);
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl std_out_of_range {
    unsafe fn destroy_virtual(this: LvalueRef<std_out_of_range>) {
        let __p = (this.as_ptr() as *mut std_out_of_range);
        let __p = (base_ptr!(__p, __base.__base) as *mut std_exception);
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl std_out_of_range {
    pub unsafe fn constructor_1(this: *mut Self, what: LvalueRef<Const<Vec<libc::c_char>>>) {
        let what = (what.as_ptr() as *const Vec<libc::c_char>);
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
        let _a0 = (_a0.as_ptr() as *const std_out_of_range);
        std_logic_error::constructor_4(&raw mut (*this).__base, LvalueRef::bind(&(*_a0).__base));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
        (&raw mut (*this).__base.__base.__vptr).write(VPtr::new(&std_out_of_range::__VTABLE_0));
    }
    pub unsafe fn constructor_5(this: *mut Self, _a0: RvalueRef<std_out_of_range>) {
        let _a0 = (_a0.as_ptr() as *mut std_out_of_range);
        std_logic_error::constructor_5(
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
pub static mut empty_45: std::cell::LazyCell<std_ranges_empty_view_std_tuple___> =
    std::cell::LazyCell::new(|| unsafe { <std_ranges_empty_view_std_tuple___>::default() });
pub static mut elements_46: std::cell::LazyCell<std_ranges_views__Elements_0_> =
    std::cell::LazyCell::new(|| unsafe { <std_ranges_views__Elements_0_>::default() });
pub static mut elements_47: std::cell::LazyCell<std_ranges_views__Elements_1_> =
    std::cell::LazyCell::new(|| unsafe { <std_ranges_views__Elements_1_>::default() });
pub static mut adjacent_48: std::cell::LazyCell<std_ranges_views__Adjacent_2_> =
    std::cell::LazyCell::new(|| unsafe { <std_ranges_views__Adjacent_2_>::default() });
pub static mut adjacent_transform_49: std::cell::LazyCell<std_ranges_views__AdjacentTransform_2_> =
    std::cell::LazyCell::new(|| unsafe { <std_ranges_views__AdjacentTransform_2_>::default() });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_sorted_unique_t {
    __empty: u8,
}
pub static mut sorted_unique_50: std::cell::LazyCell<std_sorted_unique_t> =
    std::cell::LazyCell::new(|| unsafe { <std_sorted_unique_t>::default() });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_sorted_equivalent_t {
    __empty: u8,
}
pub unsafe fn __cpp2rust_flat_bound_51(
    keys: LvalueRef<Const<CxxVector<Vec<libc::c_char>>>>,
    key: LvalueRef<Const<Vec<libc::c_char>>>,
    compare: LvalueRef<
        Const<std_less_std_basic_string_char__std_char_traits_char___std_allocator_char___>,
    >,
) -> usize {
    let keys = (keys.as_ptr() as *const CxxVector<Vec<libc::c_char>>);
    let key = (key.as_ptr() as *const Vec<libc::c_char>);
    let compare = (compare.as_ptr()
        as *const std_less_std_basic_string_char__std_char_traits_char___std_allocator_char___);
    let mut first: usize = 0_usize;
    let mut count: usize = (*keys).size();
    'loop_: while ((count) > (0_usize)) {
        let mut half: usize = (count).wrapping_div(2_usize);
        let mut before: bool = false;
        {
            before = std_less_std_basic_string_char__std_char_traits_char___std_allocator_char___ :: operator_call ( LvalueRef::bind(&raw const ( * compare ) ) , LvalueRef ::bind ( & (*(( * keys ) ).element((( first ) . wrapping_add ( half ) ))) ) , LvalueRef ::bind ( key ) , ) ;
        }
        if before {
            first = (first).wrapping_add((half).wrapping_add(1_usize));
            count = (count).wrapping_sub((half).wrapping_add(1_usize));
        } else {
            count = half;
        }
    }
    return first;
}
pub unsafe fn __cpp2rust_flat_bound_52(
    keys: LvalueRef<Const<CxxVector<Vec<libc::c_char>>>>,
    key: LvalueRef<Const<Vec<libc::c_char>>>,
    compare: LvalueRef<
        Const<std_less_std_basic_string_char__std_char_traits_char___std_allocator_char___>,
    >,
) -> usize {
    let keys = (keys.as_ptr() as *const CxxVector<Vec<libc::c_char>>);
    let key = (key.as_ptr() as *const Vec<libc::c_char>);
    let compare = (compare.as_ptr()
        as *const std_less_std_basic_string_char__std_char_traits_char___std_allocator_char___);
    let mut first: usize = 0_usize;
    let mut count: usize = (*keys).size();
    'loop_: while ((count) > (0_usize)) {
        let mut half: usize = (count).wrapping_div(2_usize);
        let mut before: bool = false;
        {
            before = ! ( std_less_std_basic_string_char__std_char_traits_char___std_allocator_char___ :: operator_call ( LvalueRef::bind(&raw const ( * compare ) ) , LvalueRef ::bind ( key ) , LvalueRef ::bind ( & (*(( * keys ) ).element((( first ) . wrapping_add ( half ) ))) ) , ) ) ;
        }
        if before {
            first = (first).wrapping_add((half).wrapping_add(1_usize));
            count = (count).wrapping_sub((half).wrapping_add(1_usize));
        } else {
            count = half;
        }
    }
    return first;
}
pub unsafe fn __cpp2rust_flat_bound_53(
    keys: LvalueRef<Const<CxxVector<i32>>>,
    key: LvalueRef<Const<i32>>,
    compare: LvalueRef<Const<std_greater_int_>>,
) -> usize {
    let keys = (keys.as_ptr() as *const CxxVector<i32>);
    let key = (key.as_ptr() as *const i32);
    let compare = (compare.as_ptr() as *const std_greater_int_);
    let mut first: usize = 0_usize;
    let mut count: usize = (*keys).size();
    'loop_: while ((count) > (0_usize)) {
        let mut half: usize = (count).wrapping_div(2_usize);
        let mut before: bool = false;
        {
            before = !(std_greater_int_::operator_call(
                LvalueRef::bind(&raw const (*compare)),
                LvalueRef::bind(key),
                LvalueRef::bind(&(*(*keys).element(((first).wrapping_add(half))))),
            ));
        }
        if before {
            first = (first).wrapping_add((half).wrapping_add(1_usize));
            count = (count).wrapping_sub((half).wrapping_add(1_usize));
        } else {
            count = half;
        }
    }
    return first;
}
pub unsafe fn __cpp2rust_flat_bound_54(
    keys: LvalueRef<Const<CxxVector<i32>>>,
    key: LvalueRef<Const<i32>>,
    compare: LvalueRef<Const<std_greater_int_>>,
) -> usize {
    let keys = (keys.as_ptr() as *const CxxVector<i32>);
    let key = (key.as_ptr() as *const i32);
    let compare = (compare.as_ptr() as *const std_greater_int_);
    let mut first: usize = 0_usize;
    let mut count: usize = (*keys).size();
    'loop_: while ((count) > (0_usize)) {
        let mut half: usize = (count).wrapping_div(2_usize);
        let mut before: bool = false;
        {
            before = std_greater_int_::operator_call(
                LvalueRef::bind(&raw const (*compare)),
                LvalueRef::bind(&(*(*keys).element(((first).wrapping_add(half))))),
                LvalueRef::bind(key),
            );
        }
        if before {
            first = (first).wrapping_add((half).wrapping_add(1_usize));
            count = (count).wrapping_sub((half).wrapping_add(1_usize));
        } else {
            count = half;
        }
    }
    return first;
}
pub unsafe fn __cpp2rust_flat_bound_55(
    keys: LvalueRef<Const<CxxVector<i32>>>,
    key: LvalueRef<Const<i32>>,
    compare: LvalueRef<Const<std_less_int_>>,
) -> usize {
    let keys = (keys.as_ptr() as *const CxxVector<i32>);
    let key = (key.as_ptr() as *const i32);
    let compare = (compare.as_ptr() as *const std_less_int_);
    let mut first: usize = 0_usize;
    let mut count: usize = (*keys).size();
    'loop_: while ((count) > (0_usize)) {
        let mut half: usize = (count).wrapping_div(2_usize);
        let mut before: bool = false;
        {
            before = std_less_int_::operator_call(
                LvalueRef::bind(&raw const (*compare)),
                LvalueRef::bind(&(*(*keys).element(((first).wrapping_add(half))))),
                LvalueRef::bind(key),
            );
        }
        if before {
            first = (first).wrapping_add((half).wrapping_add(1_usize));
            count = (count).wrapping_sub((half).wrapping_add(1_usize));
        } else {
            count = half;
        }
    }
    return first;
}
pub unsafe fn __cpp2rust_flat_bound_56(
    keys: LvalueRef<Const<CxxVector<i32>>>,
    key: LvalueRef<Const<i32>>,
    compare: LvalueRef<Const<std_less_int_>>,
) -> usize {
    let keys = (keys.as_ptr() as *const CxxVector<i32>);
    let key = (key.as_ptr() as *const i32);
    let compare = (compare.as_ptr() as *const std_less_int_);
    let mut first: usize = 0_usize;
    let mut count: usize = (*keys).size();
    'loop_: while ((count) > (0_usize)) {
        let mut half: usize = (count).wrapping_div(2_usize);
        let mut before: bool = false;
        {
            before = !(std_less_int_::operator_call(
                LvalueRef::bind(&raw const (*compare)),
                LvalueRef::bind(key),
                LvalueRef::bind(&(*(*keys).element(((first).wrapping_add(half))))),
            ));
        }
        if before {
            first = (first).wrapping_add((half).wrapping_add(1_usize));
            count = (count).wrapping_sub((half).wrapping_add(1_usize));
        } else {
            count = half;
        }
    }
    return first;
}
pub unsafe fn __cpp2rust_flat_bound_57(
    keys: LvalueRef<Const<CxxVector<Vec<libc::c_char>>>>,
    key: LvalueRef<Const<Vec<libc::c_char>>>,
    compare: LvalueRef<Const<std_less_void_>>,
) -> usize {
    let keys = (keys.as_ptr() as *const CxxVector<Vec<libc::c_char>>);
    let key = (key.as_ptr() as *const Vec<libc::c_char>);
    let compare = (compare.as_ptr() as *const std_less_void_);
    let mut first: usize = 0_usize;
    let mut count: usize = (*keys).size();
    'loop_: while ((count) > (0_usize)) {
        let mut half: usize = (count).wrapping_div(2_usize);
        let mut before: bool = false;
        {
            before = ! ( std_less_void_ :: operator_call_1_const_class_std_basic_string_char__ref_const_class_std_basic_string_char__ref ( LvalueRef::bind(&raw const ( * compare ) ) , LvalueRef ::bind ( key ) , LvalueRef ::bind ( & (*(( * keys ) ).element((( first ) . wrapping_add ( half ) ))) ) , ) ) ;
        }
        if before {
            first = (first).wrapping_add((half).wrapping_add(1_usize));
            count = (count).wrapping_sub((half).wrapping_add(1_usize));
        } else {
            count = half;
        }
    }
    return first;
}
pub unsafe fn __cpp2rust_flat_bound_58(
    keys: LvalueRef<Const<CxxVector<Vec<libc::c_char>>>>,
    key: *const [libc::c_char; 2],
    compare: LvalueRef<Const<std_less_void_>>,
) -> usize {
    let keys = (keys.as_ptr() as *const CxxVector<Vec<libc::c_char>>);
    let compare = (compare.as_ptr() as *const std_less_void_);
    let mut first: usize = 0_usize;
    let mut count: usize = (*keys).size();
    'loop_: while ((count) > (0_usize)) {
        let mut half: usize = (count).wrapping_div(2_usize);
        let mut before: bool = false;
        {
            before = ! ( std_less_void_ :: operator_call_1_const_char__ref_arr2arr_const_class_std_basic_string_char__ref ( LvalueRef::bind(&raw const ( * compare ) ) , key , LvalueRef ::bind ( & (*(( * keys ) ).element((( first ) . wrapping_add ( half ) ))) ) , ) ) ;
        }
        if before {
            first = (first).wrapping_add((half).wrapping_add(1_usize));
            count = (count).wrapping_sub((half).wrapping_add(1_usize));
        } else {
            count = half;
        }
    }
    return first;
}
pub unsafe fn __cpp2rust_flat_bound_59(
    keys: LvalueRef<Const<CxxVector<Vec<libc::c_char>>>>,
    key: *const [libc::c_char; 2],
    compare: LvalueRef<Const<std_less_void_>>,
) -> usize {
    let keys = (keys.as_ptr() as *const CxxVector<Vec<libc::c_char>>);
    let compare = (compare.as_ptr() as *const std_less_void_);
    let mut first: usize = 0_usize;
    let mut count: usize = (*keys).size();
    'loop_: while ((count) > (0_usize)) {
        let mut half: usize = (count).wrapping_div(2_usize);
        let mut before: bool = false;
        {
            before = std_less_void_ :: operator_call_1_const_class_std_basic_string_char__ref_const_char__ref_arr2arr ( LvalueRef::bind(&raw const ( * compare ) ) , LvalueRef ::bind ( & (*(( * keys ) ).element((( first ) . wrapping_add ( half ) ))) ) , key , ) ;
        }
        if before {
            first = (first).wrapping_add((half).wrapping_add(1_usize));
            count = (count).wrapping_sub((half).wrapping_add(1_usize));
        } else {
            count = half;
        }
    }
    return first;
}
pub unsafe fn __cpp2rust_flat_bound_60(
    keys: LvalueRef<Const<CxxVector<Vec<libc::c_char>>>>,
    key: LvalueRef<Const<std_basic_string_view_char__std_char_traits_char__>>,
    compare: LvalueRef<Const<std_less_void_>>,
) -> usize {
    let keys = (keys.as_ptr() as *const CxxVector<Vec<libc::c_char>>);
    let key = (key.as_ptr() as *const std_basic_string_view_char__std_char_traits_char__);
    let compare = (compare.as_ptr() as *const std_less_void_);
    let mut first: usize = 0_usize;
    let mut count: usize = (*keys).size();
    'loop_: while ((count) > (0_usize)) {
        let mut half: usize = (count).wrapping_div(2_usize);
        let mut before: bool = false;
        {
            before = ! ( std_less_void_ :: operator_call_1_const_class_std_basic_string_view_char__ref_const_class_std_basic_string_char__ref ( LvalueRef::bind(&raw const ( * compare ) ) , LvalueRef ::bind ( key ) , LvalueRef ::bind ( & (*(( * keys ) ).element((( first ) . wrapping_add ( half ) ))) ) , ) ) ;
        }
        if before {
            first = (first).wrapping_add((half).wrapping_add(1_usize));
            count = (count).wrapping_sub((half).wrapping_add(1_usize));
        } else {
            count = half;
        }
    }
    return first;
}
pub unsafe fn __cpp2rust_flat_bound_61(
    keys: LvalueRef<Const<CxxVector<Vec<libc::c_char>>>>,
    key: LvalueRef<Const<std_basic_string_view_char__std_char_traits_char__>>,
    compare: LvalueRef<Const<std_less_void_>>,
) -> usize {
    let keys = (keys.as_ptr() as *const CxxVector<Vec<libc::c_char>>);
    let key = (key.as_ptr() as *const std_basic_string_view_char__std_char_traits_char__);
    let compare = (compare.as_ptr() as *const std_less_void_);
    let mut first: usize = 0_usize;
    let mut count: usize = (*keys).size();
    'loop_: while ((count) > (0_usize)) {
        let mut half: usize = (count).wrapping_div(2_usize);
        let mut before: bool = false;
        {
            before = std_less_void_ :: operator_call_1_const_class_std_basic_string_char__ref_const_class_std_basic_string_view_char__ref ( LvalueRef::bind(&raw const ( * compare ) ) , LvalueRef ::bind ( & (*(( * keys ) ).element((( first ) . wrapping_add ( half ) ))) ) , LvalueRef ::bind ( key ) , ) ;
        }
        if before {
            first = (first).wrapping_add((half).wrapping_add(1_usize));
            count = (count).wrapping_sub((half).wrapping_add(1_usize));
        } else {
            count = half;
        }
    }
    return first;
}
pub unsafe fn __cpp2rust_flat_order_62(
    __return: *mut CxxVector<u64>,
    keys: LvalueRef<Const<CxxVector<Vec<libc::c_char>>>>,
    compare: LvalueRef<
        Const<std_less_std_basic_string_char__std_char_traits_char___std_allocator_char___>,
    >,
) {
    let keys = (keys.as_ptr() as *const CxxVector<Vec<libc::c_char>>);
    let compare = (compare.as_ptr()
        as *const std_less_std_basic_string_char__std_char_traits_char___std_allocator_char___);
    object!(order, (CxxVector<u64>), |order| Constructor::construct(
        (order),
        ()
    ));
    {
        let mut i: usize = 0_usize;
        'loop_: while ((i) < ((*keys).size())) {
            'for_body: {
                CxxVector::push_back((&mut order).bind_lvalue(), (i as u64));
            }
            i.prefix_inc();
        }
    }
    stable_sort((& mut ((order ).begin() )).bind_parameter_object(), (& mut ((order ).end() )).bind_parameter_object(), (& mut (lambda! ( { let compare : *const std_less_std_basic_string_char__std_char_traits_char___std_allocator_char___ = compare ;
let keys : *const CxxVector<Vec<libc::c_char>> = keys ;
} , | mut a : usize , mut b : usize , | -> bool { return ( { let _a: *const Vec<libc::c_char>  = & (*(( * keys ) ).element((a ))) ; let _b: *const Vec<libc::c_char>  = & (*(( * keys ) ).element((b ))) ; std_less_std_basic_string_char__std_char_traits_char___std_allocator_char___ :: operator_call ( LvalueRef::bind(&raw const ( * compare ) ) , LvalueRef ::bind ( _a ) , LvalueRef ::bind ( _b ) , ) } ) ;
} ) )).bind_parameter_object()) ;
    {
        let mut kept: usize = 0_usize;
        {
            let mut i: usize = 0_usize;
            'loop_: while ((i) < ((order).size())) {
                'for_body: {
                    if ((kept) == (0_usize))
                        || ({
                            let _a: *const Vec<libc::c_char> = &(*match ({
                                ((*(order).element(((kept).wrapping_sub(1_usize)))) as usize)
                            },)
                            {
                                (mut __tmp_15,) => &*(*keys).element((__tmp_15)),
                            });
                            let _b: *const Vec<libc::c_char> =
                                &(*match ({ ((*(order).element((i))) as usize) },) {
                                    (mut __tmp_16,) => &*(*keys).element((__tmp_16)),
                                });
                            std_less_std_basic_string_char__std_char_traits_char___std_allocator_char___ :: operator_call ( LvalueRef::bind(&raw const ( * compare ) ) , LvalueRef ::bind ( _a ) , LvalueRef ::bind ( _b ) , )
                        })
                    {
                        (*(order).element((kept))) = (*(order).element((i)));
                        kept.prefix_inc();
                    }
                }
                i.prefix_inc();
            }
        }
        CxxVector::resize((&mut order).bind_lvalue(), (kept));
    }
    Constructor::construct((__return), ((&mut order).bind_rvalue(),));
    return;
}
pub unsafe fn __cpp2rust_flat_order_63(
    __return: *mut CxxVector<u64>,
    keys: LvalueRef<Const<CxxVector<i32>>>,
    compare: LvalueRef<Const<std_greater_int_>>,
) {
    let keys = (keys.as_ptr() as *const CxxVector<i32>);
    let compare = (compare.as_ptr() as *const std_greater_int_);
    object!(order, (CxxVector<u64>), |order| Constructor::construct(
        (order),
        ()
    ));
    {
        let mut i: usize = 0_usize;
        'loop_: while ((i) < ((*keys).size())) {
            'for_body: {
                CxxVector::push_back((&mut order).bind_lvalue(), (i as u64));
            }
            i.prefix_inc();
        }
    }
    stable_sort(
        (&mut ((order).begin())).bind_parameter_object(),
        (&mut ((order).end())).bind_parameter_object(),
        (&mut (lambda!(
            {
                let compare: *const std_greater_int_ = compare;
                let keys: *const CxxVector<i32> = keys;
            },
            |mut a: usize, mut b: usize| -> bool {
                return ({
                    let _a: *const i32 = &(*(*keys).element((a)));
                    let _b: *const i32 = &(*(*keys).element((b)));
                    std_greater_int_::operator_call(
                        LvalueRef::bind(&raw const (*compare)),
                        LvalueRef::bind(_a),
                        LvalueRef::bind(_b),
                    )
                });
            }
        )))
            .bind_parameter_object(),
    );
    {}
    Constructor::construct((__return), ((&mut order).bind_rvalue(),));
    return;
}
pub unsafe fn __cpp2rust_flat_order_64(
    __return: *mut CxxVector<u64>,
    keys: LvalueRef<Const<CxxVector<i32>>>,
    compare: LvalueRef<Const<std_less_int_>>,
) {
    let keys = (keys.as_ptr() as *const CxxVector<i32>);
    let compare = (compare.as_ptr() as *const std_less_int_);
    object!(order, (CxxVector<u64>), |order| Constructor::construct(
        (order),
        ()
    ));
    {
        let mut i: usize = 0_usize;
        'loop_: while ((i) < ((*keys).size())) {
            'for_body: {
                CxxVector::push_back((&mut order).bind_lvalue(), (i as u64));
            }
            i.prefix_inc();
        }
    }
    stable_sort(
        (&mut ((order).begin())).bind_parameter_object(),
        (&mut ((order).end())).bind_parameter_object(),
        (&mut (lambda!(
            {
                let compare: *const std_less_int_ = compare;
                let keys: *const CxxVector<i32> = keys;
            },
            |mut a: usize, mut b: usize| -> bool {
                return ({
                    let _a: *const i32 = &(*(*keys).element((a)));
                    let _b: *const i32 = &(*(*keys).element((b)));
                    std_less_int_::operator_call(
                        LvalueRef::bind(&raw const (*compare)),
                        LvalueRef::bind(_a),
                        LvalueRef::bind(_b),
                    )
                });
            }
        )))
            .bind_parameter_object(),
    );
    {
        let mut kept: usize = 0_usize;
        {
            let mut i: usize = 0_usize;
            'loop_: while ((i) < ((order).size())) {
                'for_body: {
                    if ((kept) == (0_usize))
                        || ({
                            let _a: *const i32 = &(*match ({
                                ((*(order).element(((kept).wrapping_sub(1_usize)))) as usize)
                            },)
                            {
                                (mut __tmp_17,) => &*(*keys).element((__tmp_17)),
                            });
                            let _b: *const i32 = &(*match ({ ((*(order).element((i))) as usize) },)
                            {
                                (mut __tmp_18,) => &*(*keys).element((__tmp_18)),
                            });
                            std_less_int_::operator_call(
                                LvalueRef::bind(&raw const (*compare)),
                                LvalueRef::bind(_a),
                                LvalueRef::bind(_b),
                            )
                        })
                    {
                        (*(order).element((kept))) = (*(order).element((i)));
                        kept.prefix_inc();
                    }
                }
                i.prefix_inc();
            }
        }
        CxxVector::resize((&mut order).bind_lvalue(), (kept));
    }
    Constructor::construct((__return), ((&mut order).bind_rvalue(),));
    return;
}
pub unsafe fn __cpp2rust_flat_order_65(
    __return: *mut CxxVector<u64>,
    keys: LvalueRef<Const<std_deque_int__std_allocator_int__>>,
    compare: LvalueRef<Const<std_less_int_>>,
) {
    let keys = (keys.as_ptr() as *const std_deque_int__std_allocator_int__);
    let compare = (compare.as_ptr() as *const std_less_int_);
    object!(order, (CxxVector<u64>), |order| Constructor::construct(
        (order),
        ()
    ));
    {
        let mut i: usize = 0_usize;
        'loop_: while ((i)
            < (std_deque_int__std_allocator_int__::size(LvalueRef::bind(&raw const (*keys)))))
        {
            'for_body: {
                CxxVector::push_back((&mut order).bind_lvalue(), (i as u64));
            }
            i.prefix_inc();
        }
    }
    stable_sort(
        (&mut ((order).begin())).bind_parameter_object(),
        (&mut ((order).end())).bind_parameter_object(),
        (&mut (lambda!(
            {
                let compare: *const std_less_int_ = compare;
                let keys: *const std_deque_int__std_allocator_int__ = keys;
            },
            |mut a: usize, mut b: usize| -> bool {
                return ({
                    let _a: *const i32 = &(*((std_deque_int__std_allocator_int__::operator_index_38(
                        LvalueRef::bind(&raw const (*keys)),
                        a,
                    ))
                    .as_ptr() as *const i32));
                    let _b: *const i32 = &(*((std_deque_int__std_allocator_int__::operator_index_38(
                        LvalueRef::bind(&raw const (*keys)),
                        b,
                    ))
                    .as_ptr() as *const i32));
                    std_less_int_::operator_call(
                        LvalueRef::bind(&raw const (*compare)),
                        LvalueRef::bind(_a),
                        LvalueRef::bind(_b),
                    )
                });
            }
        )))
            .bind_parameter_object(),
    );
    {
        let mut kept: usize = 0_usize;
        {
            let mut i: usize = 0_usize;
            'loop_: while ((i) < ((order).size())) {
                'for_body: {
                    if ((kept) == (0_usize))
                        || ({
                            let _a: *const i32 =
                                &(*((std_deque_int__std_allocator_int__::operator_index_38(
                                    LvalueRef::bind(&raw const (*keys)),
                                    ((*(order).element(((kept).wrapping_sub(1_usize)))) as usize),
                                ))
                                .as_ptr() as *const i32));
                            let _b: *const i32 =
                                &(*((std_deque_int__std_allocator_int__::operator_index_38(
                                    LvalueRef::bind(&raw const (*keys)),
                                    ((*(order).element((i))) as usize),
                                ))
                                .as_ptr() as *const i32));
                            std_less_int_::operator_call(
                                LvalueRef::bind(&raw const (*compare)),
                                LvalueRef::bind(_a),
                                LvalueRef::bind(_b),
                            )
                        })
                    {
                        (*(order).element((kept))) = (*(order).element((i)));
                        kept.prefix_inc();
                    }
                }
                i.prefix_inc();
            }
        }
        CxxVector::resize((&mut order).bind_lvalue(), (kept));
    }
    Constructor::construct((__return), ((&mut order).bind_rvalue(),));
    return;
}
pub unsafe fn __cpp2rust_flat_order_66(
    __return: *mut CxxVector<u64>,
    keys: LvalueRef<Const<CxxVector<Vec<libc::c_char>>>>,
    compare: LvalueRef<Const<std_less_void_>>,
) {
    let keys = (keys.as_ptr() as *const CxxVector<Vec<libc::c_char>>);
    let compare = (compare.as_ptr() as *const std_less_void_);
    object!(order, (CxxVector<u64>), |order| Constructor::construct(
        (order),
        ()
    ));
    {
        let mut i: usize = 0_usize;
        'loop_: while ((i) < ((*keys).size())) {
            'for_body: {
                CxxVector::push_back((&mut order).bind_lvalue(), (i as u64));
            }
            i.prefix_inc();
        }
    }
    stable_sort((& mut ((order ).begin() )).bind_parameter_object(), (& mut ((order ).end() )).bind_parameter_object(), (& mut (lambda! ( { let compare : *const std_less_void_ = compare ;
let keys : *const CxxVector<Vec<libc::c_char>> = keys ;
} , | mut a : usize , mut b : usize , | -> bool { return ( ( { let _a: *const Vec<libc::c_char>  = & (*(( * keys ) ).element((a ))) ; let _b: *const Vec<libc::c_char>  = & (*(( * keys ) ).element((b ))) ; std_less_void_ :: operator_call_1_const_class_std_basic_string_char__ref_const_class_std_basic_string_char__ref ( LvalueRef::bind(&raw const ( * compare ) ) , LvalueRef ::bind ( _a ) , LvalueRef ::bind ( _b ) , ) } ) as bool ) ;
} ) )).bind_parameter_object()) ;
    {}
    Constructor::construct((__return), ((&mut order).bind_rvalue(),));
    return;
}
pub unsafe fn __cpp2rust_flat_permute_67(
    values: LvalueRef<CxxVector<Vec<libc::c_char>>>,
    order: LvalueRef<Const<CxxVector<u64>>>,
) {
    let values = (values.as_ptr() as *mut CxxVector<Vec<libc::c_char>>);
    let order = (order.as_ptr() as *const CxxVector<u64>);
    let mut changes: bool = (((*order).size()) != ((*values).size()));
    {
        let mut i: usize = 0_usize;
        'loop_: while (!(changes)) && ((i) < ((*order).size())) {
            'for_body: {
                changes = (((*(*order).element((i))) as usize) != (i));
            }
            i.prefix_inc();
        }
    }
    if !(changes) {
        return;
    }
    object!(sorted, (CxxVector<Vec<libc::c_char>>), |sorted| {
        Constructor::construct((sorted), ())
    });
    throwing_vector_reserve_68(LvalueRef::bind(&mut sorted), (*order).size());
    {
        let mut __begin2: RandomAccessIterator<u64> = (*order).begin();
        let mut __end2: RandomAccessIterator<u64> = (*order).end();
        'loop_: for _ in Iterator::new(
            (&mut __begin2).bind_lvalue(),
            (&mut __end2).bind_lvalue_const(),
        ) {
            let mut i: usize = ((*((Indirection::indirection((&mut __begin2).bind_lvalue_const()))
                .as_ptr() as *const u64)) as usize);
            CxxVector::push_back(
                (&mut sorted).bind_lvalue(),
                (&mut *(*values).element((i))).bind_rvalue(),
            );
        }
    }
    CxxVector::clear((values).bind_lvalue());
    {
        let mut __begin0: RandomAccessIterator<Vec<libc::c_char>> = (sorted).begin();
        let mut __end0: RandomAccessIterator<Vec<libc::c_char>> = (sorted).end();
        'loop_: for _ in Iterator::new(
            (&mut __begin0).bind_lvalue(),
            (&mut __end0).bind_lvalue_const(),
        ) {
            let value: *mut Vec<libc::c_char> =
                &mut (*((Indirection::indirection((&mut __begin0).bind_lvalue_const())).as_ptr()
                    as *mut Vec<libc::c_char>));
            {
                temporary!(__tmp_19: RandomAccessIterator<Vec<libc::c_char>> = ZeroInitialization::zero_init());
                CxxVector::insert(
                    (values).bind_lvalue(),
                    (temporary!(
                        __tmp_19,
                        Constructor::construct(
                            (&raw mut __tmp_19),
                            ((&mut ((*values).end())).bind_lvalue_const(),)
                        )
                    ))
                    .bind_parameter_object(),
                    (value).bind_rvalue(),
                )
            };
        }
    }
}
pub unsafe fn __cpp2rust_flat_permute_69(
    values: LvalueRef<CxxVector<i32>>,
    order: LvalueRef<Const<CxxVector<u64>>>,
) {
    let values = (values.as_ptr() as *mut CxxVector<i32>);
    let order = (order.as_ptr() as *const CxxVector<u64>);
    let mut changes: bool = (((*order).size()) != ((*values).size()));
    {
        let mut i: usize = 0_usize;
        'loop_: while (!(changes)) && ((i) < ((*order).size())) {
            'for_body: {
                changes = (((*(*order).element((i))) as usize) != (i));
            }
            i.prefix_inc();
        }
    }
    if !(changes) {
        return;
    }
    object!(sorted, (CxxVector<i32>), |sorted| Constructor::construct(
        (sorted),
        ()
    ));
    throwing_vector_reserve_70(LvalueRef::bind(&mut sorted), (*order).size());
    {
        let mut __begin2: RandomAccessIterator<u64> = (*order).begin();
        let mut __end2: RandomAccessIterator<u64> = (*order).end();
        'loop_: for _ in Iterator::new(
            (&mut __begin2).bind_lvalue(),
            (&mut __end2).bind_lvalue_const(),
        ) {
            let mut i: usize = ((*((Indirection::indirection((&mut __begin2).bind_lvalue_const()))
                .as_ptr() as *const u64)) as usize);
            CxxVector::push_back((&mut sorted).bind_lvalue(), (*(*values).element((i))));
        }
    }
    CxxVector::clear((values).bind_lvalue());
    {
        let mut __begin0: RandomAccessIterator<i32> = (sorted).begin();
        let mut __end0: RandomAccessIterator<i32> = (sorted).end();
        'loop_: for _ in Iterator::new(
            (&mut __begin0).bind_lvalue(),
            (&mut __end0).bind_lvalue_const(),
        ) {
            let value: *mut i32 =
                &mut (*((Indirection::indirection((&mut __begin0).bind_lvalue_const())).as_ptr()
                    as *mut i32));
            {
                temporary!(__tmp_20: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
                CxxVector::insert(
                    (values).bind_lvalue(),
                    (temporary!(
                        __tmp_20,
                        Constructor::construct(
                            (&raw mut __tmp_20),
                            ((&mut ((*values).end())).bind_lvalue_const(),)
                        )
                    ))
                    .bind_parameter_object(),
                    (*value),
                )
            };
        }
    }
}
pub unsafe fn __cpp2rust_flat_permute_71(
    values: LvalueRef<CxxVector<libc::c_char>>,
    order: LvalueRef<Const<CxxVector<u64>>>,
) {
    let values = (values.as_ptr() as *mut CxxVector<libc::c_char>);
    let order = (order.as_ptr() as *const CxxVector<u64>);
    let mut changes: bool = (((*order).size()) != ((*values).size()));
    {
        let mut i: usize = 0_usize;
        'loop_: while (!(changes)) && ((i) < ((*order).size())) {
            'for_body: {
                changes = (((*(*order).element((i))) as usize) != (i));
            }
            i.prefix_inc();
        }
    }
    if !(changes) {
        return;
    }
    object!(sorted, (CxxVector<libc::c_char>), |sorted| {
        Constructor::construct((sorted), ())
    });
    throwing_vector_reserve_72(LvalueRef::bind(&mut sorted), (*order).size());
    {
        let mut __begin2: RandomAccessIterator<u64> = (*order).begin();
        let mut __end2: RandomAccessIterator<u64> = (*order).end();
        'loop_: for _ in Iterator::new(
            (&mut __begin2).bind_lvalue(),
            (&mut __end2).bind_lvalue_const(),
        ) {
            let mut i: usize = ((*((Indirection::indirection((&mut __begin2).bind_lvalue_const()))
                .as_ptr() as *const u64)) as usize);
            CxxVector::push_back((&mut sorted).bind_lvalue(), (*(*values).element((i))));
        }
    }
    CxxVector::clear((values).bind_lvalue());
    {
        let mut __begin0: RandomAccessIterator<libc::c_char> = (sorted).begin();
        let mut __end0: RandomAccessIterator<libc::c_char> = (sorted).end();
        'loop_: for _ in Iterator::new(
            (&mut __begin0).bind_lvalue(),
            (&mut __end0).bind_lvalue_const(),
        ) {
            let value: *mut libc::c_char =
                &mut (*((Indirection::indirection((&mut __begin0).bind_lvalue_const())).as_ptr()
                    as *mut libc::c_char));
            {
                temporary!(__tmp_21: RandomAccessIterator<libc::c_char> = ZeroInitialization::zero_init());
                CxxVector::insert(
                    (values).bind_lvalue(),
                    (temporary!(
                        __tmp_21,
                        Constructor::construct(
                            (&raw mut __tmp_21),
                            ((&mut ((*values).end())).bind_lvalue_const(),)
                        )
                    ))
                    .bind_parameter_object(),
                    (*value),
                )
            };
        }
    }
}
pub unsafe fn __cpp2rust_flat_permute_73(
    values: LvalueRef<std_deque_int__std_allocator_int__>,
    order: LvalueRef<Const<CxxVector<u64>>>,
) {
    let values = (values.as_ptr() as *mut std_deque_int__std_allocator_int__);
    let order = (order.as_ptr() as *const CxxVector<u64>);
    let mut changes: bool = (((*order).size())
        != (std_deque_int__std_allocator_int__::size(LvalueRef::bind(&raw const (*values)))));
    {
        let mut i: usize = 0_usize;
        'loop_: while (!(changes)) && ((i) < ((*order).size())) {
            'for_body: {
                changes = (((*(*order).element((i))) as usize) != (i));
            }
            i.prefix_inc();
        }
    }
    if !(changes) {
        return;
    }
    object!(sorted, (CxxVector<i32>), |sorted| Constructor::construct(
        (sorted),
        ()
    ));
    throwing_vector_reserve_70(LvalueRef::bind(&mut sorted), (*order).size());
    {
        let mut __begin2: RandomAccessIterator<u64> = (*order).begin();
        let mut __end2: RandomAccessIterator<u64> = (*order).end();
        'loop_: for _ in Iterator::new(
            (&mut __begin2).bind_lvalue(),
            (&mut __end2).bind_lvalue_const(),
        ) {
            let mut i: usize = ((*((Indirection::indirection((&mut __begin2).bind_lvalue_const()))
                .as_ptr() as *const u64)) as usize);
            CxxVector::push_back(
                (&mut sorted).bind_lvalue(),
                (*((std_deque_int__std_allocator_int__::operator_index_37(
                    LvalueRef::bind(&raw mut (*values)),
                    i,
                ))
                .as_ptr() as *mut i32)),
            );
        }
    }
    std_deque_int__std_allocator_int__::clear(LvalueRef::bind(&raw mut (*values)));
    {
        let mut __begin0: RandomAccessIterator<i32> = (sorted).begin();
        let mut __end0: RandomAccessIterator<i32> = (sorted).end();
        'loop_: for _ in Iterator::new(
            (&mut __begin0).bind_lvalue(),
            (&mut __end0).bind_lvalue_const(),
        ) {
            let value: *mut i32 =
                &mut (*((Indirection::indirection((&mut __begin0).bind_lvalue_const())).as_ptr()
                    as *mut i32));
            {
                temporary!(__tmp_22: std___cpp2rust_deque_iterator_int__false_ = ZeroInitialization::zero_init());
                ({
                    let _position: std___cpp2rust_deque_iterator_int__true_ = {
                        let mut __v: std___cpp2rust_deque_iterator_int__true_ =
                            ZeroInitialization::zero_init();
                        std___cpp2rust_deque_iterator_int__true_::constructor_3_1(
                            &raw mut __v,
                            LvalueRef::bind(temporary!(
                                __tmp_22 = std_deque_int__std_allocator_int__::end_22(
                                    LvalueRef::bind(&raw mut (*values)),
                                )
                            )),
                        );
                        __v
                    };
                    std_deque_int__std_allocator_int__::insert_55(
                        LvalueRef::bind(&raw mut (*values)),
                        _position,
                        RvalueRef::bind(value),
                    )
                })
            };
        }
    }
}
pub unsafe fn __cpp2rust_flat_permute_74(
    values: LvalueRef<std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ >,
    order: LvalueRef<Const<CxxVector<u64>>>,
) {
    let values = (values.as_ptr() as *mut std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ );
    let order = (order.as_ptr() as *const CxxVector<u64>);
    let mut changes : bool = ( ( (( * order ) ).size() ) != ( std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::size ( LvalueRef::bind(&raw const ( * values ) ) , ) ) ) ;
    {
        let mut i: usize = 0_usize;
        'loop_: while (!(changes)) && ((i) < ((*order).size())) {
            'for_body: {
                changes = (((*(*order).element((i))) as usize) != (i));
            }
            i.prefix_inc();
        }
    }
    if !(changes) {
        return;
    }
    object!(sorted, (CxxVector<Vec<libc::c_char>>), |sorted| {
        Constructor::construct((sorted), ())
    });
    throwing_vector_reserve_68(LvalueRef::bind(&mut sorted), (*order).size());
    {
        let mut __begin2: RandomAccessIterator<u64> = (*order).begin();
        let mut __end2: RandomAccessIterator<u64> = (*order).end();
        'loop_: for _ in Iterator::new(
            (&mut __begin2).bind_lvalue(),
            (&mut __end2).bind_lvalue_const(),
        ) {
            let mut i: usize = ((*((Indirection::indirection((&mut __begin2).bind_lvalue_const()))
                .as_ptr() as *const u64)) as usize);
            CxxVector::push_back((& mut sorted ).bind_lvalue(), (((std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ :: operator_index_37 ( LvalueRef::bind(&raw mut ( * values ) ) , i , ) ).as_ptr() as *mut Vec<libc::c_char> ) ).bind_rvalue()) ;
        }
    }
    std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::clear ( LvalueRef::bind(&raw mut ( * values ) ) , ) ;
    {
        let mut __begin0: RandomAccessIterator<Vec<libc::c_char>> = (sorted).begin();
        let mut __end0: RandomAccessIterator<Vec<libc::c_char>> = (sorted).end();
        'loop_: for _ in Iterator::new(
            (&mut __begin0).bind_lvalue(),
            (&mut __end0).bind_lvalue_const(),
        ) {
            let value: *mut Vec<libc::c_char> =
                &mut (*((Indirection::indirection((&mut __begin0).bind_lvalue_const())).as_ptr()
                    as *mut Vec<libc::c_char>));
            {
                temporary!(__tmp_23: std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_ = ZeroInitialization::zero_init());
                ({
                    let _position: std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_  = { let mut __v: std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_  = ZeroInitialization::zero_init(); std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_::constructor_3_1(&raw mut __v, LvalueRef::bind(temporary!(__tmp_23 = std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::end_22 ( LvalueRef::bind(&raw mut ( * values ) ) , ) ) )) ;
__v } ;
                    std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::insert_55 ( LvalueRef::bind(&raw mut ( * values ) ) , _position , RvalueRef ::bind ( value ) , )
                })
            };
        }
    }
}pub unsafe fn operator_add_75 ( mut it : std___cpp2rust_flat_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____int____gnu_cxx___normal_iterator_const_std_basic_string_char__std_char_traits_char___std_allocator_char___ptr__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_________gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____ , mut n : isize , ) -> std___cpp2rust_flat_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____int____gnu_cxx___normal_iterator_const_std_basic_string_char__std_char_traits_char___std_allocator_char___ptr__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_________gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____{
    std___cpp2rust_flat_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____int____gnu_cxx___normal_iterator_const_std_basic_string_char__std_char_traits_char___std_allocator_char___ptr__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_________gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____ :: operator_add_assign ( LvalueRef::bind(&raw mut it ) , n , ) ;
    return it.clone();
}
pub unsafe fn operator_eq_76(
    a: LvalueRef<Const<std___cpp2rust_flat_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____int____gnu_cxx___normal_iterator_const_std_basic_string_char__std_char_traits_char___std_allocator_char___ptr__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_________gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____ >>,
    b: LvalueRef<Const<std___cpp2rust_flat_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____int____gnu_cxx___normal_iterator_const_std_basic_string_char__std_char_traits_char___std_allocator_char___ptr__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_________gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____ >>,
) -> bool {
    let a = (a.as_ptr() as *const std___cpp2rust_flat_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____int____gnu_cxx___normal_iterator_const_std_basic_string_char__std_char_traits_char___std_allocator_char___ptr__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_________gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____ );
    let b = (b.as_ptr() as *const std___cpp2rust_flat_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____int____gnu_cxx___normal_iterator_const_std_basic_string_char__std_char_traits_char___std_allocator_char___ptr__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_________gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____ );
    return Cpp17EqualityComparable::is_equal(
        (&(*a).key_).bind_lvalue_const(),
        (&(*b).key_).bind_lvalue_const(),
    );
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_flat_iterator_std_basic_string_char___int____gnu_cxx___normal_iterator_const_std_basic_string_char__ptr__std_vector_std_basic_string_char_______gnu_cxx___normal_iterator_int_ptr__std_vector_int____pointer
{
    pub value: (LvalueRef<Const<Vec<libc::c_char>>>, LvalueRef<i32>),
}
impl std___cpp2rust_flat_iterator_std_basic_string_char___int____gnu_cxx___normal_iterator_const_std_basic_string_char__ptr__std_vector_std_basic_string_char_______gnu_cxx___normal_iterator_int_ptr__std_vector_int____pointer { pub unsafe fn operator_arrow ( this: LvalueRef<Self> , ) -> *mut (LvalueRef<Const<Vec<libc::c_char> >>, LvalueRef<i32 >) { let this = (this.as_ptr() as *mut std___cpp2rust_flat_iterator_std_basic_string_char___int____gnu_cxx___normal_iterator_const_std_basic_string_char__ptr__std_vector_std_basic_string_char_______gnu_cxx___normal_iterator_int_ptr__std_vector_int____pointer ); return (& mut ( * this ) . value ) ;
} }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_flat_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____int____gnu_cxx___normal_iterator_const_std_basic_string_char__std_char_traits_char___std_allocator_char___ptr__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_________gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____
{
    pub key_: RandomAccessIterator<Vec<libc::c_char>>,
    pub mapped_: RandomAccessIterator<i32>,
}
impl std___cpp2rust_flat_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____int____gnu_cxx___normal_iterator_const_std_basic_string_char__std_char_traits_char___std_allocator_char___ptr__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_________gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____ { pub unsafe fn constructor_2(this: *mut Self, key: ParameterObject<RandomAccessIterator<Vec<libc::c_char>> >, mapped: ParameterObject<RandomAccessIterator<i32> >, ) { let key = (key.as_ptr() as *mut RandomAccessIterator<Vec<libc::c_char>> ); let mapped = (mapped.as_ptr() as *mut RandomAccessIterator<i32> ); Constructor::construct((&raw mut (*this).key_), ((key ).bind_lvalue_const(),)) ;
Constructor::construct((&raw mut (*this).mapped_), ((mapped ).bind_lvalue_const(),)) ;
} pub unsafe fn operator_deref ( this: LvalueRef<Const<Self>> , __return: *mut (LvalueRef<Const<Vec<libc::c_char> >>, LvalueRef<i32 >) , ) { let this = (this.as_ptr() as *const std___cpp2rust_flat_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____int____gnu_cxx___normal_iterator_const_std_basic_string_char__std_char_traits_char___std_allocator_char___ptr__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_________gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____ ); __return .write ( ((((Indirection::indirection((& ( * this ) . key_ ).bind_lvalue_const())).as_ptr() as *const Vec<libc::c_char> ) ).bind_lvalue_const(), (((Indirection::indirection((& ( * this ) . mapped_ ).bind_lvalue_const())).as_ptr() as *mut i32 ) ).bind_lvalue()) ) ;
return ;
;
} pub unsafe fn operator_arrow ( this: LvalueRef<Const<Self>> , ) -> std___cpp2rust_flat_iterator_std_basic_string_char___int____gnu_cxx___normal_iterator_const_std_basic_string_char__ptr__std_vector_std_basic_string_char_______gnu_cxx___normal_iterator_int_ptr__std_vector_int____pointer { let this = (this.as_ptr() as *const std___cpp2rust_flat_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____int____gnu_cxx___normal_iterator_const_std_basic_string_char__std_char_traits_char___std_allocator_char___ptr__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_________gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____ ); return { let mut __v: std___cpp2rust_flat_iterator_std_basic_string_char___int____gnu_cxx___normal_iterator_const_std_basic_string_char__ptr__std_vector_std_basic_string_char_______gnu_cxx___normal_iterator_int_ptr__std_vector_int____pointer  = ZeroInitialization::zero_init(); { std___cpp2rust_flat_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____int____gnu_cxx___normal_iterator_const_std_basic_string_char__std_char_traits_char___std_allocator_char___ptr__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_________gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____ :: operator_deref ( LvalueRef::bind(&raw const ( * this ) ) , &raw mut (*&raw mut __v).value , ) ;
} ;
__v } ;
} pub unsafe fn operator_inc_7 ( this: LvalueRef<Self> , ) -> LvalueRef<std___cpp2rust_flat_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____int____gnu_cxx___normal_iterator_const_std_basic_string_char__std_char_traits_char___std_allocator_char___ptr__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_________gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____ > { let this = (this.as_ptr() as *mut std___cpp2rust_flat_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____int____gnu_cxx___normal_iterator_const_std_basic_string_char__std_char_traits_char___std_allocator_char___ptr__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_________gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____ ); PrefixIncrement::prefix_increment((& mut ( * this ) . key_ ).bind_lvalue()).as_ptr() ;
PrefixIncrement::prefix_increment((& mut ( * this ) . mapped_ ).bind_lvalue()).as_ptr() ;
return LvalueRef ::bind ( & mut ( * this ) ) ;
} pub unsafe fn operator_add_assign ( this: LvalueRef<Self> , mut n : isize , ) -> LvalueRef<std___cpp2rust_flat_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____int____gnu_cxx___normal_iterator_const_std_basic_string_char__std_char_traits_char___std_allocator_char___ptr__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_________gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____ > { let this = (this.as_ptr() as *mut std___cpp2rust_flat_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____int____gnu_cxx___normal_iterator_const_std_basic_string_char__std_char_traits_char___std_allocator_char___ptr__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_________gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____ ); AdditionAssignment::addition_assignment((& mut ( * this ) . key_ ).bind_lvalue(), (&(n )).bind_lvalue_const()).as_ptr() ;
AdditionAssignment::addition_assignment((& mut ( * this ) . mapped_ ).bind_lvalue(), (&(n )).bind_lvalue_const()).as_ptr() ;
return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
impl IteratorTraits for std___cpp2rust_flat_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____int____gnu_cxx___normal_iterator_const_std_basic_string_char__std_char_traits_char___std_allocator_char___ptr__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_________gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____ { type DifferenceType = isize ; type ValueType = (Vec<libc::c_char>, i32) ; type Pointer = std___cpp2rust_flat_iterator_std_basic_string_char___int____gnu_cxx___normal_iterator_const_std_basic_string_char__ptr__std_vector_std_basic_string_char_______gnu_cxx___normal_iterator_int_ptr__std_vector_int____pointer ; type Reference = (LvalueRef<Const<Vec<libc::c_char> >>, LvalueRef<i32 >) ; type IteratorCategory = InputIteratorTag ; }
pub unsafe fn operator_eq_77(
    a: LvalueRef<Const<std___cpp2rust_flat_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____const_int____gnu_cxx___normal_iterator_const_std_basic_string_char__std_char_traits_char___std_allocator_char___ptr__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_________gnu_cxx___normal_iterator_const_int_ptr__std_vector_int__std_allocator_int____ >>,
    b: LvalueRef<Const<std___cpp2rust_flat_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____const_int____gnu_cxx___normal_iterator_const_std_basic_string_char__std_char_traits_char___std_allocator_char___ptr__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_________gnu_cxx___normal_iterator_const_int_ptr__std_vector_int__std_allocator_int____ >>,
) -> bool {
    let a = (a.as_ptr() as *const std___cpp2rust_flat_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____const_int____gnu_cxx___normal_iterator_const_std_basic_string_char__std_char_traits_char___std_allocator_char___ptr__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_________gnu_cxx___normal_iterator_const_int_ptr__std_vector_int__std_allocator_int____ );
    let b = (b.as_ptr() as *const std___cpp2rust_flat_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____const_int____gnu_cxx___normal_iterator_const_std_basic_string_char__std_char_traits_char___std_allocator_char___ptr__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_________gnu_cxx___normal_iterator_const_int_ptr__std_vector_int__std_allocator_int____ );
    return Cpp17EqualityComparable::is_equal(
        (&(*a).key_).bind_lvalue_const(),
        (&(*b).key_).bind_lvalue_const(),
    );
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_flat_iterator_std_basic_string_char___const_int____gnu_cxx___normal_iterator_const_std_basic_string_char__ptr__std_vector_std_basic_string_char_______gnu_cxx___normal_iterator_const_int_ptr__std_vector_int____pointer
{
    pub value: (LvalueRef<Const<Vec<libc::c_char>>>, LvalueRef<Const<i32>>),
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_flat_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____const_int____gnu_cxx___normal_iterator_const_std_basic_string_char__std_char_traits_char___std_allocator_char___ptr__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_________gnu_cxx___normal_iterator_const_int_ptr__std_vector_int__std_allocator_int____
{
    pub key_: RandomAccessIterator<Vec<libc::c_char>>,
    pub mapped_: RandomAccessIterator<i32>,
}
impl std___cpp2rust_flat_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____const_int____gnu_cxx___normal_iterator_const_std_basic_string_char__std_char_traits_char___std_allocator_char___ptr__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_________gnu_cxx___normal_iterator_const_int_ptr__std_vector_int__std_allocator_int____ { pub unsafe fn constructor_2(this: *mut Self, key: ParameterObject<RandomAccessIterator<Vec<libc::c_char>> >, mapped: ParameterObject<RandomAccessIterator<i32> >, ) { let key = (key.as_ptr() as *mut RandomAccessIterator<Vec<libc::c_char>> ); let mapped = (mapped.as_ptr() as *mut RandomAccessIterator<i32> ); Constructor::construct((&raw mut (*this).key_), ((key ).bind_lvalue_const(),)) ;
Constructor::construct((&raw mut (*this).mapped_), ((mapped ).bind_lvalue_const(),)) ;
} pub unsafe fn operator_deref ( this: LvalueRef<Const<Self>> , __return: *mut (LvalueRef<Const<Vec<libc::c_char> >>, LvalueRef<Const<i32 >>) , ) { let this = (this.as_ptr() as *const std___cpp2rust_flat_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____const_int____gnu_cxx___normal_iterator_const_std_basic_string_char__std_char_traits_char___std_allocator_char___ptr__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_________gnu_cxx___normal_iterator_const_int_ptr__std_vector_int__std_allocator_int____ ); __return .write ( ((((Indirection::indirection((& ( * this ) . key_ ).bind_lvalue_const())).as_ptr() as *const Vec<libc::c_char> ) ).bind_lvalue_const(), (((Indirection::indirection((& ( * this ) . mapped_ ).bind_lvalue_const())).as_ptr() as *const i32 ) ).bind_lvalue_const()) ) ;
return ;
;
} pub unsafe fn operator_inc_7 ( this: LvalueRef<Self> , ) -> LvalueRef<std___cpp2rust_flat_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____const_int____gnu_cxx___normal_iterator_const_std_basic_string_char__std_char_traits_char___std_allocator_char___ptr__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_________gnu_cxx___normal_iterator_const_int_ptr__std_vector_int__std_allocator_int____ > { let this = (this.as_ptr() as *mut std___cpp2rust_flat_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____const_int____gnu_cxx___normal_iterator_const_std_basic_string_char__std_char_traits_char___std_allocator_char___ptr__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_________gnu_cxx___normal_iterator_const_int_ptr__std_vector_int__std_allocator_int____ ); PrefixIncrement::prefix_increment((& mut ( * this ) . key_ ).bind_lvalue()).as_ptr() ;
PrefixIncrement::prefix_increment((& mut ( * this ) . mapped_ ).bind_lvalue()).as_ptr() ;
return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
impl IteratorTraits for std___cpp2rust_flat_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____const_int____gnu_cxx___normal_iterator_const_std_basic_string_char__std_char_traits_char___std_allocator_char___ptr__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_________gnu_cxx___normal_iterator_const_int_ptr__std_vector_int__std_allocator_int____ { type DifferenceType = isize ; type ValueType = (Vec<libc::c_char>, i32) ; type Pointer = std___cpp2rust_flat_iterator_std_basic_string_char___const_int____gnu_cxx___normal_iterator_const_std_basic_string_char__ptr__std_vector_std_basic_string_char_______gnu_cxx___normal_iterator_const_int_ptr__std_vector_int____pointer ; type Reference = (LvalueRef<Const<Vec<libc::c_char> >>, LvalueRef<Const<i32 >>) ; type IteratorCategory = InputIteratorTag ; }pub unsafe fn operator_add_78 ( mut it : std___cpp2rust_flat_iterator_int__char____gnu_cxx___normal_iterator_const_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_char_ptr__std_vector_char__std_allocator_char____ , mut n : isize , ) -> std___cpp2rust_flat_iterator_int__char____gnu_cxx___normal_iterator_const_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_char_ptr__std_vector_char__std_allocator_char____{
    std___cpp2rust_flat_iterator_int__char____gnu_cxx___normal_iterator_const_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_char_ptr__std_vector_char__std_allocator_char____ :: operator_add_assign ( LvalueRef::bind(&raw mut it ) , n , ) ;
    return it.clone();
}
pub unsafe fn operator_sub_79(
    a: LvalueRef<Const<std___cpp2rust_flat_iterator_int__char____gnu_cxx___normal_iterator_const_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_char_ptr__std_vector_char__std_allocator_char____ >>,
    b: LvalueRef<Const<std___cpp2rust_flat_iterator_int__char____gnu_cxx___normal_iterator_const_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_char_ptr__std_vector_char__std_allocator_char____ >>,
) -> isize {
    let a = (a.as_ptr() as *const std___cpp2rust_flat_iterator_int__char____gnu_cxx___normal_iterator_const_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_char_ptr__std_vector_char__std_allocator_char____ );
    let b = (b.as_ptr() as *const std___cpp2rust_flat_iterator_int__char____gnu_cxx___normal_iterator_const_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_char_ptr__std_vector_char__std_allocator_char____ );
    return {
        let mut __r: isize = 0;
        Subtraction::subtraction(
            &raw mut __r,
            (&(*a).key_).bind_lvalue_const(),
            (&(*b).key_).bind_lvalue_const(),
        );
        __r
    };
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_flat_iterator_int__char____gnu_cxx___normal_iterator_const_int_ptr__std_vector_int______gnu_cxx___normal_iterator_char_ptr__std_vector_char____pointer
{
    pub value: (LvalueRef<Const<i32>>, LvalueRef<libc::c_char>),
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_flat_iterator_int__char____gnu_cxx___normal_iterator_const_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_char_ptr__std_vector_char__std_allocator_char____
{
    pub key_: RandomAccessIterator<i32>,
    pub mapped_: RandomAccessIterator<libc::c_char>,
}
impl std___cpp2rust_flat_iterator_int__char____gnu_cxx___normal_iterator_const_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_char_ptr__std_vector_char__std_allocator_char____ { pub unsafe fn constructor_2(this: *mut Self, key: ParameterObject<RandomAccessIterator<i32> >, mapped: ParameterObject<RandomAccessIterator<libc::c_char> >, ) { let key = (key.as_ptr() as *mut RandomAccessIterator<i32> ); let mapped = (mapped.as_ptr() as *mut RandomAccessIterator<libc::c_char> ); Constructor::construct((&raw mut (*this).key_), ((key ).bind_lvalue_const(),)) ;
Constructor::construct((&raw mut (*this).mapped_), ((mapped ).bind_lvalue_const(),)) ;
} pub unsafe fn operator_add_assign ( this: LvalueRef<Self> , mut n : isize , ) -> LvalueRef<std___cpp2rust_flat_iterator_int__char____gnu_cxx___normal_iterator_const_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_char_ptr__std_vector_char__std_allocator_char____ > { let this = (this.as_ptr() as *mut std___cpp2rust_flat_iterator_int__char____gnu_cxx___normal_iterator_const_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_char_ptr__std_vector_char__std_allocator_char____ ); AdditionAssignment::addition_assignment((& mut ( * this ) . key_ ).bind_lvalue(), (&(n )).bind_lvalue_const()).as_ptr() ;
AdditionAssignment::addition_assignment((& mut ( * this ) . mapped_ ).bind_lvalue(), (&(n )).bind_lvalue_const()).as_ptr() ;
return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
impl IteratorTraits for std___cpp2rust_flat_iterator_int__char____gnu_cxx___normal_iterator_const_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_char_ptr__std_vector_char__std_allocator_char____ { type DifferenceType = isize ; type ValueType = (i32, libc::c_char) ; type Pointer = std___cpp2rust_flat_iterator_int__char____gnu_cxx___normal_iterator_const_int_ptr__std_vector_int______gnu_cxx___normal_iterator_char_ptr__std_vector_char____pointer ; type Reference = (LvalueRef<Const<i32 >>, LvalueRef<libc::c_char >) ; type IteratorCategory = InputIteratorTag ; }
pub unsafe fn operator_eq_80(
    a: LvalueRef<Const<std___cpp2rust_flat_iterator_int__const_char____gnu_cxx___normal_iterator_const_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_const_char_ptr__std_vector_char__std_allocator_char____ >>,
    b: LvalueRef<Const<std___cpp2rust_flat_iterator_int__const_char____gnu_cxx___normal_iterator_const_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_const_char_ptr__std_vector_char__std_allocator_char____ >>,
) -> bool {
    let a = (a.as_ptr() as *const std___cpp2rust_flat_iterator_int__const_char____gnu_cxx___normal_iterator_const_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_const_char_ptr__std_vector_char__std_allocator_char____ );
    let b = (b.as_ptr() as *const std___cpp2rust_flat_iterator_int__const_char____gnu_cxx___normal_iterator_const_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_const_char_ptr__std_vector_char__std_allocator_char____ );
    return Cpp17EqualityComparable::is_equal(
        (&(*a).key_).bind_lvalue_const(),
        (&(*b).key_).bind_lvalue_const(),
    );
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_flat_iterator_int__const_char____gnu_cxx___normal_iterator_const_int_ptr__std_vector_int______gnu_cxx___normal_iterator_const_char_ptr__std_vector_char____pointer
{
    pub value: (LvalueRef<Const<i32>>, LvalueRef<Const<libc::c_char>>),
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_flat_iterator_int__const_char____gnu_cxx___normal_iterator_const_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_const_char_ptr__std_vector_char__std_allocator_char____
{
    pub key_: RandomAccessIterator<i32>,
    pub mapped_: RandomAccessIterator<libc::c_char>,
}
impl std___cpp2rust_flat_iterator_int__const_char____gnu_cxx___normal_iterator_const_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_const_char_ptr__std_vector_char__std_allocator_char____ { pub unsafe fn constructor_2(this: *mut Self, key: ParameterObject<RandomAccessIterator<i32> >, mapped: ParameterObject<RandomAccessIterator<libc::c_char> >, ) { let key = (key.as_ptr() as *mut RandomAccessIterator<i32> ); let mapped = (mapped.as_ptr() as *mut RandomAccessIterator<libc::c_char> ); Constructor::construct((&raw mut (*this).key_), ((key ).bind_lvalue_const(),)) ;
Constructor::construct((&raw mut (*this).mapped_), ((mapped ).bind_lvalue_const(),)) ;
} pub unsafe fn operator_deref ( this: LvalueRef<Const<Self>> , __return: *mut (LvalueRef<Const<i32 >>, LvalueRef<Const<libc::c_char >>) , ) { let this = (this.as_ptr() as *const std___cpp2rust_flat_iterator_int__const_char____gnu_cxx___normal_iterator_const_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_const_char_ptr__std_vector_char__std_allocator_char____ ); __return .write ( ((((Indirection::indirection((& ( * this ) . key_ ).bind_lvalue_const())).as_ptr() as *const i32 ) ).bind_lvalue_const(), (((Indirection::indirection((& ( * this ) . mapped_ ).bind_lvalue_const())).as_ptr() as *const libc::c_char ) ).bind_lvalue_const()) ) ;
return ;
;
} pub unsafe fn operator_inc_7 ( this: LvalueRef<Self> , ) -> LvalueRef<std___cpp2rust_flat_iterator_int__const_char____gnu_cxx___normal_iterator_const_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_const_char_ptr__std_vector_char__std_allocator_char____ > { let this = (this.as_ptr() as *mut std___cpp2rust_flat_iterator_int__const_char____gnu_cxx___normal_iterator_const_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_const_char_ptr__std_vector_char__std_allocator_char____ ); PrefixIncrement::prefix_increment((& mut ( * this ) . key_ ).bind_lvalue()).as_ptr() ;
PrefixIncrement::prefix_increment((& mut ( * this ) . mapped_ ).bind_lvalue()).as_ptr() ;
return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
impl IteratorTraits for std___cpp2rust_flat_iterator_int__const_char____gnu_cxx___normal_iterator_const_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_const_char_ptr__std_vector_char__std_allocator_char____ { type DifferenceType = isize ; type ValueType = (i32, libc::c_char) ; type Pointer = std___cpp2rust_flat_iterator_int__const_char____gnu_cxx___normal_iterator_const_int_ptr__std_vector_int______gnu_cxx___normal_iterator_const_char_ptr__std_vector_char____pointer ; type Reference = (LvalueRef<Const<i32 >>, LvalueRef<Const<libc::c_char >>) ; type IteratorCategory = InputIteratorTag ; }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_flat_iterator_int__int____gnu_cxx___normal_iterator_const_int_ptr__std_vector_int______gnu_cxx___normal_iterator_int_ptr__std_vector_int____pointer
{
    pub value: (LvalueRef<Const<i32>>, LvalueRef<i32>),
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_flat_iterator_int__int____gnu_cxx___normal_iterator_const_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____
{
    pub key_: RandomAccessIterator<i32>,
    pub mapped_: RandomAccessIterator<i32>,
}
impl std___cpp2rust_flat_iterator_int__int____gnu_cxx___normal_iterator_const_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____ { }
impl IteratorTraits for std___cpp2rust_flat_iterator_int__int____gnu_cxx___normal_iterator_const_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____ { type DifferenceType = isize ; type ValueType = (i32, i32) ; type Pointer = std___cpp2rust_flat_iterator_int__int____gnu_cxx___normal_iterator_const_int_ptr__std_vector_int______gnu_cxx___normal_iterator_int_ptr__std_vector_int____pointer ; type Reference = (LvalueRef<Const<i32 >>, LvalueRef<i32 >) ; type IteratorCategory = InputIteratorTag ; }
pub unsafe fn operator_eq_81(
    a: LvalueRef<Const<std___cpp2rust_flat_iterator_int__const_int____gnu_cxx___normal_iterator_const_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_const_int_ptr__std_vector_int__std_allocator_int____ >>,
    b: LvalueRef<Const<std___cpp2rust_flat_iterator_int__const_int____gnu_cxx___normal_iterator_const_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_const_int_ptr__std_vector_int__std_allocator_int____ >>,
) -> bool {
    let a = (a.as_ptr() as *const std___cpp2rust_flat_iterator_int__const_int____gnu_cxx___normal_iterator_const_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_const_int_ptr__std_vector_int__std_allocator_int____ );
    let b = (b.as_ptr() as *const std___cpp2rust_flat_iterator_int__const_int____gnu_cxx___normal_iterator_const_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_const_int_ptr__std_vector_int__std_allocator_int____ );
    return Cpp17EqualityComparable::is_equal(
        (&(*a).key_).bind_lvalue_const(),
        (&(*b).key_).bind_lvalue_const(),
    );
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_flat_iterator_int__const_int____gnu_cxx___normal_iterator_const_int_ptr__std_vector_int______gnu_cxx___normal_iterator_const_int_ptr__std_vector_int____pointer
{
    pub value: (LvalueRef<Const<i32>>, LvalueRef<Const<i32>>),
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_flat_iterator_int__const_int____gnu_cxx___normal_iterator_const_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_const_int_ptr__std_vector_int__std_allocator_int____
{
    pub key_: RandomAccessIterator<i32>,
    pub mapped_: RandomAccessIterator<i32>,
}
impl std___cpp2rust_flat_iterator_int__const_int____gnu_cxx___normal_iterator_const_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_const_int_ptr__std_vector_int__std_allocator_int____ { pub unsafe fn constructor_2(this: *mut Self, key: ParameterObject<RandomAccessIterator<i32> >, mapped: ParameterObject<RandomAccessIterator<i32> >, ) { let key = (key.as_ptr() as *mut RandomAccessIterator<i32> ); let mapped = (mapped.as_ptr() as *mut RandomAccessIterator<i32> ); Constructor::construct((&raw mut (*this).key_), ((key ).bind_lvalue_const(),)) ;
Constructor::construct((&raw mut (*this).mapped_), ((mapped ).bind_lvalue_const(),)) ;
} pub unsafe fn operator_deref ( this: LvalueRef<Const<Self>> , __return: *mut (LvalueRef<Const<i32 >>, LvalueRef<Const<i32 >>) , ) { let this = (this.as_ptr() as *const std___cpp2rust_flat_iterator_int__const_int____gnu_cxx___normal_iterator_const_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_const_int_ptr__std_vector_int__std_allocator_int____ ); __return .write ( ((((Indirection::indirection((& ( * this ) . key_ ).bind_lvalue_const())).as_ptr() as *const i32 ) ).bind_lvalue_const(), (((Indirection::indirection((& ( * this ) . mapped_ ).bind_lvalue_const())).as_ptr() as *const i32 ) ).bind_lvalue_const()) ) ;
return ;
;
} pub unsafe fn operator_inc_7 ( this: LvalueRef<Self> , ) -> LvalueRef<std___cpp2rust_flat_iterator_int__const_int____gnu_cxx___normal_iterator_const_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_const_int_ptr__std_vector_int__std_allocator_int____ > { let this = (this.as_ptr() as *mut std___cpp2rust_flat_iterator_int__const_int____gnu_cxx___normal_iterator_const_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_const_int_ptr__std_vector_int__std_allocator_int____ ); PrefixIncrement::prefix_increment((& mut ( * this ) . key_ ).bind_lvalue()).as_ptr() ;
PrefixIncrement::prefix_increment((& mut ( * this ) . mapped_ ).bind_lvalue()).as_ptr() ;
return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
impl IteratorTraits for std___cpp2rust_flat_iterator_int__const_int____gnu_cxx___normal_iterator_const_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_const_int_ptr__std_vector_int__std_allocator_int____ { type DifferenceType = isize ; type ValueType = (i32, i32) ; type Pointer = std___cpp2rust_flat_iterator_int__const_int____gnu_cxx___normal_iterator_const_int_ptr__std_vector_int______gnu_cxx___normal_iterator_const_int_ptr__std_vector_int____pointer ; type Reference = (LvalueRef<Const<i32 >>, LvalueRef<Const<i32 >>) ; type IteratorCategory = InputIteratorTag ; }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_flat_iterator_int__std_basic_string_char___std___cpp2rust_deque_iterator_int__true___std___cpp2rust_deque_iterator_std_basic_string_char___false___pointer
{
    pub value: (LvalueRef<Const<i32>>, LvalueRef<Vec<libc::c_char>>),
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_flat_iterator_int__std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_deque_iterator_int__true___std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false__ { pub key_ : std___cpp2rust_deque_iterator_int__true_ , pub mapped_ : std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_ , }
impl std___cpp2rust_flat_iterator_int__std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_deque_iterator_int__true___std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false__ { }
impl IteratorTraits for std___cpp2rust_flat_iterator_int__std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_deque_iterator_int__true___std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false__ { type DifferenceType = isize ; type ValueType = (i32, Vec<libc::c_char>) ; type Pointer = std___cpp2rust_flat_iterator_int__std_basic_string_char___std___cpp2rust_deque_iterator_int__true___std___cpp2rust_deque_iterator_std_basic_string_char___false___pointer ; type Reference = (LvalueRef<Const<i32 >>, LvalueRef<Vec<libc::c_char> >) ; type IteratorCategory = InputIteratorTag ; }
pub unsafe fn operator_eq_82(
    a: LvalueRef<Const<std___cpp2rust_flat_iterator_int__const_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_deque_iterator_int__true___std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true__ >>,
    b: LvalueRef<Const<std___cpp2rust_flat_iterator_int__const_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_deque_iterator_int__true___std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true__ >>,
) -> bool {
    let a = (a.as_ptr() as *const std___cpp2rust_flat_iterator_int__const_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_deque_iterator_int__true___std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true__ );
    let b = (b.as_ptr() as *const std___cpp2rust_flat_iterator_int__const_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_deque_iterator_int__true___std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true__ );
    return ({
        let _a: *const std___cpp2rust_deque_iterator_int__true_ = &(*a).key_;
        let _b: *const std___cpp2rust_deque_iterator_int__true_ = &(*b).key_;
        operator_eq_37(LvalueRef::bind(_a), LvalueRef::bind(_b))
    });
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_flat_iterator_int__const_std_basic_string_char___std___cpp2rust_deque_iterator_int__true___std___cpp2rust_deque_iterator_std_basic_string_char___true___pointer
{
    pub value: (LvalueRef<Const<i32>>, LvalueRef<Const<Vec<libc::c_char>>>),
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_flat_iterator_int__const_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_deque_iterator_int__true___std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true__ { pub key_ : std___cpp2rust_deque_iterator_int__true_ , pub mapped_ : std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ , }
impl std___cpp2rust_flat_iterator_int__const_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_deque_iterator_int__true___std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true__ { pub unsafe fn constructor_2(this: *mut Self, mut key: std___cpp2rust_deque_iterator_int__true_ , mut mapped: std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ , ) { (&raw mut (*this).key_).write(key ); (&raw mut (*this).mapped_).write(mapped ); } pub unsafe fn operator_deref ( this: LvalueRef<Const<Self>> , __return: *mut (LvalueRef<Const<i32 >>, LvalueRef<Const<Vec<libc::c_char> >>) , ) { let this = (this.as_ptr() as *const std___cpp2rust_flat_iterator_int__const_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_deque_iterator_int__true___std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true__ ); __return .write ( ((((std___cpp2rust_deque_iterator_int__true_ :: operator_deref ( LvalueRef::bind(&raw const ( * this ) . key_ ) , ) ).as_ptr() as *const i32 ) ).bind_lvalue_const(), (((std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ :: operator_deref ( LvalueRef::bind(&raw const ( * this ) . mapped_ ) , ) ).as_ptr() as *const Vec<libc::c_char> ) ).bind_lvalue_const()) ) ;
return ;
;
} pub unsafe fn operator_inc_7 ( this: LvalueRef<Self> , ) -> LvalueRef<std___cpp2rust_flat_iterator_int__const_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_deque_iterator_int__true___std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true__ > { let this = (this.as_ptr() as *mut std___cpp2rust_flat_iterator_int__const_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_deque_iterator_int__true___std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true__ ); std___cpp2rust_deque_iterator_int__true_ :: operator_inc_7 ( LvalueRef::bind(&raw mut ( * this ) . key_ ) , ) ;
std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ :: operator_inc_7 ( LvalueRef::bind(&raw mut ( * this ) . mapped_ ) , ) ;
return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
impl IteratorTraits for std___cpp2rust_flat_iterator_int__const_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_deque_iterator_int__true___std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true__ { type DifferenceType = isize ; type ValueType = (i32, Vec<libc::c_char>) ; type Pointer = std___cpp2rust_flat_iterator_int__const_std_basic_string_char___std___cpp2rust_deque_iterator_int__true___std___cpp2rust_deque_iterator_std_basic_string_char___true___pointer ; type Reference = (LvalueRef<Const<i32 >>, LvalueRef<Const<Vec<libc::c_char> >>) ; type IteratorCategory = InputIteratorTag ; }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_flat_map_std_basic_string_char___int__std_less_std_basic_string_char____std_vector_std_basic_string_char____std_vector_int___true__value_compare
{
    compare_: std_less_std_basic_string_char__std_char_traits_char___std_allocator_char___,
}
impl std___cpp2rust_flat_map_std_basic_string_char___int__std_less_std_basic_string_char____std_vector_std_basic_string_char____std_vector_int___true__value_compare { }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct std___cpp2rust_flat_map_std_basic_string_char___int__std_less_std_basic_string_char____std_vector_std_basic_string_char____std_vector_int___true__containers
{
    pub keys: CxxVector<Vec<libc::c_char>>,
    pub values: CxxVector<i32>,
}
impl std___cpp2rust_flat_map_std_basic_string_char___int__std_less_std_basic_string_char____std_vector_std_basic_string_char____std_vector_int___true__containers { pub unsafe fn constructor_3(this: *mut Self, _a0: RvalueRef<std___cpp2rust_flat_map_std_basic_string_char___int__std_less_std_basic_string_char____std_vector_std_basic_string_char____std_vector_int___true__containers >, ) { let _a0 = (_a0.as_ptr() as *mut std___cpp2rust_flat_map_std_basic_string_char___int__std_less_std_basic_string_char____std_vector_std_basic_string_char____std_vector_int___true__containers ); Constructor::construct((&raw mut (*this).keys), ((& mut ( * _a0 ) . keys ).bind_rvalue(),)) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).keys));
 } }); Constructor::construct((&raw mut (*this).values), ((& mut ( * _a0 ) . values ).bind_rvalue(),)) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).values));
 } }); } pub unsafe fn constructor_1(this: *mut Self, ) { Constructor::construct((&raw mut (*this).keys), ()) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).keys));
 } }); Constructor::construct((&raw mut (*this).values), ()) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).values));
 } }); } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct std___cpp2rust_flat_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int__std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______std_vector_int__std_allocator_int____true_ { c_ : std___cpp2rust_flat_map_std_basic_string_char___int__std_less_std_basic_string_char____std_vector_std_basic_string_char____std_vector_int___true__containers , compare_ : std_less_std_basic_string_char__std_char_traits_char___std_allocator_char___ , }
impl std___cpp2rust_flat_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int__std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______std_vector_int__std_allocator_int____true_ { pub unsafe fn constructor_1(this: *mut Self, ) { std___cpp2rust_flat_map_std_basic_string_char___int__std_less_std_basic_string_char____std_vector_std_basic_string_char____std_vector_int___true__containers::constructor_1(&raw mut (*this).c_) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).c_));
 } }); (&raw mut (*this).compare_).write(<std_less_std_basic_string_char__std_char_traits_char___std_allocator_char___ >::default() ); } pub unsafe fn constructor_8(this: *mut Self, values: ParameterObject<CxxInitializerList<(Vec<libc::c_char>, i32)> >, compare: LvalueRef<Const<std_less_std_basic_string_char__std_char_traits_char___std_allocator_char___ >>, ) { let values = (values.as_ptr() as *mut CxxInitializerList<(Vec<libc::c_char>, i32)> ); let compare = (compare.as_ptr() as *const std_less_std_basic_string_char__std_char_traits_char___std_allocator_char___ ); std___cpp2rust_flat_map_std_basic_string_char___int__std_less_std_basic_string_char____std_vector_std_basic_string_char____std_vector_int___true__containers::constructor_1(&raw mut (*this).c_) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).c_));
 } }); (&raw mut (*this).compare_).write(( * compare ) ); ( { let _first: *const (Vec<libc::c_char>, i32)  = (( * values ) ).begin() ; let _last: *const (Vec<libc::c_char>, i32)  = (( * values ) ).end() ; std___cpp2rust_flat_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int__std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______std_vector_int__std_allocator_int____true_::insert_36_const_struct_std_pair_class_std_basic_string_char___int__ptr_0 ( LvalueRef::bind(this ) , _first , _last , ) } ) ;
} pub unsafe fn begin_14 ( this: LvalueRef<Self> , ) -> std___cpp2rust_flat_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____int____gnu_cxx___normal_iterator_const_std_basic_string_char__std_char_traits_char___std_allocator_char___ptr__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_________gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____ { let _noexcept = ::libcc2rs::NoExcept::new(); let this = (this.as_ptr() as *mut std___cpp2rust_flat_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int__std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______std_vector_int__std_allocator_int____true_ ); { temporary!(__tmp_24: RandomAccessIterator<Vec<libc::c_char>> = ZeroInitialization::zero_init());temporary!(__tmp_25: RandomAccessIterator<i32> = ZeroInitialization::zero_init());return { let mut __v: std___cpp2rust_flat_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____int____gnu_cxx___normal_iterator_const_std_basic_string_char__std_char_traits_char___std_allocator_char___ptr__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_________gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____  = ZeroInitialization::zero_init(); std___cpp2rust_flat_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____int____gnu_cxx___normal_iterator_const_std_basic_string_char__std_char_traits_char___std_allocator_char___ptr__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_________gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____::constructor_2(&raw mut __v, ParameterObject::bind(temporary!(__tmp_24 = (( * this ) . c_ . keys ).begin() )) , ParameterObject::bind(temporary!(__tmp_25 = (( * this ) . c_ . values ).begin() )) ) ;
__v } } ;
} pub unsafe fn end_15 ( this: LvalueRef<Self> , ) -> std___cpp2rust_flat_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____int____gnu_cxx___normal_iterator_const_std_basic_string_char__std_char_traits_char___std_allocator_char___ptr__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_________gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____ { let _noexcept = ::libcc2rs::NoExcept::new(); let this = (this.as_ptr() as *mut std___cpp2rust_flat_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int__std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______std_vector_int__std_allocator_int____true_ ); { temporary!(__tmp_26: RandomAccessIterator<Vec<libc::c_char>> = ZeroInitialization::zero_init());temporary!(__tmp_27: RandomAccessIterator<i32> = ZeroInitialization::zero_init());return { let mut __v: std___cpp2rust_flat_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____int____gnu_cxx___normal_iterator_const_std_basic_string_char__std_char_traits_char___std_allocator_char___ptr__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_________gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____  = ZeroInitialization::zero_init(); std___cpp2rust_flat_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____int____gnu_cxx___normal_iterator_const_std_basic_string_char__std_char_traits_char___std_allocator_char___ptr__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_________gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____::constructor_2(&raw mut __v, ParameterObject::bind(temporary!(__tmp_26 = (( * this ) . c_ . keys ).end() )) , ParameterObject::bind(temporary!(__tmp_27 = (( * this ) . c_ . values ).end() )) ) ;
__v } } ;
} pub unsafe fn begin_16 ( this: LvalueRef<Const<Self>> , ) -> std___cpp2rust_flat_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____const_int____gnu_cxx___normal_iterator_const_std_basic_string_char__std_char_traits_char___std_allocator_char___ptr__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_________gnu_cxx___normal_iterator_const_int_ptr__std_vector_int__std_allocator_int____ { let _noexcept = ::libcc2rs::NoExcept::new(); let this = (this.as_ptr() as *const std___cpp2rust_flat_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int__std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______std_vector_int__std_allocator_int____true_ ); { temporary!(__tmp_28: RandomAccessIterator<Vec<libc::c_char>> = ZeroInitialization::zero_init());temporary!(__tmp_29: RandomAccessIterator<i32> = ZeroInitialization::zero_init());return { let mut __v: std___cpp2rust_flat_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____const_int____gnu_cxx___normal_iterator_const_std_basic_string_char__std_char_traits_char___std_allocator_char___ptr__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_________gnu_cxx___normal_iterator_const_int_ptr__std_vector_int__std_allocator_int____  = ZeroInitialization::zero_init(); std___cpp2rust_flat_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____const_int____gnu_cxx___normal_iterator_const_std_basic_string_char__std_char_traits_char___std_allocator_char___ptr__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_________gnu_cxx___normal_iterator_const_int_ptr__std_vector_int__std_allocator_int____::constructor_2(&raw mut __v, ParameterObject::bind(temporary!(__tmp_28 = (( * this ) . c_ . keys ).begin() )) , ParameterObject::bind(temporary!(__tmp_29 = (( * this ) . c_ . values ).begin() )) ) ;
__v } } ;
} pub unsafe fn end_17 ( this: LvalueRef<Const<Self>> , ) -> std___cpp2rust_flat_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____const_int____gnu_cxx___normal_iterator_const_std_basic_string_char__std_char_traits_char___std_allocator_char___ptr__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_________gnu_cxx___normal_iterator_const_int_ptr__std_vector_int__std_allocator_int____ { let _noexcept = ::libcc2rs::NoExcept::new(); let this = (this.as_ptr() as *const std___cpp2rust_flat_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int__std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______std_vector_int__std_allocator_int____true_ ); { temporary!(__tmp_30: RandomAccessIterator<Vec<libc::c_char>> = ZeroInitialization::zero_init());temporary!(__tmp_31: RandomAccessIterator<i32> = ZeroInitialization::zero_init());return { let mut __v: std___cpp2rust_flat_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____const_int____gnu_cxx___normal_iterator_const_std_basic_string_char__std_char_traits_char___std_allocator_char___ptr__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_________gnu_cxx___normal_iterator_const_int_ptr__std_vector_int__std_allocator_int____  = ZeroInitialization::zero_init(); std___cpp2rust_flat_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____const_int____gnu_cxx___normal_iterator_const_std_basic_string_char__std_char_traits_char___std_allocator_char___ptr__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_________gnu_cxx___normal_iterator_const_int_ptr__std_vector_int__std_allocator_int____::constructor_2(&raw mut __v, ParameterObject::bind(temporary!(__tmp_30 = (( * this ) . c_ . keys ).end() )) , ParameterObject::bind(temporary!(__tmp_31 = (( * this ) . c_ . values ).end() )) ) ;
__v } } ;
} pub unsafe fn empty ( this: LvalueRef<Const<Self>> , ) -> bool { let this = (this.as_ptr() as *const std___cpp2rust_flat_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int__std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______std_vector_int__std_allocator_int____true_ ); return (( * this ) . c_ . keys ).empty() ;
} pub unsafe fn size ( this: LvalueRef<Const<Self>> , ) -> usize { let this = (this.as_ptr() as *const std___cpp2rust_flat_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int__std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______std_vector_int__std_allocator_int____true_ ); return (( * this ) . c_ . keys ).size() ;
} pub unsafe fn insert_32 ( this: LvalueRef<Self> , __return: *mut (std___cpp2rust_flat_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____int____gnu_cxx___normal_iterator_const_std_basic_string_char__std_char_traits_char___std_allocator_char___ptr__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_________gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____, bool) , value: RvalueRef<(Vec<libc::c_char>, i32) >, ) { let this = (this.as_ptr() as *mut std___cpp2rust_flat_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int__std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______std_vector_int__std_allocator_int____true_ ); let value = (value.as_ptr() as *mut (Vec<libc::c_char>, i32) ); ( { let _key: *mut Vec<libc::c_char>  = & mut (( * value ) ).0 ; let _args: *mut i32  = & mut (( * value ) ).1 ; std___cpp2rust_flat_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int__std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______std_vector_int__std_allocator_int____true_::__insert_80_class_std_basic_string_char__int ( LvalueRef::bind(this ) , __return , RvalueRef ::bind ( _key ) , RvalueRef ::bind ( _args ) , ) } ) ;
return ;
;
} pub unsafe fn extract ( this: RvalueRef<Self> , __return: *mut std___cpp2rust_flat_map_std_basic_string_char___int__std_less_std_basic_string_char____std_vector_std_basic_string_char____std_vector_int___true__containers , ) { let this = (this.as_ptr() as *mut std___cpp2rust_flat_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int__std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______std_vector_int__std_allocator_int____true_ ); object!(extracted, (std___cpp2rust_flat_map_std_basic_string_char___int__std_less_std_basic_string_char____std_vector_std_basic_string_char____std_vector_int___true__containers ), |extracted| { Constructor::construct((&raw mut (*extracted).keys), ((& mut ( * this ) . c_ . keys ).bind_rvalue(),)) ;
Constructor::construct((&raw mut (*extracted).values), ((& mut ( * this ) . c_ . values ).bind_rvalue(),)) ;
} ); ;
;
std___cpp2rust_flat_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int__std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______std_vector_int__std_allocator_int____true_::clear ( LvalueRef::bind(this ) , ) ;
std___cpp2rust_flat_map_std_basic_string_char___int__std_less_std_basic_string_char____std_vector_std_basic_string_char____std_vector_int___true__containers::constructor_3(__return, RvalueRef::bind(& mut extracted )) ;
return ;
;
} pub unsafe fn replace ( this: LvalueRef<Self> , keys: RvalueRef<CxxVector<Vec<libc::c_char>> >, values: RvalueRef<CxxVector<i32> >, ) { let this = (this.as_ptr() as *mut std___cpp2rust_flat_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int__std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______std_vector_int__std_allocator_int____true_ ); let keys = (keys.as_ptr() as *mut CxxVector<Vec<libc::c_char>> ); let values = (values.as_ptr() as *mut CxxVector<i32> ); MoveAssignable::move_assign((& mut ( * this ) . c_ . keys ).bind_lvalue(), (keys ).bind_rvalue()).as_ptr() ;
MoveAssignable::move_assign((& mut ( * this ) . c_ . values ).bind_lvalue(), (values ).bind_rvalue()).as_ptr() ;
} pub unsafe fn erase_43 ( this: LvalueRef<Self> , mut position : std___cpp2rust_flat_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____int____gnu_cxx___normal_iterator_const_std_basic_string_char__std_char_traits_char___std_allocator_char___ptr__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_________gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____ , ) -> std___cpp2rust_flat_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____int____gnu_cxx___normal_iterator_const_std_basic_string_char__std_char_traits_char___std_allocator_char___ptr__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_________gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____ { let this = (this.as_ptr() as *mut std___cpp2rust_flat_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int__std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______std_vector_int__std_allocator_int____true_ ); return { temporary!(__tmp_33: RandomAccessIterator<Vec<libc::c_char>> = ZeroInitialization::zero_init());( { let _position: usize  = ( ( match ((temporary!(__tmp_33 = (( * this ) . c_ . keys ).begin() ) as *const RandomAccessIterator<Vec<libc::c_char>> ),) { (__tmp_32,) => { {let mut __r: isize = 0; Subtraction::subtraction(&raw mut __r, (& mut position . key_ ).bind_lvalue_const(), (__tmp_32 ).bind_lvalue_const()); __r} } } ) as usize ) ; std___cpp2rust_flat_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int__std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______std_vector_int__std_allocator_int____true_::__erase ( LvalueRef::bind(this ) , _position , 1_usize , ) } ) } ;
} pub unsafe fn erase_46 ( this: LvalueRef<Self> , key: LvalueRef<Const<Vec<libc::c_char> >>, ) -> usize { let this = (this.as_ptr() as *mut std___cpp2rust_flat_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int__std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______std_vector_int__std_allocator_int____true_ ); let key = (key.as_ptr() as *const Vec<libc::c_char> ); return std___cpp2rust_flat_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int__std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______std_vector_int__std_allocator_int____true_::__erase_key_82_class_std_basic_string_char_ ( LvalueRef::bind(this ) , LvalueRef ::bind ( key ) , ) ;
} pub unsafe fn clear ( this: LvalueRef<Self> , ) { let this = (this.as_ptr() as *mut std___cpp2rust_flat_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int__std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______std_vector_int__std_allocator_int____true_ ); CxxVector::clear((& mut ( * this ) . c_ . keys ).bind_lvalue()) ;
CxxVector::clear((& mut ( * this ) . c_ . values ).bind_lvalue()) ;
} pub unsafe fn count ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<Vec<libc::c_char> >>, ) -> usize { let this = (this.as_ptr() as *const std___cpp2rust_flat_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int__std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______std_vector_int__std_allocator_int____true_ ); let key = (key.as_ptr() as *const Vec<libc::c_char> ); return ( std___cpp2rust_flat_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int__std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______std_vector_int__std_allocator_int____true_::__upper_74_class_std_basic_string_char_ ( LvalueRef::bind(this ) , LvalueRef ::bind ( key ) , ) ) . wrapping_sub ( std___cpp2rust_flat_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int__std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______std_vector_int__std_allocator_int____true_::__lower_73_class_std_basic_string_char_ ( LvalueRef::bind(this ) , LvalueRef ::bind ( key ) , ) ) ;
} pub unsafe fn contains ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<Vec<libc::c_char> >>, ) -> bool { let this = (this.as_ptr() as *const std___cpp2rust_flat_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int__std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______std_vector_int__std_allocator_int____true_ ); let key = (key.as_ptr() as *const Vec<libc::c_char> ); return ( ( std___cpp2rust_flat_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int__std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______std_vector_int__std_allocator_int____true_::__find_75_class_std_basic_string_char_ ( LvalueRef::bind(this ) , LvalueRef ::bind ( key ) , ) ) != ( std___cpp2rust_flat_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int__std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______std_vector_int__std_allocator_int____true_::size ( LvalueRef::bind(this ) , ) ) ) ;
} pub unsafe fn lower_bound_61 ( this: LvalueRef<Self> , key: LvalueRef<Const<Vec<libc::c_char> >>, ) -> std___cpp2rust_flat_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____int____gnu_cxx___normal_iterator_const_std_basic_string_char__std_char_traits_char___std_allocator_char___ptr__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_________gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____ { let this = (this.as_ptr() as *mut std___cpp2rust_flat_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int__std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______std_vector_int__std_allocator_int____true_ ); let key = (key.as_ptr() as *const Vec<libc::c_char> ); return ( { let _it: std___cpp2rust_flat_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____int____gnu_cxx___normal_iterator_const_std_basic_string_char__std_char_traits_char___std_allocator_char___ptr__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_________gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____  = std___cpp2rust_flat_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int__std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______std_vector_int__std_allocator_int____true_::begin_14 ( LvalueRef::bind(this ) , ) ; let _n: isize  = ( std___cpp2rust_flat_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int__std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______std_vector_int__std_allocator_int____true_::__lower_73_class_std_basic_string_char_ ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind ( key ) , ) as isize ) ; operator_add_75 ( _it , _n , ) } ) ;
} unsafe fn __sort ( this: LvalueRef<Self> , ) { let this = (this.as_ptr() as *mut std___cpp2rust_flat_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int__std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______std_vector_int__std_allocator_int____true_ ); object!(order, (CxxVector<u64> ), |order| ( { let _keys: *const CxxVector<Vec<libc::c_char>>  = & ( * this ) . c_ . keys ; let _compare: *const std_less_std_basic_string_char__std_char_traits_char___std_allocator_char___  = & ( * this ) . compare_ ; __cpp2rust_flat_order_62 ( order , LvalueRef ::bind ( _keys ) , LvalueRef ::bind ( _compare ) , ) } ) ); ;
;
__cpp2rust_flat_permute_67 ( LvalueRef ::bind ( & mut ( * this ) . c_ . keys ) , LvalueRef ::bind ( & order ) , ) ;
__cpp2rust_flat_permute_69 ( LvalueRef ::bind ( & mut ( * this ) . c_ . values ) , LvalueRef ::bind ( & order ) , ) ;
} unsafe fn __erase ( this: LvalueRef<Self> , mut position : usize , mut count : usize , ) -> std___cpp2rust_flat_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____int____gnu_cxx___normal_iterator_const_std_basic_string_char__std_char_traits_char___std_allocator_char___ptr__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_________gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____ { let this = (this.as_ptr() as *mut std___cpp2rust_flat_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int__std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______std_vector_int__std_allocator_int____true_ ); { temporary!(__tmp_35: RandomAccessIterator<Vec<libc::c_char>> = ZeroInitialization::zero_init());temporary!(__tmp_34: RandomAccessIterator<Vec<libc::c_char>> = ZeroInitialization::zero_init());temporary!(__tmp_37: RandomAccessIterator<Vec<libc::c_char>> = ZeroInitialization::zero_init());temporary!(__tmp_36: RandomAccessIterator<Vec<libc::c_char>> = ZeroInitialization::zero_init());CxxVector::erase_range((& mut ( * this ) . c_ . keys ).bind_lvalue(), (temporary!(__tmp_34, Constructor::construct((&raw mut __tmp_34), ((temporary!(__tmp_35, Addition::addition((&raw mut __tmp_35), (& mut ((( * this ) . c_ . keys ).begin() )).bind_lvalue_const(), (&(( position as isize ) )).bind_lvalue_const()) )).bind_lvalue_const(),)) )).bind_parameter_object(), (temporary!(__tmp_36, Constructor::construct((&raw mut __tmp_36), ((temporary!(__tmp_37, Addition::addition((&raw mut __tmp_37), (& mut ((( * this ) . c_ . keys ).begin() )).bind_lvalue_const(), (&(( ( ( position ) . wrapping_add ( count ) ) as isize ) )).bind_lvalue_const()) )).bind_lvalue_const(),)) )).bind_parameter_object()) } ;
{ temporary!(__tmp_39: RandomAccessIterator<i32> = ZeroInitialization::zero_init());temporary!(__tmp_38: RandomAccessIterator<i32> = ZeroInitialization::zero_init());temporary!(__tmp_41: RandomAccessIterator<i32> = ZeroInitialization::zero_init());temporary!(__tmp_40: RandomAccessIterator<i32> = ZeroInitialization::zero_init());CxxVector::erase_range((& mut ( * this ) . c_ . values ).bind_lvalue(), (temporary!(__tmp_38, Constructor::construct((&raw mut __tmp_38), ((temporary!(__tmp_39, Addition::addition((&raw mut __tmp_39), (& mut ((( * this ) . c_ . values ).begin() )).bind_lvalue_const(), (&(( position as isize ) )).bind_lvalue_const()) )).bind_lvalue_const(),)) )).bind_parameter_object(), (temporary!(__tmp_40, Constructor::construct((&raw mut __tmp_40), ((temporary!(__tmp_41, Addition::addition((&raw mut __tmp_41), (& mut ((( * this ) . c_ . values ).begin() )).bind_lvalue_const(), (&(( ( ( position ) . wrapping_add ( count ) ) as isize ) )).bind_lvalue_const()) )).bind_lvalue_const(),)) )).bind_parameter_object()) } ;
return ( { let _it: std___cpp2rust_flat_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____int____gnu_cxx___normal_iterator_const_std_basic_string_char__std_char_traits_char___std_allocator_char___ptr__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_________gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____  = std___cpp2rust_flat_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int__std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______std_vector_int__std_allocator_int____true_::begin_14 ( LvalueRef::bind(this ) , ) ; operator_add_75 ( _it , ( position as isize ) , ) } ) ;
} pub unsafe fn constructor_16(this: *mut Self, _a0: RvalueRef<std___cpp2rust_flat_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int__std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______std_vector_int__std_allocator_int____true_ >, ) { let _a0 = (_a0.as_ptr() as *mut std___cpp2rust_flat_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int__std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______std_vector_int__std_allocator_int____true_ ); std___cpp2rust_flat_map_std_basic_string_char___int__std_less_std_basic_string_char____std_vector_std_basic_string_char____std_vector_int___true__containers::constructor_3(&raw mut (*this).c_, RvalueRef::bind(& mut ( * _a0 ) . c_ )) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).c_));
 } }); (&raw mut (*this).compare_).write(( * _a0 ) . compare_ ); } pub unsafe fn emplace_29_const_char__ref_arr2arr_int ( this: LvalueRef<Self> , __return: *mut (std___cpp2rust_flat_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____int____gnu_cxx___normal_iterator_const_std_basic_string_char__std_char_traits_char___std_allocator_char___ptr__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_________gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____, bool) , args_0 : *const [ libc::c_char ; 2] , args_1: RvalueRef<i32 >, ) { let this = (this.as_ptr() as *mut std___cpp2rust_flat_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int__std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______std_vector_int__std_allocator_int____true_ ); let args_1 = (args_1.as_ptr() as *mut i32 ); let mut value : (Vec<libc::c_char>, i32) = (({ let mut __tmp_42 = { ( * args_0 ) .as_ptr()  }; std::slice::from_raw_parts((__tmp_42 ), (0..).take_while(|&i| *(__tmp_42 ).add(i) != 0).count() + 1).to_vec() } ), (( * args_1 ) )) ;
;
let _dtor_value = DestroyGuard::new(&raw mut value) ;
;
( { let _key: *mut Vec<libc::c_char>  = & mut (value ).0 ; let _args: *mut i32  = & mut (value ).1 ; std___cpp2rust_flat_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int__std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______std_vector_int__std_allocator_int____true_::__insert_80_class_std_basic_string_char__int ( LvalueRef::bind(this ) , __return , RvalueRef ::bind ( _key ) , RvalueRef ::bind ( _args ) , ) } ) ;
return ;
;
} pub unsafe fn insert_36_const_struct_std_pair_class_std_basic_string_char___int__ptr_0 ( this: LvalueRef<Self> , mut first : *const (Vec<libc::c_char>, i32) , mut last : *const (Vec<libc::c_char>, i32) , ) { let this = (this.as_ptr() as *mut std___cpp2rust_flat_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int__std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______std_vector_int__std_allocator_int____true_ ); 'loop_: while ( ( first ) != ( last ) ) { std___cpp2rust_flat_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int__std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______std_vector_int__std_allocator_int____true_::__append_76_const_struct_std_pair_class_std_basic_string_char___int__ref ( LvalueRef::bind(this ) , LvalueRef ::bind ( & ( * first ) ) , ) ;
first .prefix_inc() ;
} std___cpp2rust_flat_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int__std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______std_vector_int__std_allocator_int____true_::__sort ( LvalueRef::bind(this ) , ) ;
} unsafe fn __lower_73_class_std_basic_string_char_ ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<Vec<libc::c_char> >>, ) -> usize { let this = (this.as_ptr() as *const std___cpp2rust_flat_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int__std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______std_vector_int__std_allocator_int____true_ ); let key = (key.as_ptr() as *const Vec<libc::c_char> ); return ( { let _keys: *const CxxVector<Vec<libc::c_char>>  = & ( * this ) . c_ . keys ; let _compare: *const std_less_std_basic_string_char__std_char_traits_char___std_allocator_char___  = & ( * this ) . compare_ ; __cpp2rust_flat_bound_51 ( LvalueRef ::bind ( _keys ) , LvalueRef ::bind ( key ) , LvalueRef ::bind ( _compare ) , ) } ) ;
} unsafe fn __upper_74_class_std_basic_string_char_ ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<Vec<libc::c_char> >>, ) -> usize { let this = (this.as_ptr() as *const std___cpp2rust_flat_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int__std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______std_vector_int__std_allocator_int____true_ ); let key = (key.as_ptr() as *const Vec<libc::c_char> ); return ( { let _keys: *const CxxVector<Vec<libc::c_char>>  = & ( * this ) . c_ . keys ; let _compare: *const std_less_std_basic_string_char__std_char_traits_char___std_allocator_char___  = & ( * this ) . compare_ ; __cpp2rust_flat_bound_52 ( LvalueRef ::bind ( _keys ) , LvalueRef ::bind ( key ) , LvalueRef ::bind ( _compare ) , ) } ) ;
} unsafe fn __find_75_class_std_basic_string_char_ ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<Vec<libc::c_char> >>, ) -> usize { let this = (this.as_ptr() as *const std___cpp2rust_flat_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int__std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______std_vector_int__std_allocator_int____true_ ); let key = (key.as_ptr() as *const Vec<libc::c_char> ); let mut position : usize = std___cpp2rust_flat_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int__std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______std_vector_int__std_allocator_int____true_::__lower_73_class_std_basic_string_char_ ( LvalueRef::bind(this ) , LvalueRef ::bind ( key ) , ) ;
;
;
return if ( ( ( position ) < ( std___cpp2rust_flat_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int__std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______std_vector_int__std_allocator_int____true_::size ( LvalueRef::bind(this ) , ) ) ) ) && ( ( { let _b: *const Vec<libc::c_char>  = & (*(( * this ) . c_ . keys ).element((position ))) ; std_less_std_basic_string_char__std_char_traits_char___std_allocator_char___ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind ( key ) , LvalueRef ::bind ( _b ) , ) } ) ) { std___cpp2rust_flat_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int__std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______std_vector_int__std_allocator_int____true_::size ( LvalueRef::bind(this ) , ) } else { position } ;
} unsafe fn __append_76_const_struct_std_pair_class_std_basic_string_char___int__ref ( this: LvalueRef<Self> , value: LvalueRef<Const<(Vec<libc::c_char>, i32) >>, ) { let this = (this.as_ptr() as *mut std___cpp2rust_flat_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int__std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______std_vector_int__std_allocator_int____true_ ); let value = (value.as_ptr() as *const (Vec<libc::c_char>, i32) ); object!(converted, ((Vec<libc::c_char>, i32) ), |converted| Constructor::construct((converted), ((value ).bind_lvalue_const(),)) ); ;
;
{ temporary!(__tmp_43: RandomAccessIterator<Vec<libc::c_char>> = ZeroInitialization::zero_init());CxxVector::insert((& mut ( * this ) . c_ . keys ).bind_lvalue(), (temporary!(__tmp_43, Constructor::construct((&raw mut __tmp_43), ((& mut ((( * this ) . c_ . keys ).end() )).bind_lvalue_const(),)) )).bind_parameter_object(), (& mut (converted ).0 ).bind_rvalue()) } ;
{ temporary!(__tmp_44: RandomAccessIterator<i32> = ZeroInitialization::zero_init());CxxVector::insert((& mut ( * this ) . c_ . values ).bind_lvalue(), (temporary!(__tmp_44, Constructor::construct((&raw mut __tmp_44), ((& mut ((( * this ) . c_ . values ).end() )).bind_lvalue_const(),)) )).bind_parameter_object(), ((converted ).1 )) } ;
} unsafe fn __insert_at_79_class_std_basic_string_char_ ( this: LvalueRef<Self> , mut position : usize , key: RvalueRef<Vec<libc::c_char> >, ) { let this = (this.as_ptr() as *mut std___cpp2rust_flat_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int__std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______std_vector_int__std_allocator_int____true_ ); let key = (key.as_ptr() as *mut Vec<libc::c_char> ); { temporary!(__tmp_46: RandomAccessIterator<Vec<libc::c_char>> = ZeroInitialization::zero_init());temporary!(__tmp_45: RandomAccessIterator<Vec<libc::c_char>> = ZeroInitialization::zero_init());CxxVector::emplace((& mut ( * this ) . c_ . keys ).bind_lvalue(), (temporary!(__tmp_45, Constructor::construct((&raw mut __tmp_45), ((temporary!(__tmp_46, Addition::addition((&raw mut __tmp_46), (& mut ((( * this ) . c_ . keys ).begin() )).bind_lvalue_const(), (&(( position as isize ) )).bind_lvalue_const()) )).bind_lvalue_const(),)) )).bind_parameter_object(), (<RvalueRef<Vec<libc::c_char> >>::bind(key ),)) } ;
{ temporary!(__tmp_48: RandomAccessIterator<i32> = ZeroInitialization::zero_init());temporary!(__tmp_47: RandomAccessIterator<i32> = ZeroInitialization::zero_init());CxxVector::emplace((& mut ( * this ) . c_ . values ).bind_lvalue(), (temporary!(__tmp_47, Constructor::construct((&raw mut __tmp_47), ((temporary!(__tmp_48, Addition::addition((&raw mut __tmp_48), (& mut ((( * this ) . c_ . values ).begin() )).bind_lvalue_const(), (&(( position as isize ) )).bind_lvalue_const()) )).bind_lvalue_const(),)) )).bind_parameter_object(), 0_i32 ) } ;
} unsafe fn __insert_at_79_class_std_basic_string_char__int ( this: LvalueRef<Self> , mut position : usize , key: RvalueRef<Vec<libc::c_char> >, args: RvalueRef<i32 >, ) { let this = (this.as_ptr() as *mut std___cpp2rust_flat_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int__std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______std_vector_int__std_allocator_int____true_ ); let key = (key.as_ptr() as *mut Vec<libc::c_char> ); let args = (args.as_ptr() as *mut i32 ); { temporary!(__tmp_50: RandomAccessIterator<Vec<libc::c_char>> = ZeroInitialization::zero_init());temporary!(__tmp_49: RandomAccessIterator<Vec<libc::c_char>> = ZeroInitialization::zero_init());CxxVector::emplace((& mut ( * this ) . c_ . keys ).bind_lvalue(), (temporary!(__tmp_49, Constructor::construct((&raw mut __tmp_49), ((temporary!(__tmp_50, Addition::addition((&raw mut __tmp_50), (& mut ((( * this ) . c_ . keys ).begin() )).bind_lvalue_const(), (&(( position as isize ) )).bind_lvalue_const()) )).bind_lvalue_const(),)) )).bind_parameter_object(), (<RvalueRef<Vec<libc::c_char> >>::bind(key ),)) } ;
{ temporary!(__tmp_52: RandomAccessIterator<i32> = ZeroInitialization::zero_init());temporary!(__tmp_51: RandomAccessIterator<i32> = ZeroInitialization::zero_init());CxxVector::emplace((& mut ( * this ) . c_ . values ).bind_lvalue(), (temporary!(__tmp_51, Constructor::construct((&raw mut __tmp_51), ((temporary!(__tmp_52, Addition::addition((&raw mut __tmp_52), (& mut ((( * this ) . c_ . values ).begin() )).bind_lvalue_const(), (&(( position as isize ) )).bind_lvalue_const()) )).bind_lvalue_const(),)) )).bind_parameter_object(), ( * args ) ) } ;
} unsafe fn __insert_80_class_std_basic_string_char__int ( this: LvalueRef<Self> , __return: *mut (std___cpp2rust_flat_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____int____gnu_cxx___normal_iterator_const_std_basic_string_char__std_char_traits_char___std_allocator_char___ptr__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_________gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____, bool) , key: RvalueRef<Vec<libc::c_char> >, args: RvalueRef<i32 >, ) { let this = (this.as_ptr() as *mut std___cpp2rust_flat_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int__std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______std_vector_int__std_allocator_int____true_ ); let key = (key.as_ptr() as *mut Vec<libc::c_char> ); let args = (args.as_ptr() as *mut i32 ); { let mut position : usize = std___cpp2rust_flat_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int__std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______std_vector_int__std_allocator_int____true_::__lower_73_class_std_basic_string_char_ ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind ( key ) , ) ;
;
;
if ( ( ( position ) < ( std___cpp2rust_flat_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int__std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______std_vector_int__std_allocator_int____true_::size ( LvalueRef::bind(( this ) .cast_const() ) , ) ) ) ) && ( ! ( ( { let _b: *const Vec<libc::c_char>  = & (*(( * this ) . c_ . keys ).element((position ))) ; std_less_std_basic_string_char__std_char_traits_char___std_allocator_char___ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind ( key ) , LvalueRef ::bind ( _b ) , ) } ) ) ) { __return .write ( ((( { let _it: std___cpp2rust_flat_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____int____gnu_cxx___normal_iterator_const_std_basic_string_char__std_char_traits_char___std_allocator_char___ptr__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_________gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____  = std___cpp2rust_flat_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int__std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______std_vector_int__std_allocator_int____true_::begin_14 ( LvalueRef::bind(this ) , ) ; operator_add_75 ( _it , ( position as isize ) , ) } ) ), (false )) ) ;
return ;
;
} std___cpp2rust_flat_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int__std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______std_vector_int__std_allocator_int____true_::__insert_at_79_class_std_basic_string_char__int ( LvalueRef::bind(this ) , position , RvalueRef ::bind ( key ) , RvalueRef ::bind ( args ) , ) ;
__return .write ( ((( { let _it: std___cpp2rust_flat_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____int____gnu_cxx___normal_iterator_const_std_basic_string_char__std_char_traits_char___std_allocator_char___ptr__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_________gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____  = std___cpp2rust_flat_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int__std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______std_vector_int__std_allocator_int____true_::begin_14 ( LvalueRef::bind(this ) , ) ; operator_add_75 ( _it , ( position as isize ) , ) } ) ), (true )) ) ;
return ;
;
} panic!("ub: non-void function does not return a value") } unsafe fn __erase_key_82_class_std_basic_string_char_ ( this: LvalueRef<Self> , key: LvalueRef<Const<Vec<libc::c_char> >>, ) -> usize { let this = (this.as_ptr() as *mut std___cpp2rust_flat_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int__std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______std_vector_int__std_allocator_int____true_ ); let key = (key.as_ptr() as *const Vec<libc::c_char> ); let mut first : usize = std___cpp2rust_flat_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int__std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______std_vector_int__std_allocator_int____true_::__lower_73_class_std_basic_string_char_ ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind ( key ) , ) ;
;
;
let mut count : usize = ( std___cpp2rust_flat_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int__std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______std_vector_int__std_allocator_int____true_::__upper_74_class_std_basic_string_char_ ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind ( key ) , ) ) . wrapping_sub ( first ) ;
;
;
std___cpp2rust_flat_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int__std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______std_vector_int__std_allocator_int____true_::__erase ( LvalueRef::bind(this ) , first , count , ) ;
return count ;
} }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_flat_map_int__char__std_greater_int___std_vector_int___std_vector_char___false__value_compare
{
    compare_: std_greater_int_,
}
impl std___cpp2rust_flat_map_int__char__std_greater_int___std_vector_int___std_vector_char___false__value_compare { }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct std___cpp2rust_flat_map_int__char__std_greater_int___std_vector_int___std_vector_char___false__containers
{
    pub keys: CxxVector<i32>,
    pub values: CxxVector<libc::c_char>,
}
impl std___cpp2rust_flat_map_int__char__std_greater_int___std_vector_int___std_vector_char___false__containers { pub unsafe fn constructor_3(this: *mut Self, _a0: RvalueRef<std___cpp2rust_flat_map_int__char__std_greater_int___std_vector_int___std_vector_char___false__containers >, ) { let _a0 = (_a0.as_ptr() as *mut std___cpp2rust_flat_map_int__char__std_greater_int___std_vector_int___std_vector_char___false__containers ); Constructor::construct((&raw mut (*this).keys), ((& mut ( * _a0 ) . keys ).bind_rvalue(),)) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).keys));
 } }); Constructor::construct((&raw mut (*this).values), ((& mut ( * _a0 ) . values ).bind_rvalue(),)) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).values));
 } }); } pub unsafe fn constructor_1(this: *mut Self, ) { Constructor::construct((&raw mut (*this).keys), ()) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).keys));
 } }); Constructor::construct((&raw mut (*this).values), ()) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).values));
 } }); } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct std___cpp2rust_flat_map_int__char__std_greater_int___std_vector_int__std_allocator_int____std_vector_char__std_allocator_char____false_ { c_ : std___cpp2rust_flat_map_int__char__std_greater_int___std_vector_int___std_vector_char___false__containers , compare_ : std_greater_int_ , }
impl std___cpp2rust_flat_map_int__char__std_greater_int___std_vector_int__std_allocator_int____std_vector_char__std_allocator_char____false_ { pub unsafe fn constructor_1(this: *mut Self, ) { std___cpp2rust_flat_map_int__char__std_greater_int___std_vector_int___std_vector_char___false__containers::constructor_1(&raw mut (*this).c_) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).c_));
 } }); (&raw mut (*this).compare_).write(<std_greater_int_ >::default() ); } pub unsafe fn constructor_8(this: *mut Self, values: ParameterObject<CxxInitializerList<(i32, libc::c_char)> >, compare: LvalueRef<Const<std_greater_int_ >>, ) { let values = (values.as_ptr() as *mut CxxInitializerList<(i32, libc::c_char)> ); let compare = (compare.as_ptr() as *const std_greater_int_ ); std___cpp2rust_flat_map_int__char__std_greater_int___std_vector_int___std_vector_char___false__containers::constructor_1(&raw mut (*this).c_) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).c_));
 } }); (&raw mut (*this).compare_).write(( * compare ) ); ( { let _first: *const (i32, libc::c_char)  = (( * values ) ).begin() ; let _last: *const (i32, libc::c_char)  = (( * values ) ).end() ; std___cpp2rust_flat_map_int__char__std_greater_int___std_vector_int__std_allocator_int____std_vector_char__std_allocator_char____false_::insert_36_const_struct_std_pair_int__char__ptr_0 ( LvalueRef::bind(this ) , _first , _last , ) } ) ;
} pub unsafe fn begin_14 ( this: LvalueRef<Self> , ) -> std___cpp2rust_flat_iterator_int__char____gnu_cxx___normal_iterator_const_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_char_ptr__std_vector_char__std_allocator_char____ { let _noexcept = ::libcc2rs::NoExcept::new(); let this = (this.as_ptr() as *mut std___cpp2rust_flat_map_int__char__std_greater_int___std_vector_int__std_allocator_int____std_vector_char__std_allocator_char____false_ ); { temporary!(__tmp_53: RandomAccessIterator<i32> = ZeroInitialization::zero_init());temporary!(__tmp_54: RandomAccessIterator<libc::c_char> = ZeroInitialization::zero_init());return { let mut __v: std___cpp2rust_flat_iterator_int__char____gnu_cxx___normal_iterator_const_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_char_ptr__std_vector_char__std_allocator_char____  = ZeroInitialization::zero_init(); std___cpp2rust_flat_iterator_int__char____gnu_cxx___normal_iterator_const_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_char_ptr__std_vector_char__std_allocator_char____::constructor_2(&raw mut __v, ParameterObject::bind(temporary!(__tmp_53 = (( * this ) . c_ . keys ).begin() )) , ParameterObject::bind(temporary!(__tmp_54 = (( * this ) . c_ . values ).begin() )) ) ;
__v } } ;
} pub unsafe fn begin_16 ( this: LvalueRef<Const<Self>> , ) -> std___cpp2rust_flat_iterator_int__const_char____gnu_cxx___normal_iterator_const_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_const_char_ptr__std_vector_char__std_allocator_char____ { let _noexcept = ::libcc2rs::NoExcept::new(); let this = (this.as_ptr() as *const std___cpp2rust_flat_map_int__char__std_greater_int___std_vector_int__std_allocator_int____std_vector_char__std_allocator_char____false_ ); { temporary!(__tmp_55: RandomAccessIterator<i32> = ZeroInitialization::zero_init());temporary!(__tmp_56: RandomAccessIterator<libc::c_char> = ZeroInitialization::zero_init());return { let mut __v: std___cpp2rust_flat_iterator_int__const_char____gnu_cxx___normal_iterator_const_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_const_char_ptr__std_vector_char__std_allocator_char____  = ZeroInitialization::zero_init(); std___cpp2rust_flat_iterator_int__const_char____gnu_cxx___normal_iterator_const_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_const_char_ptr__std_vector_char__std_allocator_char____::constructor_2(&raw mut __v, ParameterObject::bind(temporary!(__tmp_55 = (( * this ) . c_ . keys ).begin() )) , ParameterObject::bind(temporary!(__tmp_56 = (( * this ) . c_ . values ).begin() )) ) ;
__v } } ;
} pub unsafe fn end_17 ( this: LvalueRef<Const<Self>> , ) -> std___cpp2rust_flat_iterator_int__const_char____gnu_cxx___normal_iterator_const_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_const_char_ptr__std_vector_char__std_allocator_char____ { let _noexcept = ::libcc2rs::NoExcept::new(); let this = (this.as_ptr() as *const std___cpp2rust_flat_map_int__char__std_greater_int___std_vector_int__std_allocator_int____std_vector_char__std_allocator_char____false_ ); { temporary!(__tmp_57: RandomAccessIterator<i32> = ZeroInitialization::zero_init());temporary!(__tmp_58: RandomAccessIterator<libc::c_char> = ZeroInitialization::zero_init());return { let mut __v: std___cpp2rust_flat_iterator_int__const_char____gnu_cxx___normal_iterator_const_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_const_char_ptr__std_vector_char__std_allocator_char____  = ZeroInitialization::zero_init(); std___cpp2rust_flat_iterator_int__const_char____gnu_cxx___normal_iterator_const_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_const_char_ptr__std_vector_char__std_allocator_char____::constructor_2(&raw mut __v, ParameterObject::bind(temporary!(__tmp_57 = (( * this ) . c_ . keys ).end() )) , ParameterObject::bind(temporary!(__tmp_58 = (( * this ) . c_ . values ).end() )) ) ;
__v } } ;
} pub unsafe fn size ( this: LvalueRef<Const<Self>> , ) -> usize { let this = (this.as_ptr() as *const std___cpp2rust_flat_map_int__char__std_greater_int___std_vector_int__std_allocator_int____std_vector_char__std_allocator_char____false_ ); return (( * this ) . c_ . keys ).size() ;
} pub unsafe fn insert_32 ( this: LvalueRef<Self> , value: RvalueRef<(i32, libc::c_char) >, ) -> std___cpp2rust_flat_iterator_int__char____gnu_cxx___normal_iterator_const_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_char_ptr__std_vector_char__std_allocator_char____ { let this = (this.as_ptr() as *mut std___cpp2rust_flat_map_int__char__std_greater_int___std_vector_int__std_allocator_int____std_vector_char__std_allocator_char____false_ ); let value = (value.as_ptr() as *mut (i32, libc::c_char) ); return ( { let _key: *mut i32  = & mut (( * value ) ).0 ; let _args: *mut libc::c_char  = & mut (( * value ) ).1 ; std___cpp2rust_flat_map_int__char__std_greater_int___std_vector_int__std_allocator_int____std_vector_char__std_allocator_char____false_::__insert_80_int_char ( LvalueRef::bind(this ) , RvalueRef ::bind ( _key ) , RvalueRef ::bind ( _args ) , ) } ) ;
} pub unsafe fn lower_bound_61 ( this: LvalueRef<Self> , key: LvalueRef<Const<i32 >>, ) -> std___cpp2rust_flat_iterator_int__char____gnu_cxx___normal_iterator_const_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_char_ptr__std_vector_char__std_allocator_char____ { let this = (this.as_ptr() as *mut std___cpp2rust_flat_map_int__char__std_greater_int___std_vector_int__std_allocator_int____std_vector_char__std_allocator_char____false_ ); let key = (key.as_ptr() as *const i32 ); return ( { let _it: std___cpp2rust_flat_iterator_int__char____gnu_cxx___normal_iterator_const_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_char_ptr__std_vector_char__std_allocator_char____  = std___cpp2rust_flat_map_int__char__std_greater_int___std_vector_int__std_allocator_int____std_vector_char__std_allocator_char____false_::begin_14 ( LvalueRef::bind(this ) , ) ; let _n: isize  = ( std___cpp2rust_flat_map_int__char__std_greater_int___std_vector_int__std_allocator_int____std_vector_char__std_allocator_char____false_::__lower_73_int ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind ( key ) , ) as isize ) ; operator_add_78 ( _it , _n , ) } ) ;
} pub unsafe fn upper_bound_65 ( this: LvalueRef<Self> , key: LvalueRef<Const<i32 >>, ) -> std___cpp2rust_flat_iterator_int__char____gnu_cxx___normal_iterator_const_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_char_ptr__std_vector_char__std_allocator_char____ { let this = (this.as_ptr() as *mut std___cpp2rust_flat_map_int__char__std_greater_int___std_vector_int__std_allocator_int____std_vector_char__std_allocator_char____false_ ); let key = (key.as_ptr() as *const i32 ); return ( { let _it: std___cpp2rust_flat_iterator_int__char____gnu_cxx___normal_iterator_const_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_char_ptr__std_vector_char__std_allocator_char____  = std___cpp2rust_flat_map_int__char__std_greater_int___std_vector_int__std_allocator_int____std_vector_char__std_allocator_char____false_::begin_14 ( LvalueRef::bind(this ) , ) ; let _n: isize  = ( std___cpp2rust_flat_map_int__char__std_greater_int___std_vector_int__std_allocator_int____std_vector_char__std_allocator_char____false_::__upper_74_int ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind ( key ) , ) as isize ) ; operator_add_78 ( _it , _n , ) } ) ;
} pub unsafe fn equal_range_69 ( this: LvalueRef<Self> , __return: *mut (std___cpp2rust_flat_iterator_int__char____gnu_cxx___normal_iterator_const_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_char_ptr__std_vector_char__std_allocator_char____, std___cpp2rust_flat_iterator_int__char____gnu_cxx___normal_iterator_const_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_char_ptr__std_vector_char__std_allocator_char____) , key: LvalueRef<Const<i32 >>, ) { let this = (this.as_ptr() as *mut std___cpp2rust_flat_map_int__char__std_greater_int___std_vector_int__std_allocator_int____std_vector_char__std_allocator_char____false_ ); let key = (key.as_ptr() as *const i32 ); __return .write ( ((std___cpp2rust_flat_map_int__char__std_greater_int___std_vector_int__std_allocator_int____std_vector_char__std_allocator_char____false_::lower_bound_61 ( LvalueRef::bind(this ) , LvalueRef ::bind ( key ) , ) ), (std___cpp2rust_flat_map_int__char__std_greater_int___std_vector_int__std_allocator_int____std_vector_char__std_allocator_char____false_::upper_bound_65 ( LvalueRef::bind(this ) , LvalueRef ::bind ( key ) , ) )) ) ;
return ;
;
} unsafe fn __sort ( this: LvalueRef<Self> , ) { let this = (this.as_ptr() as *mut std___cpp2rust_flat_map_int__char__std_greater_int___std_vector_int__std_allocator_int____std_vector_char__std_allocator_char____false_ ); object!(order, (CxxVector<u64> ), |order| ( { let _keys: *const CxxVector<i32>  = & ( * this ) . c_ . keys ; let _compare: *const std_greater_int_  = & ( * this ) . compare_ ; __cpp2rust_flat_order_63 ( order , LvalueRef ::bind ( _keys ) , LvalueRef ::bind ( _compare ) , ) } ) ); ;
;
__cpp2rust_flat_permute_69 ( LvalueRef ::bind ( & mut ( * this ) . c_ . keys ) , LvalueRef ::bind ( & order ) , ) ;
__cpp2rust_flat_permute_71 ( LvalueRef ::bind ( & mut ( * this ) . c_ . values ) , LvalueRef ::bind ( & order ) , ) ;
} pub unsafe fn constructor_16(this: *mut Self, _a0: RvalueRef<std___cpp2rust_flat_map_int__char__std_greater_int___std_vector_int__std_allocator_int____std_vector_char__std_allocator_char____false_ >, ) { let _a0 = (_a0.as_ptr() as *mut std___cpp2rust_flat_map_int__char__std_greater_int___std_vector_int__std_allocator_int____std_vector_char__std_allocator_char____false_ ); std___cpp2rust_flat_map_int__char__std_greater_int___std_vector_int___std_vector_char___false__containers::constructor_3(&raw mut (*this).c_, RvalueRef::bind(& mut ( * _a0 ) . c_ )) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).c_));
 } }); (&raw mut (*this).compare_).write(( * _a0 ) . compare_ ); } pub unsafe fn insert_36_const_struct_std_pair_int__char__ptr_0 ( this: LvalueRef<Self> , mut first : *const (i32, libc::c_char) , mut last : *const (i32, libc::c_char) , ) { let this = (this.as_ptr() as *mut std___cpp2rust_flat_map_int__char__std_greater_int___std_vector_int__std_allocator_int____std_vector_char__std_allocator_char____false_ ); 'loop_: while ( ( first ) != ( last ) ) { std___cpp2rust_flat_map_int__char__std_greater_int___std_vector_int__std_allocator_int____std_vector_char__std_allocator_char____false_::__append_76_const_struct_std_pair_int__char__ref ( LvalueRef::bind(this ) , LvalueRef ::bind ( & ( * first ) ) , ) ;
first .prefix_inc() ;
} std___cpp2rust_flat_map_int__char__std_greater_int___std_vector_int__std_allocator_int____std_vector_char__std_allocator_char____false_::__sort ( LvalueRef::bind(this ) , ) ;
} unsafe fn __lower_73_int ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<i32 >>, ) -> usize { let this = (this.as_ptr() as *const std___cpp2rust_flat_map_int__char__std_greater_int___std_vector_int__std_allocator_int____std_vector_char__std_allocator_char____false_ ); let key = (key.as_ptr() as *const i32 ); return ( { let _keys: *const CxxVector<i32>  = & ( * this ) . c_ . keys ; let _compare: *const std_greater_int_  = & ( * this ) . compare_ ; __cpp2rust_flat_bound_54 ( LvalueRef ::bind ( _keys ) , LvalueRef ::bind ( key ) , LvalueRef ::bind ( _compare ) , ) } ) ;
} unsafe fn __upper_74_int ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<i32 >>, ) -> usize { let this = (this.as_ptr() as *const std___cpp2rust_flat_map_int__char__std_greater_int___std_vector_int__std_allocator_int____std_vector_char__std_allocator_char____false_ ); let key = (key.as_ptr() as *const i32 ); return ( { let _keys: *const CxxVector<i32>  = & ( * this ) . c_ . keys ; let _compare: *const std_greater_int_  = & ( * this ) . compare_ ; __cpp2rust_flat_bound_53 ( LvalueRef ::bind ( _keys ) , LvalueRef ::bind ( key ) , LvalueRef ::bind ( _compare ) , ) } ) ;
} unsafe fn __append_76_const_struct_std_pair_int__char__ref ( this: LvalueRef<Self> , value: LvalueRef<Const<(i32, libc::c_char) >>, ) { let this = (this.as_ptr() as *mut std___cpp2rust_flat_map_int__char__std_greater_int___std_vector_int__std_allocator_int____std_vector_char__std_allocator_char____false_ ); let value = (value.as_ptr() as *const (i32, libc::c_char) ); object!(converted, ((i32, libc::c_char) ), |converted| Constructor::construct((converted), ((value ).bind_lvalue_const(),)) ); ;
;
{ temporary!(__tmp_59: RandomAccessIterator<i32> = ZeroInitialization::zero_init());CxxVector::insert((& mut ( * this ) . c_ . keys ).bind_lvalue(), (temporary!(__tmp_59, Constructor::construct((&raw mut __tmp_59), ((& mut ((( * this ) . c_ . keys ).end() )).bind_lvalue_const(),)) )).bind_parameter_object(), ((converted ).0 )) } ;
{ temporary!(__tmp_60: RandomAccessIterator<libc::c_char> = ZeroInitialization::zero_init());CxxVector::insert((& mut ( * this ) . c_ . values ).bind_lvalue(), (temporary!(__tmp_60, Constructor::construct((&raw mut __tmp_60), ((& mut ((( * this ) . c_ . values ).end() )).bind_lvalue_const(),)) )).bind_parameter_object(), ((converted ).1 )) } ;
} unsafe fn __insert_at_79_int_char ( this: LvalueRef<Self> , mut position : usize , key: RvalueRef<i32 >, args: RvalueRef<libc::c_char >, ) { let this = (this.as_ptr() as *mut std___cpp2rust_flat_map_int__char__std_greater_int___std_vector_int__std_allocator_int____std_vector_char__std_allocator_char____false_ ); let key = (key.as_ptr() as *mut i32 ); let args = (args.as_ptr() as *mut libc::c_char ); { temporary!(__tmp_62: RandomAccessIterator<i32> = ZeroInitialization::zero_init());temporary!(__tmp_61: RandomAccessIterator<i32> = ZeroInitialization::zero_init());CxxVector::emplace((& mut ( * this ) . c_ . keys ).bind_lvalue(), (temporary!(__tmp_61, Constructor::construct((&raw mut __tmp_61), ((temporary!(__tmp_62, Addition::addition((&raw mut __tmp_62), (& mut ((( * this ) . c_ . keys ).begin() )).bind_lvalue_const(), (&(( position as isize ) )).bind_lvalue_const()) )).bind_lvalue_const(),)) )).bind_parameter_object(), ( * key ) ) } ;
{ temporary!(__tmp_64: RandomAccessIterator<libc::c_char> = ZeroInitialization::zero_init());temporary!(__tmp_63: RandomAccessIterator<libc::c_char> = ZeroInitialization::zero_init());CxxVector::emplace((& mut ( * this ) . c_ . values ).bind_lvalue(), (temporary!(__tmp_63, Constructor::construct((&raw mut __tmp_63), ((temporary!(__tmp_64, Addition::addition((&raw mut __tmp_64), (& mut ((( * this ) . c_ . values ).begin() )).bind_lvalue_const(), (&(( position as isize ) )).bind_lvalue_const()) )).bind_lvalue_const(),)) )).bind_parameter_object(), ( * args ) ) } ;
} unsafe fn __insert_80_int_char ( this: LvalueRef<Self> , key: RvalueRef<i32 >, args: RvalueRef<libc::c_char >, ) -> std___cpp2rust_flat_iterator_int__char____gnu_cxx___normal_iterator_const_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_char_ptr__std_vector_char__std_allocator_char____ { let this = (this.as_ptr() as *mut std___cpp2rust_flat_map_int__char__std_greater_int___std_vector_int__std_allocator_int____std_vector_char__std_allocator_char____false_ ); let key = (key.as_ptr() as *mut i32 ); let args = (args.as_ptr() as *mut libc::c_char ); { let mut position : usize = std___cpp2rust_flat_map_int__char__std_greater_int___std_vector_int__std_allocator_int____std_vector_char__std_allocator_char____false_::__upper_74_int ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind ( key ) , ) ;
;
;
std___cpp2rust_flat_map_int__char__std_greater_int___std_vector_int__std_allocator_int____std_vector_char__std_allocator_char____false_::__insert_at_79_int_char ( LvalueRef::bind(this ) , position , RvalueRef ::bind ( key ) , RvalueRef ::bind ( args ) , ) ;
return ( { let _it: std___cpp2rust_flat_iterator_int__char____gnu_cxx___normal_iterator_const_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_char_ptr__std_vector_char__std_allocator_char____  = std___cpp2rust_flat_map_int__char__std_greater_int___std_vector_int__std_allocator_int____std_vector_char__std_allocator_char____false_::begin_14 ( LvalueRef::bind(this ) , ) ; operator_add_78 ( _it , ( position as isize ) , ) } ) ;
} panic!("ub: non-void function does not return a value") } }
impl std___cpp2rust_flat_map_int__int__std_less_int___std_vector_int__std_allocator_int____std_vector_int__std_allocator_int____true_ { pub unsafe fn constructor_5_1(this: *mut Self, mut first: std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ , mut last: std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ , compare: LvalueRef<Const<std_less_int_ >>, ) { let compare = (compare.as_ptr() as *const std_less_int_ ); std___cpp2rust_flat_map_int__int__std_less_int___std_vector_int___std_vector_int___true__containers::constructor_1(&raw mut (*this).c_) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).c_));
 } }); (&raw mut (*this).compare_).write(( * compare ) ); std___cpp2rust_flat_map_int__int__std_less_int___std_vector_int__std_allocator_int____std_vector_int__std_allocator_int____true_::insert_36_class_std___cpp2rust_tree_iterator_struct_std_pair_const_int__int___false__0 ( LvalueRef::bind(this ) , first , last , ) ;
} }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_flat_map_int__int__std_less_int___std_vector_int___std_vector_int___true__value_compare
{
    compare_: std_less_int_,
}
impl std___cpp2rust_flat_map_int__int__std_less_int___std_vector_int___std_vector_int___true__value_compare { }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct std___cpp2rust_flat_map_int__int__std_less_int___std_vector_int___std_vector_int___true__containers
{
    pub keys: CxxVector<i32>,
    pub values: CxxVector<i32>,
}
impl std___cpp2rust_flat_map_int__int__std_less_int___std_vector_int___std_vector_int___true__containers { pub unsafe fn constructor_3(this: *mut Self, _a0: RvalueRef<std___cpp2rust_flat_map_int__int__std_less_int___std_vector_int___std_vector_int___true__containers >, ) { let _a0 = (_a0.as_ptr() as *mut std___cpp2rust_flat_map_int__int__std_less_int___std_vector_int___std_vector_int___true__containers ); Constructor::construct((&raw mut (*this).keys), ((& mut ( * _a0 ) . keys ).bind_rvalue(),)) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).keys));
 } }); Constructor::construct((&raw mut (*this).values), ((& mut ( * _a0 ) . values ).bind_rvalue(),)) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).values));
 } }); } pub unsafe fn constructor_1(this: *mut Self, ) { Constructor::construct((&raw mut (*this).keys), ()) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).keys));
 } }); Constructor::construct((&raw mut (*this).values), ()) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).values));
 } }); } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct std___cpp2rust_flat_map_int__int__std_less_int___std_vector_int__std_allocator_int____std_vector_int__std_allocator_int____true_ { c_ : std___cpp2rust_flat_map_int__int__std_less_int___std_vector_int___std_vector_int___true__containers , compare_ : std_less_int_ , }
impl std___cpp2rust_flat_map_int__int__std_less_int___std_vector_int__std_allocator_int____std_vector_int__std_allocator_int____true_ { pub unsafe fn constructor_1(this: *mut Self, ) { std___cpp2rust_flat_map_int__int__std_less_int___std_vector_int___std_vector_int___true__containers::constructor_1(&raw mut (*this).c_) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).c_));
 } }); (&raw mut (*this).compare_).write(<std_less_int_ >::default() ); } pub unsafe fn constructor_8(this: *mut Self, values: ParameterObject<CxxInitializerList<(i32, i32)> >, compare: LvalueRef<Const<std_less_int_ >>, ) { let values = (values.as_ptr() as *mut CxxInitializerList<(i32, i32)> ); let compare = (compare.as_ptr() as *const std_less_int_ ); std___cpp2rust_flat_map_int__int__std_less_int___std_vector_int___std_vector_int___true__containers::constructor_1(&raw mut (*this).c_) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).c_));
 } }); (&raw mut (*this).compare_).write(( * compare ) ); ( { let _first: *const (i32, i32)  = (( * values ) ).begin() ; let _last: *const (i32, i32)  = (( * values ) ).end() ; std___cpp2rust_flat_map_int__int__std_less_int___std_vector_int__std_allocator_int____std_vector_int__std_allocator_int____true_::insert_36_const_struct_std_pair_int__int__ptr_0 ( LvalueRef::bind(this ) , _first , _last , ) } ) ;
} pub unsafe fn begin_16 ( this: LvalueRef<Const<Self>> , ) -> std___cpp2rust_flat_iterator_int__const_int____gnu_cxx___normal_iterator_const_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_const_int_ptr__std_vector_int__std_allocator_int____ { let _noexcept = ::libcc2rs::NoExcept::new(); let this = (this.as_ptr() as *const std___cpp2rust_flat_map_int__int__std_less_int___std_vector_int__std_allocator_int____std_vector_int__std_allocator_int____true_ ); { temporary!(__tmp_65: RandomAccessIterator<i32> = ZeroInitialization::zero_init());temporary!(__tmp_66: RandomAccessIterator<i32> = ZeroInitialization::zero_init());return { let mut __v: std___cpp2rust_flat_iterator_int__const_int____gnu_cxx___normal_iterator_const_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_const_int_ptr__std_vector_int__std_allocator_int____  = ZeroInitialization::zero_init(); std___cpp2rust_flat_iterator_int__const_int____gnu_cxx___normal_iterator_const_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_const_int_ptr__std_vector_int__std_allocator_int____::constructor_2(&raw mut __v, ParameterObject::bind(temporary!(__tmp_65 = (( * this ) . c_ . keys ).begin() )) , ParameterObject::bind(temporary!(__tmp_66 = (( * this ) . c_ . values ).begin() )) ) ;
__v } } ;
} pub unsafe fn end_17 ( this: LvalueRef<Const<Self>> , ) -> std___cpp2rust_flat_iterator_int__const_int____gnu_cxx___normal_iterator_const_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_const_int_ptr__std_vector_int__std_allocator_int____ { let _noexcept = ::libcc2rs::NoExcept::new(); let this = (this.as_ptr() as *const std___cpp2rust_flat_map_int__int__std_less_int___std_vector_int__std_allocator_int____std_vector_int__std_allocator_int____true_ ); { temporary!(__tmp_67: RandomAccessIterator<i32> = ZeroInitialization::zero_init());temporary!(__tmp_68: RandomAccessIterator<i32> = ZeroInitialization::zero_init());return { let mut __v: std___cpp2rust_flat_iterator_int__const_int____gnu_cxx___normal_iterator_const_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_const_int_ptr__std_vector_int__std_allocator_int____  = ZeroInitialization::zero_init(); std___cpp2rust_flat_iterator_int__const_int____gnu_cxx___normal_iterator_const_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_const_int_ptr__std_vector_int__std_allocator_int____::constructor_2(&raw mut __v, ParameterObject::bind(temporary!(__tmp_67 = (( * this ) . c_ . keys ).end() )) , ParameterObject::bind(temporary!(__tmp_68 = (( * this ) . c_ . values ).end() )) ) ;
__v } } ;
} pub unsafe fn size ( this: LvalueRef<Const<Self>> , ) -> usize { let this = (this.as_ptr() as *const std___cpp2rust_flat_map_int__int__std_less_int___std_vector_int__std_allocator_int____std_vector_int__std_allocator_int____true_ ); return (( * this ) . c_ . keys ).size() ;
} unsafe fn __sort ( this: LvalueRef<Self> , ) { let this = (this.as_ptr() as *mut std___cpp2rust_flat_map_int__int__std_less_int___std_vector_int__std_allocator_int____std_vector_int__std_allocator_int____true_ ); object!(order, (CxxVector<u64> ), |order| ( { let _keys: *const CxxVector<i32>  = & ( * this ) . c_ . keys ; let _compare: *const std_less_int_  = & ( * this ) . compare_ ; __cpp2rust_flat_order_64 ( order , LvalueRef ::bind ( _keys ) , LvalueRef ::bind ( _compare ) , ) } ) ); ;
;
__cpp2rust_flat_permute_69 ( LvalueRef ::bind ( & mut ( * this ) . c_ . keys ) , LvalueRef ::bind ( & order ) , ) ;
__cpp2rust_flat_permute_69 ( LvalueRef ::bind ( & mut ( * this ) . c_ . values ) , LvalueRef ::bind ( & order ) , ) ;
} pub unsafe fn constructor_16(this: *mut Self, _a0: RvalueRef<std___cpp2rust_flat_map_int__int__std_less_int___std_vector_int__std_allocator_int____std_vector_int__std_allocator_int____true_ >, ) { let _a0 = (_a0.as_ptr() as *mut std___cpp2rust_flat_map_int__int__std_less_int___std_vector_int__std_allocator_int____std_vector_int__std_allocator_int____true_ ); std___cpp2rust_flat_map_int__int__std_less_int___std_vector_int___std_vector_int___true__containers::constructor_3(&raw mut (*this).c_, RvalueRef::bind(& mut ( * _a0 ) . c_ )) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).c_));
 } }); (&raw mut (*this).compare_).write(( * _a0 ) . compare_ ); } pub unsafe fn insert_36_class_std___cpp2rust_tree_iterator_struct_std_pair_const_int__int___false__0 ( this: LvalueRef<Self> , mut first : std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ , mut last : std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ , ) { let this = (this.as_ptr() as *mut std___cpp2rust_flat_map_int__int__std_less_int___std_vector_int__std_allocator_int____std_vector_int__std_allocator_int____true_ ); 'loop_: while ! ( ( { let _a: *const std___cpp2rust_tree_iterator_std_pair_const_int__int___false_  = & first ; operator_eq_83 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( & last ) , ) } ) ) { std___cpp2rust_flat_map_int__int__std_less_int___std_vector_int__std_allocator_int____std_vector_int__std_allocator_int____true_::__append_76_struct_std_pair_const_int__int__ref ( LvalueRef::bind(this ) , LvalueRef ::bind ( & mut ( * ((std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ :: operator_deref ( LvalueRef::bind(&raw const first ) , ) ).as_ptr() as *mut (i32, i32) ) ) ) , ) ;
std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ :: operator_inc_6 ( LvalueRef::bind(&raw mut first ) , ) ;
} std___cpp2rust_flat_map_int__int__std_less_int___std_vector_int__std_allocator_int____std_vector_int__std_allocator_int____true_::__sort ( LvalueRef::bind(this ) , ) ;
} pub unsafe fn insert_36_const_struct_std_pair_int__int__ptr_0 ( this: LvalueRef<Self> , mut first : *const (i32, i32) , mut last : *const (i32, i32) , ) { let this = (this.as_ptr() as *mut std___cpp2rust_flat_map_int__int__std_less_int___std_vector_int__std_allocator_int____std_vector_int__std_allocator_int____true_ ); 'loop_: while ( ( first ) != ( last ) ) { std___cpp2rust_flat_map_int__int__std_less_int___std_vector_int__std_allocator_int____std_vector_int__std_allocator_int____true_::__append_76_const_struct_std_pair_int__int__ref ( LvalueRef::bind(this ) , LvalueRef ::bind ( & ( * first ) ) , ) ;
first .prefix_inc() ;
} std___cpp2rust_flat_map_int__int__std_less_int___std_vector_int__std_allocator_int____std_vector_int__std_allocator_int____true_::__sort ( LvalueRef::bind(this ) , ) ;
} unsafe fn __append_76_struct_std_pair_const_int__int__ref ( this: LvalueRef<Self> , value: LvalueRef<(i32, i32) >, ) { let this = (this.as_ptr() as *mut std___cpp2rust_flat_map_int__int__std_less_int___std_vector_int__std_allocator_int____std_vector_int__std_allocator_int____true_ ); let value = (value.as_ptr() as *mut (i32, i32) ); object!(converted, ((i32, i32) ), |converted| Constructor::construct((converted), ((value ).bind_lvalue(),)) ); ;
;
{ temporary!(__tmp_69: RandomAccessIterator<i32> = ZeroInitialization::zero_init());CxxVector::insert((& mut ( * this ) . c_ . keys ).bind_lvalue(), (temporary!(__tmp_69, Constructor::construct((&raw mut __tmp_69), ((& mut ((( * this ) . c_ . keys ).end() )).bind_lvalue_const(),)) )).bind_parameter_object(), ((converted ).0 )) } ;
{ temporary!(__tmp_70: RandomAccessIterator<i32> = ZeroInitialization::zero_init());CxxVector::insert((& mut ( * this ) . c_ . values ).bind_lvalue(), (temporary!(__tmp_70, Constructor::construct((&raw mut __tmp_70), ((& mut ((( * this ) . c_ . values ).end() )).bind_lvalue_const(),)) )).bind_parameter_object(), ((converted ).1 )) } ;
} unsafe fn __append_76_const_struct_std_pair_int__int__ref ( this: LvalueRef<Self> , value: LvalueRef<Const<(i32, i32) >>, ) { let this = (this.as_ptr() as *mut std___cpp2rust_flat_map_int__int__std_less_int___std_vector_int__std_allocator_int____std_vector_int__std_allocator_int____true_ ); let value = (value.as_ptr() as *const (i32, i32) ); object!(converted, ((i32, i32) ), |converted| Constructor::construct((converted), ((value ).bind_lvalue_const(),)) ); ;
;
{ temporary!(__tmp_71: RandomAccessIterator<i32> = ZeroInitialization::zero_init());CxxVector::insert((& mut ( * this ) . c_ . keys ).bind_lvalue(), (temporary!(__tmp_71, Constructor::construct((&raw mut __tmp_71), ((& mut ((( * this ) . c_ . keys ).end() )).bind_lvalue_const(),)) )).bind_parameter_object(), ((converted ).0 )) } ;
{ temporary!(__tmp_72: RandomAccessIterator<i32> = ZeroInitialization::zero_init());CxxVector::insert((& mut ( * this ) . c_ . values ).bind_lvalue(), (temporary!(__tmp_72, Constructor::construct((&raw mut __tmp_72), ((& mut ((( * this ) . c_ . values ).end() )).bind_lvalue_const(),)) )).bind_parameter_object(), ((converted ).1 )) } ;
} }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_flat_map_int__std_basic_string_char___std_less_int___std_deque_int___std_deque_std_basic_string_char____true__value_compare
{
    compare_: std_less_int_,
}
impl std___cpp2rust_flat_map_int__std_basic_string_char___std_less_int___std_deque_int___std_deque_std_basic_string_char____true__value_compare { }
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct std___cpp2rust_flat_map_int__std_basic_string_char___std_less_int___std_deque_int___std_deque_std_basic_string_char____true__containers { pub keys : std_deque_int__std_allocator_int__ , pub values : std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ , }
impl std___cpp2rust_flat_map_int__std_basic_string_char___std_less_int___std_deque_int___std_deque_std_basic_string_char____true__containers { pub unsafe fn constructor_2(this: *mut Self, _a0: LvalueRef<Const<std___cpp2rust_flat_map_int__std_basic_string_char___std_less_int___std_deque_int___std_deque_std_basic_string_char____true__containers >>, ) { let _a0 = (_a0.as_ptr() as *const std___cpp2rust_flat_map_int__std_basic_string_char___std_less_int___std_deque_int___std_deque_std_basic_string_char____true__containers ); std_deque_int__std_allocator_int__::constructor_7(&raw mut (*this).keys, LvalueRef::bind(& ( * _a0 ) . keys )) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).keys));
 } }); std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::constructor_7(&raw mut (*this).values, LvalueRef::bind(& ( * _a0 ) . values )) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).values));
 } }); } pub unsafe fn constructor_3(this: *mut Self, _a0: RvalueRef<std___cpp2rust_flat_map_int__std_basic_string_char___std_less_int___std_deque_int___std_deque_std_basic_string_char____true__containers >, ) { let _a0 = (_a0.as_ptr() as *mut std___cpp2rust_flat_map_int__std_basic_string_char___std_less_int___std_deque_int___std_deque_std_basic_string_char____true__containers ); std_deque_int__std_allocator_int__::constructor_9(&raw mut (*this).keys, RvalueRef::bind(& mut ( * _a0 ) . keys )) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).keys));
 } }); std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::constructor_9(&raw mut (*this).values, RvalueRef::bind(& mut ( * _a0 ) . values )) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).values));
 } }); } pub unsafe fn constructor_1(this: *mut Self, ) { std_deque_int__std_allocator_int__::constructor_1(&raw mut (*this).keys) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).keys));
 } }); std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::constructor_1(&raw mut (*this).values) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).values));
 } }); } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct std___cpp2rust_flat_map_int__std_basic_string_char__std_char_traits_char___std_allocator_char____std_less_int___std_deque_int__std_allocator_int____std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______true_ { c_ : std___cpp2rust_flat_map_int__std_basic_string_char___std_less_int___std_deque_int___std_deque_std_basic_string_char____true__containers , compare_ : std_less_int_ , }
impl std___cpp2rust_flat_map_int__std_basic_string_char__std_char_traits_char___std_allocator_char____std_less_int___std_deque_int__std_allocator_int____std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______true_ { pub unsafe fn constructor_1(this: *mut Self, ) { std___cpp2rust_flat_map_int__std_basic_string_char___std_less_int___std_deque_int___std_deque_std_basic_string_char____true__containers::constructor_1(&raw mut (*this).c_) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).c_));
 } }); (&raw mut (*this).compare_).write(<std_less_int_ >::default() ); } pub unsafe fn constructor_3(this: *mut Self, keys: ParameterObject<std_deque_int__std_allocator_int__ >, values: ParameterObject<std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ >, compare: LvalueRef<Const<std_less_int_ >>, ) { let keys = (keys.as_ptr() as *mut std_deque_int__std_allocator_int__ ); let values = (values.as_ptr() as *mut std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ ); let compare = (compare.as_ptr() as *const std_less_int_ ); { std_deque_int__std_allocator_int__::constructor_9(&raw mut (*&raw mut (*this).c_).keys, RvalueRef::bind(keys )) ;
std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::constructor_9(&raw mut (*&raw mut (*this).c_).values, RvalueRef::bind(values )) ;
} ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).c_));
 } }); (&raw mut (*this).compare_).write(( * compare ) ); std___cpp2rust_flat_map_int__std_basic_string_char__std_char_traits_char___std_allocator_char____std_less_int___std_deque_int__std_allocator_int____std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______true_::__sort ( LvalueRef::bind(this ) , ) ;
} pub unsafe fn begin_16 ( this: LvalueRef<Const<Self>> , ) -> std___cpp2rust_flat_iterator_int__const_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_deque_iterator_int__true___std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true__ { let _noexcept = ::libcc2rs::NoExcept::new(); let this = (this.as_ptr() as *const std___cpp2rust_flat_map_int__std_basic_string_char__std_char_traits_char___std_allocator_char____std_less_int___std_deque_int__std_allocator_int____std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______true_ ); return { let mut __v: std___cpp2rust_flat_iterator_int__const_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_deque_iterator_int__true___std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true__  = ZeroInitialization::zero_init(); std___cpp2rust_flat_iterator_int__const_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_deque_iterator_int__true___std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true__::constructor_2(&raw mut __v, std_deque_int__std_allocator_int__::cbegin ( LvalueRef::bind(&raw const ( * this ) . c_ . keys ) , ) , std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::cbegin ( LvalueRef::bind(&raw const ( * this ) . c_ . values ) , ) ) ;
__v } ;
} pub unsafe fn end_17 ( this: LvalueRef<Const<Self>> , ) -> std___cpp2rust_flat_iterator_int__const_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_deque_iterator_int__true___std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true__ { let _noexcept = ::libcc2rs::NoExcept::new(); let this = (this.as_ptr() as *const std___cpp2rust_flat_map_int__std_basic_string_char__std_char_traits_char___std_allocator_char____std_less_int___std_deque_int__std_allocator_int____std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______true_ ); return { let mut __v: std___cpp2rust_flat_iterator_int__const_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_deque_iterator_int__true___std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true__  = ZeroInitialization::zero_init(); std___cpp2rust_flat_iterator_int__const_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_deque_iterator_int__true___std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true__::constructor_2(&raw mut __v, std_deque_int__std_allocator_int__::cend ( LvalueRef::bind(&raw const ( * this ) . c_ . keys ) , ) , std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::cend ( LvalueRef::bind(&raw const ( * this ) . c_ . values ) , ) ) ;
__v } ;
} pub unsafe fn size ( this: LvalueRef<Const<Self>> , ) -> usize { let this = (this.as_ptr() as *const std___cpp2rust_flat_map_int__std_basic_string_char__std_char_traits_char___std_allocator_char____std_less_int___std_deque_int__std_allocator_int____std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______true_ ); return std_deque_int__std_allocator_int__::size ( LvalueRef::bind(&raw const ( * this ) . c_ . keys ) , ) ;
} pub unsafe fn keys ( this: LvalueRef<Const<Self>> , ) -> LvalueRef<Const<std_deque_int__std_allocator_int__ >> { let this = (this.as_ptr() as *const std___cpp2rust_flat_map_int__std_basic_string_char__std_char_traits_char___std_allocator_char____std_less_int___std_deque_int__std_allocator_int____std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______true_ ); return LvalueRef ::bind ( & ( * this ) . c_ . keys ) ;
} pub unsafe fn values ( this: LvalueRef<Const<Self>> , ) -> LvalueRef<Const<std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ >> { let this = (this.as_ptr() as *const std___cpp2rust_flat_map_int__std_basic_string_char__std_char_traits_char___std_allocator_char____std_less_int___std_deque_int__std_allocator_int____std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______true_ ); return LvalueRef ::bind ( & ( * this ) . c_ . values ) ;
} unsafe fn __sort ( this: LvalueRef<Self> , ) { let this = (this.as_ptr() as *mut std___cpp2rust_flat_map_int__std_basic_string_char__std_char_traits_char___std_allocator_char____std_less_int___std_deque_int__std_allocator_int____std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______true_ ); object!(order, (CxxVector<u64> ), |order| ( { let _keys: *const std_deque_int__std_allocator_int__  = & ( * this ) . c_ . keys ; let _compare: *const std_less_int_  = & ( * this ) . compare_ ; __cpp2rust_flat_order_65 ( order , LvalueRef ::bind ( _keys ) , LvalueRef ::bind ( _compare ) , ) } ) ); ;
;
__cpp2rust_flat_permute_73 ( LvalueRef ::bind ( & mut ( * this ) . c_ . keys ) , LvalueRef ::bind ( & order ) , ) ;
__cpp2rust_flat_permute_74 ( LvalueRef ::bind ( & mut ( * this ) . c_ . values ) , LvalueRef ::bind ( & order ) , ) ;
} pub unsafe fn constructor_15(this: *mut Self, _a0: LvalueRef<Const<std___cpp2rust_flat_map_int__std_basic_string_char__std_char_traits_char___std_allocator_char____std_less_int___std_deque_int__std_allocator_int____std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______true_ >>, ) { let _a0 = (_a0.as_ptr() as *const std___cpp2rust_flat_map_int__std_basic_string_char__std_char_traits_char___std_allocator_char____std_less_int___std_deque_int__std_allocator_int____std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______true_ ); std___cpp2rust_flat_map_int__std_basic_string_char___std_less_int___std_deque_int___std_deque_std_basic_string_char____true__containers::constructor_2(&raw mut (*this).c_, LvalueRef::bind(& ( * _a0 ) . c_ )) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).c_));
 } }); (&raw mut (*this).compare_).write(( * _a0 ) . compare_ ); } pub unsafe fn constructor_16(this: *mut Self, _a0: RvalueRef<std___cpp2rust_flat_map_int__std_basic_string_char__std_char_traits_char___std_allocator_char____std_less_int___std_deque_int__std_allocator_int____std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______true_ >, ) { let _a0 = (_a0.as_ptr() as *mut std___cpp2rust_flat_map_int__std_basic_string_char__std_char_traits_char___std_allocator_char____std_less_int___std_deque_int__std_allocator_int____std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______true_ ); std___cpp2rust_flat_map_int__std_basic_string_char___std_less_int___std_deque_int___std_deque_std_basic_string_char____true__containers::constructor_3(&raw mut (*this).c_, RvalueRef::bind(& mut ( * _a0 ) . c_ )) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).c_));
 } }); (&raw mut (*this).compare_).write(( * _a0 ) . compare_ ); } }
pub unsafe fn operator_cmp_84(
    a: LvalueRef<Const<std_flat_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int__std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______std_vector_int__std_allocator_int___ >>,
    b: LvalueRef<Const<std_flat_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int__std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______std_vector_int__std_allocator_int___ >>,
) -> libcc2rs::StrongOrdering {
    let a = (a.as_ptr() as *const std_flat_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int__std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______std_vector_int__std_allocator_int___ );
    let b = (b.as_ptr() as *const std_flat_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int__std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______std_vector_int__std_allocator_int___ );
    let mut size: usize = (({
        temporary!(__tmp_74: u64 = ZeroInitialization::zero_init());
        temporary!(__tmp_76: u64 = ZeroInitialization::zero_init());
        ( * match ((temporary!(__tmp_74 = ( std___cpp2rust_flat_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int__std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______std_vector_int__std_allocator_int____true_::size ( LvalueRef::bind(&raw const ( * a ) . __base ) , ) as u64 ) ) as *const u64 ), (temporary!(__tmp_76 = ( std___cpp2rust_flat_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int__std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______std_vector_int__std_allocator_int____true_::size ( LvalueRef::bind(&raw const ( * b ) . __base ) , ) as u64 ) ) as *const u64 ),) { (__tmp_73, __tmp_75,) => { {let __a: *const _ = (__tmp_73 ); let __b: *const _ = (__tmp_75 ); if LessThanComparable::is_less(__b.bind_lvalue_const(), __a.bind_lvalue_const()) { __b } else { __a }} } } )
    }) as usize);
    {
        let mut i: usize = 0_usize;
        'loop_: while ((i) < (size)) {
            'for_body: {
                let mut order: libcc2rs::StrongOrdering = ({
                    let _a: *const Vec<libc::c_char> = &(*((*a).__base.c_.keys).element((i)));
                    let _b: *const Vec<libc::c_char> = &(*((*b).__base.c_.keys).element((i)));
                    __cpp2rust_three_way_33(LvalueRef::bind(_a), LvalueRef::bind(_b))
                });
                if !(libcc2rs::is_eq((order))) {
                    return order;
                }
                order = ({
                    let _a: *const i32 = &(*((*a).__base.c_.values).element((i)));
                    let _b: *const i32 = &(*((*b).__base.c_.values).element((i)));
                    __cpp2rust_three_way_32(LvalueRef::bind(_a), LvalueRef::bind(_b))
                });
                if !(libcc2rs::is_eq((order))) {
                    return order;
                }
            }
            i.prefix_inc();
        }
    }
    return libcc2rs::StrongOrdering ::from(std::cmp::Ord::cmp(&(std___cpp2rust_flat_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int__std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______std_vector_int__std_allocator_int____true_::size ( LvalueRef::bind(&raw const ( * a ) . __base ) , ) ), &(std___cpp2rust_flat_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int__std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______std_vector_int__std_allocator_int____true_::size ( LvalueRef::bind(&raw const ( * b ) . __base ) , ) ))) ;
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Clone, VaArg, CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct std_flat_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int__std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______std_vector_int__std_allocator_int___ { pub __base : std___cpp2rust_flat_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int__std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______std_vector_int__std_allocator_int____true_ , }
impl Upcast<std___cpp2rust_flat_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int__std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______std_vector_int__std_allocator_int____true_> for std_flat_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int__std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______std_vector_int__std_allocator_int___ { unsafe fn upcast(__p: *mut std_flat_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int__std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______std_vector_int__std_allocator_int___ ) -> *mut std___cpp2rust_flat_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int__std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______std_vector_int__std_allocator_int____true_  { (base_ptr!(__p, __base) as *mut std___cpp2rust_flat_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int__std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______std_vector_int__std_allocator_int____true_ ) } }
impl Downcast<std_flat_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int__std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______std_vector_int__std_allocator_int___> for std___cpp2rust_flat_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int__std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______std_vector_int__std_allocator_int____true_ { unsafe fn downcast(__p: *mut std___cpp2rust_flat_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int__std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______std_vector_int__std_allocator_int____true_ ) -> *mut std_flat_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int__std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______std_vector_int__std_allocator_int___  { (derived_ptr!(__p, std_flat_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int__std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______std_vector_int__std_allocator_int___, __base) as *mut std_flat_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int__std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______std_vector_int__std_allocator_int___ ) } }
impl std_flat_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int__std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______std_vector_int__std_allocator_int___ { pub unsafe fn constructor_1(this: *mut Self, ) { std___cpp2rust_flat_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int__std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______std_vector_int__std_allocator_int____true_::constructor_1(&raw mut (*this).__base) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
 } }); } pub unsafe fn operator_index_4 ( this: LvalueRef<Self> , key: RvalueRef<Vec<libc::c_char> >, ) -> LvalueRef<i32 > { let this = (this.as_ptr() as *mut std_flat_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int__std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______std_vector_int__std_allocator_int___ ); let key = (key.as_ptr() as *mut Vec<libc::c_char> ); return LvalueRef ::bind ( { temporary!(__tmp_78: (u64, bool) = ZeroInitialization::zero_init());& mut (*match ({ ( ( ((*temporary!(__tmp_78, std_flat_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int__std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______std_vector_int__std_allocator_int___::__try_emplace_20_class_std_basic_string_char_ ( LvalueRef::bind(this ) , &raw mut __tmp_78 , RvalueRef ::bind ( key ) , ) ) ) ).0 ) as usize )  },) { (mut __tmp_77,) => { &mut *(( * this ) . __base . c_ . values ).element((__tmp_77 )) } }) } ) ;
} pub unsafe fn at_6 ( this: LvalueRef<Self> , key: LvalueRef<Const<Vec<libc::c_char> >>, ) -> LvalueRef<i32 > { let this = (this.as_ptr() as *mut std_flat_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int__std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______std_vector_int__std_allocator_int___ ); let key = (key.as_ptr() as *const Vec<libc::c_char> ); return LvalueRef ::bind ( & mut (*match ({ std_flat_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int__std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______std_vector_int__std_allocator_int___::__at_19_class_std_basic_string_char_ ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind ( key ) , )  },) { (mut __tmp_79,) => { &mut *(( * this ) . __base . c_ . values ).element((__tmp_79 )) } }) ) ;
} unsafe fn __result ( this: LvalueRef<Self> , __return: *mut (std___cpp2rust_flat_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____int____gnu_cxx___normal_iterator_const_std_basic_string_char__std_char_traits_char___std_allocator_char___ptr__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_________gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____, bool) , result: LvalueRef<Const<(u64, bool) >>, ) { let this = (this.as_ptr() as *mut std_flat_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int__std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______std_vector_int__std_allocator_int___ ); let result = (result.as_ptr() as *const (u64, bool) ); __return .write ( ((( { let _it: std___cpp2rust_flat_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____int____gnu_cxx___normal_iterator_const_std_basic_string_char__std_char_traits_char___std_allocator_char___ptr__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_________gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____  = std___cpp2rust_flat_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int__std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______std_vector_int__std_allocator_int____true_::begin_14 ( LvalueRef::bind(&raw mut ( * this ) . __base ) , ) ; operator_add_75 ( _it , ( ( (( * result ) ).0 ) as isize ) , ) } ) ), ((( * result ) ).1 )) ) ;
return ;
;
} pub unsafe fn constructor_4(this: *mut Self, _a0: RvalueRef<std_flat_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int__std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______std_vector_int__std_allocator_int___ >, ) { let _a0 = (_a0.as_ptr() as *mut std_flat_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int__std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______std_vector_int__std_allocator_int___ ); std___cpp2rust_flat_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int__std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______std_vector_int__std_allocator_int____true_::constructor_16(&raw mut (*this).__base, RvalueRef::bind(& mut ( * _a0 ) . __base )) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
 } }); } pub unsafe fn constructor_12(this: *mut Self, __a0: ParameterObject<CxxInitializerList<(Vec<libc::c_char>, i32)> >, __a1: LvalueRef<Const<std_less_std_basic_string_char__std_char_traits_char___std_allocator_char___ >>, ) { let __a0 = (__a0.as_ptr() as *mut CxxInitializerList<(Vec<libc::c_char>, i32)> ); let __a1 = (__a1.as_ptr() as *const std_less_std_basic_string_char__std_char_traits_char___std_allocator_char___ ); { temporary!(__tmp_80: CxxInitializerList<(Vec<libc::c_char>, i32)> = ZeroInitialization::zero_init());std___cpp2rust_flat_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int__std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______std_vector_int__std_allocator_int____true_::constructor_8(&raw mut (*this).__base, ParameterObject::bind(temporary!(__tmp_80 = ( * __a0 ) .clone() )) , LvalueRef::bind(__a1 )) } ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
 } }); } pub unsafe fn try_emplace_11_int ( this: LvalueRef<Self> , __return: *mut (std___cpp2rust_flat_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____int____gnu_cxx___normal_iterator_const_std_basic_string_char__std_char_traits_char___std_allocator_char___ptr__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_________gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____, bool) , key: RvalueRef<Vec<libc::c_char> >, args: RvalueRef<i32 >, ) { let this = (this.as_ptr() as *mut std_flat_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int__std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______std_vector_int__std_allocator_int___ ); let key = (key.as_ptr() as *mut Vec<libc::c_char> ); let args = (args.as_ptr() as *mut i32 ); { temporary!(__tmp_81: (u64, bool) = ZeroInitialization::zero_init());( { temporary!(__tmp_81, std_flat_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int__std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______std_vector_int__std_allocator_int___::__try_emplace_20_class_std_basic_string_char__int ( LvalueRef::bind(this ) , &raw mut __tmp_81 , RvalueRef ::bind ( key ) , RvalueRef ::bind ( args ) , ) ); std_flat_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int__std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______std_vector_int__std_allocator_int___::__result ( LvalueRef::bind(this ) , __return , LvalueRef ::bind ( & mut __tmp_81 ) , ) } ) } ;
return ;
;
} pub unsafe fn insert_or_assign_15_int ( this: LvalueRef<Self> , __return: *mut (std___cpp2rust_flat_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____int____gnu_cxx___normal_iterator_const_std_basic_string_char__std_char_traits_char___std_allocator_char___ptr__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_________gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____, bool) , key: RvalueRef<Vec<libc::c_char> >, value: RvalueRef<i32 >, ) { let this = (this.as_ptr() as *mut std_flat_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int__std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______std_vector_int__std_allocator_int___ ); let key = (key.as_ptr() as *mut Vec<libc::c_char> ); let value = (value.as_ptr() as *mut i32 ); { temporary!(__tmp_82: (u64, bool) = ZeroInitialization::zero_init());( { temporary!(__tmp_82, std_flat_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int__std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______std_vector_int__std_allocator_int___::__insert_or_assign_21_class_std_basic_string_char__int ( LvalueRef::bind(this ) , &raw mut __tmp_82 , RvalueRef ::bind ( key ) , RvalueRef ::bind ( value ) , ) ); std_flat_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int__std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______std_vector_int__std_allocator_int___::__result ( LvalueRef::bind(this ) , __return , LvalueRef ::bind ( & mut __tmp_82 ) , ) } ) } ;
return ;
;
} unsafe fn __at_19_class_std_basic_string_char_ ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<Vec<libc::c_char> >>, ) -> usize { let this = (this.as_ptr() as *const std_flat_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int__std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______std_vector_int__std_allocator_int___ ); let key = (key.as_ptr() as *const Vec<libc::c_char> ); let mut position : usize = std___cpp2rust_flat_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int__std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______std_vector_int__std_allocator_int____true_::__find_75_class_std_basic_string_char_ ( LvalueRef::bind(&raw const ( * this ) . __base ) , LvalueRef ::bind ( key ) , ) ;
;
;
if ( ( position ) == ( std___cpp2rust_flat_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int__std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______std_vector_int__std_allocator_int____true_::size ( LvalueRef::bind(&raw const ( * this ) . __base ) , ) ) ) { ::libcc2rs::throw_unsafe({ let __p: *mut std_out_of_range  = Box::leak(Box::new(<std_out_of_range >::zero_init())); std_out_of_range::constructor_2(__p, c"flat_map::at" .as_ptr() ) ;
__p } , "out_of_range", [("St12out_of_range", |__p| Box::new(__p)), ("St11logic_error", |__p| Box::new((base_ptr!(__p, __base) as *mut std_logic_error ))), ("St9exception", |__p| Box::new((base_ptr!(__p, __base.__base) as *mut std_exception ))), ]) ;
} return position ;
} unsafe fn __try_emplace_20_class_std_basic_string_char_ ( this: LvalueRef<Self> , __return: *mut (u64, bool) , key: RvalueRef<Vec<libc::c_char> >, ) { let this = (this.as_ptr() as *mut std_flat_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int__std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______std_vector_int__std_allocator_int___ ); let key = (key.as_ptr() as *mut Vec<libc::c_char> ); let mut position : usize = std___cpp2rust_flat_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int__std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______std_vector_int__std_allocator_int____true_::__lower_73_class_std_basic_string_char_ ( LvalueRef::bind(&raw const ( * this ) . __base ) , LvalueRef ::bind ( key ) , ) ;
;
;
if ( ( ( position ) < ( std___cpp2rust_flat_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int__std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______std_vector_int__std_allocator_int____true_::size ( LvalueRef::bind(&raw const ( * this ) . __base ) , ) ) ) ) && ( ! ( ( { let _b: *const Vec<libc::c_char>  = & (*(( * this ) . __base . c_ . keys ).element((position ))) ; std_less_std_basic_string_char__std_char_traits_char___std_allocator_char___ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . __base . compare_ ) , LvalueRef ::bind ( key ) , LvalueRef ::bind ( _b ) , ) } ) ) ) { __return .write ( ((( position as u64 ) ), (false )) ) ;
return ;
;
} std___cpp2rust_flat_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int__std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______std_vector_int__std_allocator_int____true_::__insert_at_79_class_std_basic_string_char_ ( LvalueRef::bind(&raw mut ( * this ) . __base ) , position , RvalueRef ::bind ( key ) , ) ;
__return .write ( ((( position as u64 ) ), (true )) ) ;
return ;
;
} unsafe fn __try_emplace_20_class_std_basic_string_char__int ( this: LvalueRef<Self> , __return: *mut (u64, bool) , key: RvalueRef<Vec<libc::c_char> >, args: RvalueRef<i32 >, ) { let this = (this.as_ptr() as *mut std_flat_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int__std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______std_vector_int__std_allocator_int___ ); let key = (key.as_ptr() as *mut Vec<libc::c_char> ); let args = (args.as_ptr() as *mut i32 ); let mut position : usize = std___cpp2rust_flat_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int__std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______std_vector_int__std_allocator_int____true_::__lower_73_class_std_basic_string_char_ ( LvalueRef::bind(&raw const ( * this ) . __base ) , LvalueRef ::bind ( key ) , ) ;
;
;
if ( ( ( position ) < ( std___cpp2rust_flat_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int__std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______std_vector_int__std_allocator_int____true_::size ( LvalueRef::bind(&raw const ( * this ) . __base ) , ) ) ) ) && ( ! ( ( { let _b: *const Vec<libc::c_char>  = & (*(( * this ) . __base . c_ . keys ).element((position ))) ; std_less_std_basic_string_char__std_char_traits_char___std_allocator_char___ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . __base . compare_ ) , LvalueRef ::bind ( key ) , LvalueRef ::bind ( _b ) , ) } ) ) ) { __return .write ( ((( position as u64 ) ), (false )) ) ;
return ;
;
} std___cpp2rust_flat_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int__std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______std_vector_int__std_allocator_int____true_::__insert_at_79_class_std_basic_string_char__int ( LvalueRef::bind(&raw mut ( * this ) . __base ) , position , RvalueRef ::bind ( key ) , RvalueRef ::bind ( args ) , ) ;
__return .write ( ((( position as u64 ) ), (true )) ) ;
return ;
;
} unsafe fn __insert_or_assign_21_class_std_basic_string_char__int ( this: LvalueRef<Self> , __return: *mut (u64, bool) , key: RvalueRef<Vec<libc::c_char> >, value: RvalueRef<i32 >, ) { let this = (this.as_ptr() as *mut std_flat_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int__std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______std_vector_int__std_allocator_int___ ); let key = (key.as_ptr() as *mut Vec<libc::c_char> ); let value = (value.as_ptr() as *mut i32 ); object!(result, ((u64, bool) ), |result| std_flat_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int__std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______std_vector_int__std_allocator_int___::__try_emplace_20_class_std_basic_string_char__int ( LvalueRef::bind(this ) , result , RvalueRef ::bind ( key ) , RvalueRef ::bind ( value ) , ) ); ;
;
if ! ( (result ).1 ) { (*(( * this ) . __base . c_ . values ).element((( ( (result ).0 ) as usize ) ))) = ( * value ) ;
} Constructor::construct((__return), ((& mut result ).bind_rvalue(),)) ;
return ;
;
} pub unsafe fn __erase_if_23_class__lambda_at_flat_containers_cpp_46_33_ ( this: LvalueRef<Self> , pred: LvalueRef<FnPtr<Generic> >, ) -> usize { let this = (this.as_ptr() as *mut std_flat_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int__std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______std_vector_int__std_allocator_int___ ); let pred = (pred.as_ptr() as *mut FnPtr<Generic> ); let mut kept : usize = 0_usize ;
;
;
let mut size : usize = std___cpp2rust_flat_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int__std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______std_vector_int__std_allocator_int____true_::size ( LvalueRef::bind(&raw const ( * this ) . __base ) , ) ;
;
;
{ let mut i : usize = 0_usize ;
;
;
'loop_: while ( ( i ) < ( size ) ) { 'for_body: { if { temporary!(__tmp_83: (LvalueRef<Const<Vec<libc::c_char> >>, LvalueRef<Const<i32 >>) = ZeroInitialization::zero_init());! ( ( { temporary!(__tmp_83 = ((&mut *(( * this ) . __base . c_ . keys ).element((i )) ).bind_lvalue_const(), (&mut *(( * this ) . __base . c_ . values ).element((i )) ).bind_lvalue_const()) ); ( * pred ) .spec::<fn(LvalueRef<Const<(LvalueRef<Const<Vec<libc::c_char> >>, LvalueRef<Const<i32 >>) >>,) -> bool >(0) .call ( LvalueRef ::bind ( & mut __tmp_83 ) , ) } ) ) } { if ( ( kept ) != ( i ) ) { match ((&mut *(( * this ) . __base . c_ . keys ).element((kept ))  as *mut Vec<libc::c_char> ), (&mut *(( * this ) . __base . c_ . keys ).element((i ))  as *mut Vec<libc::c_char> ),) { (__tmp_84, __tmp_85,) => { {( * __tmp_84 ) = std::mem::replace((&mut ( * __tmp_85 ) ), vec![0]) ;
} } } ;
(*(( * this ) . __base . c_ . values ).element((kept ))) = (*(( * this ) . __base . c_ . values ).element((i ))) ;
} kept .prefix_inc() ;
} } i .prefix_inc() ;
} } ( { let _position: usize  = kept ; let _count: usize  = ( size ) . wrapping_sub ( kept ) ; std___cpp2rust_flat_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int__std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______std_vector_int__std_allocator_int____true_::__erase ( LvalueRef::bind(&raw mut ( * this ) . __base ) , _position , _count , ) } ) ;
return ( size ) . wrapping_sub ( kept ) ;
} }
pub unsafe fn operator_eq_85(
    a: LvalueRef<Const<std_flat_map_int__int__std_less_int___std_vector_int__std_allocator_int____std_vector_int__std_allocator_int___ >>,
    b: LvalueRef<Const<std_flat_map_int__int__std_less_int___std_vector_int__std_allocator_int____std_vector_int__std_allocator_int___ >>,
) -> bool {
    let a = (a.as_ptr() as *const std_flat_map_int__int__std_less_int___std_vector_int__std_allocator_int____std_vector_int__std_allocator_int___ );
    let b = (b.as_ptr() as *const std_flat_map_int__int__std_less_int___std_vector_int__std_allocator_int____std_vector_int__std_allocator_int___ );
    return (Cpp17EqualityComparable::is_equal(
        (&(*a).__base.c_.keys).bind_lvalue_const(),
        (&(*b).__base.c_.keys).bind_lvalue_const(),
    )) && (Cpp17EqualityComparable::is_equal(
        (&(*a).__base.c_.values).bind_lvalue_const(),
        (&(*b).__base.c_.values).bind_lvalue_const(),
    ));
}
pub unsafe fn operator_cmp_86(
    a: LvalueRef<Const<std_flat_map_int__int__std_less_int___std_vector_int__std_allocator_int____std_vector_int__std_allocator_int___ >>,
    b: LvalueRef<Const<std_flat_map_int__int__std_less_int___std_vector_int__std_allocator_int____std_vector_int__std_allocator_int___ >>,
) -> libcc2rs::StrongOrdering {
    let a = (a.as_ptr() as *const std_flat_map_int__int__std_less_int___std_vector_int__std_allocator_int____std_vector_int__std_allocator_int___ );
    let b = (b.as_ptr() as *const std_flat_map_int__int__std_less_int___std_vector_int__std_allocator_int____std_vector_int__std_allocator_int___ );
    let mut size: usize = (({
        temporary!(__tmp_87: u64 = ZeroInitialization::zero_init());
        temporary!(__tmp_89: u64 = ZeroInitialization::zero_init());
        ( * match ((temporary!(__tmp_87 = ( std___cpp2rust_flat_map_int__int__std_less_int___std_vector_int__std_allocator_int____std_vector_int__std_allocator_int____true_::size ( LvalueRef::bind(&raw const ( * a ) . __base ) , ) as u64 ) ) as *const u64 ), (temporary!(__tmp_89 = ( std___cpp2rust_flat_map_int__int__std_less_int___std_vector_int__std_allocator_int____std_vector_int__std_allocator_int____true_::size ( LvalueRef::bind(&raw const ( * b ) . __base ) , ) as u64 ) ) as *const u64 ),) { (__tmp_86, __tmp_88,) => { {let __a: *const _ = (__tmp_86 ); let __b: *const _ = (__tmp_88 ); if LessThanComparable::is_less(__b.bind_lvalue_const(), __a.bind_lvalue_const()) { __b } else { __a }} } } )
    }) as usize);
    {
        let mut i: usize = 0_usize;
        'loop_: while ((i) < (size)) {
            'for_body: {
                let mut order: libcc2rs::StrongOrdering = ({
                    let _a: *const i32 = &(*((*a).__base.c_.keys).element((i)));
                    let _b: *const i32 = &(*((*b).__base.c_.keys).element((i)));
                    __cpp2rust_three_way_32(LvalueRef::bind(_a), LvalueRef::bind(_b))
                });
                if !(libcc2rs::is_eq((order))) {
                    return order;
                }
                order = ({
                    let _a: *const i32 = &(*((*a).__base.c_.values).element((i)));
                    let _b: *const i32 = &(*((*b).__base.c_.values).element((i)));
                    __cpp2rust_three_way_32(LvalueRef::bind(_a), LvalueRef::bind(_b))
                });
                if !(libcc2rs::is_eq((order))) {
                    return order;
                }
            }
            i.prefix_inc();
        }
    }
    return libcc2rs::StrongOrdering ::from(std::cmp::Ord::cmp(&(std___cpp2rust_flat_map_int__int__std_less_int___std_vector_int__std_allocator_int____std_vector_int__std_allocator_int____true_::size ( LvalueRef::bind(&raw const ( * a ) . __base ) , ) ), &(std___cpp2rust_flat_map_int__int__std_less_int___std_vector_int__std_allocator_int____std_vector_int__std_allocator_int____true_::size ( LvalueRef::bind(&raw const ( * b ) . __base ) , ) ))) ;
}
pub unsafe fn swap_87(
    a: LvalueRef<std_flat_map_int__int__std_less_int___std_vector_int__std_allocator_int____std_vector_int__std_allocator_int___ >,
    b: LvalueRef<std_flat_map_int__int__std_less_int___std_vector_int__std_allocator_int____std_vector_int__std_allocator_int___ >,
) {
    let a = (a.as_ptr() as *mut std_flat_map_int__int__std_less_int___std_vector_int__std_allocator_int____std_vector_int__std_allocator_int___ );
    let b = (b.as_ptr() as *mut std_flat_map_int__int__std_less_int___std_vector_int__std_allocator_int____std_vector_int__std_allocator_int___ );
    std_flat_map_int__int__std_less_int___std_vector_int__std_allocator_int____std_vector_int__std_allocator_int___::swap ( LvalueRef::bind(&raw mut ( * a ) ) , LvalueRef ::bind ( b ) , ) ;
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Clone, VaArg, CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct std_flat_map_int__int__std_less_int___std_vector_int__std_allocator_int____std_vector_int__std_allocator_int___ { pub __base : std___cpp2rust_flat_map_int__int__std_less_int___std_vector_int__std_allocator_int____std_vector_int__std_allocator_int____true_ , }
impl Upcast<std___cpp2rust_flat_map_int__int__std_less_int___std_vector_int__std_allocator_int____std_vector_int__std_allocator_int____true_> for std_flat_map_int__int__std_less_int___std_vector_int__std_allocator_int____std_vector_int__std_allocator_int___ { unsafe fn upcast(__p: *mut std_flat_map_int__int__std_less_int___std_vector_int__std_allocator_int____std_vector_int__std_allocator_int___ ) -> *mut std___cpp2rust_flat_map_int__int__std_less_int___std_vector_int__std_allocator_int____std_vector_int__std_allocator_int____true_  { (base_ptr!(__p, __base) as *mut std___cpp2rust_flat_map_int__int__std_less_int___std_vector_int__std_allocator_int____std_vector_int__std_allocator_int____true_ ) } }
impl Downcast<std_flat_map_int__int__std_less_int___std_vector_int__std_allocator_int____std_vector_int__std_allocator_int___> for std___cpp2rust_flat_map_int__int__std_less_int___std_vector_int__std_allocator_int____std_vector_int__std_allocator_int____true_ { unsafe fn downcast(__p: *mut std___cpp2rust_flat_map_int__int__std_less_int___std_vector_int__std_allocator_int____std_vector_int__std_allocator_int____true_ ) -> *mut std_flat_map_int__int__std_less_int___std_vector_int__std_allocator_int____std_vector_int__std_allocator_int___  { (derived_ptr!(__p, std_flat_map_int__int__std_less_int___std_vector_int__std_allocator_int____std_vector_int__std_allocator_int___, __base) as *mut std_flat_map_int__int__std_less_int___std_vector_int__std_allocator_int____std_vector_int__std_allocator_int___ ) } }
impl std_flat_map_int__int__std_less_int___std_vector_int__std_allocator_int____std_vector_int__std_allocator_int___ { pub unsafe fn constructor_1(this: *mut Self, ) { std___cpp2rust_flat_map_int__int__std_less_int___std_vector_int__std_allocator_int____std_vector_int__std_allocator_int____true_::constructor_1(&raw mut (*this).__base) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
 } }); } pub unsafe fn swap ( this: LvalueRef<Self> , other: LvalueRef<std_flat_map_int__int__std_less_int___std_vector_int__std_allocator_int____std_vector_int__std_allocator_int___ >, ) { let this = (this.as_ptr() as *mut std_flat_map_int__int__std_less_int___std_vector_int__std_allocator_int____std_vector_int__std_allocator_int___ ); let other = (other.as_ptr() as *mut std_flat_map_int__int__std_less_int___std_vector_int__std_allocator_int____std_vector_int__std_allocator_int___ ); swap((& mut ( * this ) . __base . c_ . keys ).bind_lvalue(), (& mut ( * other ) . __base . c_ . keys ).bind_lvalue()) ;
swap((& mut ( * this ) . __base . c_ . values ).bind_lvalue(), (& mut ( * other ) . __base . c_ . values ).bind_lvalue()) ;
swap((& mut ( * this ) . __base . compare_ ).bind_lvalue(), (& mut ( * other ) . __base . compare_ ).bind_lvalue()) ;
} pub unsafe fn constructor_4(this: *mut Self, _a0: RvalueRef<std_flat_map_int__int__std_less_int___std_vector_int__std_allocator_int____std_vector_int__std_allocator_int___ >, ) { let _a0 = (_a0.as_ptr() as *mut std_flat_map_int__int__std_less_int___std_vector_int__std_allocator_int____std_vector_int__std_allocator_int___ ); std___cpp2rust_flat_map_int__int__std_less_int___std_vector_int__std_allocator_int____std_vector_int__std_allocator_int____true_::constructor_16(&raw mut (*this).__base, RvalueRef::bind(& mut ( * _a0 ) . __base )) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
 } }); } pub unsafe fn constructor_9(this: *mut Self, mut __a0: std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ , mut __a1: std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ , __a2: LvalueRef<Const<std_less_int_ >>, ) { let __a2 = (__a2.as_ptr() as *const std_less_int_ ); std___cpp2rust_flat_map_int__int__std_less_int___std_vector_int__std_allocator_int____std_vector_int__std_allocator_int____true_::constructor_5_1(&raw mut (*this).__base, __a0 , __a1 , LvalueRef::bind(__a2 )) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
 } }); } pub unsafe fn constructor_12(this: *mut Self, __a0: ParameterObject<CxxInitializerList<(i32, i32)> >, __a1: LvalueRef<Const<std_less_int_ >>, ) { let __a0 = (__a0.as_ptr() as *mut CxxInitializerList<(i32, i32)> ); let __a1 = (__a1.as_ptr() as *const std_less_int_ ); { temporary!(__tmp_90: CxxInitializerList<(i32, i32)> = ZeroInitialization::zero_init());std___cpp2rust_flat_map_int__int__std_less_int___std_vector_int__std_allocator_int____std_vector_int__std_allocator_int____true_::constructor_8(&raw mut (*this).__base, ParameterObject::bind(temporary!(__tmp_90 = ( * __a0 ) .clone() )) , LvalueRef::bind(__a1 )) } ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
 } }); } }
pub unsafe fn operator_cmp_88(
    a: LvalueRef<Const<std_flat_map_int__std_basic_string_char__std_char_traits_char___std_allocator_char____std_less_int___std_deque_int__std_allocator_int____std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____ >>,
    b: LvalueRef<Const<std_flat_map_int__std_basic_string_char__std_char_traits_char___std_allocator_char____std_less_int___std_deque_int__std_allocator_int____std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____ >>,
) -> libcc2rs::StrongOrdering {
    let a = (a.as_ptr() as *const std_flat_map_int__std_basic_string_char__std_char_traits_char___std_allocator_char____std_less_int___std_deque_int__std_allocator_int____std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____ );
    let b = (b.as_ptr() as *const std_flat_map_int__std_basic_string_char__std_char_traits_char___std_allocator_char____std_less_int___std_deque_int__std_allocator_int____std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____ );
    let mut size: usize = (({
        temporary!(__tmp_92: u64 = ZeroInitialization::zero_init());
        temporary!(__tmp_94: u64 = ZeroInitialization::zero_init());
        ( * match ((temporary!(__tmp_92 = ( std___cpp2rust_flat_map_int__std_basic_string_char__std_char_traits_char___std_allocator_char____std_less_int___std_deque_int__std_allocator_int____std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______true_::size ( LvalueRef::bind(&raw const ( * a ) . __base ) , ) as u64 ) ) as *const u64 ), (temporary!(__tmp_94 = ( std___cpp2rust_flat_map_int__std_basic_string_char__std_char_traits_char___std_allocator_char____std_less_int___std_deque_int__std_allocator_int____std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______true_::size ( LvalueRef::bind(&raw const ( * b ) . __base ) , ) as u64 ) ) as *const u64 ),) { (__tmp_91, __tmp_93,) => { {let __a: *const _ = (__tmp_91 ); let __b: *const _ = (__tmp_93 ); if LessThanComparable::is_less(__b.bind_lvalue_const(), __a.bind_lvalue_const()) { __b } else { __a }} } } )
    }) as usize);
    {
        let mut i: usize = 0_usize;
        'loop_: while ((i) < (size)) {
            'for_body: {
                let mut order: libcc2rs::StrongOrdering = ({
                    let _a: *const i32 = &(*((std_deque_int__std_allocator_int__::operator_index_38(
                        LvalueRef::bind(&raw const (*a).__base.c_.keys),
                        i,
                    ))
                    .as_ptr() as *const i32));
                    let _b: *const i32 = &(*((std_deque_int__std_allocator_int__::operator_index_38(
                        LvalueRef::bind(&raw const (*b).__base.c_.keys),
                        i,
                    ))
                    .as_ptr() as *const i32));
                    __cpp2rust_three_way_32(LvalueRef::bind(_a), LvalueRef::bind(_b))
                });
                if !(libcc2rs::is_eq((order))) {
                    return order;
                }
                order = ({
                    let _a: *const Vec<libc::c_char>  = & ( * ((std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ :: operator_index_38 ( LvalueRef::bind(&raw const ( * a ) . __base . c_ . values ) , i , ) ).as_ptr() as *const Vec<libc::c_char> ) ) ;
                    let _b: *const Vec<libc::c_char>  = & ( * ((std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ :: operator_index_38 ( LvalueRef::bind(&raw const ( * b ) . __base . c_ . values ) , i , ) ).as_ptr() as *const Vec<libc::c_char> ) ) ;
                    __cpp2rust_three_way_33(LvalueRef::bind(_a), LvalueRef::bind(_b))
                });
                if !(libcc2rs::is_eq((order))) {
                    return order;
                }
            }
            i.prefix_inc();
        }
    }
    return libcc2rs::StrongOrdering ::from(std::cmp::Ord::cmp(&(std___cpp2rust_flat_map_int__std_basic_string_char__std_char_traits_char___std_allocator_char____std_less_int___std_deque_int__std_allocator_int____std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______true_::size ( LvalueRef::bind(&raw const ( * a ) . __base ) , ) ), &(std___cpp2rust_flat_map_int__std_basic_string_char__std_char_traits_char___std_allocator_char____std_less_int___std_deque_int__std_allocator_int____std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______true_::size ( LvalueRef::bind(&raw const ( * b ) . __base ) , ) ))) ;
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct std_flat_map_int__std_basic_string_char__std_char_traits_char___std_allocator_char____std_less_int___std_deque_int__std_allocator_int____std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____ { pub __base : std___cpp2rust_flat_map_int__std_basic_string_char__std_char_traits_char___std_allocator_char____std_less_int___std_deque_int__std_allocator_int____std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______true_ , }
impl Upcast<std___cpp2rust_flat_map_int__std_basic_string_char__std_char_traits_char___std_allocator_char____std_less_int___std_deque_int__std_allocator_int____std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______true_> for std_flat_map_int__std_basic_string_char__std_char_traits_char___std_allocator_char____std_less_int___std_deque_int__std_allocator_int____std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____ { unsafe fn upcast(__p: *mut std_flat_map_int__std_basic_string_char__std_char_traits_char___std_allocator_char____std_less_int___std_deque_int__std_allocator_int____std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____ ) -> *mut std___cpp2rust_flat_map_int__std_basic_string_char__std_char_traits_char___std_allocator_char____std_less_int___std_deque_int__std_allocator_int____std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______true_  { (base_ptr!(__p, __base) as *mut std___cpp2rust_flat_map_int__std_basic_string_char__std_char_traits_char___std_allocator_char____std_less_int___std_deque_int__std_allocator_int____std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______true_ ) } }
impl Downcast<std_flat_map_int__std_basic_string_char__std_char_traits_char___std_allocator_char____std_less_int___std_deque_int__std_allocator_int____std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____> for std___cpp2rust_flat_map_int__std_basic_string_char__std_char_traits_char___std_allocator_char____std_less_int___std_deque_int__std_allocator_int____std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______true_ { unsafe fn downcast(__p: *mut std___cpp2rust_flat_map_int__std_basic_string_char__std_char_traits_char___std_allocator_char____std_less_int___std_deque_int__std_allocator_int____std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______true_ ) -> *mut std_flat_map_int__std_basic_string_char__std_char_traits_char___std_allocator_char____std_less_int___std_deque_int__std_allocator_int____std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____  { (derived_ptr!(__p, std_flat_map_int__std_basic_string_char__std_char_traits_char___std_allocator_char____std_less_int___std_deque_int__std_allocator_int____std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____, __base) as *mut std_flat_map_int__std_basic_string_char__std_char_traits_char___std_allocator_char____std_less_int___std_deque_int__std_allocator_int____std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____ ) } }
impl std_flat_map_int__std_basic_string_char__std_char_traits_char___std_allocator_char____std_less_int___std_deque_int__std_allocator_int____std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____ { pub unsafe fn constructor_1(this: *mut Self, ) { std___cpp2rust_flat_map_int__std_basic_string_char__std_char_traits_char___std_allocator_char____std_less_int___std_deque_int__std_allocator_int____std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______true_::constructor_1(&raw mut (*this).__base) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
 } }); } pub unsafe fn constructor_3(this: *mut Self, _a0: LvalueRef<Const<std_flat_map_int__std_basic_string_char__std_char_traits_char___std_allocator_char____std_less_int___std_deque_int__std_allocator_int____std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____ >>, ) { let _a0 = (_a0.as_ptr() as *const std_flat_map_int__std_basic_string_char__std_char_traits_char___std_allocator_char____std_less_int___std_deque_int__std_allocator_int____std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____ ); std___cpp2rust_flat_map_int__std_basic_string_char__std_char_traits_char___std_allocator_char____std_less_int___std_deque_int__std_allocator_int____std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______true_::constructor_15(&raw mut (*this).__base, LvalueRef::bind(& ( * _a0 ) . __base )) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
 } }); } pub unsafe fn constructor_4(this: *mut Self, _a0: RvalueRef<std_flat_map_int__std_basic_string_char__std_char_traits_char___std_allocator_char____std_less_int___std_deque_int__std_allocator_int____std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____ >, ) { let _a0 = (_a0.as_ptr() as *mut std_flat_map_int__std_basic_string_char__std_char_traits_char___std_allocator_char____std_less_int___std_deque_int__std_allocator_int____std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____ ); std___cpp2rust_flat_map_int__std_basic_string_char__std_char_traits_char___std_allocator_char____std_less_int___std_deque_int__std_allocator_int____std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______true_::constructor_16(&raw mut (*this).__base, RvalueRef::bind(& mut ( * _a0 ) . __base )) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
 } }); } pub unsafe fn constructor_7(this: *mut Self, __a0: ParameterObject<std_deque_int__std_allocator_int__ >, __a1: ParameterObject<std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ >, __a2: LvalueRef<Const<std_less_int_ >>, ) { let __a0 = (__a0.as_ptr() as *mut std_deque_int__std_allocator_int__ ); let __a1 = (__a1.as_ptr() as *mut std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ ); let __a2 = (__a2.as_ptr() as *const std_less_int_ ); { temporary!(__tmp_95: std_deque_int__std_allocator_int__ = ZeroInitialization::zero_init());temporary!(__tmp_96: std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ = ZeroInitialization::zero_init());std___cpp2rust_flat_map_int__std_basic_string_char__std_char_traits_char___std_allocator_char____std_less_int___std_deque_int__std_allocator_int____std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______true_::constructor_3(&raw mut (*this).__base, ParameterObject::bind(temporary!(__tmp_95, std_deque_int__std_allocator_int__::constructor_9(&raw mut __tmp_95, RvalueRef::bind(__a0 )) )) , ParameterObject::bind(temporary!(__tmp_96, std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::constructor_9(&raw mut __tmp_96, RvalueRef::bind(__a1 )) )) , LvalueRef::bind(__a2 )) } ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
 } }); } }
pub unsafe fn erase_if_89(
    map: LvalueRef<std_flat_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int__std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______std_vector_int__std_allocator_int___ >,
    mut pred: FnPtr<Generic>,
) -> usize {
    let map = (map.as_ptr() as *mut std_flat_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int__std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______std_vector_int__std_allocator_int___ );
    return std_flat_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int__std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______std_vector_int__std_allocator_int___::__erase_if_23_class__lambda_at_flat_containers_cpp_46_33_ ( LvalueRef::bind(&raw mut ( * map ) ) , LvalueRef ::bind ( & mut pred ) , ) ;
}
pub unsafe fn operator_cmp_90(
    a: LvalueRef<Const<std_flat_multimap_int__char__std_greater_int___std_vector_int__std_allocator_int____std_vector_char__std_allocator_char___ >>,
    b: LvalueRef<Const<std_flat_multimap_int__char__std_greater_int___std_vector_int__std_allocator_int____std_vector_char__std_allocator_char___ >>,
) -> libcc2rs::StrongOrdering {
    let a = (a.as_ptr() as *const std_flat_multimap_int__char__std_greater_int___std_vector_int__std_allocator_int____std_vector_char__std_allocator_char___ );
    let b = (b.as_ptr() as *const std_flat_multimap_int__char__std_greater_int___std_vector_int__std_allocator_int____std_vector_char__std_allocator_char___ );
    let mut size: usize = (({
        temporary!(__tmp_98: u64 = ZeroInitialization::zero_init());
        temporary!(__tmp_100: u64 = ZeroInitialization::zero_init());
        ( * match ((temporary!(__tmp_98 = ( std___cpp2rust_flat_map_int__char__std_greater_int___std_vector_int__std_allocator_int____std_vector_char__std_allocator_char____false_::size ( LvalueRef::bind(&raw const ( * a ) . __base ) , ) as u64 ) ) as *const u64 ), (temporary!(__tmp_100 = ( std___cpp2rust_flat_map_int__char__std_greater_int___std_vector_int__std_allocator_int____std_vector_char__std_allocator_char____false_::size ( LvalueRef::bind(&raw const ( * b ) . __base ) , ) as u64 ) ) as *const u64 ),) { (__tmp_97, __tmp_99,) => { {let __a: *const _ = (__tmp_97 ); let __b: *const _ = (__tmp_99 ); if LessThanComparable::is_less(__b.bind_lvalue_const(), __a.bind_lvalue_const()) { __b } else { __a }} } } )
    }) as usize);
    {
        let mut i: usize = 0_usize;
        'loop_: while ((i) < (size)) {
            'for_body: {
                let mut order: libcc2rs::StrongOrdering = ({
                    let _a: *const i32 = &(*((*a).__base.c_.keys).element((i)));
                    let _b: *const i32 = &(*((*b).__base.c_.keys).element((i)));
                    __cpp2rust_three_way_32(LvalueRef::bind(_a), LvalueRef::bind(_b))
                });
                if !(libcc2rs::is_eq((order))) {
                    return order;
                }
                order = ({
                    let _a: *const libc::c_char = &(*((*a).__base.c_.values).element((i)));
                    let _b: *const libc::c_char = &(*((*b).__base.c_.values).element((i)));
                    __cpp2rust_three_way_34(LvalueRef::bind(_a), LvalueRef::bind(_b))
                });
                if !(libcc2rs::is_eq((order))) {
                    return order;
                }
            }
            i.prefix_inc();
        }
    }
    return libcc2rs::StrongOrdering ::from(std::cmp::Ord::cmp(&(std___cpp2rust_flat_map_int__char__std_greater_int___std_vector_int__std_allocator_int____std_vector_char__std_allocator_char____false_::size ( LvalueRef::bind(&raw const ( * a ) . __base ) , ) ), &(std___cpp2rust_flat_map_int__char__std_greater_int___std_vector_int__std_allocator_int____std_vector_char__std_allocator_char____false_::size ( LvalueRef::bind(&raw const ( * b ) . __base ) , ) ))) ;
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Clone, VaArg, CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct std_flat_multimap_int__char__std_greater_int___std_vector_int__std_allocator_int____std_vector_char__std_allocator_char___ { pub __base : std___cpp2rust_flat_map_int__char__std_greater_int___std_vector_int__std_allocator_int____std_vector_char__std_allocator_char____false_ , }
impl Upcast<std___cpp2rust_flat_map_int__char__std_greater_int___std_vector_int__std_allocator_int____std_vector_char__std_allocator_char____false_> for std_flat_multimap_int__char__std_greater_int___std_vector_int__std_allocator_int____std_vector_char__std_allocator_char___ { unsafe fn upcast(__p: *mut std_flat_multimap_int__char__std_greater_int___std_vector_int__std_allocator_int____std_vector_char__std_allocator_char___ ) -> *mut std___cpp2rust_flat_map_int__char__std_greater_int___std_vector_int__std_allocator_int____std_vector_char__std_allocator_char____false_  { (base_ptr!(__p, __base) as *mut std___cpp2rust_flat_map_int__char__std_greater_int___std_vector_int__std_allocator_int____std_vector_char__std_allocator_char____false_ ) } }
impl Downcast<std_flat_multimap_int__char__std_greater_int___std_vector_int__std_allocator_int____std_vector_char__std_allocator_char___> for std___cpp2rust_flat_map_int__char__std_greater_int___std_vector_int__std_allocator_int____std_vector_char__std_allocator_char____false_ { unsafe fn downcast(__p: *mut std___cpp2rust_flat_map_int__char__std_greater_int___std_vector_int__std_allocator_int____std_vector_char__std_allocator_char____false_ ) -> *mut std_flat_multimap_int__char__std_greater_int___std_vector_int__std_allocator_int____std_vector_char__std_allocator_char___  { (derived_ptr!(__p, std_flat_multimap_int__char__std_greater_int___std_vector_int__std_allocator_int____std_vector_char__std_allocator_char___, __base) as *mut std_flat_multimap_int__char__std_greater_int___std_vector_int__std_allocator_int____std_vector_char__std_allocator_char___ ) } }
impl std_flat_multimap_int__char__std_greater_int___std_vector_int__std_allocator_int____std_vector_char__std_allocator_char___ { pub unsafe fn constructor_1(this: *mut Self, ) { std___cpp2rust_flat_map_int__char__std_greater_int___std_vector_int__std_allocator_int____std_vector_char__std_allocator_char____false_::constructor_1(&raw mut (*this).__base) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
 } }); } pub unsafe fn constructor_4(this: *mut Self, _a0: RvalueRef<std_flat_multimap_int__char__std_greater_int___std_vector_int__std_allocator_int____std_vector_char__std_allocator_char___ >, ) { let _a0 = (_a0.as_ptr() as *mut std_flat_multimap_int__char__std_greater_int___std_vector_int__std_allocator_int____std_vector_char__std_allocator_char___ ); std___cpp2rust_flat_map_int__char__std_greater_int___std_vector_int__std_allocator_int____std_vector_char__std_allocator_char____false_::constructor_16(&raw mut (*this).__base, RvalueRef::bind(& mut ( * _a0 ) . __base )) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
 } }); } pub unsafe fn constructor_12(this: *mut Self, __a0: ParameterObject<CxxInitializerList<(i32, libc::c_char)> >, __a1: LvalueRef<Const<std_greater_int_ >>, ) { let __a0 = (__a0.as_ptr() as *mut CxxInitializerList<(i32, libc::c_char)> ); let __a1 = (__a1.as_ptr() as *const std_greater_int_ ); { temporary!(__tmp_101: CxxInitializerList<(i32, libc::c_char)> = ZeroInitialization::zero_init());std___cpp2rust_flat_map_int__char__std_greater_int___std_vector_int__std_allocator_int____std_vector_char__std_allocator_char____false_::constructor_8(&raw mut (*this).__base, ParameterObject::bind(temporary!(__tmp_101 = ( * __a0 ) .clone() )) , LvalueRef::bind(__a1 )) } ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
 } }); } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct std___cpp2rust_flat_set_int__std_less_int___std_vector_int__std_allocator_int____true_ {
    keys_: CxxVector<i32>,
    compare_: std_less_int_,
}
impl std___cpp2rust_flat_set_int__std_less_int___std_vector_int__std_allocator_int____true_ {
    pub unsafe fn constructor_1(this: *mut Self) {
        Constructor::construct((&raw mut (*this).keys_), ());
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).keys_));
            }
        });
        (&raw mut (*this).compare_).write(<std_less_int_>::default());
    }
    pub unsafe fn constructor_8(
        this: *mut Self,
        values: ParameterObject<CxxInitializerList<i32>>,
        compare: LvalueRef<Const<std_less_int_>>,
    ) {
        let values = (values.as_ptr() as *mut CxxInitializerList<i32>);
        let compare = (compare.as_ptr() as *const std_less_int_);
        {
            temporary!(__tmp_102: *const i32 = ZeroInitialization::zero_init());
            temporary!(__tmp_103: *const i32 = ZeroInitialization::zero_init());
            {
                Constructor::construct((&raw mut (*this).keys_), ());
                let mut __pos = (*(&raw mut (*this).keys_)).end();
                CxxVector::<i32, CxxAllocator<i32>>::insert_iterators(
                    (&raw mut (*this).keys_).bind_lvalue(),
                    ParameterObject::bind(&raw mut __pos),
                    (temporary!(__tmp_102 = (*values).begin())).bind_parameter_object(),
                    (temporary!(__tmp_103 = (*values).end())).bind_parameter_object(),
                );
            }
        };
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).keys_));
            }
        });
        (&raw mut (*this).compare_).write((*compare));
        std___cpp2rust_flat_set_int__std_less_int___std_vector_int__std_allocator_int____true_::__sort ( LvalueRef::bind(this ) , ) ;
    }
    pub unsafe fn constructor_9(
        this: *mut Self,
        mut _a0: std_sorted_unique_t,
        values: ParameterObject<CxxInitializerList<i32>>,
        compare: LvalueRef<Const<std_less_int_>>,
    ) {
        let values = (values.as_ptr() as *mut CxxInitializerList<i32>);
        let compare = (compare.as_ptr() as *const std_less_int_);
        {
            temporary!(__tmp_104: *const i32 = ZeroInitialization::zero_init());
            temporary!(__tmp_105: *const i32 = ZeroInitialization::zero_init());
            {
                Constructor::construct((&raw mut (*this).keys_), ());
                let mut __pos = (*(&raw mut (*this).keys_)).end();
                CxxVector::<i32, CxxAllocator<i32>>::insert_iterators(
                    (&raw mut (*this).keys_).bind_lvalue(),
                    ParameterObject::bind(&raw mut __pos),
                    (temporary!(__tmp_104 = (*values).begin())).bind_parameter_object(),
                    (temporary!(__tmp_105 = (*values).end())).bind_parameter_object(),
                );
            }
        };
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).keys_));
            }
        });
        (&raw mut (*this).compare_).write((*compare));
    }
    pub unsafe fn begin(this: LvalueRef<Const<Self>>, __return: *mut RandomAccessIterator<i32>) {
        let this = (this.as_ptr() as *const std___cpp2rust_flat_set_int__std_less_int___std_vector_int__std_allocator_int____true_ );
        __return.write(((*this).keys_).begin());
        return;
    }
    pub unsafe fn end(this: LvalueRef<Const<Self>>, __return: *mut RandomAccessIterator<i32>) {
        let this = (this.as_ptr() as *const std___cpp2rust_flat_set_int__std_less_int___std_vector_int__std_allocator_int____true_ );
        __return.write(((*this).keys_).end());
        return;
    }    pub unsafe fn rbegin ( this: LvalueRef<Const<Self>> , ) -> std_reverse_iterator___gnu_cxx___normal_iterator_const_int_ptr__std_vector_int__std_allocator_int____{
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = (this.as_ptr() as *const std___cpp2rust_flat_set_int__std_less_int___std_vector_int__std_allocator_int____true_ );
        {
            temporary!(__tmp_106: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
            return {
                let mut __v: std_reverse_iterator___gnu_cxx___normal_iterator_const_int_ptr__std_vector_int__std_allocator_int____  = ZeroInitialization::zero_init();
                std_reverse_iterator___gnu_cxx___normal_iterator_const_int_ptr__std_vector_int__std_allocator_int____::constructor_2(&raw mut __v, ParameterObject::bind(temporary!(__tmp_106, std___cpp2rust_flat_set_int__std_less_int___std_vector_int__std_allocator_int____true_::end ( LvalueRef::bind(this ) , &raw mut __tmp_106 , ) )) ) ;
                __v
            };
        };
    }
    pub unsafe fn size(this: LvalueRef<Const<Self>>) -> usize {
        let this = (this.as_ptr() as *const std___cpp2rust_flat_set_int__std_less_int___std_vector_int__std_allocator_int____true_ );
        return ((*this).keys_).size();
    }
    pub unsafe fn insert_29(
        this: LvalueRef<Self>,
        __return: *mut (RandomAccessIterator<i32>, bool),
        key: RvalueRef<i32>,
    ) {
        let this = (this.as_ptr() as *mut std___cpp2rust_flat_set_int__std_less_int___std_vector_int__std_allocator_int____true_ );
        let key = (key.as_ptr() as *mut i32);
        std___cpp2rust_flat_set_int__std_less_int___std_vector_int__std_allocator_int____true_::__insert_61_int ( LvalueRef::bind(this ) , __return , RvalueRef ::bind ( key ) , ) ;
        return;
    }
    pub unsafe fn erase_42(this: LvalueRef<Self>, key: LvalueRef<Const<i32>>) -> usize {
        let this = (this.as_ptr() as *mut std___cpp2rust_flat_set_int__std_less_int___std_vector_int__std_allocator_int____true_ );
        let key = (key.as_ptr() as *const i32);
        return std___cpp2rust_flat_set_int__std_less_int___std_vector_int__std_allocator_int____true_::__erase_64_int ( LvalueRef::bind(this ) , LvalueRef ::bind ( key ) , ) ;
    }
    pub unsafe fn lower_bound(
        this: LvalueRef<Const<Self>>,
        __return: *mut RandomAccessIterator<i32>,
        key: LvalueRef<Const<i32>>,
    ) {
        let this = (this.as_ptr() as *const std___cpp2rust_flat_set_int__std_less_int___std_vector_int__std_allocator_int____true_ );
        let key = (key.as_ptr() as *const i32);
        {
            temporary!(__tmp_107: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
            Addition::addition((__return), (temporary!(__tmp_107, std___cpp2rust_flat_set_int__std_less_int___std_vector_int__std_allocator_int____true_::begin ( LvalueRef::bind(this ) , &raw mut __tmp_107 , ) )).bind_lvalue_const(), (&(( ( { let _keys: *const CxxVector<i32>  = & ( * this ) . keys_ ; let _compare: *const std_less_int_  = & ( * this ) . compare_ ; __cpp2rust_flat_bound_55 ( LvalueRef ::bind ( _keys ) , LvalueRef ::bind ( key ) , LvalueRef ::bind ( _compare ) , ) } ) as isize ) )).bind_lvalue_const())
        };
        return;
    }
    unsafe fn __sort(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut std___cpp2rust_flat_set_int__std_less_int___std_vector_int__std_allocator_int____true_ );
        {
            temporary!(__tmp_108: CxxVector<u64> = ZeroInitialization::zero_init());
            ({
                let _values: *mut CxxVector<i32> = &mut (*this).keys_;
                temporary!(
                    __tmp_108,
                    ({
                        let _keys: *const CxxVector<i32> = &(*this).keys_;
                        let _compare: *const std_less_int_ = &(*this).compare_;
                        __cpp2rust_flat_order_64(
                            &raw mut __tmp_108,
                            LvalueRef::bind(_keys),
                            LvalueRef::bind(_compare),
                        )
                    })
                );
                __cpp2rust_flat_permute_69(
                    LvalueRef::bind(_values),
                    LvalueRef::bind(&mut __tmp_108),
                )
            })
        };
    }
    pub unsafe fn constructor_17(
        this: *mut Self,
        _a0: RvalueRef<
            std___cpp2rust_flat_set_int__std_less_int___std_vector_int__std_allocator_int____true_,
        >,
    ) {
        let _a0 = (_a0.as_ptr() as *mut std___cpp2rust_flat_set_int__std_less_int___std_vector_int__std_allocator_int____true_ );
        Constructor::construct(
            (&raw mut (*this).keys_),
            ((&mut (*_a0).keys_).bind_rvalue(),),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).keys_));
            }
        });
        (&raw mut (*this).compare_).write((*_a0).compare_);
    }
    unsafe fn __insert_61_int(
        this: LvalueRef<Self>,
        __return: *mut (RandomAccessIterator<i32>, bool),
        key: RvalueRef<i32>,
    ) {
        let this = (this.as_ptr() as *mut std___cpp2rust_flat_set_int__std_less_int___std_vector_int__std_allocator_int____true_ );
        let key = (key.as_ptr() as *mut i32);
        let mut position: usize = ({
            let _keys: *const CxxVector<i32> = &(*this).keys_;
            let _compare: *const std_less_int_ = &(*this).compare_;
            __cpp2rust_flat_bound_55(
                LvalueRef::bind(_keys),
                LvalueRef::bind(key),
                LvalueRef::bind(_compare),
            )
        });
        {
            if ((position) < (((*this).keys_).size()))
                && (!({
                    let _b: *const i32 = &(*((*this).keys_).element((position)));
                    std_less_int_::operator_call(
                        LvalueRef::bind(&raw const (*this).compare_),
                        LvalueRef::bind(key),
                        LvalueRef::bind(_b),
                    )
                }))
            {
                __return .write ( { temporary!(__tmp_109: RandomAccessIterator<i32> = ZeroInitialization::zero_init());(({ let mut __v: RandomAccessIterator<i32>  = ZeroInitialization::zero_init(); Addition::addition((&raw mut __v), (temporary!(__tmp_109, std___cpp2rust_flat_set_int__std_less_int___std_vector_int__std_allocator_int____true_::begin ( LvalueRef::bind(( this ) .cast_const() ) , &raw mut __tmp_109 , ) )).bind_lvalue_const(), (&(( position as isize ) )).bind_lvalue_const()) ;
__v } ), (false )) } ) ;
                return;
            }
            {
                temporary!(__tmp_111: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
                temporary!(__tmp_110: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
                CxxVector::emplace(
                    (&mut (*this).keys_).bind_lvalue(),
                    (temporary!(
                        __tmp_110,
                        Constructor::construct(
                            (&raw mut __tmp_110),
                            ((temporary!(
                                __tmp_111,
                                Addition::addition(
                                    (&raw mut __tmp_111),
                                    (&mut (((*this).keys_).begin())).bind_lvalue_const(),
                                    (&(position as isize)).bind_lvalue_const()
                                )
                            ))
                            .bind_lvalue_const(),)
                        )
                    ))
                    .bind_parameter_object(),
                    (*key),
                )
            };
            __return .write ( { temporary!(__tmp_112: RandomAccessIterator<i32> = ZeroInitialization::zero_init());(({ let mut __v: RandomAccessIterator<i32>  = ZeroInitialization::zero_init(); Addition::addition((&raw mut __v), (temporary!(__tmp_112, std___cpp2rust_flat_set_int__std_less_int___std_vector_int__std_allocator_int____true_::begin ( LvalueRef::bind(( this ) .cast_const() ) , &raw mut __tmp_112 , ) )).bind_lvalue_const(), (&(( position as isize ) )).bind_lvalue_const()) ;
__v } ), (true )) } ) ;
            return;
        }
        panic!("ub: non-void function does not return a value")
    }
    unsafe fn __erase_64_int(this: LvalueRef<Self>, key: LvalueRef<Const<i32>>) -> usize {
        let this = (this.as_ptr() as *mut std___cpp2rust_flat_set_int__std_less_int___std_vector_int__std_allocator_int____true_ );
        let key = (key.as_ptr() as *const i32);
        let mut first: usize = ({
            let _keys: *const CxxVector<i32> = &(*this).keys_;
            let _compare: *const std_less_int_ = &(*this).compare_;
            __cpp2rust_flat_bound_55(
                LvalueRef::bind(_keys),
                LvalueRef::bind(key),
                LvalueRef::bind(_compare),
            )
        });
        let mut last: usize = ({
            let _keys: *const CxxVector<i32> = &(*this).keys_;
            let _compare: *const std_less_int_ = &(*this).compare_;
            __cpp2rust_flat_bound_56(
                LvalueRef::bind(_keys),
                LvalueRef::bind(key),
                LvalueRef::bind(_compare),
            )
        });
        {
            temporary!(__tmp_114: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
            temporary!(__tmp_113: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
            temporary!(__tmp_116: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
            temporary!(__tmp_115: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
            CxxVector::erase_range(
                (&mut (*this).keys_).bind_lvalue(),
                (temporary!(
                    __tmp_113,
                    Constructor::construct(
                        (&raw mut __tmp_113),
                        ((temporary!(
                            __tmp_114,
                            Addition::addition(
                                (&raw mut __tmp_114),
                                (&mut (((*this).keys_).begin())).bind_lvalue_const(),
                                (&(first as isize)).bind_lvalue_const()
                            )
                        ))
                        .bind_lvalue_const(),)
                    )
                ))
                .bind_parameter_object(),
                (temporary!(
                    __tmp_115,
                    Constructor::construct(
                        (&raw mut __tmp_115),
                        ((temporary!(
                            __tmp_116,
                            Addition::addition(
                                (&raw mut __tmp_116),
                                (&mut (((*this).keys_).begin())).bind_lvalue_const(),
                                (&(last as isize)).bind_lvalue_const()
                            )
                        ))
                        .bind_lvalue_const(),)
                    )
                ))
                .bind_parameter_object(),
            )
        };
        return (last).wrapping_sub(first);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct std___cpp2rust_flat_set_std_basic_string_char__std_char_traits_char___std_allocator_char____std_less_void___std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______false_
{
    keys_: CxxVector<Vec<libc::c_char>>,
    compare_: std_less_void_,
}
impl std___cpp2rust_flat_set_std_basic_string_char__std_char_traits_char___std_allocator_char____std_less_void___std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______false_ { pub unsafe fn constructor_1(this: *mut Self, ) { Constructor::construct((&raw mut (*this).keys_), ()) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).keys_));
 } }); (&raw mut (*this).compare_).write(<std_less_void_ >::default() ); } pub unsafe fn constructor_8(this: *mut Self, values: ParameterObject<CxxInitializerList<Vec<libc::c_char>> >, compare: LvalueRef<Const<std_less_void_ >>, ) { let values = (values.as_ptr() as *mut CxxInitializerList<Vec<libc::c_char>> ); let compare = (compare.as_ptr() as *const std_less_void_ ); { temporary!(__tmp_117: *const Vec<libc::c_char> = ZeroInitialization::zero_init());temporary!(__tmp_118: *const Vec<libc::c_char> = ZeroInitialization::zero_init());{Constructor::construct((&raw mut (*this).keys_), ()); let mut __pos = (*(&raw mut (*this).keys_)).end(); CxxVector::<Vec<libc::c_char> , CxxAllocator<Vec<libc::c_char>> >::insert_iterators( (&raw mut (*this).keys_).bind_lvalue(), ParameterObject::bind(&raw mut __pos), (temporary!(__tmp_117 = (( * values ) ).begin() )).bind_parameter_object(), (temporary!(__tmp_118 = (( * values ) ).end() )).bind_parameter_object(), );} } ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).keys_));
 } }); (&raw mut (*this).compare_).write(( * compare ) ); std___cpp2rust_flat_set_std_basic_string_char__std_char_traits_char___std_allocator_char____std_less_void___std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______false_::__sort ( LvalueRef::bind(this ) , ) ;
} pub unsafe fn begin ( this: LvalueRef<Const<Self>> , __return: *mut RandomAccessIterator<Vec<libc::c_char>> , ) { let this = (this.as_ptr() as *const std___cpp2rust_flat_set_std_basic_string_char__std_char_traits_char___std_allocator_char____std_less_void___std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______false_ ); __return .write ( (( * this ) . keys_ ).begin() ) ;
return ;
;
} pub unsafe fn end ( this: LvalueRef<Const<Self>> , __return: *mut RandomAccessIterator<Vec<libc::c_char>> , ) { let this = (this.as_ptr() as *const std___cpp2rust_flat_set_std_basic_string_char__std_char_traits_char___std_allocator_char____std_less_void___std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______false_ ); __return .write ( (( * this ) . keys_ ).end() ) ;
return ;
;
} pub unsafe fn size ( this: LvalueRef<Const<Self>> , ) -> usize { let this = (this.as_ptr() as *const std___cpp2rust_flat_set_std_basic_string_char__std_char_traits_char___std_allocator_char____std_less_void___std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______false_ ); return (( * this ) . keys_ ).size() ;
} pub unsafe fn insert_29 ( this: LvalueRef<Self> , __return: *mut RandomAccessIterator<Vec<libc::c_char>> , key: RvalueRef<Vec<libc::c_char> >, ) { let this = (this.as_ptr() as *mut std___cpp2rust_flat_set_std_basic_string_char__std_char_traits_char___std_allocator_char____std_less_void___std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______false_ ); let key = (key.as_ptr() as *mut Vec<libc::c_char> ); std___cpp2rust_flat_set_std_basic_string_char__std_char_traits_char___std_allocator_char____std_less_void___std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______false_::__insert_61_class_std_basic_string_char_ ( LvalueRef::bind(this ) , __return , RvalueRef ::bind ( key ) , ) ;
return ;
;
} unsafe fn __sort ( this: LvalueRef<Self> , ) { let this = (this.as_ptr() as *mut std___cpp2rust_flat_set_std_basic_string_char__std_char_traits_char___std_allocator_char____std_less_void___std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______false_ ); { temporary!(__tmp_119: CxxVector<u64> = ZeroInitialization::zero_init());( { let _values: *mut CxxVector<Vec<libc::c_char>>  = & mut ( * this ) . keys_ ; temporary!(__tmp_119, ( { let _keys: *const CxxVector<Vec<libc::c_char>>  = & ( * this ) . keys_ ; let _compare: *const std_less_void_  = & ( * this ) . compare_ ; __cpp2rust_flat_order_66 ( &raw mut __tmp_119 , LvalueRef ::bind ( _keys ) , LvalueRef ::bind ( _compare ) , ) } ) ); __cpp2rust_flat_permute_67 ( LvalueRef ::bind ( _values ) , LvalueRef ::bind ( & mut __tmp_119 ) , ) } ) } ;
} pub unsafe fn constructor_17(this: *mut Self, _a0: RvalueRef<std___cpp2rust_flat_set_std_basic_string_char__std_char_traits_char___std_allocator_char____std_less_void___std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______false_ >, ) { let _a0 = (_a0.as_ptr() as *mut std___cpp2rust_flat_set_std_basic_string_char__std_char_traits_char___std_allocator_char____std_less_void___std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______false_ ); Constructor::construct((&raw mut (*this).keys_), ((& mut ( * _a0 ) . keys_ ).bind_rvalue(),)) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).keys_));
 } }); (&raw mut (*this).compare_).write(( * _a0 ) . compare_ ); } pub unsafe fn emplace_26_const_char__ref_arr2arr ( this: LvalueRef<Self> , __return: *mut RandomAccessIterator<Vec<libc::c_char>> , args : *const [ libc::c_char ; 2] , ) { let this = (this.as_ptr() as *mut std___cpp2rust_flat_set_std_basic_string_char__std_char_traits_char___std_allocator_char____std_less_void___std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______false_ ); { temporary!(__tmp_120: Vec<libc::c_char> = ZeroInitialization::zero_init());( { temporary!(__tmp_120 = { let mut __tmp_121 = { ( * args ) .as_ptr()  }; std::slice::from_raw_parts((__tmp_121 ), (0..).take_while(|&i| *(__tmp_121 ).add(i) != 0).count() + 1).to_vec() } ); std___cpp2rust_flat_set_std_basic_string_char__std_char_traits_char___std_allocator_char____std_less_void___std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______false_::insert_29 ( LvalueRef::bind(this ) , __return , RvalueRef ::bind ( & mut __tmp_120 ) , ) } ) } ;
return ;
;
} pub unsafe fn count_50_chararr2arr ( this: LvalueRef<Const<Self>> , key : *const [ libc::c_char ; 2] , ) -> usize { let this = (this.as_ptr() as *const std___cpp2rust_flat_set_std_basic_string_char__std_char_traits_char___std_allocator_char____std_less_void___std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______false_ ); return std___cpp2rust_flat_set_std_basic_string_char__std_char_traits_char___std_allocator_char____std_less_void___std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______false_::__count_62_chararr2arr ( LvalueRef::bind(this ) , key , ) ;
} pub unsafe fn contains_52_class_std_basic_string_view_char_ ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<std_basic_string_view_char__std_char_traits_char__ >>, ) -> bool { let this = (this.as_ptr() as *const std___cpp2rust_flat_set_std_basic_string_char__std_char_traits_char___std_allocator_char____std_less_void___std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______false_ ); let key = (key.as_ptr() as *const std_basic_string_view_char__std_char_traits_char__ ); return ( ( std___cpp2rust_flat_set_std_basic_string_char__std_char_traits_char___std_allocator_char____std_less_void___std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______false_::__count_62_class_std_basic_string_view_char_ ( LvalueRef::bind(this ) , LvalueRef ::bind ( key ) , ) ) != ( 0_usize ) ) ;
} unsafe fn __insert_61_class_std_basic_string_char_ ( this: LvalueRef<Self> , __return: *mut RandomAccessIterator<Vec<libc::c_char>> , key: RvalueRef<Vec<libc::c_char> >, ) { let this = (this.as_ptr() as *mut std___cpp2rust_flat_set_std_basic_string_char__std_char_traits_char___std_allocator_char____std_less_void___std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______false_ ); let key = (key.as_ptr() as *mut Vec<libc::c_char> ); let mut position : usize = ( { let _keys: *const CxxVector<Vec<libc::c_char>>  = & ( * this ) . keys_ ; let _compare: *const std_less_void_  = & ( * this ) . compare_ ; __cpp2rust_flat_bound_57 ( LvalueRef ::bind ( _keys ) , LvalueRef ::bind ( key ) , LvalueRef ::bind ( _compare ) , ) } ) ;
;
;
{ { temporary!(__tmp_123: RandomAccessIterator<Vec<libc::c_char>> = ZeroInitialization::zero_init());temporary!(__tmp_122: RandomAccessIterator<Vec<libc::c_char>> = ZeroInitialization::zero_init());CxxVector::emplace((& mut ( * this ) . keys_ ).bind_lvalue(), (temporary!(__tmp_122, Constructor::construct((&raw mut __tmp_122), ((temporary!(__tmp_123, Addition::addition((&raw mut __tmp_123), (& mut ((( * this ) . keys_ ).begin() )).bind_lvalue_const(), (&(( position as isize ) )).bind_lvalue_const()) )).bind_lvalue_const(),)) )).bind_parameter_object(), (<RvalueRef<Vec<libc::c_char> >>::bind(key ),)) } ;
{ temporary!(__tmp_124: RandomAccessIterator<Vec<libc::c_char>> = ZeroInitialization::zero_init());Addition::addition((__return), (temporary!(__tmp_124, std___cpp2rust_flat_set_std_basic_string_char__std_char_traits_char___std_allocator_char____std_less_void___std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______false_::begin ( LvalueRef::bind(( this ) .cast_const() ) , &raw mut __tmp_124 , ) )).bind_lvalue_const(), (&(( position as isize ) )).bind_lvalue_const()) } ;
return ;
;
} panic!("ub: non-void function does not return a value") } unsafe fn __count_62_chararr2arr ( this: LvalueRef<Const<Self>> , key : *const [ libc::c_char ; 2] , ) -> usize { let this = (this.as_ptr() as *const std___cpp2rust_flat_set_std_basic_string_char__std_char_traits_char___std_allocator_char____std_less_void___std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______false_ ); return ( ( { let _keys: *const CxxVector<Vec<libc::c_char>>  = & ( * this ) . keys_ ; let _compare: *const std_less_void_  = & ( * this ) . compare_ ; __cpp2rust_flat_bound_58 ( LvalueRef ::bind ( _keys ) , key , LvalueRef ::bind ( _compare ) , ) } ) ) . wrapping_sub ( ( { let _keys: *const CxxVector<Vec<libc::c_char>>  = & ( * this ) . keys_ ; let _compare: *const std_less_void_  = & ( * this ) . compare_ ; __cpp2rust_flat_bound_59 ( LvalueRef ::bind ( _keys ) , key , LvalueRef ::bind ( _compare ) , ) } ) ) ;
} unsafe fn __count_62_class_std_basic_string_view_char_ ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<std_basic_string_view_char__std_char_traits_char__ >>, ) -> usize { let this = (this.as_ptr() as *const std___cpp2rust_flat_set_std_basic_string_char__std_char_traits_char___std_allocator_char____std_less_void___std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______false_ ); let key = (key.as_ptr() as *const std_basic_string_view_char__std_char_traits_char__ ); return ( ( { let _keys: *const CxxVector<Vec<libc::c_char>>  = & ( * this ) . keys_ ; let _compare: *const std_less_void_  = & ( * this ) . compare_ ; __cpp2rust_flat_bound_60 ( LvalueRef ::bind ( _keys ) , LvalueRef ::bind ( key ) , LvalueRef ::bind ( _compare ) , ) } ) ) . wrapping_sub ( ( { let _keys: *const CxxVector<Vec<libc::c_char>>  = & ( * this ) . keys_ ; let _compare: *const std_less_void_  = & ( * this ) . compare_ ; __cpp2rust_flat_bound_61 ( LvalueRef ::bind ( _keys ) , LvalueRef ::bind ( key ) , LvalueRef ::bind ( _compare ) , ) } ) ) ;
} }
pub unsafe fn operator_eq_91(
    a: LvalueRef<Const<std_flat_set_int__std_less_int___std_vector_int__std_allocator_int___>>,
    b: LvalueRef<Const<std_flat_set_int__std_less_int___std_vector_int__std_allocator_int___>>,
) -> bool {
    let a = (a.as_ptr()
        as *const std_flat_set_int__std_less_int___std_vector_int__std_allocator_int___);
    let b = (b.as_ptr()
        as *const std_flat_set_int__std_less_int___std_vector_int__std_allocator_int___);
    return Cpp17EqualityComparable::is_equal(
        (&(*a).__base.keys_).bind_lvalue_const(),
        (&(*b).__base.keys_).bind_lvalue_const(),
    );
}
pub unsafe fn operator_cmp_92(
    a: LvalueRef<Const<std_flat_set_int__std_less_int___std_vector_int__std_allocator_int___>>,
    b: LvalueRef<Const<std_flat_set_int__std_less_int___std_vector_int__std_allocator_int___>>,
) -> libcc2rs::StrongOrdering {
    let a = (a.as_ptr()
        as *const std_flat_set_int__std_less_int___std_vector_int__std_allocator_int___);
    let b = (b.as_ptr()
        as *const std_flat_set_int__std_less_int___std_vector_int__std_allocator_int___);
    return __cpp2rust_compare_35(LvalueRef::bind(a), LvalueRef::bind(b));
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Clone, VaArg, CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct std_flat_set_int__std_less_int___std_vector_int__std_allocator_int___ {
    pub __base:
        std___cpp2rust_flat_set_int__std_less_int___std_vector_int__std_allocator_int____true_,
}
impl Upcast<std___cpp2rust_flat_set_int__std_less_int___std_vector_int__std_allocator_int____true_>
    for std_flat_set_int__std_less_int___std_vector_int__std_allocator_int___
{
    unsafe fn upcast(
        __p: *mut std_flat_set_int__std_less_int___std_vector_int__std_allocator_int___,
    ) -> *mut std___cpp2rust_flat_set_int__std_less_int___std_vector_int__std_allocator_int____true_
    {
        (base_ptr!(__p, __base) as *mut std___cpp2rust_flat_set_int__std_less_int___std_vector_int__std_allocator_int____true_ )
    }
}
impl Downcast<std_flat_set_int__std_less_int___std_vector_int__std_allocator_int___>
    for std___cpp2rust_flat_set_int__std_less_int___std_vector_int__std_allocator_int____true_
{
    unsafe fn downcast(
        __p: *mut std___cpp2rust_flat_set_int__std_less_int___std_vector_int__std_allocator_int____true_,
    ) -> *mut std_flat_set_int__std_less_int___std_vector_int__std_allocator_int___ {
        (derived_ptr!(
            __p,
            std_flat_set_int__std_less_int___std_vector_int__std_allocator_int___,
            __base
        ) as *mut std_flat_set_int__std_less_int___std_vector_int__std_allocator_int___)
    }
}
impl std_flat_set_int__std_less_int___std_vector_int__std_allocator_int___ {
    pub unsafe fn constructor_1(this: *mut Self) {
        std___cpp2rust_flat_set_int__std_less_int___std_vector_int__std_allocator_int____true_::constructor_1(&raw mut (*this).__base) ;
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
    }
    pub unsafe fn constructor_4(
        this: *mut Self,
        _a0: RvalueRef<std_flat_set_int__std_less_int___std_vector_int__std_allocator_int___>,
    ) {
        let _a0 = (_a0.as_ptr()
            as *mut std_flat_set_int__std_less_int___std_vector_int__std_allocator_int___);
        std___cpp2rust_flat_set_int__std_less_int___std_vector_int__std_allocator_int____true_::constructor_17(&raw mut (*this).__base, RvalueRef::bind(& mut ( * _a0 ) . __base )) ;
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
    }
    pub unsafe fn constructor_12(
        this: *mut Self,
        __a0: ParameterObject<CxxInitializerList<i32>>,
        __a1: LvalueRef<Const<std_less_int_>>,
    ) {
        let __a0 = (__a0.as_ptr() as *mut CxxInitializerList<i32>);
        let __a1 = (__a1.as_ptr() as *const std_less_int_);
        {
            temporary!(__tmp_125: CxxInitializerList<i32> = ZeroInitialization::zero_init());
            std___cpp2rust_flat_set_int__std_less_int___std_vector_int__std_allocator_int____true_::constructor_8(&raw mut (*this).__base, ParameterObject::bind(temporary!(__tmp_125 = ( * __a0 ) .clone() )) , LvalueRef::bind(__a1 ))
        };
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
    }
    pub unsafe fn constructor_13(
        this: *mut Self,
        mut __a0: std_sorted_unique_t,
        __a1: ParameterObject<CxxInitializerList<i32>>,
        __a2: LvalueRef<Const<std_less_int_>>,
    ) {
        let __a1 = (__a1.as_ptr() as *mut CxxInitializerList<i32>);
        let __a2 = (__a2.as_ptr() as *const std_less_int_);
        {
            temporary!(__tmp_126: CxxInitializerList<i32> = ZeroInitialization::zero_init());
            std___cpp2rust_flat_set_int__std_less_int___std_vector_int__std_allocator_int____true_::constructor_9(&raw mut (*this).__base, __a0 , ParameterObject::bind(temporary!(__tmp_126 = ( * __a1 ) .clone() )) , LvalueRef::bind(__a2 ))
        };
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
    }
}
pub unsafe fn operator_cmp_93(
    a: LvalueRef<Const<std_flat_multiset_std_basic_string_char__std_char_traits_char___std_allocator_char____std_less_void___std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____ >>,
    b: LvalueRef<Const<std_flat_multiset_std_basic_string_char__std_char_traits_char___std_allocator_char____std_less_void___std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____ >>,
) -> libcc2rs::StrongOrdering {
    let a = (a.as_ptr() as *const std_flat_multiset_std_basic_string_char__std_char_traits_char___std_allocator_char____std_less_void___std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____ );
    let b = (b.as_ptr() as *const std_flat_multiset_std_basic_string_char__std_char_traits_char___std_allocator_char____std_less_void___std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____ );
    return __cpp2rust_compare_36(LvalueRef::bind(a), LvalueRef::bind(b));
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Clone, VaArg, CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct std_flat_multiset_std_basic_string_char__std_char_traits_char___std_allocator_char____std_less_void___std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____ { pub __base : std___cpp2rust_flat_set_std_basic_string_char__std_char_traits_char___std_allocator_char____std_less_void___std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______false_ , }
impl Upcast<std___cpp2rust_flat_set_std_basic_string_char__std_char_traits_char___std_allocator_char____std_less_void___std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______false_> for std_flat_multiset_std_basic_string_char__std_char_traits_char___std_allocator_char____std_less_void___std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____ { unsafe fn upcast(__p: *mut std_flat_multiset_std_basic_string_char__std_char_traits_char___std_allocator_char____std_less_void___std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____ ) -> *mut std___cpp2rust_flat_set_std_basic_string_char__std_char_traits_char___std_allocator_char____std_less_void___std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______false_  { (base_ptr!(__p, __base) as *mut std___cpp2rust_flat_set_std_basic_string_char__std_char_traits_char___std_allocator_char____std_less_void___std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______false_ ) } }
impl Downcast<std_flat_multiset_std_basic_string_char__std_char_traits_char___std_allocator_char____std_less_void___std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____> for std___cpp2rust_flat_set_std_basic_string_char__std_char_traits_char___std_allocator_char____std_less_void___std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______false_ { unsafe fn downcast(__p: *mut std___cpp2rust_flat_set_std_basic_string_char__std_char_traits_char___std_allocator_char____std_less_void___std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______false_ ) -> *mut std_flat_multiset_std_basic_string_char__std_char_traits_char___std_allocator_char____std_less_void___std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____  { (derived_ptr!(__p, std_flat_multiset_std_basic_string_char__std_char_traits_char___std_allocator_char____std_less_void___std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____, __base) as *mut std_flat_multiset_std_basic_string_char__std_char_traits_char___std_allocator_char____std_less_void___std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____ ) } }
impl std_flat_multiset_std_basic_string_char__std_char_traits_char___std_allocator_char____std_less_void___std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____ { pub unsafe fn constructor_1(this: *mut Self, ) { std___cpp2rust_flat_set_std_basic_string_char__std_char_traits_char___std_allocator_char____std_less_void___std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______false_::constructor_1(&raw mut (*this).__base) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
 } }); } pub unsafe fn constructor_4(this: *mut Self, _a0: RvalueRef<std_flat_multiset_std_basic_string_char__std_char_traits_char___std_allocator_char____std_less_void___std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____ >, ) { let _a0 = (_a0.as_ptr() as *mut std_flat_multiset_std_basic_string_char__std_char_traits_char___std_allocator_char____std_less_void___std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____ ); std___cpp2rust_flat_set_std_basic_string_char__std_char_traits_char___std_allocator_char____std_less_void___std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______false_::constructor_17(&raw mut (*this).__base, RvalueRef::bind(& mut ( * _a0 ) . __base )) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
 } }); } pub unsafe fn constructor_12(this: *mut Self, __a0: ParameterObject<CxxInitializerList<Vec<libc::c_char>> >, __a1: LvalueRef<Const<std_less_void_ >>, ) { let __a0 = (__a0.as_ptr() as *mut CxxInitializerList<Vec<libc::c_char>> ); let __a1 = (__a1.as_ptr() as *const std_less_void_ ); { temporary!(__tmp_127: CxxInitializerList<Vec<libc::c_char>> = ZeroInitialization::zero_init());std___cpp2rust_flat_set_std_basic_string_char__std_char_traits_char___std_allocator_char____std_less_void___std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______false_::constructor_8(&raw mut (*this).__base, ParameterObject::bind(temporary!(__tmp_127 = ( * __a0 ) .clone() )) , LvalueRef::bind(__a1 )) } ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
 } }); } }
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
impl std___cpp2rust_tree_node_std_pair_const_int__int__ {
    pub unsafe fn constructor_1_1(this: *mut Self, args: LvalueRef<Const<(i32, i32)>>) {
        let args = (args.as_ptr() as *const (i32, i32));
        (&raw mut (*this).__base).write(<std___cpp2rust_tree_link>::default());
        Constructor::construct((&raw mut (*this).value), ((args).bind_lvalue_const(),));
    }
}
impl std___cpp2rust_tree_node_std_pair_const_int__int__ {
    pub unsafe fn constructor_1_2(this: *mut Self, args: RvalueRef<(i32, i32)>) {
        let args = (args.as_ptr() as *mut (i32, i32));
        (&raw mut (*this).__base).write(<std___cpp2rust_tree_link>::default());
        Constructor::construct((&raw mut (*this).value), ((args).bind_rvalue(),));
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_tree_node_std_pair_const_int__int__ {
    pub __base: std___cpp2rust_tree_link,
    pub value: (i32, i32),
}
impl Upcast<std___cpp2rust_tree_link> for std___cpp2rust_tree_node_std_pair_const_int__int__ {
    unsafe fn upcast(
        __p: *mut std___cpp2rust_tree_node_std_pair_const_int__int__,
    ) -> *mut std___cpp2rust_tree_link {
        (base_ptr!(__p, __base) as *mut std___cpp2rust_tree_link)
    }
}
impl Downcast<std___cpp2rust_tree_node_std_pair_const_int__int__> for std___cpp2rust_tree_link {
    unsafe fn downcast(
        __p: *mut std___cpp2rust_tree_link,
    ) -> *mut std___cpp2rust_tree_node_std_pair_const_int__int__ {
        (derived_ptr!(
            __p,
            std___cpp2rust_tree_node_std_pair_const_int__int__,
            __base
        ) as *mut std___cpp2rust_tree_node_std_pair_const_int__int__)
    }
}
pub unsafe fn __cpp2rust_tree_next_94(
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
    'loop_: while ((link) == ((*parent).right)) {
        link = parent;
        parent = (*parent).parent;
    }
    return if (((*link).right) != (parent)) {
        parent
    } else {
        link
    };
}
pub unsafe fn __cpp2rust_tree_previous_95(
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
    'loop_: while ((link) == ((*parent).left)) {
        link = parent;
        parent = (*parent).parent;
    }
    return parent;
}
pub unsafe fn __cpp2rust_tree_replace_96(
    mut header: *mut std___cpp2rust_tree_link,
    mut from: *mut std___cpp2rust_tree_link,
    mut to: *mut std___cpp2rust_tree_link,
) {
    let mut parent: *mut std___cpp2rust_tree_link = (*from).parent;
    if ((parent) == (header)) {
        (*header).parent = to;
    } else if ((from) == ((*parent).left)) {
        (*parent).left = to;
    } else {
        (*parent).right = to;
    }
    if !((to).is_null()) {
        (*to).parent = parent;
    }
}
pub unsafe fn __cpp2rust_tree_rotate_left_97(
    mut header: *mut std___cpp2rust_tree_link,
    mut link: *mut std___cpp2rust_tree_link,
) {
    let mut up: *mut std___cpp2rust_tree_link = (*link).right;
    (*link).right = (*up).left;
    if !(((*up).left).is_null()) {
        (*(*up).left).parent = link;
    }
    __cpp2rust_tree_replace_96(header, link, up);
    (*up).left = link;
    (*link).parent = up;
}
pub unsafe fn __cpp2rust_tree_rotate_right_98(
    mut header: *mut std___cpp2rust_tree_link,
    mut link: *mut std___cpp2rust_tree_link,
) {
    let mut up: *mut std___cpp2rust_tree_link = (*link).left;
    (*link).left = (*up).right;
    if !(((*up).right).is_null()) {
        (*(*up).right).parent = link;
    }
    __cpp2rust_tree_replace_96(header, link, up);
    (*up).right = link;
    (*link).parent = up;
}
pub unsafe fn __cpp2rust_tree_insert_99(
    mut header: *mut std___cpp2rust_tree_link,
    mut parent: *mut std___cpp2rust_tree_link,
    mut left: bool,
    mut link: *mut std___cpp2rust_tree_link,
) {
    (*link).parent = parent;
    (*link).left = std::ptr::null_mut();
    (*link).right = std::ptr::null_mut();
    (*link).red = true;
    if ((parent) == (header)) {
        (*header).parent = link;
        (*header).left = link;
        (*header).right = link;
    } else if left {
        (*parent).left = link;
        if ((parent) == ((*header).left)) {
            (*header).left = link;
        }
    } else {
        (*parent).right = link;
        if ((parent) == ((*header).right)) {
            (*header).right = link;
        }
    }
    'loop_: while ((link) != ((*header).parent)) && ((*(*link).parent).red) {
        parent = (*link).parent;
        let mut grandparent: *mut std___cpp2rust_tree_link = (*parent).parent;
        let mut parent_left: bool = ((parent) == ((*grandparent).left));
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
            if ((link) == ((*parent).right)) {
                __cpp2rust_tree_rotate_left_97(header, parent);
                link = parent;
                parent = (*link).parent;
            }
            (*parent).red = false;
            (*grandparent).red = true;
            __cpp2rust_tree_rotate_right_98(header, grandparent);
        } else {
            if ((link) == ((*parent).left)) {
                __cpp2rust_tree_rotate_right_98(header, parent);
                link = parent;
                parent = (*link).parent;
            }
            (*parent).red = false;
            (*grandparent).red = true;
            __cpp2rust_tree_rotate_left_97(header, grandparent);
        }
    }
    (*(*header).parent).red = false;
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ {
    pub __link_: *mut std___cpp2rust_tree_link,
}
impl std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn constructor_2(this: *mut Self, mut link: *mut std___cpp2rust_tree_link) {
        (&raw mut (*this).__link_).write(link);
    }
    pub unsafe fn operator_deref(this: LvalueRef<Const<Self>>) -> LvalueRef<(i32, i32)> {
        let this =
            (this.as_ptr() as *const std___cpp2rust_tree_iterator_std_pair_const_int__int___false_);
        return LvalueRef::bind(
            &mut (*(derived_ptr!(
                (*this).__link_,
                std___cpp2rust_tree_node_std_pair_const_int__int__,
                __base
            ) as *mut std___cpp2rust_tree_node_std_pair_const_int__int__))
                .value,
        );
    }
    pub unsafe fn operator_inc_6(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std___cpp2rust_tree_iterator_std_pair_const_int__int___false_> {
        let this =
            (this.as_ptr() as *mut std___cpp2rust_tree_iterator_std_pair_const_int__int___false_);
        (*this).__link_ = __cpp2rust_tree_next_94((*this).__link_);
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn operator_post_inc_7(
        this: LvalueRef<Self>,
        mut _a0: i32,
    ) -> std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ {
        let this =
            (this.as_ptr() as *mut std___cpp2rust_tree_iterator_std_pair_const_int__int___false_);
        let mut old: std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ = (*this);
        (*this).__link_ = __cpp2rust_tree_next_94((*this).__link_);
        return old;
    }
}
impl IteratorTraits for std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ {
    type DifferenceType = isize;
    type ValueType = (i32, i32);
    type Pointer = *mut (i32, i32);
    type Reference = LvalueRef<(i32, i32)>;
    type IteratorCategory = BidirectionalIteratorTag;
}
impl Default for std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ {
    fn default() -> Self {
        unsafe {
            std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ {
                __link_: std::ptr::null_mut(),
            }
        }
    }
}
impl std___cpp2rust_tree_iterator_std_pair_const_int__int___true_ {
    pub unsafe fn constructor_3_1(
        this: *mut Self,
        other: LvalueRef<Const<std___cpp2rust_tree_iterator_std_pair_const_int__int___false_>>,
    ) {
        let other = (other.as_ptr()
            as *const std___cpp2rust_tree_iterator_std_pair_const_int__int___false_);
        (&raw mut (*this).__link_).write((*other).__link_);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_tree_iterator_std_pair_const_int__int___true_ {
    pub __link_: *mut std___cpp2rust_tree_link,
}
impl std___cpp2rust_tree_iterator_std_pair_const_int__int___true_ {}
impl IteratorTraits for std___cpp2rust_tree_iterator_std_pair_const_int__int___true_ {
    type DifferenceType = isize;
    type ValueType = (i32, i32);
    type Pointer = *const (i32, i32);
    type Reference = LvalueRef<Const<(i32, i32)>>;
    type IteratorCategory = BidirectionalIteratorTag;
}
pub unsafe fn operator_eq_83(
    a: LvalueRef<Const<std___cpp2rust_tree_iterator_std_pair_const_int__int___false_>>,
    b: LvalueRef<Const<std___cpp2rust_tree_iterator_std_pair_const_int__int___false_>>,
) -> bool {
    let a = (a.as_ptr() as *const std___cpp2rust_tree_iterator_std_pair_const_int__int___false_);
    let b = (b.as_ptr() as *const std___cpp2rust_tree_iterator_std_pair_const_int__int___false_);
    return (((*a).__link_) == ((*b).__link_));
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord)]
pub struct std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_
{
    header_: *mut std___cpp2rust_tree_link,
    size_: usize,
    compare_: std_less_int_,
    allocator_: CxxAllocator<(i32, i32)>,
}
impl std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_ { pub unsafe fn constructor_7(this: *mut Self, values: ParameterObject<CxxInitializerList<(i32, i32)> >, ) { let values = (values.as_ptr() as *mut CxxInitializerList<(i32, i32)> ); (&raw mut (*this).header_).write((Box::leak(Box::<std___cpp2rust_tree_link >::new(<std___cpp2rust_tree_link >::default() )) as *mut std___cpp2rust_tree_link ) ); (&raw mut (*this).size_).write(0_usize ); (&raw mut (*this).compare_).write(<std_less_int_ >::default() ); (&raw mut (*this).allocator_).write(CxxAllocator::zero_init() ); let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).allocator_));
 } }); std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::__reset ( LvalueRef::bind(this ) , ) ;
( { let _first: *const (i32, i32)  = (( * values ) ).begin() ; let _last: *const (i32, i32)  = (( * values ) ).end() ; std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::insert_42_const_struct_std_pair_const_int__int__ptr_0 ( LvalueRef::bind(this ) , _first , _last , ) } ) ;
} pub unsafe fn constructor_10(this: *mut Self, other: LvalueRef<Const<std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_ >>, ) { let other = (other.as_ptr() as *const std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_ ); (&raw mut (*this).header_).write((Box::leak(Box::<std___cpp2rust_tree_link >::new(<std___cpp2rust_tree_link >::default() )) as *mut std___cpp2rust_tree_link ) ); (&raw mut (*this).size_).write(0_usize ); (&raw mut (*this).compare_).write(( * other ) . compare_ ); __cpp2rust_copied_15 ( &raw mut (*this).allocator_ , LvalueRef ::bind ( & ( * other ) . allocator_ ) , ) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).allocator_));
 } }); std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::__reset ( LvalueRef::bind(this ) , ) ;
std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::__copy_from ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
} pub unsafe fn constructor_12(this: *mut Self, other: RvalueRef<std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_ >, ) { let other = (other.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_ ); (&raw mut (*this).header_).write(( * other ) . header_ ); (&raw mut (*this).size_).write(( * other ) . size_ ); (&raw mut (*this).compare_).write(( * other ) . compare_ ); (&raw mut (*this).allocator_).write(Default::default() ); let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).allocator_));
 } }); ( * other ) . header_ = (Box::leak(Box::<std___cpp2rust_tree_link >::new(<std___cpp2rust_tree_link >::default() )) as *mut std___cpp2rust_tree_link ) ;
std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::__reset ( LvalueRef::bind(&raw mut ( * other ) ) , ) ;
} pub unsafe fn begin_18 ( this: LvalueRef<Self> , ) -> std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_ ); return { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_int__int___false_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_int__int___false_::constructor_2(&raw mut __v, ( * ( * this ) . header_ ) . left ) ;
__v } ;
} pub unsafe fn end_21 ( this: LvalueRef<Self> , ) -> std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_ ); return { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_int__int___false_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_int__int___false_::constructor_2(&raw mut __v, ( * this ) . header_ ) ;
__v } ;
} pub unsafe fn clear ( this: LvalueRef<Self> , ) { let _noexcept = ::libcc2rs::NoExcept::new(); let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_ ); ( { let _link: *mut std___cpp2rust_tree_link  = ( * ( * this ) . header_ ) . parent ; std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::__destroy ( LvalueRef::bind(this ) , _link , ) } ) ;
std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::__reset ( LvalueRef::bind(this ) , ) ;
} pub unsafe fn lower_bound_58 ( this: LvalueRef<Self> , key: LvalueRef<Const<i32 >>, ) -> std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_ ); let key = (key.as_ptr() as *const i32 ); return { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_int__int___false_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_int__int___false_::constructor_2(&raw mut __v, std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::__lower_bound_79_int ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind ( key ) , ) ) ;
__v } ;
} unsafe fn __delete ( this: LvalueRef<Const<Self>> , mut node : *mut std___cpp2rust_tree_node_std_pair_const_int__int__ , ) { let this = (this.as_ptr() as *const std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_ ); __cpp2rust_delete_10 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , node , ) ;
} unsafe fn __take ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_ >, ) { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_ ); let other = (other.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_ ); if ( { let _a: *const CxxAllocator<(i32, i32)>  = & ( * this ) . allocator_ ; let _b: *const CxxAllocator<(i32, i32)>  = & ( * other ) . allocator_ ; __cpp2rust_same_allocator_18 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( _b ) , ) } ) { swap((& mut ( * this ) . header_ ).bind_lvalue(), (& mut ( * other ) . header_ ).bind_lvalue()) ;
swap(((& mut ( * this ) . size_  as *mut usize).cast::<u64>()).bind_lvalue(), ((& mut ( * other ) . size_  as *mut usize).cast::<u64>()).bind_lvalue()) ;
;
return ;
;
} { let mut position : std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ = std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::begin_18 ( LvalueRef::bind(&raw mut ( * other ) ) , ) ;
;
;
'loop_: while { temporary!(__tmp_128: std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ = ZeroInitialization::zero_init());! ( ( { let _a: *const std___cpp2rust_tree_iterator_std_pair_const_int__int___false_  = & position ; temporary!(__tmp_128 = std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::end_21 ( LvalueRef::bind(&raw mut ( * other ) ) , ) ); operator_eq_83 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( & mut __tmp_128 ) , ) } ) ) } { 'for_body: { { temporary!(__tmp_129: std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ = ZeroInitialization::zero_init());( { let _hint: std___cpp2rust_tree_iterator_std_pair_const_int__int___true_  = { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_int__int___true_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_int__int___true_::constructor_3_1(&raw mut __v, LvalueRef::bind(temporary!(__tmp_129 = std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::end_21 ( LvalueRef::bind(this ) , ) ) )) ;
__v } ; let _node: *mut std___cpp2rust_tree_node_std_pair_const_int__int__  = std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::__new_75_struct_std_pair_const_int__int_ ( LvalueRef::bind(( this ) .cast_const() ) , RvalueRef ::bind ( & mut ( * ((std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ :: operator_deref ( LvalueRef::bind(&raw const position ) , ) ).as_ptr() as *mut (i32, i32) ) ) ) , ) ; std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::__insert_hint ( LvalueRef::bind(this ) , _hint , _node , ) } ) } ;
} std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ :: operator_inc_6 ( LvalueRef::bind(&raw mut position ) , ) ;
} } std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::clear ( LvalueRef::bind(&raw mut ( * other ) ) , ) ;
} unsafe fn __key ( mut link : *const std___cpp2rust_tree_link , ) -> LvalueRef<Const<i32 >> { return LvalueRef ::bind ( ((std___cpp2rust_key_of_map_int__int_::key ( LvalueRef ::bind ( & ( * (derived_ptr!(link , std___cpp2rust_tree_node_std_pair_const_int__int__, __base) as *const std___cpp2rust_tree_node_std_pair_const_int__int__ ) ) . value ) , ) ).as_ptr() as *const i32 ) ) ;
} unsafe fn __unique_parent ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<i32 >>, ) -> *mut std___cpp2rust_tree_link { let this = (this.as_ptr() as *const std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_ ); let key = (key.as_ptr() as *const i32 ); let mut parent : *mut std___cpp2rust_tree_link = ( * this ) . header_ ;
;
;
let mut link : *mut std___cpp2rust_tree_link = ( * ( * this ) . header_ ) . parent ;
;
;
let mut left : bool = true ;
;
;
'loop_: while ! ( ( link ).is_null() ) { parent = link ;
left = std_less_int_ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind ( key ) , LvalueRef ::bind ( ((std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::__key ( ( link ) .cast_const() , ) ).as_ptr() as *const i32 ) ) , ) ;
link = if left { ( * link ) . left } else { ( * link ) . right } ;
} let mut previous : *mut std___cpp2rust_tree_link = parent ;
;
;
if left { if ( ( parent ) == ( ( * ( * this ) . header_ ) . left ) ) { return parent ;
} previous = __cpp2rust_tree_previous_95 ( parent , ) ;
} return if std_less_int_ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind ( ((std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::__key ( ( previous ) .cast_const() , ) ).as_ptr() as *const i32 ) ) , LvalueRef ::bind ( key ) , ) { parent } else { std::ptr::null_mut() } ;
} unsafe fn __attach ( this: LvalueRef<Self> , mut parent : *mut std___cpp2rust_tree_link , mut node : *mut std___cpp2rust_tree_node_std_pair_const_int__int__ , ) -> std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_ ); let mut left : bool = ( ( ( parent ) == ( ( * this ) . header_ ) ) ) || ( std_less_int_ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind ( ((std___cpp2rust_key_of_map_int__int_::key ( LvalueRef ::bind ( & ( * node ) . value ) , ) ).as_ptr() as *const i32 ) ) , LvalueRef ::bind ( ((std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::__key ( ( parent ) .cast_const() , ) ).as_ptr() as *const i32 ) ) , ) ) ;
;
;
__cpp2rust_tree_insert_99 ( ( * this ) . header_ , parent , left , (base_ptr!(node , __base) as *mut std___cpp2rust_tree_link ) , ) ;
( * this ) . size_ .prefix_inc() ;
return { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_int__int___false_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_int__int___false_::constructor_2(&raw mut __v, (base_ptr!(node , __base) as *mut std___cpp2rust_tree_link ) ) ;
__v } ;
} unsafe fn __insert_node ( this: LvalueRef<Self> , __return: *mut (std___cpp2rust_tree_iterator_std_pair_const_int__int___false_, bool) , mut node : *mut std___cpp2rust_tree_node_std_pair_const_int__int__ , ) { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_ ); { let mut parent : *mut std___cpp2rust_tree_link = std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::__unique_parent ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind ( ((std___cpp2rust_key_of_map_int__int_::key ( LvalueRef ::bind ( & ( * node ) . value ) , ) ).as_ptr() as *const i32 ) ) , ) ;
;
;
if ( parent ).is_null() { let mut position : std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ = std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::lower_bound_58 ( LvalueRef::bind(this ) , LvalueRef ::bind ( ((std___cpp2rust_key_of_map_int__int_::key ( LvalueRef ::bind ( & ( * node ) . value ) , ) ).as_ptr() as *const i32 ) ) , ) ;
;
;
std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::__delete ( LvalueRef::bind(( this ) .cast_const() ) , node , ) ;
__return .write ( ((position ), (false )) ) ;
return ;
;
} __return .write ( ((std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::__attach ( LvalueRef::bind(this ) , parent , node , ) ), (true )) ) ;
return ;
;
} panic!("ub: non-void function does not return a value") } unsafe fn __insert_hint ( this: LvalueRef<Self> , mut hint : std___cpp2rust_tree_iterator_std_pair_const_int__int___true_ , mut node : *mut std___cpp2rust_tree_node_std_pair_const_int__int__ , ) -> std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_ ); { return { temporary!(__tmp_130: (std___cpp2rust_tree_iterator_std_pair_const_int__int___false_, bool) = ZeroInitialization::zero_init());((*temporary!(__tmp_130, std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::__insert_node ( LvalueRef::bind(this ) , &raw mut __tmp_130 , node , ) ) ) ).0 } ;
} panic!("ub: non-void function does not return a value") } unsafe fn __reset ( this: LvalueRef<Self> , ) { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_ ); ( * ( * this ) . header_ ) . parent = std::ptr::null_mut() ;
( * ( * this ) . header_ ) . left = ( * this ) . header_ ;
( * ( * this ) . header_ ) . right = ( * this ) . header_ ;
( * this ) . size_ = 0_usize ;
} unsafe fn __destroy ( this: LvalueRef<Self> , mut link : *mut std___cpp2rust_tree_link , ) { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_ ); 'loop_: while ! ( ( link ).is_null() ) { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::__destroy ( LvalueRef::bind(this ) , ( * link ) . right , ) ;
let mut left : *mut std___cpp2rust_tree_link = ( * link ) . left ;
;
;
std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::__delete ( LvalueRef::bind(( this ) .cast_const() ) , (derived_ptr!(link , std___cpp2rust_tree_node_std_pair_const_int__int__, __base) as *mut std___cpp2rust_tree_node_std_pair_const_int__int__ ) , ) ;
link = left ;
} } unsafe fn __copy ( this: LvalueRef<Self> , mut from : *const std___cpp2rust_tree_link , mut parent : *mut std___cpp2rust_tree_link , ) -> *mut std___cpp2rust_tree_link { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_ ); let mut top : *mut std___cpp2rust_tree_link = std::ptr::null_mut() ;
;
;
'loop_: while ! ( ( from ).is_null() ) { let mut link : *mut std___cpp2rust_tree_link = (base_ptr!(std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::__new_75_const_struct_std_pair_const_int__int__ref ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind ( & ( * (derived_ptr!(from , std___cpp2rust_tree_node_std_pair_const_int__int__, __base) as *const std___cpp2rust_tree_node_std_pair_const_int__int__ ) ) . value ) , ) , __base) as *mut std___cpp2rust_tree_link ) ;
;
;
( * link ) . red = ( * from ) . red ;
( * link ) . parent = parent ;
if ( top ).is_null() { top = link ;
} else { ( * parent ) . left = link ;
} ( * link ) . right = std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::__copy ( LvalueRef::bind(this ) , ( ( * from ) . right ) .cast_const() , link , ) ;
parent = link ;
from = ( ( * from ) . left ) .cast_const() ;
} return top ;
} unsafe fn __copy_from ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_ >>, ) { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_ ); let other = (other.as_ptr() as *const std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_ ); if ( ( ( * other ) . size_ ) == ( 0_usize ) ) { ;
return ;
;
} ( * ( * this ) . header_ ) . parent = ( { let _from: *const std___cpp2rust_tree_link  = ( ( * ( * other ) . header_ ) . parent ) .cast_const() ; let _parent: *mut std___cpp2rust_tree_link  = ( * this ) . header_ ; std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::__copy ( LvalueRef::bind(this ) , _from , _parent , ) } ) ;
( * ( * this ) . header_ ) . left = ( * ( * this ) . header_ ) . parent ;
'loop_: while ! ( ( ( * ( * ( * this ) . header_ ) . left ) . left ).is_null() ) { ( * ( * this ) . header_ ) . left = ( * ( * ( * this ) . header_ ) . left ) . left ;
} ( * ( * this ) . header_ ) . right = ( * ( * this ) . header_ ) . parent ;
'loop_: while ! ( ( ( * ( * ( * this ) . header_ ) . right ) . right ).is_null() ) { ( * ( * this ) . header_ ) . right = ( * ( * ( * this ) . header_ ) . right ) . right ;
} ( * this ) . size_ = ( * other ) . size_ ;
} pub unsafe fn insert_42_const_struct_std_pair_const_int__int__ptr_0 ( this: LvalueRef<Self> , mut first : *const (i32, i32) , mut last : *const (i32, i32) , ) { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_ ); 'loop_: while ( ( first ) != ( last ) ) { { temporary!(__tmp_131: std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ = ZeroInitialization::zero_init());( { let _hint: std___cpp2rust_tree_iterator_std_pair_const_int__int___true_  = { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_int__int___true_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_int__int___true_::constructor_3_1(&raw mut __v, LvalueRef::bind(temporary!(__tmp_131 = std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::end_21 ( LvalueRef::bind(this ) , ) ) )) ;
__v } ; let _node: *mut std___cpp2rust_tree_node_std_pair_const_int__int__  = std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::__new_75_const_struct_std_pair_const_int__int__ref ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind ( & ( * first ) ) , ) ; std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::__insert_hint ( LvalueRef::bind(this ) , _hint , _node , ) } ) } ;
first .prefix_inc() ;
} } unsafe fn __new_75_const_struct_std_pair_const_int__int__ref ( this: LvalueRef<Const<Self>> , args: LvalueRef<Const<(i32, i32) >>, ) -> *mut std___cpp2rust_tree_node_std_pair_const_int__int__ { let this = (this.as_ptr() as *const std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_ ); let args = (args.as_ptr() as *const (i32, i32) ); return __cpp2rust_new_node_0 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , LvalueRef ::bind ( args ) , ) ;
} unsafe fn __new_75_struct_std_pair_const_int__int_ ( this: LvalueRef<Const<Self>> , args: RvalueRef<(i32, i32) >, ) -> *mut std___cpp2rust_tree_node_std_pair_const_int__int__ { let this = (this.as_ptr() as *const std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_ ); let args = (args.as_ptr() as *mut (i32, i32) ); return __cpp2rust_new_node_5 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , RvalueRef ::bind ( args ) , ) ;
} unsafe fn __lower_bound_79_int ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<i32 >>, ) -> *mut std___cpp2rust_tree_link { let this = (this.as_ptr() as *const std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_ ); let key = (key.as_ptr() as *const i32 ); let mut bound : *mut std___cpp2rust_tree_link = ( * this ) . header_ ;
;
;
let mut link : *mut std___cpp2rust_tree_link = ( * ( * this ) . header_ ) . parent ;
;
;
'loop_: while ! ( ( link ).is_null() ) { if ! ( std_less_int_ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind ( ((std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::__key ( ( link ) .cast_const() , ) ).as_ptr() as *const i32 ) ) , LvalueRef ::bind ( key ) , ) ) { bound = link ;
link = ( * link ) . left ;
} else { link = ( * link ) . right ;
} } return bound ;
} }
impl Destructible for std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_ { unsafe fn destroy ( this: LvalueRef<Self> , ) { let _noexcept = ::libcc2rs::NoExcept::new(); let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_ ); ( { let _link: *mut std___cpp2rust_tree_link  = ( * ( * this ) . header_ ) . parent ; std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::__destroy ( LvalueRef::bind(this ) , _link , ) } ) ;
{ let __p = ( * this ) . header_ ;
if !__p.is_null() { ::std::mem::drop(Box::from_raw(__p)) } } ;
Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).allocator_));
} }
impl CopyAssignable for std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_ { unsafe fn copy_assign ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_ >>, ) -> LvalueRef<std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_ > { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_ ); let other = (other.as_ptr() as *const std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_ ); if ( ( ( this ) .cast_const() ) != ( ( other ) ) ) { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::clear ( LvalueRef::bind(this ) , ) ;
( * this ) . compare_ = ( * other ) . compare_ ;
( { let _allocator: *mut CxxAllocator<(i32, i32)>  = & mut ( * this ) . allocator_ ; let _other: *const CxxAllocator<(i32, i32)>  = & ( * other ) . allocator_ ; __cpp2rust_copy_allocator_29 ( LvalueRef ::bind ( _allocator ) , LvalueRef ::bind ( _other ) , ) } ) ;
std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::__copy_from ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
} return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
impl MoveAssignable for std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_ { unsafe fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_ >, ) -> LvalueRef<std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_ > { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_ ); let other = (other.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_ ); if ( ( this ) != ( ( other ) ) ) { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::clear ( LvalueRef::bind(this ) , ) ;
if ( { let _a: *const CxxAllocator<(i32, i32)>  = & ( * this ) . allocator_ ; let _b: *const CxxAllocator<(i32, i32)>  = & ( * other ) . allocator_ ; __cpp2rust_takes_memory_21 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( _b ) , ) } ) { ( { let _allocator: *mut CxxAllocator<(i32, i32)>  = & mut ( * this ) . allocator_ ; let _other: *mut CxxAllocator<(i32, i32)>  = & mut ( * other ) . allocator_ ; __cpp2rust_move_allocator_24 ( LvalueRef ::bind ( _allocator ) , LvalueRef ::bind ( _other ) , ) } ) ;
swap((& mut ( * this ) . header_ ).bind_lvalue(), (& mut ( * other ) . header_ ).bind_lvalue()) ;
swap(((& mut ( * this ) . size_  as *mut usize).cast::<u64>()).bind_lvalue(), ((& mut ( * other ) . size_  as *mut usize).cast::<u64>()).bind_lvalue()) ;
} else { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::__take ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
} ( * this ) . compare_ = ( * other ) . compare_ ;
} return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_map_int__int__value_compare {
    compare_: std_less_int_,
}
impl std_map_int__int__value_compare {}
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct std_map_int__int__std_less_int___std_allocator_std_pair_const_int__int___ { pub __base : std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_ , }
impl Upcast<std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_> for std_map_int__int__std_less_int___std_allocator_std_pair_const_int__int___ { unsafe fn upcast(__p: *mut std_map_int__int__std_less_int___std_allocator_std_pair_const_int__int___ ) -> *mut std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_  { (base_ptr!(__p, __base) as *mut std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_ ) } }
impl Downcast<std_map_int__int__std_less_int___std_allocator_std_pair_const_int__int___> for std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_ { unsafe fn downcast(__p: *mut std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_ ) -> *mut std_map_int__int__std_less_int___std_allocator_std_pair_const_int__int___  { (derived_ptr!(__p, std_map_int__int__std_less_int___std_allocator_std_pair_const_int__int___, __base) as *mut std_map_int__int__std_less_int___std_allocator_std_pair_const_int__int___ ) } }
impl std_map_int__int__std_less_int___std_allocator_std_pair_const_int__int___ {
    pub unsafe fn constructor_3(
        this: *mut Self,
        _a0: LvalueRef<
            Const<std_map_int__int__std_less_int___std_allocator_std_pair_const_int__int___>,
        >,
    ) {
        let _a0 = (_a0.as_ptr()
            as *const std_map_int__int__std_less_int___std_allocator_std_pair_const_int__int___);
        std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::constructor_10(&raw mut (*this).__base, LvalueRef::bind(& ( * _a0 ) . __base )) ;
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
    }
    pub unsafe fn constructor_4(
        this: *mut Self,
        _a0: RvalueRef<std_map_int__int__std_less_int___std_allocator_std_pair_const_int__int___>,
    ) {
        let _a0 = (_a0.as_ptr()
            as *mut std_map_int__int__std_less_int___std_allocator_std_pair_const_int__int___);
        std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::constructor_12(&raw mut (*this).__base, RvalueRef::bind(& mut ( * _a0 ) . __base )) ;
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
    }
    pub unsafe fn constructor_11(
        this: *mut Self,
        __a0: ParameterObject<CxxInitializerList<(i32, i32)>>,
    ) {
        let __a0 = (__a0.as_ptr() as *mut CxxInitializerList<(i32, i32)>);
        {
            temporary!(__tmp_132: CxxInitializerList<(i32, i32)> = ZeroInitialization::zero_init());
            std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::constructor_7(&raw mut (*this).__base, ParameterObject::bind(temporary!(__tmp_132 = ( * __a0 ) .clone() )) )
        };
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
    }
}
pub unsafe fn show_100(
    m: LvalueRef<Const<std_flat_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int__std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______std_vector_int__std_allocator_int___ >>,
) {
    let m = (m.as_ptr() as *const std_flat_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int__std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______std_vector_int__std_allocator_int___ );
    {
        let mut __begin0 : std___cpp2rust_flat_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____const_int____gnu_cxx___normal_iterator_const_std_basic_string_char__std_char_traits_char___std_allocator_char___ptr__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_________gnu_cxx___normal_iterator_const_int_ptr__std_vector_int__std_allocator_int____ = std___cpp2rust_flat_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int__std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______std_vector_int__std_allocator_int____true_::begin_16 ( LvalueRef::bind(&raw const ( * m ) . __base ) , ) ;
        let mut __end0 : std___cpp2rust_flat_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____const_int____gnu_cxx___normal_iterator_const_std_basic_string_char__std_char_traits_char___std_allocator_char___ptr__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_________gnu_cxx___normal_iterator_const_int_ptr__std_vector_int__std_allocator_int____ = std___cpp2rust_flat_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int__std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______std_vector_int__std_allocator_int____true_::end_17 ( LvalueRef::bind(&raw const ( * m ) . __base ) , ) ;
        'loop_: while !({
            let _a: *const std___cpp2rust_flat_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____const_int____gnu_cxx___normal_iterator_const_std_basic_string_char__std_char_traits_char___std_allocator_char___ptr__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_________gnu_cxx___normal_iterator_const_int_ptr__std_vector_int__std_allocator_int____  = & __begin0 ;
            operator_eq_77(LvalueRef::bind(_a), LvalueRef::bind(&__end0))
        }) {
            'for_body: {
                object!(
                    __decomp_101,
                    ((LvalueRef<Const<Vec<libc::c_char>>>, LvalueRef<Const<i32>>)),
                    |__decomp_101| {
                        std___cpp2rust_flat_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____const_int____gnu_cxx___normal_iterator_const_std_basic_string_char__std_char_traits_char___std_allocator_char___ptr__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_________gnu_cxx___normal_iterator_const_int_ptr__std_vector_int__std_allocator_int____ :: operator_deref ( LvalueRef::bind(&raw const __begin0 ) , __decomp_101 , )
                    }
                );
                let k: *const Vec<libc::c_char> =
                    ((*(&mut *(__decomp_101).get_mut::<0>())).as_ptr() as *const Vec<libc::c_char>);
                let v: *const i32 =
                    ((*(&mut *(__decomp_101).get_mut::<1>())).as_ptr() as *const i32);
                {
                    {
                        {
                            {
                                (*libcc2rs::cout_unsafe()).put_str(&string_bytes((&(*k))));
                            };
                            {
                                (*libcc2rs::cout_unsafe()).put(('=' as libc::c_char));
                            }
                        };
                        {
                            (*libcc2rs::cout_unsafe()).put((*v));
                        }
                    };
                    {
                        (*libcc2rs::cout_unsafe()).put((' ' as libc::c_char));
                    }
                };
            }
            std___cpp2rust_flat_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____const_int____gnu_cxx___normal_iterator_const_std_basic_string_char__std_char_traits_char___std_allocator_char___ptr__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_________gnu_cxx___normal_iterator_const_int_ptr__std_vector_int__std_allocator_int____ :: operator_inc_7 ( LvalueRef::bind(&raw mut __begin0 ) , ) ;
        }
    }
    {
        match (({
            (*libcc2rs::cout_unsafe()).put(('|' as libc::c_char));
            &raw mut (*libcc2rs::cout_unsafe())
        } as *mut Stream),)
        {
            (__tmp_133,) => {
                (( * __tmp_133 ) ).put((( std___cpp2rust_flat_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int__std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______std_vector_int__std_allocator_int____true_::size ( LvalueRef::bind(&raw const ( * m ) . __base ) , ) as u64 ) ));
            }
        };
        {
            (*libcc2rs::cout_unsafe()).put(('\n' as libc::c_char));
        }
    };
}
pub unsafe fn show_102(
    m: LvalueRef<Const<std_flat_multimap_int__char__std_greater_int___std_vector_int__std_allocator_int____std_vector_char__std_allocator_char___ >>,
) {
    let m = (m.as_ptr() as *const std_flat_multimap_int__char__std_greater_int___std_vector_int__std_allocator_int____std_vector_char__std_allocator_char___ );
    {
        let mut __begin0 : std___cpp2rust_flat_iterator_int__const_char____gnu_cxx___normal_iterator_const_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_const_char_ptr__std_vector_char__std_allocator_char____ = std___cpp2rust_flat_map_int__char__std_greater_int___std_vector_int__std_allocator_int____std_vector_char__std_allocator_char____false_::begin_16 ( LvalueRef::bind(&raw const ( * m ) . __base ) , ) ;
        let mut __end0 : std___cpp2rust_flat_iterator_int__const_char____gnu_cxx___normal_iterator_const_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_const_char_ptr__std_vector_char__std_allocator_char____ = std___cpp2rust_flat_map_int__char__std_greater_int___std_vector_int__std_allocator_int____std_vector_char__std_allocator_char____false_::end_17 ( LvalueRef::bind(&raw const ( * m ) . __base ) , ) ;
        'loop_: while !({
            let _a: *const std___cpp2rust_flat_iterator_int__const_char____gnu_cxx___normal_iterator_const_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_const_char_ptr__std_vector_char__std_allocator_char____  = & __begin0 ;
            operator_eq_80(LvalueRef::bind(_a), LvalueRef::bind(&__end0))
        }) {
            'for_body: {
                object!(
                    __decomp_103,
                    ((LvalueRef<Const<i32>>, LvalueRef<Const<libc::c_char>>)),
                    |__decomp_103| {
                        std___cpp2rust_flat_iterator_int__const_char____gnu_cxx___normal_iterator_const_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_const_char_ptr__std_vector_char__std_allocator_char____ :: operator_deref ( LvalueRef::bind(&raw const __begin0 ) , __decomp_103 , )
                    }
                );
                let k: *const i32 =
                    ((*(&mut *(__decomp_103).get_mut::<0>())).as_ptr() as *const i32);
                let v: *const libc::c_char =
                    ((*(&mut *(__decomp_103).get_mut::<1>())).as_ptr() as *const libc::c_char);
                {
                    {
                        {
                            {
                                (*libcc2rs::cout_unsafe()).put((*k));
                            };
                            {
                                (*libcc2rs::cout_unsafe()).put(('=' as libc::c_char));
                            }
                        };
                        {
                            (*libcc2rs::cout_unsafe()).put((*v));
                        }
                    };
                    {
                        (*libcc2rs::cout_unsafe()).put((' ' as libc::c_char));
                    }
                };
            }
            std___cpp2rust_flat_iterator_int__const_char____gnu_cxx___normal_iterator_const_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_const_char_ptr__std_vector_char__std_allocator_char____ :: operator_inc_7 ( LvalueRef::bind(&raw mut __begin0 ) , ) ;
        }
    }
    {
        match (({
            (*libcc2rs::cout_unsafe()).put(('|' as libc::c_char));
            &raw mut (*libcc2rs::cout_unsafe())
        } as *mut Stream),)
        {
            (__tmp_134,) => {
                (( * __tmp_134 ) ).put((( std___cpp2rust_flat_map_int__char__std_greater_int___std_vector_int__std_allocator_int____std_vector_char__std_allocator_char____false_::size ( LvalueRef::bind(&raw const ( * m ) . __base ) , ) as u64 ) ));
            }
        };
        {
            (*libcc2rs::cout_unsafe()).put(('\n' as libc::c_char));
        }
    };
}
pub unsafe fn show_104(
    m: LvalueRef<Const<std_flat_map_int__int__std_less_int___std_vector_int__std_allocator_int____std_vector_int__std_allocator_int___ >>,
) {
    let m = (m.as_ptr() as *const std_flat_map_int__int__std_less_int___std_vector_int__std_allocator_int____std_vector_int__std_allocator_int___ );
    {
        let mut __begin0 : std___cpp2rust_flat_iterator_int__const_int____gnu_cxx___normal_iterator_const_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_const_int_ptr__std_vector_int__std_allocator_int____ = std___cpp2rust_flat_map_int__int__std_less_int___std_vector_int__std_allocator_int____std_vector_int__std_allocator_int____true_::begin_16 ( LvalueRef::bind(&raw const ( * m ) . __base ) , ) ;
        let mut __end0 : std___cpp2rust_flat_iterator_int__const_int____gnu_cxx___normal_iterator_const_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_const_int_ptr__std_vector_int__std_allocator_int____ = std___cpp2rust_flat_map_int__int__std_less_int___std_vector_int__std_allocator_int____std_vector_int__std_allocator_int____true_::end_17 ( LvalueRef::bind(&raw const ( * m ) . __base ) , ) ;
        'loop_: while !({
            let _a: *const std___cpp2rust_flat_iterator_int__const_int____gnu_cxx___normal_iterator_const_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_const_int_ptr__std_vector_int__std_allocator_int____  = & __begin0 ;
            operator_eq_81(LvalueRef::bind(_a), LvalueRef::bind(&__end0))
        }) {
            'for_body: {
                object!(
                    __decomp_105,
                    ((LvalueRef<Const<i32>>, LvalueRef<Const<i32>>)),
                    |__decomp_105| {
                        std___cpp2rust_flat_iterator_int__const_int____gnu_cxx___normal_iterator_const_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_const_int_ptr__std_vector_int__std_allocator_int____ :: operator_deref ( LvalueRef::bind(&raw const __begin0 ) , __decomp_105 , )
                    }
                );
                let k: *const i32 =
                    ((*(&mut *(__decomp_105).get_mut::<0>())).as_ptr() as *const i32);
                let v: *const i32 =
                    ((*(&mut *(__decomp_105).get_mut::<1>())).as_ptr() as *const i32);
                {
                    {
                        {
                            {
                                (*libcc2rs::cout_unsafe()).put((*k));
                            };
                            {
                                (*libcc2rs::cout_unsafe()).put(('=' as libc::c_char));
                            }
                        };
                        {
                            (*libcc2rs::cout_unsafe()).put((*v));
                        }
                    };
                    {
                        (*libcc2rs::cout_unsafe()).put((' ' as libc::c_char));
                    }
                };
            }
            std___cpp2rust_flat_iterator_int__const_int____gnu_cxx___normal_iterator_const_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_const_int_ptr__std_vector_int__std_allocator_int____ :: operator_inc_7 ( LvalueRef::bind(&raw mut __begin0 ) , ) ;
        }
    }
    {
        match (({
            (*libcc2rs::cout_unsafe()).put(('|' as libc::c_char));
            &raw mut (*libcc2rs::cout_unsafe())
        } as *mut Stream),)
        {
            (__tmp_135,) => {
                (( * __tmp_135 ) ).put((( std___cpp2rust_flat_map_int__int__std_less_int___std_vector_int__std_allocator_int____std_vector_int__std_allocator_int____true_::size ( LvalueRef::bind(&raw const ( * m ) . __base ) , ) as u64 ) ));
            }
        };
        {
            (*libcc2rs::cout_unsafe()).put(('\n' as libc::c_char));
        }
    };
}
pub unsafe fn show_106(
    m: LvalueRef<Const<std_flat_map_int__std_basic_string_char__std_char_traits_char___std_allocator_char____std_less_int___std_deque_int__std_allocator_int____std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____ >>,
) {
    let m = (m.as_ptr() as *const std_flat_map_int__std_basic_string_char__std_char_traits_char___std_allocator_char____std_less_int___std_deque_int__std_allocator_int____std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____ );
    {
        let mut __begin0 : std___cpp2rust_flat_iterator_int__const_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_deque_iterator_int__true___std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true__ = std___cpp2rust_flat_map_int__std_basic_string_char__std_char_traits_char___std_allocator_char____std_less_int___std_deque_int__std_allocator_int____std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______true_::begin_16 ( LvalueRef::bind(&raw const ( * m ) . __base ) , ) ;
        let mut __end0 : std___cpp2rust_flat_iterator_int__const_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_deque_iterator_int__true___std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true__ = std___cpp2rust_flat_map_int__std_basic_string_char__std_char_traits_char___std_allocator_char____std_less_int___std_deque_int__std_allocator_int____std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______true_::end_17 ( LvalueRef::bind(&raw const ( * m ) . __base ) , ) ;
        'loop_: while !({
            let _a: *const std___cpp2rust_flat_iterator_int__const_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_deque_iterator_int__true___std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true__  = & __begin0 ;
            operator_eq_82(LvalueRef::bind(_a), LvalueRef::bind(&__end0))
        }) {
            'for_body: {
                object!(
                    __decomp_107,
                    ((LvalueRef<Const<i32>>, LvalueRef<Const<Vec<libc::c_char>>>)),
                    |__decomp_107| {
                        std___cpp2rust_flat_iterator_int__const_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_deque_iterator_int__true___std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true__ :: operator_deref ( LvalueRef::bind(&raw const __begin0 ) , __decomp_107 , )
                    }
                );
                let k: *const i32 =
                    ((*(&mut *(__decomp_107).get_mut::<0>())).as_ptr() as *const i32);
                let v: *const Vec<libc::c_char> =
                    ((*(&mut *(__decomp_107).get_mut::<1>())).as_ptr() as *const Vec<libc::c_char>);
                {
                    {
                        {
                            {
                                (*libcc2rs::cout_unsafe()).put((*k));
                            };
                            {
                                (*libcc2rs::cout_unsafe()).put(('=' as libc::c_char));
                            }
                        };
                        {
                            (*libcc2rs::cout_unsafe()).put_str(&string_bytes((&(*v))));
                        }
                    };
                    {
                        (*libcc2rs::cout_unsafe()).put((' ' as libc::c_char));
                    }
                };
            }
            std___cpp2rust_flat_iterator_int__const_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_deque_iterator_int__true___std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true__ :: operator_inc_7 ( LvalueRef::bind(&raw mut __begin0 ) , ) ;
        }
    }
    {
        match (({
            (*libcc2rs::cout_unsafe()).put(('|' as libc::c_char));
            &raw mut (*libcc2rs::cout_unsafe())
        } as *mut Stream),)
        {
            (__tmp_136,) => {
                (( * __tmp_136 ) ).put((( std___cpp2rust_flat_map_int__std_basic_string_char__std_char_traits_char___std_allocator_char____std_less_int___std_deque_int__std_allocator_int____std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______true_::size ( LvalueRef::bind(&raw const ( * m ) . __base ) , ) as u64 ) ));
            }
        };
        {
            (*libcc2rs::cout_unsafe()).put(('\n' as libc::c_char));
        }
    };
}
pub unsafe fn list_108(
    s: LvalueRef<Const<std_flat_set_int__std_less_int___std_vector_int__std_allocator_int___>>,
) {
    let s = (s.as_ptr()
        as *const std_flat_set_int__std_less_int___std_vector_int__std_allocator_int___);
    {
        object!(__begin0, (RandomAccessIterator<i32>), |__begin0| {
            std___cpp2rust_flat_set_int__std_less_int___std_vector_int__std_allocator_int____true_::begin ( LvalueRef::bind(&raw const ( * s ) . __base ) , __begin0 , )
        });
        object!(__end0, (RandomAccessIterator<i32>), |__end0| {
            std___cpp2rust_flat_set_int__std_less_int___std_vector_int__std_allocator_int____true_::end ( LvalueRef::bind(&raw const ( * s ) . __base ) , __end0 , )
        });
        'loop_: for _ in Iterator::new(
            (&mut __begin0).bind_lvalue(),
            (&mut __end0).bind_lvalue_const(),
        ) {
            let k: *const i32 = &(*((Indirection::indirection((&mut __begin0).bind_lvalue_const()))
                .as_ptr() as *const i32));
            {
                {
                    (*libcc2rs::cout_unsafe()).put((*k));
                };
                {
                    (*libcc2rs::cout_unsafe()).put((' ' as libc::c_char));
                }
            };
        }
    }
    {
        match (({
            (*libcc2rs::cout_unsafe()).put(('|' as libc::c_char));
            &raw mut (*libcc2rs::cout_unsafe())
        } as *mut Stream),)
        {
            (__tmp_137,) => {
                (( * __tmp_137 ) ).put((( std___cpp2rust_flat_set_int__std_less_int___std_vector_int__std_allocator_int____true_::size ( LvalueRef::bind(&raw const ( * s ) . __base ) , ) as u64 ) ));
            }
        };
        {
            (*libcc2rs::cout_unsafe()).put(('\n' as libc::c_char));
        }
    };
}
pub unsafe fn list_109(
    s: LvalueRef<Const<std_flat_multiset_std_basic_string_char__std_char_traits_char___std_allocator_char____std_less_void___std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____ >>,
) {
    let s = (s.as_ptr() as *const std_flat_multiset_std_basic_string_char__std_char_traits_char___std_allocator_char____std_less_void___std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____ );
    {
        object!(
            __begin0,
            (RandomAccessIterator<Vec<libc::c_char>>),
            |__begin0| {
                std___cpp2rust_flat_set_std_basic_string_char__std_char_traits_char___std_allocator_char____std_less_void___std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______false_::begin ( LvalueRef::bind(&raw const ( * s ) . __base ) , __begin0 , )
            }
        );
        object!(
            __end0,
            (RandomAccessIterator<Vec<libc::c_char>>),
            |__end0| {
                std___cpp2rust_flat_set_std_basic_string_char__std_char_traits_char___std_allocator_char____std_less_void___std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______false_::end ( LvalueRef::bind(&raw const ( * s ) . __base ) , __end0 , )
            }
        );
        'loop_: for _ in Iterator::new(
            (&mut __begin0).bind_lvalue(),
            (&mut __end0).bind_lvalue_const(),
        ) {
            let k: *const Vec<libc::c_char> =
                &(*((Indirection::indirection((&mut __begin0).bind_lvalue_const())).as_ptr()
                    as *const Vec<libc::c_char>));
            {
                {
                    (*libcc2rs::cout_unsafe()).put_str(&string_bytes((&(*k))));
                };
                {
                    (*libcc2rs::cout_unsafe()).put((' ' as libc::c_char));
                }
            };
        }
    }
    {
        match (({
            (*libcc2rs::cout_unsafe()).put(('|' as libc::c_char));
            &raw mut (*libcc2rs::cout_unsafe())
        } as *mut Stream),)
        {
            (__tmp_138,) => {
                (( * __tmp_138 ) ).put((( std___cpp2rust_flat_set_std_basic_string_char__std_char_traits_char___std_allocator_char____std_less_void___std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______false_::size ( LvalueRef::bind(&raw const ( * s ) . __base ) , ) as u64 ) ));
            }
        };
        {
            (*libcc2rs::cout_unsafe()).put(('\n' as libc::c_char));
        }
    };
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    object!(m, (std_flat_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int__std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______std_vector_int__std_allocator_int___ ), |m| { temporary!(__tmp_140: [ (Vec<libc::c_char>, i32) ; 4] = ZeroInitialization::zero_init());temporary!(__tmp_139: CxxInitializerList<(Vec<libc::c_char>, i32)> = ZeroInitialization::zero_init());temporary!(__tmp_141: std_less_std_basic_string_char__std_char_traits_char___std_allocator_char___ = ZeroInitialization::zero_init());std_flat_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int__std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______std_vector_int__std_allocator_int___::constructor_12(m, ParameterObject::bind(temporary!(__tmp_139 = CxxInitializerList::new(((temporary!(__tmp_140 = [ ((std::slice::from_raw_parts((c"b" .as_ptr() ), (0..).take_while(|&i| *(c"b" .as_ptr() ).add(i) != 0).count() + 1).to_vec() ), (2 )) , ((std::slice::from_raw_parts((c"a" .as_ptr() ), (0..).take_while(|&i| *(c"a" .as_ptr() ).add(i) != 0).count() + 1).to_vec() ), (1 )) , ((std::slice::from_raw_parts((c"c" .as_ptr() ), (0..).take_while(|&i| *(c"c" .as_ptr() ).add(i) != 0).count() + 1).to_vec() ), (3 )) , ((std::slice::from_raw_parts((c"a" .as_ptr() ), (0..).take_while(|&i| *(c"a" .as_ptr() ).add(i) != 0).count() + 1).to_vec() ), (9 )) , ] )  as *const (Vec<libc::c_char>, i32) )), 4) )) , LvalueRef::bind(temporary!(__tmp_141 = <std_less_std_basic_string_char__std_char_traits_char___std_allocator_char___ >::default() ) ))  });
    show_100(LvalueRef::bind(&m));
    {
        temporary!(__tmp_142: Vec<libc::c_char> = ZeroInitialization::zero_init());
        ( * ((( { temporary!(__tmp_142 = std::slice::from_raw_parts((c"d" .as_ptr() ), (0..).take_while(|&i| *(c"d" .as_ptr() ).add(i) != 0).count() + 1).to_vec() ); std_flat_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int__std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______std_vector_int__std_allocator_int___ :: operator_index_4 ( LvalueRef::bind(&raw mut m ) , RvalueRef ::bind ( & mut __tmp_142 ) , ) } ) ).as_ptr() as *mut i32 ) ) = 4
    };
    {
        temporary!(__tmp_143: Vec<libc::c_char> = ZeroInitialization::zero_init());
        ( * ((( { temporary!(__tmp_143 = std::slice::from_raw_parts((c"a" .as_ptr() ), (0..).take_while(|&i| *(c"a" .as_ptr() ).add(i) != 0).count() + 1).to_vec() ); std_flat_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int__std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______std_vector_int__std_allocator_int___ :: operator_index_4 ( LvalueRef::bind(&raw mut m ) , RvalueRef ::bind ( & mut __tmp_143 ) , ) } ) ).as_ptr() as *mut i32 ) ) .prefix_inc()
    };
    show_100(LvalueRef::bind(&m));
    {
        temporary!(__tmp_147: Vec<libc::c_char> = ZeroInitialization::zero_init());
        temporary!(__tmp_148: Vec<libc::c_char> = ZeroInitialization::zero_init());
        temporary!(__tmp_149: Vec<libc::c_char> = ZeroInitialization::zero_init());
        {
            match ((match (({
                let mut __tmp_146 = {
                    ( * ((( { temporary!(__tmp_147 = std::slice::from_raw_parts((c"c" .as_ptr() ), (0..).take_while(|&i| *(c"c" .as_ptr() ).add(i) != 0).count() + 1).to_vec() ); std_flat_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int__std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______std_vector_int__std_allocator_int___::at_6 ( LvalueRef::bind(&raw mut m ) , LvalueRef ::bind ( & mut __tmp_147 ) , ) } ) ).as_ptr() as *mut i32 ) )
                };
                {
                    (*libcc2rs::cout_unsafe()).put((__tmp_146));
                    &raw mut (*libcc2rs::cout_unsafe())
                }
            } as *mut Stream),)
            {
                (__tmp_145,) => {
                    (( * __tmp_145 ) ).put((( { temporary!(__tmp_148 = std::slice::from_raw_parts((c"zz" .as_ptr() ), (0..).take_while(|&i| *(c"zz" .as_ptr() ).add(i) != 0).count() + 1).to_vec() ); std___cpp2rust_flat_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int__std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______std_vector_int__std_allocator_int____true_::contains ( LvalueRef::bind(&raw const m . __base ) , LvalueRef ::bind ( & mut __tmp_148 ) , ) } ) ));
                    &raw mut (*__tmp_145)
                }
            } as *mut Stream),)
            {
                (__tmp_144,) => {
                    (( * __tmp_144 ) ).put((( ( { temporary!(__tmp_149 = std::slice::from_raw_parts((c"a" .as_ptr() ), (0..).take_while(|&i| *(c"a" .as_ptr() ).add(i) != 0).count() + 1).to_vec() ); std___cpp2rust_flat_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int__std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______std_vector_int__std_allocator_int____true_::count ( LvalueRef::bind(&raw const m . __base ) , LvalueRef ::bind ( & mut __tmp_149 ) , ) } ) as u64 ) ));
                }
            };
            {
                (*libcc2rs::cout_unsafe()).put(('\n' as libc::c_char));
            }
        }
    };
    match ::libcc2rs::catch::<()>(&["St12out_of_range"], || unsafe {
        {
            temporary!(__tmp_150: Vec<libc::c_char> = ZeroInitialization::zero_init());
            ({
                temporary!(
                    __tmp_150 = std::slice::from_raw_parts(
                        (c"zz".as_ptr()),
                        (0..).take_while(|&i| *(c"zz".as_ptr()).add(i) != 0).count() + 1
                    )
                    .to_vec()
                );
                std_flat_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int__std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______std_vector_int__std_allocator_int___::at_6 ( LvalueRef::bind(&raw mut m ) , LvalueRef ::bind ( & mut __tmp_150 ) , )
            })
        };
        ::libcc2rs::Flow::Next
    }) {
        Ok(::libcc2rs::Flow::Next) => {}
        Err(__caught) => {
            if let Some(__thrown) = __caught.get::<*mut std_out_of_range>("St12out_of_range") {
                {
                    (*libcc2rs::cout_unsafe()).put_str(
                        ::std::ffi::CStr::from_ptr((c"out\n".as_ptr()) as *const libc::c_char)
                            .to_bytes(),
                    );
                };
            } else {
                unreachable!()
            }
        }
        _ => unreachable!(),
    };
    object!(__decomp_110, ((std___cpp2rust_flat_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____int____gnu_cxx___normal_iterator_const_std_basic_string_char__std_char_traits_char___std_allocator_char___ptr__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_________gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____, bool) ), |__decomp_110| { temporary!(__tmp_151: Vec<libc::c_char> = ZeroInitialization::zero_init());temporary!(__tmp_152: i32 = ZeroInitialization::zero_init());( { temporary!(__tmp_151 = std::slice::from_raw_parts((c"bb" .as_ptr() ), (0..).take_while(|&i| *(c"bb" .as_ptr() ).add(i) != 0).count() + 1).to_vec() ); temporary!(__tmp_152 = 7 ); std_flat_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int__std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______std_vector_int__std_allocator_int___::try_emplace_11_int ( LvalueRef::bind(&raw mut m ) , __decomp_110 , RvalueRef ::bind ( & mut __tmp_151 ) , RvalueRef ::bind ( & mut __tmp_152 ) , ) } )  });
    let it : *mut std___cpp2rust_flat_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____int____gnu_cxx___normal_iterator_const_std_basic_string_char__std_char_traits_char___std_allocator_char___ptr__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_________gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____ = &mut *(__decomp_110 ).get_mut::<0>() ;
    let fresh: *mut bool = &mut *(__decomp_110).get_mut::<1>();
    {
        temporary!(__tmp_154: std___cpp2rust_flat_iterator_std_basic_string_char___int____gnu_cxx___normal_iterator_const_std_basic_string_char__ptr__std_vector_std_basic_string_char_______gnu_cxx___normal_iterator_int_ptr__std_vector_int____pointer = ZeroInitialization::zero_init());
        temporary!(__tmp_155: std___cpp2rust_flat_iterator_std_basic_string_char___int____gnu_cxx___normal_iterator_const_std_basic_string_char__ptr__std_vector_std_basic_string_char_______gnu_cxx___normal_iterator_int_ptr__std_vector_int____pointer = ZeroInitialization::zero_init());
        {
            {
                match (({
                    ((*libcc2rs::cout_unsafe()) ).put_str(&string_bytes((&( * ((( * std___cpp2rust_flat_iterator_std_basic_string_char___int____gnu_cxx___normal_iterator_const_std_basic_string_char__ptr__std_vector_std_basic_string_char_______gnu_cxx___normal_iterator_int_ptr__std_vector_int____pointer :: operator_arrow ( LvalueRef::bind(&mut ( * (temporary!(__tmp_154 = std___cpp2rust_flat_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____int____gnu_cxx___normal_iterator_const_std_basic_string_char__std_char_traits_char___std_allocator_char___ptr__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_________gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____ :: operator_arrow ( LvalueRef::bind(&raw const ( * it ) ) , ) ) ) ) ) , ) ) ).0.as_ptr() as *const Vec<libc::c_char> ) ) )));
                    &raw mut (*libcc2rs::cout_unsafe())
                } as *mut Stream),)
                {
                    (__tmp_153,) => {
                        (( * __tmp_153 ) ).put((( * ((( * std___cpp2rust_flat_iterator_std_basic_string_char___int____gnu_cxx___normal_iterator_const_std_basic_string_char__ptr__std_vector_std_basic_string_char_______gnu_cxx___normal_iterator_int_ptr__std_vector_int____pointer :: operator_arrow ( LvalueRef::bind(&mut ( * (temporary!(__tmp_155 = std___cpp2rust_flat_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____int____gnu_cxx___normal_iterator_const_std_basic_string_char__std_char_traits_char___std_allocator_char___ptr__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_________gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____ :: operator_arrow ( LvalueRef::bind(&raw const ( * it ) ) , ) ) ) ) ) , ) ) ).1.as_ptr() as *mut i32 ) ) ));
                    }
                };
                {
                    (*libcc2rs::cout_unsafe()).put((*fresh));
                }
            };
            {
                (*libcc2rs::cout_unsafe()).put(('\n' as libc::c_char));
            }
        }
    };
    {
        temporary!(__tmp_156: Vec<libc::c_char> = ZeroInitialization::zero_init());
        temporary!(__tmp_157: i32 = ZeroInitialization::zero_init());
        {
            let mut __v: (std___cpp2rust_flat_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____int____gnu_cxx___normal_iterator_const_std_basic_string_char__std_char_traits_char___std_allocator_char___ptr__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_________gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____, bool)  = ZeroInitialization::zero_init();
            ({
                temporary!(
                    __tmp_156 = std::slice::from_raw_parts(
                        (c"bb".as_ptr()),
                        (0..).take_while(|&i| *(c"bb".as_ptr()).add(i) != 0).count() + 1
                    )
                    .to_vec()
                );
                temporary!(__tmp_157 = 8);
                std_flat_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int__std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______std_vector_int__std_allocator_int___::insert_or_assign_15_int ( LvalueRef::bind(&raw mut m ) , &raw mut __v , RvalueRef ::bind ( & mut __tmp_156 ) , RvalueRef ::bind ( & mut __tmp_157 ) , )
            });
        }
    };
    {
        temporary!(__tmp_158: (Vec<libc::c_char>, i32) = ZeroInitialization::zero_init());
        {
            let mut __v: (std___cpp2rust_flat_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____int____gnu_cxx___normal_iterator_const_std_basic_string_char__std_char_traits_char___std_allocator_char___ptr__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_________gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____, bool)  = ZeroInitialization::zero_init();
            ({
                temporary!(
                    __tmp_158 = (
                        (std::slice::from_raw_parts(
                            (c"0".as_ptr()),
                            (0..).take_while(|&i| *(c"0".as_ptr()).add(i) != 0).count() + 1
                        )
                        .to_vec()),
                        (0)
                    )
                );
                std___cpp2rust_flat_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int__std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______std_vector_int__std_allocator_int____true_::insert_32 ( LvalueRef::bind(&raw mut m . __base ) , &raw mut __v , RvalueRef ::bind ( & mut __tmp_158 ) , )
            });
        }
    };
    {
        temporary!(__tmp_159: i32 = ZeroInitialization::zero_init());
        {
            let mut __v: (std___cpp2rust_flat_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____int____gnu_cxx___normal_iterator_const_std_basic_string_char__std_char_traits_char___std_allocator_char___ptr__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_________gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____, bool)  = ZeroInitialization::zero_init();
            ({
                temporary!(__tmp_159 = 5);
                std___cpp2rust_flat_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int__std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______std_vector_int__std_allocator_int____true_::emplace_29_const_char__ref_arr2arr_int ( LvalueRef::bind(&raw mut m . __base ) , &raw mut __v , & std::mem::transmute(*b"x\0") , RvalueRef ::bind ( & mut __tmp_159 ) , )
            });
        }
    };
    show_100(LvalueRef::bind(&m));
    {
        temporary!(__tmp_160: Vec<libc::c_char> = ZeroInitialization::zero_init());
        ({
            temporary!(
                __tmp_160 = std::slice::from_raw_parts(
                    (c"b".as_ptr()),
                    (0..).take_while(|&i| *(c"b".as_ptr()).add(i) != 0).count() + 1
                )
                .to_vec()
            );
            std___cpp2rust_flat_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int__std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______std_vector_int__std_allocator_int____true_::erase_46 ( LvalueRef::bind(&raw mut m . __base ) , LvalueRef ::bind ( & mut __tmp_160 ) , )
        })
    };
    ({
        let _position: std___cpp2rust_flat_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____int____gnu_cxx___normal_iterator_const_std_basic_string_char__std_char_traits_char___std_allocator_char___ptr__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_________gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____  = std___cpp2rust_flat_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int__std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______std_vector_int__std_allocator_int____true_::begin_14 ( LvalueRef::bind(&raw mut m . __base ) , ) ;
        std___cpp2rust_flat_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int__std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______std_vector_int__std_allocator_int____true_::erase_43 ( LvalueRef::bind(&raw mut m . __base ) , _position , )
    });
    show_100(LvalueRef::bind(&m));
    {
        let mut __begin1 : std___cpp2rust_flat_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____int____gnu_cxx___normal_iterator_const_std_basic_string_char__std_char_traits_char___std_allocator_char___ptr__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_________gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____ = std___cpp2rust_flat_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int__std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______std_vector_int__std_allocator_int____true_::begin_14 ( LvalueRef::bind(&raw mut m . __base ) , ) ;
        let mut __end1 : std___cpp2rust_flat_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____int____gnu_cxx___normal_iterator_const_std_basic_string_char__std_char_traits_char___std_allocator_char___ptr__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_________gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____ = std___cpp2rust_flat_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int__std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______std_vector_int__std_allocator_int____true_::end_15 ( LvalueRef::bind(&raw mut m . __base ) , ) ;
        'loop_: while !({
            let _a: *const std___cpp2rust_flat_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____int____gnu_cxx___normal_iterator_const_std_basic_string_char__std_char_traits_char___std_allocator_char___ptr__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_________gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____  = & __begin1 ;
            operator_eq_76(LvalueRef::bind(_a), LvalueRef::bind(&__end1))
        }) {
            'for_body: {
                object!(
                    kv,
                    ((LvalueRef<Const<Vec<libc::c_char>>>, LvalueRef<i32>)),
                    |kv| {
                        std___cpp2rust_flat_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____int____gnu_cxx___normal_iterator_const_std_basic_string_char__std_char_traits_char___std_allocator_char___ptr__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_________gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____ :: operator_deref ( LvalueRef::bind(&raw const __begin1 ) , kv , )
                    }
                );
                (*((kv).1.as_ptr() as *mut i32)) *= 2;
            }
            std___cpp2rust_flat_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____int____gnu_cxx___normal_iterator_const_std_basic_string_char__std_char_traits_char___std_allocator_char___ptr__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_________gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____ :: operator_inc_7 ( LvalueRef::bind(&raw mut __begin1 ) , ) ;
        }
    }
    show_100(LvalueRef::bind(&m));
    {
        temporary!(__tmp_163: Vec<libc::c_char> = ZeroInitialization::zero_init());
        temporary!(__tmp_162: std___cpp2rust_flat_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____int____gnu_cxx___normal_iterator_const_std_basic_string_char__std_char_traits_char___std_allocator_char___ptr__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_________gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____ = ZeroInitialization::zero_init());
        temporary!(__tmp_161: std___cpp2rust_flat_iterator_std_basic_string_char___int____gnu_cxx___normal_iterator_const_std_basic_string_char__ptr__std_vector_std_basic_string_char_______gnu_cxx___normal_iterator_int_ptr__std_vector_int____pointer = ZeroInitialization::zero_init());
        {
            {
                ((*libcc2rs::cout_unsafe()) ).put_str(&string_bytes((&( * ((( * std___cpp2rust_flat_iterator_std_basic_string_char___int____gnu_cxx___normal_iterator_const_std_basic_string_char__ptr__std_vector_std_basic_string_char_______gnu_cxx___normal_iterator_int_ptr__std_vector_int____pointer :: operator_arrow ( LvalueRef::bind(&mut ( * (temporary!(__tmp_161 = std___cpp2rust_flat_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____int____gnu_cxx___normal_iterator_const_std_basic_string_char__std_char_traits_char___std_allocator_char___ptr__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_________gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____ :: operator_arrow ( LvalueRef::bind(& ( * (temporary!(__tmp_162 = ( { temporary!(__tmp_163 = std::slice::from_raw_parts((c"b" .as_ptr() ), (0..).take_while(|&i| *(c"b" .as_ptr() ).add(i) != 0).count() + 1).to_vec() ); std___cpp2rust_flat_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int__std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______std_vector_int__std_allocator_int____true_::lower_bound_61 ( LvalueRef::bind(&raw mut m . __base ) , LvalueRef ::bind ( & mut __tmp_163 ) , ) } ) ) ) ) ) , ) ) ) ) ) , ) ) ).0.as_ptr() as *const Vec<libc::c_char> ) ) )));
            };
            {
                (*libcc2rs::cout_unsafe()).put(('\n' as libc::c_char));
            }
        }
    };
    {
        {
            let mut __tmp_164 = {
                (erase_if_89(
                    LvalueRef::bind(&mut m),
                    lambda!(Generic, {}, |kv: LvalueRef<
                        Const<(LvalueRef<Const<Vec<libc::c_char>>>, LvalueRef<Const<i32>>)>,
                    >|
                     -> bool {
                        let kv = (kv.as_ptr()
                            as *const (LvalueRef<Const<Vec<libc::c_char>>>, LvalueRef<Const<i32>>));
                        return ((*((*kv).1.as_ptr() as *const i32)) > (10));
                    }),
                ) as u64)
            };
            (*libcc2rs::cout_unsafe()).put((__tmp_164));
        };
        {
            (*libcc2rs::cout_unsafe()).put(('\n' as libc::c_char));
        }
    };
    show_100(LvalueRef::bind(&m));
    object!(c, (std___cpp2rust_flat_map_std_basic_string_char___int__std_less_std_basic_string_char____std_vector_std_basic_string_char____std_vector_int___true__containers ), |c| std___cpp2rust_flat_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int__std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______std_vector_int__std_allocator_int____true_::extract ( RvalueRef::bind(&raw mut m . __base ) , c , ) );
    {
        match ((match (({
            (*libcc2rs::cout_unsafe()).put((((c.keys).size()) as u64));
            &raw mut (*libcc2rs::cout_unsafe())
        } as *mut Stream),)
        {
            (__tmp_166,) => {
                (*__tmp_166).put((*(c.values).element((0_usize))));
                &raw mut (*__tmp_166)
            }
        } as *mut Stream),)
        {
            (__tmp_165,) => {
                (( * __tmp_165 ) ).put((std___cpp2rust_flat_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int__std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______std_vector_int__std_allocator_int____true_::empty ( LvalueRef::bind(&raw const m . __base ) , ) ));
            }
        };
        {
            (*libcc2rs::cout_unsafe()).put(('\n' as libc::c_char));
        }
    };
    ({
        let _keys: *mut CxxVector<Vec<libc::c_char>> = &mut c.keys;
        let _values: *mut CxxVector<i32> = &mut c.values;
        std___cpp2rust_flat_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int__std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______std_vector_int__std_allocator_int____true_::replace ( LvalueRef::bind(&raw mut m . __base ) , RvalueRef ::bind ( _keys ) , RvalueRef ::bind ( _values ) , )
    });
    show_100(LvalueRef::bind(&m));
    object!(mm, (std_flat_multimap_int__char__std_greater_int___std_vector_int__std_allocator_int____std_vector_char__std_allocator_char___ ), |mm| { temporary!(__tmp_168: [ (i32, libc::c_char) ; 3] = ZeroInitialization::zero_init());temporary!(__tmp_167: CxxInitializerList<(i32, libc::c_char)> = ZeroInitialization::zero_init());temporary!(__tmp_169: std_greater_int_ = ZeroInitialization::zero_init());std_flat_multimap_int__char__std_greater_int___std_vector_int__std_allocator_int____std_vector_char__std_allocator_char___::constructor_12(mm, ParameterObject::bind(temporary!(__tmp_167 = CxxInitializerList::new(((temporary!(__tmp_168 = [ ((1 ), (( 'a' as libc::c_char ) )) , ((2 ), (( 'b' as libc::c_char ) )) , ((1 ), (( 'c' as libc::c_char ) )) , ] )  as *const (i32, libc::c_char) )), 3) )) , LvalueRef::bind(temporary!(__tmp_169 = <std_greater_int_ >::default() ) ))  });
    {
        temporary!(__tmp_170: (i32, libc::c_char) = ZeroInitialization::zero_init());
        ({
            temporary!(__tmp_170 = ((1), ('d' as libc::c_char)));
            std___cpp2rust_flat_map_int__char__std_greater_int___std_vector_int__std_allocator_int____std_vector_char__std_allocator_char____false_::insert_32 ( LvalueRef::bind(&raw mut mm . __base ) , RvalueRef ::bind ( & mut __tmp_170 ) , )
        })
    };
    show_102(LvalueRef::bind(&mm));
    object!(r, ((std___cpp2rust_flat_iterator_int__char____gnu_cxx___normal_iterator_const_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_char_ptr__std_vector_char__std_allocator_char____, std___cpp2rust_flat_iterator_int__char____gnu_cxx___normal_iterator_const_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_char_ptr__std_vector_char__std_allocator_char____) ), |r| { temporary!(__tmp_171: i32 = ZeroInitialization::zero_init());( { temporary!(__tmp_171 = 1 ); std___cpp2rust_flat_map_int__char__std_greater_int___std_vector_int__std_allocator_int____std_vector_char__std_allocator_char____false_::equal_range_69 ( LvalueRef::bind(&raw mut mm . __base ) , r , LvalueRef ::bind ( & mut __tmp_171 ) , ) } )  });
    {
        {
            let mut __tmp_172 = {
                (({
                    let _a: *const std___cpp2rust_flat_iterator_int__char____gnu_cxx___normal_iterator_const_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_char_ptr__std_vector_char__std_allocator_char____  = & (r ).1 ;
                    let _b: *const std___cpp2rust_flat_iterator_int__char____gnu_cxx___normal_iterator_const_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_char_ptr__std_vector_char__std_allocator_char____  = & (r ).0 ;
                    operator_sub_79(LvalueRef::bind(_a), LvalueRef::bind(_b))
                }) as i64)
            };
            (*libcc2rs::cout_unsafe()).put((__tmp_172));
        };
        {
            (*libcc2rs::cout_unsafe()).put(('\n' as libc::c_char));
        }
    };
    object!(
        src,
        (std_map_int__int__std_less_int___std_allocator_std_pair_const_int__int___),
        |src| {
            temporary!(__tmp_174: [ (i32, i32) ; 2] = ZeroInitialization::zero_init());
            temporary!(__tmp_173: CxxInitializerList<(i32, i32)> = ZeroInitialization::zero_init());
            std_map_int__int__std_less_int___std_allocator_std_pair_const_int__int___::constructor_11(src, ParameterObject::bind(temporary!(__tmp_173 = CxxInitializerList::new(((temporary!(__tmp_174 = [ ((1 ), (2 )) , ((3 ), (4 )) , ] )  as *const (i32, i32) )), 2) )) )
        }
    );
    object!(f, (std_flat_map_int__int__std_less_int___std_vector_int__std_allocator_int____std_vector_int__std_allocator_int___ ), |f| { temporary!(__tmp_175: std_less_int_ = ZeroInitialization::zero_init());std_flat_map_int__int__std_less_int___std_vector_int__std_allocator_int____std_vector_int__std_allocator_int___::constructor_9(f, std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::begin_18 ( LvalueRef::bind(&raw mut src . __base ) , ) , std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::end_21 ( LvalueRef::bind(&raw mut src . __base ) , ) , LvalueRef::bind(temporary!(__tmp_175 = <std_less_int_ >::default() ) ))  });
    object!(g, (std_flat_map_int__int__std_less_int___std_vector_int__std_allocator_int____std_vector_int__std_allocator_int___ ), |g| { temporary!(__tmp_177: [ (i32, i32) ; 2] = ZeroInitialization::zero_init());temporary!(__tmp_176: CxxInitializerList<(i32, i32)> = ZeroInitialization::zero_init());temporary!(__tmp_178: std_less_int_ = ZeroInitialization::zero_init());std_flat_map_int__int__std_less_int___std_vector_int__std_allocator_int____std_vector_int__std_allocator_int___::constructor_12(g, ParameterObject::bind(temporary!(__tmp_176 = CxxInitializerList::new(((temporary!(__tmp_177 = [ ((1 ), (2 )) , ((3 ), (5 )) , ] )  as *const (i32, i32) )), 2) )) , LvalueRef::bind(temporary!(__tmp_178 = <std_less_int_ >::default() ) ))  });
    {
        match (({
            let mut __tmp_180 = {
                ({
                    let _a: *const std_flat_map_int__int__std_less_int___std_vector_int__std_allocator_int____std_vector_int__std_allocator_int___  = & f ;
                    operator_eq_85(LvalueRef::bind(_a), LvalueRef::bind(&g))
                })
            };
            {
                (*libcc2rs::cout_unsafe()).put((__tmp_180));
                &raw mut (*libcc2rs::cout_unsafe())
            }
        } as *mut Stream),)
        {
            (__tmp_179,) => {
                (( * __tmp_179 ) ).put((( libcc2rs::is_lt((( { let _a: *const std_flat_map_int__int__std_less_int___std_vector_int__std_allocator_int____std_vector_int__std_allocator_int___  = & f ; operator_cmp_86 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( & g ) , ) } ) )) ) ));
            }
        };
        {
            (*libcc2rs::cout_unsafe()).put(('\n' as libc::c_char));
        }
    };
    swap_87(LvalueRef::bind(&mut f), LvalueRef::bind(&mut g));
    show_104(LvalueRef::bind(&f));
    object!(d, (std_flat_map_int__std_basic_string_char__std_char_traits_char___std_allocator_char____std_less_int___std_deque_int__std_allocator_int____std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____ ), |d| { temporary!(__tmp_183: [ i32 ; 3] = ZeroInitialization::zero_init());temporary!(__tmp_182: CxxInitializerList<i32> = ZeroInitialization::zero_init());temporary!(__tmp_184: CxxAllocator<i32> = ZeroInitialization::zero_init());temporary!(__tmp_181: std_deque_int__std_allocator_int__ = ZeroInitialization::zero_init());temporary!(__tmp_187: [ Vec<libc::c_char> ; 3] = ZeroInitialization::zero_init());temporary!(__tmp_186: CxxInitializerList<Vec<libc::c_char>> = ZeroInitialization::zero_init());temporary!(__tmp_188: CxxAllocator<Vec<libc::c_char>> = ZeroInitialization::zero_init());temporary!(__tmp_185: std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ = ZeroInitialization::zero_init());temporary!(__tmp_189: std_less_int_ = ZeroInitialization::zero_init());std_flat_map_int__std_basic_string_char__std_char_traits_char___std_allocator_char____std_less_int___std_deque_int__std_allocator_int____std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____::constructor_7(d, ParameterObject::bind(temporary!(__tmp_181, std_deque_int__std_allocator_int__::constructor_6(&raw mut __tmp_181, ParameterObject::bind(temporary!(__tmp_182 = CxxInitializerList::new(((temporary!(__tmp_183 = [ 3 , 1 , 2 , ] )  as *const i32 )), 3) )) , LvalueRef::bind(temporary!(__tmp_184 = CxxAllocator::zero_init() ) )) )) , ParameterObject::bind(temporary!(__tmp_185, std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::constructor_6(&raw mut __tmp_185, ParameterObject::bind(temporary!(__tmp_186 = CxxInitializerList::new(((temporary!(__tmp_187 = [ std::slice::from_raw_parts((c"c" .as_ptr() ), (0..).take_while(|&i| *(c"c" .as_ptr() ).add(i) != 0).count() + 1).to_vec() , std::slice::from_raw_parts((c"a" .as_ptr() ), (0..).take_while(|&i| *(c"a" .as_ptr() ).add(i) != 0).count() + 1).to_vec() , std::slice::from_raw_parts((c"b" .as_ptr() ), (0..).take_while(|&i| *(c"b" .as_ptr() ).add(i) != 0).count() + 1).to_vec() , ] )  as *const Vec<libc::c_char> )), 3) )) , LvalueRef::bind(temporary!(__tmp_188 = CxxAllocator::zero_init() ) )) )) , LvalueRef::bind(temporary!(__tmp_189 = <std_less_int_ >::default() ) ))  });
    show_106(LvalueRef::bind(&d));
    {
        match (({
            let mut __tmp_191 = {
                ( * ((std_deque_int__std_allocator_int__::front_42 ( LvalueRef::bind(&raw const ( * ((std___cpp2rust_flat_map_int__std_basic_string_char__std_char_traits_char___std_allocator_char____std_less_int___std_deque_int__std_allocator_int____std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______true_::keys ( LvalueRef::bind(&raw const d . __base ) , ) ).as_ptr() as *const std_deque_int__std_allocator_int__ ) ) ) , ) ).as_ptr() as *const i32 ) )
            };
            {
                (*libcc2rs::cout_unsafe()).put((__tmp_191));
                &raw mut (*libcc2rs::cout_unsafe())
            }
        } as *mut Stream),)
        {
            (__tmp_190,) => {
                (( * __tmp_190 ) ).put_str(&string_bytes((&( * ((std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::back_44 ( LvalueRef::bind(&raw const ( * ((std___cpp2rust_flat_map_int__std_basic_string_char__std_char_traits_char___std_allocator_char____std_less_int___std_deque_int__std_allocator_int____std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______true_::values ( LvalueRef::bind(&raw const d . __base ) , ) ).as_ptr() as *const std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ ) ) ) , ) ).as_ptr() as *const Vec<libc::c_char> ) ) )));
            }
        };
        {
            (*libcc2rs::cout_unsafe()).put(('\n' as libc::c_char));
        }
    };
    object!(
        s,
        (std_flat_set_int__std_less_int___std_vector_int__std_allocator_int___),
        |s| {
            temporary!(__tmp_193: [ i32 ; 4] = ZeroInitialization::zero_init());
            temporary!(__tmp_192: CxxInitializerList<i32> = ZeroInitialization::zero_init());
            temporary!(__tmp_194: std_less_int_ = ZeroInitialization::zero_init());
            std_flat_set_int__std_less_int___std_vector_int__std_allocator_int___::constructor_12(
                s,
                ParameterObject::bind(temporary!(
                    __tmp_192 = CxxInitializerList::new(
                        (temporary!(__tmp_193 = [5, 1, 3, 1,]) as *const i32),
                        4
                    )
                )),
                LvalueRef::bind(temporary!(__tmp_194 = <std_less_int_>::default())),
            )
        }
    );
    list_108(LvalueRef::bind(&s));
    {
        temporary!(__tmp_200: i32 = ZeroInitialization::zero_init());
        temporary!(__tmp_199: (RandomAccessIterator<i32>, bool) = ZeroInitialization::zero_init());
        temporary!(__tmp_202: i32 = ZeroInitialization::zero_init());
        temporary!(__tmp_201: (RandomAccessIterator<i32>, bool) = ZeroInitialization::zero_init());
        temporary!(__tmp_204: i32 = ZeroInitialization::zero_init());
        temporary!(__tmp_203: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_205: i32 = ZeroInitialization::zero_init());
        {
            match ((match ((match (({
                let mut __tmp_198 = {
                    ((*temporary!(__tmp_199, ( { temporary!(__tmp_200 = 4 ); std___cpp2rust_flat_set_int__std_less_int___std_vector_int__std_allocator_int____true_::insert_29 ( LvalueRef::bind(&raw mut s . __base ) , &raw mut __tmp_199 , RvalueRef ::bind ( & mut __tmp_200 ) , ) } ) ) ) ).1
                };
                {
                    (*libcc2rs::cout_unsafe()).put((__tmp_198));
                    &raw mut (*libcc2rs::cout_unsafe())
                }
            } as *mut Stream),)
            {
                (__tmp_197,) => {
                    (( * __tmp_197 ) ).put((((*temporary!(__tmp_201, ( { temporary!(__tmp_202 = 4 ); std___cpp2rust_flat_set_int__std_less_int___std_vector_int__std_allocator_int____true_::insert_29 ( LvalueRef::bind(&raw mut s . __base ) , &raw mut __tmp_201 , RvalueRef ::bind ( & mut __tmp_202 ) , ) } ) ) ) ).1 ));
                    &raw mut (*__tmp_197)
                }
            } as *mut Stream),)
            {
                (__tmp_196,) => {
                    (( * __tmp_196 ) ).put((( * ((Indirection::indirection((temporary!(__tmp_203, ( { temporary!(__tmp_204 = 2 ); std___cpp2rust_flat_set_int__std_less_int___std_vector_int__std_allocator_int____true_::lower_bound ( LvalueRef::bind(&raw const s . __base ) , &raw mut __tmp_203 , LvalueRef ::bind ( & mut __tmp_204 ) , ) } ) )).bind_lvalue_const())).as_ptr() as *const i32 ) ) ));
                    &raw mut (*__tmp_196)
                }
            } as *mut Stream),)
            {
                (__tmp_195,) => {
                    (( * __tmp_195 ) ).put((( ( { temporary!(__tmp_205 = 1 ); std___cpp2rust_flat_set_int__std_less_int___std_vector_int__std_allocator_int____true_::erase_42 ( LvalueRef::bind(&raw mut s . __base ) , LvalueRef ::bind ( & mut __tmp_205 ) , ) } ) as u64 ) ));
                }
            };
            {
                (*libcc2rs::cout_unsafe()).put(('\n' as libc::c_char));
            }
        }
    };
    list_108(LvalueRef::bind(&s));
    object!(ms, (std_flat_multiset_std_basic_string_char__std_char_traits_char___std_allocator_char____std_less_void___std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____ ), |ms| { temporary!(__tmp_207: [ Vec<libc::c_char> ; 3] = ZeroInitialization::zero_init());temporary!(__tmp_206: CxxInitializerList<Vec<libc::c_char>> = ZeroInitialization::zero_init());temporary!(__tmp_208: std_less_void_ = ZeroInitialization::zero_init());std_flat_multiset_std_basic_string_char__std_char_traits_char___std_allocator_char____std_less_void___std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____::constructor_12(ms, ParameterObject::bind(temporary!(__tmp_206 = CxxInitializerList::new(((temporary!(__tmp_207 = [ std::slice::from_raw_parts((c"b" .as_ptr() ), (0..).take_while(|&i| *(c"b" .as_ptr() ).add(i) != 0).count() + 1).to_vec() , std::slice::from_raw_parts((c"a" .as_ptr() ), (0..).take_while(|&i| *(c"a" .as_ptr() ).add(i) != 0).count() + 1).to_vec() , std::slice::from_raw_parts((c"b" .as_ptr() ), (0..).take_while(|&i| *(c"b" .as_ptr() ).add(i) != 0).count() + 1).to_vec() , ] )  as *const Vec<libc::c_char> )), 3) )) , LvalueRef::bind(temporary!(__tmp_208 = <std_less_void_ >::default() ) ))  });
    {
        let mut __v: RandomAccessIterator<Vec<libc::c_char>> = ZeroInitialization::zero_init();
        std___cpp2rust_flat_set_std_basic_string_char__std_char_traits_char___std_allocator_char____std_less_void___std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______false_::emplace_26_const_char__ref_arr2arr ( LvalueRef::bind(&raw mut ms . __base ) , &raw mut __v , & std::mem::transmute(*b"a\0") , ) ;
    };
    list_109(LvalueRef::bind(&ms));
    {
        temporary!(__tmp_211: std_basic_string_view_char__std_char_traits_char__ = ZeroInitialization::zero_init());
        {
            match (({
                let mut __tmp_210 = {
                    ( std___cpp2rust_flat_set_std_basic_string_char__std_char_traits_char___std_allocator_char____std_less_void___std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______false_::count_50_chararr2arr ( LvalueRef::bind(&raw const ms . __base ) , & std::mem::transmute(*b"b\0") , ) as u64 )
                };
                {
                    (*libcc2rs::cout_unsafe()).put((__tmp_210));
                    &raw mut (*libcc2rs::cout_unsafe())
                }
            } as *mut Stream),)
            {
                (__tmp_209,) => {
                    (( * __tmp_209 ) ).put((( { temporary!(__tmp_211, std_basic_string_view_char__std_char_traits_char__::constructor_4(&raw mut __tmp_211, c"c" .as_ptr() ) ); std___cpp2rust_flat_set_std_basic_string_char__std_char_traits_char___std_allocator_char____std_less_void___std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______false_::contains_52_class_std_basic_string_view_char_ ( LvalueRef::bind(&raw const ms . __base ) , LvalueRef ::bind ( & mut __tmp_211 ) , ) } ) ));
                }
            };
            {
                (*libcc2rs::cout_unsafe()).put(('\n' as libc::c_char));
            }
        }
    };
    object!(
        t,
        (std_flat_set_int__std_less_int___std_vector_int__std_allocator_int___),
        |t| {
            temporary!(__tmp_213: [ i32 ; 3] = ZeroInitialization::zero_init());
            temporary!(__tmp_212: CxxInitializerList<i32> = ZeroInitialization::zero_init());
            temporary!(__tmp_214: std_less_int_ = ZeroInitialization::zero_init());
            std_flat_set_int__std_less_int___std_vector_int__std_allocator_int___::constructor_13(
                t,
                (*std::cell::LazyCell::force_mut(&mut *&raw mut sorted_unique_50)),
                ParameterObject::bind(temporary!(
                    __tmp_212 = CxxInitializerList::new(
                        (temporary!(__tmp_213 = [1, 2, 3,]) as *const i32),
                        3
                    )
                )),
                LvalueRef::bind(temporary!(__tmp_214 = <std_less_int_>::default())),
            )
        }
    );
    {
        temporary!(__tmp_217: std_reverse_iterator___gnu_cxx___normal_iterator_const_int_ptr__std_vector_int__std_allocator_int____ = ZeroInitialization::zero_init());
        temporary!(__tmp_220: [ i32 ; 3] = ZeroInitialization::zero_init());
        temporary!(__tmp_219: CxxInitializerList<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_221: std_less_int_ = ZeroInitialization::zero_init());
        temporary!(__tmp_218: std_flat_set_int__std_less_int___std_vector_int__std_allocator_int___ = ZeroInitialization::zero_init());
        {
            match (({
                let mut __tmp_216 = {
                    ( * ((std_reverse_iterator___gnu_cxx___normal_iterator_const_int_ptr__std_vector_int__std_allocator_int____ :: operator_deref ( LvalueRef::bind(& ( * (temporary!(__tmp_217 = std___cpp2rust_flat_set_int__std_less_int___std_vector_int__std_allocator_int____true_::rbegin ( LvalueRef::bind(&raw const t . __base ) , ) ) ) ) ) , ) ).as_ptr() as *const i32 ) )
                };
                {
                    (*libcc2rs::cout_unsafe()).put((__tmp_216));
                    &raw mut (*libcc2rs::cout_unsafe())
                }
            } as *mut Stream),)
            {
                (__tmp_215,) => {
                    (( * __tmp_215 ) ).put((( ( { let _a: *const std_flat_set_int__std_less_int___std_vector_int__std_allocator_int___  = & t ; temporary!(__tmp_218, std_flat_set_int__std_less_int___std_vector_int__std_allocator_int___::constructor_12(&raw mut __tmp_218, ParameterObject::bind(temporary!(__tmp_219 = CxxInitializerList::new(((temporary!(__tmp_220 = [ 3 , 2 , 1 , ] )  as *const i32 )), 3) )) , LvalueRef::bind(temporary!(__tmp_221 = <std_less_int_ >::default() ) )) ); operator_eq_91 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( & mut __tmp_218 ) , ) } ) ) ));
                }
            };
            {
                (*libcc2rs::cout_unsafe()).put(('\n' as libc::c_char));
            }
        }
    };
    0
}
pub unsafe fn throwing___throw_length_error_111(mut what: *const libc::c_char) {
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
                Box::new((base_ptr!(__p, __base) as *mut std_logic_error))
            }),
            ("St9exception", |__p| {
                Box::new((base_ptr!(__p, __base.__base) as *mut std_exception))
            }),
        ],
    );
}
pub unsafe fn throwing___throw_out_of_range_42(mut what: *const libc::c_char) {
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
                Box::new((base_ptr!(__p, __base) as *mut std_logic_error))
            }),
            ("St9exception", |__p| {
                Box::new((base_ptr!(__p, __base.__base) as *mut std_exception))
            }),
        ],
    );
}
pub unsafe fn basic_string_convert_31(
    self_: LvalueRef<Const<Vec<libc::c_char>>>,
) -> std_basic_string_view_char__std_char_traits_char__ {
    let self_ = (self_.as_ptr() as *const Vec<libc::c_char>);
    return {
        let mut __v: std_basic_string_view_char__std_char_traits_char__ =
            ZeroInitialization::zero_init();
        std_basic_string_view_char__std_char_traits_char__::constructor_3(
            &raw mut __v,
            (*self_).as_ptr(),
            ((*self_).len() - 1),
        );
        __v
    };
}
pub unsafe fn char_traits_eq_44(
    a: LvalueRef<Const<libc::c_char>>,
    b: LvalueRef<Const<libc::c_char>>,
) -> bool {
    let a = (a.as_ptr() as *const libc::c_char);
    let b = (b.as_ptr() as *const libc::c_char);
    return (((*a) as i32) == ((*b) as i32));
}
pub unsafe fn char_traits_lt_43(
    a: LvalueRef<Const<libc::c_char>>,
    b: LvalueRef<Const<libc::c_char>>,
) -> bool {
    let a = (a.as_ptr() as *const libc::c_char);
    let b = (b.as_ptr() as *const libc::c_char);
    {
        return ((((*a) as u8) as i32) < (((*b) as u8) as i32));
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn throwing_vector_reserve_68(
    self_: LvalueRef<CxxVector<Vec<libc::c_char>>>,
    mut n: usize,
) {
    let self_ = (self_.as_ptr() as *mut CxxVector<Vec<libc::c_char>>);
    if ((n) > ((*self_).max_size())) {
        throwing___throw_length_error_111(c"vector::reserve".as_ptr());
    }
    CxxVector::reserve((self_).bind_lvalue(), (n));
}
pub unsafe fn throwing_vector_reserve_70(self_: LvalueRef<CxxVector<i32>>, mut n: usize) {
    let self_ = (self_.as_ptr() as *mut CxxVector<i32>);
    if ((n) > ((*self_).max_size())) {
        throwing___throw_length_error_111(c"vector::reserve".as_ptr());
    }
    CxxVector::reserve((self_).bind_lvalue(), (n));
}
pub unsafe fn throwing_vector_reserve_72(self_: LvalueRef<CxxVector<libc::c_char>>, mut n: usize) {
    let self_ = (self_.as_ptr() as *mut CxxVector<libc::c_char>);
    if ((n) > ((*self_).max_size())) {
        throwing___throw_length_error_111(c"vector::reserve".as_ptr());
    }
    CxxVector::reserve((self_).bind_lvalue(), (n));
}
pub struct OrphanRuleMarker;
impl
    Cpp17EmplaceConstructible<
        CxxAllocator<Vec<libc::c_char>>,
        (RvalueRef<Vec<libc::c_char>>,),
        OrphanRuleMarker,
    > for Vec<libc::c_char>
{
    unsafe fn emplace_construct(
        a: LvalueRef<CxxAllocator<Vec<libc::c_char>>>,
        p: *mut Vec<libc::c_char>,
        __args: (RvalueRef<Vec<libc::c_char>>,),
    ) {
        let (args,) = __args;
        let a = (a.as_ptr() as *mut CxxAllocator<Vec<libc::c_char>>);
        let args = (args.as_ptr() as *mut Vec<libc::c_char>);
        &({
            let __p: *mut Vec<libc::c_char> = (p as *mut ::libc::c_void).cast();
            (__p).write(std::mem::replace((&mut (*args)), vec![0]));
            __p
        });
    }
}
impl Swappable for std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ {
    unsafe fn swap(t: LvalueRef<Self>, u: LvalueRef<Self>) {
        let t = (t.as_ptr() as *mut Self);
        let u = (u.as_ptr() as *mut Self);
        swap((t).bind_lvalue(), (u).bind_lvalue());
    }
}
impl Indirection<LvalueRef<Const<Self>>>
    for std___cpp2rust_tree_iterator_std_pair_const_int__int___false_
{
    type IndirectionResult = LvalueRef<(i32, i32)>;
    unsafe fn indirection(a: LvalueRef<Const<Self>>) -> LvalueRef<(i32, i32)> {
        let a = (a.as_ptr() as *const Self);
        LvalueRef::bind(
            &mut (*((Self::operator_deref(LvalueRef::bind(&raw const (*a)))).as_ptr()
                as *mut (i32, i32))),
        )
    }
}
impl PrefixIncrement<LvalueRef<Self>>
    for std___cpp2rust_tree_iterator_std_pair_const_int__int___false_
{
    type PrefixIncrementResult = LvalueRef<Self>;
    unsafe fn prefix_increment(a: LvalueRef<Self>) -> LvalueRef<Self> {
        let a = (a.as_ptr() as *mut Self);
        LvalueRef::bind(
            &mut (*((Self::operator_inc_6(LvalueRef::bind(&raw mut (*a)))).as_ptr() as *mut Self)),
        )
    }
}
impl PostfixIncrement<LvalueRef<Self>>
    for std___cpp2rust_tree_iterator_std_pair_const_int__int___false_
{
    type PostfixIncrementResult = Self;
    unsafe fn postfix_increment(__return: *mut Self, a: LvalueRef<Self>) {
        let a = (a.as_ptr() as *mut Self);
        __return.write(Self::operator_post_inc_7(LvalueRef::bind(&raw mut (*a)), 0));
    }
}
impl Constructor<(RvalueRef<Self>,)> for std_less_int_ {
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *mut Self);
        __return.write((*args));
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)>
    for std___cpp2rust_tree_iterator_std_pair_const_int__int___false_
{
    unsafe fn construct(__return: *mut Self, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *const Self);
        __return.write((*args));
    }
}
impl Constructor<(RvalueRef<Self>,)>
    for std___cpp2rust_tree_iterator_std_pair_const_int__int___false_
{
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *mut Self);
        __return.write((*args));
    }
}
#[derive(Clone, Copy, Default, VaArg, CppRecord, Destructible, TriviallyDestructible)]
pub struct std_ranges_views__AdjacentTransform_2_;
#[derive(Clone, Copy, Default, VaArg, CppRecord, Destructible, TriviallyDestructible)]
pub struct std_ranges_views__Elements_1_;
#[derive(Clone, Copy, Default, VaArg, CppRecord, Destructible, TriviallyDestructible)]
pub struct std_ranges_views__Elements_0_;
#[derive(Clone, Copy, Default, VaArg, CppRecord, Destructible, TriviallyDestructible)]
pub struct std_ranges_empty_view_std_tuple___;
#[derive(Clone, Copy, Default, VaArg, CppRecord, Destructible, TriviallyDestructible)]
pub struct std_ranges_views__Adjacent_2_;
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const npos_41);
    std::cell::LazyCell::force(&*&raw const empty_45);
    std::cell::LazyCell::force(&*&raw const elements_46);
    std::cell::LazyCell::force(&*&raw const elements_47);
    std::cell::LazyCell::force(&*&raw const adjacent_48);
    std::cell::LazyCell::force(&*&raw const adjacent_transform_49);
    std::cell::LazyCell::force(&*&raw const sorted_unique_50);
}
