extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
#[byte_size(8)]
pub struct std_exception {
    #[offset(0)]
    #[byte_size(8)]
    pub __vptr: VPtr<std_exception_VTable>,
}
pub struct std_exception_VTable {
    pub __type: TypeInfo,
    pub __cast: fn(Ptr<std_exception>, ::std::any::TypeId) -> Option<Box<dyn ::std::any::Any>>,
    pub __delete: fn(Ptr<std_exception>),
    pub __destroy: fn(Ptr<std_exception>),
    pub what: fn(LvalueRef<Const<std_exception>>) -> Ptr<i8>,
}
impl std_exception {
    const __VTABLE_0: std_exception_VTable = std_exception_VTable {
        __type: TypeInfo::of::<std_exception>(c"St9exception"),
        __cast: |__this, __type| {
            let __p = __this;
            if __type == ::std::any::TypeId::of::<()>() {
                return Some(Box::new(__p.to_any().clone()));
            }
            if __type == ::std::any::TypeId::of::<std_exception>() {
                return Some(Box::new(__p.clone()));
            }
            None
        },
        __delete: |__this| {
            let __p = __this;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
            __p.delete();
        },
        __destroy: |__this| {
            let __p = __this;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        what: |__this| std_exception::what(LvalueRef::bind(__this.const_cast())),
    };
    pub fn what_virtual(this: LvalueRef<Const<std_exception>>) -> Ptr<i8> {
        let __f = this.const_cast().with(|__s| __s.__vptr).get().what;
        __f(this)
    }
}
impl Polymorphic for std_exception {
    fn dynamic_cast<__D: 'static>(__p: Ptr<std_exception>) -> Ptr<__D> {
        if __p.is_null() {
            return Ptr::null();
        }
        let __p = __p.clone();
        let __f = __p.with(|__s| __s.__vptr).get().__cast;
        __f(__p.clone(), ::std::any::TypeId::of::<__D>())
            .map_or(Ptr::null(), |__r| *__r.downcast::<Ptr<__D>>().unwrap())
    }
}
impl std_exception {
    fn delete_virtual(__p: Ptr<std_exception>) {
        let __p = __p.clone();
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl std_exception {
    fn destroy_virtual(this: LvalueRef<std_exception>) {
        let __p = this.as_pointer();
        let __p = __p.clone();
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl std_exception {
    pub fn constructor_1(this: Ptr<Self>) {
        field!(this, __vptr).write(VPtr::new(&std_exception::__VTABLE_0));
    }
    pub fn constructor_2(this: Ptr<Self>, _a0: LvalueRef<Const<std_exception>>) {
        let _a0 = _a0.const_cast();
        field!(this, __vptr).write(VPtr::new(&std_exception::__VTABLE_0));
    }
    pub fn what(this: LvalueRef<Const<Self>>) -> Ptr<i8> {
        let this = this.const_cast();
        return Ptr::<i8>::from_string_literal(b"std::exception");
    }
}
impl Destructible for std_exception {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        field!(this, __vptr).write(VPtr::new(&std_exception::__VTABLE_0));
    }
    fn delete_object(this: Ptr<Self>) {
        Self::delete_virtual(this)
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std_reverse_iterator_const_char_ptr_ {
    #[offset(0)]
    #[byte_size(8)]
    base_: Ptr<i8>,
}
impl std_reverse_iterator_const_char_ptr_ {}
impl IteratorTraits for std_reverse_iterator_const_char_ptr_ {
    type DifferenceType = isize;
    type ValueType = i8;
    type Pointer = Ptr<i8>;
    type Reference = LvalueRef<Const<i8>>;
    type IteratorCategory = RandomAccessIteratorTag;
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std_reverse_iterator___gnu_cxx___normal_iterator_const_std_basic_string_char__std_char_traits_char___std_allocator_char___ptr__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______
{
    #[offset(0)]
    #[byte_size(8)]
    base_: RandomAccessIterator<Vec<i8>>,
}
impl std_reverse_iterator___gnu_cxx___normal_iterator_const_std_basic_string_char__std_char_traits_char___std_allocator_char___ptr__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______ { }
impl IteratorTraits for std_reverse_iterator___gnu_cxx___normal_iterator_const_std_basic_string_char__std_char_traits_char___std_allocator_char___ptr__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______ { type DifferenceType = isize ; type ValueType = Vec<i8> ; type Pointer = Ptr< Vec<i8> > ; type Reference = LvalueRef<Const<Vec<i8> >>; type IteratorCategory = RandomAccessIteratorTag ; }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std_reverse_iterator___gnu_cxx___normal_iterator_const_int_ptr__std_vector_int__std_allocator_int____
{
    #[offset(0)]
    #[byte_size(8)]
    base_: RandomAccessIterator<i32>,
}
impl std_reverse_iterator___gnu_cxx___normal_iterator_const_int_ptr__std_vector_int__std_allocator_int____ { pub  fn constructor_2(this: Ptr<Self>, base: ParameterObject<RandomAccessIterator<i32> >, ) { let base = base.as_pointer(); Constructor::construct((field_ptr!(this, base_)), (((base ).clone()).bind_lvalue_const(),)) ;
} pub fn operator_deref ( this: LvalueRef<Const<Self>> , ) -> LvalueRef<Const<i32 >> { let this = this.const_cast(); object!(position, (RandomAccessIterator<i32> ), |position| Constructor::construct((position.clone()), ((field_ptr!(this , base_) ).bind_lvalue_const(),)) ); ;
;
PrefixDecrement::prefix_decrement((position .as_pointer() ).bind_lvalue()).as_pointer() ;
return LvalueRef ::bind ( (Indirection::indirection((position .as_pointer() ).bind_lvalue_const())).const_cast() ) ;
} }
impl IteratorTraits for std_reverse_iterator___gnu_cxx___normal_iterator_const_int_ptr__std_vector_int__std_allocator_int____ { type DifferenceType = isize ; type ValueType = i32 ; type Pointer = Ptr< i32 > ; type Reference = LvalueRef<Const<i32 >>; type IteratorCategory = RandomAccessIteratorTag ; }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(16)]
pub struct std_reverse_iterator_std___cpp2rust_flat_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____int____gnu_cxx___normal_iterator_const_std_basic_string_char__std_char_traits_char___std_allocator_char___ptr__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_________gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_____ { #[offset(0)] #[byte_size(16)] base_ : std___cpp2rust_flat_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____int____gnu_cxx___normal_iterator_const_std_basic_string_char__std_char_traits_char___std_allocator_char___ptr__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_________gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____ , }
impl std_reverse_iterator_std___cpp2rust_flat_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____int____gnu_cxx___normal_iterator_const_std_basic_string_char__std_char_traits_char___std_allocator_char___ptr__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_________gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_____ { }
impl IteratorTraits for std_reverse_iterator_std___cpp2rust_flat_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____int____gnu_cxx___normal_iterator_const_std_basic_string_char__std_char_traits_char___std_allocator_char___ptr__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_________gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_____ { type DifferenceType = isize ; type ValueType = (Value<Vec<i8>>, Value<i32>) ; type Pointer = std___cpp2rust_flat_iterator_std_basic_string_char___int____gnu_cxx___normal_iterator_const_std_basic_string_char__ptr__std_vector_std_basic_string_char_______gnu_cxx___normal_iterator_int_ptr__std_vector_int____pointer ; type Reference = (Value<LvalueRef<Const<Vec<i8> >>>, Value<LvalueRef<i32 >>) ; type IteratorCategory = InputIteratorTag ; }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(16)]
pub struct std_reverse_iterator_std___cpp2rust_flat_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____const_int____gnu_cxx___normal_iterator_const_std_basic_string_char__std_char_traits_char___std_allocator_char___ptr__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_________gnu_cxx___normal_iterator_const_int_ptr__std_vector_int__std_allocator_int_____ { #[offset(0)] #[byte_size(16)] base_ : std___cpp2rust_flat_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____const_int____gnu_cxx___normal_iterator_const_std_basic_string_char__std_char_traits_char___std_allocator_char___ptr__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_________gnu_cxx___normal_iterator_const_int_ptr__std_vector_int__std_allocator_int____ , }
impl std_reverse_iterator_std___cpp2rust_flat_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____const_int____gnu_cxx___normal_iterator_const_std_basic_string_char__std_char_traits_char___std_allocator_char___ptr__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_________gnu_cxx___normal_iterator_const_int_ptr__std_vector_int__std_allocator_int_____ { }
impl IteratorTraits for std_reverse_iterator_std___cpp2rust_flat_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____const_int____gnu_cxx___normal_iterator_const_std_basic_string_char__std_char_traits_char___std_allocator_char___ptr__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_________gnu_cxx___normal_iterator_const_int_ptr__std_vector_int__std_allocator_int_____ { type DifferenceType = isize ; type ValueType = (Value<Vec<i8>>, Value<i32>) ; type Pointer = std___cpp2rust_flat_iterator_std_basic_string_char___const_int____gnu_cxx___normal_iterator_const_std_basic_string_char__ptr__std_vector_std_basic_string_char_______gnu_cxx___normal_iterator_const_int_ptr__std_vector_int____pointer ; type Reference = (Value<LvalueRef<Const<Vec<i8> >>>, Value<LvalueRef<Const<i32 >>>) ; type IteratorCategory = InputIteratorTag ; }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(16)]
pub struct std_reverse_iterator_std___cpp2rust_flat_iterator_int__char____gnu_cxx___normal_iterator_const_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_char_ptr__std_vector_char__std_allocator_char_____ { #[offset(0)] #[byte_size(16)] base_ : std___cpp2rust_flat_iterator_int__char____gnu_cxx___normal_iterator_const_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_char_ptr__std_vector_char__std_allocator_char____ , }
impl std_reverse_iterator_std___cpp2rust_flat_iterator_int__char____gnu_cxx___normal_iterator_const_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_char_ptr__std_vector_char__std_allocator_char_____ { }
impl IteratorTraits for std_reverse_iterator_std___cpp2rust_flat_iterator_int__char____gnu_cxx___normal_iterator_const_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_char_ptr__std_vector_char__std_allocator_char_____ { type DifferenceType = isize ; type ValueType = (Value<i32>, Value<i8>) ; type Pointer = std___cpp2rust_flat_iterator_int__char____gnu_cxx___normal_iterator_const_int_ptr__std_vector_int______gnu_cxx___normal_iterator_char_ptr__std_vector_char____pointer ; type Reference = (Value<LvalueRef<Const<i32 >>>, Value<LvalueRef<i8 >>) ; type IteratorCategory = InputIteratorTag ; }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(16)]
pub struct std_reverse_iterator_std___cpp2rust_flat_iterator_int__const_char____gnu_cxx___normal_iterator_const_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_const_char_ptr__std_vector_char__std_allocator_char_____ { #[offset(0)] #[byte_size(16)] base_ : std___cpp2rust_flat_iterator_int__const_char____gnu_cxx___normal_iterator_const_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_const_char_ptr__std_vector_char__std_allocator_char____ , }
impl std_reverse_iterator_std___cpp2rust_flat_iterator_int__const_char____gnu_cxx___normal_iterator_const_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_const_char_ptr__std_vector_char__std_allocator_char_____ { }
impl IteratorTraits for std_reverse_iterator_std___cpp2rust_flat_iterator_int__const_char____gnu_cxx___normal_iterator_const_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_const_char_ptr__std_vector_char__std_allocator_char_____ { type DifferenceType = isize ; type ValueType = (Value<i32>, Value<i8>) ; type Pointer = std___cpp2rust_flat_iterator_int__const_char____gnu_cxx___normal_iterator_const_int_ptr__std_vector_int______gnu_cxx___normal_iterator_const_char_ptr__std_vector_char____pointer ; type Reference = (Value<LvalueRef<Const<i32 >>>, Value<LvalueRef<Const<i8 >>>) ; type IteratorCategory = InputIteratorTag ; }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_int__int___false__ {
    #[offset(0)]
    #[byte_size(8)]
    base_: std___cpp2rust_tree_iterator_std_pair_const_int__int___false_,
}
impl std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_int__int___false__ {}
impl IteratorTraits
    for std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_int__int___false__
{
    type DifferenceType = isize;
    type ValueType = (Value<i32>, Value<i32>);
    type Pointer = Ptr<(Value<i32>, Value<i32>)>;
    type Reference = LvalueRef<(Value<i32>, Value<i32>)>;
    type IteratorCategory = BidirectionalIteratorTag;
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_int__int___true__ {
    #[offset(0)]
    #[byte_size(8)]
    base_: std___cpp2rust_tree_iterator_std_pair_const_int__int___true_,
}
impl std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_int__int___true__ {}
impl IteratorTraits
    for std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_int__int___true__
{
    type DifferenceType = isize;
    type ValueType = (Value<i32>, Value<i32>);
    type Pointer = Ptr<(Value<i32>, Value<i32>)>;
    type Reference = LvalueRef<Const<(Value<i32>, Value<i32>)>>;
    type IteratorCategory = BidirectionalIteratorTag;
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(16)]
pub struct std_reverse_iterator_std___cpp2rust_flat_iterator_int__int____gnu_cxx___normal_iterator_const_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_____ { #[offset(0)] #[byte_size(16)] base_ : std___cpp2rust_flat_iterator_int__int____gnu_cxx___normal_iterator_const_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____ , }
impl std_reverse_iterator_std___cpp2rust_flat_iterator_int__int____gnu_cxx___normal_iterator_const_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_____ { }
impl IteratorTraits for std_reverse_iterator_std___cpp2rust_flat_iterator_int__int____gnu_cxx___normal_iterator_const_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_____ { type DifferenceType = isize ; type ValueType = (Value<i32>, Value<i32>) ; type Pointer = std___cpp2rust_flat_iterator_int__int____gnu_cxx___normal_iterator_const_int_ptr__std_vector_int______gnu_cxx___normal_iterator_int_ptr__std_vector_int____pointer ; type Reference = (Value<LvalueRef<Const<i32 >>>, Value<LvalueRef<i32 >>) ; type IteratorCategory = InputIteratorTag ; }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(16)]
pub struct std_reverse_iterator_std___cpp2rust_flat_iterator_int__const_int____gnu_cxx___normal_iterator_const_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_const_int_ptr__std_vector_int__std_allocator_int_____ { #[offset(0)] #[byte_size(16)] base_ : std___cpp2rust_flat_iterator_int__const_int____gnu_cxx___normal_iterator_const_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_const_int_ptr__std_vector_int__std_allocator_int____ , }
impl std_reverse_iterator_std___cpp2rust_flat_iterator_int__const_int____gnu_cxx___normal_iterator_const_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_const_int_ptr__std_vector_int__std_allocator_int_____ { }
impl IteratorTraits for std_reverse_iterator_std___cpp2rust_flat_iterator_int__const_int____gnu_cxx___normal_iterator_const_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_const_int_ptr__std_vector_int__std_allocator_int_____ { type DifferenceType = isize ; type ValueType = (Value<i32>, Value<i32>) ; type Pointer = std___cpp2rust_flat_iterator_int__const_int____gnu_cxx___normal_iterator_const_int_ptr__std_vector_int______gnu_cxx___normal_iterator_const_int_ptr__std_vector_int____pointer ; type Reference = (Value<LvalueRef<Const<i32 >>>, Value<LvalueRef<Const<i32 >>>) ; type IteratorCategory = InputIteratorTag ; }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(24)]
pub struct std_reverse_iterator_std___cpp2rust_deque_iterator_int__false__ {
    #[offset(0)]
    #[byte_size(24)]
    base_: std___cpp2rust_deque_iterator_int__false_,
}
impl std_reverse_iterator_std___cpp2rust_deque_iterator_int__false__ {}
impl IteratorTraits for std_reverse_iterator_std___cpp2rust_deque_iterator_int__false__ {
    type DifferenceType = isize;
    type ValueType = i32;
    type Pointer = Ptr<i32>;
    type Reference = LvalueRef<i32>;
    type IteratorCategory = RandomAccessIteratorTag;
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(24)]
pub struct std_reverse_iterator_std___cpp2rust_deque_iterator_int__true__ {
    #[offset(0)]
    #[byte_size(24)]
    base_: std___cpp2rust_deque_iterator_int__true_,
}
impl std_reverse_iterator_std___cpp2rust_deque_iterator_int__true__ {}
impl IteratorTraits for std_reverse_iterator_std___cpp2rust_deque_iterator_int__true__ {
    type DifferenceType = isize;
    type ValueType = i32;
    type Pointer = Ptr<i32>;
    type Reference = LvalueRef<Const<i32>>;
    type IteratorCategory = RandomAccessIteratorTag;
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(24)]
pub struct std_reverse_iterator_std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false__ { #[offset(0)] #[byte_size(24)] base_ : std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_ , }
impl std_reverse_iterator_std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false__ { }
impl IteratorTraits for std_reverse_iterator_std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false__ { type DifferenceType = isize ; type ValueType = Vec<i8> ; type Pointer = Ptr< Vec<i8> > ; type Reference = LvalueRef<Vec<i8> >; type IteratorCategory = RandomAccessIteratorTag ; }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(24)]
pub struct std_reverse_iterator_std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true__ { #[offset(0)] #[byte_size(24)] base_ : std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ , }
impl std_reverse_iterator_std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true__ { }
impl IteratorTraits for std_reverse_iterator_std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true__ { type DifferenceType = isize ; type ValueType = Vec<i8> ; type Pointer = Ptr< Vec<i8> > ; type Reference = LvalueRef<Const<Vec<i8> >>; type IteratorCategory = RandomAccessIteratorTag ; }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(48)]
pub struct std_reverse_iterator_std___cpp2rust_flat_iterator_int__std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_deque_iterator_int__true___std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false___ { #[offset(0)] #[byte_size(48)] base_ : std___cpp2rust_flat_iterator_int__std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_deque_iterator_int__true___std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false__ , }
impl std_reverse_iterator_std___cpp2rust_flat_iterator_int__std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_deque_iterator_int__true___std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false___ { }
impl IteratorTraits for std_reverse_iterator_std___cpp2rust_flat_iterator_int__std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_deque_iterator_int__true___std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false___ { type DifferenceType = isize ; type ValueType = (Value<i32>, Value<Vec<i8>>) ; type Pointer = std___cpp2rust_flat_iterator_int__std_basic_string_char___std___cpp2rust_deque_iterator_int__true___std___cpp2rust_deque_iterator_std_basic_string_char___false___pointer ; type Reference = (Value<LvalueRef<Const<i32 >>>, Value<LvalueRef<Vec<i8> >>) ; type IteratorCategory = InputIteratorTag ; }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(48)]
pub struct std_reverse_iterator_std___cpp2rust_flat_iterator_int__const_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_deque_iterator_int__true___std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true___ { #[offset(0)] #[byte_size(48)] base_ : std___cpp2rust_flat_iterator_int__const_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_deque_iterator_int__true___std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true__ , }
impl std_reverse_iterator_std___cpp2rust_flat_iterator_int__const_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_deque_iterator_int__true___std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true___ { }
impl IteratorTraits for std_reverse_iterator_std___cpp2rust_flat_iterator_int__const_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_deque_iterator_int__true___std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true___ { type DifferenceType = isize ; type ValueType = (Value<i32>, Value<Vec<i8>>) ; type Pointer = std___cpp2rust_flat_iterator_int__const_std_basic_string_char___std___cpp2rust_deque_iterator_int__true___std___cpp2rust_deque_iterator_std_basic_string_char___true___pointer ; type Reference = (Value<LvalueRef<Const<i32 >>>, Value<LvalueRef<Const<Vec<i8> >>>) ; type IteratorCategory = InputIteratorTag ; }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_allocator_arg_t {}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std___cpp2rust_mapped {}
pub fn __cpp2rust_new_node_0(
    allocator: LvalueRef<Const<CxxAllocator<(Value<i32>, Value<i32>)>>>,
    args: LvalueRef<Const<(Value<i32>, Value<i32>)>>,
) -> Ptr<std___cpp2rust_tree_node_std_pair_const_int__int__> {
    let allocator = allocator.const_cast();
    let args = args.const_cast();
    {
        return {
            let __p = Ptr::alloc(<std___cpp2rust_tree_node_std_pair_const_int__int__  as ZeroInitialization>::zero_init());
            std___cpp2rust_tree_node_std_pair_const_int__int__::constructor_1_1(
                __p.clone(),
                LvalueRef::bind((args).clone()),
            );
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_new_node_1(
    allocator: LvalueRef<Const<CxxAllocator<i32>>>,
    args: LvalueRef<Const<i32>>,
) -> Ptr<i32> {
    let allocator = allocator.const_cast();
    let args = args.const_cast();
    {
        return Ptr::alloc((args.read()));
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_new_node_2(
    allocator: LvalueRef<Const<CxxAllocator<Vec<i8>>>>,
    args: LvalueRef<Const<Vec<i8>>>,
) -> Ptr<Vec<i8>> {
    let allocator = allocator.const_cast();
    let args = args.const_cast();
    {
        return Ptr::alloc((*args.upgrade().deref()).clone());
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_new_node_3(
    allocator: LvalueRef<Const<CxxAllocator<i32>>>,
    args: RvalueRef<i32>,
) -> Ptr<i32> {
    let allocator = allocator.const_cast();
    let args = args.as_pointer();
    {
        return Ptr::alloc((args.read()));
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_new_node_4(
    allocator: LvalueRef<Const<CxxAllocator<Vec<i8>>>>,
    args: RvalueRef<Vec<i8>>,
) -> Ptr<Vec<i8>> {
    let allocator = allocator.const_cast();
    let args = args.as_pointer();
    {
        return Ptr::alloc(args.with_mut(|__v: &mut Vec<i8>| __v.take_chars()));
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_new_node_5(
    allocator: LvalueRef<Const<CxxAllocator<(Value<i32>, Value<i32>)>>>,
    args: RvalueRef<(Value<i32>, Value<i32>)>,
) -> Ptr<std___cpp2rust_tree_node_std_pair_const_int__int__> {
    let allocator = allocator.const_cast();
    let args = args.as_pointer();
    {
        return {
            let __p = Ptr::alloc(<std___cpp2rust_tree_node_std_pair_const_int__int__  as ZeroInitialization>::zero_init());
            std___cpp2rust_tree_node_std_pair_const_int__int__::constructor_1_2(
                __p.clone(),
                RvalueRef::bind((args).clone()),
            );
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_new_element_6(
    allocator: LvalueRef<Const<CxxAllocator<i32>>>,
    args: LvalueRef<Const<i32>>,
) -> Ptr<i32> {
    let allocator = allocator.const_cast();
    let args = args.const_cast();
    {
        return ({
            __cpp2rust_new_node_1(
                LvalueRef::bind((allocator).clone()),
                LvalueRef::bind((args).clone()),
            )
        });
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_new_element_7(
    allocator: LvalueRef<Const<CxxAllocator<Vec<i8>>>>,
    args: LvalueRef<Const<Vec<i8>>>,
) -> Ptr<Vec<i8>> {
    let allocator = allocator.const_cast();
    let args = args.const_cast();
    {
        return ({
            __cpp2rust_new_node_2(
                LvalueRef::bind((allocator).clone()),
                LvalueRef::bind((args).clone()),
            )
        });
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_new_element_8(
    allocator: LvalueRef<Const<CxxAllocator<i32>>>,
    args: RvalueRef<i32>,
) -> Ptr<i32> {
    let allocator = allocator.const_cast();
    let args = args.as_pointer();
    {
        return ({
            __cpp2rust_new_node_3(
                LvalueRef::bind((allocator).clone()),
                RvalueRef::bind((args).clone()),
            )
        });
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_new_element_9(
    allocator: LvalueRef<Const<CxxAllocator<Vec<i8>>>>,
    args: RvalueRef<Vec<i8>>,
) -> Ptr<Vec<i8>> {
    let allocator = allocator.const_cast();
    let args = args.as_pointer();
    {
        return ({
            __cpp2rust_new_node_4(
                LvalueRef::bind((allocator).clone()),
                RvalueRef::bind((args).clone()),
            )
        });
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_delete_10(
    allocator: LvalueRef<Const<CxxAllocator<(Value<i32>, Value<i32>)>>>,
    mut object: Ptr<std___cpp2rust_tree_node_std_pair_const_int__int__>,
) {
    let allocator = allocator.const_cast();
    {
        object.delete();
    }
}
pub fn __cpp2rust_delete_11(allocator: LvalueRef<Const<CxxAllocator<i32>>>, mut object: Ptr<i32>) {
    let allocator = allocator.const_cast();
    {
        object.delete();
    }
}
pub fn __cpp2rust_delete_12(
    allocator: LvalueRef<Const<CxxAllocator<Vec<i8>>>>,
    mut object: Ptr<Vec<i8>>,
) {
    let allocator = allocator.const_cast();
    {
        {
            let __p = object;
            if !__p.is_null() {
                Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
                __p.delete();
            }
        };
    }
}
pub fn __cpp2rust_copied_13(
    __return: Ptr<CxxAllocator<i32>>,
    allocator: LvalueRef<Const<CxxAllocator<i32>>>,
) {
    let allocator = allocator.const_cast();
    {
        __return.write(CxxAllocator::zero_init());
        return;
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_copied_14(
    __return: Ptr<CxxAllocator<Vec<i8>>>,
    allocator: LvalueRef<Const<CxxAllocator<Vec<i8>>>>,
) {
    let allocator = allocator.const_cast();
    {
        __return.write(CxxAllocator::zero_init());
        return;
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_copied_15(
    __return: Ptr<CxxAllocator<(Value<i32>, Value<i32>)>>,
    allocator: LvalueRef<Const<CxxAllocator<(Value<i32>, Value<i32>)>>>,
) {
    let allocator = allocator.const_cast();
    {
        __return.write(CxxAllocator::zero_init());
        return;
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_same_allocator_16(
    a: LvalueRef<Const<CxxAllocator<i32>>>,
    b: LvalueRef<Const<CxxAllocator<i32>>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    {
        return true;
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_same_allocator_17(
    a: LvalueRef<Const<CxxAllocator<Vec<i8>>>>,
    b: LvalueRef<Const<CxxAllocator<Vec<i8>>>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    {
        return true;
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_same_allocator_18(
    a: LvalueRef<Const<CxxAllocator<(Value<i32>, Value<i32>)>>>,
    b: LvalueRef<Const<CxxAllocator<(Value<i32>, Value<i32>)>>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    {
        return true;
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_takes_memory_19(
    a: LvalueRef<Const<CxxAllocator<i32>>>,
    b: LvalueRef<Const<CxxAllocator<i32>>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    {
        return true;
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_takes_memory_20(
    a: LvalueRef<Const<CxxAllocator<Vec<i8>>>>,
    b: LvalueRef<Const<CxxAllocator<Vec<i8>>>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    {
        return true;
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_takes_memory_21(
    a: LvalueRef<Const<CxxAllocator<(Value<i32>, Value<i32>)>>>,
    b: LvalueRef<Const<CxxAllocator<(Value<i32>, Value<i32>)>>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    {
        return true;
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_move_allocator_22(
    allocator: LvalueRef<CxxAllocator<i32>>,
    other: LvalueRef<CxxAllocator<i32>>,
) {
    let allocator = allocator.as_pointer();
    let other = other.as_pointer();
    {}
}
pub fn __cpp2rust_move_allocator_23(
    allocator: LvalueRef<CxxAllocator<Vec<i8>>>,
    other: LvalueRef<CxxAllocator<Vec<i8>>>,
) {
    let allocator = allocator.as_pointer();
    let other = other.as_pointer();
    {}
}
pub fn __cpp2rust_move_allocator_24(
    allocator: LvalueRef<CxxAllocator<(Value<i32>, Value<i32>)>>,
    other: LvalueRef<CxxAllocator<(Value<i32>, Value<i32>)>>,
) {
    let allocator = allocator.as_pointer();
    let other = other.as_pointer();
    {}
}
pub fn __cpp2rust_replaces_allocator_25(
    a: LvalueRef<Const<CxxAllocator<i32>>>,
    b: LvalueRef<Const<CxxAllocator<i32>>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    {
        return false;
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_replaces_allocator_26(
    a: LvalueRef<Const<CxxAllocator<Vec<i8>>>>,
    b: LvalueRef<Const<CxxAllocator<Vec<i8>>>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    {
        return false;
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_copy_allocator_27(
    allocator: LvalueRef<CxxAllocator<i32>>,
    other: LvalueRef<Const<CxxAllocator<i32>>>,
) {
    let allocator = allocator.as_pointer();
    let other = other.const_cast();
    {}
}
pub fn __cpp2rust_copy_allocator_28(
    allocator: LvalueRef<CxxAllocator<Vec<i8>>>,
    other: LvalueRef<Const<CxxAllocator<Vec<i8>>>>,
) {
    let allocator = allocator.as_pointer();
    let other = other.const_cast();
    {}
}
pub fn __cpp2rust_copy_allocator_29(
    allocator: LvalueRef<CxxAllocator<(Value<i32>, Value<i32>)>>,
    other: LvalueRef<Const<CxxAllocator<(Value<i32>, Value<i32>)>>>,
) {
    let allocator = allocator.as_pointer();
    let other = other.const_cast();
    {}
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_greater_int_ {}
impl std_greater_int_ {
    pub fn operator_call(
        this: LvalueRef<Const<Self>>,
        a: LvalueRef<Const<i32>>,
        b: LvalueRef<Const<i32>>,
    ) -> bool {
        let this = this.const_cast();
        let a = a.const_cast();
        let b = b.const_cast();
        return ({ (a.read()) } > { (b.read()) });
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_less_void_ {}
impl std_less_void_ {
    pub fn operator_call_1_const_class_std_basic_string_char__ref_const_class_std_basic_string_char__ref(
        this: LvalueRef<Const<Self>>,
        a: LvalueRef<Const<Vec<i8>>>,
        b: LvalueRef<Const<Vec<i8>>>,
    ) -> bool {
        let this = this.const_cast();
        let a = a.const_cast();
        let b = b.const_cast();
        return libcc2rs::is_lt(
            ({
                StrongOrdering::from(
                    (*a.upgrade().deref()).compare_chars((*b.upgrade().deref()).chars()),
                )
            }),
        );
    }
    pub fn operator_call_1_const_char__ref_arr2arr_const_class_std_basic_string_char__ref(
        this: LvalueRef<Const<Self>>,
        a: Ptr<i8>,
        b: LvalueRef<Const<Vec<i8>>>,
    ) -> bool {
        let this = this.const_cast();
        let b = b.const_cast();
        return libcc2rs::is_gt(
            ({ StrongOrdering::from((*b.upgrade().deref()).compare_chars(&(a).to_c_bytes())) }),
        );
    }
    pub fn operator_call_1_const_class_std_basic_string_char__ref_const_char__ref_arr2arr(
        this: LvalueRef<Const<Self>>,
        a: LvalueRef<Const<Vec<i8>>>,
        b: Ptr<i8>,
    ) -> bool {
        let this = this.const_cast();
        let a = a.const_cast();
        return libcc2rs::is_lt(
            ({ StrongOrdering::from((*a.upgrade().deref()).compare_chars(&(b).to_c_bytes())) }),
        );
    }
    pub fn operator_call_1_const_class_std_basic_string_view_char__ref_const_class_std_basic_string_char__ref(
        this: LvalueRef<Const<Self>>,
        a: LvalueRef<Const<std_basic_string_view_char__std_char_traits_char__>>,
        b: LvalueRef<Const<Vec<i8>>>,
    ) -> bool {
        let this = this.const_cast();
        let a = a.const_cast();
        let b = b.const_cast();
        return libcc2rs::is_lt(
            ({
                operator_cmp_30(
                    { (*a.upgrade().deref()).clone() },
                    ({ basic_string_convert_31(LvalueRef::bind((b).clone())) }),
                )
            }),
        );
    }
    pub fn operator_call_1_const_class_std_basic_string_char__ref_const_class_std_basic_string_view_char__ref(
        this: LvalueRef<Const<Self>>,
        a: LvalueRef<Const<Vec<i8>>>,
        b: LvalueRef<Const<std_basic_string_view_char__std_char_traits_char__>>,
    ) -> bool {
        let this = this.const_cast();
        let a = a.const_cast();
        let b = b.const_cast();
        return libcc2rs::is_gt(
            ({
                operator_cmp_30(
                    { (*b.upgrade().deref()).clone() },
                    ({ basic_string_convert_31(LvalueRef::bind((a).clone())) }),
                )
            }),
        );
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_less_std_basic_string_char__std_char_traits_char___std_allocator_char___ {}
impl std_less_std_basic_string_char__std_char_traits_char___std_allocator_char___ {
    pub fn operator_call(
        this: LvalueRef<Const<Self>>,
        a: LvalueRef<Const<Vec<i8>>>,
        b: LvalueRef<Const<Vec<i8>>>,
    ) -> bool {
        let this = this.const_cast();
        let a = a.const_cast();
        let b = b.const_cast();
        return libcc2rs::is_lt(
            ({
                StrongOrdering::from(
                    (*a.upgrade().deref()).compare_chars((*b.upgrade().deref()).chars()),
                )
            }),
        );
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_less_int_ {}
impl std_less_int_ {
    pub fn operator_call(
        this: LvalueRef<Const<Self>>,
        a: LvalueRef<Const<i32>>,
        b: LvalueRef<Const<i32>>,
    ) -> bool {
        let this = this.const_cast();
        let a = a.const_cast();
        let b = b.const_cast();
        return ({ (a.read()) } < { (b.read()) });
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std___cpp2rust_key_of_map_int__int_ {}
impl std___cpp2rust_key_of_map_int__int_ {
    pub fn key(value: LvalueRef<Const<(Value<i32>, Value<i32>)>>) -> LvalueRef<Const<i32>> {
        let value = value.const_cast();
        return LvalueRef::bind((*value.upgrade().deref()).0.as_pointer());
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
#[byte_size(16)]
pub struct std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int___
{
    #[offset(0)]
    #[byte_size(8)]
    pub __node_: Ptr<std___cpp2rust_tree_node_std_pair_const_int__int__>,
    #[offset(8)]
    #[byte_size(8)]
    pub __allocator_: Ptr<CxxAllocator<(Value<i32>, Value<i32>)>>,
}
impl std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int___ { pub  fn constructor_1(this: Ptr<Self>, ) { this.write(<Self as Default>::default()); } pub  fn constructor_3(this: Ptr<Self>, other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int___ >, ) { let other = other.as_pointer(); field!(this, __node_).write(other.with(|__s| __s . __node_ .clone()) ); field!(this, __allocator_).write(other.with(|__s| __s . __allocator_ .clone()) ); field!(other, __node_) .write( Ptr::<std___cpp2rust_tree_node_std_pair_const_int__int__>::null() ) ;
field!(other, __allocator_) .write( Ptr::<CxxAllocator<(Value<i32>, Value<i32>)>>::null() ) ;
} pub fn swap ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int___ >, ) { let this = this.as_pointer(); let other = other.as_pointer(); let mut node : Ptr< std___cpp2rust_tree_node_std_pair_const_int__int__ > = this .with(|__s| __s . __node_ .clone()) ;
;
;
field!(this , __node_) .write( other.with(|__s| __s . __node_ .clone()) ) ;
field!(other, __node_) .write( (node ).clone() ) ;
let mut allocator : Ptr< CxxAllocator<(Value<i32>, Value<i32>)> > = this .with(|__s| __s . __allocator_ .clone()) ;
;
;
field!(this , __allocator_) .write( other.with(|__s| __s . __allocator_ .clone()) ) ;
field!(other, __allocator_) .write( (allocator ).clone() ) ;
} }
impl MoveAssignable for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int___ { fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int___ >, ) -> LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int___ > { let this = this.as_pointer(); let other = other.as_pointer(); object!(taken, std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int___::constructor_3(RvalueRef::bind((other ).clone() ))); ;
;
( { std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int___::swap ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( taken .as_pointer() ) , ) } ) ;
return LvalueRef ::bind ( (this ).clone() ) ;
} }
impl Destructible for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int___ { fn destroy ( this: LvalueRef<Self> , ) { let _noexcept = ::libcc2rs::NoExcept::new(); let this = this.as_pointer(); if ! ( ( this .with(|__s| __s . __node_ .clone()) ).is_null() ) { ( { __cpp2rust_delete_10 ( LvalueRef ::bind ( this .with(|__s| __s . __allocator_ .clone()) ) , this .with(|__s| __s . __node_ .clone()) , ) } ) ;
} { let __p = this .with(|__s| __s . __allocator_ .clone()) ;
if !__p.is_null() { Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone())); __p.delete(); } } ;
} }
impl Default for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int___ { fn default() -> Self { { std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int___ { __node_ : Ptr::<std___cpp2rust_tree_node_std_pair_const_int__int__>::null() , __allocator_ : Ptr::<CxxAllocator<(Value<i32>, Value<i32>)>>::null() , } } } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(move_assign)]
#[byte_size(32)]
pub struct std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_int__int___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int____ { #[offset(0)] #[byte_size(8)] pub position : std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ , #[offset(8)] pub inserted : bool , #[offset(16)] #[byte_size(16)] pub node : std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int___ , }
impl std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_int__int___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int____ { pub  fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_int__int___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int____ >, ) { let _a0 = _a0.as_pointer(); field!(this, position).write({ (*_a0.upgrade().deref()) . position .clone() } ); field!(this, inserted).write({ (*_a0.upgrade().deref()) . inserted  } ); std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int___::constructor_3(field_ptr!(this, node), RvalueRef::bind(field_ptr!(_a0 , node) )) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, node)));
 } }); } pub  fn constructor_1(this: Ptr<Self>, ) { this.write(<Self as Default>::default()); } }
impl Default for std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_int__int___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int____ { fn default() -> Self { { std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_int__int___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int____ { position : <std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ >::default() , inserted : false , node : <std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int___ >::default() , } } } }
pub fn __cpp2rust_three_way_32(
    a: LvalueRef<Const<i32>>,
    b: LvalueRef<Const<i32>>,
) -> libcc2rs::StrongOrdering {
    let a = a.const_cast();
    let b = b.const_cast();
    {
        return libcc2rs::StrongOrdering::from(std::cmp::Ord::cmp(&(a.read()), &(b.read())));
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_three_way_33(
    a: LvalueRef<Const<Vec<i8>>>,
    b: LvalueRef<Const<Vec<i8>>>,
) -> libcc2rs::StrongOrdering {
    let a = a.const_cast();
    let b = b.const_cast();
    {
        return StrongOrdering::from(
            (*a.upgrade().deref()).compare_chars((*b.upgrade().deref()).chars()),
        );
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_three_way_34(
    a: LvalueRef<Const<i8>>,
    b: LvalueRef<Const<i8>>,
) -> libcc2rs::StrongOrdering {
    let a = a.const_cast();
    let b = b.const_cast();
    {
        return libcc2rs::StrongOrdering::from(std::cmp::Ord::cmp(
            &((a.read()) as i32),
            &((b.read()) as i32),
        ));
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_compare_35(
    a: LvalueRef<Const<std_flat_set_int__std_less_int___std_vector_int__std_allocator_int___>>,
    b: LvalueRef<Const<std_flat_set_int__std_less_int___std_vector_int__std_allocator_int___>>,
) -> libcc2rs::StrongOrdering {
    let a = a.const_cast();
    let b = b.const_cast();
    object!(i, (RandomAccessIterator<i32>), |i| ({
        std___cpp2rust_flat_set_int__std_less_int___std_vector_int__std_allocator_int____true_::begin ( LvalueRef::bind(field_ptr!(a , __base) ) , i.clone() , )
    }));
    object!(j, (RandomAccessIterator<i32>), |j| ({
        std___cpp2rust_flat_set_int__std_less_int___std_vector_int__std_allocator_int____true_::begin ( LvalueRef::bind(field_ptr!(b , __base) ) , j.clone() , )
    }));
    'loop_: while {
        temporary!(__tmp_0: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_1: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ( NotEqualComparable::is_not_equal((i .as_pointer() ).bind_lvalue_const(), (temporary!(__tmp_0, ( { std___cpp2rust_flat_set_int__std_less_int___std_vector_int__std_allocator_int____true_::end ( LvalueRef::bind(field_ptr!(a , __base) ) , __tmp_0.as_pointer() , ) } ) )).bind_lvalue_const()) ) && ( NotEqualComparable::is_not_equal((j .as_pointer() ).bind_lvalue_const(), (temporary!(__tmp_1, ( { std___cpp2rust_flat_set_int__std_less_int___std_vector_int__std_allocator_int____true_::end ( LvalueRef::bind(field_ptr!(b , __base) ) , __tmp_1.as_pointer() , ) } ) )).bind_lvalue_const()) )
    } {
        let order: Value<libcc2rs::StrongOrdering> = Rc::new(RefCell::new(
            ({
                __cpp2rust_three_way_32(
                    LvalueRef::bind(
                        (Indirection::indirection((i.as_pointer()).bind_lvalue_const()))
                            .const_cast(),
                    ),
                    LvalueRef::bind(
                        (Indirection::indirection((j.as_pointer()).bind_lvalue_const()))
                            .const_cast(),
                    ),
                )
            }),
        ));
        if !(libcc2rs::is_eq(({ (*order.borrow()) }))) {
            return (*order.borrow());
        }
        PrefixIncrement::prefix_increment((i.as_pointer()).bind_lvalue()).as_pointer();
        PrefixIncrement::prefix_increment((j.as_pointer()).bind_lvalue()).as_pointer();
    }
    return if {
        temporary!(__tmp_2: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        NotEqualComparable::is_not_equal((i .as_pointer() ).bind_lvalue_const(), (temporary!(__tmp_2, ( { std___cpp2rust_flat_set_int__std_less_int___std_vector_int__std_allocator_int____true_::end ( LvalueRef::bind(field_ptr!(a , __base) ) , __tmp_2.as_pointer() , ) } ) )).bind_lvalue_const())
    } {
        (*libcc2rs::strong_ordering_greater().upgrade().deref())
    } else {
        if {
            temporary!(__tmp_3: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            NotEqualComparable::is_not_equal((j .as_pointer() ).bind_lvalue_const(), (temporary!(__tmp_3, ( { std___cpp2rust_flat_set_int__std_less_int___std_vector_int__std_allocator_int____true_::end ( LvalueRef::bind(field_ptr!(b , __base) ) , __tmp_3.as_pointer() , ) } ) )).bind_lvalue_const())
        } {
            (*libcc2rs::strong_ordering_less().upgrade().deref())
        } else {
            (*libcc2rs::strong_ordering_equal().upgrade().deref())
        }
    };
}
pub fn __cpp2rust_compare_36(
    a: LvalueRef<Const<std_flat_multiset_std_basic_string_char__std_char_traits_char___std_allocator_char____std_less_void___std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____ >>,
    b: LvalueRef<Const<std_flat_multiset_std_basic_string_char__std_char_traits_char___std_allocator_char____std_less_void___std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____ >>,
) -> libcc2rs::StrongOrdering {
    let a = a.const_cast();
    let b = b.const_cast();
    object!(i, (RandomAccessIterator<Vec<i8>>), |i| ({
        std___cpp2rust_flat_set_std_basic_string_char__std_char_traits_char___std_allocator_char____std_less_void___std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______false_::begin ( LvalueRef::bind(field_ptr!(a , __base) ) , i.clone() , )
    }));
    object!(j, (RandomAccessIterator<Vec<i8>>), |j| ({
        std___cpp2rust_flat_set_std_basic_string_char__std_char_traits_char___std_allocator_char____std_less_void___std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______false_::begin ( LvalueRef::bind(field_ptr!(b , __base) ) , j.clone() , )
    }));
    'loop_: while {
        temporary!(__tmp_4: Value<RandomAccessIterator<Vec<i8>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_5: Value<RandomAccessIterator<Vec<i8>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ( NotEqualComparable::is_not_equal((i .as_pointer() ).bind_lvalue_const(), (temporary!(__tmp_4, ( { std___cpp2rust_flat_set_std_basic_string_char__std_char_traits_char___std_allocator_char____std_less_void___std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______false_::end ( LvalueRef::bind(field_ptr!(a , __base) ) , __tmp_4.as_pointer() , ) } ) )).bind_lvalue_const()) ) && ( NotEqualComparable::is_not_equal((j .as_pointer() ).bind_lvalue_const(), (temporary!(__tmp_5, ( { std___cpp2rust_flat_set_std_basic_string_char__std_char_traits_char___std_allocator_char____std_less_void___std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______false_::end ( LvalueRef::bind(field_ptr!(b , __base) ) , __tmp_5.as_pointer() , ) } ) )).bind_lvalue_const()) )
    } {
        let order: Value<libcc2rs::StrongOrdering> = Rc::new(RefCell::new(
            ({
                __cpp2rust_three_way_33(
                    LvalueRef::bind(
                        (Indirection::indirection((i.as_pointer()).bind_lvalue_const()))
                            .const_cast(),
                    ),
                    LvalueRef::bind(
                        (Indirection::indirection((j.as_pointer()).bind_lvalue_const()))
                            .const_cast(),
                    ),
                )
            }),
        ));
        if !(libcc2rs::is_eq(({ (*order.borrow()) }))) {
            return (*order.borrow());
        }
        PrefixIncrement::prefix_increment((i.as_pointer()).bind_lvalue()).as_pointer();
        PrefixIncrement::prefix_increment((j.as_pointer()).bind_lvalue()).as_pointer();
    }
    return if {
        temporary!(__tmp_6: Value<RandomAccessIterator<Vec<i8>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        NotEqualComparable::is_not_equal((i .as_pointer() ).bind_lvalue_const(), (temporary!(__tmp_6, ( { std___cpp2rust_flat_set_std_basic_string_char__std_char_traits_char___std_allocator_char____std_less_void___std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______false_::end ( LvalueRef::bind(field_ptr!(a , __base) ) , __tmp_6.as_pointer() , ) } ) )).bind_lvalue_const())
    } {
        (*libcc2rs::strong_ordering_greater().upgrade().deref())
    } else {
        if {
            temporary!(__tmp_7: Value<RandomAccessIterator<Vec<i8>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            NotEqualComparable::is_not_equal((j .as_pointer() ).bind_lvalue_const(), (temporary!(__tmp_7, ( { std___cpp2rust_flat_set_std_basic_string_char__std_char_traits_char___std_allocator_char____std_less_void___std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______false_::end ( LvalueRef::bind(field_ptr!(b , __base) ) , __tmp_7.as_pointer() , ) } ) )).bind_lvalue_const())
        } {
            (*libcc2rs::strong_ordering_less().upgrade().deref())
        } else {
            (*libcc2rs::strong_ordering_equal().upgrade().deref())
        }
    };
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(24)]
pub struct std___cpp2rust_deque_iterator_int__false_ {
    #[offset(0)]
    #[byte_size(8)]
    pub __slots_: Ptr<Ptr<i32>>,
    #[offset(8)]
    pub __mask_: usize,
    #[offset(16)]
    pub __position_: usize,
}
impl std___cpp2rust_deque_iterator_int__false_ {
    pub fn constructor_2(
        this: Ptr<Self>,
        mut slots: Ptr<Ptr<i32>>,
        mut mask: usize,
        mut position: usize,
    ) {
        field!(this, __slots_).write((slots).clone());
        field!(this, __mask_).write(mask);
        field!(this, __position_).write(position);
    }
    pub fn operator_deref(this: LvalueRef<Const<Self>>) -> LvalueRef<i32> {
        let this = this.const_cast();
        return LvalueRef::bind(
            (elem!(
                this.with(|__s| __s.__slots_.clone()),
                (this.with(|__s| __s.__position_) & this.with(|__s| __s.__mask_))
            )
            .read()),
        );
    }
    pub fn operator_inc_7(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std___cpp2rust_deque_iterator_int__false_> {
        let this = this.as_pointer();
        field!(this, __position_).with_mut(|__v| {
            __v.prefix_inc();
        });
        return LvalueRef::bind((this).clone());
    }
}
impl IteratorTraits for std___cpp2rust_deque_iterator_int__false_ {
    type DifferenceType = isize;
    type ValueType = i32;
    type Pointer = Ptr<i32>;
    type Reference = LvalueRef<i32>;
    type IteratorCategory = RandomAccessIteratorTag;
}
impl std___cpp2rust_deque_iterator_int__true_ {
    pub fn constructor_3_1(
        this: Ptr<Self>,
        other: LvalueRef<Const<std___cpp2rust_deque_iterator_int__false_>>,
    ) {
        let other = other.const_cast();
        field!(this, __slots_).write(other.with(|__s| __s.__slots_.clone()));
        field!(this, __mask_).write(other.with(|__s| __s.__mask_));
        field!(this, __position_).write(other.with(|__s| __s.__position_));
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(24)]
pub struct std___cpp2rust_deque_iterator_int__true_ {
    #[offset(0)]
    #[byte_size(8)]
    pub __slots_: Ptr<Ptr<i32>>,
    #[offset(8)]
    pub __mask_: usize,
    #[offset(16)]
    pub __position_: usize,
}
impl std___cpp2rust_deque_iterator_int__true_ {
    pub fn constructor_2(
        this: Ptr<Self>,
        mut slots: Ptr<Ptr<i32>>,
        mut mask: usize,
        mut position: usize,
    ) {
        field!(this, __slots_).write((slots).clone());
        field!(this, __mask_).write(mask);
        field!(this, __position_).write(position);
    }
    pub fn operator_deref(this: LvalueRef<Const<Self>>) -> LvalueRef<Const<i32>> {
        let this = this.const_cast();
        return LvalueRef::bind(
            (elem!(
                this.with(|__s| __s.__slots_.clone()),
                (this.with(|__s| __s.__position_) & this.with(|__s| __s.__mask_))
            )
            .read()),
        );
    }
    pub fn operator_inc_7(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std___cpp2rust_deque_iterator_int__true_> {
        let this = this.as_pointer();
        field!(this, __position_).with_mut(|__v| {
            __v.prefix_inc();
        });
        return LvalueRef::bind((this).clone());
    }
}
impl IteratorTraits for std___cpp2rust_deque_iterator_int__true_ {
    type DifferenceType = isize;
    type ValueType = i32;
    type Pointer = Ptr<i32>;
    type Reference = LvalueRef<Const<i32>>;
    type IteratorCategory = RandomAccessIteratorTag;
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(24)]
pub struct std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_
{
    #[offset(0)]
    #[byte_size(8)]
    pub __slots_: Ptr<Ptr<Vec<i8>>>,
    #[offset(8)]
    pub __mask_: usize,
    #[offset(16)]
    pub __position_: usize,
}
impl std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_ { pub  fn constructor_2(this: Ptr<Self>, mut slots: Ptr< Ptr< Vec<i8> > > , mut mask: usize , mut position: usize , ) { field!(this, __slots_).write((slots ).clone() ); field!(this, __mask_).write(mask ); field!(this, __position_).write(position ); } pub fn operator_deref ( this: LvalueRef<Const<Self>> , ) -> LvalueRef<Vec<i8> > { let this = this.const_cast(); return LvalueRef ::bind ( ( elem!(this .with(|__s| __s . __slots_ .clone()) , ( this .with(|__s| __s . __position_ ) & this .with(|__s| __s . __mask_ ) ) ) .read() ) ) ;
} pub fn operator_inc_7 ( this: LvalueRef<Self> , ) -> LvalueRef<std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_ > { let this = this.as_pointer(); field!(this , __position_) .with_mut(|__v| { __v. prefix_inc (); }) ;
return LvalueRef ::bind ( (this ).clone() ) ;
} }
impl IteratorTraits for std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_ { type DifferenceType = isize ; type ValueType = Vec<i8> ; type Pointer = Ptr< Vec<i8> > ; type Reference = LvalueRef<Vec<i8> >; type IteratorCategory = RandomAccessIteratorTag ; }
impl std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ { pub  fn constructor_3_1(this: Ptr<Self>, other: LvalueRef<Const<std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_ >>, ) { let other = other.const_cast(); field!(this, __slots_).write(other.with(|__s| __s . __slots_ .clone()) ); field!(this, __mask_).write(other.with(|__s| __s . __mask_ ) ); field!(this, __position_).write(other.with(|__s| __s . __position_ ) ); } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(24)]
pub struct std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_
{
    #[offset(0)]
    #[byte_size(8)]
    pub __slots_: Ptr<Ptr<Vec<i8>>>,
    #[offset(8)]
    pub __mask_: usize,
    #[offset(16)]
    pub __position_: usize,
}
impl std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ { pub  fn constructor_2(this: Ptr<Self>, mut slots: Ptr< Ptr< Vec<i8> > > , mut mask: usize , mut position: usize , ) { field!(this, __slots_).write((slots ).clone() ); field!(this, __mask_).write(mask ); field!(this, __position_).write(position ); } pub fn operator_deref ( this: LvalueRef<Const<Self>> , ) -> LvalueRef<Const<Vec<i8> >> { let this = this.const_cast(); return LvalueRef ::bind ( ( elem!(this .with(|__s| __s . __slots_ .clone()) , ( this .with(|__s| __s . __position_ ) & this .with(|__s| __s . __mask_ ) ) ) .read() ) ) ;
} pub fn operator_inc_7 ( this: LvalueRef<Self> , ) -> LvalueRef<std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ > { let this = this.as_pointer(); field!(this , __position_) .with_mut(|__v| { __v. prefix_inc (); }) ;
return LvalueRef ::bind ( (this ).clone() ) ;
} }
impl IteratorTraits for std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ { type DifferenceType = isize ; type ValueType = Vec<i8> ; type Pointer = Ptr< Vec<i8> > ; type Reference = LvalueRef<Const<Vec<i8> >>; type IteratorCategory = RandomAccessIteratorTag ; }
pub fn operator_eq_37(
    a: LvalueRef<Const<std___cpp2rust_deque_iterator_int__true_>>,
    b: LvalueRef<Const<std___cpp2rust_deque_iterator_int__true_>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return ({ a.with(|__s| __s.__position_) } == { b.with(|__s| __s.__position_) });
}
pub fn operator_eq_38(
    a: LvalueRef<Const<std___cpp2rust_deque_iterator_int__false_>>,
    b: LvalueRef<Const<std___cpp2rust_deque_iterator_int__false_>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return ({ a.with(|__s| __s.__position_) } == { b.with(|__s| __s.__position_) });
}
pub fn operator_eq_39(
    a: LvalueRef<Const<std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_ >>,
    b: LvalueRef<Const<std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_ >>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return ({ a.with(|__s| __s.__position_) } == { b.with(|__s| __s.__position_) });
}
pub fn operator_eq_40(
    a: LvalueRef<Const<std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ >>,
    b: LvalueRef<Const<std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ >>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return ({ a.with(|__s| __s.__position_) } == { b.with(|__s| __s.__position_) });
}
#[derive(TypeTraits)]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(CppRecord)]
#[byte_size(40)]
pub struct std_deque_int__std_allocator_int__ {
    #[offset(0)]
    #[byte_size(8)]
    slots_: Ptr<Ptr<i32>>,
    #[offset(8)]
    capacity_: usize,
    #[offset(16)]
    first_: usize,
    #[offset(24)]
    size_: usize,
    #[offset(32)]
    #[byte_size(1)]
    allocator_: CxxAllocator<i32>,
}
impl std_deque_int__std_allocator_int__ {
    pub fn constructor_1(this: Ptr<Self>) {
        field!(this, slots_).write(Ptr::<Ptr<i32>>::null());
        field!(this, capacity_).write(0_usize);
        field!(this, first_).write(0_usize);
        field!(this, size_).write(0_usize);
        field!(this, allocator_).write(CxxAllocator::zero_init());
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, allocator_)));
            }
        });
    }
    pub fn constructor_6(
        this: Ptr<Self>,
        values: ParameterObject<CxxInitializerList<i32>>,
        allocator: LvalueRef<Const<CxxAllocator<i32>>>,
    ) {
        let values = values.as_pointer();
        let allocator = allocator.const_cast();
        field!(this, slots_).write(Ptr::<Ptr<i32>>::null());
        field!(this, capacity_).write(0_usize);
        field!(this, first_).write(0_usize);
        field!(this, size_).write(0_usize);
        field!(this, allocator_).write(Default::default());
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, allocator_)));
            }
        });
        ({
            std_deque_int__std_allocator_int__::__append_70_const_int_ptr(
                LvalueRef::bind(this.clone()),
                ({ (*values.upgrade().deref()).begin() }),
                ({ (*values.upgrade().deref()).end() }),
            )
        });
    }
    pub fn constructor_7(
        this: Ptr<Self>,
        other: LvalueRef<Const<std_deque_int__std_allocator_int__>>,
    ) {
        let other = other.const_cast();
        field!(this, slots_).write(Ptr::<Ptr<i32>>::null());
        field!(this, capacity_).write(0_usize);
        field!(this, first_).write(0_usize);
        field!(this, size_).write(0_usize);
        ({
            __cpp2rust_copied_13(
                field_ptr!(this, allocator_),
                LvalueRef::bind(field_ptr!(other, allocator_)),
            )
        });
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, allocator_)));
            }
        });
        ({
            std_deque_int__std_allocator_int__::__append_70_class_std___cpp2rust_deque_iterator_int__true_ ( LvalueRef::bind(this.clone()) , ( { std_deque_int__std_allocator_int__::begin_20 ( LvalueRef::bind((other ).clone()) , ) } ) , ( { std_deque_int__std_allocator_int__::end_23 ( LvalueRef::bind((other ).clone()) , ) } ) , )
        });
    }
    pub fn constructor_9(this: Ptr<Self>, other: RvalueRef<std_deque_int__std_allocator_int__>) {
        let other = other.as_pointer();
        field!(this, slots_).write(other.with(|__s| __s.slots_.clone()));
        field!(this, capacity_).write(other.with(|__s| __s.capacity_));
        field!(this, first_).write(other.with(|__s| __s.first_));
        field!(this, size_).write(other.with(|__s| __s.size_));
        field!(this, allocator_).write(Default::default());
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, allocator_)));
            }
        });
        field!(other, slots_).write(Ptr::<Ptr<i32>>::null());
        field!(other, capacity_).write(0_usize);
        field!(other, first_).write(0_usize);
        field!(other, size_).write(0_usize);
    }
    pub fn begin_19(this: LvalueRef<Self>) -> std___cpp2rust_deque_iterator_int__false_ {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.as_pointer();
        return ({
            std_deque_int__std_allocator_int__::__iterator(LvalueRef::bind(this.clone()), 0_usize)
        });
    }
    pub fn begin_20(this: LvalueRef<Const<Self>>) -> std___cpp2rust_deque_iterator_int__true_ {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.const_cast();
        return ({
            std_deque_int__std_allocator_int__::__const_iterator(
                LvalueRef::bind(this.clone()),
                0_usize,
            )
        });
    }
    pub fn cbegin(this: LvalueRef<Const<Self>>) -> std___cpp2rust_deque_iterator_int__true_ {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.const_cast();
        return ({
            std_deque_int__std_allocator_int__::__const_iterator(
                LvalueRef::bind(this.clone()),
                0_usize,
            )
        });
    }
    pub fn end_22(this: LvalueRef<Self>) -> std___cpp2rust_deque_iterator_int__false_ {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.as_pointer();
        return ({
            std_deque_int__std_allocator_int__::__iterator(
                LvalueRef::bind(this.clone()),
                this.with(|__s| __s.size_),
            )
        });
    }
    pub fn end_23(this: LvalueRef<Const<Self>>) -> std___cpp2rust_deque_iterator_int__true_ {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.const_cast();
        return ({
            std_deque_int__std_allocator_int__::__const_iterator(
                LvalueRef::bind(this.clone()),
                this.with(|__s| __s.size_),
            )
        });
    }
    pub fn cend(this: LvalueRef<Const<Self>>) -> std___cpp2rust_deque_iterator_int__true_ {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.const_cast();
        return ({
            std_deque_int__std_allocator_int__::__const_iterator(
                LvalueRef::bind(this.clone()),
                this.with(|__s| __s.size_),
            )
        });
    }
    pub fn size(this: LvalueRef<Const<Self>>) -> usize {
        let this = this.const_cast();
        return this.with(|__s| __s.size_);
    }
    pub fn operator_index_37(this: LvalueRef<Self>, mut i: usize) -> LvalueRef<i32> {
        let this = this.as_pointer();
        return LvalueRef::bind(
            (elem!(
                this.with(|__s| __s.slots_.clone()),
                (((this.with(|__s| __s.first_)).wrapping_add(i))
                    & ((this.with(|__s| __s.capacity_)).wrapping_sub(1_usize)))
            )
            .read()),
        );
    }
    pub fn operator_index_38(this: LvalueRef<Const<Self>>, mut i: usize) -> LvalueRef<Const<i32>> {
        let this = this.const_cast();
        return LvalueRef::bind(
            (elem!(
                this.with(|__s| __s.slots_.clone()),
                (((this.with(|__s| __s.first_)).wrapping_add(i))
                    & ((this.with(|__s| __s.capacity_)).wrapping_sub(1_usize)))
            )
            .read()),
        );
    }
    pub fn front_42(this: LvalueRef<Const<Self>>) -> LvalueRef<Const<i32>> {
        let this = this.const_cast();
        return LvalueRef::bind(
            ({
                std_deque_int__std_allocator_int__::operator_index_38(
                    LvalueRef::bind((this).clone()),
                    0_usize,
                )
            })
            .const_cast(),
        );
    }
    pub fn push_back_45(this: LvalueRef<Self>, value: LvalueRef<Const<i32>>) {
        let this = this.as_pointer();
        let value = value.const_cast();
        ({
            std_deque_int__std_allocator_int__::__link_back(
                LvalueRef::bind(this.clone()),
                ({
                    std_deque_int__std_allocator_int__::__new_63_const_int_ref(
                        LvalueRef::bind(this.clone()),
                        LvalueRef::bind((value).clone()),
                    )
                }),
            )
        });
    }
    pub fn push_back_46(this: LvalueRef<Self>, value: RvalueRef<i32>) {
        let this = this.as_pointer();
        let value = value.as_pointer();
        ({
            std_deque_int__std_allocator_int__::__link_back(
                LvalueRef::bind(this.clone()),
                ({
                    std_deque_int__std_allocator_int__::__new_63_int(
                        LvalueRef::bind(this.clone()),
                        RvalueRef::bind((value).clone()),
                    )
                }),
            )
        });
    }
    pub fn pop_back(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        field!(this, size_).with_mut(|__v| {
            __v.prefix_dec();
        });
        ({
            std_deque_int__std_allocator_int__::__delete(
                LvalueRef::bind(this.clone()),
                (elem!(
                    this.with(|__s| __s.slots_.clone()),
                    (((this.with(|__s| __s.first_)).wrapping_add(this.with(|__s| __s.size_)))
                        & ((this.with(|__s| __s.capacity_)).wrapping_sub(1_usize)))
                )
                .read()),
            )
        });
    }
    pub fn pop_front(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        ({
            std_deque_int__std_allocator_int__::__delete(
                LvalueRef::bind(this.clone()),
                (elem!(
                    this.with(|__s| __s.slots_.clone()),
                    (this.with(|__s| __s.first_)
                        & ((this.with(|__s| __s.capacity_)).wrapping_sub(1_usize)))
                )
                .read()),
            )
        });
        field!(this, first_).with_mut(|__v| {
            __v.prefix_inc();
        });
        field!(this, size_).with_mut(|__v| {
            __v.prefix_dec();
        });
    }
    pub fn insert_55(
        this: LvalueRef<Self>,
        mut position: std___cpp2rust_deque_iterator_int__true_,
        value: RvalueRef<i32>,
    ) -> std___cpp2rust_deque_iterator_int__false_ {
        let this = this.as_pointer();
        let value = value.as_pointer();
        let mut index: usize = ({
            std_deque_int__std_allocator_int__::__index(
                LvalueRef::bind(this.clone()),
                (position).clone(),
            )
        });
        ({
            std_deque_int__std_allocator_int__::__link(
                LvalueRef::bind(this.clone()),
                index,
                ({
                    std_deque_int__std_allocator_int__::__new_63_int(
                        LvalueRef::bind(this.clone()),
                        RvalueRef::bind((value).clone()),
                    )
                }),
            )
        });
        return ({
            std_deque_int__std_allocator_int__::__iterator(LvalueRef::bind(this.clone()), index)
        });
    }
    pub fn clear(this: LvalueRef<Self>) {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.as_pointer();
        'loop_: while (this.with(|__s| __s.size_) > 0_usize) {
            ({ std_deque_int__std_allocator_int__::pop_front(LvalueRef::bind(this.clone())) });
        }
    }
    fn __delete(this: LvalueRef<Self>, mut value: Ptr<i32>) {
        let this = this.as_pointer();
        ({
            __cpp2rust_delete_11(
                LvalueRef::bind(field_ptr!(this, allocator_)),
                (value).clone(),
            )
        });
    }
    fn __swap(this: LvalueRef<Self>, other: LvalueRef<std_deque_int__std_allocator_int__>) {
        let this = this.as_pointer();
        let other = other.as_pointer();
        swap(
            (field_ptr!(this, slots_)).bind_lvalue(),
            (field_ptr!(other, slots_)).bind_lvalue(),
        );
        swap(
            ((field_ptr!(this, capacity_)).reinterpret_cast::<u64>()).bind_lvalue(),
            ((field_ptr!(other, capacity_)).reinterpret_cast::<u64>()).bind_lvalue(),
        );
        swap(
            ((field_ptr!(this, first_)).reinterpret_cast::<u64>()).bind_lvalue(),
            ((field_ptr!(other, first_)).reinterpret_cast::<u64>()).bind_lvalue(),
        );
        swap(
            ((field_ptr!(this, size_)).reinterpret_cast::<u64>()).bind_lvalue(),
            ((field_ptr!(other, size_)).reinterpret_cast::<u64>()).bind_lvalue(),
        );
    }
    fn __take(this: LvalueRef<Self>, other: LvalueRef<std_deque_int__std_allocator_int__>) {
        let this = this.as_pointer();
        let other = other.as_pointer();
        if ({
            __cpp2rust_same_allocator_16(
                LvalueRef::bind(field_ptr!(this, allocator_)),
                LvalueRef::bind(field_ptr!(other, allocator_)),
            )
        }) {
            ({
                std_deque_int__std_allocator_int__::__swap(
                    LvalueRef::bind(this.clone()),
                    LvalueRef::bind((other).clone()),
                )
            });
        } else {
            {
                let position: Value<std___cpp2rust_deque_iterator_int__false_> =
                    Rc::new(RefCell::new(
                        ({
                            std_deque_int__std_allocator_int__::begin_19(LvalueRef::bind(
                                (other).clone(),
                            ))
                        }),
                    ));
                'loop_: while {
                    temporary!(__tmp_8: Value<std___cpp2rust_deque_iterator_int__false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                    !({
                        temporary!(
                            __tmp_8 = Rc::new(RefCell::new(
                                ({
                                    std_deque_int__std_allocator_int__::end_22(LvalueRef::bind(
                                        (other).clone(),
                                    ))
                                })
                            ))
                        );
                        operator_eq_38(
                            LvalueRef::bind(position.as_pointer()),
                            LvalueRef::bind(__tmp_8.as_pointer()),
                        )
                    })
                } {
                    'for_body: {
                        ({
                            std_deque_int__std_allocator_int__::push_back_46(
                                LvalueRef::bind(this.clone()),
                                RvalueRef::bind(
                                    ({
                                        std___cpp2rust_deque_iterator_int__false_::operator_deref(
                                            LvalueRef::bind(position.as_pointer()),
                                        )
                                    })
                                    .as_pointer(),
                                ),
                            )
                        });
                    }
                    std___cpp2rust_deque_iterator_int__false_::operator_inc_7(LvalueRef::bind(
                        position.as_pointer(),
                    ));
                }
            }
            ({ std_deque_int__std_allocator_int__::clear(LvalueRef::bind((other).clone())) });
        }
    }
    fn __iterator(
        this: LvalueRef<Const<Self>>,
        mut index: usize,
    ) -> std___cpp2rust_deque_iterator_int__false_ {
        let this = this.const_cast();
        return {
            let __v: Value<std___cpp2rust_deque_iterator_int__false_> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std___cpp2rust_deque_iterator_int__false_::constructor_2(
                __v.as_pointer(),
                this.with(|__s| __s.slots_.clone()),
                (this.with(|__s| __s.capacity_)).wrapping_sub(1_usize),
                (this.with(|__s| __s.first_)).wrapping_add(index),
            );
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        };
    }
    fn __const_iterator(
        this: LvalueRef<Const<Self>>,
        mut index: usize,
    ) -> std___cpp2rust_deque_iterator_int__true_ {
        let this = this.const_cast();
        return {
            let __v: Value<std___cpp2rust_deque_iterator_int__true_> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std___cpp2rust_deque_iterator_int__true_::constructor_2(
                __v.as_pointer(),
                this.with(|__s| __s.slots_.clone()),
                (this.with(|__s| __s.capacity_)).wrapping_sub(1_usize),
                (this.with(|__s| __s.first_)).wrapping_add(index),
            );
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        };
    }
    fn __index(
        this: LvalueRef<Const<Self>>,
        mut position: std___cpp2rust_deque_iterator_int__true_,
    ) -> usize {
        let this = this.const_cast();
        return (position.__position_).wrapping_sub(this.with(|__s| __s.first_));
    }
    fn __reserve_one(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        if (this.with(|__s| __s.size_) < this.with(|__s| __s.capacity_)) {
            return;
        }
        let mut capacity: usize = if (this.with(|__s| __s.capacity_) == 0_usize) {
            8_usize
        } else {
            (this.with(|__s| __s.capacity_)).wrapping_mul(2_usize)
        };
        let mut slots: Ptr<Ptr<i32>> = Ptr::alloc_array(
            (0..capacity)
                .map(|_| Ptr::<i32>::null())
                .collect::<Box<[Ptr<i32>]>>(),
        );
        {
            let mut i: usize = 0_usize;
            'loop_: while (i < this.with(|__s| __s.size_)) {
                'for_body: {
                    elem!(slots, i).write(
                        (elem!(
                            this.with(|__s| __s.slots_.clone()),
                            (((this.with(|__s| __s.first_)).wrapping_add(i))
                                & ((this.with(|__s| __s.capacity_)).wrapping_sub(1_usize)))
                        )
                        .read()),
                    );
                }
                i.prefix_inc();
            }
        }
        this.with(|__s| __s.slots_.clone()).delete();
        field!(this, slots_).write((slots).clone());
        field!(this, capacity_).write(capacity);
        field!(this, first_).write(0_usize);
    }
    fn __link_back(this: LvalueRef<Self>, mut value: Ptr<i32>) {
        let this = this.as_pointer();
        ({ std_deque_int__std_allocator_int__::__reserve_one(LvalueRef::bind(this.clone())) });
        elem!(
            this.with(|__s| __s.slots_.clone()),
            (((this.with(|__s| __s.first_)).wrapping_add(this.with(|__s| __s.size_)))
                & ((this.with(|__s| __s.capacity_)).wrapping_sub(1_usize)))
        )
        .write((value).clone());
        field!(this, size_).with_mut(|__v| {
            __v.prefix_inc();
        });
    }
    fn __link(this: LvalueRef<Self>, mut index: usize, mut value: Ptr<i32>) {
        let this = this.as_pointer();
        ({
            std_deque_int__std_allocator_int__::__link_back(
                LvalueRef::bind(this.clone()),
                (value).clone(),
            )
        });
        ({
            std_deque_int__std_allocator_int__::__rotate(
                LvalueRef::bind(this.clone()),
                index,
                (this.with(|__s| __s.size_)).wrapping_sub(1_usize),
            )
        });
    }
    fn __rotate(this: LvalueRef<Self>, mut first: usize, mut middle: usize) {
        let this = this.as_pointer();
        if (first == middle) || (middle == this.with(|__s| __s.size_)) {
            return;
        }
        ({
            std_deque_int__std_allocator_int__::__reverse(
                LvalueRef::bind(this.clone()),
                first,
                middle,
            )
        });
        ({
            std_deque_int__std_allocator_int__::__reverse(
                LvalueRef::bind(this.clone()),
                middle,
                this.with(|__s| __s.size_),
            )
        });
        ({
            std_deque_int__std_allocator_int__::__reverse(
                LvalueRef::bind(this.clone()),
                first,
                this.with(|__s| __s.size_),
            )
        });
    }
    fn __reverse(this: LvalueRef<Self>, mut first: usize, mut last: usize) {
        let this = this.as_pointer();
        'loop_: while ((first).wrapping_add(1_usize) < last) {
            last.prefix_dec();
            swap(
                (this.with(|__s| __s.slots_.clone()).offset(
                    (((this.with(|__s| __s.first_)).wrapping_add(first))
                        & ((this.with(|__s| __s.capacity_)).wrapping_sub(1_usize)))
                        as isize,
                ))
                .bind_lvalue(),
                (this.with(|__s| __s.slots_.clone()).offset(
                    (((this.with(|__s| __s.first_)).wrapping_add(last))
                        & ((this.with(|__s| __s.capacity_)).wrapping_sub(1_usize)))
                        as isize,
                ))
                .bind_lvalue(),
            );
            first.prefix_inc();
        }
    }
    pub fn assign_15_class_std___cpp2rust_deque_iterator_int__true__0(
        this: LvalueRef<Self>,
        first: std___cpp2rust_deque_iterator_int__true_,
        last: std___cpp2rust_deque_iterator_int__true_,
    ) {
        let this = this.as_pointer();
        let first: Value<std___cpp2rust_deque_iterator_int__true_> = Rc::new(RefCell::new(first));
        let last: Value<std___cpp2rust_deque_iterator_int__true_> = Rc::new(RefCell::new(last));
        let mut assigned: usize = 0_usize;
        'loop_: while (assigned < this.with(|__s| __s.size_))
            && (!({
                operator_eq_37(
                    LvalueRef::bind(first.as_pointer()),
                    LvalueRef::bind(last.as_pointer()),
                )
            }))
        {
            let __rhs = (({
                std___cpp2rust_deque_iterator_int__true_::operator_deref(LvalueRef::bind(
                    first.as_pointer(),
                ))
            })
            .const_cast()
            .read());
            ({
                std_deque_int__std_allocator_int__::operator_index_37(
                    LvalueRef::bind((this).clone()),
                    assigned,
                )
            })
            .as_pointer()
            .write(__rhs);
            assigned.prefix_inc();
            std___cpp2rust_deque_iterator_int__true_::operator_inc_7(LvalueRef::bind(
                first.as_pointer(),
            ));
        }
        'loop_: while (this.with(|__s| __s.size_) > assigned) {
            ({ std_deque_int__std_allocator_int__::pop_back(LvalueRef::bind(this.clone())) });
        }
        ({
            std_deque_int__std_allocator_int__::__append_70_class_std___cpp2rust_deque_iterator_int__true_ ( LvalueRef::bind(this.clone()) , { ((*first.borrow()) ).clone()  } , { ((*last.borrow()) ).clone()  } , )
        });
    }
    fn __new_63_const_int_ref(this: LvalueRef<Self>, args: LvalueRef<Const<i32>>) -> Ptr<i32> {
        let this = this.as_pointer();
        let args = args.const_cast();
        return ({
            __cpp2rust_new_element_6(
                LvalueRef::bind(field_ptr!(this, allocator_)),
                LvalueRef::bind((args).clone()),
            )
        });
    }
    fn __new_63_int(this: LvalueRef<Self>, args: RvalueRef<i32>) -> Ptr<i32> {
        let this = this.as_pointer();
        let args = args.as_pointer();
        return ({
            __cpp2rust_new_element_8(
                LvalueRef::bind(field_ptr!(this, allocator_)),
                RvalueRef::bind((args).clone()),
            )
        });
    }
    fn __append_70_const_int_ptr(this: LvalueRef<Self>, mut first: Ptr<i32>, mut last: Ptr<i32>) {
        let this = this.as_pointer();
        'loop_: while ({ (first).clone() } != { (last).clone() }) {
            ({
                std_deque_int__std_allocator_int__::push_back_45(
                    LvalueRef::bind(this.clone()),
                    LvalueRef::bind((first).clone()),
                )
            });
            first.prefix_inc();
        }
    }
    fn __append_70_class_std___cpp2rust_deque_iterator_int__true_(
        this: LvalueRef<Self>,
        first: std___cpp2rust_deque_iterator_int__true_,
        last: std___cpp2rust_deque_iterator_int__true_,
    ) {
        let this = this.as_pointer();
        let first: Value<std___cpp2rust_deque_iterator_int__true_> = Rc::new(RefCell::new(first));
        let last: Value<std___cpp2rust_deque_iterator_int__true_> = Rc::new(RefCell::new(last));
        'loop_: while !({
            operator_eq_37(
                LvalueRef::bind(first.as_pointer()),
                LvalueRef::bind(last.as_pointer()),
            )
        }) {
            ({
                std_deque_int__std_allocator_int__::push_back_45(
                    LvalueRef::bind(this.clone()),
                    LvalueRef::bind(
                        ({
                            std___cpp2rust_deque_iterator_int__true_::operator_deref(
                                LvalueRef::bind(first.as_pointer()),
                            )
                        })
                        .const_cast(),
                    ),
                )
            });
            std___cpp2rust_deque_iterator_int__true_::operator_inc_7(LvalueRef::bind(
                first.as_pointer(),
            ));
        }
    }
}
impl Destructible for std_deque_int__std_allocator_int__ {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        ({ std_deque_int__std_allocator_int__::clear(LvalueRef::bind(this.clone())) });
        this.with(|__s| __s.slots_.clone()).delete();
        Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, allocator_)));
    }
}
impl CopyAssignable for std_deque_int__std_allocator_int__ {
    fn copy_assign(
        this: LvalueRef<Self>,
        other: LvalueRef<Const<std_deque_int__std_allocator_int__>>,
    ) -> LvalueRef<std_deque_int__std_allocator_int__> {
        let this = this.as_pointer();
        let other = other.const_cast();
        if (this != (other)) {
            if ({
                __cpp2rust_replaces_allocator_25(
                    LvalueRef::bind(field_ptr!(this, allocator_)),
                    LvalueRef::bind(field_ptr!(other, allocator_)),
                )
            }) {
                ({ std_deque_int__std_allocator_int__::clear(LvalueRef::bind(this.clone())) });
            }
            ({
                __cpp2rust_copy_allocator_27(
                    LvalueRef::bind(field_ptr!(this, allocator_)),
                    LvalueRef::bind(field_ptr!(other, allocator_)),
                )
            });
            ({
                std_deque_int__std_allocator_int__::assign_15_class_std___cpp2rust_deque_iterator_int__true__0 ( LvalueRef::bind(this.clone()) , ( { std_deque_int__std_allocator_int__::begin_20 ( LvalueRef::bind((other ).clone()) , ) } ) , ( { std_deque_int__std_allocator_int__::end_23 ( LvalueRef::bind((other ).clone()) , ) } ) , )
            });
        }
        return LvalueRef::bind((this).clone());
    }
}
impl MoveAssignable for std_deque_int__std_allocator_int__ {
    fn move_assign(
        this: LvalueRef<Self>,
        other: RvalueRef<std_deque_int__std_allocator_int__>,
    ) -> LvalueRef<std_deque_int__std_allocator_int__> {
        let this = this.as_pointer();
        let other = other.as_pointer();
        if (this != (other)) {
            ({ std_deque_int__std_allocator_int__::clear(LvalueRef::bind(this.clone())) });
            if ({
                __cpp2rust_takes_memory_19(
                    LvalueRef::bind(field_ptr!(this, allocator_)),
                    LvalueRef::bind(field_ptr!(other, allocator_)),
                )
            }) {
                ({
                    __cpp2rust_move_allocator_22(
                        LvalueRef::bind(field_ptr!(this, allocator_)),
                        LvalueRef::bind(field_ptr!(other, allocator_)),
                    )
                });
                ({
                    std_deque_int__std_allocator_int__::__swap(
                        LvalueRef::bind(this.clone()),
                        LvalueRef::bind((other).clone()),
                    )
                });
            } else {
                ({
                    std_deque_int__std_allocator_int__::__take(
                        LvalueRef::bind(this.clone()),
                        LvalueRef::bind((other).clone()),
                    )
                });
            }
        }
        return LvalueRef::bind((this).clone());
    }
}
#[derive(TypeTraits)]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(CppRecord)]
#[byte_size(40)]
pub struct std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____
{
    #[offset(0)]
    #[byte_size(8)]
    slots_: Ptr<Ptr<Vec<i8>>>,
    #[offset(8)]
    capacity_: usize,
    #[offset(16)]
    first_: usize,
    #[offset(24)]
    size_: usize,
    #[offset(32)]
    #[byte_size(1)]
    allocator_: CxxAllocator<Vec<i8>>,
}
impl std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ { pub  fn constructor_1(this: Ptr<Self>, ) { field!(this, slots_).write(Ptr::<Ptr< Vec<i8> >>::null() ); field!(this, capacity_).write(0_usize ); field!(this, first_).write(0_usize ); field!(this, size_).write(0_usize ); field!(this, allocator_).write(CxxAllocator::zero_init() ); let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, allocator_)));
 } }); } pub  fn constructor_6(this: Ptr<Self>, values: ParameterObject<CxxInitializerList<Vec<i8>> >, allocator: LvalueRef<Const<CxxAllocator<Vec<i8>> >>, ) { let values = values.as_pointer(); let allocator = allocator.const_cast(); field!(this, slots_).write(Ptr::<Ptr< Vec<i8> >>::null() ); field!(this, capacity_).write(0_usize ); field!(this, first_).write(0_usize ); field!(this, size_).write(0_usize ); field!(this, allocator_).write(Default::default() ); let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, allocator_)));
 } }); ( { std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::__append_70_const_class_std_basic_string_char__ptr ( LvalueRef::bind(this.clone()) , ({ ((*values.upgrade().deref()) ).begin() }) , ({ ((*values.upgrade().deref()) ).end() }) , ) } ) ;
} pub  fn constructor_7(this: Ptr<Self>, other: LvalueRef<Const<std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ >>, ) { let other = other.const_cast(); field!(this, slots_).write(Ptr::<Ptr< Vec<i8> >>::null() ); field!(this, capacity_).write(0_usize ); field!(this, first_).write(0_usize ); field!(this, size_).write(0_usize ); ( { __cpp2rust_copied_14 ( field_ptr!(this, allocator_) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) } ) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, allocator_)));
 } }); ( { std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::__append_70_class_std___cpp2rust_deque_iterator_class_std_basic_string_char___true_ ( LvalueRef::bind(this.clone()) , ( { std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::begin_20 ( LvalueRef::bind((other ).clone()) , ) } ) , ( { std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::end_23 ( LvalueRef::bind((other ).clone()) , ) } ) , ) } ) ;
} pub  fn constructor_9(this: Ptr<Self>, other: RvalueRef<std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ >, ) { let other = other.as_pointer(); field!(this, slots_).write(other.with(|__s| __s . slots_ .clone()) ); field!(this, capacity_).write(other.with(|__s| __s . capacity_ ) ); field!(this, first_).write(other.with(|__s| __s . first_ ) ); field!(this, size_).write(other.with(|__s| __s . size_ ) ); field!(this, allocator_).write(Default::default() ); let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, allocator_)));
 } }); field!(other, slots_) .write( Ptr::<Ptr< Vec<i8> >>::null() ) ;
field!(other, capacity_) .write( 0_usize ) ;
field!(other, first_) .write( 0_usize ) ;
field!(other, size_) .write( 0_usize ) ;
} pub fn begin_19 ( this: LvalueRef<Self> , ) -> std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_ { let _noexcept = ::libcc2rs::NoExcept::new(); let this = this.as_pointer(); return ( { std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::__iterator ( LvalueRef::bind(this.clone()) , 0_usize , ) } ) ;
} pub fn begin_20 ( this: LvalueRef<Const<Self>> , ) -> std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ { let _noexcept = ::libcc2rs::NoExcept::new(); let this = this.const_cast(); return ( { std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::__const_iterator ( LvalueRef::bind(this.clone()) , 0_usize , ) } ) ;
} pub fn cbegin ( this: LvalueRef<Const<Self>> , ) -> std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ { let _noexcept = ::libcc2rs::NoExcept::new(); let this = this.const_cast(); return ( { std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::__const_iterator ( LvalueRef::bind(this.clone()) , 0_usize , ) } ) ;
} pub fn end_22 ( this: LvalueRef<Self> , ) -> std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_ { let _noexcept = ::libcc2rs::NoExcept::new(); let this = this.as_pointer(); return ( { std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::__iterator ( LvalueRef::bind(this.clone()) , this .with(|__s| __s . size_ ) , ) } ) ;
} pub fn end_23 ( this: LvalueRef<Const<Self>> , ) -> std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ { let _noexcept = ::libcc2rs::NoExcept::new(); let this = this.const_cast(); return ( { std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::__const_iterator ( LvalueRef::bind(this.clone()) , this .with(|__s| __s . size_ ) , ) } ) ;
} pub fn cend ( this: LvalueRef<Const<Self>> , ) -> std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ { let _noexcept = ::libcc2rs::NoExcept::new(); let this = this.const_cast(); return ( { std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::__const_iterator ( LvalueRef::bind(this.clone()) , this .with(|__s| __s . size_ ) , ) } ) ;
} pub fn size ( this: LvalueRef<Const<Self>> , ) -> usize { let this = this.const_cast(); return this .with(|__s| __s . size_ ) ;
} pub fn operator_index_37 ( this: LvalueRef<Self> , mut i : usize , ) -> LvalueRef<Vec<i8> > { let this = this.as_pointer(); return LvalueRef ::bind ( ( elem!(this .with(|__s| __s . slots_ .clone()) , ( ( ( this .with(|__s| __s . first_ ) ) . wrapping_add ( i ) ) & ( ( this .with(|__s| __s . capacity_ ) ) . wrapping_sub ( 1_usize ) ) ) ) .read() ) ) ;
} pub fn operator_index_38 ( this: LvalueRef<Const<Self>> , mut i : usize , ) -> LvalueRef<Const<Vec<i8> >> { let this = this.const_cast(); return LvalueRef ::bind ( ( elem!(this .with(|__s| __s . slots_ .clone()) , ( ( ( this .with(|__s| __s . first_ ) ) . wrapping_add ( i ) ) & ( ( this .with(|__s| __s . capacity_ ) ) . wrapping_sub ( 1_usize ) ) ) ) .read() ) ) ;
} pub fn back_44 ( this: LvalueRef<Const<Self>> , ) -> LvalueRef<Const<Vec<i8> >> { let this = this.const_cast(); return LvalueRef ::bind ( (( { std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ :: operator_index_38 ( LvalueRef::bind((( this ) ).clone()) , ( this .with(|__s| __s . size_ ) ) . wrapping_sub ( 1_usize ) , ) } ) ).const_cast() ) ;
} pub fn push_back_45 ( this: LvalueRef<Self> , value: LvalueRef<Const<Vec<i8> >>, ) { let this = this.as_pointer(); let value = value.const_cast(); ( { std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::__link_back ( LvalueRef::bind(this.clone()) , ( { std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::__new_63_const_class_std_basic_string_char__ref ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (value ).clone() ) , ) } ) , ) } ) ;
} pub fn push_back_46 ( this: LvalueRef<Self> , value: RvalueRef<Vec<i8> >, ) { let this = this.as_pointer(); let value = value.as_pointer(); ( { std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::__link_back ( LvalueRef::bind(this.clone()) , ( { std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::__new_63_class_std_basic_string_char_ ( LvalueRef::bind(this.clone()) , RvalueRef ::bind ( (value ).clone() ) , ) } ) , ) } ) ;
} pub fn pop_back ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); field!(this , size_) .with_mut(|__v| { __v. prefix_dec (); }) ;
( { std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::__delete ( LvalueRef::bind(this.clone()) , ( elem!(this .with(|__s| __s . slots_ .clone()) , ( ( ( this .with(|__s| __s . first_ ) ) . wrapping_add ( this .with(|__s| __s . size_ ) ) ) & ( ( this .with(|__s| __s . capacity_ ) ) . wrapping_sub ( 1_usize ) ) ) ) .read() ) , ) } ) ;
} pub fn pop_front ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); ( { std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::__delete ( LvalueRef::bind(this.clone()) , ( elem!(this .with(|__s| __s . slots_ .clone()) , ( this .with(|__s| __s . first_ ) & ( ( this .with(|__s| __s . capacity_ ) ) . wrapping_sub ( 1_usize ) ) ) ) .read() ) , ) } ) ;
field!(this , first_) .with_mut(|__v| { __v. prefix_inc (); }) ;
field!(this , size_) .with_mut(|__v| { __v. prefix_dec (); }) ;
} pub fn insert_55 ( this: LvalueRef<Self> , mut position : std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ , value: RvalueRef<Vec<i8> >, ) -> std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_ { let this = this.as_pointer(); let value = value.as_pointer(); let mut index : usize = ( { std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::__index ( LvalueRef::bind(this.clone()) , (position ).clone() , ) } ) ;
;
;
( { std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::__link ( LvalueRef::bind(this.clone()) , index , ( { std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::__new_63_class_std_basic_string_char_ ( LvalueRef::bind(this.clone()) , RvalueRef ::bind ( (value ).clone() ) , ) } ) , ) } ) ;
return ( { std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::__iterator ( LvalueRef::bind(this.clone()) , index , ) } ) ;
} pub fn clear ( this: LvalueRef<Self> , ) { let _noexcept = ::libcc2rs::NoExcept::new(); let this = this.as_pointer(); 'loop_: while ( this .with(|__s| __s . size_ ) > 0_usize ) { ( { std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::pop_front ( LvalueRef::bind(this.clone()) , ) } ) ;
} } fn __delete ( this: LvalueRef<Self> , mut value : Ptr< Vec<i8> > , ) { let this = this.as_pointer(); ( { __cpp2rust_delete_12 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , (value ).clone() , ) } ) ;
} fn __swap ( this: LvalueRef<Self> , other: LvalueRef<std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ >, ) { let this = this.as_pointer(); let other = other.as_pointer(); swap((field_ptr!(this , slots_) ).bind_lvalue(), (field_ptr!(other , slots_) ).bind_lvalue()) ;
swap(((field_ptr!(this , capacity_) ).reinterpret_cast::<u64 >()).bind_lvalue(), ((field_ptr!(other , capacity_) ).reinterpret_cast::<u64 >()).bind_lvalue()) ;
swap(((field_ptr!(this , first_) ).reinterpret_cast::<u64 >()).bind_lvalue(), ((field_ptr!(other , first_) ).reinterpret_cast::<u64 >()).bind_lvalue()) ;
swap(((field_ptr!(this , size_) ).reinterpret_cast::<u64 >()).bind_lvalue(), ((field_ptr!(other , size_) ).reinterpret_cast::<u64 >()).bind_lvalue()) ;
} fn __take ( this: LvalueRef<Self> , other: LvalueRef<std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ >, ) { let this = this.as_pointer(); let other = other.as_pointer(); if ( { __cpp2rust_same_allocator_17 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) } ) { ( { std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::__swap ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) } ) ;
} else { { let position : Value<std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_ > = Rc::new(RefCell::new(( { std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::begin_19 ( LvalueRef::bind((other ).clone()) , ) } ) )) ;
;
;
'loop_: while { temporary!(__tmp_9: Value<std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));! ( ( { temporary!(__tmp_9 = Rc::new(RefCell::new(( { std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::end_22 ( LvalueRef::bind((other ).clone()) , ) } ) ))); operator_eq_39 ( LvalueRef ::bind ( position .as_pointer() ) , LvalueRef ::bind ( __tmp_9.as_pointer() ) , ) } ) ) } { 'for_body: { ( { std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::push_back_46 ( LvalueRef::bind(this.clone()) , RvalueRef ::bind ( (( { std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_ :: operator_deref ( LvalueRef::bind(position .as_pointer() ) , ) } ) ).as_pointer() ) , ) } ) ;
} std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_ :: operator_inc_7 ( LvalueRef::bind(position .as_pointer() ) , ) ;
} } ( { std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::clear ( LvalueRef::bind((other ).clone()) , ) } ) ;
} } fn __iterator ( this: LvalueRef<Const<Self>> , mut index : usize , ) -> std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_ { let this = this.const_cast(); return { let __v: Value<std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_::constructor_2(__v.as_pointer(), this .with(|__s| __s . slots_ .clone()) , ( this .with(|__s| __s . capacity_ ) ) . wrapping_sub ( 1_usize ) , ( this .with(|__s| __s . first_ ) ) . wrapping_add ( index ) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} fn __const_iterator ( this: LvalueRef<Const<Self>> , mut index : usize , ) -> std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ { let this = this.const_cast(); return { let __v: Value<std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_::constructor_2(__v.as_pointer(), this .with(|__s| __s . slots_ .clone()) , ( this .with(|__s| __s . capacity_ ) ) . wrapping_sub ( 1_usize ) , ( this .with(|__s| __s . first_ ) ) . wrapping_add ( index ) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} fn __index ( this: LvalueRef<Const<Self>> , mut position : std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ , ) -> usize { let this = this.const_cast(); return ( position . __position_ ) . wrapping_sub ( this .with(|__s| __s . first_ ) ) ;
} fn __reserve_one ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); if ( this .with(|__s| __s . size_ ) < this .with(|__s| __s . capacity_ ) ) { ;
return ;
;
} let mut capacity : usize = if ( this .with(|__s| __s . capacity_ ) == 0_usize ) { 8_usize } else { ( this .with(|__s| __s . capacity_ ) ) . wrapping_mul ( 2_usize ) } ;
;
;
let mut slots : Ptr< Ptr< Vec<i8> > > = Ptr::alloc_array((0..capacity ).map(|_| Ptr::<Vec<i8>>::null()).collect::<Box<[Ptr< Vec<i8> > ]>>()) ;
;
;
{ let mut i : usize = 0_usize ;
;
;
'loop_: while ( i < this .with(|__s| __s . size_ ) ) { 'for_body: { elem!(slots , i ) .write( ( elem!(this .with(|__s| __s . slots_ .clone()) , ( ( ( this .with(|__s| __s . first_ ) ) . wrapping_add ( i ) ) & ( ( this .with(|__s| __s . capacity_ ) ) . wrapping_sub ( 1_usize ) ) ) ) .read() ) ) ;
} i . prefix_inc () ;
} } this .with(|__s| __s . slots_ .clone()) .delete() ;
field!(this , slots_) .write( (slots ).clone() ) ;
field!(this , capacity_) .write( capacity ) ;
field!(this , first_) .write( 0_usize ) ;
} fn __link_back ( this: LvalueRef<Self> , mut value : Ptr< Vec<i8> > , ) { let this = this.as_pointer(); ( { std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::__reserve_one ( LvalueRef::bind(this.clone()) , ) } ) ;
elem!(this .with(|__s| __s . slots_ .clone()) , ( ( ( this .with(|__s| __s . first_ ) ) . wrapping_add ( this .with(|__s| __s . size_ ) ) ) & ( ( this .with(|__s| __s . capacity_ ) ) . wrapping_sub ( 1_usize ) ) ) ) .write( (value ).clone() ) ;
field!(this , size_) .with_mut(|__v| { __v. prefix_inc (); }) ;
} fn __link ( this: LvalueRef<Self> , mut index : usize , mut value : Ptr< Vec<i8> > , ) { let this = this.as_pointer(); ( { std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::__link_back ( LvalueRef::bind(this.clone()) , (value ).clone() , ) } ) ;
( { std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::__rotate ( LvalueRef::bind(this.clone()) , index , ( this .with(|__s| __s . size_ ) ) . wrapping_sub ( 1_usize ) , ) } ) ;
} fn __rotate ( this: LvalueRef<Self> , mut first : usize , mut middle : usize , ) { let this = this.as_pointer(); if ( ( first == middle ) ) || ( ( middle == this .with(|__s| __s . size_ ) ) ) { ;
return ;
;
} ( { std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::__reverse ( LvalueRef::bind(this.clone()) , first , middle , ) } ) ;
( { std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::__reverse ( LvalueRef::bind(this.clone()) , middle , this .with(|__s| __s . size_ ) , ) } ) ;
( { std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::__reverse ( LvalueRef::bind(this.clone()) , first , this .with(|__s| __s . size_ ) , ) } ) ;
} fn __reverse ( this: LvalueRef<Self> , mut first : usize , mut last : usize , ) { let this = this.as_pointer(); 'loop_: while ( ( first ) . wrapping_add ( 1_usize ) < last ) { last . prefix_dec () ;
swap((this .with(|__s| __s . slots_ .clone()) . offset ( ( ( ( ( this .with(|__s| __s . first_ ) ) . wrapping_add ( first ) ) & ( ( this .with(|__s| __s . capacity_ ) ) . wrapping_sub ( 1_usize ) ) ) ) as isize ) ).bind_lvalue(), (this .with(|__s| __s . slots_ .clone()) . offset ( ( ( ( ( this .with(|__s| __s . first_ ) ) . wrapping_add ( last ) ) & ( ( this .with(|__s| __s . capacity_ ) ) . wrapping_sub ( 1_usize ) ) ) ) as isize ) ).bind_lvalue()) ;
first . prefix_inc () ;
} } pub fn assign_15_class_std___cpp2rust_deque_iterator_class_std_basic_string_char___true__0 ( this: LvalueRef<Self> , first : std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ , last : std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ , ) { let this = this.as_pointer(); let first : Value<std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ >  = Rc::new(RefCell::new(first)) ;
let last : Value<std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ >  = Rc::new(RefCell::new(last)) ;
let mut assigned : usize = 0_usize ;
;
;
'loop_: while ( ( assigned < this .with(|__s| __s . size_ ) ) ) && ( ! ( ( { operator_eq_40 ( LvalueRef ::bind ( first .as_pointer() ) , LvalueRef ::bind ( last .as_pointer() ) , ) } ) ) ) { match ((( { std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ :: operator_index_37 ( LvalueRef::bind((( this ) ).clone()) , assigned , ) } ) ).as_pointer() , (( { std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ :: operator_deref ( LvalueRef::bind(first .as_pointer() ) , ) } ) ).const_cast() ,) { (__tmp_10, __tmp_11,) => { {__tmp_10 .write( ({ ((*__tmp_11.upgrade().deref()) ).clone() }) ) ;
} } } ;
assigned . prefix_inc () ;
std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ :: operator_inc_7 ( LvalueRef::bind(first .as_pointer() ) , ) ;
} 'loop_: while ( this .with(|__s| __s . size_ ) > assigned ) { ( { std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::pop_back ( LvalueRef::bind(this.clone()) , ) } ) ;
} ( { std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::__append_70_class_std___cpp2rust_deque_iterator_class_std_basic_string_char___true_ ( LvalueRef::bind(this.clone()) , { ((*first.borrow()) ).clone()  } , { ((*last.borrow()) ).clone()  } , ) } ) ;
} fn __new_63_const_class_std_basic_string_char__ref ( this: LvalueRef<Self> , args: LvalueRef<Const<Vec<i8> >>, ) -> Ptr< Vec<i8> > { let this = this.as_pointer(); let args = args.const_cast(); return ( { __cpp2rust_new_element_7 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( (args ).clone() ) , ) } ) ;
} fn __new_63_class_std_basic_string_char_ ( this: LvalueRef<Self> , args: RvalueRef<Vec<i8> >, ) -> Ptr< Vec<i8> > { let this = this.as_pointer(); let args = args.as_pointer(); return ( { __cpp2rust_new_element_9 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , RvalueRef ::bind ( (args ).clone() ) , ) } ) ;
} fn __append_70_const_class_std_basic_string_char__ptr ( this: LvalueRef<Self> , mut first : Ptr< Vec<i8> > , mut last : Ptr< Vec<i8> > , ) { let this = this.as_pointer(); 'loop_: while ({ (first ).clone() } != { (last ).clone() }) { ( { std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::push_back_45 ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (first ).clone() ) , ) } ) ;
first . prefix_inc () ;
} } fn __append_70_class_std___cpp2rust_deque_iterator_class_std_basic_string_char___true_ ( this: LvalueRef<Self> , first : std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ , last : std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ , ) { let this = this.as_pointer(); let first : Value<std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ >  = Rc::new(RefCell::new(first)) ;
let last : Value<std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ >  = Rc::new(RefCell::new(last)) ;
'loop_: while ! ( ( { operator_eq_40 ( LvalueRef ::bind ( first .as_pointer() ) , LvalueRef ::bind ( last .as_pointer() ) , ) } ) ) { ( { std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::push_back_45 ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (( { std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ :: operator_deref ( LvalueRef::bind(first .as_pointer() ) , ) } ) ).const_cast() ) , ) } ) ;
std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ :: operator_inc_7 ( LvalueRef::bind(first .as_pointer() ) , ) ;
} } }
impl Destructible for std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ { fn destroy ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); ( { std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::clear ( LvalueRef::bind(this.clone()) , ) } ) ;
this .with(|__s| __s . slots_ .clone()) .delete() ;
Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, allocator_)));
} }
impl CopyAssignable for std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ { fn copy_assign ( this: LvalueRef<Self> , other: LvalueRef<Const<std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ >>, ) -> LvalueRef<std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ > { let this = this.as_pointer(); let other = other.const_cast(); if ( this != ( other ) ) { if ( { __cpp2rust_replaces_allocator_26 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) } ) { ( { std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::clear ( LvalueRef::bind(this.clone()) , ) } ) ;
} ( { __cpp2rust_copy_allocator_28 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) } ) ;
( { std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::assign_15_class_std___cpp2rust_deque_iterator_class_std_basic_string_char___true__0 ( LvalueRef::bind(this.clone()) , ( { std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::begin_20 ( LvalueRef::bind((other ).clone()) , ) } ) , ( { std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::end_23 ( LvalueRef::bind((other ).clone()) , ) } ) , ) } ) ;
} return LvalueRef ::bind ( (this ).clone() ) ;
} }
impl MoveAssignable for std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ { fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ >, ) -> LvalueRef<std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ > { let this = this.as_pointer(); let other = other.as_pointer(); if ( this != ( other ) ) { ( { std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::clear ( LvalueRef::bind(this.clone()) , ) } ) ;
if ( { __cpp2rust_takes_memory_20 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) } ) { ( { __cpp2rust_move_allocator_23 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) } ) ;
( { std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::__swap ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) } ) ;
} else { ( { std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::__take ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) } ) ;
} } return LvalueRef ::bind ( (this ).clone() ) ;
} }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_from_range_t {}
impl std_basic_string_view_char__std_char_traits_char__ {
    pub fn constructor_5_1(this: Ptr<Self>, mut first: Ptr<i8>, mut last: Ptr<i8>) {
        field!(this, data_).write(if ({ (first).clone() } == { (last).clone() }) {
            Ptr::<i8>::null()
        } else {
            (first).clone()
        });
        field!(this, size_).write(((((last).clone() - (first).clone()) as i64) as usize));
    }
}
thread_local!(
    pub static npos_41: Value<usize> = Rc::new(RefCell::new((-1_i32 as usize)));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(16)]
pub struct std_basic_string_view_char__std_char_traits_char__ {
    #[offset(0)]
    #[byte_size(8)]
    data_: Ptr<i8>,
    #[offset(8)]
    size_: usize,
}
impl std_basic_string_view_char__std_char_traits_char__ {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn constructor_3(this: Ptr<Self>, mut chars: Ptr<i8>, mut n: usize) {
        field!(this, data_).write((chars).clone());
        field!(this, size_).write(n);
    }
    pub fn constructor_4(this: Ptr<Self>, mut chars: Ptr<i8>) {
        field!(this, data_).write((chars).clone());
        field!(this, size_).write(
            ({ std_basic_string_view_char__std_char_traits_char__::__length((chars).clone()) }),
        );
    }
    pub fn begin(this: LvalueRef<Const<Self>>) -> Ptr<i8> {
        let this = this.const_cast();
        return this.with(|__s| __s.data_.clone());
    }
    pub fn end(this: LvalueRef<Const<Self>>) -> Ptr<i8> {
        let this = this.const_cast();
        return this
            .with(|__s| __s.data_.clone())
            .offset((this.with(|__s| __s.size_)) as isize);
    }
    pub fn size(this: LvalueRef<Const<Self>>) -> usize {
        let this = this.const_cast();
        return this.with(|__s| __s.size_);
    }
    pub fn operator_index(this: LvalueRef<Const<Self>>, mut pos: usize) -> LvalueRef<Const<i8>> {
        let this = this.const_cast();
        return LvalueRef::bind(this.with(|__s| __s.data_.clone()).offset((pos) as isize));
    }
    pub fn data(this: LvalueRef<Const<Self>>) -> Ptr<i8> {
        let this = this.const_cast();
        return this.with(|__s| __s.data_.clone());
    }
    pub fn substr(
        this: LvalueRef<Const<Self>>,
        mut pos: usize,
        mut n: usize,
    ) -> std_basic_string_view_char__std_char_traits_char__ {
        let this = this.const_cast();
        if (pos > this.with(|__s| __s.size_)) {
            ({
                throwing___throw_out_of_range_42(Ptr::<i8>::from_string_literal(
                    b"basic_string_view::substr",
                ))
            });
        }
        return {
            let __v: Value<std_basic_string_view_char__std_char_traits_char__> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std_basic_string_view_char__std_char_traits_char__::constructor_3(
                __v.as_pointer(),
                this.with(|__s| __s.data_.clone()).offset((pos) as isize),
                if (n < (this.with(|__s| __s.size_)).wrapping_sub(pos)) {
                    n
                } else {
                    (this.with(|__s| __s.size_)).wrapping_sub(pos)
                },
            );
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        };
    }
    pub fn compare_30(
        this: LvalueRef<Const<Self>>,
        mut other: std_basic_string_view_char__std_char_traits_char__,
    ) -> i32 {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.const_cast();
        {
            let mut i: usize = 0_usize;
            'loop_: while (i < this.with(|__s| __s.size_)) && (i < other.size_) {
                'for_body: {
                    if ({
                        char_traits_lt_43(
                            LvalueRef::bind(
                                this.with(|__s| __s.data_.clone()).offset((i) as isize),
                            ),
                            LvalueRef::bind(other.data_.offset((i) as isize)),
                        )
                    }) {
                        return -1_i32;
                    }
                    if ({
                        char_traits_lt_43(
                            LvalueRef::bind(other.data_.offset((i) as isize)),
                            LvalueRef::bind(
                                this.with(|__s| __s.data_.clone()).offset((i) as isize),
                            ),
                        )
                    }) {
                        return 1;
                    }
                }
                i.prefix_inc();
            }
        }
        return if (this.with(|__s| __s.size_) < other.size_) {
            -1_i32
        } else {
            if (this.with(|__s| __s.size_) > other.size_) {
                1
            } else {
                0
            }
        };
    }
    pub fn find_46(this: LvalueRef<Const<Self>>, c: i8, mut pos: usize) -> usize {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.const_cast();
        let c: Value<i8> = Rc::new(RefCell::new(c));
        'loop_: while (pos < this.with(|__s| __s.size_)) {
            'for_body: {
                if ({
                    char_traits_eq_44(
                        LvalueRef::bind(this.with(|__s| __s.data_.clone()).offset((pos) as isize)),
                        LvalueRef::bind(c.as_pointer()),
                    )
                }) {
                    return pos;
                }
            }
            pos.prefix_inc();
        }
        return (18446744073709551615 as usize);
    }
    fn __length(mut chars: Ptr<i8>) -> usize {
        let mut n: usize = 0_usize;
        'loop_: while {
            temporary!(__tmp_12: Value<i8 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            !({
                temporary!(__tmp_12 = Rc::new(RefCell::new(0_i8)));
                char_traits_eq_44(
                    LvalueRef::bind(chars.offset((n) as isize)),
                    LvalueRef::bind(__tmp_12.as_pointer()),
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
        {
            std_basic_string_view_char__std_char_traits_char__ {
                data_: Ptr::<i8>::null(),
                size_: 0_usize,
            }
        }
    }
}
pub fn operator_cmp_30(
    a: std_basic_string_view_char__std_char_traits_char__,
    mut b: std_basic_string_view_char__std_char_traits_char__,
) -> libcc2rs::StrongOrdering {
    let a: Value<std_basic_string_view_char__std_char_traits_char__> = Rc::new(RefCell::new(a));
    let mut order: i32 = ({
        std_basic_string_view_char__std_char_traits_char__::compare_30(
            LvalueRef::bind(a.as_pointer()),
            (b).clone(),
        )
    });
    return if (order < 0) {
        (*libcc2rs::strong_ordering_less().upgrade().deref())
    } else {
        if (order > 0) {
            (*libcc2rs::strong_ordering_greater().upgrade().deref())
        } else {
            (*libcc2rs::strong_ordering_equivalent().upgrade().deref())
        }
    };
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[virtual_delete]
#[memberwise(copy_assign, move_assign)]
#[byte_size(40)]
pub struct std_logic_error {
    #[offset(0)]
    #[byte_size(8)]
    pub __base: std_exception,
    #[offset(8)]
    #[byte_size(32)]
    __what: Vec<i8>,
}
impl std_logic_error {
    const __VTABLE_0: std_exception_VTable = std_exception_VTable {
        __type: TypeInfo::of::<std_logic_error>(c"St11logic_error"),
        __cast: |__this, __type| {
            let __p =
                (__this).derived_ptr::<std_logic_error>(offset_of_field!(std_logic_error, __base));
            if __type == ::std::any::TypeId::of::<()>() {
                return Some(Box::new(__p.to_any().clone()));
            }
            if __type == ::std::any::TypeId::of::<std_logic_error>() {
                return Some(Box::new(__p.clone()));
            }
            if __type == ::std::any::TypeId::of::<std_exception>() {
                return Some(Box::new(
                    (__p).map_non_null(|__p| field_ptr!(__p, __base)).clone(),
                ));
            }
            None
        },
        __delete: |__this| {
            let __p =
                (__this).derived_ptr::<std_logic_error>(offset_of_field!(std_logic_error, __base));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
            __p.delete();
        },
        __destroy: |__this| {
            let __p =
                (__this).derived_ptr::<std_logic_error>(offset_of_field!(std_logic_error, __base));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        what: |__this| {
            std_logic_error::what(LvalueRef::bind(
                (__this.const_cast())
                    .derived_ptr::<std_logic_error>(offset_of_field!(std_logic_error, __base)),
            ))
        },
    };
    pub fn what_virtual(this: LvalueRef<Const<std_logic_error>>) -> Ptr<i8> {
        std_exception::what_virtual(LvalueRef::bind(
            (this.const_cast()).map_non_null(|__p| field_ptr!(__p, __base)),
        ))
    }
}
impl Upcast<std_exception> for std_logic_error {
    fn upcast(__p: Ptr<std_logic_error>) -> Ptr<std_exception> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<std_logic_error> for std_exception {
    fn downcast(__p: Ptr<std_exception>) -> Ptr<std_logic_error> {
        (__p).map_non_null(|__p| {
            __p.derived_ptr::<std_logic_error>(offset_of_field!(std_logic_error, __base))
        })
    }
}
impl Polymorphic for std_logic_error {
    fn dynamic_cast<__D: 'static>(__p: Ptr<std_logic_error>) -> Ptr<__D> {
        if __p.is_null() {
            return Ptr::null();
        }
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__cast;
        __f(__p.clone(), ::std::any::TypeId::of::<__D>())
            .map_or(Ptr::null(), |__r| *__r.downcast::<Ptr<__D>>().unwrap())
    }
}
impl std_logic_error {
    fn delete_virtual(__p: Ptr<std_logic_error>) {
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl std_logic_error {
    fn destroy_virtual(this: LvalueRef<std_logic_error>) {
        let __p = this.as_pointer();
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl std_logic_error {
    pub fn constructor_1(this: Ptr<Self>, what: LvalueRef<Const<Vec<i8>>>) {
        let what = what.const_cast();
        std_exception::constructor_1(field_ptr!(this, __base));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
        field!(field!(this, __base), __vptr).write(VPtr::new(&std_logic_error::__VTABLE_0));
        field!(this, __what).write((*what.upgrade().deref()).clone());
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __what)));
            }
        });
    }
    pub fn constructor_2(this: Ptr<Self>, mut what: Ptr<i8>) {
        std_exception::constructor_1(field_ptr!(this, __base));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
        field!(field!(this, __base), __vptr).write(VPtr::new(&std_logic_error::__VTABLE_0));
        field!(this, __what).write({
            let mut __bytes = (what).to_c_bytes();
            __bytes.push(0);
            __bytes
        });
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __what)));
            }
        });
    }
    pub fn what(this: LvalueRef<Const<Self>>) -> Ptr<i8> {
        let this = this.const_cast();
        return (field_ref!(this, __what).decay());
    }
    pub fn constructor_4(this: Ptr<Self>, _a0: LvalueRef<Const<std_logic_error>>) {
        let _a0 = _a0.const_cast();
        std_exception::constructor_2(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
        field!(field!(this, __base), __vptr).write(VPtr::new(&std_logic_error::__VTABLE_0));
        field!(this, __what).write(((*_a0.upgrade().deref()).__what).clone());
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __what)));
            }
        });
    }
    pub fn constructor_5(this: Ptr<Self>, _a0: RvalueRef<std_logic_error>) {
        let _a0 = _a0.as_pointer();
        std_exception::constructor_2(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
        field!(field!(this, __base), __vptr).write(VPtr::new(&std_logic_error::__VTABLE_0));
        field!(this, __what)
            .write(field!(_a0, __what).with_mut(|__v: &mut Vec<i8>| __v.take_chars()));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __what)));
            }
        });
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[virtual_delete]
#[memberwise(copy_assign, move_assign)]
#[byte_size(40)]
pub struct std_length_error {
    #[offset(0)]
    #[byte_size(40)]
    pub __base: std_logic_error,
}
impl std_length_error {
    const __VTABLE_0: std_exception_VTable = std_exception_VTable {
        __type: TypeInfo::of::<std_length_error>(c"St12length_error"),
        __cast: |__this, __type| {
            let __p = (__this)
                .derived_ptr::<std_logic_error>(offset_of_field!(std_logic_error, __base))
                .derived_ptr::<std_length_error>(offset_of_field!(std_length_error, __base));
            if __type == ::std::any::TypeId::of::<()>() {
                return Some(Box::new(__p.to_any().clone()));
            }
            if __type == ::std::any::TypeId::of::<std_length_error>() {
                return Some(Box::new(__p.clone()));
            }
            if __type == ::std::any::TypeId::of::<std_logic_error>() {
                return Some(Box::new(
                    (__p).map_non_null(|__p| field_ptr!(__p, __base)).clone(),
                ));
            }
            if __type == ::std::any::TypeId::of::<std_exception>() {
                return Some(Box::new(
                    (__p)
                        .map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base))
                        .clone(),
                ));
            }
            None
        },
        __delete: |__this| {
            let __p = (__this)
                .derived_ptr::<std_logic_error>(offset_of_field!(std_logic_error, __base))
                .derived_ptr::<std_length_error>(offset_of_field!(std_length_error, __base));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
            __p.delete();
        },
        __destroy: |__this| {
            let __p = (__this)
                .derived_ptr::<std_logic_error>(offset_of_field!(std_logic_error, __base))
                .derived_ptr::<std_length_error>(offset_of_field!(std_length_error, __base));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        what: |__this| {
            std_logic_error::what(LvalueRef::bind(
                (__this.const_cast())
                    .derived_ptr::<std_logic_error>(offset_of_field!(std_logic_error, __base)),
            ))
        },
    };
}
impl Upcast<std_logic_error> for std_length_error {
    fn upcast(__p: Ptr<std_length_error>) -> Ptr<std_logic_error> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<std_length_error> for std_logic_error {
    fn downcast(__p: Ptr<std_logic_error>) -> Ptr<std_length_error> {
        (__p).map_non_null(|__p| {
            __p.derived_ptr::<std_length_error>(offset_of_field!(std_length_error, __base))
        })
    }
}
impl Upcast<std_exception> for std_length_error {
    fn upcast(__p: Ptr<std_length_error>) -> Ptr<std_exception> {
        (__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base))
    }
}
impl Downcast<std_length_error> for std_exception {
    fn downcast(__p: Ptr<std_exception>) -> Ptr<std_length_error> {
        (__p).map_non_null(|__p| {
            __p.derived_ptr::<std_logic_error>(offset_of_field!(std_logic_error, __base))
                .derived_ptr::<std_length_error>(offset_of_field!(std_length_error, __base))
        })
    }
}
impl Polymorphic for std_length_error {
    fn dynamic_cast<__D: 'static>(__p: Ptr<std_length_error>) -> Ptr<__D> {
        if __p.is_null() {
            return Ptr::null();
        }
        let __p = (__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base));
        let __f = __p.with(|__s| __s.__vptr).get().__cast;
        __f(__p.clone(), ::std::any::TypeId::of::<__D>())
            .map_or(Ptr::null(), |__r| *__r.downcast::<Ptr<__D>>().unwrap())
    }
}
impl std_length_error {
    fn delete_virtual(__p: Ptr<std_length_error>) {
        let __p = (__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base));
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl std_length_error {
    fn destroy_virtual(this: LvalueRef<std_length_error>) {
        let __p = this.as_pointer();
        let __p = (__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base));
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl std_length_error {
    pub fn constructor_1(this: Ptr<Self>, what: LvalueRef<Const<Vec<i8>>>) {
        let what = what.const_cast();
        std_logic_error::constructor_1(field_ptr!(this, __base), LvalueRef::bind((what).clone()));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
        field!(field!(field!(this, __base), __base), __vptr)
            .write(VPtr::new(&std_length_error::__VTABLE_0));
    }
    pub fn constructor_2(this: Ptr<Self>, mut what: Ptr<i8>) {
        std_logic_error::constructor_2(field_ptr!(this, __base), (what).clone());
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
        field!(field!(field!(this, __base), __base), __vptr)
            .write(VPtr::new(&std_length_error::__VTABLE_0));
    }
    pub fn constructor_4(this: Ptr<Self>, _a0: LvalueRef<Const<std_length_error>>) {
        let _a0 = _a0.const_cast();
        std_logic_error::constructor_4(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
        field!(field!(field!(this, __base), __base), __vptr)
            .write(VPtr::new(&std_length_error::__VTABLE_0));
    }
    pub fn constructor_5(this: Ptr<Self>, _a0: RvalueRef<std_length_error>) {
        let _a0 = _a0.as_pointer();
        std_logic_error::constructor_5(
            field_ptr!(this, __base),
            RvalueRef::bind(field_ptr!(_a0, __base)),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
        field!(field!(field!(this, __base), __base), __vptr)
            .write(VPtr::new(&std_length_error::__VTABLE_0));
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[virtual_delete]
#[memberwise(copy_assign, move_assign)]
#[byte_size(40)]
pub struct std_out_of_range {
    #[offset(0)]
    #[byte_size(40)]
    pub __base: std_logic_error,
}
impl std_out_of_range {
    const __VTABLE_0: std_exception_VTable = std_exception_VTable {
        __type: TypeInfo::of::<std_out_of_range>(c"St12out_of_range"),
        __cast: |__this, __type| {
            let __p = (__this)
                .derived_ptr::<std_logic_error>(offset_of_field!(std_logic_error, __base))
                .derived_ptr::<std_out_of_range>(offset_of_field!(std_out_of_range, __base));
            if __type == ::std::any::TypeId::of::<()>() {
                return Some(Box::new(__p.to_any().clone()));
            }
            if __type == ::std::any::TypeId::of::<std_out_of_range>() {
                return Some(Box::new(__p.clone()));
            }
            if __type == ::std::any::TypeId::of::<std_logic_error>() {
                return Some(Box::new(
                    (__p).map_non_null(|__p| field_ptr!(__p, __base)).clone(),
                ));
            }
            if __type == ::std::any::TypeId::of::<std_exception>() {
                return Some(Box::new(
                    (__p)
                        .map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base))
                        .clone(),
                ));
            }
            None
        },
        __delete: |__this| {
            let __p = (__this)
                .derived_ptr::<std_logic_error>(offset_of_field!(std_logic_error, __base))
                .derived_ptr::<std_out_of_range>(offset_of_field!(std_out_of_range, __base));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
            __p.delete();
        },
        __destroy: |__this| {
            let __p = (__this)
                .derived_ptr::<std_logic_error>(offset_of_field!(std_logic_error, __base))
                .derived_ptr::<std_out_of_range>(offset_of_field!(std_out_of_range, __base));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        what: |__this| {
            std_logic_error::what(LvalueRef::bind(
                (__this.const_cast())
                    .derived_ptr::<std_logic_error>(offset_of_field!(std_logic_error, __base)),
            ))
        },
    };
}
impl Upcast<std_logic_error> for std_out_of_range {
    fn upcast(__p: Ptr<std_out_of_range>) -> Ptr<std_logic_error> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<std_out_of_range> for std_logic_error {
    fn downcast(__p: Ptr<std_logic_error>) -> Ptr<std_out_of_range> {
        (__p).map_non_null(|__p| {
            __p.derived_ptr::<std_out_of_range>(offset_of_field!(std_out_of_range, __base))
        })
    }
}
impl Upcast<std_exception> for std_out_of_range {
    fn upcast(__p: Ptr<std_out_of_range>) -> Ptr<std_exception> {
        (__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base))
    }
}
impl Downcast<std_out_of_range> for std_exception {
    fn downcast(__p: Ptr<std_exception>) -> Ptr<std_out_of_range> {
        (__p).map_non_null(|__p| {
            __p.derived_ptr::<std_logic_error>(offset_of_field!(std_logic_error, __base))
                .derived_ptr::<std_out_of_range>(offset_of_field!(std_out_of_range, __base))
        })
    }
}
impl Polymorphic for std_out_of_range {
    fn dynamic_cast<__D: 'static>(__p: Ptr<std_out_of_range>) -> Ptr<__D> {
        if __p.is_null() {
            return Ptr::null();
        }
        let __p = (__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base));
        let __f = __p.with(|__s| __s.__vptr).get().__cast;
        __f(__p.clone(), ::std::any::TypeId::of::<__D>())
            .map_or(Ptr::null(), |__r| *__r.downcast::<Ptr<__D>>().unwrap())
    }
}
impl std_out_of_range {
    fn delete_virtual(__p: Ptr<std_out_of_range>) {
        let __p = (__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base));
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl std_out_of_range {
    fn destroy_virtual(this: LvalueRef<std_out_of_range>) {
        let __p = this.as_pointer();
        let __p = (__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base));
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl std_out_of_range {
    pub fn constructor_1(this: Ptr<Self>, what: LvalueRef<Const<Vec<i8>>>) {
        let what = what.const_cast();
        std_logic_error::constructor_1(field_ptr!(this, __base), LvalueRef::bind((what).clone()));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
        field!(field!(field!(this, __base), __base), __vptr)
            .write(VPtr::new(&std_out_of_range::__VTABLE_0));
    }
    pub fn constructor_2(this: Ptr<Self>, mut what: Ptr<i8>) {
        std_logic_error::constructor_2(field_ptr!(this, __base), (what).clone());
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
        field!(field!(field!(this, __base), __base), __vptr)
            .write(VPtr::new(&std_out_of_range::__VTABLE_0));
    }
    pub fn constructor_4(this: Ptr<Self>, _a0: LvalueRef<Const<std_out_of_range>>) {
        let _a0 = _a0.const_cast();
        std_logic_error::constructor_4(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
        field!(field!(field!(this, __base), __base), __vptr)
            .write(VPtr::new(&std_out_of_range::__VTABLE_0));
    }
    pub fn constructor_5(this: Ptr<Self>, _a0: RvalueRef<std_out_of_range>) {
        let _a0 = _a0.as_pointer();
        std_logic_error::constructor_5(
            field_ptr!(this, __base),
            RvalueRef::bind(field_ptr!(_a0, __base)),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
        field!(field!(field!(this, __base), __base), __vptr)
            .write(VPtr::new(&std_out_of_range::__VTABLE_0));
    }
}
thread_local!(
    pub static empty_45: Value<std_ranges_empty_view_std_tuple___> =
        Rc::new(RefCell::new(<std_ranges_empty_view_std_tuple___>::default()));
);
thread_local!(
    pub static elements_46: Value<std_ranges_views__Elements_0_> =
        Rc::new(RefCell::new(<std_ranges_views__Elements_0_>::default()));
);
thread_local!(
    pub static elements_47: Value<std_ranges_views__Elements_1_> =
        Rc::new(RefCell::new(<std_ranges_views__Elements_1_>::default()));
);
thread_local!(
    pub static adjacent_48: Value<std_ranges_views__Adjacent_2_> =
        Rc::new(RefCell::new(<std_ranges_views__Adjacent_2_>::default()));
);
thread_local!(
    pub static adjacent_transform_49: Value<std_ranges_views__AdjacentTransform_2_> = Rc::new(
        RefCell::new(<std_ranges_views__AdjacentTransform_2_>::default()),
    );
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_sorted_unique_t {}
thread_local!(
    pub static sorted_unique_50: Value<std_sorted_unique_t> =
        Rc::new(RefCell::new(<std_sorted_unique_t>::default()));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_sorted_equivalent_t {}
pub fn __cpp2rust_flat_bound_51(
    keys: LvalueRef<Const<CxxVector<Vec<i8>>>>,
    key: LvalueRef<Const<Vec<i8>>>,
    compare: LvalueRef<
        Const<std_less_std_basic_string_char__std_char_traits_char___std_allocator_char___>,
    >,
) -> usize {
    let keys = keys.const_cast();
    let key = key.const_cast();
    let compare = compare.const_cast();
    let mut first: usize = 0_usize;
    let mut count: usize = (*keys.upgrade().deref()).size();
    'loop_: while (count > 0_usize) {
        let mut half: usize = (count).wrapping_div(2_usize);
        let mut before: bool = false;
        {
            before = ({
                std_less_std_basic_string_char__std_char_traits_char___std_allocator_char___ :: operator_call ( LvalueRef::bind((compare ).clone()) , LvalueRef ::bind ( ({ ((*keys.upgrade().deref()) ).element((( first ) . wrapping_add ( half ) )) }) ) , LvalueRef ::bind ( (key ).clone() ) , )
            });
        }
        if before {
            first = { (first).wrapping_add((half).wrapping_add(1_usize)) };
            count = { (count).wrapping_sub((half).wrapping_add(1_usize)) };
        } else {
            count = half;
        }
    }
    return first;
}
pub fn __cpp2rust_flat_bound_52(
    keys: LvalueRef<Const<CxxVector<Vec<i8>>>>,
    key: LvalueRef<Const<Vec<i8>>>,
    compare: LvalueRef<
        Const<std_less_std_basic_string_char__std_char_traits_char___std_allocator_char___>,
    >,
) -> usize {
    let keys = keys.const_cast();
    let key = key.const_cast();
    let compare = compare.const_cast();
    let mut first: usize = 0_usize;
    let mut count: usize = (*keys.upgrade().deref()).size();
    'loop_: while (count > 0_usize) {
        let mut half: usize = (count).wrapping_div(2_usize);
        let mut before: bool = false;
        {
            before = !({
                std_less_std_basic_string_char__std_char_traits_char___std_allocator_char___ :: operator_call ( LvalueRef::bind((compare ).clone()) , LvalueRef ::bind ( (key ).clone() ) , LvalueRef ::bind ( ({ ((*keys.upgrade().deref()) ).element((( first ) . wrapping_add ( half ) )) }) ) , )
            });
        }
        if before {
            first = { (first).wrapping_add((half).wrapping_add(1_usize)) };
            count = { (count).wrapping_sub((half).wrapping_add(1_usize)) };
        } else {
            count = half;
        }
    }
    return first;
}
pub fn __cpp2rust_flat_bound_53(
    keys: LvalueRef<Const<CxxVector<i32>>>,
    key: LvalueRef<Const<i32>>,
    compare: LvalueRef<Const<std_greater_int_>>,
) -> usize {
    let keys = keys.const_cast();
    let key = key.const_cast();
    let compare = compare.const_cast();
    let mut first: usize = 0_usize;
    let mut count: usize = (*keys.upgrade().deref()).size();
    'loop_: while (count > 0_usize) {
        let mut half: usize = (count).wrapping_div(2_usize);
        let mut before: bool = false;
        {
            before = !({
                std_greater_int_::operator_call(
                    LvalueRef::bind((compare).clone()),
                    LvalueRef::bind((key).clone()),
                    LvalueRef::bind(
                        ({ (*keys.upgrade().deref()).element(((first).wrapping_add(half))) }),
                    ),
                )
            });
        }
        if before {
            first = { (first).wrapping_add((half).wrapping_add(1_usize)) };
            count = { (count).wrapping_sub((half).wrapping_add(1_usize)) };
        } else {
            count = half;
        }
    }
    return first;
}
pub fn __cpp2rust_flat_bound_54(
    keys: LvalueRef<Const<CxxVector<i32>>>,
    key: LvalueRef<Const<i32>>,
    compare: LvalueRef<Const<std_greater_int_>>,
) -> usize {
    let keys = keys.const_cast();
    let key = key.const_cast();
    let compare = compare.const_cast();
    let mut first: usize = 0_usize;
    let mut count: usize = (*keys.upgrade().deref()).size();
    'loop_: while (count > 0_usize) {
        let mut half: usize = (count).wrapping_div(2_usize);
        let mut before: bool = false;
        {
            before = ({
                std_greater_int_::operator_call(
                    LvalueRef::bind((compare).clone()),
                    LvalueRef::bind(
                        ({ (*keys.upgrade().deref()).element(((first).wrapping_add(half))) }),
                    ),
                    LvalueRef::bind((key).clone()),
                )
            });
        }
        if before {
            first = { (first).wrapping_add((half).wrapping_add(1_usize)) };
            count = { (count).wrapping_sub((half).wrapping_add(1_usize)) };
        } else {
            count = half;
        }
    }
    return first;
}
pub fn __cpp2rust_flat_bound_55(
    keys: LvalueRef<Const<CxxVector<i32>>>,
    key: LvalueRef<Const<i32>>,
    compare: LvalueRef<Const<std_less_int_>>,
) -> usize {
    let keys = keys.const_cast();
    let key = key.const_cast();
    let compare = compare.const_cast();
    let mut first: usize = 0_usize;
    let mut count: usize = (*keys.upgrade().deref()).size();
    'loop_: while (count > 0_usize) {
        let mut half: usize = (count).wrapping_div(2_usize);
        let mut before: bool = false;
        {
            before = ({
                std_less_int_::operator_call(
                    LvalueRef::bind((compare).clone()),
                    LvalueRef::bind(
                        ({ (*keys.upgrade().deref()).element(((first).wrapping_add(half))) }),
                    ),
                    LvalueRef::bind((key).clone()),
                )
            });
        }
        if before {
            first = { (first).wrapping_add((half).wrapping_add(1_usize)) };
            count = { (count).wrapping_sub((half).wrapping_add(1_usize)) };
        } else {
            count = half;
        }
    }
    return first;
}
pub fn __cpp2rust_flat_bound_56(
    keys: LvalueRef<Const<CxxVector<i32>>>,
    key: LvalueRef<Const<i32>>,
    compare: LvalueRef<Const<std_less_int_>>,
) -> usize {
    let keys = keys.const_cast();
    let key = key.const_cast();
    let compare = compare.const_cast();
    let mut first: usize = 0_usize;
    let mut count: usize = (*keys.upgrade().deref()).size();
    'loop_: while (count > 0_usize) {
        let mut half: usize = (count).wrapping_div(2_usize);
        let mut before: bool = false;
        {
            before = !({
                std_less_int_::operator_call(
                    LvalueRef::bind((compare).clone()),
                    LvalueRef::bind((key).clone()),
                    LvalueRef::bind(
                        ({ (*keys.upgrade().deref()).element(((first).wrapping_add(half))) }),
                    ),
                )
            });
        }
        if before {
            first = { (first).wrapping_add((half).wrapping_add(1_usize)) };
            count = { (count).wrapping_sub((half).wrapping_add(1_usize)) };
        } else {
            count = half;
        }
    }
    return first;
}
pub fn __cpp2rust_flat_bound_57(
    keys: LvalueRef<Const<CxxVector<Vec<i8>>>>,
    key: LvalueRef<Const<Vec<i8>>>,
    compare: LvalueRef<Const<std_less_void_>>,
) -> usize {
    let keys = keys.const_cast();
    let key = key.const_cast();
    let compare = compare.const_cast();
    let mut first: usize = 0_usize;
    let mut count: usize = (*keys.upgrade().deref()).size();
    'loop_: while (count > 0_usize) {
        let mut half: usize = (count).wrapping_div(2_usize);
        let mut before: bool = false;
        {
            before = !({
                std_less_void_ :: operator_call_1_const_class_std_basic_string_char__ref_const_class_std_basic_string_char__ref ( LvalueRef::bind((compare ).clone()) , LvalueRef ::bind ( (key ).clone() ) , LvalueRef ::bind ( ({ ((*keys.upgrade().deref()) ).element((( first ) . wrapping_add ( half ) )) }) ) , )
            });
        }
        if before {
            first = { (first).wrapping_add((half).wrapping_add(1_usize)) };
            count = { (count).wrapping_sub((half).wrapping_add(1_usize)) };
        } else {
            count = half;
        }
    }
    return first;
}
pub fn __cpp2rust_flat_bound_58(
    keys: LvalueRef<Const<CxxVector<Vec<i8>>>>,
    key: Ptr<i8>,
    compare: LvalueRef<Const<std_less_void_>>,
) -> usize {
    let keys = keys.const_cast();
    let compare = compare.const_cast();
    let mut first: usize = 0_usize;
    let mut count: usize = (*keys.upgrade().deref()).size();
    'loop_: while (count > 0_usize) {
        let mut half: usize = (count).wrapping_div(2_usize);
        let mut before: bool = false;
        {
            before = !({
                std_less_void_ :: operator_call_1_const_char__ref_arr2arr_const_class_std_basic_string_char__ref ( LvalueRef::bind((compare ).clone()) , (key ).clone() , LvalueRef ::bind ( ({ ((*keys.upgrade().deref()) ).element((( first ) . wrapping_add ( half ) )) }) ) , )
            });
        }
        if before {
            first = { (first).wrapping_add((half).wrapping_add(1_usize)) };
            count = { (count).wrapping_sub((half).wrapping_add(1_usize)) };
        } else {
            count = half;
        }
    }
    return first;
}
pub fn __cpp2rust_flat_bound_59(
    keys: LvalueRef<Const<CxxVector<Vec<i8>>>>,
    key: Ptr<i8>,
    compare: LvalueRef<Const<std_less_void_>>,
) -> usize {
    let keys = keys.const_cast();
    let compare = compare.const_cast();
    let mut first: usize = 0_usize;
    let mut count: usize = (*keys.upgrade().deref()).size();
    'loop_: while (count > 0_usize) {
        let mut half: usize = (count).wrapping_div(2_usize);
        let mut before: bool = false;
        {
            before = ({
                std_less_void_ :: operator_call_1_const_class_std_basic_string_char__ref_const_char__ref_arr2arr ( LvalueRef::bind((compare ).clone()) , LvalueRef ::bind ( ({ ((*keys.upgrade().deref()) ).element((( first ) . wrapping_add ( half ) )) }) ) , (key ).clone() , )
            });
        }
        if before {
            first = { (first).wrapping_add((half).wrapping_add(1_usize)) };
            count = { (count).wrapping_sub((half).wrapping_add(1_usize)) };
        } else {
            count = half;
        }
    }
    return first;
}
pub fn __cpp2rust_flat_bound_60(
    keys: LvalueRef<Const<CxxVector<Vec<i8>>>>,
    key: LvalueRef<Const<std_basic_string_view_char__std_char_traits_char__>>,
    compare: LvalueRef<Const<std_less_void_>>,
) -> usize {
    let keys = keys.const_cast();
    let key = key.const_cast();
    let compare = compare.const_cast();
    let mut first: usize = 0_usize;
    let mut count: usize = (*keys.upgrade().deref()).size();
    'loop_: while (count > 0_usize) {
        let mut half: usize = (count).wrapping_div(2_usize);
        let mut before: bool = false;
        {
            before = !({
                std_less_void_ :: operator_call_1_const_class_std_basic_string_view_char__ref_const_class_std_basic_string_char__ref ( LvalueRef::bind((compare ).clone()) , LvalueRef ::bind ( (key ).clone() ) , LvalueRef ::bind ( ({ ((*keys.upgrade().deref()) ).element((( first ) . wrapping_add ( half ) )) }) ) , )
            });
        }
        if before {
            first = { (first).wrapping_add((half).wrapping_add(1_usize)) };
            count = { (count).wrapping_sub((half).wrapping_add(1_usize)) };
        } else {
            count = half;
        }
    }
    return first;
}
pub fn __cpp2rust_flat_bound_61(
    keys: LvalueRef<Const<CxxVector<Vec<i8>>>>,
    key: LvalueRef<Const<std_basic_string_view_char__std_char_traits_char__>>,
    compare: LvalueRef<Const<std_less_void_>>,
) -> usize {
    let keys = keys.const_cast();
    let key = key.const_cast();
    let compare = compare.const_cast();
    let mut first: usize = 0_usize;
    let mut count: usize = (*keys.upgrade().deref()).size();
    'loop_: while (count > 0_usize) {
        let mut half: usize = (count).wrapping_div(2_usize);
        let mut before: bool = false;
        {
            before = ({
                std_less_void_ :: operator_call_1_const_class_std_basic_string_char__ref_const_class_std_basic_string_view_char__ref ( LvalueRef::bind((compare ).clone()) , LvalueRef ::bind ( ({ ((*keys.upgrade().deref()) ).element((( first ) . wrapping_add ( half ) )) }) ) , LvalueRef ::bind ( (key ).clone() ) , )
            });
        }
        if before {
            first = { (first).wrapping_add((half).wrapping_add(1_usize)) };
            count = { (count).wrapping_sub((half).wrapping_add(1_usize)) };
        } else {
            count = half;
        }
    }
    return first;
}
pub fn __cpp2rust_flat_order_62(
    __return: Ptr<CxxVector<u64>>,
    keys: LvalueRef<Const<CxxVector<Vec<i8>>>>,
    compare: LvalueRef<
        Const<std_less_std_basic_string_char__std_char_traits_char___std_allocator_char___>,
    >,
) {
    let keys = keys.const_cast();
    let compare = compare.const_cast();
    object!(order, (CxxVector<u64>), |order| CxxVector::construct(
        (order.clone()),
        ()
    ));
    {
        let mut i: usize = 0_usize;
        'loop_: while ({ i } < { (*keys.upgrade().deref()).size() }) {
            'for_body: {
                CxxVector::push_back((order.as_pointer()).bind_lvalue(), (i as u64));
            }
            i.prefix_inc();
        }
    }
    stable_sort((({ Rc::new(RefCell::new(((*order.borrow()) ).begin() )) }).as_pointer()).bind_parameter_object(), (({ Rc::new(RefCell::new(((*order.borrow()) ).end() )) }).as_pointer()).bind_parameter_object(), ((Rc::new(RefCell::new(lambda! ( { let compare : Ptr< std_less_std_basic_string_char__std_char_traits_char___std_allocator_char___ > = (compare ).clone() ;
let keys : Ptr< CxxVector<Vec<i8>> > = (keys ).clone() ;
} , | mut a : usize , mut b : usize , | -> bool { return ( { std_less_std_basic_string_char__std_char_traits_char___std_allocator_char___ :: operator_call ( LvalueRef::bind((compare ).clone()) , LvalueRef ::bind ( ({ ((*keys.upgrade().deref()) ).element((a )) }) ) , LvalueRef ::bind ( ({ ((*keys.upgrade().deref()) ).element((b )) }) ) , ) } ) ;
} ) ))).as_pointer()).bind_parameter_object()) ;
    {
        let mut kept: usize = 0_usize;
        {
            let mut i: usize = 0_usize;
            'loop_: while (i < (*order.borrow()).size()) {
                'for_body: {
                    if (kept == 0_usize)
                        || ({
                            std_less_std_basic_string_char__std_char_traits_char___std_allocator_char___ :: operator_call ( LvalueRef::bind((compare ).clone()) , LvalueRef ::bind ( { let mut __tmp_13 = { ( ( (({ ((*order.borrow()) ).element((( kept ) . wrapping_sub ( 1_usize ) )) }) .read()) ) as usize )  }; ({ ((*keys.upgrade().deref()) ).element((__tmp_13 )) }) } ) , LvalueRef ::bind ( { let mut __tmp_14 = { ( ( (({ ((*order.borrow()) ).element((i )) }) .read()) ) as usize )  }; ({ ((*keys.upgrade().deref()) ).element((__tmp_14 )) }) } ) , )
                        })
                    {
                        let __rhs = (({ (*order.borrow()).element((i)) }).read());
                        ({ (*order.borrow()).element((kept)) }).write(__rhs);
                        kept.prefix_inc();
                    }
                }
                i.prefix_inc();
            }
        }
        CxxVector::resize((order.as_pointer()).bind_lvalue(), (kept));
    }
    CxxVector::construct((__return.clone()), ((order.as_pointer()).bind_rvalue(),));
    return;
}
pub fn __cpp2rust_flat_order_63(
    __return: Ptr<CxxVector<u64>>,
    keys: LvalueRef<Const<CxxVector<i32>>>,
    compare: LvalueRef<Const<std_greater_int_>>,
) {
    let keys = keys.const_cast();
    let compare = compare.const_cast();
    object!(order, (CxxVector<u64>), |order| CxxVector::construct(
        (order.clone()),
        ()
    ));
    {
        let mut i: usize = 0_usize;
        'loop_: while ({ i } < { (*keys.upgrade().deref()).size() }) {
            'for_body: {
                CxxVector::push_back((order.as_pointer()).bind_lvalue(), (i as u64));
            }
            i.prefix_inc();
        }
    }
    stable_sort(
        (({ Rc::new(RefCell::new((*order.borrow()).begin())) }).as_pointer())
            .bind_parameter_object(),
        (({ Rc::new(RefCell::new((*order.borrow()).end())) }).as_pointer()).bind_parameter_object(),
        ((Rc::new(RefCell::new(lambda!(
            {
                let compare: Ptr<std_greater_int_> = (compare).clone();
                let keys: Ptr<CxxVector<i32>> = (keys).clone();
            },
            |mut a: usize, mut b: usize| -> bool {
                return ({
                    std_greater_int_::operator_call(
                        LvalueRef::bind((compare).clone()),
                        LvalueRef::bind(({ (*keys.upgrade().deref()).element((a)) })),
                        LvalueRef::bind(({ (*keys.upgrade().deref()).element((b)) })),
                    )
                });
            }
        ))))
        .as_pointer())
        .bind_parameter_object(),
    );
    {}
    CxxVector::construct((__return.clone()), ((order.as_pointer()).bind_rvalue(),));
    return;
}
pub fn __cpp2rust_flat_order_64(
    __return: Ptr<CxxVector<u64>>,
    keys: LvalueRef<Const<CxxVector<i32>>>,
    compare: LvalueRef<Const<std_less_int_>>,
) {
    let keys = keys.const_cast();
    let compare = compare.const_cast();
    object!(order, (CxxVector<u64>), |order| CxxVector::construct(
        (order.clone()),
        ()
    ));
    {
        let mut i: usize = 0_usize;
        'loop_: while ({ i } < { (*keys.upgrade().deref()).size() }) {
            'for_body: {
                CxxVector::push_back((order.as_pointer()).bind_lvalue(), (i as u64));
            }
            i.prefix_inc();
        }
    }
    stable_sort(
        (({ Rc::new(RefCell::new((*order.borrow()).begin())) }).as_pointer())
            .bind_parameter_object(),
        (({ Rc::new(RefCell::new((*order.borrow()).end())) }).as_pointer()).bind_parameter_object(),
        ((Rc::new(RefCell::new(lambda!(
            {
                let compare: Ptr<std_less_int_> = (compare).clone();
                let keys: Ptr<CxxVector<i32>> = (keys).clone();
            },
            |mut a: usize, mut b: usize| -> bool {
                return ({
                    std_less_int_::operator_call(
                        LvalueRef::bind((compare).clone()),
                        LvalueRef::bind(({ (*keys.upgrade().deref()).element((a)) })),
                        LvalueRef::bind(({ (*keys.upgrade().deref()).element((b)) })),
                    )
                });
            }
        ))))
        .as_pointer())
        .bind_parameter_object(),
    );
    {
        let mut kept: usize = 0_usize;
        {
            let mut i: usize = 0_usize;
            'loop_: while (i < (*order.borrow()).size()) {
                'for_body: {
                    if (kept == 0_usize)
                        || ({
                            std_less_int_::operator_call(
                                LvalueRef::bind((compare).clone()),
                                LvalueRef::bind({
                                    let mut __tmp_15 = {
                                        ((({
                                            (*order.borrow())
                                                .element(((kept).wrapping_sub(1_usize)))
                                        })
                                        .read()) as usize)
                                    };
                                    ({ (*keys.upgrade().deref()).element((__tmp_15)) })
                                }),
                                LvalueRef::bind({
                                    let mut __tmp_16 = {
                                        ((({ (*order.borrow()).element((i)) }).read()) as usize)
                                    };
                                    ({ (*keys.upgrade().deref()).element((__tmp_16)) })
                                }),
                            )
                        })
                    {
                        let __rhs = (({ (*order.borrow()).element((i)) }).read());
                        ({ (*order.borrow()).element((kept)) }).write(__rhs);
                        kept.prefix_inc();
                    }
                }
                i.prefix_inc();
            }
        }
        CxxVector::resize((order.as_pointer()).bind_lvalue(), (kept));
    }
    CxxVector::construct((__return.clone()), ((order.as_pointer()).bind_rvalue(),));
    return;
}
pub fn __cpp2rust_flat_order_65(
    __return: Ptr<CxxVector<u64>>,
    keys: LvalueRef<Const<std_deque_int__std_allocator_int__>>,
    compare: LvalueRef<Const<std_less_int_>>,
) {
    let keys = keys.const_cast();
    let compare = compare.const_cast();
    object!(order, (CxxVector<u64>), |order| CxxVector::construct(
        (order.clone()),
        ()
    ));
    {
        let mut i: usize = 0_usize;
        'loop_: while ({ i } < {
            ({ std_deque_int__std_allocator_int__::size(LvalueRef::bind((keys).clone())) })
        }) {
            'for_body: {
                CxxVector::push_back((order.as_pointer()).bind_lvalue(), (i as u64));
            }
            i.prefix_inc();
        }
    }
    stable_sort(
        (({ Rc::new(RefCell::new((*order.borrow()).begin())) }).as_pointer())
            .bind_parameter_object(),
        (({ Rc::new(RefCell::new((*order.borrow()).end())) }).as_pointer()).bind_parameter_object(),
        ((Rc::new(RefCell::new(lambda!(
            {
                let compare: Ptr<std_less_int_> = (compare).clone();
                let keys: Ptr<std_deque_int__std_allocator_int__> = (keys).clone();
            },
            |mut a: usize, mut b: usize| -> bool {
                return ({
                    std_less_int_::operator_call(
                        LvalueRef::bind((compare).clone()),
                        LvalueRef::bind(
                            ({
                                std_deque_int__std_allocator_int__::operator_index_38(
                                    LvalueRef::bind((keys).clone()),
                                    a,
                                )
                            })
                            .const_cast(),
                        ),
                        LvalueRef::bind(
                            ({
                                std_deque_int__std_allocator_int__::operator_index_38(
                                    LvalueRef::bind((keys).clone()),
                                    b,
                                )
                            })
                            .const_cast(),
                        ),
                    )
                });
            }
        ))))
        .as_pointer())
        .bind_parameter_object(),
    );
    {
        let mut kept: usize = 0_usize;
        {
            let mut i: usize = 0_usize;
            'loop_: while (i < (*order.borrow()).size()) {
                'for_body: {
                    if (kept == 0_usize)
                        || ({
                            std_less_int_::operator_call(
                                LvalueRef::bind((compare).clone()),
                                LvalueRef::bind(
                                    ({
                                        std_deque_int__std_allocator_int__::operator_index_38(
                                            LvalueRef::bind((keys).clone()),
                                            ((({
                                                (*order.borrow())
                                                    .element(((kept).wrapping_sub(1_usize)))
                                            })
                                            .read())
                                                as usize),
                                        )
                                    })
                                    .const_cast(),
                                ),
                                LvalueRef::bind(
                                    ({
                                        std_deque_int__std_allocator_int__::operator_index_38(
                                            LvalueRef::bind((keys).clone()),
                                            ((({ (*order.borrow()).element((i)) }).read())
                                                as usize),
                                        )
                                    })
                                    .const_cast(),
                                ),
                            )
                        })
                    {
                        let __rhs = (({ (*order.borrow()).element((i)) }).read());
                        ({ (*order.borrow()).element((kept)) }).write(__rhs);
                        kept.prefix_inc();
                    }
                }
                i.prefix_inc();
            }
        }
        CxxVector::resize((order.as_pointer()).bind_lvalue(), (kept));
    }
    CxxVector::construct((__return.clone()), ((order.as_pointer()).bind_rvalue(),));
    return;
}
pub fn __cpp2rust_flat_order_66(
    __return: Ptr<CxxVector<u64>>,
    keys: LvalueRef<Const<CxxVector<Vec<i8>>>>,
    compare: LvalueRef<Const<std_less_void_>>,
) {
    let keys = keys.const_cast();
    let compare = compare.const_cast();
    object!(order, (CxxVector<u64>), |order| CxxVector::construct(
        (order.clone()),
        ()
    ));
    {
        let mut i: usize = 0_usize;
        'loop_: while ({ i } < { (*keys.upgrade().deref()).size() }) {
            'for_body: {
                CxxVector::push_back((order.as_pointer()).bind_lvalue(), (i as u64));
            }
            i.prefix_inc();
        }
    }
    stable_sort((({ Rc::new(RefCell::new(((*order.borrow()) ).begin() )) }).as_pointer()).bind_parameter_object(), (({ Rc::new(RefCell::new(((*order.borrow()) ).end() )) }).as_pointer()).bind_parameter_object(), ((Rc::new(RefCell::new(lambda! ( { let compare : Ptr< std_less_void_ > = (compare ).clone() ;
let keys : Ptr< CxxVector<Vec<i8>> > = (keys ).clone() ;
} , | mut a : usize , mut b : usize , | -> bool { return ( ( { std_less_void_ :: operator_call_1_const_class_std_basic_string_char__ref_const_class_std_basic_string_char__ref ( LvalueRef::bind((compare ).clone()) , LvalueRef ::bind ( ({ ((*keys.upgrade().deref()) ).element((a )) }) ) , LvalueRef ::bind ( ({ ((*keys.upgrade().deref()) ).element((b )) }) ) , ) } ) as bool ) ;
} ) ))).as_pointer()).bind_parameter_object()) ;
    {}
    CxxVector::construct((__return.clone()), ((order.as_pointer()).bind_rvalue(),));
    return;
}
pub fn __cpp2rust_flat_permute_67(
    values: LvalueRef<CxxVector<Vec<i8>>>,
    order: LvalueRef<Const<CxxVector<u64>>>,
) {
    let values = values.as_pointer();
    let order = order.const_cast();
    let mut changes: bool =
        ({ (*order.upgrade().deref()).size() } != { (*values.upgrade().deref()).size() });
    {
        let mut i: usize = 0_usize;
        'loop_: while (!(changes)) && ({ i } < { (*order.upgrade().deref()).size() }) {
            'for_body: {
                changes = ({ ((({ (*order.upgrade().deref()).element((i)) }).read()) as usize) }
                    != { i });
            }
            i.prefix_inc();
        }
    }
    if !(changes) {
        return;
    }
    object!(sorted, (CxxVector<Vec<i8>>), |sorted| CxxVector::construct(
        (sorted.clone()),
        ()
    ));
    ({
        throwing_vector_reserve_68(LvalueRef::bind(sorted.as_pointer()), {
            (*order.upgrade().deref()).size()
        })
    });
    {
        let __begin2: Value<RandomAccessIterator<u64>> =
            Rc::new(RefCell::new((*order.upgrade().deref()).begin()));
        let __end2: Value<RandomAccessIterator<u64>> =
            Rc::new(RefCell::new((*order.upgrade().deref()).end()));
        'loop_: for _ in Iterator::new(
            (__begin2.as_pointer()).bind_lvalue(),
            (__end2.as_pointer()).bind_lvalue_const(),
        ) {
            let mut i: usize =
                (((Indirection::indirection((__begin2.as_pointer()).bind_lvalue_const()))
                    .const_cast()
                    .read()) as usize);
            CxxVector::push_back(
                (sorted.as_pointer()).bind_lvalue(),
                ({ (*values.upgrade().deref()).element((i)) }).bind_rvalue(),
            );
        }
    }
    CxxVector::clear(((values).clone()).bind_lvalue());
    {
        let __begin0: Value<RandomAccessIterator<Vec<i8>>> =
            Rc::new(RefCell::new((*sorted.borrow()).begin()));
        let __end0: Value<RandomAccessIterator<Vec<i8>>> =
            Rc::new(RefCell::new((*sorted.borrow()).end()));
        'loop_: for _ in Iterator::new(
            (__begin0.as_pointer()).bind_lvalue(),
            (__end0.as_pointer()).bind_lvalue_const(),
        ) {
            let value: Ptr<Vec<i8>> =
                (Indirection::indirection((__begin0.as_pointer()).bind_lvalue_const()))
                    .as_pointer();
            {
                temporary!(__tmp_17: Value<RandomAccessIterator<Vec<i8>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                CxxVector::insert(
                    ((values).clone()).bind_lvalue(),
                    (temporary!(
                        __tmp_17,
                        Constructor::construct(
                            (__tmp_17.as_pointer()),
                            (
                                (({ Rc::new(RefCell::new((*values.upgrade().deref()).end())) })
                                    .as_pointer())
                                .bind_lvalue_const(),
                            )
                        )
                    ))
                    .bind_parameter_object(),
                    ((value).clone()).bind_rvalue(),
                )
            };
        }
    }
}
pub fn __cpp2rust_flat_permute_69(
    values: LvalueRef<CxxVector<i32>>,
    order: LvalueRef<Const<CxxVector<u64>>>,
) {
    let values = values.as_pointer();
    let order = order.const_cast();
    let mut changes: bool =
        ({ (*order.upgrade().deref()).size() } != { (*values.upgrade().deref()).size() });
    {
        let mut i: usize = 0_usize;
        'loop_: while (!(changes)) && ({ i } < { (*order.upgrade().deref()).size() }) {
            'for_body: {
                changes = ({ ((({ (*order.upgrade().deref()).element((i)) }).read()) as usize) }
                    != { i });
            }
            i.prefix_inc();
        }
    }
    if !(changes) {
        return;
    }
    object!(sorted, (CxxVector<i32>), |sorted| CxxVector::construct(
        (sorted.clone()),
        ()
    ));
    ({
        throwing_vector_reserve_70(LvalueRef::bind(sorted.as_pointer()), {
            (*order.upgrade().deref()).size()
        })
    });
    {
        let __begin2: Value<RandomAccessIterator<u64>> =
            Rc::new(RefCell::new((*order.upgrade().deref()).begin()));
        let __end2: Value<RandomAccessIterator<u64>> =
            Rc::new(RefCell::new((*order.upgrade().deref()).end()));
        'loop_: for _ in Iterator::new(
            (__begin2.as_pointer()).bind_lvalue(),
            (__end2.as_pointer()).bind_lvalue_const(),
        ) {
            let mut i: usize =
                (((Indirection::indirection((__begin2.as_pointer()).bind_lvalue_const()))
                    .const_cast()
                    .read()) as usize);
            CxxVector::push_back(
                (sorted.as_pointer()).bind_lvalue(),
                (({ (*values.upgrade().deref()).element((i)) }).read()),
            );
        }
    }
    CxxVector::clear(((values).clone()).bind_lvalue());
    {
        let __begin0: Value<RandomAccessIterator<i32>> =
            Rc::new(RefCell::new((*sorted.borrow()).begin()));
        let __end0: Value<RandomAccessIterator<i32>> =
            Rc::new(RefCell::new((*sorted.borrow()).end()));
        'loop_: for _ in Iterator::new(
            (__begin0.as_pointer()).bind_lvalue(),
            (__end0.as_pointer()).bind_lvalue_const(),
        ) {
            let value: Ptr<i32> =
                (Indirection::indirection((__begin0.as_pointer()).bind_lvalue_const()))
                    .as_pointer();
            {
                temporary!(__tmp_18: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                CxxVector::insert(
                    ((values).clone()).bind_lvalue(),
                    (temporary!(
                        __tmp_18,
                        Constructor::construct(
                            (__tmp_18.as_pointer()),
                            (
                                (({ Rc::new(RefCell::new((*values.upgrade().deref()).end())) })
                                    .as_pointer())
                                .bind_lvalue_const(),
                            )
                        )
                    ))
                    .bind_parameter_object(),
                    (value.read()),
                )
            };
        }
    }
}
pub fn __cpp2rust_flat_permute_71(
    values: LvalueRef<CxxVector<i8>>,
    order: LvalueRef<Const<CxxVector<u64>>>,
) {
    let values = values.as_pointer();
    let order = order.const_cast();
    let mut changes: bool =
        ({ (*order.upgrade().deref()).size() } != { (*values.upgrade().deref()).size() });
    {
        let mut i: usize = 0_usize;
        'loop_: while (!(changes)) && ({ i } < { (*order.upgrade().deref()).size() }) {
            'for_body: {
                changes = ({ ((({ (*order.upgrade().deref()).element((i)) }).read()) as usize) }
                    != { i });
            }
            i.prefix_inc();
        }
    }
    if !(changes) {
        return;
    }
    object!(sorted, (CxxVector<i8>), |sorted| CxxVector::construct(
        (sorted.clone()),
        ()
    ));
    ({
        throwing_vector_reserve_72(LvalueRef::bind(sorted.as_pointer()), {
            (*order.upgrade().deref()).size()
        })
    });
    {
        let __begin2: Value<RandomAccessIterator<u64>> =
            Rc::new(RefCell::new((*order.upgrade().deref()).begin()));
        let __end2: Value<RandomAccessIterator<u64>> =
            Rc::new(RefCell::new((*order.upgrade().deref()).end()));
        'loop_: for _ in Iterator::new(
            (__begin2.as_pointer()).bind_lvalue(),
            (__end2.as_pointer()).bind_lvalue_const(),
        ) {
            let mut i: usize =
                (((Indirection::indirection((__begin2.as_pointer()).bind_lvalue_const()))
                    .const_cast()
                    .read()) as usize);
            CxxVector::push_back(
                (sorted.as_pointer()).bind_lvalue(),
                (({ (*values.upgrade().deref()).element((i)) }).read()),
            );
        }
    }
    CxxVector::clear(((values).clone()).bind_lvalue());
    {
        let __begin0: Value<RandomAccessIterator<i8>> =
            Rc::new(RefCell::new((*sorted.borrow()).begin()));
        let __end0: Value<RandomAccessIterator<i8>> =
            Rc::new(RefCell::new((*sorted.borrow()).end()));
        'loop_: for _ in Iterator::new(
            (__begin0.as_pointer()).bind_lvalue(),
            (__end0.as_pointer()).bind_lvalue_const(),
        ) {
            let value: Ptr<i8> =
                (Indirection::indirection((__begin0.as_pointer()).bind_lvalue_const()))
                    .as_pointer();
            {
                temporary!(__tmp_19: Value<RandomAccessIterator<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                CxxVector::insert(
                    ((values).clone()).bind_lvalue(),
                    (temporary!(
                        __tmp_19,
                        Constructor::construct(
                            (__tmp_19.as_pointer()),
                            (
                                (({ Rc::new(RefCell::new((*values.upgrade().deref()).end())) })
                                    .as_pointer())
                                .bind_lvalue_const(),
                            )
                        )
                    ))
                    .bind_parameter_object(),
                    (value.read()),
                )
            };
        }
    }
}
pub fn __cpp2rust_flat_permute_73(
    values: LvalueRef<std_deque_int__std_allocator_int__>,
    order: LvalueRef<Const<CxxVector<u64>>>,
) {
    let values = values.as_pointer();
    let order = order.const_cast();
    let mut changes: bool = ({ (*order.upgrade().deref()).size() } != {
        ({ std_deque_int__std_allocator_int__::size(LvalueRef::bind((values).clone())) })
    });
    {
        let mut i: usize = 0_usize;
        'loop_: while (!(changes)) && ({ i } < { (*order.upgrade().deref()).size() }) {
            'for_body: {
                changes = ({ ((({ (*order.upgrade().deref()).element((i)) }).read()) as usize) }
                    != { i });
            }
            i.prefix_inc();
        }
    }
    if !(changes) {
        return;
    }
    object!(sorted, (CxxVector<i32>), |sorted| CxxVector::construct(
        (sorted.clone()),
        ()
    ));
    ({
        throwing_vector_reserve_70(LvalueRef::bind(sorted.as_pointer()), {
            (*order.upgrade().deref()).size()
        })
    });
    {
        let __begin2: Value<RandomAccessIterator<u64>> =
            Rc::new(RefCell::new((*order.upgrade().deref()).begin()));
        let __end2: Value<RandomAccessIterator<u64>> =
            Rc::new(RefCell::new((*order.upgrade().deref()).end()));
        'loop_: for _ in Iterator::new(
            (__begin2.as_pointer()).bind_lvalue(),
            (__end2.as_pointer()).bind_lvalue_const(),
        ) {
            let mut i: usize =
                (((Indirection::indirection((__begin2.as_pointer()).bind_lvalue_const()))
                    .const_cast()
                    .read()) as usize);
            CxxVector::push_back(
                (sorted.as_pointer()).bind_lvalue(),
                (({
                    std_deque_int__std_allocator_int__::operator_index_37(
                        LvalueRef::bind((values).clone()),
                        i,
                    )
                })
                .as_pointer()
                .read()),
            );
        }
    }
    ({ std_deque_int__std_allocator_int__::clear(LvalueRef::bind((values).clone())) });
    {
        let __begin0: Value<RandomAccessIterator<i32>> =
            Rc::new(RefCell::new((*sorted.borrow()).begin()));
        let __end0: Value<RandomAccessIterator<i32>> =
            Rc::new(RefCell::new((*sorted.borrow()).end()));
        'loop_: for _ in Iterator::new(
            (__begin0.as_pointer()).bind_lvalue(),
            (__end0.as_pointer()).bind_lvalue_const(),
        ) {
            let value: Ptr<i32> =
                (Indirection::indirection((__begin0.as_pointer()).bind_lvalue_const()))
                    .as_pointer();
            {
                temporary!(__tmp_20: Value<std___cpp2rust_deque_iterator_int__false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                ({
                    std_deque_int__std_allocator_int__::insert_55(
                        LvalueRef::bind((values).clone()),
                        {
                            let __v: Value<std___cpp2rust_deque_iterator_int__true_> =
                                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                            std___cpp2rust_deque_iterator_int__true_::constructor_3_1(
                                __v.as_pointer(),
                                LvalueRef::bind(temporary!(
                                    __tmp_20 = Rc::new(RefCell::new(
                                        ({
                                            std_deque_int__std_allocator_int__::end_22(
                                                LvalueRef::bind((values).clone()),
                                            )
                                        })
                                    ))
                                )),
                            );
                            Rc::try_unwrap(__v).ok().unwrap().into_inner()
                        },
                        RvalueRef::bind((value).clone()),
                    )
                })
            };
        }
    }
}
pub fn __cpp2rust_flat_permute_74(
    values: LvalueRef<std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ >,
    order: LvalueRef<Const<CxxVector<u64>>>,
) {
    let values = values.as_pointer();
    let order = order.const_cast();
    let mut changes: bool = ({ (*order.upgrade().deref()).size() }
        != {
            ({
                std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::size ( LvalueRef::bind((values ).clone()) , )
            })
        });
    {
        let mut i: usize = 0_usize;
        'loop_: while (!(changes)) && ({ i } < { (*order.upgrade().deref()).size() }) {
            'for_body: {
                changes = ({ ((({ (*order.upgrade().deref()).element((i)) }).read()) as usize) }
                    != { i });
            }
            i.prefix_inc();
        }
    }
    if !(changes) {
        return;
    }
    object!(sorted, (CxxVector<Vec<i8>>), |sorted| CxxVector::construct(
        (sorted.clone()),
        ()
    ));
    ({
        throwing_vector_reserve_68(LvalueRef::bind(sorted.as_pointer()), {
            (*order.upgrade().deref()).size()
        })
    });
    {
        let __begin2: Value<RandomAccessIterator<u64>> =
            Rc::new(RefCell::new((*order.upgrade().deref()).begin()));
        let __end2: Value<RandomAccessIterator<u64>> =
            Rc::new(RefCell::new((*order.upgrade().deref()).end()));
        'loop_: for _ in Iterator::new(
            (__begin2.as_pointer()).bind_lvalue(),
            (__end2.as_pointer()).bind_lvalue_const(),
        ) {
            let mut i: usize =
                (((Indirection::indirection((__begin2.as_pointer()).bind_lvalue_const()))
                    .const_cast()
                    .read()) as usize);
            CxxVector::push_back((sorted .as_pointer() ).bind_lvalue(), ((( { std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ :: operator_index_37 ( LvalueRef::bind((values ).clone()) , i , ) } ) ).as_pointer() ).bind_rvalue()) ;
        }
    }
    ({
        std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::clear ( LvalueRef::bind((values ).clone()) , )
    });
    {
        let __begin0: Value<RandomAccessIterator<Vec<i8>>> =
            Rc::new(RefCell::new((*sorted.borrow()).begin()));
        let __end0: Value<RandomAccessIterator<Vec<i8>>> =
            Rc::new(RefCell::new((*sorted.borrow()).end()));
        'loop_: for _ in Iterator::new(
            (__begin0.as_pointer()).bind_lvalue(),
            (__end0.as_pointer()).bind_lvalue_const(),
        ) {
            let value: Ptr<Vec<i8>> =
                (Indirection::indirection((__begin0.as_pointer()).bind_lvalue_const()))
                    .as_pointer();
            {
                temporary!(__tmp_21: Value<std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                ({
                    std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::insert_55 ( LvalueRef::bind((values ).clone()) , { let __v: Value<std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_::constructor_3_1(__v.as_pointer(), LvalueRef::bind(temporary!(__tmp_21 = Rc::new(RefCell::new(( { std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::end_22 ( LvalueRef::bind((values ).clone()) , ) } ) ))) )) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } , RvalueRef ::bind ( (value ).clone() ) , )
                })
            };
        }
    }
}pub fn operator_add_75 ( it : std___cpp2rust_flat_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____int____gnu_cxx___normal_iterator_const_std_basic_string_char__std_char_traits_char___std_allocator_char___ptr__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_________gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____ , mut n : isize , ) -> std___cpp2rust_flat_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____int____gnu_cxx___normal_iterator_const_std_basic_string_char__std_char_traits_char___std_allocator_char___ptr__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_________gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____{
    let it : Value<std___cpp2rust_flat_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____int____gnu_cxx___normal_iterator_const_std_basic_string_char__std_char_traits_char___std_allocator_char___ptr__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_________gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____ >  = Rc::new(RefCell::new(it)) ;
    std___cpp2rust_flat_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____int____gnu_cxx___normal_iterator_const_std_basic_string_char__std_char_traits_char___std_allocator_char___ptr__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_________gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____ :: operator_add_assign ( LvalueRef::bind(it .as_pointer() ) , n , ) ;
    return (*it.borrow()).clone();
}
pub fn operator_eq_76(
    a: LvalueRef<Const<std___cpp2rust_flat_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____int____gnu_cxx___normal_iterator_const_std_basic_string_char__std_char_traits_char___std_allocator_char___ptr__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_________gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____ >>,
    b: LvalueRef<Const<std___cpp2rust_flat_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____int____gnu_cxx___normal_iterator_const_std_basic_string_char__std_char_traits_char___std_allocator_char___ptr__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_________gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____ >>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return Cpp17EqualityComparable::is_equal(
        (field_ptr!(a, key_)).bind_lvalue_const(),
        (field_ptr!(b, key_)).bind_lvalue_const(),
    );
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(16)]
pub struct std___cpp2rust_flat_iterator_std_basic_string_char___int____gnu_cxx___normal_iterator_const_std_basic_string_char__ptr__std_vector_std_basic_string_char_______gnu_cxx___normal_iterator_int_ptr__std_vector_int____pointer
{
    #[offset(0)]
    #[byte_size(16)]
    pub value: (Value<LvalueRef<Const<Vec<i8>>>>, Value<LvalueRef<i32>>),
}
impl std___cpp2rust_flat_iterator_std_basic_string_char___int____gnu_cxx___normal_iterator_const_std_basic_string_char__ptr__std_vector_std_basic_string_char_______gnu_cxx___normal_iterator_int_ptr__std_vector_int____pointer { pub fn operator_arrow ( this: LvalueRef<Self> , ) -> Ptr< (Value<LvalueRef<Const<Vec<i8> >>>, Value<LvalueRef<i32 >>) > { let this = this.as_pointer(); return (field_ptr!(this , value) ) ;
} }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(16)]
pub struct std___cpp2rust_flat_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____int____gnu_cxx___normal_iterator_const_std_basic_string_char__std_char_traits_char___std_allocator_char___ptr__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_________gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____
{
    #[offset(0)]
    #[byte_size(8)]
    pub key_: RandomAccessIterator<Vec<i8>>,
    #[offset(8)]
    #[byte_size(8)]
    pub mapped_: RandomAccessIterator<i32>,
}
impl std___cpp2rust_flat_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____int____gnu_cxx___normal_iterator_const_std_basic_string_char__std_char_traits_char___std_allocator_char___ptr__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_________gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____ { pub  fn constructor_2(this: Ptr<Self>, key: ParameterObject<RandomAccessIterator<Vec<i8>> >, mapped: ParameterObject<RandomAccessIterator<i32> >, ) { let key = key.as_pointer(); let mapped = mapped.as_pointer(); Constructor::construct((field_ptr!(this, key_)), (((key ).clone()).bind_lvalue_const(),)) ;
Constructor::construct((field_ptr!(this, mapped_)), (((mapped ).clone()).bind_lvalue_const(),)) ;
} pub fn operator_deref ( this: LvalueRef<Const<Self>> , __return: Ptr< (Value<LvalueRef<Const<Vec<i8> >>>, Value<LvalueRef<i32 >>) > , ) { let this = this.const_cast(); __return .write ( (Rc::new(RefCell::new(((Indirection::indirection((field_ptr!(this , key_) ).bind_lvalue_const())).const_cast() ).bind_lvalue_const())), Rc::new(RefCell::new(((Indirection::indirection((field_ptr!(this , mapped_) ).bind_lvalue_const())).as_pointer() ).bind_lvalue()))) ) ;
return ;
;
} pub fn operator_arrow ( this: LvalueRef<Const<Self>> , ) -> std___cpp2rust_flat_iterator_std_basic_string_char___int____gnu_cxx___normal_iterator_const_std_basic_string_char__ptr__std_vector_std_basic_string_char_______gnu_cxx___normal_iterator_int_ptr__std_vector_int____pointer { let this = this.const_cast(); return { let __v: Value<std___cpp2rust_flat_iterator_std_basic_string_char___int____gnu_cxx___normal_iterator_const_std_basic_string_char__ptr__std_vector_std_basic_string_char_______gnu_cxx___normal_iterator_int_ptr__std_vector_int____pointer > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); { std___cpp2rust_flat_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____int____gnu_cxx___normal_iterator_const_std_basic_string_char__std_char_traits_char___std_allocator_char___ptr__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_________gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____ :: operator_deref ( LvalueRef::bind((this ).clone()) , field_ptr!(__v.as_pointer(), value) , ) ;
} ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} pub fn operator_inc_7 ( this: LvalueRef<Self> , ) -> LvalueRef<std___cpp2rust_flat_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____int____gnu_cxx___normal_iterator_const_std_basic_string_char__std_char_traits_char___std_allocator_char___ptr__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_________gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____ > { let this = this.as_pointer(); PrefixIncrement::prefix_increment((field_ptr!(this , key_) ).bind_lvalue()).as_pointer() ;
PrefixIncrement::prefix_increment((field_ptr!(this , mapped_) ).bind_lvalue()).as_pointer() ;
return LvalueRef ::bind ( (this ).clone() ) ;
} pub fn operator_add_assign ( this: LvalueRef<Self> , mut n : isize , ) -> LvalueRef<std___cpp2rust_flat_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____int____gnu_cxx___normal_iterator_const_std_basic_string_char__std_char_traits_char___std_allocator_char___ptr__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_________gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____ > { let this = this.as_pointer(); {let __n: Value<isize> = Rc::new(RefCell::new((n ))); AdditionAssignment::addition_assignment((field_ptr!(this , key_) ).bind_lvalue(), __n.as_pointer().bind_lvalue_const()).as_pointer()} ;
{let __n: Value<isize> = Rc::new(RefCell::new((n ))); AdditionAssignment::addition_assignment((field_ptr!(this , mapped_) ).bind_lvalue(), __n.as_pointer().bind_lvalue_const()).as_pointer()} ;
return LvalueRef ::bind ( (this ).clone() ) ;
} }
impl IteratorTraits for std___cpp2rust_flat_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____int____gnu_cxx___normal_iterator_const_std_basic_string_char__std_char_traits_char___std_allocator_char___ptr__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_________gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____ { type DifferenceType = isize ; type ValueType = (Value<Vec<i8>>, Value<i32>) ; type Pointer = std___cpp2rust_flat_iterator_std_basic_string_char___int____gnu_cxx___normal_iterator_const_std_basic_string_char__ptr__std_vector_std_basic_string_char_______gnu_cxx___normal_iterator_int_ptr__std_vector_int____pointer ; type Reference = (Value<LvalueRef<Const<Vec<i8> >>>, Value<LvalueRef<i32 >>) ; type IteratorCategory = InputIteratorTag ; }
pub fn operator_eq_77(
    a: LvalueRef<Const<std___cpp2rust_flat_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____const_int____gnu_cxx___normal_iterator_const_std_basic_string_char__std_char_traits_char___std_allocator_char___ptr__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_________gnu_cxx___normal_iterator_const_int_ptr__std_vector_int__std_allocator_int____ >>,
    b: LvalueRef<Const<std___cpp2rust_flat_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____const_int____gnu_cxx___normal_iterator_const_std_basic_string_char__std_char_traits_char___std_allocator_char___ptr__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_________gnu_cxx___normal_iterator_const_int_ptr__std_vector_int__std_allocator_int____ >>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return Cpp17EqualityComparable::is_equal(
        (field_ptr!(a, key_)).bind_lvalue_const(),
        (field_ptr!(b, key_)).bind_lvalue_const(),
    );
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(16)]
pub struct std___cpp2rust_flat_iterator_std_basic_string_char___const_int____gnu_cxx___normal_iterator_const_std_basic_string_char__ptr__std_vector_std_basic_string_char_______gnu_cxx___normal_iterator_const_int_ptr__std_vector_int____pointer
{
    #[offset(0)]
    #[byte_size(16)]
    pub value: (
        Value<LvalueRef<Const<Vec<i8>>>>,
        Value<LvalueRef<Const<i32>>>,
    ),
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(16)]
pub struct std___cpp2rust_flat_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____const_int____gnu_cxx___normal_iterator_const_std_basic_string_char__std_char_traits_char___std_allocator_char___ptr__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_________gnu_cxx___normal_iterator_const_int_ptr__std_vector_int__std_allocator_int____
{
    #[offset(0)]
    #[byte_size(8)]
    pub key_: RandomAccessIterator<Vec<i8>>,
    #[offset(8)]
    #[byte_size(8)]
    pub mapped_: RandomAccessIterator<i32>,
}
impl std___cpp2rust_flat_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____const_int____gnu_cxx___normal_iterator_const_std_basic_string_char__std_char_traits_char___std_allocator_char___ptr__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_________gnu_cxx___normal_iterator_const_int_ptr__std_vector_int__std_allocator_int____ { pub  fn constructor_2(this: Ptr<Self>, key: ParameterObject<RandomAccessIterator<Vec<i8>> >, mapped: ParameterObject<RandomAccessIterator<i32> >, ) { let key = key.as_pointer(); let mapped = mapped.as_pointer(); Constructor::construct((field_ptr!(this, key_)), (((key ).clone()).bind_lvalue_const(),)) ;
Constructor::construct((field_ptr!(this, mapped_)), (((mapped ).clone()).bind_lvalue_const(),)) ;
} pub fn operator_deref ( this: LvalueRef<Const<Self>> , __return: Ptr< (Value<LvalueRef<Const<Vec<i8> >>>, Value<LvalueRef<Const<i32 >>>) > , ) { let this = this.const_cast(); __return .write ( (Rc::new(RefCell::new(((Indirection::indirection((field_ptr!(this , key_) ).bind_lvalue_const())).const_cast() ).bind_lvalue_const())), Rc::new(RefCell::new(((Indirection::indirection((field_ptr!(this , mapped_) ).bind_lvalue_const())).const_cast() ).bind_lvalue_const()))) ) ;
return ;
;
} pub fn operator_inc_7 ( this: LvalueRef<Self> , ) -> LvalueRef<std___cpp2rust_flat_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____const_int____gnu_cxx___normal_iterator_const_std_basic_string_char__std_char_traits_char___std_allocator_char___ptr__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_________gnu_cxx___normal_iterator_const_int_ptr__std_vector_int__std_allocator_int____ > { let this = this.as_pointer(); PrefixIncrement::prefix_increment((field_ptr!(this , key_) ).bind_lvalue()).as_pointer() ;
PrefixIncrement::prefix_increment((field_ptr!(this , mapped_) ).bind_lvalue()).as_pointer() ;
return LvalueRef ::bind ( (this ).clone() ) ;
} }
impl IteratorTraits for std___cpp2rust_flat_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____const_int____gnu_cxx___normal_iterator_const_std_basic_string_char__std_char_traits_char___std_allocator_char___ptr__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_________gnu_cxx___normal_iterator_const_int_ptr__std_vector_int__std_allocator_int____ { type DifferenceType = isize ; type ValueType = (Value<Vec<i8>>, Value<i32>) ; type Pointer = std___cpp2rust_flat_iterator_std_basic_string_char___const_int____gnu_cxx___normal_iterator_const_std_basic_string_char__ptr__std_vector_std_basic_string_char_______gnu_cxx___normal_iterator_const_int_ptr__std_vector_int____pointer ; type Reference = (Value<LvalueRef<Const<Vec<i8> >>>, Value<LvalueRef<Const<i32 >>>) ; type IteratorCategory = InputIteratorTag ; }pub fn operator_add_78 ( it : std___cpp2rust_flat_iterator_int__char____gnu_cxx___normal_iterator_const_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_char_ptr__std_vector_char__std_allocator_char____ , mut n : isize , ) -> std___cpp2rust_flat_iterator_int__char____gnu_cxx___normal_iterator_const_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_char_ptr__std_vector_char__std_allocator_char____{
    let it : Value<std___cpp2rust_flat_iterator_int__char____gnu_cxx___normal_iterator_const_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_char_ptr__std_vector_char__std_allocator_char____ >  = Rc::new(RefCell::new(it)) ;
    std___cpp2rust_flat_iterator_int__char____gnu_cxx___normal_iterator_const_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_char_ptr__std_vector_char__std_allocator_char____ :: operator_add_assign ( LvalueRef::bind(it .as_pointer() ) , n , ) ;
    return (*it.borrow()).clone();
}
pub fn operator_sub_79(
    a: LvalueRef<Const<std___cpp2rust_flat_iterator_int__char____gnu_cxx___normal_iterator_const_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_char_ptr__std_vector_char__std_allocator_char____ >>,
    b: LvalueRef<Const<std___cpp2rust_flat_iterator_int__char____gnu_cxx___normal_iterator_const_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_char_ptr__std_vector_char__std_allocator_char____ >>,
) -> isize {
    let a = a.const_cast();
    let b = b.const_cast();
    return {
        let __r: Value<isize> = Rc::new(RefCell::new(0));
        Subtraction::subtraction(
            __r.as_pointer(),
            (field_ptr!(a, key_)).bind_lvalue_const(),
            (field_ptr!(b, key_)).bind_lvalue_const(),
        );
        __r.as_pointer().read()
    };
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(16)]
pub struct std___cpp2rust_flat_iterator_int__char____gnu_cxx___normal_iterator_const_int_ptr__std_vector_int______gnu_cxx___normal_iterator_char_ptr__std_vector_char____pointer
{
    #[offset(0)]
    #[byte_size(16)]
    pub value: (Value<LvalueRef<Const<i32>>>, Value<LvalueRef<i8>>),
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(16)]
pub struct std___cpp2rust_flat_iterator_int__char____gnu_cxx___normal_iterator_const_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_char_ptr__std_vector_char__std_allocator_char____
{
    #[offset(0)]
    #[byte_size(8)]
    pub key_: RandomAccessIterator<i32>,
    #[offset(8)]
    #[byte_size(8)]
    pub mapped_: RandomAccessIterator<i8>,
}
impl std___cpp2rust_flat_iterator_int__char____gnu_cxx___normal_iterator_const_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_char_ptr__std_vector_char__std_allocator_char____ { pub  fn constructor_2(this: Ptr<Self>, key: ParameterObject<RandomAccessIterator<i32> >, mapped: ParameterObject<RandomAccessIterator<i8> >, ) { let key = key.as_pointer(); let mapped = mapped.as_pointer(); Constructor::construct((field_ptr!(this, key_)), (((key ).clone()).bind_lvalue_const(),)) ;
Constructor::construct((field_ptr!(this, mapped_)), (((mapped ).clone()).bind_lvalue_const(),)) ;
} pub fn operator_add_assign ( this: LvalueRef<Self> , mut n : isize , ) -> LvalueRef<std___cpp2rust_flat_iterator_int__char____gnu_cxx___normal_iterator_const_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_char_ptr__std_vector_char__std_allocator_char____ > { let this = this.as_pointer(); {let __n: Value<isize> = Rc::new(RefCell::new((n ))); AdditionAssignment::addition_assignment((field_ptr!(this , key_) ).bind_lvalue(), __n.as_pointer().bind_lvalue_const()).as_pointer()} ;
{let __n: Value<isize> = Rc::new(RefCell::new((n ))); AdditionAssignment::addition_assignment((field_ptr!(this , mapped_) ).bind_lvalue(), __n.as_pointer().bind_lvalue_const()).as_pointer()} ;
return LvalueRef ::bind ( (this ).clone() ) ;
} }
impl IteratorTraits for std___cpp2rust_flat_iterator_int__char____gnu_cxx___normal_iterator_const_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_char_ptr__std_vector_char__std_allocator_char____ { type DifferenceType = isize ; type ValueType = (Value<i32>, Value<i8>) ; type Pointer = std___cpp2rust_flat_iterator_int__char____gnu_cxx___normal_iterator_const_int_ptr__std_vector_int______gnu_cxx___normal_iterator_char_ptr__std_vector_char____pointer ; type Reference = (Value<LvalueRef<Const<i32 >>>, Value<LvalueRef<i8 >>) ; type IteratorCategory = InputIteratorTag ; }
pub fn operator_eq_80(
    a: LvalueRef<Const<std___cpp2rust_flat_iterator_int__const_char____gnu_cxx___normal_iterator_const_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_const_char_ptr__std_vector_char__std_allocator_char____ >>,
    b: LvalueRef<Const<std___cpp2rust_flat_iterator_int__const_char____gnu_cxx___normal_iterator_const_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_const_char_ptr__std_vector_char__std_allocator_char____ >>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return Cpp17EqualityComparable::is_equal(
        (field_ptr!(a, key_)).bind_lvalue_const(),
        (field_ptr!(b, key_)).bind_lvalue_const(),
    );
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(16)]
pub struct std___cpp2rust_flat_iterator_int__const_char____gnu_cxx___normal_iterator_const_int_ptr__std_vector_int______gnu_cxx___normal_iterator_const_char_ptr__std_vector_char____pointer
{
    #[offset(0)]
    #[byte_size(16)]
    pub value: (Value<LvalueRef<Const<i32>>>, Value<LvalueRef<Const<i8>>>),
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(16)]
pub struct std___cpp2rust_flat_iterator_int__const_char____gnu_cxx___normal_iterator_const_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_const_char_ptr__std_vector_char__std_allocator_char____
{
    #[offset(0)]
    #[byte_size(8)]
    pub key_: RandomAccessIterator<i32>,
    #[offset(8)]
    #[byte_size(8)]
    pub mapped_: RandomAccessIterator<i8>,
}
impl std___cpp2rust_flat_iterator_int__const_char____gnu_cxx___normal_iterator_const_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_const_char_ptr__std_vector_char__std_allocator_char____ { pub  fn constructor_2(this: Ptr<Self>, key: ParameterObject<RandomAccessIterator<i32> >, mapped: ParameterObject<RandomAccessIterator<i8> >, ) { let key = key.as_pointer(); let mapped = mapped.as_pointer(); Constructor::construct((field_ptr!(this, key_)), (((key ).clone()).bind_lvalue_const(),)) ;
Constructor::construct((field_ptr!(this, mapped_)), (((mapped ).clone()).bind_lvalue_const(),)) ;
} pub fn operator_deref ( this: LvalueRef<Const<Self>> , __return: Ptr< (Value<LvalueRef<Const<i32 >>>, Value<LvalueRef<Const<i8 >>>) > , ) { let this = this.const_cast(); __return .write ( (Rc::new(RefCell::new(((Indirection::indirection((field_ptr!(this , key_) ).bind_lvalue_const())).const_cast() ).bind_lvalue_const())), Rc::new(RefCell::new(((Indirection::indirection((field_ptr!(this , mapped_) ).bind_lvalue_const())).const_cast() ).bind_lvalue_const()))) ) ;
return ;
;
} pub fn operator_inc_7 ( this: LvalueRef<Self> , ) -> LvalueRef<std___cpp2rust_flat_iterator_int__const_char____gnu_cxx___normal_iterator_const_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_const_char_ptr__std_vector_char__std_allocator_char____ > { let this = this.as_pointer(); PrefixIncrement::prefix_increment((field_ptr!(this , key_) ).bind_lvalue()).as_pointer() ;
PrefixIncrement::prefix_increment((field_ptr!(this , mapped_) ).bind_lvalue()).as_pointer() ;
return LvalueRef ::bind ( (this ).clone() ) ;
} }
impl IteratorTraits for std___cpp2rust_flat_iterator_int__const_char____gnu_cxx___normal_iterator_const_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_const_char_ptr__std_vector_char__std_allocator_char____ { type DifferenceType = isize ; type ValueType = (Value<i32>, Value<i8>) ; type Pointer = std___cpp2rust_flat_iterator_int__const_char____gnu_cxx___normal_iterator_const_int_ptr__std_vector_int______gnu_cxx___normal_iterator_const_char_ptr__std_vector_char____pointer ; type Reference = (Value<LvalueRef<Const<i32 >>>, Value<LvalueRef<Const<i8 >>>) ; type IteratorCategory = InputIteratorTag ; }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(16)]
pub struct std___cpp2rust_flat_iterator_int__int____gnu_cxx___normal_iterator_const_int_ptr__std_vector_int______gnu_cxx___normal_iterator_int_ptr__std_vector_int____pointer
{
    #[offset(0)]
    #[byte_size(16)]
    pub value: (Value<LvalueRef<Const<i32>>>, Value<LvalueRef<i32>>),
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(16)]
pub struct std___cpp2rust_flat_iterator_int__int____gnu_cxx___normal_iterator_const_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____
{
    #[offset(0)]
    #[byte_size(8)]
    pub key_: RandomAccessIterator<i32>,
    #[offset(8)]
    #[byte_size(8)]
    pub mapped_: RandomAccessIterator<i32>,
}
impl std___cpp2rust_flat_iterator_int__int____gnu_cxx___normal_iterator_const_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____ { }
impl IteratorTraits for std___cpp2rust_flat_iterator_int__int____gnu_cxx___normal_iterator_const_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____ { type DifferenceType = isize ; type ValueType = (Value<i32>, Value<i32>) ; type Pointer = std___cpp2rust_flat_iterator_int__int____gnu_cxx___normal_iterator_const_int_ptr__std_vector_int______gnu_cxx___normal_iterator_int_ptr__std_vector_int____pointer ; type Reference = (Value<LvalueRef<Const<i32 >>>, Value<LvalueRef<i32 >>) ; type IteratorCategory = InputIteratorTag ; }
pub fn operator_eq_81(
    a: LvalueRef<Const<std___cpp2rust_flat_iterator_int__const_int____gnu_cxx___normal_iterator_const_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_const_int_ptr__std_vector_int__std_allocator_int____ >>,
    b: LvalueRef<Const<std___cpp2rust_flat_iterator_int__const_int____gnu_cxx___normal_iterator_const_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_const_int_ptr__std_vector_int__std_allocator_int____ >>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return Cpp17EqualityComparable::is_equal(
        (field_ptr!(a, key_)).bind_lvalue_const(),
        (field_ptr!(b, key_)).bind_lvalue_const(),
    );
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(16)]
pub struct std___cpp2rust_flat_iterator_int__const_int____gnu_cxx___normal_iterator_const_int_ptr__std_vector_int______gnu_cxx___normal_iterator_const_int_ptr__std_vector_int____pointer
{
    #[offset(0)]
    #[byte_size(16)]
    pub value: (Value<LvalueRef<Const<i32>>>, Value<LvalueRef<Const<i32>>>),
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(16)]
pub struct std___cpp2rust_flat_iterator_int__const_int____gnu_cxx___normal_iterator_const_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_const_int_ptr__std_vector_int__std_allocator_int____
{
    #[offset(0)]
    #[byte_size(8)]
    pub key_: RandomAccessIterator<i32>,
    #[offset(8)]
    #[byte_size(8)]
    pub mapped_: RandomAccessIterator<i32>,
}
impl std___cpp2rust_flat_iterator_int__const_int____gnu_cxx___normal_iterator_const_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_const_int_ptr__std_vector_int__std_allocator_int____ { pub  fn constructor_2(this: Ptr<Self>, key: ParameterObject<RandomAccessIterator<i32> >, mapped: ParameterObject<RandomAccessIterator<i32> >, ) { let key = key.as_pointer(); let mapped = mapped.as_pointer(); Constructor::construct((field_ptr!(this, key_)), (((key ).clone()).bind_lvalue_const(),)) ;
Constructor::construct((field_ptr!(this, mapped_)), (((mapped ).clone()).bind_lvalue_const(),)) ;
} pub fn operator_deref ( this: LvalueRef<Const<Self>> , __return: Ptr< (Value<LvalueRef<Const<i32 >>>, Value<LvalueRef<Const<i32 >>>) > , ) { let this = this.const_cast(); __return .write ( (Rc::new(RefCell::new(((Indirection::indirection((field_ptr!(this , key_) ).bind_lvalue_const())).const_cast() ).bind_lvalue_const())), Rc::new(RefCell::new(((Indirection::indirection((field_ptr!(this , mapped_) ).bind_lvalue_const())).const_cast() ).bind_lvalue_const()))) ) ;
return ;
;
} pub fn operator_inc_7 ( this: LvalueRef<Self> , ) -> LvalueRef<std___cpp2rust_flat_iterator_int__const_int____gnu_cxx___normal_iterator_const_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_const_int_ptr__std_vector_int__std_allocator_int____ > { let this = this.as_pointer(); PrefixIncrement::prefix_increment((field_ptr!(this , key_) ).bind_lvalue()).as_pointer() ;
PrefixIncrement::prefix_increment((field_ptr!(this , mapped_) ).bind_lvalue()).as_pointer() ;
return LvalueRef ::bind ( (this ).clone() ) ;
} }
impl IteratorTraits for std___cpp2rust_flat_iterator_int__const_int____gnu_cxx___normal_iterator_const_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_const_int_ptr__std_vector_int__std_allocator_int____ { type DifferenceType = isize ; type ValueType = (Value<i32>, Value<i32>) ; type Pointer = std___cpp2rust_flat_iterator_int__const_int____gnu_cxx___normal_iterator_const_int_ptr__std_vector_int______gnu_cxx___normal_iterator_const_int_ptr__std_vector_int____pointer ; type Reference = (Value<LvalueRef<Const<i32 >>>, Value<LvalueRef<Const<i32 >>>) ; type IteratorCategory = InputIteratorTag ; }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(16)]
pub struct std___cpp2rust_flat_iterator_int__std_basic_string_char___std___cpp2rust_deque_iterator_int__true___std___cpp2rust_deque_iterator_std_basic_string_char___false___pointer
{
    #[offset(0)]
    #[byte_size(16)]
    pub value: (Value<LvalueRef<Const<i32>>>, Value<LvalueRef<Vec<i8>>>),
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(48)]
pub struct std___cpp2rust_flat_iterator_int__std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_deque_iterator_int__true___std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false__ { #[offset(0)] #[byte_size(24)] pub key_ : std___cpp2rust_deque_iterator_int__true_ , #[offset(24)] #[byte_size(24)] pub mapped_ : std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_ , }
impl std___cpp2rust_flat_iterator_int__std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_deque_iterator_int__true___std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false__ { }
impl IteratorTraits for std___cpp2rust_flat_iterator_int__std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_deque_iterator_int__true___std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false__ { type DifferenceType = isize ; type ValueType = (Value<i32>, Value<Vec<i8>>) ; type Pointer = std___cpp2rust_flat_iterator_int__std_basic_string_char___std___cpp2rust_deque_iterator_int__true___std___cpp2rust_deque_iterator_std_basic_string_char___false___pointer ; type Reference = (Value<LvalueRef<Const<i32 >>>, Value<LvalueRef<Vec<i8> >>) ; type IteratorCategory = InputIteratorTag ; }
pub fn operator_eq_82(
    a: LvalueRef<Const<std___cpp2rust_flat_iterator_int__const_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_deque_iterator_int__true___std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true__ >>,
    b: LvalueRef<Const<std___cpp2rust_flat_iterator_int__const_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_deque_iterator_int__true___std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true__ >>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return ({
        operator_eq_37(
            LvalueRef::bind(field_ptr!(a, key_)),
            LvalueRef::bind(field_ptr!(b, key_)),
        )
    });
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(16)]
pub struct std___cpp2rust_flat_iterator_int__const_std_basic_string_char___std___cpp2rust_deque_iterator_int__true___std___cpp2rust_deque_iterator_std_basic_string_char___true___pointer
{
    #[offset(0)]
    #[byte_size(16)]
    pub value: (
        Value<LvalueRef<Const<i32>>>,
        Value<LvalueRef<Const<Vec<i8>>>>,
    ),
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(48)]
pub struct std___cpp2rust_flat_iterator_int__const_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_deque_iterator_int__true___std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true__ { #[offset(0)] #[byte_size(24)] pub key_ : std___cpp2rust_deque_iterator_int__true_ , #[offset(24)] #[byte_size(24)] pub mapped_ : std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ , }
impl std___cpp2rust_flat_iterator_int__const_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_deque_iterator_int__true___std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true__ { pub  fn constructor_2(this: Ptr<Self>, mut key: std___cpp2rust_deque_iterator_int__true_ , mut mapped: std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ , ) { field!(this, key_).write((key ).clone() ); field!(this, mapped_).write((mapped ).clone() ); } pub fn operator_deref ( this: LvalueRef<Const<Self>> , __return: Ptr< (Value<LvalueRef<Const<i32 >>>, Value<LvalueRef<Const<Vec<i8> >>>) > , ) { let this = this.const_cast(); __return .write ( (Rc::new(RefCell::new(((( { std___cpp2rust_deque_iterator_int__true_ :: operator_deref ( LvalueRef::bind(field_ptr!(this , key_) ) , ) } ) ).const_cast() ).bind_lvalue_const())), Rc::new(RefCell::new(((( { std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ :: operator_deref ( LvalueRef::bind(field_ptr!(this , mapped_) ) , ) } ) ).const_cast() ).bind_lvalue_const()))) ) ;
return ;
;
} pub fn operator_inc_7 ( this: LvalueRef<Self> , ) -> LvalueRef<std___cpp2rust_flat_iterator_int__const_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_deque_iterator_int__true___std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true__ > { let this = this.as_pointer(); std___cpp2rust_deque_iterator_int__true_ :: operator_inc_7 ( LvalueRef::bind(field_ptr!(this , key_) ) , ) ;
std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ :: operator_inc_7 ( LvalueRef::bind(field_ptr!(this , mapped_) ) , ) ;
return LvalueRef ::bind ( (this ).clone() ) ;
} }
impl IteratorTraits for std___cpp2rust_flat_iterator_int__const_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_deque_iterator_int__true___std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true__ { type DifferenceType = isize ; type ValueType = (Value<i32>, Value<Vec<i8>>) ; type Pointer = std___cpp2rust_flat_iterator_int__const_std_basic_string_char___std___cpp2rust_deque_iterator_int__true___std___cpp2rust_deque_iterator_std_basic_string_char___true___pointer ; type Reference = (Value<LvalueRef<Const<i32 >>>, Value<LvalueRef<Const<Vec<i8> >>>) ; type IteratorCategory = InputIteratorTag ; }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(1)]
pub struct std___cpp2rust_flat_map_std_basic_string_char___int__std_less_std_basic_string_char____std_vector_std_basic_string_char____std_vector_int___true__value_compare
{
    #[offset(0)]
    #[byte_size(1)]
    compare_: std_less_std_basic_string_char__std_char_traits_char___std_allocator_char___,
}
impl std___cpp2rust_flat_map_std_basic_string_char___int__std_less_std_basic_string_char____std_vector_std_basic_string_char____std_vector_int___true__value_compare { }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(48)]
pub struct std___cpp2rust_flat_map_std_basic_string_char___int__std_less_std_basic_string_char____std_vector_std_basic_string_char____std_vector_int___true__containers
{
    #[offset(0)]
    #[byte_size(24)]
    pub keys: CxxVector<Vec<i8>>,
    #[offset(24)]
    #[byte_size(24)]
    pub values: CxxVector<i32>,
}
impl std___cpp2rust_flat_map_std_basic_string_char___int__std_less_std_basic_string_char____std_vector_std_basic_string_char____std_vector_int___true__containers { pub  fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<std___cpp2rust_flat_map_std_basic_string_char___int__std_less_std_basic_string_char____std_vector_std_basic_string_char____std_vector_int___true__containers >, ) { let _a0 = _a0.as_pointer(); CxxVector::construct((field_ptr!(this, keys)), ((field_ptr!(_a0 , keys) ).bind_rvalue(),)) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, keys)));
 } }); CxxVector::construct((field_ptr!(this, values)), ((field_ptr!(_a0 , values) ).bind_rvalue(),)) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, values)));
 } }); } pub  fn constructor_1(this: Ptr<Self>, ) { CxxVector::construct((field_ptr!(this, keys)), ()) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, keys)));
 } }); CxxVector::construct((field_ptr!(this, values)), ()) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, values)));
 } }); } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(56)]
pub struct std___cpp2rust_flat_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int__std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______std_vector_int__std_allocator_int____true_ { #[offset(0)] #[byte_size(48)] c_ : std___cpp2rust_flat_map_std_basic_string_char___int__std_less_std_basic_string_char____std_vector_std_basic_string_char____std_vector_int___true__containers , #[offset(48)] #[byte_size(1)] compare_ : std_less_std_basic_string_char__std_char_traits_char___std_allocator_char___ , }
impl std___cpp2rust_flat_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int__std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______std_vector_int__std_allocator_int____true_ { pub  fn constructor_1(this: Ptr<Self>, ) { std___cpp2rust_flat_map_std_basic_string_char___int__std_less_std_basic_string_char____std_vector_std_basic_string_char____std_vector_int___true__containers::constructor_1(field_ptr!(this, c_)) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, c_)));
 } }); field!(this, compare_).write(<std_less_std_basic_string_char__std_char_traits_char___std_allocator_char___ >::default() ); } pub  fn constructor_8(this: Ptr<Self>, values: ParameterObject<CxxInitializerList<(Value<Vec<i8>>, Value<i32>)> >, compare: LvalueRef<Const<std_less_std_basic_string_char__std_char_traits_char___std_allocator_char___ >>, ) { let values = values.as_pointer(); let compare = compare.const_cast(); std___cpp2rust_flat_map_std_basic_string_char___int__std_less_std_basic_string_char____std_vector_std_basic_string_char____std_vector_int___true__containers::constructor_1(field_ptr!(this, c_)) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, c_)));
 } }); field!(this, compare_).write(compare.read() ); ( { std___cpp2rust_flat_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int__std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______std_vector_int__std_allocator_int____true_::insert_36_const_struct_std_pair_class_std_basic_string_char___int__ptr_0 ( LvalueRef::bind(this.clone()) , ({ ((*values.upgrade().deref()) ).begin() }) , ({ ((*values.upgrade().deref()) ).end() }) , ) } ) ;
} pub fn begin_14 ( this: LvalueRef<Self> , ) -> std___cpp2rust_flat_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____int____gnu_cxx___normal_iterator_const_std_basic_string_char__std_char_traits_char___std_allocator_char___ptr__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_________gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____ { let _noexcept = ::libcc2rs::NoExcept::new(); let this = this.as_pointer(); { temporary!(__tmp_22: Value<RandomAccessIterator<Vec<i8>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));temporary!(__tmp_23: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));return { let __v: Value<std___cpp2rust_flat_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____int____gnu_cxx___normal_iterator_const_std_basic_string_char__std_char_traits_char___std_allocator_char___ptr__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_________gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_flat_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____int____gnu_cxx___normal_iterator_const_std_basic_string_char__std_char_traits_char___std_allocator_char___ptr__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_________gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____::constructor_2(__v.as_pointer(), ParameterObject::bind(temporary!(__tmp_22 = Rc::new(RefCell::new(((*this .upgrade().deref()) . c_ . keys ).begin() )))) , ParameterObject::bind(temporary!(__tmp_23 = Rc::new(RefCell::new(((*this .upgrade().deref()) . c_ . values ).begin() )))) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } } ;
} pub fn end_15 ( this: LvalueRef<Self> , ) -> std___cpp2rust_flat_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____int____gnu_cxx___normal_iterator_const_std_basic_string_char__std_char_traits_char___std_allocator_char___ptr__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_________gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____ { let _noexcept = ::libcc2rs::NoExcept::new(); let this = this.as_pointer(); { temporary!(__tmp_24: Value<RandomAccessIterator<Vec<i8>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));temporary!(__tmp_25: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));return { let __v: Value<std___cpp2rust_flat_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____int____gnu_cxx___normal_iterator_const_std_basic_string_char__std_char_traits_char___std_allocator_char___ptr__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_________gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_flat_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____int____gnu_cxx___normal_iterator_const_std_basic_string_char__std_char_traits_char___std_allocator_char___ptr__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_________gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____::constructor_2(__v.as_pointer(), ParameterObject::bind(temporary!(__tmp_24 = Rc::new(RefCell::new(((*this .upgrade().deref()) . c_ . keys ).end() )))) , ParameterObject::bind(temporary!(__tmp_25 = Rc::new(RefCell::new(((*this .upgrade().deref()) . c_ . values ).end() )))) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } } ;
} pub fn begin_16 ( this: LvalueRef<Const<Self>> , ) -> std___cpp2rust_flat_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____const_int____gnu_cxx___normal_iterator_const_std_basic_string_char__std_char_traits_char___std_allocator_char___ptr__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_________gnu_cxx___normal_iterator_const_int_ptr__std_vector_int__std_allocator_int____ { let _noexcept = ::libcc2rs::NoExcept::new(); let this = this.const_cast(); { temporary!(__tmp_26: Value<RandomAccessIterator<Vec<i8>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));temporary!(__tmp_27: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));return { let __v: Value<std___cpp2rust_flat_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____const_int____gnu_cxx___normal_iterator_const_std_basic_string_char__std_char_traits_char___std_allocator_char___ptr__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_________gnu_cxx___normal_iterator_const_int_ptr__std_vector_int__std_allocator_int____ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_flat_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____const_int____gnu_cxx___normal_iterator_const_std_basic_string_char__std_char_traits_char___std_allocator_char___ptr__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_________gnu_cxx___normal_iterator_const_int_ptr__std_vector_int__std_allocator_int____::constructor_2(__v.as_pointer(), ParameterObject::bind(temporary!(__tmp_26 = Rc::new(RefCell::new(((*this .upgrade().deref()) . c_ . keys ).begin() )))) , ParameterObject::bind(temporary!(__tmp_27 = Rc::new(RefCell::new(((*this .upgrade().deref()) . c_ . values ).begin() )))) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } } ;
} pub fn end_17 ( this: LvalueRef<Const<Self>> , ) -> std___cpp2rust_flat_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____const_int____gnu_cxx___normal_iterator_const_std_basic_string_char__std_char_traits_char___std_allocator_char___ptr__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_________gnu_cxx___normal_iterator_const_int_ptr__std_vector_int__std_allocator_int____ { let _noexcept = ::libcc2rs::NoExcept::new(); let this = this.const_cast(); { temporary!(__tmp_28: Value<RandomAccessIterator<Vec<i8>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));temporary!(__tmp_29: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));return { let __v: Value<std___cpp2rust_flat_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____const_int____gnu_cxx___normal_iterator_const_std_basic_string_char__std_char_traits_char___std_allocator_char___ptr__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_________gnu_cxx___normal_iterator_const_int_ptr__std_vector_int__std_allocator_int____ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_flat_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____const_int____gnu_cxx___normal_iterator_const_std_basic_string_char__std_char_traits_char___std_allocator_char___ptr__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_________gnu_cxx___normal_iterator_const_int_ptr__std_vector_int__std_allocator_int____::constructor_2(__v.as_pointer(), ParameterObject::bind(temporary!(__tmp_28 = Rc::new(RefCell::new(((*this .upgrade().deref()) . c_ . keys ).end() )))) , ParameterObject::bind(temporary!(__tmp_29 = Rc::new(RefCell::new(((*this .upgrade().deref()) . c_ . values ).end() )))) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } } ;
} pub fn empty ( this: LvalueRef<Const<Self>> , ) -> bool { let this = this.const_cast(); return ((*this .upgrade().deref()) . c_ . keys ).empty() ;
} pub fn size ( this: LvalueRef<Const<Self>> , ) -> usize { let this = this.const_cast(); return ((*this .upgrade().deref()) . c_ . keys ).size() ;
} pub fn insert_32 ( this: LvalueRef<Self> , __return: Ptr< (Value<std___cpp2rust_flat_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____int____gnu_cxx___normal_iterator_const_std_basic_string_char__std_char_traits_char___std_allocator_char___ptr__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_________gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____>, Value<bool>) > , value: RvalueRef<(Value<Vec<i8>>, Value<i32>) >, ) { let this = this.as_pointer(); let value = value.as_pointer(); ( { std___cpp2rust_flat_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int__std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______std_vector_int__std_allocator_int____true_::__insert_80_class_std_basic_string_char__int ( LvalueRef::bind(this.clone()) , __return.clone() , RvalueRef ::bind ( { ((*value.upgrade().deref()) ).0 .as_pointer()  } ) , RvalueRef ::bind ( { ((*value.upgrade().deref()) ).1 .as_pointer()  } ) , ) } ) ;
return ;
;
} pub fn extract ( this: RvalueRef<Self> , __return: Ptr< std___cpp2rust_flat_map_std_basic_string_char___int__std_less_std_basic_string_char____std_vector_std_basic_string_char____std_vector_int___true__containers > , ) { let this = this.as_pointer(); object!(extracted, (std___cpp2rust_flat_map_std_basic_string_char___int__std_less_std_basic_string_char____std_vector_std_basic_string_char____std_vector_int___true__containers ), |extracted| { CxxVector::construct((field_ptr!(extracted.clone(), keys)), ((field_ptr!(field_ptr!(this , c_) , keys) ).bind_rvalue(),)) ;
CxxVector::construct((field_ptr!(extracted.clone(), values)), ((field_ptr!(field_ptr!(this , c_) , values) ).bind_rvalue(),)) ;
} ); ;
;
( { std___cpp2rust_flat_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int__std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______std_vector_int__std_allocator_int____true_::clear ( LvalueRef::bind(this.clone()) , ) } ) ;
std___cpp2rust_flat_map_std_basic_string_char___int__std_less_std_basic_string_char____std_vector_std_basic_string_char____std_vector_int___true__containers::constructor_3(__return.clone(), RvalueRef::bind(extracted .as_pointer() )) ;
return ;
;
} pub fn replace ( this: LvalueRef<Self> , keys: RvalueRef<CxxVector<Vec<i8>> >, values: RvalueRef<CxxVector<i32> >, ) { let this = this.as_pointer(); let keys = keys.as_pointer(); let values = values.as_pointer(); MoveAssignable::move_assign((field_ptr!(field_ptr!(this , c_) , keys) ).bind_lvalue(), ((keys ).clone()).bind_rvalue()).as_pointer() ;
MoveAssignable::move_assign((field_ptr!(field_ptr!(this , c_) , values) ).bind_lvalue(), ((values ).clone()).bind_rvalue()).as_pointer() ;
} pub fn erase_43 ( this: LvalueRef<Self> , position : std___cpp2rust_flat_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____int____gnu_cxx___normal_iterator_const_std_basic_string_char__std_char_traits_char___std_allocator_char___ptr__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_________gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____ , ) -> std___cpp2rust_flat_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____int____gnu_cxx___normal_iterator_const_std_basic_string_char__std_char_traits_char___std_allocator_char___ptr__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_________gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____ { let this = this.as_pointer(); let position : Value<std___cpp2rust_flat_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____int____gnu_cxx___normal_iterator_const_std_basic_string_char__std_char_traits_char___std_allocator_char___ptr__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_________gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____ >  = Rc::new(RefCell::new(position)) ;
return { temporary!(__tmp_31: Value<RandomAccessIterator<Vec<i8>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));( { std___cpp2rust_flat_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int__std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______std_vector_int__std_allocator_int____true_::__erase ( LvalueRef::bind(this.clone()) , ( ( match (temporary!(__tmp_31 = Rc::new(RefCell::new(((*this .upgrade().deref()) . c_ . keys ).begin() ))),) { (__tmp_30,) => { {let __r: Value<isize> = Rc::new(RefCell::new(0)); Subtraction::subtraction(__r.as_pointer(), (field_ptr!(position .as_pointer() , key_) ).bind_lvalue_const(), ((__tmp_30 ).clone()).bind_lvalue_const()); __r.as_pointer().read()} } } ) as usize ) , 1_usize , ) } ) } ;
} pub fn erase_46 ( this: LvalueRef<Self> , key: LvalueRef<Const<Vec<i8> >>, ) -> usize { let this = this.as_pointer(); let key = key.const_cast(); return ( { std___cpp2rust_flat_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int__std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______std_vector_int__std_allocator_int____true_::__erase_key_82_class_std_basic_string_char_ ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (key ).clone() ) , ) } ) ;
} pub fn clear ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); CxxVector::clear((field_ptr!(field_ptr!(this , c_) , keys) ).bind_lvalue()) ;
CxxVector::clear((field_ptr!(field_ptr!(this , c_) , values) ).bind_lvalue()) ;
} pub fn count ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<Vec<i8> >>, ) -> usize { let this = this.const_cast(); let key = key.const_cast(); return ( ( { std___cpp2rust_flat_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int__std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______std_vector_int__std_allocator_int____true_::__upper_74_class_std_basic_string_char_ ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (key ).clone() ) , ) } ) ) . wrapping_sub ( ( { std___cpp2rust_flat_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int__std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______std_vector_int__std_allocator_int____true_::__lower_73_class_std_basic_string_char_ ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (key ).clone() ) , ) } ) ) ;
} pub fn contains ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<Vec<i8> >>, ) -> bool { let this = this.const_cast(); let key = key.const_cast(); return ({ ( { std___cpp2rust_flat_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int__std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______std_vector_int__std_allocator_int____true_::__find_75_class_std_basic_string_char_ ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (key ).clone() ) , ) } )  } != { ( { std___cpp2rust_flat_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int__std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______std_vector_int__std_allocator_int____true_::size ( LvalueRef::bind(this.clone()) , ) } )  }) ;
} pub fn lower_bound_61 ( this: LvalueRef<Self> , key: LvalueRef<Const<Vec<i8> >>, ) -> std___cpp2rust_flat_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____int____gnu_cxx___normal_iterator_const_std_basic_string_char__std_char_traits_char___std_allocator_char___ptr__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_________gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____ { let this = this.as_pointer(); let key = key.const_cast(); return ( { operator_add_75 ( ( { std___cpp2rust_flat_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int__std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______std_vector_int__std_allocator_int____true_::begin_14 ( LvalueRef::bind(this.clone()) , ) } ) , ( ( { std___cpp2rust_flat_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int__std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______std_vector_int__std_allocator_int____true_::__lower_73_class_std_basic_string_char_ ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (key ).clone() ) , ) } ) as isize ) , ) } ) ;
} fn __sort ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); object!(order, (CxxVector<u64> ), |order| ( { __cpp2rust_flat_order_62 ( order.clone() , LvalueRef ::bind ( field_ptr!(field_ptr!(this , c_) , keys) ) , LvalueRef ::bind ( field_ptr!(this , compare_) ) , ) } ) ); ;
;
( { __cpp2rust_flat_permute_67 ( LvalueRef ::bind ( field_ptr!(field_ptr!(this , c_) , keys) ) , LvalueRef ::bind ( order .as_pointer() ) , ) } ) ;
( { __cpp2rust_flat_permute_69 ( LvalueRef ::bind ( field_ptr!(field_ptr!(this , c_) , values) ) , LvalueRef ::bind ( order .as_pointer() ) , ) } ) ;
} fn __erase ( this: LvalueRef<Self> , mut position : usize , mut count : usize , ) -> std___cpp2rust_flat_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____int____gnu_cxx___normal_iterator_const_std_basic_string_char__std_char_traits_char___std_allocator_char___ptr__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_________gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____ { let this = this.as_pointer(); { temporary!(__tmp_34: Value<RandomAccessIterator<Vec<i8>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));temporary!(__tmp_33: Value<RandomAccessIterator<Vec<i8>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));temporary!(__tmp_32: Value<RandomAccessIterator<Vec<i8>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));temporary!(__tmp_37: Value<RandomAccessIterator<Vec<i8>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));temporary!(__tmp_36: Value<RandomAccessIterator<Vec<i8>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));temporary!(__tmp_35: Value<RandomAccessIterator<Vec<i8>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));CxxVector::erase_range((field_ptr!(field_ptr!(this , c_) , keys) ).bind_lvalue(), (temporary!(__tmp_32, Constructor::construct((__tmp_32.as_pointer()), ((temporary!(__tmp_33, {let __n: Value<isize> = Rc::new(RefCell::new((( position as isize ) ))); Addition::addition((__tmp_33.as_pointer()), (temporary!(__tmp_34 = Rc::new(RefCell::new(((*this .upgrade().deref()) . c_ . keys ).begin() )))).bind_lvalue_const(), __n.as_pointer().bind_lvalue_const())} )).bind_lvalue_const(),)) )).bind_parameter_object(), (temporary!(__tmp_35, Constructor::construct((__tmp_35.as_pointer()), ((temporary!(__tmp_36, {let __n: Value<isize> = Rc::new(RefCell::new((( ( ( position ) . wrapping_add ( count ) ) as isize ) ))); Addition::addition((__tmp_36.as_pointer()), (temporary!(__tmp_37 = Rc::new(RefCell::new(((*this .upgrade().deref()) . c_ . keys ).begin() )))).bind_lvalue_const(), __n.as_pointer().bind_lvalue_const())} )).bind_lvalue_const(),)) )).bind_parameter_object()) } ;
{ temporary!(__tmp_40: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));temporary!(__tmp_39: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));temporary!(__tmp_38: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));temporary!(__tmp_43: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));temporary!(__tmp_42: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));temporary!(__tmp_41: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));CxxVector::erase_range((field_ptr!(field_ptr!(this , c_) , values) ).bind_lvalue(), (temporary!(__tmp_38, Constructor::construct((__tmp_38.as_pointer()), ((temporary!(__tmp_39, {let __n: Value<isize> = Rc::new(RefCell::new((( position as isize ) ))); Addition::addition((__tmp_39.as_pointer()), (temporary!(__tmp_40 = Rc::new(RefCell::new(((*this .upgrade().deref()) . c_ . values ).begin() )))).bind_lvalue_const(), __n.as_pointer().bind_lvalue_const())} )).bind_lvalue_const(),)) )).bind_parameter_object(), (temporary!(__tmp_41, Constructor::construct((__tmp_41.as_pointer()), ((temporary!(__tmp_42, {let __n: Value<isize> = Rc::new(RefCell::new((( ( ( position ) . wrapping_add ( count ) ) as isize ) ))); Addition::addition((__tmp_42.as_pointer()), (temporary!(__tmp_43 = Rc::new(RefCell::new(((*this .upgrade().deref()) . c_ . values ).begin() )))).bind_lvalue_const(), __n.as_pointer().bind_lvalue_const())} )).bind_lvalue_const(),)) )).bind_parameter_object()) } ;
return ( { operator_add_75 ( ( { std___cpp2rust_flat_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int__std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______std_vector_int__std_allocator_int____true_::begin_14 ( LvalueRef::bind(this.clone()) , ) } ) , ( position as isize ) , ) } ) ;
} pub  fn constructor_16(this: Ptr<Self>, _a0: RvalueRef<std___cpp2rust_flat_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int__std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______std_vector_int__std_allocator_int____true_ >, ) { let _a0 = _a0.as_pointer(); std___cpp2rust_flat_map_std_basic_string_char___int__std_less_std_basic_string_char____std_vector_std_basic_string_char____std_vector_int___true__containers::constructor_3(field_ptr!(this, c_), RvalueRef::bind(field_ptr!(_a0 , c_) )) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, c_)));
 } }); field!(this, compare_).write({ (*_a0.upgrade().deref()) . compare_  } ); } pub fn emplace_29_const_char__ref_arr2arr_int ( this: LvalueRef<Self> , __return: Ptr< (Value<std___cpp2rust_flat_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____int____gnu_cxx___normal_iterator_const_std_basic_string_char__std_char_traits_char___std_allocator_char___ptr__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_________gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____>, Value<bool>) > , args_0 : Ptr< i8 > , args_1: RvalueRef<i32 >, ) { let this = this.as_pointer(); let args_1 = args_1.as_pointer(); let value : Value<(Value<Vec<i8>>, Value<i32>) > = Rc::new(RefCell::new((Rc::new(RefCell::new(({let mut __bytes = (args_0 ).to_c_bytes(); __bytes.push(0); __bytes} ))), Rc::new(RefCell::new(((args_1.read()) )))) )) ;
;
let _dtor_value = DestroyGuard::new(&value) ;
;
( { std___cpp2rust_flat_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int__std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______std_vector_int__std_allocator_int____true_::__insert_80_class_std_basic_string_char__int ( LvalueRef::bind(this.clone()) , __return.clone() , RvalueRef ::bind ( { ((*value.borrow()) ).0 .as_pointer()  } ) , RvalueRef ::bind ( { ((*value.borrow()) ).1 .as_pointer()  } ) , ) } ) ;
return ;
;
} pub fn insert_36_const_struct_std_pair_class_std_basic_string_char___int__ptr_0 ( this: LvalueRef<Self> , mut first : Ptr< (Value<Vec<i8>>, Value<i32>) > , mut last : Ptr< (Value<Vec<i8>>, Value<i32>) > , ) { let this = this.as_pointer(); 'loop_: while ({ (first ).clone() } != { (last ).clone() }) { ( { std___cpp2rust_flat_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int__std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______std_vector_int__std_allocator_int____true_::__append_76_const_struct_std_pair_class_std_basic_string_char___int__ref ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (first ).clone() ) , ) } ) ;
first . prefix_inc () ;
} ( { std___cpp2rust_flat_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int__std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______std_vector_int__std_allocator_int____true_::__sort ( LvalueRef::bind(this.clone()) , ) } ) ;
} fn __lower_73_class_std_basic_string_char_ ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<Vec<i8> >>, ) -> usize { let this = this.const_cast(); let key = key.const_cast(); return ( { __cpp2rust_flat_bound_51 ( LvalueRef ::bind ( field_ptr!(field_ptr!(this , c_) , keys) ) , LvalueRef ::bind ( (key ).clone() ) , LvalueRef ::bind ( field_ptr!(this , compare_) ) , ) } ) ;
} fn __upper_74_class_std_basic_string_char_ ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<Vec<i8> >>, ) -> usize { let this = this.const_cast(); let key = key.const_cast(); return ( { __cpp2rust_flat_bound_52 ( LvalueRef ::bind ( field_ptr!(field_ptr!(this , c_) , keys) ) , LvalueRef ::bind ( (key ).clone() ) , LvalueRef ::bind ( field_ptr!(this , compare_) ) , ) } ) ;
} fn __find_75_class_std_basic_string_char_ ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<Vec<i8> >>, ) -> usize { let this = this.const_cast(); let key = key.const_cast(); let mut position : usize = ( { std___cpp2rust_flat_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int__std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______std_vector_int__std_allocator_int____true_::__lower_73_class_std_basic_string_char_ ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (key ).clone() ) , ) } ) ;
;
;
return if ( ( position < ( { std___cpp2rust_flat_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int__std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______std_vector_int__std_allocator_int____true_::size ( LvalueRef::bind(this.clone()) , ) } ) ) ) && ( ( { std_less_std_basic_string_char__std_char_traits_char___std_allocator_char___ :: operator_call ( LvalueRef::bind(field_ptr!(this , compare_) ) , LvalueRef ::bind ( (key ).clone() ) , LvalueRef ::bind ( ({ ((*this .upgrade().deref()) . c_ . keys ).element((position )) }) ) , ) } ) ) { ( { std___cpp2rust_flat_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int__std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______std_vector_int__std_allocator_int____true_::size ( LvalueRef::bind(this.clone()) , ) } ) } else { position } ;
} fn __append_76_const_struct_std_pair_class_std_basic_string_char___int__ref ( this: LvalueRef<Self> , value: LvalueRef<Const<(Value<Vec<i8>>, Value<i32>) >>, ) { let this = this.as_pointer(); let value = value.const_cast(); object!(converted, ((Value<Vec<i8>>, Value<i32>) ), |converted| Constructor::construct((converted.clone()), (((value ).clone()).bind_lvalue_const(),)) ); ;
;
{ temporary!(__tmp_44: Value<RandomAccessIterator<Vec<i8>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));CxxVector::insert((field_ptr!(field_ptr!(this , c_) , keys) ).bind_lvalue(), (temporary!(__tmp_44, Constructor::construct((__tmp_44.as_pointer()), ((({ Rc::new(RefCell::new(((*this .upgrade().deref()) . c_ . keys ).end() )) }).as_pointer()).bind_lvalue_const(),)) )).bind_parameter_object(), ({ ((*converted.borrow()) ).0 .as_pointer()  }).bind_rvalue()) } ;
{ temporary!(__tmp_45: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));CxxVector::insert((field_ptr!(field_ptr!(this , c_) , values) ).bind_lvalue(), (temporary!(__tmp_45, Constructor::construct((__tmp_45.as_pointer()), ((({ Rc::new(RefCell::new(((*this .upgrade().deref()) . c_ . values ).end() )) }).as_pointer()).bind_lvalue_const(),)) )).bind_parameter_object(), ({ (*((*converted.borrow()) ).1.borrow())  })) } ;
} fn __insert_at_79_class_std_basic_string_char_ ( this: LvalueRef<Self> , mut position : usize , key: RvalueRef<Vec<i8> >, ) { let this = this.as_pointer(); let key = key.as_pointer(); { temporary!(__tmp_48: Value<RandomAccessIterator<Vec<i8>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));temporary!(__tmp_47: Value<RandomAccessIterator<Vec<i8>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));temporary!(__tmp_46: Value<RandomAccessIterator<Vec<i8>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));CxxVector::emplace((field_ptr!(field_ptr!(this , c_) , keys) ).bind_lvalue(), (temporary!(__tmp_46, Constructor::construct((__tmp_46.as_pointer()), ((temporary!(__tmp_47, {let __n: Value<isize> = Rc::new(RefCell::new((( position as isize ) ))); Addition::addition((__tmp_47.as_pointer()), (temporary!(__tmp_48 = Rc::new(RefCell::new(((*this .upgrade().deref()) . c_ . keys ).begin() )))).bind_lvalue_const(), __n.as_pointer().bind_lvalue_const())} )).bind_lvalue_const(),)) )).bind_parameter_object(), (<RvalueRef<Vec<i8> >>::bind((key ).clone() ),)) } ;
{ temporary!(__tmp_51: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));temporary!(__tmp_50: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));temporary!(__tmp_49: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));CxxVector::emplace((field_ptr!(field_ptr!(this , c_) , values) ).bind_lvalue(), (temporary!(__tmp_49, Constructor::construct((__tmp_49.as_pointer()), ((temporary!(__tmp_50, {let __n: Value<isize> = Rc::new(RefCell::new((( position as isize ) ))); Addition::addition((__tmp_50.as_pointer()), (temporary!(__tmp_51 = Rc::new(RefCell::new(((*this .upgrade().deref()) . c_ . values ).begin() )))).bind_lvalue_const(), __n.as_pointer().bind_lvalue_const())} )).bind_lvalue_const(),)) )).bind_parameter_object(), 0_i32 ) } ;
} fn __insert_at_79_class_std_basic_string_char__int ( this: LvalueRef<Self> , mut position : usize , key: RvalueRef<Vec<i8> >, args: RvalueRef<i32 >, ) { let this = this.as_pointer(); let key = key.as_pointer(); let args = args.as_pointer(); { temporary!(__tmp_54: Value<RandomAccessIterator<Vec<i8>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));temporary!(__tmp_53: Value<RandomAccessIterator<Vec<i8>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));temporary!(__tmp_52: Value<RandomAccessIterator<Vec<i8>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));CxxVector::emplace((field_ptr!(field_ptr!(this , c_) , keys) ).bind_lvalue(), (temporary!(__tmp_52, Constructor::construct((__tmp_52.as_pointer()), ((temporary!(__tmp_53, {let __n: Value<isize> = Rc::new(RefCell::new((( position as isize ) ))); Addition::addition((__tmp_53.as_pointer()), (temporary!(__tmp_54 = Rc::new(RefCell::new(((*this .upgrade().deref()) . c_ . keys ).begin() )))).bind_lvalue_const(), __n.as_pointer().bind_lvalue_const())} )).bind_lvalue_const(),)) )).bind_parameter_object(), (<RvalueRef<Vec<i8> >>::bind((key ).clone() ),)) } ;
{ temporary!(__tmp_57: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));temporary!(__tmp_56: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));temporary!(__tmp_55: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));CxxVector::emplace((field_ptr!(field_ptr!(this , c_) , values) ).bind_lvalue(), (temporary!(__tmp_55, Constructor::construct((__tmp_55.as_pointer()), ((temporary!(__tmp_56, {let __n: Value<isize> = Rc::new(RefCell::new((( position as isize ) ))); Addition::addition((__tmp_56.as_pointer()), (temporary!(__tmp_57 = Rc::new(RefCell::new(((*this .upgrade().deref()) . c_ . values ).begin() )))).bind_lvalue_const(), __n.as_pointer().bind_lvalue_const())} )).bind_lvalue_const(),)) )).bind_parameter_object(), (args.read()) ) } ;
} fn __insert_80_class_std_basic_string_char__int ( this: LvalueRef<Self> , __return: Ptr< (Value<std___cpp2rust_flat_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____int____gnu_cxx___normal_iterator_const_std_basic_string_char__std_char_traits_char___std_allocator_char___ptr__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_________gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____>, Value<bool>) > , key: RvalueRef<Vec<i8> >, args: RvalueRef<i32 >, ) { let this = this.as_pointer(); let key = key.as_pointer(); let args = args.as_pointer(); { let mut position : usize = ( { std___cpp2rust_flat_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int__std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______std_vector_int__std_allocator_int____true_::__lower_73_class_std_basic_string_char_ ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (key ).clone() ) , ) } ) ;
;
;
if ( ( position < ( { std___cpp2rust_flat_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int__std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______std_vector_int__std_allocator_int____true_::size ( LvalueRef::bind(this.clone()) , ) } ) ) ) && ( ! ( ( { std_less_std_basic_string_char__std_char_traits_char___std_allocator_char___ :: operator_call ( LvalueRef::bind(field_ptr!(this , compare_) ) , LvalueRef ::bind ( (key ).clone() ) , LvalueRef ::bind ( ({ ((*this .upgrade().deref()) . c_ . keys ).element((position )) }) ) , ) } ) ) ) { __return .write ( (Rc::new(RefCell::new((( { operator_add_75 ( ( { std___cpp2rust_flat_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int__std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______std_vector_int__std_allocator_int____true_::begin_14 ( LvalueRef::bind(this.clone()) , ) } ) , ( position as isize ) , ) } ) ))), Rc::new(RefCell::new((false )))) ) ;
return ;
;
} ( { std___cpp2rust_flat_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int__std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______std_vector_int__std_allocator_int____true_::__insert_at_79_class_std_basic_string_char__int ( LvalueRef::bind(this.clone()) , position , RvalueRef ::bind ( (key ).clone() ) , RvalueRef ::bind ( (args ).clone() ) , ) } ) ;
__return .write ( (Rc::new(RefCell::new((( { operator_add_75 ( ( { std___cpp2rust_flat_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int__std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______std_vector_int__std_allocator_int____true_::begin_14 ( LvalueRef::bind(this.clone()) , ) } ) , ( position as isize ) , ) } ) ))), Rc::new(RefCell::new((true )))) ) ;
return ;
;
} panic!("ub: non-void function does not return a value") } fn __erase_key_82_class_std_basic_string_char_ ( this: LvalueRef<Self> , key: LvalueRef<Const<Vec<i8> >>, ) -> usize { let this = this.as_pointer(); let key = key.const_cast(); let mut first : usize = ( { std___cpp2rust_flat_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int__std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______std_vector_int__std_allocator_int____true_::__lower_73_class_std_basic_string_char_ ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (key ).clone() ) , ) } ) ;
;
;
let mut count : usize = ( ( { std___cpp2rust_flat_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int__std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______std_vector_int__std_allocator_int____true_::__upper_74_class_std_basic_string_char_ ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (key ).clone() ) , ) } ) ) . wrapping_sub ( first ) ;
;
;
( { std___cpp2rust_flat_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int__std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______std_vector_int__std_allocator_int____true_::__erase ( LvalueRef::bind(this.clone()) , first , count , ) } ) ;
return count ;
} }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(1)]
pub struct std___cpp2rust_flat_map_int__char__std_greater_int___std_vector_int___std_vector_char___false__value_compare
{
    #[offset(0)]
    #[byte_size(1)]
    compare_: std_greater_int_,
}
impl std___cpp2rust_flat_map_int__char__std_greater_int___std_vector_int___std_vector_char___false__value_compare { }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(48)]
pub struct std___cpp2rust_flat_map_int__char__std_greater_int___std_vector_int___std_vector_char___false__containers
{
    #[offset(0)]
    #[byte_size(24)]
    pub keys: CxxVector<i32>,
    #[offset(24)]
    #[byte_size(24)]
    pub values: CxxVector<i8>,
}
impl std___cpp2rust_flat_map_int__char__std_greater_int___std_vector_int___std_vector_char___false__containers { pub  fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<std___cpp2rust_flat_map_int__char__std_greater_int___std_vector_int___std_vector_char___false__containers >, ) { let _a0 = _a0.as_pointer(); CxxVector::construct((field_ptr!(this, keys)), ((field_ptr!(_a0 , keys) ).bind_rvalue(),)) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, keys)));
 } }); CxxVector::construct((field_ptr!(this, values)), ((field_ptr!(_a0 , values) ).bind_rvalue(),)) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, values)));
 } }); } pub  fn constructor_1(this: Ptr<Self>, ) { CxxVector::construct((field_ptr!(this, keys)), ()) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, keys)));
 } }); CxxVector::construct((field_ptr!(this, values)), ()) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, values)));
 } }); } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(56)]
pub struct std___cpp2rust_flat_map_int__char__std_greater_int___std_vector_int__std_allocator_int____std_vector_char__std_allocator_char____false_ { #[offset(0)] #[byte_size(48)] c_ : std___cpp2rust_flat_map_int__char__std_greater_int___std_vector_int___std_vector_char___false__containers , #[offset(48)] #[byte_size(1)] compare_ : std_greater_int_ , }
impl std___cpp2rust_flat_map_int__char__std_greater_int___std_vector_int__std_allocator_int____std_vector_char__std_allocator_char____false_ { pub  fn constructor_1(this: Ptr<Self>, ) { std___cpp2rust_flat_map_int__char__std_greater_int___std_vector_int___std_vector_char___false__containers::constructor_1(field_ptr!(this, c_)) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, c_)));
 } }); field!(this, compare_).write(<std_greater_int_ >::default() ); } pub  fn constructor_8(this: Ptr<Self>, values: ParameterObject<CxxInitializerList<(Value<i32>, Value<i8>)> >, compare: LvalueRef<Const<std_greater_int_ >>, ) { let values = values.as_pointer(); let compare = compare.const_cast(); std___cpp2rust_flat_map_int__char__std_greater_int___std_vector_int___std_vector_char___false__containers::constructor_1(field_ptr!(this, c_)) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, c_)));
 } }); field!(this, compare_).write(compare.read() ); ( { std___cpp2rust_flat_map_int__char__std_greater_int___std_vector_int__std_allocator_int____std_vector_char__std_allocator_char____false_::insert_36_const_struct_std_pair_int__char__ptr_0 ( LvalueRef::bind(this.clone()) , ({ ((*values.upgrade().deref()) ).begin() }) , ({ ((*values.upgrade().deref()) ).end() }) , ) } ) ;
} pub fn begin_14 ( this: LvalueRef<Self> , ) -> std___cpp2rust_flat_iterator_int__char____gnu_cxx___normal_iterator_const_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_char_ptr__std_vector_char__std_allocator_char____ { let _noexcept = ::libcc2rs::NoExcept::new(); let this = this.as_pointer(); { temporary!(__tmp_58: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));temporary!(__tmp_59: Value<RandomAccessIterator<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));return { let __v: Value<std___cpp2rust_flat_iterator_int__char____gnu_cxx___normal_iterator_const_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_char_ptr__std_vector_char__std_allocator_char____ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_flat_iterator_int__char____gnu_cxx___normal_iterator_const_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_char_ptr__std_vector_char__std_allocator_char____::constructor_2(__v.as_pointer(), ParameterObject::bind(temporary!(__tmp_58 = Rc::new(RefCell::new(((*this .upgrade().deref()) . c_ . keys ).begin() )))) , ParameterObject::bind(temporary!(__tmp_59 = Rc::new(RefCell::new(((*this .upgrade().deref()) . c_ . values ).begin() )))) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } } ;
} pub fn begin_16 ( this: LvalueRef<Const<Self>> , ) -> std___cpp2rust_flat_iterator_int__const_char____gnu_cxx___normal_iterator_const_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_const_char_ptr__std_vector_char__std_allocator_char____ { let _noexcept = ::libcc2rs::NoExcept::new(); let this = this.const_cast(); { temporary!(__tmp_60: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));temporary!(__tmp_61: Value<RandomAccessIterator<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));return { let __v: Value<std___cpp2rust_flat_iterator_int__const_char____gnu_cxx___normal_iterator_const_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_const_char_ptr__std_vector_char__std_allocator_char____ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_flat_iterator_int__const_char____gnu_cxx___normal_iterator_const_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_const_char_ptr__std_vector_char__std_allocator_char____::constructor_2(__v.as_pointer(), ParameterObject::bind(temporary!(__tmp_60 = Rc::new(RefCell::new(((*this .upgrade().deref()) . c_ . keys ).begin() )))) , ParameterObject::bind(temporary!(__tmp_61 = Rc::new(RefCell::new(((*this .upgrade().deref()) . c_ . values ).begin() )))) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } } ;
} pub fn end_17 ( this: LvalueRef<Const<Self>> , ) -> std___cpp2rust_flat_iterator_int__const_char____gnu_cxx___normal_iterator_const_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_const_char_ptr__std_vector_char__std_allocator_char____ { let _noexcept = ::libcc2rs::NoExcept::new(); let this = this.const_cast(); { temporary!(__tmp_62: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));temporary!(__tmp_63: Value<RandomAccessIterator<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));return { let __v: Value<std___cpp2rust_flat_iterator_int__const_char____gnu_cxx___normal_iterator_const_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_const_char_ptr__std_vector_char__std_allocator_char____ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_flat_iterator_int__const_char____gnu_cxx___normal_iterator_const_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_const_char_ptr__std_vector_char__std_allocator_char____::constructor_2(__v.as_pointer(), ParameterObject::bind(temporary!(__tmp_62 = Rc::new(RefCell::new(((*this .upgrade().deref()) . c_ . keys ).end() )))) , ParameterObject::bind(temporary!(__tmp_63 = Rc::new(RefCell::new(((*this .upgrade().deref()) . c_ . values ).end() )))) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } } ;
} pub fn size ( this: LvalueRef<Const<Self>> , ) -> usize { let this = this.const_cast(); return ((*this .upgrade().deref()) . c_ . keys ).size() ;
} pub fn insert_32 ( this: LvalueRef<Self> , value: RvalueRef<(Value<i32>, Value<i8>) >, ) -> std___cpp2rust_flat_iterator_int__char____gnu_cxx___normal_iterator_const_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_char_ptr__std_vector_char__std_allocator_char____ { let this = this.as_pointer(); let value = value.as_pointer(); return ( { std___cpp2rust_flat_map_int__char__std_greater_int___std_vector_int__std_allocator_int____std_vector_char__std_allocator_char____false_::__insert_80_int_char ( LvalueRef::bind(this.clone()) , RvalueRef ::bind ( { ((*value.upgrade().deref()) ).0 .as_pointer()  } ) , RvalueRef ::bind ( { ((*value.upgrade().deref()) ).1 .as_pointer()  } ) , ) } ) ;
} pub fn lower_bound_61 ( this: LvalueRef<Self> , key: LvalueRef<Const<i32 >>, ) -> std___cpp2rust_flat_iterator_int__char____gnu_cxx___normal_iterator_const_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_char_ptr__std_vector_char__std_allocator_char____ { let this = this.as_pointer(); let key = key.const_cast(); return ( { operator_add_78 ( ( { std___cpp2rust_flat_map_int__char__std_greater_int___std_vector_int__std_allocator_int____std_vector_char__std_allocator_char____false_::begin_14 ( LvalueRef::bind(this.clone()) , ) } ) , ( ( { std___cpp2rust_flat_map_int__char__std_greater_int___std_vector_int__std_allocator_int____std_vector_char__std_allocator_char____false_::__lower_73_int ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (key ).clone() ) , ) } ) as isize ) , ) } ) ;
} pub fn upper_bound_65 ( this: LvalueRef<Self> , key: LvalueRef<Const<i32 >>, ) -> std___cpp2rust_flat_iterator_int__char____gnu_cxx___normal_iterator_const_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_char_ptr__std_vector_char__std_allocator_char____ { let this = this.as_pointer(); let key = key.const_cast(); return ( { operator_add_78 ( ( { std___cpp2rust_flat_map_int__char__std_greater_int___std_vector_int__std_allocator_int____std_vector_char__std_allocator_char____false_::begin_14 ( LvalueRef::bind(this.clone()) , ) } ) , ( ( { std___cpp2rust_flat_map_int__char__std_greater_int___std_vector_int__std_allocator_int____std_vector_char__std_allocator_char____false_::__upper_74_int ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (key ).clone() ) , ) } ) as isize ) , ) } ) ;
} pub fn equal_range_69 ( this: LvalueRef<Self> , __return: Ptr< (Value<std___cpp2rust_flat_iterator_int__char____gnu_cxx___normal_iterator_const_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_char_ptr__std_vector_char__std_allocator_char____>, Value<std___cpp2rust_flat_iterator_int__char____gnu_cxx___normal_iterator_const_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_char_ptr__std_vector_char__std_allocator_char____>) > , key: LvalueRef<Const<i32 >>, ) { let this = this.as_pointer(); let key = key.const_cast(); __return .write ( (Rc::new(RefCell::new((( { std___cpp2rust_flat_map_int__char__std_greater_int___std_vector_int__std_allocator_int____std_vector_char__std_allocator_char____false_::lower_bound_61 ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (key ).clone() ) , ) } ) ))), Rc::new(RefCell::new((( { std___cpp2rust_flat_map_int__char__std_greater_int___std_vector_int__std_allocator_int____std_vector_char__std_allocator_char____false_::upper_bound_65 ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (key ).clone() ) , ) } ) )))) ) ;
return ;
;
} fn __sort ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); object!(order, (CxxVector<u64> ), |order| ( { __cpp2rust_flat_order_63 ( order.clone() , LvalueRef ::bind ( field_ptr!(field_ptr!(this , c_) , keys) ) , LvalueRef ::bind ( field_ptr!(this , compare_) ) , ) } ) ); ;
;
( { __cpp2rust_flat_permute_69 ( LvalueRef ::bind ( field_ptr!(field_ptr!(this , c_) , keys) ) , LvalueRef ::bind ( order .as_pointer() ) , ) } ) ;
( { __cpp2rust_flat_permute_71 ( LvalueRef ::bind ( field_ptr!(field_ptr!(this , c_) , values) ) , LvalueRef ::bind ( order .as_pointer() ) , ) } ) ;
} pub  fn constructor_16(this: Ptr<Self>, _a0: RvalueRef<std___cpp2rust_flat_map_int__char__std_greater_int___std_vector_int__std_allocator_int____std_vector_char__std_allocator_char____false_ >, ) { let _a0 = _a0.as_pointer(); std___cpp2rust_flat_map_int__char__std_greater_int___std_vector_int___std_vector_char___false__containers::constructor_3(field_ptr!(this, c_), RvalueRef::bind(field_ptr!(_a0 , c_) )) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, c_)));
 } }); field!(this, compare_).write({ (*_a0.upgrade().deref()) . compare_  } ); } pub fn insert_36_const_struct_std_pair_int__char__ptr_0 ( this: LvalueRef<Self> , mut first : Ptr< (Value<i32>, Value<i8>) > , mut last : Ptr< (Value<i32>, Value<i8>) > , ) { let this = this.as_pointer(); 'loop_: while ({ (first ).clone() } != { (last ).clone() }) { ( { std___cpp2rust_flat_map_int__char__std_greater_int___std_vector_int__std_allocator_int____std_vector_char__std_allocator_char____false_::__append_76_const_struct_std_pair_int__char__ref ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (first ).clone() ) , ) } ) ;
first . prefix_inc () ;
} ( { std___cpp2rust_flat_map_int__char__std_greater_int___std_vector_int__std_allocator_int____std_vector_char__std_allocator_char____false_::__sort ( LvalueRef::bind(this.clone()) , ) } ) ;
} fn __lower_73_int ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<i32 >>, ) -> usize { let this = this.const_cast(); let key = key.const_cast(); return ( { __cpp2rust_flat_bound_54 ( LvalueRef ::bind ( field_ptr!(field_ptr!(this , c_) , keys) ) , LvalueRef ::bind ( (key ).clone() ) , LvalueRef ::bind ( field_ptr!(this , compare_) ) , ) } ) ;
} fn __upper_74_int ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<i32 >>, ) -> usize { let this = this.const_cast(); let key = key.const_cast(); return ( { __cpp2rust_flat_bound_53 ( LvalueRef ::bind ( field_ptr!(field_ptr!(this , c_) , keys) ) , LvalueRef ::bind ( (key ).clone() ) , LvalueRef ::bind ( field_ptr!(this , compare_) ) , ) } ) ;
} fn __append_76_const_struct_std_pair_int__char__ref ( this: LvalueRef<Self> , value: LvalueRef<Const<(Value<i32>, Value<i8>) >>, ) { let this = this.as_pointer(); let value = value.const_cast(); object!(converted, ((Value<i32>, Value<i8>) ), |converted| Constructor::construct((converted.clone()), (((value ).clone()).bind_lvalue_const(),)) ); ;
;
{ temporary!(__tmp_64: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));CxxVector::insert((field_ptr!(field_ptr!(this , c_) , keys) ).bind_lvalue(), (temporary!(__tmp_64, Constructor::construct((__tmp_64.as_pointer()), ((({ Rc::new(RefCell::new(((*this .upgrade().deref()) . c_ . keys ).end() )) }).as_pointer()).bind_lvalue_const(),)) )).bind_parameter_object(), ({ (*((*converted.borrow()) ).0.borrow())  })) } ;
{ temporary!(__tmp_65: Value<RandomAccessIterator<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));CxxVector::insert((field_ptr!(field_ptr!(this , c_) , values) ).bind_lvalue(), (temporary!(__tmp_65, Constructor::construct((__tmp_65.as_pointer()), ((({ Rc::new(RefCell::new(((*this .upgrade().deref()) . c_ . values ).end() )) }).as_pointer()).bind_lvalue_const(),)) )).bind_parameter_object(), ({ (*((*converted.borrow()) ).1.borrow())  })) } ;
} fn __insert_at_79_int_char ( this: LvalueRef<Self> , mut position : usize , key: RvalueRef<i32 >, args: RvalueRef<i8 >, ) { let this = this.as_pointer(); let key = key.as_pointer(); let args = args.as_pointer(); { temporary!(__tmp_68: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));temporary!(__tmp_67: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));temporary!(__tmp_66: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));CxxVector::emplace((field_ptr!(field_ptr!(this , c_) , keys) ).bind_lvalue(), (temporary!(__tmp_66, Constructor::construct((__tmp_66.as_pointer()), ((temporary!(__tmp_67, {let __n: Value<isize> = Rc::new(RefCell::new((( position as isize ) ))); Addition::addition((__tmp_67.as_pointer()), (temporary!(__tmp_68 = Rc::new(RefCell::new(((*this .upgrade().deref()) . c_ . keys ).begin() )))).bind_lvalue_const(), __n.as_pointer().bind_lvalue_const())} )).bind_lvalue_const(),)) )).bind_parameter_object(), (key.read()) ) } ;
{ temporary!(__tmp_71: Value<RandomAccessIterator<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));temporary!(__tmp_70: Value<RandomAccessIterator<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));temporary!(__tmp_69: Value<RandomAccessIterator<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));CxxVector::emplace((field_ptr!(field_ptr!(this , c_) , values) ).bind_lvalue(), (temporary!(__tmp_69, Constructor::construct((__tmp_69.as_pointer()), ((temporary!(__tmp_70, {let __n: Value<isize> = Rc::new(RefCell::new((( position as isize ) ))); Addition::addition((__tmp_70.as_pointer()), (temporary!(__tmp_71 = Rc::new(RefCell::new(((*this .upgrade().deref()) . c_ . values ).begin() )))).bind_lvalue_const(), __n.as_pointer().bind_lvalue_const())} )).bind_lvalue_const(),)) )).bind_parameter_object(), (args.read()) ) } ;
} fn __insert_80_int_char ( this: LvalueRef<Self> , key: RvalueRef<i32 >, args: RvalueRef<i8 >, ) -> std___cpp2rust_flat_iterator_int__char____gnu_cxx___normal_iterator_const_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_char_ptr__std_vector_char__std_allocator_char____ { let this = this.as_pointer(); let key = key.as_pointer(); let args = args.as_pointer(); { let mut position : usize = ( { std___cpp2rust_flat_map_int__char__std_greater_int___std_vector_int__std_allocator_int____std_vector_char__std_allocator_char____false_::__upper_74_int ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (key ).clone() ) , ) } ) ;
;
;
( { std___cpp2rust_flat_map_int__char__std_greater_int___std_vector_int__std_allocator_int____std_vector_char__std_allocator_char____false_::__insert_at_79_int_char ( LvalueRef::bind(this.clone()) , position , RvalueRef ::bind ( (key ).clone() ) , RvalueRef ::bind ( (args ).clone() ) , ) } ) ;
return ( { operator_add_78 ( ( { std___cpp2rust_flat_map_int__char__std_greater_int___std_vector_int__std_allocator_int____std_vector_char__std_allocator_char____false_::begin_14 ( LvalueRef::bind(this.clone()) , ) } ) , ( position as isize ) , ) } ) ;
} panic!("ub: non-void function does not return a value") } }
impl std___cpp2rust_flat_map_int__int__std_less_int___std_vector_int__std_allocator_int____std_vector_int__std_allocator_int____true_ { pub  fn constructor_5_1(this: Ptr<Self>, mut first: std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ , mut last: std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ , compare: LvalueRef<Const<std_less_int_ >>, ) { let compare = compare.const_cast(); std___cpp2rust_flat_map_int__int__std_less_int___std_vector_int___std_vector_int___true__containers::constructor_1(field_ptr!(this, c_)) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, c_)));
 } }); field!(this, compare_).write(compare.read() ); ( { std___cpp2rust_flat_map_int__int__std_less_int___std_vector_int__std_allocator_int____std_vector_int__std_allocator_int____true_::insert_36_class_std___cpp2rust_tree_iterator_struct_std_pair_const_int__int___false__0 ( LvalueRef::bind(this.clone()) , (first ).clone() , (last ).clone() , ) } ) ;
} }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(1)]
pub struct std___cpp2rust_flat_map_int__int__std_less_int___std_vector_int___std_vector_int___true__value_compare
{
    #[offset(0)]
    #[byte_size(1)]
    compare_: std_less_int_,
}
impl std___cpp2rust_flat_map_int__int__std_less_int___std_vector_int___std_vector_int___true__value_compare { }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(48)]
pub struct std___cpp2rust_flat_map_int__int__std_less_int___std_vector_int___std_vector_int___true__containers
{
    #[offset(0)]
    #[byte_size(24)]
    pub keys: CxxVector<i32>,
    #[offset(24)]
    #[byte_size(24)]
    pub values: CxxVector<i32>,
}
impl std___cpp2rust_flat_map_int__int__std_less_int___std_vector_int___std_vector_int___true__containers { pub  fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<std___cpp2rust_flat_map_int__int__std_less_int___std_vector_int___std_vector_int___true__containers >, ) { let _a0 = _a0.as_pointer(); CxxVector::construct((field_ptr!(this, keys)), ((field_ptr!(_a0 , keys) ).bind_rvalue(),)) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, keys)));
 } }); CxxVector::construct((field_ptr!(this, values)), ((field_ptr!(_a0 , values) ).bind_rvalue(),)) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, values)));
 } }); } pub  fn constructor_1(this: Ptr<Self>, ) { CxxVector::construct((field_ptr!(this, keys)), ()) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, keys)));
 } }); CxxVector::construct((field_ptr!(this, values)), ()) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, values)));
 } }); } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(56)]
pub struct std___cpp2rust_flat_map_int__int__std_less_int___std_vector_int__std_allocator_int____std_vector_int__std_allocator_int____true_ { #[offset(0)] #[byte_size(48)] c_ : std___cpp2rust_flat_map_int__int__std_less_int___std_vector_int___std_vector_int___true__containers , #[offset(48)] #[byte_size(1)] compare_ : std_less_int_ , }
impl std___cpp2rust_flat_map_int__int__std_less_int___std_vector_int__std_allocator_int____std_vector_int__std_allocator_int____true_ { pub  fn constructor_1(this: Ptr<Self>, ) { std___cpp2rust_flat_map_int__int__std_less_int___std_vector_int___std_vector_int___true__containers::constructor_1(field_ptr!(this, c_)) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, c_)));
 } }); field!(this, compare_).write(<std_less_int_ >::default() ); } pub  fn constructor_8(this: Ptr<Self>, values: ParameterObject<CxxInitializerList<(Value<i32>, Value<i32>)> >, compare: LvalueRef<Const<std_less_int_ >>, ) { let values = values.as_pointer(); let compare = compare.const_cast(); std___cpp2rust_flat_map_int__int__std_less_int___std_vector_int___std_vector_int___true__containers::constructor_1(field_ptr!(this, c_)) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, c_)));
 } }); field!(this, compare_).write(compare.read() ); ( { std___cpp2rust_flat_map_int__int__std_less_int___std_vector_int__std_allocator_int____std_vector_int__std_allocator_int____true_::insert_36_const_struct_std_pair_int__int__ptr_0 ( LvalueRef::bind(this.clone()) , ({ ((*values.upgrade().deref()) ).begin() }) , ({ ((*values.upgrade().deref()) ).end() }) , ) } ) ;
} pub fn begin_16 ( this: LvalueRef<Const<Self>> , ) -> std___cpp2rust_flat_iterator_int__const_int____gnu_cxx___normal_iterator_const_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_const_int_ptr__std_vector_int__std_allocator_int____ { let _noexcept = ::libcc2rs::NoExcept::new(); let this = this.const_cast(); { temporary!(__tmp_72: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));temporary!(__tmp_73: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));return { let __v: Value<std___cpp2rust_flat_iterator_int__const_int____gnu_cxx___normal_iterator_const_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_const_int_ptr__std_vector_int__std_allocator_int____ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_flat_iterator_int__const_int____gnu_cxx___normal_iterator_const_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_const_int_ptr__std_vector_int__std_allocator_int____::constructor_2(__v.as_pointer(), ParameterObject::bind(temporary!(__tmp_72 = Rc::new(RefCell::new(((*this .upgrade().deref()) . c_ . keys ).begin() )))) , ParameterObject::bind(temporary!(__tmp_73 = Rc::new(RefCell::new(((*this .upgrade().deref()) . c_ . values ).begin() )))) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } } ;
} pub fn end_17 ( this: LvalueRef<Const<Self>> , ) -> std___cpp2rust_flat_iterator_int__const_int____gnu_cxx___normal_iterator_const_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_const_int_ptr__std_vector_int__std_allocator_int____ { let _noexcept = ::libcc2rs::NoExcept::new(); let this = this.const_cast(); { temporary!(__tmp_74: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));temporary!(__tmp_75: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));return { let __v: Value<std___cpp2rust_flat_iterator_int__const_int____gnu_cxx___normal_iterator_const_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_const_int_ptr__std_vector_int__std_allocator_int____ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_flat_iterator_int__const_int____gnu_cxx___normal_iterator_const_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_const_int_ptr__std_vector_int__std_allocator_int____::constructor_2(__v.as_pointer(), ParameterObject::bind(temporary!(__tmp_74 = Rc::new(RefCell::new(((*this .upgrade().deref()) . c_ . keys ).end() )))) , ParameterObject::bind(temporary!(__tmp_75 = Rc::new(RefCell::new(((*this .upgrade().deref()) . c_ . values ).end() )))) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } } ;
} pub fn size ( this: LvalueRef<Const<Self>> , ) -> usize { let this = this.const_cast(); return ((*this .upgrade().deref()) . c_ . keys ).size() ;
} fn __sort ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); object!(order, (CxxVector<u64> ), |order| ( { __cpp2rust_flat_order_64 ( order.clone() , LvalueRef ::bind ( field_ptr!(field_ptr!(this , c_) , keys) ) , LvalueRef ::bind ( field_ptr!(this , compare_) ) , ) } ) ); ;
;
( { __cpp2rust_flat_permute_69 ( LvalueRef ::bind ( field_ptr!(field_ptr!(this , c_) , keys) ) , LvalueRef ::bind ( order .as_pointer() ) , ) } ) ;
( { __cpp2rust_flat_permute_69 ( LvalueRef ::bind ( field_ptr!(field_ptr!(this , c_) , values) ) , LvalueRef ::bind ( order .as_pointer() ) , ) } ) ;
} pub  fn constructor_16(this: Ptr<Self>, _a0: RvalueRef<std___cpp2rust_flat_map_int__int__std_less_int___std_vector_int__std_allocator_int____std_vector_int__std_allocator_int____true_ >, ) { let _a0 = _a0.as_pointer(); std___cpp2rust_flat_map_int__int__std_less_int___std_vector_int___std_vector_int___true__containers::constructor_3(field_ptr!(this, c_), RvalueRef::bind(field_ptr!(_a0 , c_) )) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, c_)));
 } }); field!(this, compare_).write({ (*_a0.upgrade().deref()) . compare_  } ); } pub fn insert_36_class_std___cpp2rust_tree_iterator_struct_std_pair_const_int__int___false__0 ( this: LvalueRef<Self> , first : std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ , last : std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ , ) { let this = this.as_pointer(); let first : Value<std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ >  = Rc::new(RefCell::new(first)) ;
let last : Value<std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ >  = Rc::new(RefCell::new(last)) ;
'loop_: while ! ( ( { operator_eq_83 ( LvalueRef ::bind ( first .as_pointer() ) , LvalueRef ::bind ( last .as_pointer() ) , ) } ) ) { ( { std___cpp2rust_flat_map_int__int__std_less_int___std_vector_int__std_allocator_int____std_vector_int__std_allocator_int____true_::__append_76_struct_std_pair_const_int__int__ref ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (( { std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ :: operator_deref ( LvalueRef::bind(first .as_pointer() ) , ) } ) ).as_pointer() ) , ) } ) ;
std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ :: operator_inc_6 ( LvalueRef::bind(first .as_pointer() ) , ) ;
} ( { std___cpp2rust_flat_map_int__int__std_less_int___std_vector_int__std_allocator_int____std_vector_int__std_allocator_int____true_::__sort ( LvalueRef::bind(this.clone()) , ) } ) ;
} pub fn insert_36_const_struct_std_pair_int__int__ptr_0 ( this: LvalueRef<Self> , mut first : Ptr< (Value<i32>, Value<i32>) > , mut last : Ptr< (Value<i32>, Value<i32>) > , ) { let this = this.as_pointer(); 'loop_: while ({ (first ).clone() } != { (last ).clone() }) { ( { std___cpp2rust_flat_map_int__int__std_less_int___std_vector_int__std_allocator_int____std_vector_int__std_allocator_int____true_::__append_76_const_struct_std_pair_int__int__ref ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (first ).clone() ) , ) } ) ;
first . prefix_inc () ;
} ( { std___cpp2rust_flat_map_int__int__std_less_int___std_vector_int__std_allocator_int____std_vector_int__std_allocator_int____true_::__sort ( LvalueRef::bind(this.clone()) , ) } ) ;
} fn __append_76_struct_std_pair_const_int__int__ref ( this: LvalueRef<Self> , value: LvalueRef<(Value<i32>, Value<i32>) >, ) { let this = this.as_pointer(); let value = value.as_pointer(); object!(converted, ((Value<i32>, Value<i32>) ), |converted| Constructor::construct((converted.clone()), (((value ).clone()).bind_lvalue(),)) ); ;
;
{ temporary!(__tmp_76: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));CxxVector::insert((field_ptr!(field_ptr!(this , c_) , keys) ).bind_lvalue(), (temporary!(__tmp_76, Constructor::construct((__tmp_76.as_pointer()), ((({ Rc::new(RefCell::new(((*this .upgrade().deref()) . c_ . keys ).end() )) }).as_pointer()).bind_lvalue_const(),)) )).bind_parameter_object(), ({ (*((*converted.borrow()) ).0.borrow())  })) } ;
{ temporary!(__tmp_77: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));CxxVector::insert((field_ptr!(field_ptr!(this , c_) , values) ).bind_lvalue(), (temporary!(__tmp_77, Constructor::construct((__tmp_77.as_pointer()), ((({ Rc::new(RefCell::new(((*this .upgrade().deref()) . c_ . values ).end() )) }).as_pointer()).bind_lvalue_const(),)) )).bind_parameter_object(), ({ (*((*converted.borrow()) ).1.borrow())  })) } ;
} fn __append_76_const_struct_std_pair_int__int__ref ( this: LvalueRef<Self> , value: LvalueRef<Const<(Value<i32>, Value<i32>) >>, ) { let this = this.as_pointer(); let value = value.const_cast(); object!(converted, ((Value<i32>, Value<i32>) ), |converted| Constructor::construct((converted.clone()), (((value ).clone()).bind_lvalue_const(),)) ); ;
;
{ temporary!(__tmp_78: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));CxxVector::insert((field_ptr!(field_ptr!(this , c_) , keys) ).bind_lvalue(), (temporary!(__tmp_78, Constructor::construct((__tmp_78.as_pointer()), ((({ Rc::new(RefCell::new(((*this .upgrade().deref()) . c_ . keys ).end() )) }).as_pointer()).bind_lvalue_const(),)) )).bind_parameter_object(), ({ (*((*converted.borrow()) ).0.borrow())  })) } ;
{ temporary!(__tmp_79: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));CxxVector::insert((field_ptr!(field_ptr!(this , c_) , values) ).bind_lvalue(), (temporary!(__tmp_79, Constructor::construct((__tmp_79.as_pointer()), ((({ Rc::new(RefCell::new(((*this .upgrade().deref()) . c_ . values ).end() )) }).as_pointer()).bind_lvalue_const(),)) )).bind_parameter_object(), ({ (*((*converted.borrow()) ).1.borrow())  })) } ;
} }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(1)]
pub struct std___cpp2rust_flat_map_int__std_basic_string_char___std_less_int___std_deque_int___std_deque_std_basic_string_char____true__value_compare
{
    #[offset(0)]
    #[byte_size(1)]
    compare_: std_less_int_,
}
impl std___cpp2rust_flat_map_int__std_basic_string_char___std_less_int___std_deque_int___std_deque_std_basic_string_char____true__value_compare { }
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(80)]
pub struct std___cpp2rust_flat_map_int__std_basic_string_char___std_less_int___std_deque_int___std_deque_std_basic_string_char____true__containers { #[offset(0)] #[byte_size(40)] pub keys : std_deque_int__std_allocator_int__ , #[offset(40)] #[byte_size(40)] pub values : std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ , }
impl std___cpp2rust_flat_map_int__std_basic_string_char___std_less_int___std_deque_int___std_deque_std_basic_string_char____true__containers { pub  fn constructor_2(this: Ptr<Self>, _a0: LvalueRef<Const<std___cpp2rust_flat_map_int__std_basic_string_char___std_less_int___std_deque_int___std_deque_std_basic_string_char____true__containers >>, ) { let _a0 = _a0.const_cast(); std_deque_int__std_allocator_int__::constructor_7(field_ptr!(this, keys), LvalueRef::bind(field_ptr!(_a0 , keys) )) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, keys)));
 } }); std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::constructor_7(field_ptr!(this, values), LvalueRef::bind(field_ptr!(_a0 , values) )) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, values)));
 } }); } pub  fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<std___cpp2rust_flat_map_int__std_basic_string_char___std_less_int___std_deque_int___std_deque_std_basic_string_char____true__containers >, ) { let _a0 = _a0.as_pointer(); std_deque_int__std_allocator_int__::constructor_9(field_ptr!(this, keys), RvalueRef::bind(field_ptr!(_a0 , keys) )) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, keys)));
 } }); std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::constructor_9(field_ptr!(this, values), RvalueRef::bind(field_ptr!(_a0 , values) )) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, values)));
 } }); } pub  fn constructor_1(this: Ptr<Self>, ) { std_deque_int__std_allocator_int__::constructor_1(field_ptr!(this, keys)) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, keys)));
 } }); std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::constructor_1(field_ptr!(this, values)) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, values)));
 } }); } }
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(88)]
pub struct std___cpp2rust_flat_map_int__std_basic_string_char__std_char_traits_char___std_allocator_char____std_less_int___std_deque_int__std_allocator_int____std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______true_ { #[offset(0)] #[byte_size(80)] c_ : std___cpp2rust_flat_map_int__std_basic_string_char___std_less_int___std_deque_int___std_deque_std_basic_string_char____true__containers , #[offset(80)] #[byte_size(1)] compare_ : std_less_int_ , }
impl std___cpp2rust_flat_map_int__std_basic_string_char__std_char_traits_char___std_allocator_char____std_less_int___std_deque_int__std_allocator_int____std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______true_ { pub  fn constructor_1(this: Ptr<Self>, ) { std___cpp2rust_flat_map_int__std_basic_string_char___std_less_int___std_deque_int___std_deque_std_basic_string_char____true__containers::constructor_1(field_ptr!(this, c_)) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, c_)));
 } }); field!(this, compare_).write(<std_less_int_ >::default() ); } pub  fn constructor_3(this: Ptr<Self>, keys: ParameterObject<std_deque_int__std_allocator_int__ >, values: ParameterObject<std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ >, compare: LvalueRef<Const<std_less_int_ >>, ) { let keys = keys.as_pointer(); let values = values.as_pointer(); let compare = compare.const_cast(); { std_deque_int__std_allocator_int__::constructor_9(field_ptr!(field_ptr!(this, c_), keys), RvalueRef::bind((keys ).clone() )) ;
std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::constructor_9(field_ptr!(field_ptr!(this, c_), values), RvalueRef::bind((values ).clone() )) ;
} ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, c_)));
 } }); field!(this, compare_).write(compare.read() ); ( { std___cpp2rust_flat_map_int__std_basic_string_char__std_char_traits_char___std_allocator_char____std_less_int___std_deque_int__std_allocator_int____std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______true_::__sort ( LvalueRef::bind(this.clone()) , ) } ) ;
} pub fn begin_16 ( this: LvalueRef<Const<Self>> , ) -> std___cpp2rust_flat_iterator_int__const_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_deque_iterator_int__true___std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true__ { let _noexcept = ::libcc2rs::NoExcept::new(); let this = this.const_cast(); return { let __v: Value<std___cpp2rust_flat_iterator_int__const_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_deque_iterator_int__true___std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_flat_iterator_int__const_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_deque_iterator_int__true___std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true__::constructor_2(__v.as_pointer(), ( { std_deque_int__std_allocator_int__::cbegin ( LvalueRef::bind(field_ptr!(field_ptr!(this , c_) , keys) ) , ) } ) , ( { std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::cbegin ( LvalueRef::bind(field_ptr!(field_ptr!(this , c_) , values) ) , ) } ) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} pub fn end_17 ( this: LvalueRef<Const<Self>> , ) -> std___cpp2rust_flat_iterator_int__const_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_deque_iterator_int__true___std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true__ { let _noexcept = ::libcc2rs::NoExcept::new(); let this = this.const_cast(); return { let __v: Value<std___cpp2rust_flat_iterator_int__const_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_deque_iterator_int__true___std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_flat_iterator_int__const_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_deque_iterator_int__true___std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true__::constructor_2(__v.as_pointer(), ( { std_deque_int__std_allocator_int__::cend ( LvalueRef::bind(field_ptr!(field_ptr!(this , c_) , keys) ) , ) } ) , ( { std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::cend ( LvalueRef::bind(field_ptr!(field_ptr!(this , c_) , values) ) , ) } ) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} pub fn size ( this: LvalueRef<Const<Self>> , ) -> usize { let this = this.const_cast(); return ( { std_deque_int__std_allocator_int__::size ( LvalueRef::bind(field_ptr!(field_ptr!(this , c_) , keys) ) , ) } ) ;
} pub fn keys ( this: LvalueRef<Const<Self>> , ) -> LvalueRef<Const<std_deque_int__std_allocator_int__ >> { let this = this.const_cast(); return LvalueRef ::bind ( field_ptr!(field_ptr!(this , c_) , keys) ) ;
} pub fn values ( this: LvalueRef<Const<Self>> , ) -> LvalueRef<Const<std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ >> { let this = this.const_cast(); return LvalueRef ::bind ( field_ptr!(field_ptr!(this , c_) , values) ) ;
} fn __sort ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); object!(order, (CxxVector<u64> ), |order| ( { __cpp2rust_flat_order_65 ( order.clone() , LvalueRef ::bind ( field_ptr!(field_ptr!(this , c_) , keys) ) , LvalueRef ::bind ( field_ptr!(this , compare_) ) , ) } ) ); ;
;
( { __cpp2rust_flat_permute_73 ( LvalueRef ::bind ( field_ptr!(field_ptr!(this , c_) , keys) ) , LvalueRef ::bind ( order .as_pointer() ) , ) } ) ;
( { __cpp2rust_flat_permute_74 ( LvalueRef ::bind ( field_ptr!(field_ptr!(this , c_) , values) ) , LvalueRef ::bind ( order .as_pointer() ) , ) } ) ;
} pub  fn constructor_15(this: Ptr<Self>, _a0: LvalueRef<Const<std___cpp2rust_flat_map_int__std_basic_string_char__std_char_traits_char___std_allocator_char____std_less_int___std_deque_int__std_allocator_int____std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______true_ >>, ) { let _a0 = _a0.const_cast(); std___cpp2rust_flat_map_int__std_basic_string_char___std_less_int___std_deque_int___std_deque_std_basic_string_char____true__containers::constructor_2(field_ptr!(this, c_), LvalueRef::bind(field_ptr!(_a0 , c_) )) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, c_)));
 } }); field!(this, compare_).write(_a0.with(|__s| __s . compare_ ) ); } pub  fn constructor_16(this: Ptr<Self>, _a0: RvalueRef<std___cpp2rust_flat_map_int__std_basic_string_char__std_char_traits_char___std_allocator_char____std_less_int___std_deque_int__std_allocator_int____std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______true_ >, ) { let _a0 = _a0.as_pointer(); std___cpp2rust_flat_map_int__std_basic_string_char___std_less_int___std_deque_int___std_deque_std_basic_string_char____true__containers::constructor_3(field_ptr!(this, c_), RvalueRef::bind(field_ptr!(_a0 , c_) )) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, c_)));
 } }); field!(this, compare_).write({ (*_a0.upgrade().deref()) . compare_  } ); } }
pub fn operator_cmp_84(
    a: LvalueRef<Const<std_flat_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int__std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______std_vector_int__std_allocator_int___ >>,
    b: LvalueRef<Const<std_flat_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int__std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______std_vector_int__std_allocator_int___ >>,
) -> libcc2rs::StrongOrdering {
    let a = a.const_cast();
    let b = b.const_cast();
    let mut size: usize = ((libcc2rs::min(
        (({
            std___cpp2rust_flat_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int__std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______std_vector_int__std_allocator_int____true_::size ( LvalueRef::bind(field_ptr!(a , __base) ) , )
        }) as u64),
        (({
            std___cpp2rust_flat_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int__std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______std_vector_int__std_allocator_int____true_::size ( LvalueRef::bind(field_ptr!(b , __base) ) , )
        }) as u64),
    )) as usize);
    {
        let mut i: usize = 0_usize;
        'loop_: while (i < size) {
            'for_body: {
                let order: Value<libcc2rs::StrongOrdering> = Rc::new(RefCell::new(
                    ({
                        __cpp2rust_three_way_33(
                            LvalueRef::bind(
                                ({ ((*a.upgrade().deref()).__base.c_.keys).element((i)) }),
                            ),
                            LvalueRef::bind(
                                ({ ((*b.upgrade().deref()).__base.c_.keys).element((i)) }),
                            ),
                        )
                    }),
                ));
                if !(libcc2rs::is_eq(({ (*order.borrow()) }))) {
                    return (*order.borrow());
                }
                let __rhs = ({
                    __cpp2rust_three_way_32(
                        LvalueRef::bind(
                            ({ ((*a.upgrade().deref()).__base.c_.values).element((i)) }),
                        ),
                        LvalueRef::bind(
                            ({ ((*b.upgrade().deref()).__base.c_.values).element((i)) }),
                        ),
                    )
                });
                (*order.borrow_mut()) = __rhs;
                if !(libcc2rs::is_eq(({ (*order.borrow()) }))) {
                    return (*order.borrow());
                }
            }
            i.prefix_inc();
        }
    }
    return libcc2rs::StrongOrdering::from(std::cmp::Ord::cmp(
        &({
            std___cpp2rust_flat_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int__std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______std_vector_int__std_allocator_int____true_::size ( LvalueRef::bind(field_ptr!(a , __base) ) , )
        }),
        &({
            std___cpp2rust_flat_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int__std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______std_vector_int__std_allocator_int____true_::size ( LvalueRef::bind(field_ptr!(b , __base) ) , )
        }),
    ));
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Clone, CppRecord, VaArg, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(56)]
pub struct std_flat_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int__std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______std_vector_int__std_allocator_int___ { #[offset(0)] #[byte_size(56)] pub __base : std___cpp2rust_flat_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int__std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______std_vector_int__std_allocator_int____true_ , }
impl Upcast<std___cpp2rust_flat_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int__std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______std_vector_int__std_allocator_int____true_> for std_flat_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int__std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______std_vector_int__std_allocator_int___ {  fn upcast(__p: Ptr< std_flat_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int__std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______std_vector_int__std_allocator_int___ > ) -> Ptr< std___cpp2rust_flat_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int__std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______std_vector_int__std_allocator_int____true_ >  { (__p).map_non_null(|__p| field_ptr!(__p, __base)) } }
impl Downcast<std_flat_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int__std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______std_vector_int__std_allocator_int___> for std___cpp2rust_flat_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int__std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______std_vector_int__std_allocator_int____true_ {  fn downcast(__p: Ptr< std___cpp2rust_flat_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int__std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______std_vector_int__std_allocator_int____true_ > ) -> Ptr< std_flat_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int__std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______std_vector_int__std_allocator_int___ >  { (__p).map_non_null(|__p| __p.derived_ptr::<std_flat_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int__std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______std_vector_int__std_allocator_int___>(offset_of_field!(std_flat_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int__std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______std_vector_int__std_allocator_int___, __base))) } }
impl std_flat_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int__std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______std_vector_int__std_allocator_int___ { pub  fn constructor_1(this: Ptr<Self>, ) { std___cpp2rust_flat_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int__std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______std_vector_int__std_allocator_int____true_::constructor_1(field_ptr!(this, __base)) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
 } }); } pub fn operator_index_4 ( this: LvalueRef<Self> , key: RvalueRef<Vec<i8> >, ) -> LvalueRef<i32 > { let this = this.as_pointer(); let key = key.as_pointer(); return LvalueRef ::bind ( { temporary!(__tmp_81: Value<(Value<u64>, Value<bool>) > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));{ let mut __tmp_80 = { ( ( (*((*temporary!(__tmp_81, ( { std_flat_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int__std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______std_vector_int__std_allocator_int___::__try_emplace_20_class_std_basic_string_char_ ( LvalueRef::bind(this.clone()) , __tmp_81.as_pointer() , RvalueRef ::bind ( (key ).clone() ) , ) } ) ) .upgrade().deref()) ).0.borrow()) ) as usize )  }; ({ ((*this .upgrade().deref()) . __base . c_ . values ).element((__tmp_80 )) }) } } ) ;
} pub fn at_6 ( this: LvalueRef<Self> , key: LvalueRef<Const<Vec<i8> >>, ) -> LvalueRef<i32 > { let this = this.as_pointer(); let key = key.const_cast(); return LvalueRef ::bind ( { let mut __tmp_82 = { ( { std_flat_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int__std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______std_vector_int__std_allocator_int___::__at_19_class_std_basic_string_char_ ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (key ).clone() ) , ) } )  }; ({ ((*this .upgrade().deref()) . __base . c_ . values ).element((__tmp_82 )) }) } ) ;
} fn __result ( this: LvalueRef<Self> , __return: Ptr< (Value<std___cpp2rust_flat_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____int____gnu_cxx___normal_iterator_const_std_basic_string_char__std_char_traits_char___std_allocator_char___ptr__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_________gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____>, Value<bool>) > , result: LvalueRef<Const<(Value<u64>, Value<bool>) >>, ) { let this = this.as_pointer(); let result = result.const_cast(); __return .write ( (Rc::new(RefCell::new((( { operator_add_75 ( ( { std___cpp2rust_flat_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int__std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______std_vector_int__std_allocator_int____true_::begin_14 ( LvalueRef::bind(field_ptr!(this , __base) ) , ) } ) , { ( ( (*((*result.upgrade().deref()) ).0.borrow()) ) as isize )  } , ) } ) ))), Rc::new(RefCell::new(({ (*((*result.upgrade().deref()) ).1.borrow())  })))) ) ;
return ;
;
} pub  fn constructor_4(this: Ptr<Self>, _a0: RvalueRef<std_flat_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int__std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______std_vector_int__std_allocator_int___ >, ) { let _a0 = _a0.as_pointer(); std___cpp2rust_flat_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int__std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______std_vector_int__std_allocator_int____true_::constructor_16(field_ptr!(this, __base), RvalueRef::bind(field_ptr!(_a0 , __base) )) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
 } }); } pub  fn constructor_12(this: Ptr<Self>, __a0: ParameterObject<CxxInitializerList<(Value<Vec<i8>>, Value<i32>)> >, __a1: LvalueRef<Const<std_less_std_basic_string_char__std_char_traits_char___std_allocator_char___ >>, ) { let __a0 = __a0.as_pointer(); let __a1 = __a1.const_cast(); { temporary!(__tmp_83: Value<CxxInitializerList<(Value<Vec<i8>>, Value<i32>)> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));std___cpp2rust_flat_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int__std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______std_vector_int__std_allocator_int____true_::constructor_8(field_ptr!(this, __base), ParameterObject::bind(temporary!(__tmp_83 = Rc::new(RefCell::new(((*__a0.upgrade().deref()) ).clone() )))) , LvalueRef::bind((__a1 ).clone() )) } ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
 } }); } pub fn try_emplace_11_int ( this: LvalueRef<Self> , __return: Ptr< (Value<std___cpp2rust_flat_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____int____gnu_cxx___normal_iterator_const_std_basic_string_char__std_char_traits_char___std_allocator_char___ptr__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_________gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____>, Value<bool>) > , key: RvalueRef<Vec<i8> >, args: RvalueRef<i32 >, ) { let this = this.as_pointer(); let key = key.as_pointer(); let args = args.as_pointer(); { temporary!(__tmp_84: Value<(Value<u64>, Value<bool>) > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));( { temporary!(__tmp_84, ( { std_flat_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int__std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______std_vector_int__std_allocator_int___::__try_emplace_20_class_std_basic_string_char__int ( LvalueRef::bind(this.clone()) , __tmp_84.as_pointer() , RvalueRef ::bind ( (key ).clone() ) , RvalueRef ::bind ( (args ).clone() ) , ) } ) ); std_flat_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int__std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______std_vector_int__std_allocator_int___::__result ( LvalueRef::bind(this.clone()) , __return.clone() , LvalueRef ::bind ( __tmp_84.as_pointer() ) , ) } ) } ;
return ;
;
} pub fn insert_or_assign_15_int ( this: LvalueRef<Self> , __return: Ptr< (Value<std___cpp2rust_flat_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____int____gnu_cxx___normal_iterator_const_std_basic_string_char__std_char_traits_char___std_allocator_char___ptr__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_________gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____>, Value<bool>) > , key: RvalueRef<Vec<i8> >, value: RvalueRef<i32 >, ) { let this = this.as_pointer(); let key = key.as_pointer(); let value = value.as_pointer(); { temporary!(__tmp_85: Value<(Value<u64>, Value<bool>) > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));( { temporary!(__tmp_85, ( { std_flat_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int__std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______std_vector_int__std_allocator_int___::__insert_or_assign_21_class_std_basic_string_char__int ( LvalueRef::bind(this.clone()) , __tmp_85.as_pointer() , RvalueRef ::bind ( (key ).clone() ) , RvalueRef ::bind ( (value ).clone() ) , ) } ) ); std_flat_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int__std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______std_vector_int__std_allocator_int___::__result ( LvalueRef::bind(this.clone()) , __return.clone() , LvalueRef ::bind ( __tmp_85.as_pointer() ) , ) } ) } ;
return ;
;
} fn __at_19_class_std_basic_string_char_ ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<Vec<i8> >>, ) -> usize { let this = this.const_cast(); let key = key.const_cast(); let mut position : usize = ( { std___cpp2rust_flat_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int__std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______std_vector_int__std_allocator_int____true_::__find_75_class_std_basic_string_char_ ( LvalueRef::bind(field_ptr!(this , __base) ) , LvalueRef ::bind ( (key ).clone() ) , ) } ) ;
;
;
if ( position == ( { std___cpp2rust_flat_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int__std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______std_vector_int__std_allocator_int____true_::size ( LvalueRef::bind(field_ptr!(this , __base) ) , ) } ) ) { ::libcc2rs::throw({ let __p = Ptr::alloc(<std_out_of_range  as ZeroInitialization>::zero_init()); std_out_of_range::constructor_2(__p.clone(), Ptr::<i8 >::from_string_literal(b"flat_map::at" ) ) ;
__p } , "out_of_range", [("St12out_of_range", |__p| Box::new(__p)), ("St11logic_error", |__p| Box::new((__p).map_non_null(|__p| field_ptr!(__p, __base)))), ("St9exception", |__p| Box::new((__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base)))), ]) ;
} return position ;
} fn __try_emplace_20_class_std_basic_string_char_ ( this: LvalueRef<Self> , __return: Ptr< (Value<u64>, Value<bool>) > , key: RvalueRef<Vec<i8> >, ) { let this = this.as_pointer(); let key = key.as_pointer(); let mut position : usize = ( { std___cpp2rust_flat_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int__std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______std_vector_int__std_allocator_int____true_::__lower_73_class_std_basic_string_char_ ( LvalueRef::bind(field_ptr!(this , __base) ) , LvalueRef ::bind ( (key ).clone() ) , ) } ) ;
;
;
if ( ( position < ( { std___cpp2rust_flat_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int__std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______std_vector_int__std_allocator_int____true_::size ( LvalueRef::bind(field_ptr!(this , __base) ) , ) } ) ) ) && ( ! ( ( { std_less_std_basic_string_char__std_char_traits_char___std_allocator_char___ :: operator_call ( LvalueRef::bind(field_ptr!(field_ptr!(this , __base) , compare_) ) , LvalueRef ::bind ( (key ).clone() ) , LvalueRef ::bind ( ({ ((*this .upgrade().deref()) . __base . c_ . keys ).element((position )) }) ) , ) } ) ) ) { __return .write ( (Rc::new(RefCell::new((( position as u64 ) ))), Rc::new(RefCell::new((false )))) ) ;
return ;
;
} ( { std___cpp2rust_flat_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int__std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______std_vector_int__std_allocator_int____true_::__insert_at_79_class_std_basic_string_char_ ( LvalueRef::bind(field_ptr!(this , __base) ) , position , RvalueRef ::bind ( (key ).clone() ) , ) } ) ;
__return .write ( (Rc::new(RefCell::new((( position as u64 ) ))), Rc::new(RefCell::new((true )))) ) ;
return ;
;
} fn __try_emplace_20_class_std_basic_string_char__int ( this: LvalueRef<Self> , __return: Ptr< (Value<u64>, Value<bool>) > , key: RvalueRef<Vec<i8> >, args: RvalueRef<i32 >, ) { let this = this.as_pointer(); let key = key.as_pointer(); let args = args.as_pointer(); let mut position : usize = ( { std___cpp2rust_flat_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int__std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______std_vector_int__std_allocator_int____true_::__lower_73_class_std_basic_string_char_ ( LvalueRef::bind(field_ptr!(this , __base) ) , LvalueRef ::bind ( (key ).clone() ) , ) } ) ;
;
;
if ( ( position < ( { std___cpp2rust_flat_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int__std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______std_vector_int__std_allocator_int____true_::size ( LvalueRef::bind(field_ptr!(this , __base) ) , ) } ) ) ) && ( ! ( ( { std_less_std_basic_string_char__std_char_traits_char___std_allocator_char___ :: operator_call ( LvalueRef::bind(field_ptr!(field_ptr!(this , __base) , compare_) ) , LvalueRef ::bind ( (key ).clone() ) , LvalueRef ::bind ( ({ ((*this .upgrade().deref()) . __base . c_ . keys ).element((position )) }) ) , ) } ) ) ) { __return .write ( (Rc::new(RefCell::new((( position as u64 ) ))), Rc::new(RefCell::new((false )))) ) ;
return ;
;
} ( { std___cpp2rust_flat_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int__std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______std_vector_int__std_allocator_int____true_::__insert_at_79_class_std_basic_string_char__int ( LvalueRef::bind(field_ptr!(this , __base) ) , position , RvalueRef ::bind ( (key ).clone() ) , RvalueRef ::bind ( (args ).clone() ) , ) } ) ;
__return .write ( (Rc::new(RefCell::new((( position as u64 ) ))), Rc::new(RefCell::new((true )))) ) ;
return ;
;
} fn __insert_or_assign_21_class_std_basic_string_char__int ( this: LvalueRef<Self> , __return: Ptr< (Value<u64>, Value<bool>) > , key: RvalueRef<Vec<i8> >, value: RvalueRef<i32 >, ) { let this = this.as_pointer(); let key = key.as_pointer(); let value = value.as_pointer(); object!(result, ((Value<u64>, Value<bool>) ), |result| ( { std_flat_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int__std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______std_vector_int__std_allocator_int___::__try_emplace_20_class_std_basic_string_char__int ( LvalueRef::bind(this.clone()) , result.clone() , RvalueRef ::bind ( (key ).clone() ) , RvalueRef ::bind ( (value ).clone() ) , ) } ) ); ;
;
if ! ( (*((*result.borrow()) ).1.borrow()) ) { ({ ((*this .upgrade().deref()) . __base . c_ . values ).element(({ ( ( (*((*result.borrow()) ).0.borrow()) ) as usize )  })) }) .write( (value.read()) ) ;
} Constructor::construct((__return.clone()), ((result .as_pointer() ).bind_rvalue(),)) ;
return ;
;
} pub fn __erase_if_23_class__lambda_at_flat_containers_cpp_46_33_ ( this: LvalueRef<Self> , pred: LvalueRef<FnPtr<Generic> >, ) -> usize { let this = this.as_pointer(); let pred = pred.as_pointer(); let mut kept : usize = 0_usize ;
;
;
let mut size : usize = ( { std___cpp2rust_flat_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int__std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______std_vector_int__std_allocator_int____true_::size ( LvalueRef::bind(field_ptr!(this , __base) ) , ) } ) ;
;
;
{ let mut i : usize = 0_usize ;
;
;
'loop_: while ( i < size ) { 'for_body: { if { temporary!(__tmp_86: Value<(Value<LvalueRef<Const<Vec<i8> >>>, Value<LvalueRef<Const<i32 >>>) > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));! ( ( { temporary!(__tmp_86 = Rc::new(RefCell::new((Rc::new(RefCell::new((({ ((*this .upgrade().deref()) . __base . c_ . keys ).element((i )) }) ).bind_lvalue_const())), Rc::new(RefCell::new((({ ((*this .upgrade().deref()) . __base . c_ . values ).element((i )) }) ).bind_lvalue_const()))) ))); ({ ((*pred.upgrade().deref()) ).clone() }) .spec::<fn(LvalueRef<Const<(Value<LvalueRef<Const<Vec<i8> >>>, Value<LvalueRef<Const<i32 >>>) >>,) -> bool >(0) .call ( LvalueRef ::bind ( __tmp_86.as_pointer() ) , ) } ) ) } { if ( kept != i ) { match (({ ((*this .upgrade().deref()) . __base . c_ . keys ).element((kept )) }) , ({ ((*this .upgrade().deref()) . __base . c_ . keys ).element((i )) }) ,) { (__tmp_87, __tmp_88,) => { {__tmp_87 .write( __tmp_88.with_mut(|__v: &mut Vec<i8>| __v.take_chars()) ) ;
} } } ;
let __rhs = (({ ((*this .upgrade().deref()) . __base . c_ . values ).element((i )) }) .read()) ;
({ ((*this .upgrade().deref()) . __base . c_ . values ).element((kept )) }) .write( __rhs ) ;
} kept . prefix_inc () ;
} } i . prefix_inc () ;
} } ( { std___cpp2rust_flat_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int__std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______std_vector_int__std_allocator_int____true_::__erase ( LvalueRef::bind(field_ptr!(this , __base) ) , kept , ( size ) . wrapping_sub ( kept ) , ) } ) ;
return ( size ) . wrapping_sub ( kept ) ;
} }
pub fn operator_eq_85(
    a: LvalueRef<Const<std_flat_map_int__int__std_less_int___std_vector_int__std_allocator_int____std_vector_int__std_allocator_int___ >>,
    b: LvalueRef<Const<std_flat_map_int__int__std_less_int___std_vector_int__std_allocator_int____std_vector_int__std_allocator_int___ >>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return (Cpp17EqualityComparable::is_equal(
        (field_ptr!(field_ptr!(field_ptr!(a, __base), c_), keys)).bind_lvalue_const(),
        (field_ptr!(field_ptr!(field_ptr!(b, __base), c_), keys)).bind_lvalue_const(),
    )) && (Cpp17EqualityComparable::is_equal(
        (field_ptr!(field_ptr!(field_ptr!(a, __base), c_), values)).bind_lvalue_const(),
        (field_ptr!(field_ptr!(field_ptr!(b, __base), c_), values)).bind_lvalue_const(),
    ));
}
pub fn operator_cmp_86(
    a: LvalueRef<Const<std_flat_map_int__int__std_less_int___std_vector_int__std_allocator_int____std_vector_int__std_allocator_int___ >>,
    b: LvalueRef<Const<std_flat_map_int__int__std_less_int___std_vector_int__std_allocator_int____std_vector_int__std_allocator_int___ >>,
) -> libcc2rs::StrongOrdering {
    let a = a.const_cast();
    let b = b.const_cast();
    let mut size: usize = ((libcc2rs::min(
        (({
            std___cpp2rust_flat_map_int__int__std_less_int___std_vector_int__std_allocator_int____std_vector_int__std_allocator_int____true_::size ( LvalueRef::bind(field_ptr!(a , __base) ) , )
        }) as u64),
        (({
            std___cpp2rust_flat_map_int__int__std_less_int___std_vector_int__std_allocator_int____std_vector_int__std_allocator_int____true_::size ( LvalueRef::bind(field_ptr!(b , __base) ) , )
        }) as u64),
    )) as usize);
    {
        let mut i: usize = 0_usize;
        'loop_: while (i < size) {
            'for_body: {
                let order: Value<libcc2rs::StrongOrdering> = Rc::new(RefCell::new(
                    ({
                        __cpp2rust_three_way_32(
                            LvalueRef::bind(
                                ({ ((*a.upgrade().deref()).__base.c_.keys).element((i)) }),
                            ),
                            LvalueRef::bind(
                                ({ ((*b.upgrade().deref()).__base.c_.keys).element((i)) }),
                            ),
                        )
                    }),
                ));
                if !(libcc2rs::is_eq(({ (*order.borrow()) }))) {
                    return (*order.borrow());
                }
                let __rhs = ({
                    __cpp2rust_three_way_32(
                        LvalueRef::bind(
                            ({ ((*a.upgrade().deref()).__base.c_.values).element((i)) }),
                        ),
                        LvalueRef::bind(
                            ({ ((*b.upgrade().deref()).__base.c_.values).element((i)) }),
                        ),
                    )
                });
                (*order.borrow_mut()) = __rhs;
                if !(libcc2rs::is_eq(({ (*order.borrow()) }))) {
                    return (*order.borrow());
                }
            }
            i.prefix_inc();
        }
    }
    return libcc2rs::StrongOrdering::from(std::cmp::Ord::cmp(
        &({
            std___cpp2rust_flat_map_int__int__std_less_int___std_vector_int__std_allocator_int____std_vector_int__std_allocator_int____true_::size ( LvalueRef::bind(field_ptr!(a , __base) ) , )
        }),
        &({
            std___cpp2rust_flat_map_int__int__std_less_int___std_vector_int__std_allocator_int____std_vector_int__std_allocator_int____true_::size ( LvalueRef::bind(field_ptr!(b , __base) ) , )
        }),
    ));
}
pub fn swap_87(
    a: LvalueRef<std_flat_map_int__int__std_less_int___std_vector_int__std_allocator_int____std_vector_int__std_allocator_int___ >,
    b: LvalueRef<std_flat_map_int__int__std_less_int___std_vector_int__std_allocator_int____std_vector_int__std_allocator_int___ >,
) {
    let a = a.as_pointer();
    let b = b.as_pointer();
    ({
        std_flat_map_int__int__std_less_int___std_vector_int__std_allocator_int____std_vector_int__std_allocator_int___::swap ( LvalueRef::bind((a ).clone()) , LvalueRef ::bind ( (b ).clone() ) , )
    });
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Clone, CppRecord, VaArg, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(56)]
pub struct std_flat_map_int__int__std_less_int___std_vector_int__std_allocator_int____std_vector_int__std_allocator_int___ { #[offset(0)] #[byte_size(56)] pub __base : std___cpp2rust_flat_map_int__int__std_less_int___std_vector_int__std_allocator_int____std_vector_int__std_allocator_int____true_ , }
impl Upcast<std___cpp2rust_flat_map_int__int__std_less_int___std_vector_int__std_allocator_int____std_vector_int__std_allocator_int____true_> for std_flat_map_int__int__std_less_int___std_vector_int__std_allocator_int____std_vector_int__std_allocator_int___ {  fn upcast(__p: Ptr< std_flat_map_int__int__std_less_int___std_vector_int__std_allocator_int____std_vector_int__std_allocator_int___ > ) -> Ptr< std___cpp2rust_flat_map_int__int__std_less_int___std_vector_int__std_allocator_int____std_vector_int__std_allocator_int____true_ >  { (__p).map_non_null(|__p| field_ptr!(__p, __base)) } }
impl Downcast<std_flat_map_int__int__std_less_int___std_vector_int__std_allocator_int____std_vector_int__std_allocator_int___> for std___cpp2rust_flat_map_int__int__std_less_int___std_vector_int__std_allocator_int____std_vector_int__std_allocator_int____true_ {  fn downcast(__p: Ptr< std___cpp2rust_flat_map_int__int__std_less_int___std_vector_int__std_allocator_int____std_vector_int__std_allocator_int____true_ > ) -> Ptr< std_flat_map_int__int__std_less_int___std_vector_int__std_allocator_int____std_vector_int__std_allocator_int___ >  { (__p).map_non_null(|__p| __p.derived_ptr::<std_flat_map_int__int__std_less_int___std_vector_int__std_allocator_int____std_vector_int__std_allocator_int___>(offset_of_field!(std_flat_map_int__int__std_less_int___std_vector_int__std_allocator_int____std_vector_int__std_allocator_int___, __base))) } }
impl std_flat_map_int__int__std_less_int___std_vector_int__std_allocator_int____std_vector_int__std_allocator_int___ { pub  fn constructor_1(this: Ptr<Self>, ) { std___cpp2rust_flat_map_int__int__std_less_int___std_vector_int__std_allocator_int____std_vector_int__std_allocator_int____true_::constructor_1(field_ptr!(this, __base)) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
 } }); } pub fn swap ( this: LvalueRef<Self> , other: LvalueRef<std_flat_map_int__int__std_less_int___std_vector_int__std_allocator_int____std_vector_int__std_allocator_int___ >, ) { let this = this.as_pointer(); let other = other.as_pointer(); swap((field_ptr!(field_ptr!(field_ptr!(this , __base) , c_) , keys) ).bind_lvalue(), (field_ptr!(field_ptr!(field_ptr!(other , __base) , c_) , keys) ).bind_lvalue()) ;
swap((field_ptr!(field_ptr!(field_ptr!(this , __base) , c_) , values) ).bind_lvalue(), (field_ptr!(field_ptr!(field_ptr!(other , __base) , c_) , values) ).bind_lvalue()) ;
swap((field_ptr!(field_ptr!(this , __base) , compare_) ).bind_lvalue(), (field_ptr!(field_ptr!(other , __base) , compare_) ).bind_lvalue()) ;
} pub  fn constructor_4(this: Ptr<Self>, _a0: RvalueRef<std_flat_map_int__int__std_less_int___std_vector_int__std_allocator_int____std_vector_int__std_allocator_int___ >, ) { let _a0 = _a0.as_pointer(); std___cpp2rust_flat_map_int__int__std_less_int___std_vector_int__std_allocator_int____std_vector_int__std_allocator_int____true_::constructor_16(field_ptr!(this, __base), RvalueRef::bind(field_ptr!(_a0 , __base) )) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
 } }); } pub  fn constructor_9(this: Ptr<Self>, mut __a0: std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ , mut __a1: std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ , __a2: LvalueRef<Const<std_less_int_ >>, ) { let __a2 = __a2.const_cast(); std___cpp2rust_flat_map_int__int__std_less_int___std_vector_int__std_allocator_int____std_vector_int__std_allocator_int____true_::constructor_5_1(field_ptr!(this, __base), (__a0 ).clone() , (__a1 ).clone() , LvalueRef::bind((__a2 ).clone() )) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
 } }); } pub  fn constructor_12(this: Ptr<Self>, __a0: ParameterObject<CxxInitializerList<(Value<i32>, Value<i32>)> >, __a1: LvalueRef<Const<std_less_int_ >>, ) { let __a0 = __a0.as_pointer(); let __a1 = __a1.const_cast(); { temporary!(__tmp_89: Value<CxxInitializerList<(Value<i32>, Value<i32>)> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));std___cpp2rust_flat_map_int__int__std_less_int___std_vector_int__std_allocator_int____std_vector_int__std_allocator_int____true_::constructor_8(field_ptr!(this, __base), ParameterObject::bind(temporary!(__tmp_89 = Rc::new(RefCell::new(((*__a0.upgrade().deref()) ).clone() )))) , LvalueRef::bind((__a1 ).clone() )) } ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
 } }); } }
pub fn operator_cmp_88(
    a: LvalueRef<Const<std_flat_map_int__std_basic_string_char__std_char_traits_char___std_allocator_char____std_less_int___std_deque_int__std_allocator_int____std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____ >>,
    b: LvalueRef<Const<std_flat_map_int__std_basic_string_char__std_char_traits_char___std_allocator_char____std_less_int___std_deque_int__std_allocator_int____std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____ >>,
) -> libcc2rs::StrongOrdering {
    let a = a.const_cast();
    let b = b.const_cast();
    let mut size: usize = ((libcc2rs::min(
        (({
            std___cpp2rust_flat_map_int__std_basic_string_char__std_char_traits_char___std_allocator_char____std_less_int___std_deque_int__std_allocator_int____std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______true_::size ( LvalueRef::bind(field_ptr!(a , __base) ) , )
        }) as u64),
        (({
            std___cpp2rust_flat_map_int__std_basic_string_char__std_char_traits_char___std_allocator_char____std_less_int___std_deque_int__std_allocator_int____std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______true_::size ( LvalueRef::bind(field_ptr!(b , __base) ) , )
        }) as u64),
    )) as usize);
    {
        let mut i: usize = 0_usize;
        'loop_: while (i < size) {
            'for_body: {
                let order: Value<libcc2rs::StrongOrdering> = Rc::new(RefCell::new(
                    ({
                        __cpp2rust_three_way_32(
                            LvalueRef::bind(
                                ({
                                    std_deque_int__std_allocator_int__::operator_index_38(
                                        LvalueRef::bind(field_ptr!(
                                            field_ptr!(field_ptr!(a, __base), c_),
                                            keys
                                        )),
                                        i,
                                    )
                                })
                                .const_cast(),
                            ),
                            LvalueRef::bind(
                                ({
                                    std_deque_int__std_allocator_int__::operator_index_38(
                                        LvalueRef::bind(field_ptr!(
                                            field_ptr!(field_ptr!(b, __base), c_),
                                            keys
                                        )),
                                        i,
                                    )
                                })
                                .const_cast(),
                            ),
                        )
                    }),
                ));
                if !(libcc2rs::is_eq(({ (*order.borrow()) }))) {
                    return (*order.borrow());
                }
                let __rhs = ({
                    __cpp2rust_three_way_33 ( LvalueRef ::bind ( (( { std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ :: operator_index_38 ( LvalueRef::bind(field_ptr!(field_ptr!(field_ptr!(a , __base) , c_) , values) ) , i , ) } ) ).const_cast() ) , LvalueRef ::bind ( (( { std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ :: operator_index_38 ( LvalueRef::bind(field_ptr!(field_ptr!(field_ptr!(b , __base) , c_) , values) ) , i , ) } ) ).const_cast() ) , )
                });
                (*order.borrow_mut()) = __rhs;
                if !(libcc2rs::is_eq(({ (*order.borrow()) }))) {
                    return (*order.borrow());
                }
            }
            i.prefix_inc();
        }
    }
    return libcc2rs::StrongOrdering::from(std::cmp::Ord::cmp(
        &({
            std___cpp2rust_flat_map_int__std_basic_string_char__std_char_traits_char___std_allocator_char____std_less_int___std_deque_int__std_allocator_int____std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______true_::size ( LvalueRef::bind(field_ptr!(a , __base) ) , )
        }),
        &({
            std___cpp2rust_flat_map_int__std_basic_string_char__std_char_traits_char___std_allocator_char____std_less_int___std_deque_int__std_allocator_int____std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______true_::size ( LvalueRef::bind(field_ptr!(b , __base) ) , )
        }),
    ));
}
#[derive(TypeTraits)]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(88)]
pub struct std_flat_map_int__std_basic_string_char__std_char_traits_char___std_allocator_char____std_less_int___std_deque_int__std_allocator_int____std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____ { #[offset(0)] #[byte_size(88)] pub __base : std___cpp2rust_flat_map_int__std_basic_string_char__std_char_traits_char___std_allocator_char____std_less_int___std_deque_int__std_allocator_int____std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______true_ , }
impl Upcast<std___cpp2rust_flat_map_int__std_basic_string_char__std_char_traits_char___std_allocator_char____std_less_int___std_deque_int__std_allocator_int____std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______true_> for std_flat_map_int__std_basic_string_char__std_char_traits_char___std_allocator_char____std_less_int___std_deque_int__std_allocator_int____std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____ {  fn upcast(__p: Ptr< std_flat_map_int__std_basic_string_char__std_char_traits_char___std_allocator_char____std_less_int___std_deque_int__std_allocator_int____std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____ > ) -> Ptr< std___cpp2rust_flat_map_int__std_basic_string_char__std_char_traits_char___std_allocator_char____std_less_int___std_deque_int__std_allocator_int____std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______true_ >  { (__p).map_non_null(|__p| field_ptr!(__p, __base)) } }
impl Downcast<std_flat_map_int__std_basic_string_char__std_char_traits_char___std_allocator_char____std_less_int___std_deque_int__std_allocator_int____std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____> for std___cpp2rust_flat_map_int__std_basic_string_char__std_char_traits_char___std_allocator_char____std_less_int___std_deque_int__std_allocator_int____std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______true_ {  fn downcast(__p: Ptr< std___cpp2rust_flat_map_int__std_basic_string_char__std_char_traits_char___std_allocator_char____std_less_int___std_deque_int__std_allocator_int____std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______true_ > ) -> Ptr< std_flat_map_int__std_basic_string_char__std_char_traits_char___std_allocator_char____std_less_int___std_deque_int__std_allocator_int____std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____ >  { (__p).map_non_null(|__p| __p.derived_ptr::<std_flat_map_int__std_basic_string_char__std_char_traits_char___std_allocator_char____std_less_int___std_deque_int__std_allocator_int____std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____>(offset_of_field!(std_flat_map_int__std_basic_string_char__std_char_traits_char___std_allocator_char____std_less_int___std_deque_int__std_allocator_int____std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____, __base))) } }
impl std_flat_map_int__std_basic_string_char__std_char_traits_char___std_allocator_char____std_less_int___std_deque_int__std_allocator_int____std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____ { pub  fn constructor_1(this: Ptr<Self>, ) { std___cpp2rust_flat_map_int__std_basic_string_char__std_char_traits_char___std_allocator_char____std_less_int___std_deque_int__std_allocator_int____std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______true_::constructor_1(field_ptr!(this, __base)) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
 } }); } pub  fn constructor_3(this: Ptr<Self>, _a0: LvalueRef<Const<std_flat_map_int__std_basic_string_char__std_char_traits_char___std_allocator_char____std_less_int___std_deque_int__std_allocator_int____std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____ >>, ) { let _a0 = _a0.const_cast(); std___cpp2rust_flat_map_int__std_basic_string_char__std_char_traits_char___std_allocator_char____std_less_int___std_deque_int__std_allocator_int____std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______true_::constructor_15(field_ptr!(this, __base), LvalueRef::bind(field_ptr!(_a0 , __base) )) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
 } }); } pub  fn constructor_4(this: Ptr<Self>, _a0: RvalueRef<std_flat_map_int__std_basic_string_char__std_char_traits_char___std_allocator_char____std_less_int___std_deque_int__std_allocator_int____std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____ >, ) { let _a0 = _a0.as_pointer(); std___cpp2rust_flat_map_int__std_basic_string_char__std_char_traits_char___std_allocator_char____std_less_int___std_deque_int__std_allocator_int____std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______true_::constructor_16(field_ptr!(this, __base), RvalueRef::bind(field_ptr!(_a0 , __base) )) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
 } }); } pub  fn constructor_7(this: Ptr<Self>, __a0: ParameterObject<std_deque_int__std_allocator_int__ >, __a1: ParameterObject<std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ >, __a2: LvalueRef<Const<std_less_int_ >>, ) { let __a0 = __a0.as_pointer(); let __a1 = __a1.as_pointer(); let __a2 = __a2.const_cast(); { temporary!(__tmp_90: Value<std_deque_int__std_allocator_int__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));temporary!(__tmp_91: Value<std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));std___cpp2rust_flat_map_int__std_basic_string_char__std_char_traits_char___std_allocator_char____std_less_int___std_deque_int__std_allocator_int____std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______true_::constructor_3(field_ptr!(this, __base), ParameterObject::bind(temporary!(__tmp_90, std_deque_int__std_allocator_int__::constructor_9(__tmp_90.as_pointer(), RvalueRef::bind((__a0 ).clone() )) )) , ParameterObject::bind(temporary!(__tmp_91, std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::constructor_9(__tmp_91.as_pointer(), RvalueRef::bind((__a1 ).clone() )) )) , LvalueRef::bind((__a2 ).clone() )) } ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
 } }); } }
pub fn erase_if_89(
    map: LvalueRef<std_flat_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int__std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______std_vector_int__std_allocator_int___ >,
    pred: FnPtr<Generic>,
) -> usize {
    let map = map.as_pointer();
    let pred: Value<FnPtr<Generic>> = Rc::new(RefCell::new(pred));
    return ({
        std_flat_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int__std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______std_vector_int__std_allocator_int___::__erase_if_23_class__lambda_at_flat_containers_cpp_46_33_ ( LvalueRef::bind((map ).clone()) , LvalueRef ::bind ( pred .as_pointer() ) , )
    });
}
pub fn operator_cmp_90(
    a: LvalueRef<Const<std_flat_multimap_int__char__std_greater_int___std_vector_int__std_allocator_int____std_vector_char__std_allocator_char___ >>,
    b: LvalueRef<Const<std_flat_multimap_int__char__std_greater_int___std_vector_int__std_allocator_int____std_vector_char__std_allocator_char___ >>,
) -> libcc2rs::StrongOrdering {
    let a = a.const_cast();
    let b = b.const_cast();
    let mut size: usize = ((libcc2rs::min(
        (({
            std___cpp2rust_flat_map_int__char__std_greater_int___std_vector_int__std_allocator_int____std_vector_char__std_allocator_char____false_::size ( LvalueRef::bind(field_ptr!(a , __base) ) , )
        }) as u64),
        (({
            std___cpp2rust_flat_map_int__char__std_greater_int___std_vector_int__std_allocator_int____std_vector_char__std_allocator_char____false_::size ( LvalueRef::bind(field_ptr!(b , __base) ) , )
        }) as u64),
    )) as usize);
    {
        let mut i: usize = 0_usize;
        'loop_: while (i < size) {
            'for_body: {
                let order: Value<libcc2rs::StrongOrdering> = Rc::new(RefCell::new(
                    ({
                        __cpp2rust_three_way_32(
                            LvalueRef::bind(
                                ({ ((*a.upgrade().deref()).__base.c_.keys).element((i)) }),
                            ),
                            LvalueRef::bind(
                                ({ ((*b.upgrade().deref()).__base.c_.keys).element((i)) }),
                            ),
                        )
                    }),
                ));
                if !(libcc2rs::is_eq(({ (*order.borrow()) }))) {
                    return (*order.borrow());
                }
                let __rhs = ({
                    __cpp2rust_three_way_34(
                        LvalueRef::bind(
                            ({ ((*a.upgrade().deref()).__base.c_.values).element((i)) }),
                        ),
                        LvalueRef::bind(
                            ({ ((*b.upgrade().deref()).__base.c_.values).element((i)) }),
                        ),
                    )
                });
                (*order.borrow_mut()) = __rhs;
                if !(libcc2rs::is_eq(({ (*order.borrow()) }))) {
                    return (*order.borrow());
                }
            }
            i.prefix_inc();
        }
    }
    return libcc2rs::StrongOrdering::from(std::cmp::Ord::cmp(
        &({
            std___cpp2rust_flat_map_int__char__std_greater_int___std_vector_int__std_allocator_int____std_vector_char__std_allocator_char____false_::size ( LvalueRef::bind(field_ptr!(a , __base) ) , )
        }),
        &({
            std___cpp2rust_flat_map_int__char__std_greater_int___std_vector_int__std_allocator_int____std_vector_char__std_allocator_char____false_::size ( LvalueRef::bind(field_ptr!(b , __base) ) , )
        }),
    ));
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Clone, CppRecord, VaArg, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(56)]
pub struct std_flat_multimap_int__char__std_greater_int___std_vector_int__std_allocator_int____std_vector_char__std_allocator_char___ { #[offset(0)] #[byte_size(56)] pub __base : std___cpp2rust_flat_map_int__char__std_greater_int___std_vector_int__std_allocator_int____std_vector_char__std_allocator_char____false_ , }
impl Upcast<std___cpp2rust_flat_map_int__char__std_greater_int___std_vector_int__std_allocator_int____std_vector_char__std_allocator_char____false_> for std_flat_multimap_int__char__std_greater_int___std_vector_int__std_allocator_int____std_vector_char__std_allocator_char___ {  fn upcast(__p: Ptr< std_flat_multimap_int__char__std_greater_int___std_vector_int__std_allocator_int____std_vector_char__std_allocator_char___ > ) -> Ptr< std___cpp2rust_flat_map_int__char__std_greater_int___std_vector_int__std_allocator_int____std_vector_char__std_allocator_char____false_ >  { (__p).map_non_null(|__p| field_ptr!(__p, __base)) } }
impl Downcast<std_flat_multimap_int__char__std_greater_int___std_vector_int__std_allocator_int____std_vector_char__std_allocator_char___> for std___cpp2rust_flat_map_int__char__std_greater_int___std_vector_int__std_allocator_int____std_vector_char__std_allocator_char____false_ {  fn downcast(__p: Ptr< std___cpp2rust_flat_map_int__char__std_greater_int___std_vector_int__std_allocator_int____std_vector_char__std_allocator_char____false_ > ) -> Ptr< std_flat_multimap_int__char__std_greater_int___std_vector_int__std_allocator_int____std_vector_char__std_allocator_char___ >  { (__p).map_non_null(|__p| __p.derived_ptr::<std_flat_multimap_int__char__std_greater_int___std_vector_int__std_allocator_int____std_vector_char__std_allocator_char___>(offset_of_field!(std_flat_multimap_int__char__std_greater_int___std_vector_int__std_allocator_int____std_vector_char__std_allocator_char___, __base))) } }
impl std_flat_multimap_int__char__std_greater_int___std_vector_int__std_allocator_int____std_vector_char__std_allocator_char___ { pub  fn constructor_1(this: Ptr<Self>, ) { std___cpp2rust_flat_map_int__char__std_greater_int___std_vector_int__std_allocator_int____std_vector_char__std_allocator_char____false_::constructor_1(field_ptr!(this, __base)) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
 } }); } pub  fn constructor_4(this: Ptr<Self>, _a0: RvalueRef<std_flat_multimap_int__char__std_greater_int___std_vector_int__std_allocator_int____std_vector_char__std_allocator_char___ >, ) { let _a0 = _a0.as_pointer(); std___cpp2rust_flat_map_int__char__std_greater_int___std_vector_int__std_allocator_int____std_vector_char__std_allocator_char____false_::constructor_16(field_ptr!(this, __base), RvalueRef::bind(field_ptr!(_a0 , __base) )) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
 } }); } pub  fn constructor_12(this: Ptr<Self>, __a0: ParameterObject<CxxInitializerList<(Value<i32>, Value<i8>)> >, __a1: LvalueRef<Const<std_greater_int_ >>, ) { let __a0 = __a0.as_pointer(); let __a1 = __a1.const_cast(); { temporary!(__tmp_92: Value<CxxInitializerList<(Value<i32>, Value<i8>)> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));std___cpp2rust_flat_map_int__char__std_greater_int___std_vector_int__std_allocator_int____std_vector_char__std_allocator_char____false_::constructor_8(field_ptr!(this, __base), ParameterObject::bind(temporary!(__tmp_92 = Rc::new(RefCell::new(((*__a0.upgrade().deref()) ).clone() )))) , LvalueRef::bind((__a1 ).clone() )) } ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
 } }); } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(32)]
pub struct std___cpp2rust_flat_set_int__std_less_int___std_vector_int__std_allocator_int____true_ {
    #[offset(0)]
    #[byte_size(24)]
    keys_: CxxVector<i32>,
    #[offset(24)]
    #[byte_size(1)]
    compare_: std_less_int_,
}
impl std___cpp2rust_flat_set_int__std_less_int___std_vector_int__std_allocator_int____true_ {
    pub fn constructor_1(this: Ptr<Self>) {
        CxxVector::construct((field_ptr!(this, keys_)), ());
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, keys_)));
            }
        });
        field!(this, compare_).write(<std_less_int_>::default());
    }
    pub fn constructor_8(
        this: Ptr<Self>,
        values: ParameterObject<CxxInitializerList<i32>>,
        compare: LvalueRef<Const<std_less_int_>>,
    ) {
        let values = values.as_pointer();
        let compare = compare.const_cast();
        CxxVector::construct_range(
            (field_ptr!(this, keys_)),
            ((Rc::new(RefCell::new(({ (*values.upgrade().deref()).begin() })))).as_pointer())
                .bind_parameter_object(),
            ((Rc::new(RefCell::new(({ (*values.upgrade().deref()).end() })))).as_pointer())
                .bind_parameter_object(),
            (),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, keys_)));
            }
        });
        field!(this, compare_).write(compare.read());
        ({
            std___cpp2rust_flat_set_int__std_less_int___std_vector_int__std_allocator_int____true_::__sort ( LvalueRef::bind(this.clone()) , )
        });
    }
    pub fn constructor_9(
        this: Ptr<Self>,
        mut _a0: std_sorted_unique_t,
        values: ParameterObject<CxxInitializerList<i32>>,
        compare: LvalueRef<Const<std_less_int_>>,
    ) {
        let values = values.as_pointer();
        let compare = compare.const_cast();
        CxxVector::construct_range(
            (field_ptr!(this, keys_)),
            ((Rc::new(RefCell::new(({ (*values.upgrade().deref()).begin() })))).as_pointer())
                .bind_parameter_object(),
            ((Rc::new(RefCell::new(({ (*values.upgrade().deref()).end() })))).as_pointer())
                .bind_parameter_object(),
            (),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, keys_)));
            }
        });
        field!(this, compare_).write(compare.read());
    }
    pub fn begin(this: LvalueRef<Const<Self>>, __return: Ptr<RandomAccessIterator<i32>>) {
        let this = this.const_cast();
        __return.write(((*this.upgrade().deref()).keys_).begin());
        return;
    }
    pub fn end(this: LvalueRef<Const<Self>>, __return: Ptr<RandomAccessIterator<i32>>) {
        let this = this.const_cast();
        __return.write(((*this.upgrade().deref()).keys_).end());
        return;
    }    pub fn rbegin ( this: LvalueRef<Const<Self>> , ) -> std_reverse_iterator___gnu_cxx___normal_iterator_const_int_ptr__std_vector_int__std_allocator_int____{
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.const_cast();
        {
            temporary!(__tmp_93: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            return {
                let __v: Value<std_reverse_iterator___gnu_cxx___normal_iterator_const_int_ptr__std_vector_int__std_allocator_int____ > = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                std_reverse_iterator___gnu_cxx___normal_iterator_const_int_ptr__std_vector_int__std_allocator_int____::constructor_2(__v.as_pointer(), ParameterObject::bind(temporary!(__tmp_93, ( { std___cpp2rust_flat_set_int__std_less_int___std_vector_int__std_allocator_int____true_::end ( LvalueRef::bind(this.clone()) , __tmp_93.as_pointer() , ) } ) )) ) ;
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            };
        };
    }
    pub fn size(this: LvalueRef<Const<Self>>) -> usize {
        let this = this.const_cast();
        return ((*this.upgrade().deref()).keys_).size();
    }
    pub fn insert_29(
        this: LvalueRef<Self>,
        __return: Ptr<(Value<RandomAccessIterator<i32>>, Value<bool>)>,
        key: RvalueRef<i32>,
    ) {
        let this = this.as_pointer();
        let key = key.as_pointer();
        ({
            std___cpp2rust_flat_set_int__std_less_int___std_vector_int__std_allocator_int____true_::__insert_61_int ( LvalueRef::bind(this.clone()) , __return.clone() , RvalueRef ::bind ( (key ).clone() ) , )
        });
        return;
    }
    pub fn erase_42(this: LvalueRef<Self>, key: LvalueRef<Const<i32>>) -> usize {
        let this = this.as_pointer();
        let key = key.const_cast();
        return ({
            std___cpp2rust_flat_set_int__std_less_int___std_vector_int__std_allocator_int____true_::__erase_64_int ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (key ).clone() ) , )
        });
    }
    pub fn lower_bound(
        this: LvalueRef<Const<Self>>,
        __return: Ptr<RandomAccessIterator<i32>>,
        key: LvalueRef<Const<i32>>,
    ) {
        let this = this.const_cast();
        let key = key.const_cast();
        {
            temporary!(__tmp_95: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            match (temporary!(
                __tmp_95,
                ({
                    std___cpp2rust_flat_set_int__std_less_int___std_vector_int__std_allocator_int____true_::begin ( LvalueRef::bind(this.clone()) , __tmp_95.as_pointer() , )
                })
            ),)
            {
                (__tmp_94,) => {
                    let __n: Value<isize> = Rc::new(RefCell::new(
                        (({
                            __cpp2rust_flat_bound_55(
                                LvalueRef::bind(field_ptr!(this, keys_)),
                                LvalueRef::bind((key).clone()),
                                LvalueRef::bind(field_ptr!(this, compare_)),
                            )
                        }) as isize),
                    ));
                    Addition::addition(
                        (__return.clone()),
                        ((__tmp_94).clone()).bind_lvalue_const(),
                        __n.as_pointer().bind_lvalue_const(),
                    )
                }
            }
        };
        return;
    }
    fn __sort(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        {
            temporary!(__tmp_96: Value<CxxVector<u64> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            ({
                temporary!(
                    __tmp_96,
                    ({
                        __cpp2rust_flat_order_64(
                            __tmp_96.as_pointer(),
                            LvalueRef::bind(field_ptr!(this, keys_)),
                            LvalueRef::bind(field_ptr!(this, compare_)),
                        )
                    })
                );
                __cpp2rust_flat_permute_69(
                    LvalueRef::bind(field_ptr!(this, keys_)),
                    LvalueRef::bind(__tmp_96.as_pointer()),
                )
            })
        };
    }
    pub fn constructor_17(
        this: Ptr<Self>,
        _a0: RvalueRef<
            std___cpp2rust_flat_set_int__std_less_int___std_vector_int__std_allocator_int____true_,
        >,
    ) {
        let _a0 = _a0.as_pointer();
        CxxVector::construct(
            (field_ptr!(this, keys_)),
            ((field_ptr!(_a0, keys_)).bind_rvalue(),),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, keys_)));
            }
        });
        field!(this, compare_).write({ (*_a0.upgrade().deref()).compare_ });
    }
    fn __insert_61_int(
        this: LvalueRef<Self>,
        __return: Ptr<(Value<RandomAccessIterator<i32>>, Value<bool>)>,
        key: RvalueRef<i32>,
    ) {
        let this = this.as_pointer();
        let key = key.as_pointer();
        let mut position: usize = ({
            __cpp2rust_flat_bound_55(
                LvalueRef::bind(field_ptr!(this, keys_)),
                LvalueRef::bind((key).clone()),
                LvalueRef::bind(field_ptr!(this, compare_)),
            )
        });
        {
            if (position < ((*this.upgrade().deref()).keys_).size())
                && (!({
                    std_less_int_::operator_call(
                        LvalueRef::bind(field_ptr!(this, compare_)),
                        LvalueRef::bind((key).clone()),
                        LvalueRef::bind(
                            ({ ((*this.upgrade().deref()).keys_).element((position)) }),
                        ),
                    )
                }))
            {
                __return .write ( { temporary!(__tmp_97: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));(Rc::new(RefCell::new(({ let __v: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); {let __n: Value<isize> = Rc::new(RefCell::new((( position as isize ) ))); Addition::addition((__v.as_pointer()), (temporary!(__tmp_97, ( { std___cpp2rust_flat_set_int__std_less_int___std_vector_int__std_allocator_int____true_::begin ( LvalueRef::bind(this.clone()) , __tmp_97.as_pointer() , ) } ) )).bind_lvalue_const(), __n.as_pointer().bind_lvalue_const())} ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ))), Rc::new(RefCell::new((false )))) } ) ;
                return;
            }
            {
                temporary!(__tmp_100: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                temporary!(__tmp_99: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                temporary!(__tmp_98: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                CxxVector::emplace(
                    (field_ptr!(this, keys_)).bind_lvalue(),
                    (temporary!(
                        __tmp_98,
                        Constructor::construct(
                            (__tmp_98.as_pointer()),
                            ((temporary!(__tmp_99, {
                                let __n: Value<isize> = Rc::new(RefCell::new((position as isize)));
                                Addition::addition(
                                    (__tmp_99.as_pointer()),
                                    (temporary!(
                                        __tmp_100 = Rc::new(RefCell::new(
                                            ((*this.upgrade().deref()).keys_).begin()
                                        ))
                                    ))
                                    .bind_lvalue_const(),
                                    __n.as_pointer().bind_lvalue_const(),
                                )
                            }))
                            .bind_lvalue_const(),)
                        )
                    ))
                    .bind_parameter_object(),
                    (key.read()),
                )
            };
            __return .write ( { temporary!(__tmp_101: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));(Rc::new(RefCell::new(({ let __v: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); {let __n: Value<isize> = Rc::new(RefCell::new((( position as isize ) ))); Addition::addition((__v.as_pointer()), (temporary!(__tmp_101, ( { std___cpp2rust_flat_set_int__std_less_int___std_vector_int__std_allocator_int____true_::begin ( LvalueRef::bind(this.clone()) , __tmp_101.as_pointer() , ) } ) )).bind_lvalue_const(), __n.as_pointer().bind_lvalue_const())} ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ))), Rc::new(RefCell::new((true )))) } ) ;
            return;
        }
        panic!("ub: non-void function does not return a value")
    }
    fn __erase_64_int(this: LvalueRef<Self>, key: LvalueRef<Const<i32>>) -> usize {
        let this = this.as_pointer();
        let key = key.const_cast();
        let mut first: usize = ({
            __cpp2rust_flat_bound_55(
                LvalueRef::bind(field_ptr!(this, keys_)),
                LvalueRef::bind((key).clone()),
                LvalueRef::bind(field_ptr!(this, compare_)),
            )
        });
        let mut last: usize = ({
            __cpp2rust_flat_bound_56(
                LvalueRef::bind(field_ptr!(this, keys_)),
                LvalueRef::bind((key).clone()),
                LvalueRef::bind(field_ptr!(this, compare_)),
            )
        });
        {
            temporary!(__tmp_104: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_103: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_102: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_107: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_106: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_105: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            CxxVector::erase_range(
                (field_ptr!(this, keys_)).bind_lvalue(),
                (temporary!(
                    __tmp_102,
                    Constructor::construct(
                        (__tmp_102.as_pointer()),
                        ((temporary!(__tmp_103, {
                            let __n: Value<isize> = Rc::new(RefCell::new((first as isize)));
                            Addition::addition(
                                (__tmp_103.as_pointer()),
                                (temporary!(
                                    __tmp_104 = Rc::new(RefCell::new(
                                        ((*this.upgrade().deref()).keys_).begin()
                                    ))
                                ))
                                .bind_lvalue_const(),
                                __n.as_pointer().bind_lvalue_const(),
                            )
                        }))
                        .bind_lvalue_const(),)
                    )
                ))
                .bind_parameter_object(),
                (temporary!(
                    __tmp_105,
                    Constructor::construct(
                        (__tmp_105.as_pointer()),
                        ((temporary!(__tmp_106, {
                            let __n: Value<isize> = Rc::new(RefCell::new((last as isize)));
                            Addition::addition(
                                (__tmp_106.as_pointer()),
                                (temporary!(
                                    __tmp_107 = Rc::new(RefCell::new(
                                        ((*this.upgrade().deref()).keys_).begin()
                                    ))
                                ))
                                .bind_lvalue_const(),
                                __n.as_pointer().bind_lvalue_const(),
                            )
                        }))
                        .bind_lvalue_const(),)
                    )
                ))
                .bind_parameter_object(),
            )
        };
        return (last).wrapping_sub(first);
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(32)]
pub struct std___cpp2rust_flat_set_std_basic_string_char__std_char_traits_char___std_allocator_char____std_less_void___std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______false_
{
    #[offset(0)]
    #[byte_size(24)]
    keys_: CxxVector<Vec<i8>>,
    #[offset(24)]
    #[byte_size(1)]
    compare_: std_less_void_,
}
impl std___cpp2rust_flat_set_std_basic_string_char__std_char_traits_char___std_allocator_char____std_less_void___std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______false_ { pub  fn constructor_1(this: Ptr<Self>, ) { CxxVector::construct((field_ptr!(this, keys_)), ()) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, keys_)));
 } }); field!(this, compare_).write(<std_less_void_ >::default() ); } pub  fn constructor_8(this: Ptr<Self>, values: ParameterObject<CxxInitializerList<Vec<i8>> >, compare: LvalueRef<Const<std_less_void_ >>, ) { let values = values.as_pointer(); let compare = compare.const_cast(); CxxVector::construct_range((field_ptr!(this, keys_)), ((Rc::new(RefCell::new(({ ((*values.upgrade().deref()) ).begin() }) ))).as_pointer()).bind_parameter_object(), ((Rc::new(RefCell::new(({ ((*values.upgrade().deref()) ).end() }) ))).as_pointer()).bind_parameter_object(), ()) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, keys_)));
 } }); field!(this, compare_).write(compare.read() ); ( { std___cpp2rust_flat_set_std_basic_string_char__std_char_traits_char___std_allocator_char____std_less_void___std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______false_::__sort ( LvalueRef::bind(this.clone()) , ) } ) ;
} pub fn begin ( this: LvalueRef<Const<Self>> , __return: Ptr< RandomAccessIterator<Vec<i8>> > , ) { let this = this.const_cast(); __return .write ( ((*this .upgrade().deref()) . keys_ ).begin() ) ;
return ;
;
} pub fn end ( this: LvalueRef<Const<Self>> , __return: Ptr< RandomAccessIterator<Vec<i8>> > , ) { let this = this.const_cast(); __return .write ( ((*this .upgrade().deref()) . keys_ ).end() ) ;
return ;
;
} pub fn size ( this: LvalueRef<Const<Self>> , ) -> usize { let this = this.const_cast(); return ((*this .upgrade().deref()) . keys_ ).size() ;
} pub fn insert_29 ( this: LvalueRef<Self> , __return: Ptr< RandomAccessIterator<Vec<i8>> > , key: RvalueRef<Vec<i8> >, ) { let this = this.as_pointer(); let key = key.as_pointer(); ( { std___cpp2rust_flat_set_std_basic_string_char__std_char_traits_char___std_allocator_char____std_less_void___std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______false_::__insert_61_class_std_basic_string_char_ ( LvalueRef::bind(this.clone()) , __return.clone() , RvalueRef ::bind ( (key ).clone() ) , ) } ) ;
return ;
;
} fn __sort ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); { temporary!(__tmp_108: Value<CxxVector<u64> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));( { temporary!(__tmp_108, ( { __cpp2rust_flat_order_66 ( __tmp_108.as_pointer() , LvalueRef ::bind ( field_ptr!(this , keys_) ) , LvalueRef ::bind ( field_ptr!(this , compare_) ) , ) } ) ); __cpp2rust_flat_permute_67 ( LvalueRef ::bind ( field_ptr!(this , keys_) ) , LvalueRef ::bind ( __tmp_108.as_pointer() ) , ) } ) } ;
} pub  fn constructor_17(this: Ptr<Self>, _a0: RvalueRef<std___cpp2rust_flat_set_std_basic_string_char__std_char_traits_char___std_allocator_char____std_less_void___std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______false_ >, ) { let _a0 = _a0.as_pointer(); CxxVector::construct((field_ptr!(this, keys_)), ((field_ptr!(_a0 , keys_) ).bind_rvalue(),)) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, keys_)));
 } }); field!(this, compare_).write({ (*_a0.upgrade().deref()) . compare_  } ); } pub fn emplace_26_const_char__ref_arr2arr ( this: LvalueRef<Self> , __return: Ptr< RandomAccessIterator<Vec<i8>> > , args : Ptr< i8 > , ) { let this = this.as_pointer(); { temporary!(__tmp_109: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));( { temporary!(__tmp_109 = Rc::new(RefCell::new({let mut __bytes = (args ).to_c_bytes(); __bytes.push(0); __bytes} ))); std___cpp2rust_flat_set_std_basic_string_char__std_char_traits_char___std_allocator_char____std_less_void___std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______false_::insert_29 ( LvalueRef::bind(this.clone()) , __return.clone() , RvalueRef ::bind ( __tmp_109.as_pointer() ) , ) } ) } ;
return ;
;
} pub fn count_50_chararr2arr ( this: LvalueRef<Const<Self>> , key : Ptr< i8 > , ) -> usize { let this = this.const_cast(); return ( { std___cpp2rust_flat_set_std_basic_string_char__std_char_traits_char___std_allocator_char____std_less_void___std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______false_::__count_62_chararr2arr ( LvalueRef::bind(this.clone()) , (key ).clone() , ) } ) ;
} pub fn contains_52_class_std_basic_string_view_char_ ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<std_basic_string_view_char__std_char_traits_char__ >>, ) -> bool { let this = this.const_cast(); let key = key.const_cast(); return ( ( { std___cpp2rust_flat_set_std_basic_string_char__std_char_traits_char___std_allocator_char____std_less_void___std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______false_::__count_62_class_std_basic_string_view_char_ ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (key ).clone() ) , ) } ) != 0_usize ) ;
} fn __insert_61_class_std_basic_string_char_ ( this: LvalueRef<Self> , __return: Ptr< RandomAccessIterator<Vec<i8>> > , key: RvalueRef<Vec<i8> >, ) { let this = this.as_pointer(); let key = key.as_pointer(); let mut position : usize = ( { __cpp2rust_flat_bound_57 ( LvalueRef ::bind ( field_ptr!(this , keys_) ) , LvalueRef ::bind ( (key ).clone() ) , LvalueRef ::bind ( field_ptr!(this , compare_) ) , ) } ) ;
;
;
{ { temporary!(__tmp_112: Value<RandomAccessIterator<Vec<i8>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));temporary!(__tmp_111: Value<RandomAccessIterator<Vec<i8>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));temporary!(__tmp_110: Value<RandomAccessIterator<Vec<i8>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));CxxVector::emplace((field_ptr!(this , keys_) ).bind_lvalue(), (temporary!(__tmp_110, Constructor::construct((__tmp_110.as_pointer()), ((temporary!(__tmp_111, {let __n: Value<isize> = Rc::new(RefCell::new((( position as isize ) ))); Addition::addition((__tmp_111.as_pointer()), (temporary!(__tmp_112 = Rc::new(RefCell::new(((*this .upgrade().deref()) . keys_ ).begin() )))).bind_lvalue_const(), __n.as_pointer().bind_lvalue_const())} )).bind_lvalue_const(),)) )).bind_parameter_object(), (<RvalueRef<Vec<i8> >>::bind((key ).clone() ),)) } ;
{ temporary!(__tmp_113: Value<RandomAccessIterator<Vec<i8>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));{let __n: Value<isize> = Rc::new(RefCell::new((( position as isize ) ))); Addition::addition((__return.clone()), (temporary!(__tmp_113, ( { std___cpp2rust_flat_set_std_basic_string_char__std_char_traits_char___std_allocator_char____std_less_void___std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______false_::begin ( LvalueRef::bind(this.clone()) , __tmp_113.as_pointer() , ) } ) )).bind_lvalue_const(), __n.as_pointer().bind_lvalue_const())} } ;
return ;
;
} panic!("ub: non-void function does not return a value") } fn __count_62_chararr2arr ( this: LvalueRef<Const<Self>> , key : Ptr< i8 > , ) -> usize { let this = this.const_cast(); return ( ( { __cpp2rust_flat_bound_58 ( LvalueRef ::bind ( field_ptr!(this , keys_) ) , (key ).clone() , LvalueRef ::bind ( field_ptr!(this , compare_) ) , ) } ) ) . wrapping_sub ( ( { __cpp2rust_flat_bound_59 ( LvalueRef ::bind ( field_ptr!(this , keys_) ) , (key ).clone() , LvalueRef ::bind ( field_ptr!(this , compare_) ) , ) } ) ) ;
} fn __count_62_class_std_basic_string_view_char_ ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<std_basic_string_view_char__std_char_traits_char__ >>, ) -> usize { let this = this.const_cast(); let key = key.const_cast(); return ( ( { __cpp2rust_flat_bound_60 ( LvalueRef ::bind ( field_ptr!(this , keys_) ) , LvalueRef ::bind ( (key ).clone() ) , LvalueRef ::bind ( field_ptr!(this , compare_) ) , ) } ) ) . wrapping_sub ( ( { __cpp2rust_flat_bound_61 ( LvalueRef ::bind ( field_ptr!(this , keys_) ) , LvalueRef ::bind ( (key ).clone() ) , LvalueRef ::bind ( field_ptr!(this , compare_) ) , ) } ) ) ;
} }
pub fn operator_eq_91(
    a: LvalueRef<Const<std_flat_set_int__std_less_int___std_vector_int__std_allocator_int___>>,
    b: LvalueRef<Const<std_flat_set_int__std_less_int___std_vector_int__std_allocator_int___>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return Cpp17EqualityComparable::is_equal(
        (field_ptr!(field_ptr!(a, __base), keys_)).bind_lvalue_const(),
        (field_ptr!(field_ptr!(b, __base), keys_)).bind_lvalue_const(),
    );
}
pub fn operator_cmp_92(
    a: LvalueRef<Const<std_flat_set_int__std_less_int___std_vector_int__std_allocator_int___>>,
    b: LvalueRef<Const<std_flat_set_int__std_less_int___std_vector_int__std_allocator_int___>>,
) -> libcc2rs::StrongOrdering {
    let a = a.const_cast();
    let b = b.const_cast();
    return ({ __cpp2rust_compare_35(LvalueRef::bind((a).clone()), LvalueRef::bind((b).clone())) });
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Clone, CppRecord, VaArg, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(32)]
pub struct std_flat_set_int__std_less_int___std_vector_int__std_allocator_int___ {
    #[offset(0)]
    #[byte_size(32)]
    pub __base:
        std___cpp2rust_flat_set_int__std_less_int___std_vector_int__std_allocator_int____true_,
}
impl Upcast<std___cpp2rust_flat_set_int__std_less_int___std_vector_int__std_allocator_int____true_>
    for std_flat_set_int__std_less_int___std_vector_int__std_allocator_int___
{
    fn upcast(
        __p: Ptr<std_flat_set_int__std_less_int___std_vector_int__std_allocator_int___>,
    ) -> Ptr<std___cpp2rust_flat_set_int__std_less_int___std_vector_int__std_allocator_int____true_>
    {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<std_flat_set_int__std_less_int___std_vector_int__std_allocator_int___>
    for std___cpp2rust_flat_set_int__std_less_int___std_vector_int__std_allocator_int____true_
{
    fn downcast(
        __p: Ptr<
            std___cpp2rust_flat_set_int__std_less_int___std_vector_int__std_allocator_int____true_,
        >,
    ) -> Ptr<std_flat_set_int__std_less_int___std_vector_int__std_allocator_int___> {
        (__p).map_non_null(|__p| __p.derived_ptr::<std_flat_set_int__std_less_int___std_vector_int__std_allocator_int___>(offset_of_field!(std_flat_set_int__std_less_int___std_vector_int__std_allocator_int___, __base)))
    }
}
impl std_flat_set_int__std_less_int___std_vector_int__std_allocator_int___ {
    pub fn constructor_1(this: Ptr<Self>) {
        std___cpp2rust_flat_set_int__std_less_int___std_vector_int__std_allocator_int____true_::constructor_1(field_ptr!(this, __base)) ;
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
    }
    pub fn constructor_4(
        this: Ptr<Self>,
        _a0: RvalueRef<std_flat_set_int__std_less_int___std_vector_int__std_allocator_int___>,
    ) {
        let _a0 = _a0.as_pointer();
        std___cpp2rust_flat_set_int__std_less_int___std_vector_int__std_allocator_int____true_::constructor_17(field_ptr!(this, __base), RvalueRef::bind(field_ptr!(_a0 , __base) )) ;
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
    }
    pub fn constructor_12(
        this: Ptr<Self>,
        __a0: ParameterObject<CxxInitializerList<i32>>,
        __a1: LvalueRef<Const<std_less_int_>>,
    ) {
        let __a0 = __a0.as_pointer();
        let __a1 = __a1.const_cast();
        {
            temporary!(__tmp_114: Value<CxxInitializerList<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            std___cpp2rust_flat_set_int__std_less_int___std_vector_int__std_allocator_int____true_::constructor_8(field_ptr!(this, __base), ParameterObject::bind(temporary!(__tmp_114 = Rc::new(RefCell::new(((*__a0.upgrade().deref()) ).clone() )))) , LvalueRef::bind((__a1 ).clone() ))
        };
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
    }
    pub fn constructor_13(
        this: Ptr<Self>,
        mut __a0: std_sorted_unique_t,
        __a1: ParameterObject<CxxInitializerList<i32>>,
        __a2: LvalueRef<Const<std_less_int_>>,
    ) {
        let __a1 = __a1.as_pointer();
        let __a2 = __a2.const_cast();
        {
            temporary!(__tmp_115: Value<CxxInitializerList<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            std___cpp2rust_flat_set_int__std_less_int___std_vector_int__std_allocator_int____true_::constructor_9(field_ptr!(this, __base), __a0 , ParameterObject::bind(temporary!(__tmp_115 = Rc::new(RefCell::new(((*__a1.upgrade().deref()) ).clone() )))) , LvalueRef::bind((__a2 ).clone() ))
        };
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
    }
}
pub fn operator_cmp_93(
    a: LvalueRef<Const<std_flat_multiset_std_basic_string_char__std_char_traits_char___std_allocator_char____std_less_void___std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____ >>,
    b: LvalueRef<Const<std_flat_multiset_std_basic_string_char__std_char_traits_char___std_allocator_char____std_less_void___std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____ >>,
) -> libcc2rs::StrongOrdering {
    let a = a.const_cast();
    let b = b.const_cast();
    return ({ __cpp2rust_compare_36(LvalueRef::bind((a).clone()), LvalueRef::bind((b).clone())) });
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Clone, CppRecord, VaArg, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(32)]
pub struct std_flat_multiset_std_basic_string_char__std_char_traits_char___std_allocator_char____std_less_void___std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____ { #[offset(0)] #[byte_size(32)] pub __base : std___cpp2rust_flat_set_std_basic_string_char__std_char_traits_char___std_allocator_char____std_less_void___std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______false_ , }
impl Upcast<std___cpp2rust_flat_set_std_basic_string_char__std_char_traits_char___std_allocator_char____std_less_void___std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______false_> for std_flat_multiset_std_basic_string_char__std_char_traits_char___std_allocator_char____std_less_void___std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____ {  fn upcast(__p: Ptr< std_flat_multiset_std_basic_string_char__std_char_traits_char___std_allocator_char____std_less_void___std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____ > ) -> Ptr< std___cpp2rust_flat_set_std_basic_string_char__std_char_traits_char___std_allocator_char____std_less_void___std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______false_ >  { (__p).map_non_null(|__p| field_ptr!(__p, __base)) } }
impl Downcast<std_flat_multiset_std_basic_string_char__std_char_traits_char___std_allocator_char____std_less_void___std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____> for std___cpp2rust_flat_set_std_basic_string_char__std_char_traits_char___std_allocator_char____std_less_void___std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______false_ {  fn downcast(__p: Ptr< std___cpp2rust_flat_set_std_basic_string_char__std_char_traits_char___std_allocator_char____std_less_void___std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______false_ > ) -> Ptr< std_flat_multiset_std_basic_string_char__std_char_traits_char___std_allocator_char____std_less_void___std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____ >  { (__p).map_non_null(|__p| __p.derived_ptr::<std_flat_multiset_std_basic_string_char__std_char_traits_char___std_allocator_char____std_less_void___std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____>(offset_of_field!(std_flat_multiset_std_basic_string_char__std_char_traits_char___std_allocator_char____std_less_void___std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____, __base))) } }
impl std_flat_multiset_std_basic_string_char__std_char_traits_char___std_allocator_char____std_less_void___std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____ { pub  fn constructor_1(this: Ptr<Self>, ) { std___cpp2rust_flat_set_std_basic_string_char__std_char_traits_char___std_allocator_char____std_less_void___std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______false_::constructor_1(field_ptr!(this, __base)) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
 } }); } pub  fn constructor_4(this: Ptr<Self>, _a0: RvalueRef<std_flat_multiset_std_basic_string_char__std_char_traits_char___std_allocator_char____std_less_void___std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____ >, ) { let _a0 = _a0.as_pointer(); std___cpp2rust_flat_set_std_basic_string_char__std_char_traits_char___std_allocator_char____std_less_void___std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______false_::constructor_17(field_ptr!(this, __base), RvalueRef::bind(field_ptr!(_a0 , __base) )) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
 } }); } pub  fn constructor_12(this: Ptr<Self>, __a0: ParameterObject<CxxInitializerList<Vec<i8>> >, __a1: LvalueRef<Const<std_less_void_ >>, ) { let __a0 = __a0.as_pointer(); let __a1 = __a1.const_cast(); { temporary!(__tmp_116: Value<CxxInitializerList<Vec<i8>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));std___cpp2rust_flat_set_std_basic_string_char__std_char_traits_char___std_allocator_char____std_less_void___std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______false_::constructor_8(field_ptr!(this, __base), ParameterObject::bind(temporary!(__tmp_116 = Rc::new(RefCell::new(((*__a0.upgrade().deref()) ).clone() )))) , LvalueRef::bind((__a1 ).clone() )) } ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
 } }); } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(32)]
pub struct std___cpp2rust_tree_link {
    #[offset(0)]
    #[byte_size(8)]
    pub parent: Ptr<std___cpp2rust_tree_link>,
    #[offset(8)]
    #[byte_size(8)]
    pub left: Ptr<std___cpp2rust_tree_link>,
    #[offset(16)]
    #[byte_size(8)]
    pub right: Ptr<std___cpp2rust_tree_link>,
    #[offset(24)]
    pub red: bool,
}
impl std___cpp2rust_tree_link {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
}
impl Default for std___cpp2rust_tree_link {
    fn default() -> Self {
        {
            std___cpp2rust_tree_link {
                parent: Ptr::<std___cpp2rust_tree_link>::null(),
                left: Ptr::<std___cpp2rust_tree_link>::null(),
                right: Ptr::<std___cpp2rust_tree_link>::null(),
                red: true,
            }
        }
    }
}
impl std___cpp2rust_tree_node_std_pair_const_int__int__ {
    pub fn constructor_1_1(this: Ptr<Self>, args: LvalueRef<Const<(Value<i32>, Value<i32>)>>) {
        let args = args.const_cast();
        field!(this, __base).write(<std___cpp2rust_tree_link>::default());
        Constructor::construct(
            (field_ptr!(this, value)),
            (((args).clone()).bind_lvalue_const(),),
        );
    }
}
impl std___cpp2rust_tree_node_std_pair_const_int__int__ {
    pub fn constructor_1_2(this: Ptr<Self>, args: RvalueRef<(Value<i32>, Value<i32>)>) {
        let args = args.as_pointer();
        field!(this, __base).write(<std___cpp2rust_tree_link>::default());
        Constructor::construct((field_ptr!(this, value)), (((args).clone()).bind_rvalue(),));
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(40)]
pub struct std___cpp2rust_tree_node_std_pair_const_int__int__ {
    #[offset(0)]
    #[byte_size(32)]
    pub __base: std___cpp2rust_tree_link,
    #[offset(28)]
    #[byte_size(8)]
    pub value: (Value<i32>, Value<i32>),
}
impl Upcast<std___cpp2rust_tree_link> for std___cpp2rust_tree_node_std_pair_const_int__int__ {
    fn upcast(
        __p: Ptr<std___cpp2rust_tree_node_std_pair_const_int__int__>,
    ) -> Ptr<std___cpp2rust_tree_link> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<std___cpp2rust_tree_node_std_pair_const_int__int__> for std___cpp2rust_tree_link {
    fn downcast(
        __p: Ptr<std___cpp2rust_tree_link>,
    ) -> Ptr<std___cpp2rust_tree_node_std_pair_const_int__int__> {
        (__p).map_non_null(|__p| {
            __p.derived_ptr::<std___cpp2rust_tree_node_std_pair_const_int__int__>(offset_of_field!(
                std___cpp2rust_tree_node_std_pair_const_int__int__,
                __base
            ))
        })
    }
}
pub fn __cpp2rust_tree_next_94(
    mut link: Ptr<std___cpp2rust_tree_link>,
) -> Ptr<std___cpp2rust_tree_link> {
    if !((link.with(|__s| __s.right.clone())).is_null()) {
        link = link.with(|__s| __s.right.clone());
        'loop_: while !((link.with(|__s| __s.left.clone())).is_null()) {
            link = link.with(|__s| __s.left.clone());
        }
        return (link).clone();
    }
    let mut parent: Ptr<std___cpp2rust_tree_link> = link.with(|__s| __s.parent.clone());
    'loop_: while ({ (link).clone() } == { parent.with(|__s| __s.right.clone()) }) {
        link = (parent).clone();
        parent = parent.with(|__s| __s.parent.clone());
    }
    return if ({ link.with(|__s| __s.right.clone()) } != { (parent).clone() }) {
        (parent).clone()
    } else {
        (link).clone()
    };
}
pub fn __cpp2rust_tree_previous_95(
    mut link: Ptr<std___cpp2rust_tree_link>,
) -> Ptr<std___cpp2rust_tree_link> {
    if (link.with(|__s| __s.red))
        && (((link.with(|__s| __s.parent.clone())).is_null())
            || ({
                link.with(|__s| __s.parent.clone())
                    .with(|__s| __s.parent.clone())
            } == { (link).clone() }))
    {
        return link.with(|__s| __s.right.clone());
    }
    if !((link.with(|__s| __s.left.clone())).is_null()) {
        link = link.with(|__s| __s.left.clone());
        'loop_: while !((link.with(|__s| __s.right.clone())).is_null()) {
            link = link.with(|__s| __s.right.clone());
        }
        return (link).clone();
    }
    let mut parent: Ptr<std___cpp2rust_tree_link> = link.with(|__s| __s.parent.clone());
    'loop_: while ({ (link).clone() } == { parent.with(|__s| __s.left.clone()) }) {
        link = (parent).clone();
        parent = parent.with(|__s| __s.parent.clone());
    }
    return (parent).clone();
}
pub fn __cpp2rust_tree_replace_96(
    mut header: Ptr<std___cpp2rust_tree_link>,
    mut from: Ptr<std___cpp2rust_tree_link>,
    mut to: Ptr<std___cpp2rust_tree_link>,
) {
    let mut parent: Ptr<std___cpp2rust_tree_link> = from.with(|__s| __s.parent.clone());
    if ({ (parent).clone() } == { (header).clone() }) {
        field!(header, parent).write((to).clone());
    } else if ({ (from).clone() } == { parent.with(|__s| __s.left.clone()) }) {
        field!(parent, left).write((to).clone());
    } else {
        field!(parent, right).write((to).clone());
    }
    if !((to).is_null()) {
        field!(to, parent).write((parent).clone());
    }
}
pub fn __cpp2rust_tree_rotate_left_97(
    mut header: Ptr<std___cpp2rust_tree_link>,
    mut link: Ptr<std___cpp2rust_tree_link>,
) {
    let mut up: Ptr<std___cpp2rust_tree_link> = link.with(|__s| __s.right.clone());
    field!(link, right).write(up.with(|__s| __s.left.clone()));
    if !((up.with(|__s| __s.left.clone())).is_null()) {
        field!(up.with(|__s| __s.left.clone()), parent).write((link).clone());
    }
    ({ __cpp2rust_tree_replace_96((header).clone(), (link).clone(), (up).clone()) });
    field!(up, left).write((link).clone());
    field!(link, parent).write((up).clone());
}
pub fn __cpp2rust_tree_rotate_right_98(
    mut header: Ptr<std___cpp2rust_tree_link>,
    mut link: Ptr<std___cpp2rust_tree_link>,
) {
    let mut up: Ptr<std___cpp2rust_tree_link> = link.with(|__s| __s.left.clone());
    field!(link, left).write(up.with(|__s| __s.right.clone()));
    if !((up.with(|__s| __s.right.clone())).is_null()) {
        field!(up.with(|__s| __s.right.clone()), parent).write((link).clone());
    }
    ({ __cpp2rust_tree_replace_96((header).clone(), (link).clone(), (up).clone()) });
    field!(up, right).write((link).clone());
    field!(link, parent).write((up).clone());
}
pub fn __cpp2rust_tree_insert_99(
    mut header: Ptr<std___cpp2rust_tree_link>,
    mut parent: Ptr<std___cpp2rust_tree_link>,
    mut left: bool,
    mut link: Ptr<std___cpp2rust_tree_link>,
) {
    field!(link, parent).write((parent).clone());
    field!(link, left).write(Ptr::<std___cpp2rust_tree_link>::null());
    field!(link, right).write(Ptr::<std___cpp2rust_tree_link>::null());
    field!(link, red).write(true);
    if ({ (parent).clone() } == { (header).clone() }) {
        field!(header, parent).write((link).clone());
        field!(header, left).write((link).clone());
        field!(header, right).write((link).clone());
    } else if left {
        field!(parent, left).write((link).clone());
        if ({ (parent).clone() } == { header.with(|__s| __s.left.clone()) }) {
            field!(header, left).write((link).clone());
        }
    } else {
        field!(parent, right).write((link).clone());
        if ({ (parent).clone() } == { header.with(|__s| __s.right.clone()) }) {
            field!(header, right).write((link).clone());
        }
    }
    'loop_: while ({ (link).clone() } != { header.with(|__s| __s.parent.clone()) })
        && (link.with(|__s| __s.parent.clone()).with(|__s| __s.red))
    {
        parent = link.with(|__s| __s.parent.clone());
        let mut grandparent: Ptr<std___cpp2rust_tree_link> = parent.with(|__s| __s.parent.clone());
        let mut parent_left: bool =
            ({ (parent).clone() } == { grandparent.with(|__s| __s.left.clone()) });
        let mut uncle: Ptr<std___cpp2rust_tree_link> = if parent_left {
            grandparent.with(|__s| __s.right.clone())
        } else {
            grandparent.with(|__s| __s.left.clone())
        };
        if (!((uncle).is_null())) && (uncle.with(|__s| __s.red)) {
            field!(parent, red).write(false);
            field!(uncle, red).write(false);
            field!(grandparent, red).write(true);
            link = (grandparent).clone();
            continue 'loop_;
        }
        if parent_left {
            if ({ (link).clone() } == { parent.with(|__s| __s.right.clone()) }) {
                ({ __cpp2rust_tree_rotate_left_97((header).clone(), (parent).clone()) });
                link = (parent).clone();
                parent = link.with(|__s| __s.parent.clone());
            }
            field!(parent, red).write(false);
            field!(grandparent, red).write(true);
            ({ __cpp2rust_tree_rotate_right_98((header).clone(), (grandparent).clone()) });
        } else {
            if ({ (link).clone() } == { parent.with(|__s| __s.left.clone()) }) {
                ({ __cpp2rust_tree_rotate_right_98((header).clone(), (parent).clone()) });
                link = (parent).clone();
                parent = link.with(|__s| __s.parent.clone());
            }
            field!(parent, red).write(false);
            field!(grandparent, red).write(true);
            ({ __cpp2rust_tree_rotate_left_97((header).clone(), (grandparent).clone()) });
        }
    }
    field!(header.with(|__s| __s.parent.clone()), red).write(false);
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ {
    #[offset(0)]
    #[byte_size(8)]
    pub __link_: Ptr<std___cpp2rust_tree_link>,
}
impl std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn constructor_2(this: Ptr<Self>, mut link: Ptr<std___cpp2rust_tree_link>) {
        field!(this, __link_).write((link).clone());
    }
    pub fn operator_deref(this: LvalueRef<Const<Self>>) -> LvalueRef<(Value<i32>, Value<i32>)> {
        let this = this.const_cast();
        return LvalueRef::bind(field_ptr!(
            (this.with(|__s| __s.__link_.clone())).map_non_null(|__p| {
                __p.derived_ptr::<std___cpp2rust_tree_node_std_pair_const_int__int__>(
                    offset_of_field!(std___cpp2rust_tree_node_std_pair_const_int__int__, __base),
                )
            }),
            value
        ));
    }
    pub fn operator_inc_6(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std___cpp2rust_tree_iterator_std_pair_const_int__int___false_> {
        let this = this.as_pointer();
        let __rhs = ({ __cpp2rust_tree_next_94(this.with(|__s| __s.__link_.clone())) });
        field!(this, __link_).write(__rhs);
        return LvalueRef::bind((this).clone());
    }
    pub fn operator_post_inc_7(
        this: LvalueRef<Self>,
        mut _a0: i32,
    ) -> std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ {
        let this = this.as_pointer();
        let mut old: std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ =
            (*this.upgrade().deref()).clone();
        let __rhs = ({ __cpp2rust_tree_next_94(this.with(|__s| __s.__link_.clone())) });
        field!(this, __link_).write(__rhs);
        return old;
    }
}
impl IteratorTraits for std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ {
    type DifferenceType = isize;
    type ValueType = (Value<i32>, Value<i32>);
    type Pointer = Ptr<(Value<i32>, Value<i32>)>;
    type Reference = LvalueRef<(Value<i32>, Value<i32>)>;
    type IteratorCategory = BidirectionalIteratorTag;
}
impl Default for std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ {
    fn default() -> Self {
        {
            std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ {
                __link_: Ptr::<std___cpp2rust_tree_link>::null(),
            }
        }
    }
}
impl std___cpp2rust_tree_iterator_std_pair_const_int__int___true_ {
    pub fn constructor_3_1(
        this: Ptr<Self>,
        other: LvalueRef<Const<std___cpp2rust_tree_iterator_std_pair_const_int__int___false_>>,
    ) {
        let other = other.const_cast();
        field!(this, __link_).write(other.with(|__s| __s.__link_.clone()));
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std___cpp2rust_tree_iterator_std_pair_const_int__int___true_ {
    #[offset(0)]
    #[byte_size(8)]
    pub __link_: Ptr<std___cpp2rust_tree_link>,
}
impl std___cpp2rust_tree_iterator_std_pair_const_int__int___true_ {}
impl IteratorTraits for std___cpp2rust_tree_iterator_std_pair_const_int__int___true_ {
    type DifferenceType = isize;
    type ValueType = (Value<i32>, Value<i32>);
    type Pointer = Ptr<(Value<i32>, Value<i32>)>;
    type Reference = LvalueRef<Const<(Value<i32>, Value<i32>)>>;
    type IteratorCategory = BidirectionalIteratorTag;
}
pub fn operator_eq_83(
    a: LvalueRef<Const<std___cpp2rust_tree_iterator_std_pair_const_int__int___false_>>,
    b: LvalueRef<Const<std___cpp2rust_tree_iterator_std_pair_const_int__int___false_>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return ({ a.with(|__s| __s.__link_.clone()) } == { b.with(|__s| __s.__link_.clone()) });
}
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord)]
#[byte_size(24)]
pub struct std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_
{
    #[offset(0)]
    #[byte_size(8)]
    header_: Ptr<std___cpp2rust_tree_link>,
    #[offset(8)]
    size_: usize,
    #[offset(16)]
    #[byte_size(1)]
    compare_: std_less_int_,
    #[offset(17)]
    #[byte_size(1)]
    allocator_: CxxAllocator<(Value<i32>, Value<i32>)>,
}
impl std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_ { pub  fn constructor_7(this: Ptr<Self>, values: ParameterObject<CxxInitializerList<(Value<i32>, Value<i32>)> >, ) { let values = values.as_pointer(); field!(this, header_).write(Ptr::alloc( <std___cpp2rust_tree_link >::default() ) ); field!(this, size_).write(0_usize ); field!(this, compare_).write(<std_less_int_ >::default() ); field!(this, allocator_).write(CxxAllocator::zero_init() ); let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, allocator_)));
 } }); ( { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::__reset ( LvalueRef::bind(this.clone()) , ) } ) ;
( { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::insert_42_const_struct_std_pair_const_int__int__ptr_0 ( LvalueRef::bind(this.clone()) , ({ ((*values.upgrade().deref()) ).begin() }) , ({ ((*values.upgrade().deref()) ).end() }) , ) } ) ;
} pub  fn constructor_10(this: Ptr<Self>, other: LvalueRef<Const<std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_ >>, ) { let other = other.const_cast(); field!(this, header_).write(Ptr::alloc( <std___cpp2rust_tree_link >::default() ) ); field!(this, size_).write(0_usize ); field!(this, compare_).write(other.with(|__s| __s . compare_ ) ); ( { __cpp2rust_copied_15 ( field_ptr!(this, allocator_) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) } ) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, allocator_)));
 } }); ( { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::__reset ( LvalueRef::bind(this.clone()) , ) } ) ;
( { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::__copy_from ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) } ) ;
} pub  fn constructor_12(this: Ptr<Self>, other: RvalueRef<std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_ >, ) { let other = other.as_pointer(); field!(this, header_).write(other.with(|__s| __s . header_ .clone()) ); field!(this, size_).write(other.with(|__s| __s . size_ ) ); field!(this, compare_).write(other.with(|__s| __s . compare_ ) ); field!(this, allocator_).write(Default::default() ); let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, allocator_)));
 } }); let __rhs = Ptr::alloc( <std___cpp2rust_tree_link >::default() ) ;
field!(other, header_) .write( __rhs ) ;
( { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::__reset ( LvalueRef::bind((other ).clone()) , ) } ) ;
} pub fn begin_18 ( this: LvalueRef<Self> , ) -> std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ { let this = this.as_pointer(); return { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_int__int___false_::constructor_2(__v.as_pointer(), this .with(|__s| __s . header_ .clone()) .with(|__s| __s . left .clone()) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} pub fn end_21 ( this: LvalueRef<Self> , ) -> std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ { let this = this.as_pointer(); return { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_int__int___false_::constructor_2(__v.as_pointer(), this .with(|__s| __s . header_ .clone()) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} pub fn clear ( this: LvalueRef<Self> , ) { let _noexcept = ::libcc2rs::NoExcept::new(); let this = this.as_pointer(); ( { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::__destroy ( LvalueRef::bind(this.clone()) , this .with(|__s| __s . header_ .clone()) .with(|__s| __s . parent .clone()) , ) } ) ;
( { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::__reset ( LvalueRef::bind(this.clone()) , ) } ) ;
} pub fn lower_bound_58 ( this: LvalueRef<Self> , key: LvalueRef<Const<i32 >>, ) -> std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ { let this = this.as_pointer(); let key = key.const_cast(); return { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_int__int___false_::constructor_2(__v.as_pointer(), ( { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::__lower_bound_79_int ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (key ).clone() ) , ) } ) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} fn __delete ( this: LvalueRef<Const<Self>> , mut node : Ptr< std___cpp2rust_tree_node_std_pair_const_int__int__ > , ) { let this = this.const_cast(); ( { __cpp2rust_delete_10 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , (node ).clone() , ) } ) ;
} fn __take ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_ >, ) { let this = this.as_pointer(); let other = other.as_pointer(); if ( { __cpp2rust_same_allocator_18 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) } ) { swap((field_ptr!(this , header_) ).bind_lvalue(), (field_ptr!(other , header_) ).bind_lvalue()) ;
swap(((field_ptr!(this , size_) ).reinterpret_cast::<u64 >()).bind_lvalue(), ((field_ptr!(other , size_) ).reinterpret_cast::<u64 >()).bind_lvalue()) ;
;
return ;
;
} { let position : Value<std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ > = Rc::new(RefCell::new(( { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::begin_18 ( LvalueRef::bind((other ).clone()) , ) } ) )) ;
;
;
'loop_: while { temporary!(__tmp_117: Value<std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));! ( ( { temporary!(__tmp_117 = Rc::new(RefCell::new(( { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::end_21 ( LvalueRef::bind((other ).clone()) , ) } ) ))); operator_eq_83 ( LvalueRef ::bind ( position .as_pointer() ) , LvalueRef ::bind ( __tmp_117.as_pointer() ) , ) } ) ) } { 'for_body: { { temporary!(__tmp_118: Value<std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));( { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::__insert_hint ( LvalueRef::bind(this.clone()) , { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_int__int___true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_int__int___true_::constructor_3_1(__v.as_pointer(), LvalueRef::bind(temporary!(__tmp_118 = Rc::new(RefCell::new(( { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::end_21 ( LvalueRef::bind(this.clone()) , ) } ) ))) )) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } , ( { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::__new_75_struct_std_pair_const_int__int_ ( LvalueRef::bind(this.clone()) , RvalueRef ::bind ( (( { std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ :: operator_deref ( LvalueRef::bind(position .as_pointer() ) , ) } ) ).as_pointer() ) , ) } ) , ) } ) } ;
} std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ :: operator_inc_6 ( LvalueRef::bind(position .as_pointer() ) , ) ;
} } ( { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::clear ( LvalueRef::bind((other ).clone()) , ) } ) ;
} fn __key ( mut link : Ptr< std___cpp2rust_tree_link > , ) -> LvalueRef<Const<i32 >> { return LvalueRef ::bind ( (( { std___cpp2rust_key_of_map_int__int_::key ( LvalueRef ::bind ( field_ptr!((link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tree_node_std_pair_const_int__int__>(offset_of_field!(std___cpp2rust_tree_node_std_pair_const_int__int__, __base))) , value) ) , ) } ) ).const_cast() ) ;
} fn __unique_parent ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<i32 >>, ) -> Ptr< std___cpp2rust_tree_link > { let this = this.const_cast(); let key = key.const_cast(); let mut parent : Ptr< std___cpp2rust_tree_link > = this .with(|__s| __s . header_ .clone()) ;
;
;
let mut link : Ptr< std___cpp2rust_tree_link > = this .with(|__s| __s . header_ .clone()) .with(|__s| __s . parent .clone()) ;
;
;
let mut left : bool = true ;
;
;
'loop_: while ! ( ( link ).is_null() ) { parent = (link ).clone() ;
left = ( { std_less_int_ :: operator_call ( LvalueRef::bind(field_ptr!(this , compare_) ) , LvalueRef ::bind ( (key ).clone() ) , LvalueRef ::bind ( (( { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::__key ( (link ).clone() , ) } ) ).const_cast() ) , ) } ) ;
link = if left { link .with(|__s| __s . left .clone()) } else { link .with(|__s| __s . right .clone()) } ;
} let mut previous : Ptr< std___cpp2rust_tree_link > = (parent ).clone() ;
;
;
if left { if ({ (parent ).clone() } == { this .with(|__s| __s . header_ .clone()) .with(|__s| __s . left .clone())  }) { return (parent ).clone() ;
} previous = ( { __cpp2rust_tree_previous_95 ( (parent ).clone() , ) } ) ;
} return if ( { std_less_int_ :: operator_call ( LvalueRef::bind(field_ptr!(this , compare_) ) , LvalueRef ::bind ( (( { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::__key ( previous , ) } ) ).const_cast() ) , LvalueRef ::bind ( (key ).clone() ) , ) } ) { parent } else { Ptr::<std___cpp2rust_tree_link>::null() } ;
} fn __attach ( this: LvalueRef<Self> , mut parent : Ptr< std___cpp2rust_tree_link > , mut node : Ptr< std___cpp2rust_tree_node_std_pair_const_int__int__ > , ) -> std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ { let this = this.as_pointer(); let mut left : bool = ( ({ (parent ).clone() } == { this .with(|__s| __s . header_ .clone())  }) ) || ( ( { std_less_int_ :: operator_call ( LvalueRef::bind(field_ptr!(this , compare_) ) , LvalueRef ::bind ( (( { std___cpp2rust_key_of_map_int__int_::key ( LvalueRef ::bind ( field_ptr!(node , value) ) , ) } ) ).const_cast() ) , LvalueRef ::bind ( (( { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::__key ( (parent ).clone() , ) } ) ).const_cast() ) , ) } ) ) ;
;
;
( { __cpp2rust_tree_insert_99 ( this .with(|__s| __s . header_ .clone()) , (parent ).clone() , left , (node ).map_non_null(|__p| field_ptr!(__p, __base)) , ) } ) ;
field!(this , size_) .with_mut(|__v| { __v. prefix_inc (); }) ;
return { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_int__int___false_::constructor_2(__v.as_pointer(), (node ).map_non_null(|__p| field_ptr!(__p, __base)) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} fn __insert_node ( this: LvalueRef<Self> , __return: Ptr< (Value<std___cpp2rust_tree_iterator_std_pair_const_int__int___false_>, Value<bool>) > , mut node : Ptr< std___cpp2rust_tree_node_std_pair_const_int__int__ > , ) { let this = this.as_pointer(); { let mut parent : Ptr< std___cpp2rust_tree_link > = ( { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::__unique_parent ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (( { std___cpp2rust_key_of_map_int__int_::key ( LvalueRef ::bind ( field_ptr!(node , value) ) , ) } ) ).const_cast() ) , ) } ) ;
;
;
if ( parent ).is_null() { let mut position : std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ = ( { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::lower_bound_58 ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (( { std___cpp2rust_key_of_map_int__int_::key ( LvalueRef ::bind ( field_ptr!(node , value) ) , ) } ) ).const_cast() ) , ) } ) ;
;
;
( { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::__delete ( LvalueRef::bind(this.clone()) , (node ).clone() , ) } ) ;
__return .write ( (Rc::new(RefCell::new(((position ).clone()))), Rc::new(RefCell::new((false )))) ) ;
return ;
;
} __return .write ( (Rc::new(RefCell::new((( { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::__attach ( LvalueRef::bind(this.clone()) , (parent ).clone() , (node ).clone() , ) } ) ))), Rc::new(RefCell::new((true )))) ) ;
return ;
;
} panic!("ub: non-void function does not return a value") } fn __insert_hint ( this: LvalueRef<Self> , mut hint : std___cpp2rust_tree_iterator_std_pair_const_int__int___true_ , mut node : Ptr< std___cpp2rust_tree_node_std_pair_const_int__int__ > , ) -> std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ { let this = this.as_pointer(); { return { temporary!(__tmp_119: Value<(Value<std___cpp2rust_tree_iterator_std_pair_const_int__int___false_>, Value<bool>) > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));((*((*temporary!(__tmp_119, ( { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::__insert_node ( LvalueRef::bind(this.clone()) , __tmp_119.as_pointer() , node , ) } ) ) .upgrade().deref()) ).0.borrow()) ).clone() } ;
} panic!("ub: non-void function does not return a value") } fn __reset ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); field!(this .with(|__s| __s . header_ .clone()) , parent) .write( Ptr::<std___cpp2rust_tree_link>::null() ) ;
field!(this .with(|__s| __s . header_ .clone()) , left) .write( this .with(|__s| __s . header_ .clone()) ) ;
field!(this .with(|__s| __s . header_ .clone()) , right) .write( this .with(|__s| __s . header_ .clone()) ) ;
field!(this , size_) .write( 0_usize ) ;
} fn __destroy ( this: LvalueRef<Self> , mut link : Ptr< std___cpp2rust_tree_link > , ) { let this = this.as_pointer(); 'loop_: while ! ( ( link ).is_null() ) { ( { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::__destroy ( LvalueRef::bind(this.clone()) , link .with(|__s| __s . right .clone()) , ) } ) ;
let mut left : Ptr< std___cpp2rust_tree_link > = link .with(|__s| __s . left .clone()) ;
;
;
( { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::__delete ( LvalueRef::bind(this.clone()) , (link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tree_node_std_pair_const_int__int__>(offset_of_field!(std___cpp2rust_tree_node_std_pair_const_int__int__, __base))) , ) } ) ;
link = (left ).clone() ;
} } fn __copy ( this: LvalueRef<Self> , mut from : Ptr< std___cpp2rust_tree_link > , mut parent : Ptr< std___cpp2rust_tree_link > , ) -> Ptr< std___cpp2rust_tree_link > { let this = this.as_pointer(); let mut top : Ptr< std___cpp2rust_tree_link > = Ptr::<std___cpp2rust_tree_link>::null() ;
;
;
'loop_: while ! ( ( from ).is_null() ) { let mut link : Ptr< std___cpp2rust_tree_link > = (( { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::__new_75_const_struct_std_pair_const_int__int__ref ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( field_ptr!((from ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tree_node_std_pair_const_int__int__>(offset_of_field!(std___cpp2rust_tree_node_std_pair_const_int__int__, __base))) , value) ) , ) } ) ).map_non_null(|__p| field_ptr!(__p, __base)) ;
;
;
field!(link , red) .write( from .with(|__s| __s . red ) ) ;
field!(link , parent) .write( (parent ).clone() ) ;
if ( top ).is_null() { top = (link ).clone() ;
} else { field!(parent , left) .write( (link ).clone() ) ;
} let __rhs = ( { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::__copy ( LvalueRef::bind(this.clone()) , from .with(|__s| __s . right .clone()) , (link ).clone() , ) } ) ;
field!(link , right) .write( __rhs ) ;
parent = (link ).clone() ;
from = from .with(|__s| __s . left .clone()) ;
} return (top ).clone() ;
} fn __copy_from ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_ >>, ) { let this = this.as_pointer(); let other = other.const_cast(); if ( other.with(|__s| __s . size_ ) == 0_usize ) { ;
return ;
;
} let __rhs = ( { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::__copy ( LvalueRef::bind(this.clone()) , other.with(|__s| __s . header_ .clone()) .with(|__s| __s . parent .clone()) , this .with(|__s| __s . header_ .clone()) , ) } ) ;
field!(this .with(|__s| __s . header_ .clone()) , parent) .write( __rhs ) ;
field!(this .with(|__s| __s . header_ .clone()) , left) .write( this .with(|__s| __s . header_ .clone()) .with(|__s| __s . parent .clone()) ) ;
'loop_: while ! ( ( this .with(|__s| __s . header_ .clone()) .with(|__s| __s . left .clone()) .with(|__s| __s . left .clone()) ).is_null() ) { field!(this .with(|__s| __s . header_ .clone()) , left) .write( this .with(|__s| __s . header_ .clone()) .with(|__s| __s . left .clone()) .with(|__s| __s . left .clone()) ) ;
} field!(this .with(|__s| __s . header_ .clone()) , right) .write( this .with(|__s| __s . header_ .clone()) .with(|__s| __s . parent .clone()) ) ;
'loop_: while ! ( ( this .with(|__s| __s . header_ .clone()) .with(|__s| __s . right .clone()) .with(|__s| __s . right .clone()) ).is_null() ) { field!(this .with(|__s| __s . header_ .clone()) , right) .write( this .with(|__s| __s . header_ .clone()) .with(|__s| __s . right .clone()) .with(|__s| __s . right .clone()) ) ;
} field!(this , size_) .write( other.with(|__s| __s . size_ ) ) ;
} pub fn insert_42_const_struct_std_pair_const_int__int__ptr_0 ( this: LvalueRef<Self> , mut first : Ptr< (Value<i32>, Value<i32>) > , mut last : Ptr< (Value<i32>, Value<i32>) > , ) { let this = this.as_pointer(); 'loop_: while ({ (first ).clone() } != { (last ).clone() }) { { temporary!(__tmp_120: Value<std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));( { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::__insert_hint ( LvalueRef::bind(this.clone()) , { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_int__int___true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_int__int___true_::constructor_3_1(__v.as_pointer(), LvalueRef::bind(temporary!(__tmp_120 = Rc::new(RefCell::new(( { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::end_21 ( LvalueRef::bind(this.clone()) , ) } ) ))) )) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } , ( { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::__new_75_const_struct_std_pair_const_int__int__ref ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (first ).clone() ) , ) } ) , ) } ) } ;
first . prefix_inc () ;
} } fn __new_75_const_struct_std_pair_const_int__int__ref ( this: LvalueRef<Const<Self>> , args: LvalueRef<Const<(Value<i32>, Value<i32>) >>, ) -> Ptr< std___cpp2rust_tree_node_std_pair_const_int__int__ > { let this = this.const_cast(); let args = args.const_cast(); return ( { __cpp2rust_new_node_0 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( (args ).clone() ) , ) } ) ;
} fn __new_75_struct_std_pair_const_int__int_ ( this: LvalueRef<Const<Self>> , args: RvalueRef<(Value<i32>, Value<i32>) >, ) -> Ptr< std___cpp2rust_tree_node_std_pair_const_int__int__ > { let this = this.const_cast(); let args = args.as_pointer(); return ( { __cpp2rust_new_node_5 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , RvalueRef ::bind ( (args ).clone() ) , ) } ) ;
} fn __lower_bound_79_int ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<i32 >>, ) -> Ptr< std___cpp2rust_tree_link > { let this = this.const_cast(); let key = key.const_cast(); let mut bound : Ptr< std___cpp2rust_tree_link > = this .with(|__s| __s . header_ .clone()) ;
;
;
let mut link : Ptr< std___cpp2rust_tree_link > = this .with(|__s| __s . header_ .clone()) .with(|__s| __s . parent .clone()) ;
;
;
'loop_: while ! ( ( link ).is_null() ) { if ! ( ( { std_less_int_ :: operator_call ( LvalueRef::bind(field_ptr!(this , compare_) ) , LvalueRef ::bind ( (( { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::__key ( (link ).clone() , ) } ) ).const_cast() ) , LvalueRef ::bind ( (key ).clone() ) , ) } ) ) { bound = (link ).clone() ;
link = link .with(|__s| __s . left .clone()) ;
} else { link = link .with(|__s| __s . right .clone()) ;
} } return (bound ).clone() ;
} }
impl Destructible for std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_ { fn destroy ( this: LvalueRef<Self> , ) { let _noexcept = ::libcc2rs::NoExcept::new(); let this = this.as_pointer(); ( { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::__destroy ( LvalueRef::bind(this.clone()) , this .with(|__s| __s . header_ .clone()) .with(|__s| __s . parent .clone()) , ) } ) ;
this .with(|__s| __s . header_ .clone()) .delete() ;
Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, allocator_)));
} }
impl CopyAssignable for std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_ { fn copy_assign ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_ >>, ) -> LvalueRef<std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_ > { let this = this.as_pointer(); let other = other.const_cast(); if ( this != ( other ) ) { ( { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::clear ( LvalueRef::bind(this.clone()) , ) } ) ;
field!(this , compare_) .write( other.with(|__s| __s . compare_ ) ) ;
( { __cpp2rust_copy_allocator_29 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) } ) ;
( { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::__copy_from ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) } ) ;
} return LvalueRef ::bind ( (this ).clone() ) ;
} }
impl MoveAssignable for std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_ { fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_ >, ) -> LvalueRef<std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_ > { let this = this.as_pointer(); let other = other.as_pointer(); if ( this != ( other ) ) { ( { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::clear ( LvalueRef::bind(this.clone()) , ) } ) ;
if ( { __cpp2rust_takes_memory_21 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) } ) { ( { __cpp2rust_move_allocator_24 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) } ) ;
swap((field_ptr!(this , header_) ).bind_lvalue(), (field_ptr!(other , header_) ).bind_lvalue()) ;
swap(((field_ptr!(this , size_) ).reinterpret_cast::<u64 >()).bind_lvalue(), ((field_ptr!(other , size_) ).reinterpret_cast::<u64 >()).bind_lvalue()) ;
} else { ( { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::__take ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) } ) ;
} field!(this , compare_) .write( other.with(|__s| __s . compare_ ) ) ;
} return LvalueRef ::bind ( (this ).clone() ) ;
} }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(1)]
pub struct std_map_int__int__value_compare {
    #[offset(0)]
    #[byte_size(1)]
    compare_: std_less_int_,
}
impl std_map_int__int__value_compare {}
#[derive(TypeTraits)]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(24)]
pub struct std_map_int__int__std_less_int___std_allocator_std_pair_const_int__int___ { #[offset(0)] #[byte_size(24)] pub __base : std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_ , }
impl Upcast<std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_> for std_map_int__int__std_less_int___std_allocator_std_pair_const_int__int___ {  fn upcast(__p: Ptr< std_map_int__int__std_less_int___std_allocator_std_pair_const_int__int___ > ) -> Ptr< std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_ >  { (__p).map_non_null(|__p| field_ptr!(__p, __base)) } }
impl Downcast<std_map_int__int__std_less_int___std_allocator_std_pair_const_int__int___> for std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_ {  fn downcast(__p: Ptr< std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_ > ) -> Ptr< std_map_int__int__std_less_int___std_allocator_std_pair_const_int__int___ >  { (__p).map_non_null(|__p| __p.derived_ptr::<std_map_int__int__std_less_int___std_allocator_std_pair_const_int__int___>(offset_of_field!(std_map_int__int__std_less_int___std_allocator_std_pair_const_int__int___, __base))) } }
impl std_map_int__int__std_less_int___std_allocator_std_pair_const_int__int___ {
    pub fn constructor_3(
        this: Ptr<Self>,
        _a0: LvalueRef<
            Const<std_map_int__int__std_less_int___std_allocator_std_pair_const_int__int___>,
        >,
    ) {
        let _a0 = _a0.const_cast();
        std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::constructor_10(field_ptr!(this, __base), LvalueRef::bind(field_ptr!(_a0 , __base) )) ;
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
    }
    pub fn constructor_4(
        this: Ptr<Self>,
        _a0: RvalueRef<std_map_int__int__std_less_int___std_allocator_std_pair_const_int__int___>,
    ) {
        let _a0 = _a0.as_pointer();
        std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::constructor_12(field_ptr!(this, __base), RvalueRef::bind(field_ptr!(_a0 , __base) )) ;
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
    }
    pub fn constructor_11(
        this: Ptr<Self>,
        __a0: ParameterObject<CxxInitializerList<(Value<i32>, Value<i32>)>>,
    ) {
        let __a0 = __a0.as_pointer();
        {
            temporary!(__tmp_121: Value<CxxInitializerList<(Value<i32>, Value<i32>)> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::constructor_7(field_ptr!(this, __base), ParameterObject::bind(temporary!(__tmp_121 = Rc::new(RefCell::new(((*__a0.upgrade().deref()) ).clone() )))) )
        };
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
    }
}
pub fn show_100(
    m: LvalueRef<Const<std_flat_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int__std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______std_vector_int__std_allocator_int___ >>,
) {
    let m = m.const_cast();
    {
        let __begin0 : Value<std___cpp2rust_flat_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____const_int____gnu_cxx___normal_iterator_const_std_basic_string_char__std_char_traits_char___std_allocator_char___ptr__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_________gnu_cxx___normal_iterator_const_int_ptr__std_vector_int__std_allocator_int____ > = Rc::new(RefCell::new(( { std___cpp2rust_flat_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int__std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______std_vector_int__std_allocator_int____true_::begin_16 ( LvalueRef::bind(field_ptr!(m , __base) ) , ) } ) )) ;
        let __end0 : Value<std___cpp2rust_flat_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____const_int____gnu_cxx___normal_iterator_const_std_basic_string_char__std_char_traits_char___std_allocator_char___ptr__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_________gnu_cxx___normal_iterator_const_int_ptr__std_vector_int__std_allocator_int____ > = Rc::new(RefCell::new(( { std___cpp2rust_flat_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int__std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______std_vector_int__std_allocator_int____true_::end_17 ( LvalueRef::bind(field_ptr!(m , __base) ) , ) } ) )) ;
        'loop_: while !({
            operator_eq_77(
                LvalueRef::bind(__begin0.as_pointer()),
                LvalueRef::bind(__end0.as_pointer()),
            )
        }) {
            'for_body: {
                object!(
                    __decomp_101,
                    (
                        (
                            Value<LvalueRef<Const<Vec<i8>>>>,
                            Value<LvalueRef<Const<i32>>>
                        )
                    ),
                    |__decomp_101| {
                        std___cpp2rust_flat_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____const_int____gnu_cxx___normal_iterator_const_std_basic_string_char__std_char_traits_char___std_allocator_char___ptr__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_________gnu_cxx___normal_iterator_const_int_ptr__std_vector_int__std_allocator_int____ :: operator_deref ( LvalueRef::bind(__begin0 .as_pointer() ) , __decomp_101.clone() , )
                    }
                );
                let k: Ptr<Vec<i8>> = ({ (*__decomp_101.borrow()).get_value::<0>().as_pointer() })
                    .with(|__r| __r.const_cast());
                let v: Ptr<i32> = ({ (*__decomp_101.borrow()).get_value::<1>().as_pointer() })
                    .with(|__r| __r.const_cast());
                {
                    {
                        {
                            {
                                libcc2rs::cout().with_mut(|__v: &mut Stream| {
                                    __v.put_str(&string_bytes((&(*k.upgrade().deref()))))
                                });
                            };
                            {
                                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(('=' as i8)));
                            }
                        };
                        {
                            let mut __tmp_122 = { (v.read()) };
                            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put((__tmp_122)));
                        }
                    };
                    {
                        libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put((' ' as i8)));
                    }
                };
            }
            std___cpp2rust_flat_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____const_int____gnu_cxx___normal_iterator_const_std_basic_string_char__std_char_traits_char___std_allocator_char___ptr__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_________gnu_cxx___normal_iterator_const_int_ptr__std_vector_int__std_allocator_int____ :: operator_inc_7 ( LvalueRef::bind(__begin0 .as_pointer() ) , ) ;
        }
    }
    {
        match (
            {
                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(('|' as i8)));
                libcc2rs::cout()
            },
            {
                (({
                    std___cpp2rust_flat_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int__std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______std_vector_int__std_allocator_int____true_::size ( LvalueRef::bind(field_ptr!(m , __base) ) , )
                }) as u64)
            },
        ) {
            (__tmp_123, mut __tmp_124) => {
                __tmp_123.with_mut(|__v: &mut Stream| __v.put((__tmp_124)));
            }
        };
        {
            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(('\n' as i8)));
        }
    };
}
pub fn show_102(
    m: LvalueRef<Const<std_flat_multimap_int__char__std_greater_int___std_vector_int__std_allocator_int____std_vector_char__std_allocator_char___ >>,
) {
    let m = m.const_cast();
    {
        let __begin0 : Value<std___cpp2rust_flat_iterator_int__const_char____gnu_cxx___normal_iterator_const_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_const_char_ptr__std_vector_char__std_allocator_char____ > = Rc::new(RefCell::new(( { std___cpp2rust_flat_map_int__char__std_greater_int___std_vector_int__std_allocator_int____std_vector_char__std_allocator_char____false_::begin_16 ( LvalueRef::bind(field_ptr!(m , __base) ) , ) } ) )) ;
        let __end0 : Value<std___cpp2rust_flat_iterator_int__const_char____gnu_cxx___normal_iterator_const_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_const_char_ptr__std_vector_char__std_allocator_char____ > = Rc::new(RefCell::new(( { std___cpp2rust_flat_map_int__char__std_greater_int___std_vector_int__std_allocator_int____std_vector_char__std_allocator_char____false_::end_17 ( LvalueRef::bind(field_ptr!(m , __base) ) , ) } ) )) ;
        'loop_: while !({
            operator_eq_80(
                LvalueRef::bind(__begin0.as_pointer()),
                LvalueRef::bind(__end0.as_pointer()),
            )
        }) {
            'for_body: {
                object!(
                    __decomp_103,
                    ((Value<LvalueRef<Const<i32>>>, Value<LvalueRef<Const<i8>>>)),
                    |__decomp_103| {
                        std___cpp2rust_flat_iterator_int__const_char____gnu_cxx___normal_iterator_const_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_const_char_ptr__std_vector_char__std_allocator_char____ :: operator_deref ( LvalueRef::bind(__begin0 .as_pointer() ) , __decomp_103.clone() , )
                    }
                );
                let k: Ptr<i32> = ({ (*__decomp_103.borrow()).get_value::<0>().as_pointer() })
                    .with(|__r| __r.const_cast());
                let v: Ptr<i8> = ({ (*__decomp_103.borrow()).get_value::<1>().as_pointer() })
                    .with(|__r| __r.const_cast());
                {
                    {
                        {
                            {
                                let mut __tmp_125 = { (k.read()) };
                                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put((__tmp_125)));
                            };
                            {
                                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(('=' as i8)));
                            }
                        };
                        {
                            let mut __tmp_126 = { (v.read()) };
                            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put((__tmp_126)));
                        }
                    };
                    {
                        libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put((' ' as i8)));
                    }
                };
            }
            std___cpp2rust_flat_iterator_int__const_char____gnu_cxx___normal_iterator_const_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_const_char_ptr__std_vector_char__std_allocator_char____ :: operator_inc_7 ( LvalueRef::bind(__begin0 .as_pointer() ) , ) ;
        }
    }
    {
        match (
            {
                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(('|' as i8)));
                libcc2rs::cout()
            },
            {
                (({
                    std___cpp2rust_flat_map_int__char__std_greater_int___std_vector_int__std_allocator_int____std_vector_char__std_allocator_char____false_::size ( LvalueRef::bind(field_ptr!(m , __base) ) , )
                }) as u64)
            },
        ) {
            (__tmp_127, mut __tmp_128) => {
                __tmp_127.with_mut(|__v: &mut Stream| __v.put((__tmp_128)));
            }
        };
        {
            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(('\n' as i8)));
        }
    };
}
pub fn show_104(
    m: LvalueRef<Const<std_flat_map_int__int__std_less_int___std_vector_int__std_allocator_int____std_vector_int__std_allocator_int___ >>,
) {
    let m = m.const_cast();
    {
        let __begin0 : Value<std___cpp2rust_flat_iterator_int__const_int____gnu_cxx___normal_iterator_const_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_const_int_ptr__std_vector_int__std_allocator_int____ > = Rc::new(RefCell::new(( { std___cpp2rust_flat_map_int__int__std_less_int___std_vector_int__std_allocator_int____std_vector_int__std_allocator_int____true_::begin_16 ( LvalueRef::bind(field_ptr!(m , __base) ) , ) } ) )) ;
        let __end0 : Value<std___cpp2rust_flat_iterator_int__const_int____gnu_cxx___normal_iterator_const_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_const_int_ptr__std_vector_int__std_allocator_int____ > = Rc::new(RefCell::new(( { std___cpp2rust_flat_map_int__int__std_less_int___std_vector_int__std_allocator_int____std_vector_int__std_allocator_int____true_::end_17 ( LvalueRef::bind(field_ptr!(m , __base) ) , ) } ) )) ;
        'loop_: while !({
            operator_eq_81(
                LvalueRef::bind(__begin0.as_pointer()),
                LvalueRef::bind(__end0.as_pointer()),
            )
        }) {
            'for_body: {
                object!(
                    __decomp_105,
                    ((Value<LvalueRef<Const<i32>>>, Value<LvalueRef<Const<i32>>>)),
                    |__decomp_105| {
                        std___cpp2rust_flat_iterator_int__const_int____gnu_cxx___normal_iterator_const_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_const_int_ptr__std_vector_int__std_allocator_int____ :: operator_deref ( LvalueRef::bind(__begin0 .as_pointer() ) , __decomp_105.clone() , )
                    }
                );
                let k: Ptr<i32> = ({ (*__decomp_105.borrow()).get_value::<0>().as_pointer() })
                    .with(|__r| __r.const_cast());
                let v: Ptr<i32> = ({ (*__decomp_105.borrow()).get_value::<1>().as_pointer() })
                    .with(|__r| __r.const_cast());
                {
                    {
                        {
                            {
                                let mut __tmp_129 = { (k.read()) };
                                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put((__tmp_129)));
                            };
                            {
                                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(('=' as i8)));
                            }
                        };
                        {
                            let mut __tmp_130 = { (v.read()) };
                            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put((__tmp_130)));
                        }
                    };
                    {
                        libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put((' ' as i8)));
                    }
                };
            }
            std___cpp2rust_flat_iterator_int__const_int____gnu_cxx___normal_iterator_const_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_const_int_ptr__std_vector_int__std_allocator_int____ :: operator_inc_7 ( LvalueRef::bind(__begin0 .as_pointer() ) , ) ;
        }
    }
    {
        match (
            {
                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(('|' as i8)));
                libcc2rs::cout()
            },
            {
                (({
                    std___cpp2rust_flat_map_int__int__std_less_int___std_vector_int__std_allocator_int____std_vector_int__std_allocator_int____true_::size ( LvalueRef::bind(field_ptr!(m , __base) ) , )
                }) as u64)
            },
        ) {
            (__tmp_131, mut __tmp_132) => {
                __tmp_131.with_mut(|__v: &mut Stream| __v.put((__tmp_132)));
            }
        };
        {
            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(('\n' as i8)));
        }
    };
}
pub fn show_106(
    m: LvalueRef<Const<std_flat_map_int__std_basic_string_char__std_char_traits_char___std_allocator_char____std_less_int___std_deque_int__std_allocator_int____std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____ >>,
) {
    let m = m.const_cast();
    {
        let __begin0 : Value<std___cpp2rust_flat_iterator_int__const_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_deque_iterator_int__true___std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true__ > = Rc::new(RefCell::new(( { std___cpp2rust_flat_map_int__std_basic_string_char__std_char_traits_char___std_allocator_char____std_less_int___std_deque_int__std_allocator_int____std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______true_::begin_16 ( LvalueRef::bind(field_ptr!(m , __base) ) , ) } ) )) ;
        let __end0 : Value<std___cpp2rust_flat_iterator_int__const_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_deque_iterator_int__true___std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true__ > = Rc::new(RefCell::new(( { std___cpp2rust_flat_map_int__std_basic_string_char__std_char_traits_char___std_allocator_char____std_less_int___std_deque_int__std_allocator_int____std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______true_::end_17 ( LvalueRef::bind(field_ptr!(m , __base) ) , ) } ) )) ;
        'loop_: while !({
            operator_eq_82(
                LvalueRef::bind(__begin0.as_pointer()),
                LvalueRef::bind(__end0.as_pointer()),
            )
        }) {
            'for_body: {
                object!(
                    __decomp_107,
                    (
                        (
                            Value<LvalueRef<Const<i32>>>,
                            Value<LvalueRef<Const<Vec<i8>>>>
                        )
                    ),
                    |__decomp_107| {
                        std___cpp2rust_flat_iterator_int__const_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_deque_iterator_int__true___std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true__ :: operator_deref ( LvalueRef::bind(__begin0 .as_pointer() ) , __decomp_107.clone() , )
                    }
                );
                let k: Ptr<i32> = ({ (*__decomp_107.borrow()).get_value::<0>().as_pointer() })
                    .with(|__r| __r.const_cast());
                let v: Ptr<Vec<i8>> = ({ (*__decomp_107.borrow()).get_value::<1>().as_pointer() })
                    .with(|__r| __r.const_cast());
                {
                    {
                        {
                            {
                                let mut __tmp_133 = { (k.read()) };
                                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put((__tmp_133)));
                            };
                            {
                                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(('=' as i8)));
                            }
                        };
                        {
                            libcc2rs::cout().with_mut(|__v: &mut Stream| {
                                __v.put_str(&string_bytes((&(*v.upgrade().deref()))))
                            });
                        }
                    };
                    {
                        libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put((' ' as i8)));
                    }
                };
            }
            std___cpp2rust_flat_iterator_int__const_std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_deque_iterator_int__true___std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true__ :: operator_inc_7 ( LvalueRef::bind(__begin0 .as_pointer() ) , ) ;
        }
    }
    {
        match (
            {
                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(('|' as i8)));
                libcc2rs::cout()
            },
            {
                (({
                    std___cpp2rust_flat_map_int__std_basic_string_char__std_char_traits_char___std_allocator_char____std_less_int___std_deque_int__std_allocator_int____std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______true_::size ( LvalueRef::bind(field_ptr!(m , __base) ) , )
                }) as u64)
            },
        ) {
            (__tmp_134, mut __tmp_135) => {
                __tmp_134.with_mut(|__v: &mut Stream| __v.put((__tmp_135)));
            }
        };
        {
            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(('\n' as i8)));
        }
    };
}
pub fn list_108(
    s: LvalueRef<Const<std_flat_set_int__std_less_int___std_vector_int__std_allocator_int___>>,
) {
    let s = s.const_cast();
    {
        object!(__begin0, (RandomAccessIterator<i32>), |__begin0| ({
            std___cpp2rust_flat_set_int__std_less_int___std_vector_int__std_allocator_int____true_::begin ( LvalueRef::bind(field_ptr!(s , __base) ) , __begin0.clone() , )
        }));
        object!(__end0, (RandomAccessIterator<i32>), |__end0| ({
            std___cpp2rust_flat_set_int__std_less_int___std_vector_int__std_allocator_int____true_::end ( LvalueRef::bind(field_ptr!(s , __base) ) , __end0.clone() , )
        }));
        'loop_: for _ in Iterator::new(
            (__begin0.as_pointer()).bind_lvalue(),
            (__end0.as_pointer()).bind_lvalue_const(),
        ) {
            let k: Ptr<i32> =
                (Indirection::indirection((__begin0.as_pointer()).bind_lvalue_const()))
                    .const_cast();
            {
                {
                    let mut __tmp_136 = { (k.read()) };
                    libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put((__tmp_136)));
                };
                {
                    libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put((' ' as i8)));
                }
            };
        }
    }
    {
        match (
            {
                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(('|' as i8)));
                libcc2rs::cout()
            },
            {
                (({
                    std___cpp2rust_flat_set_int__std_less_int___std_vector_int__std_allocator_int____true_::size ( LvalueRef::bind(field_ptr!(s , __base) ) , )
                }) as u64)
            },
        ) {
            (__tmp_137, mut __tmp_138) => {
                __tmp_137.with_mut(|__v: &mut Stream| __v.put((__tmp_138)));
            }
        };
        {
            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(('\n' as i8)));
        }
    };
}
pub fn list_109(
    s: LvalueRef<Const<std_flat_multiset_std_basic_string_char__std_char_traits_char___std_allocator_char____std_less_void___std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____ >>,
) {
    let s = s.const_cast();
    {
        object!(__begin0, (RandomAccessIterator<Vec<i8>>), |__begin0| ({
            std___cpp2rust_flat_set_std_basic_string_char__std_char_traits_char___std_allocator_char____std_less_void___std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______false_::begin ( LvalueRef::bind(field_ptr!(s , __base) ) , __begin0.clone() , )
        }));
        object!(__end0, (RandomAccessIterator<Vec<i8>>), |__end0| ({
            std___cpp2rust_flat_set_std_basic_string_char__std_char_traits_char___std_allocator_char____std_less_void___std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______false_::end ( LvalueRef::bind(field_ptr!(s , __base) ) , __end0.clone() , )
        }));
        'loop_: for _ in Iterator::new(
            (__begin0.as_pointer()).bind_lvalue(),
            (__end0.as_pointer()).bind_lvalue_const(),
        ) {
            let k: Ptr<Vec<i8>> =
                (Indirection::indirection((__begin0.as_pointer()).bind_lvalue_const()))
                    .const_cast();
            {
                {
                    libcc2rs::cout().with_mut(|__v: &mut Stream| {
                        __v.put_str(&string_bytes((&(*k.upgrade().deref()))))
                    });
                };
                {
                    libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put((' ' as i8)));
                }
            };
        }
    }
    {
        match (
            {
                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(('|' as i8)));
                libcc2rs::cout()
            },
            {
                (({
                    std___cpp2rust_flat_set_std_basic_string_char__std_char_traits_char___std_allocator_char____std_less_void___std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______false_::size ( LvalueRef::bind(field_ptr!(s , __base) ) , )
                }) as u64)
            },
        ) {
            (__tmp_139, mut __tmp_140) => {
                __tmp_139.with_mut(|__v: &mut Stream| __v.put((__tmp_140)));
            }
        };
        {
            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(('\n' as i8)));
        }
    };
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    object!(m, (std_flat_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int__std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______std_vector_int__std_allocator_int___ ), |m| { temporary!(__tmp_142: Value<Box<[ (Value<Vec<i8>>, Value<i32>) ]> > = Rc::new(RefCell::new((0..4).map(|_| ZeroInitialization::zero_init()).collect())));temporary!(__tmp_141: Value<CxxInitializerList<(Value<Vec<i8>>, Value<i32>)> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));temporary!(__tmp_143: Value<std_less_std_basic_string_char__std_char_traits_char___std_allocator_char___ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));std_flat_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int__std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______std_vector_int__std_allocator_int___::constructor_12(m.clone(), ParameterObject::bind(temporary!(__tmp_141 = Rc::new(RefCell::new(CxxInitializerList::new((temporary!(__tmp_142 = Rc::new(RefCell::new(Box::<[_]>::from( [ (Rc::new(RefCell::new(({let mut __bytes = (Ptr::<i8 >::from_string_literal(b"b" ) ).to_c_bytes(); __bytes.push(0); __bytes} ))), Rc::new(RefCell::new((2 )))) , (Rc::new(RefCell::new(({let mut __bytes = (Ptr::<i8 >::from_string_literal(b"a" ) ).to_c_bytes(); __bytes.push(0); __bytes} ))), Rc::new(RefCell::new((1 )))) , (Rc::new(RefCell::new(({let mut __bytes = (Ptr::<i8 >::from_string_literal(b"c" ) ).to_c_bytes(); __bytes.push(0); __bytes} ))), Rc::new(RefCell::new((3 )))) , (Rc::new(RefCell::new(({let mut __bytes = (Ptr::<i8 >::from_string_literal(b"a" ) ).to_c_bytes(); __bytes.push(0); __bytes} ))), Rc::new(RefCell::new((9 )))) , ] ) ))).decay() ), 4) )))) , LvalueRef::bind(temporary!(__tmp_143 = Rc::new(RefCell::new(<std_less_std_basic_string_char__std_char_traits_char___std_allocator_char___ >::default() ))) ))  });
    ({ show_100(LvalueRef::bind(m.as_pointer())) });
    {
        temporary!(__tmp_144: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        (( { temporary!(__tmp_144 = Rc::new(RefCell::new({let mut __bytes = (Ptr::<i8 >::from_string_literal(b"d" ) ).to_c_bytes(); __bytes.push(0); __bytes} ))); std_flat_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int__std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______std_vector_int__std_allocator_int___ :: operator_index_4 ( LvalueRef::bind(m .as_pointer() ) , RvalueRef ::bind ( __tmp_144.as_pointer() ) , ) } ) ).as_pointer() .write( 4 )
    };
    {
        temporary!(__tmp_145: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        (( { temporary!(__tmp_145 = Rc::new(RefCell::new({let mut __bytes = (Ptr::<i8 >::from_string_literal(b"a" ) ).to_c_bytes(); __bytes.push(0); __bytes} ))); std_flat_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int__std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______std_vector_int__std_allocator_int___ :: operator_index_4 ( LvalueRef::bind(m .as_pointer() ) , RvalueRef ::bind ( __tmp_145.as_pointer() ) , ) } ) ).as_pointer() .with_mut(|__v| { __v. prefix_inc (); })
    };
    ({ show_100(LvalueRef::bind(m.as_pointer())) });
    {
        temporary!(__tmp_149: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_151: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_153: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            match (
                match (
                    {
                        let mut __tmp_148 = {
                            ((( { temporary!(__tmp_149 = Rc::new(RefCell::new({let mut __bytes = (Ptr::<i8 >::from_string_literal(b"c" ) ).to_c_bytes(); __bytes.push(0); __bytes} ))); std_flat_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int__std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______std_vector_int__std_allocator_int___::at_6 ( LvalueRef::bind(m .as_pointer() ) , LvalueRef ::bind ( __tmp_149.as_pointer() ) , ) } ) ).as_pointer().read())
                        };
                        libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put((__tmp_148)));
                        libcc2rs::cout()
                    },
                    {
                        ({
                            temporary!(
                                __tmp_151 = Rc::new(RefCell::new({
                                    let mut __bytes =
                                        (Ptr::<i8>::from_string_literal(b"zz")).to_c_bytes();
                                    __bytes.push(0);
                                    __bytes
                                }))
                            );
                            std___cpp2rust_flat_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int__std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______std_vector_int__std_allocator_int____true_::contains ( LvalueRef::bind(field_ptr!(m .as_pointer() , __base) ) , LvalueRef ::bind ( __tmp_151.as_pointer() ) , )
                        })
                    },
                ) {
                    (__tmp_147, mut __tmp_150) => {
                        __tmp_147.with_mut(|__v: &mut Stream| __v.put((__tmp_150)));
                        (__tmp_147).clone()
                    }
                },
                {
                    (({
                        temporary!(
                            __tmp_153 = Rc::new(RefCell::new({
                                let mut __bytes =
                                    (Ptr::<i8>::from_string_literal(b"a")).to_c_bytes();
                                __bytes.push(0);
                                __bytes
                            }))
                        );
                        std___cpp2rust_flat_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int__std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______std_vector_int__std_allocator_int____true_::count ( LvalueRef::bind(field_ptr!(m .as_pointer() , __base) ) , LvalueRef ::bind ( __tmp_153.as_pointer() ) , )
                    }) as u64)
                },
            ) {
                (__tmp_146, mut __tmp_152) => {
                    __tmp_146.with_mut(|__v: &mut Stream| __v.put((__tmp_152)));
                }
            };
            {
                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(('\n' as i8)));
            }
        }
    };
    match ::libcc2rs::catch::<()>(&["St12out_of_range"], || {
        {
            temporary!(__tmp_154: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            ({
                temporary!(
                    __tmp_154 = Rc::new(RefCell::new({
                        let mut __bytes = (Ptr::<i8>::from_string_literal(b"zz")).to_c_bytes();
                        __bytes.push(0);
                        __bytes
                    }))
                );
                std_flat_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int__std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______std_vector_int__std_allocator_int___::at_6 ( LvalueRef::bind(m .as_pointer() ) , LvalueRef ::bind ( __tmp_154.as_pointer() ) , )
            })
        };
        ::libcc2rs::Flow::Next
    }) {
        Ok(::libcc2rs::Flow::Next) => {}
        Err(__caught) => {
            if let Some(__thrown) = __caught.get::<Ptr<std_out_of_range>>("St12out_of_range") {
                {
                    let __bytes = (Ptr::<i8>::from_string_literal(b"out\n")).to_c_u8_bytes();
                    libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put_str(&__bytes));
                };
            } else {
                unreachable!()
            }
        }
        _ => unreachable!(),
    };
    object!(__decomp_110, ((Value<std___cpp2rust_flat_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____int____gnu_cxx___normal_iterator_const_std_basic_string_char__std_char_traits_char___std_allocator_char___ptr__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_________gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____>, Value<bool>) ), |__decomp_110| { temporary!(__tmp_155: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));temporary!(__tmp_156: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));( { temporary!(__tmp_155 = Rc::new(RefCell::new({let mut __bytes = (Ptr::<i8 >::from_string_literal(b"bb" ) ).to_c_bytes(); __bytes.push(0); __bytes} ))); temporary!(__tmp_156 = Rc::new(RefCell::new(7 ))); std_flat_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int__std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______std_vector_int__std_allocator_int___::try_emplace_11_int ( LvalueRef::bind(m .as_pointer() ) , __decomp_110.clone() , RvalueRef ::bind ( __tmp_155.as_pointer() ) , RvalueRef ::bind ( __tmp_156.as_pointer() ) , ) } )  });
    let it : Ptr< std___cpp2rust_flat_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____int____gnu_cxx___normal_iterator_const_std_basic_string_char__std_char_traits_char___std_allocator_char___ptr__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_________gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____ > = ({ ((*__decomp_110.borrow()) ).get_value::<0>().as_pointer() }) ;
    let fresh: Ptr<bool> = ({ (*__decomp_110.borrow()).get_value::<1>().as_pointer() });
    {
        temporary!(__tmp_159: Value<std___cpp2rust_flat_iterator_std_basic_string_char___int____gnu_cxx___normal_iterator_const_std_basic_string_char__ptr__std_vector_std_basic_string_char_______gnu_cxx___normal_iterator_int_ptr__std_vector_int____pointer > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_161: Value<std___cpp2rust_flat_iterator_std_basic_string_char___int____gnu_cxx___normal_iterator_const_std_basic_string_char__ptr__std_vector_std_basic_string_char_______gnu_cxx___normal_iterator_int_ptr__std_vector_int____pointer > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            {
                match (
                    {
                        let mut __tmp_158 = {
                            ((*(( * ( { std___cpp2rust_flat_iterator_std_basic_string_char___int____gnu_cxx___normal_iterator_const_std_basic_string_char__ptr__std_vector_std_basic_string_char_______gnu_cxx___normal_iterator_int_ptr__std_vector_int____pointer :: operator_arrow ( LvalueRef::bind(temporary!(__tmp_159 = Rc::new(RefCell::new(( { std___cpp2rust_flat_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____int____gnu_cxx___normal_iterator_const_std_basic_string_char__std_char_traits_char___std_allocator_char___ptr__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_________gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____ :: operator_arrow ( LvalueRef::bind((it ).clone()) , ) } ) )))) , ) } ) .upgrade().deref() ) ).0.borrow().const_cast().upgrade().deref()) ).clone()
                        };
                        libcc2rs::cout()
                            .with_mut(|__v: &mut Stream| __v.put_str(&string_bytes((&__tmp_158))));
                        libcc2rs::cout()
                    },
                    {
                        ((( * ( { std___cpp2rust_flat_iterator_std_basic_string_char___int____gnu_cxx___normal_iterator_const_std_basic_string_char__ptr__std_vector_std_basic_string_char_______gnu_cxx___normal_iterator_int_ptr__std_vector_int____pointer :: operator_arrow ( LvalueRef::bind(temporary!(__tmp_161 = Rc::new(RefCell::new(( { std___cpp2rust_flat_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____int____gnu_cxx___normal_iterator_const_std_basic_string_char__std_char_traits_char___std_allocator_char___ptr__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_________gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____ :: operator_arrow ( LvalueRef::bind((it ).clone()) , ) } ) )))) , ) } ) .upgrade().deref() ) ).1.borrow().as_pointer().read())
                    },
                ) {
                    (__tmp_157, mut __tmp_160) => {
                        __tmp_157.with_mut(|__v: &mut Stream| __v.put((__tmp_160)));
                    }
                };
                {
                    let mut __tmp_162 = { (fresh.read()) };
                    libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put((__tmp_162)));
                }
            };
            {
                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(('\n' as i8)));
            }
        }
    };
    {
        temporary!(__tmp_163: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_164: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __v: Value<(Value<std___cpp2rust_flat_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____int____gnu_cxx___normal_iterator_const_std_basic_string_char__std_char_traits_char___std_allocator_char___ptr__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_________gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____>, Value<bool>) > = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            ({
                temporary!(
                    __tmp_163 = Rc::new(RefCell::new({
                        let mut __bytes = (Ptr::<i8>::from_string_literal(b"bb")).to_c_bytes();
                        __bytes.push(0);
                        __bytes
                    }))
                );
                temporary!(__tmp_164 = Rc::new(RefCell::new(8)));
                std_flat_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int__std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______std_vector_int__std_allocator_int___::insert_or_assign_15_int ( LvalueRef::bind(m .as_pointer() ) , __v.as_pointer() , RvalueRef ::bind ( __tmp_163.as_pointer() ) , RvalueRef ::bind ( __tmp_164.as_pointer() ) , )
            });
        }
    };
    {
        temporary!(__tmp_165: Value<(Value<Vec<i8>>, Value<i32>) > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __v: Value<(Value<std___cpp2rust_flat_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____int____gnu_cxx___normal_iterator_const_std_basic_string_char__std_char_traits_char___std_allocator_char___ptr__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_________gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____>, Value<bool>) > = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            ({
                temporary!(
                    __tmp_165 = Rc::new(RefCell::new((
                        Rc::new(RefCell::new(
                            ({
                                let mut __bytes =
                                    (Ptr::<i8>::from_string_literal(b"0")).to_c_bytes();
                                __bytes.push(0);
                                __bytes
                            })
                        )),
                        Rc::new(RefCell::new((0)))
                    )))
                );
                std___cpp2rust_flat_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int__std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______std_vector_int__std_allocator_int____true_::insert_32 ( LvalueRef::bind(field_ptr!(m .as_pointer() , __base) ) , __v.as_pointer() , RvalueRef ::bind ( __tmp_165.as_pointer() ) , )
            });
        }
    };
    {
        temporary!(__tmp_166: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __v: Value<(Value<std___cpp2rust_flat_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____int____gnu_cxx___normal_iterator_const_std_basic_string_char__std_char_traits_char___std_allocator_char___ptr__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_________gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____>, Value<bool>) > = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            ({
                temporary!(__tmp_166 = Rc::new(RefCell::new(5)));
                std___cpp2rust_flat_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int__std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______std_vector_int__std_allocator_int____true_::emplace_29_const_char__ref_arr2arr_int ( LvalueRef::bind(field_ptr!(m .as_pointer() , __base) ) , __v.as_pointer() , Ptr::<i8 >::from_string_literal(b"x" ) , RvalueRef ::bind ( __tmp_166.as_pointer() ) , )
            });
        }
    };
    ({ show_100(LvalueRef::bind(m.as_pointer())) });
    {
        temporary!(__tmp_167: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            temporary!(
                __tmp_167 = Rc::new(RefCell::new({
                    let mut __bytes = (Ptr::<i8>::from_string_literal(b"b")).to_c_bytes();
                    __bytes.push(0);
                    __bytes
                }))
            );
            std___cpp2rust_flat_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int__std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______std_vector_int__std_allocator_int____true_::erase_46 ( LvalueRef::bind(field_ptr!(m .as_pointer() , __base) ) , LvalueRef ::bind ( __tmp_167.as_pointer() ) , )
        })
    };
    ({
        std___cpp2rust_flat_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int__std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______std_vector_int__std_allocator_int____true_::erase_43 ( LvalueRef::bind(field_ptr!(m .as_pointer() , __base) ) , ( { std___cpp2rust_flat_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int__std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______std_vector_int__std_allocator_int____true_::begin_14 ( LvalueRef::bind(field_ptr!(m .as_pointer() , __base) ) , ) } ) , )
    });
    ({ show_100(LvalueRef::bind(m.as_pointer())) });
    {
        let __begin1 : Value<std___cpp2rust_flat_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____int____gnu_cxx___normal_iterator_const_std_basic_string_char__std_char_traits_char___std_allocator_char___ptr__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_________gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____ > = Rc::new(RefCell::new(( { std___cpp2rust_flat_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int__std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______std_vector_int__std_allocator_int____true_::begin_14 ( LvalueRef::bind(field_ptr!(m .as_pointer() , __base) ) , ) } ) )) ;
        let __end1 : Value<std___cpp2rust_flat_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____int____gnu_cxx___normal_iterator_const_std_basic_string_char__std_char_traits_char___std_allocator_char___ptr__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_________gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____ > = Rc::new(RefCell::new(( { std___cpp2rust_flat_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int__std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______std_vector_int__std_allocator_int____true_::end_15 ( LvalueRef::bind(field_ptr!(m .as_pointer() , __base) ) , ) } ) )) ;
        'loop_: while !({
            operator_eq_76(
                LvalueRef::bind(__begin1.as_pointer()),
                LvalueRef::bind(__end1.as_pointer()),
            )
        }) {
            'for_body: {
                object!(
                    kv,
                    ((Value<LvalueRef<Const<Vec<i8>>>>, Value<LvalueRef<i32>>)),
                    |kv| {
                        std___cpp2rust_flat_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____int____gnu_cxx___normal_iterator_const_std_basic_string_char__std_char_traits_char___std_allocator_char___ptr__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_________gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____ :: operator_deref ( LvalueRef::bind(__begin1 .as_pointer() ) , kv.clone() , )
                    }
                );
                {
                    (*kv.borrow())
                        .1
                        .borrow()
                        .as_pointer()
                        .with_mut(|__v| *__v = *__v * 2)
                };
            }
            std___cpp2rust_flat_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____int____gnu_cxx___normal_iterator_const_std_basic_string_char__std_char_traits_char___std_allocator_char___ptr__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_________gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____ :: operator_inc_7 ( LvalueRef::bind(__begin1 .as_pointer() ) , ) ;
        }
    }
    ({ show_100(LvalueRef::bind(m.as_pointer())) });
    {
        temporary!(__tmp_171: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_170: Value<std___cpp2rust_flat_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____int____gnu_cxx___normal_iterator_const_std_basic_string_char__std_char_traits_char___std_allocator_char___ptr__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_________gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_169: Value<std___cpp2rust_flat_iterator_std_basic_string_char___int____gnu_cxx___normal_iterator_const_std_basic_string_char__ptr__std_vector_std_basic_string_char_______gnu_cxx___normal_iterator_int_ptr__std_vector_int____pointer > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            {
                let mut __tmp_168 = {
                    ((*(( * ( { std___cpp2rust_flat_iterator_std_basic_string_char___int____gnu_cxx___normal_iterator_const_std_basic_string_char__ptr__std_vector_std_basic_string_char_______gnu_cxx___normal_iterator_int_ptr__std_vector_int____pointer :: operator_arrow ( LvalueRef::bind(temporary!(__tmp_169 = Rc::new(RefCell::new(( { std___cpp2rust_flat_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____int____gnu_cxx___normal_iterator_const_std_basic_string_char__std_char_traits_char___std_allocator_char___ptr__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_________gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____ :: operator_arrow ( LvalueRef::bind(temporary!(__tmp_170 = Rc::new(RefCell::new(( { temporary!(__tmp_171 = Rc::new(RefCell::new({let mut __bytes = (Ptr::<i8 >::from_string_literal(b"b" ) ).to_c_bytes(); __bytes.push(0); __bytes} ))); std___cpp2rust_flat_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int__std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______std_vector_int__std_allocator_int____true_::lower_bound_61 ( LvalueRef::bind(field_ptr!(m .as_pointer() , __base) ) , LvalueRef ::bind ( __tmp_171.as_pointer() ) , ) } ) )))) , ) } ) )))) , ) } ) .upgrade().deref() ) ).0.borrow().const_cast().upgrade().deref()) ).clone()
                };
                libcc2rs::cout()
                    .with_mut(|__v: &mut Stream| __v.put_str(&string_bytes((&__tmp_168))));
            };
            {
                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(('\n' as i8)));
            }
        }
    };
    {
        {
            let mut __tmp_172 = {
                (({
                    erase_if_89(LvalueRef::bind(m.as_pointer()), {
                        lambda!(Generic, {}, |kv: LvalueRef<
                            Const<(
                                Value<LvalueRef<Const<Vec<i8>>>>,
                                Value<LvalueRef<Const<i32>>>
                            )>,
                        >|
                         -> bool {
                            let kv = kv.const_cast();
                            return (((*kv.upgrade().deref()).1.borrow().const_cast().read()) > 10);
                        })
                    })
                }) as u64)
            };
            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put((__tmp_172)));
        };
        {
            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(('\n' as i8)));
        }
    };
    ({ show_100(LvalueRef::bind(m.as_pointer())) });
    object!(c, (std___cpp2rust_flat_map_std_basic_string_char___int__std_less_std_basic_string_char____std_vector_std_basic_string_char____std_vector_int___true__containers ), |c| ( { std___cpp2rust_flat_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int__std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______std_vector_int__std_allocator_int____true_::extract ( RvalueRef::bind(field_ptr!(m .as_pointer() , __base) ) , c.clone() , ) } ) );
    {
        match (
            match (
                {
                    let mut __tmp_175 = { ((((*c.borrow()).keys).size()) as u64) };
                    libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put((__tmp_175)));
                    libcc2rs::cout()
                },
                { (({ ((*c.borrow()).values).element((0_usize)) }).read()) },
            ) {
                (__tmp_174, mut __tmp_176) => {
                    __tmp_174.with_mut(|__v: &mut Stream| __v.put((__tmp_176)));
                    (__tmp_174).clone()
                }
            },
            {
                ({
                    std___cpp2rust_flat_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int__std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______std_vector_int__std_allocator_int____true_::empty ( LvalueRef::bind(field_ptr!(m .as_pointer() , __base) ) , )
                })
            },
        ) {
            (__tmp_173, mut __tmp_177) => {
                __tmp_173.with_mut(|__v: &mut Stream| __v.put((__tmp_177)));
            }
        };
        {
            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(('\n' as i8)));
        }
    };
    ({
        std___cpp2rust_flat_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int__std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______std_vector_int__std_allocator_int____true_::replace ( LvalueRef::bind(field_ptr!(m .as_pointer() , __base) ) , RvalueRef ::bind ( field_ptr!(c .as_pointer() , keys) ) , RvalueRef ::bind ( field_ptr!(c .as_pointer() , values) ) , )
    });
    ({ show_100(LvalueRef::bind(m.as_pointer())) });
    object!(mm, (std_flat_multimap_int__char__std_greater_int___std_vector_int__std_allocator_int____std_vector_char__std_allocator_char___ ), |mm| { temporary!(__tmp_179: Value<Box<[ (Value<i32>, Value<i8>) ]> > = Rc::new(RefCell::new((0..3).map(|_| ZeroInitialization::zero_init()).collect())));temporary!(__tmp_178: Value<CxxInitializerList<(Value<i32>, Value<i8>)> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));temporary!(__tmp_180: Value<std_greater_int_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));std_flat_multimap_int__char__std_greater_int___std_vector_int__std_allocator_int____std_vector_char__std_allocator_char___::constructor_12(mm.clone(), ParameterObject::bind(temporary!(__tmp_178 = Rc::new(RefCell::new(CxxInitializerList::new((temporary!(__tmp_179 = Rc::new(RefCell::new(Box::<[_]>::from( [ (Rc::new(RefCell::new((1 ))), Rc::new(RefCell::new((( 'a' as i8 ) )))) , (Rc::new(RefCell::new((2 ))), Rc::new(RefCell::new((( 'b' as i8 ) )))) , (Rc::new(RefCell::new((1 ))), Rc::new(RefCell::new((( 'c' as i8 ) )))) , ] ) ))).decay() ), 3) )))) , LvalueRef::bind(temporary!(__tmp_180 = Rc::new(RefCell::new(<std_greater_int_ >::default() ))) ))  });
    {
        temporary!(__tmp_181: Value<(Value<i32>, Value<i8>) > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            temporary!(
                __tmp_181 = Rc::new(RefCell::new((
                    Rc::new(RefCell::new((1))),
                    Rc::new(RefCell::new(('d' as i8)))
                )))
            );
            std___cpp2rust_flat_map_int__char__std_greater_int___std_vector_int__std_allocator_int____std_vector_char__std_allocator_char____false_::insert_32 ( LvalueRef::bind(field_ptr!(mm .as_pointer() , __base) ) , RvalueRef ::bind ( __tmp_181.as_pointer() ) , )
        })
    };
    ({ show_102(LvalueRef::bind(mm.as_pointer())) });
    object!(r, ((Value<std___cpp2rust_flat_iterator_int__char____gnu_cxx___normal_iterator_const_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_char_ptr__std_vector_char__std_allocator_char____>, Value<std___cpp2rust_flat_iterator_int__char____gnu_cxx___normal_iterator_const_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_char_ptr__std_vector_char__std_allocator_char____>) ), |r| { temporary!(__tmp_182: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));( { temporary!(__tmp_182 = Rc::new(RefCell::new(1 ))); std___cpp2rust_flat_map_int__char__std_greater_int___std_vector_int__std_allocator_int____std_vector_char__std_allocator_char____false_::equal_range_69 ( LvalueRef::bind(field_ptr!(mm .as_pointer() , __base) ) , r.clone() , LvalueRef ::bind ( __tmp_182.as_pointer() ) , ) } )  });
    {
        {
            let mut __tmp_183 = {
                (({
                    operator_sub_79(
                        LvalueRef::bind({ (*r.borrow()).1.as_pointer() }),
                        LvalueRef::bind({ (*r.borrow()).0.as_pointer() }),
                    )
                }) as i64)
            };
            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put((__tmp_183)));
        };
        {
            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(('\n' as i8)));
        }
    };
    object!(
        src,
        (std_map_int__int__std_less_int___std_allocator_std_pair_const_int__int___),
        |src| {
            temporary!(__tmp_185: Value<Box<[ (Value<i32>, Value<i32>) ]> > = Rc::new(RefCell::new((0..2).map(|_| ZeroInitialization::zero_init()).collect())));
            temporary!(__tmp_184: Value<CxxInitializerList<(Value<i32>, Value<i32>)> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            std_map_int__int__std_less_int___std_allocator_std_pair_const_int__int___::constructor_11(src.clone(), ParameterObject::bind(temporary!(__tmp_184 = Rc::new(RefCell::new(CxxInitializerList::new((temporary!(__tmp_185 = Rc::new(RefCell::new(Box::<[_]>::from( [ (Rc::new(RefCell::new((1 ))), Rc::new(RefCell::new((2 )))) , (Rc::new(RefCell::new((3 ))), Rc::new(RefCell::new((4 )))) , ] ) ))).decay() ), 2) )))) )
        }
    );
    object!(f, (std_flat_map_int__int__std_less_int___std_vector_int__std_allocator_int____std_vector_int__std_allocator_int___ ), |f| { temporary!(__tmp_186: Value<std_less_int_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));std_flat_map_int__int__std_less_int___std_vector_int__std_allocator_int____std_vector_int__std_allocator_int___::constructor_9(f.clone(), ( { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::begin_18 ( LvalueRef::bind(field_ptr!(src .as_pointer() , __base) ) , ) } ) , ( { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::end_21 ( LvalueRef::bind(field_ptr!(src .as_pointer() , __base) ) , ) } ) , LvalueRef::bind(temporary!(__tmp_186 = Rc::new(RefCell::new(<std_less_int_ >::default() ))) ))  });
    object!(g, (std_flat_map_int__int__std_less_int___std_vector_int__std_allocator_int____std_vector_int__std_allocator_int___ ), |g| { temporary!(__tmp_188: Value<Box<[ (Value<i32>, Value<i32>) ]> > = Rc::new(RefCell::new((0..2).map(|_| ZeroInitialization::zero_init()).collect())));temporary!(__tmp_187: Value<CxxInitializerList<(Value<i32>, Value<i32>)> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));temporary!(__tmp_189: Value<std_less_int_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));std_flat_map_int__int__std_less_int___std_vector_int__std_allocator_int____std_vector_int__std_allocator_int___::constructor_12(g.clone(), ParameterObject::bind(temporary!(__tmp_187 = Rc::new(RefCell::new(CxxInitializerList::new((temporary!(__tmp_188 = Rc::new(RefCell::new(Box::<[_]>::from( [ (Rc::new(RefCell::new((1 ))), Rc::new(RefCell::new((2 )))) , (Rc::new(RefCell::new((3 ))), Rc::new(RefCell::new((5 )))) , ] ) ))).decay() ), 2) )))) , LvalueRef::bind(temporary!(__tmp_189 = Rc::new(RefCell::new(<std_less_int_ >::default() ))) ))  });
    {
        match (
            {
                let mut __tmp_191 = {
                    ({
                        operator_eq_85(
                            LvalueRef::bind(f.as_pointer()),
                            LvalueRef::bind(g.as_pointer()),
                        )
                    })
                };
                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put((__tmp_191)));
                libcc2rs::cout()
            },
            {
                (libcc2rs::is_lt(
                    ({
                        operator_cmp_86(
                            LvalueRef::bind(f.as_pointer()),
                            LvalueRef::bind(g.as_pointer()),
                        )
                    }),
                ))
            },
        ) {
            (__tmp_190, mut __tmp_192) => {
                __tmp_190.with_mut(|__v: &mut Stream| __v.put((__tmp_192)));
            }
        };
        {
            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(('\n' as i8)));
        }
    };
    ({
        swap_87(
            LvalueRef::bind(f.as_pointer()),
            LvalueRef::bind(g.as_pointer()),
        )
    });
    ({ show_104(LvalueRef::bind(f.as_pointer())) });
    object!(d, (std_flat_map_int__std_basic_string_char__std_char_traits_char___std_allocator_char____std_less_int___std_deque_int__std_allocator_int____std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____ ), |d| { temporary!(__tmp_195: Value<Box<[ i32 ]> > = Rc::new(RefCell::new((0..3).map(|_| ZeroInitialization::zero_init()).collect())));temporary!(__tmp_194: Value<CxxInitializerList<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));temporary!(__tmp_196: Value<CxxAllocator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));temporary!(__tmp_193: Value<std_deque_int__std_allocator_int__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));temporary!(__tmp_199: Value<Box<[ Vec<i8> ]> > = Rc::new(RefCell::new((0..3).map(|_| ZeroInitialization::zero_init()).collect())));temporary!(__tmp_198: Value<CxxInitializerList<Vec<i8>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));temporary!(__tmp_200: Value<CxxAllocator<Vec<i8>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));temporary!(__tmp_197: Value<std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));temporary!(__tmp_201: Value<std_less_int_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));std_flat_map_int__std_basic_string_char__std_char_traits_char___std_allocator_char____std_less_int___std_deque_int__std_allocator_int____std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____::constructor_7(d.clone(), ParameterObject::bind(temporary!(__tmp_193, std_deque_int__std_allocator_int__::constructor_6(__tmp_193.as_pointer(), ParameterObject::bind(temporary!(__tmp_194 = Rc::new(RefCell::new(CxxInitializerList::new((temporary!(__tmp_195 = Rc::new(RefCell::new(Box::<[_]>::from( [ 3 , 1 , 2 , ] ) ))).decay() ), 3) )))) , LvalueRef::bind(temporary!(__tmp_196 = Rc::new(RefCell::new(CxxAllocator::zero_init() ))) )) )) , ParameterObject::bind(temporary!(__tmp_197, std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::constructor_6(__tmp_197.as_pointer(), ParameterObject::bind(temporary!(__tmp_198 = Rc::new(RefCell::new(CxxInitializerList::new((temporary!(__tmp_199 = Rc::new(RefCell::new(Box::<[_]>::from( [ {let mut __bytes = (Ptr::<i8 >::from_string_literal(b"c" ) ).to_c_bytes(); __bytes.push(0); __bytes} , {let mut __bytes = (Ptr::<i8 >::from_string_literal(b"a" ) ).to_c_bytes(); __bytes.push(0); __bytes} , {let mut __bytes = (Ptr::<i8 >::from_string_literal(b"b" ) ).to_c_bytes(); __bytes.push(0); __bytes} , ] ) ))).decay() ), 3) )))) , LvalueRef::bind(temporary!(__tmp_200 = Rc::new(RefCell::new(CxxAllocator::zero_init() ))) )) )) , LvalueRef::bind(temporary!(__tmp_201 = Rc::new(RefCell::new(<std_less_int_ >::default() ))) ))  });
    ({ show_106(LvalueRef::bind(d.as_pointer())) });
    {
        match ({
            let mut __tmp_203 = {
                ((( { std_deque_int__std_allocator_int__::front_42 ( LvalueRef::bind((( { std___cpp2rust_flat_map_int__std_basic_string_char__std_char_traits_char___std_allocator_char____std_less_int___std_deque_int__std_allocator_int____std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______true_::keys ( LvalueRef::bind(field_ptr!(d .as_pointer() , __base) ) , ) } ) ).const_cast() ) , ) } ) ).const_cast().read())
            };
            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put((__tmp_203)));
            libcc2rs::cout()
        },)
        {
            (__tmp_202,) => {
                __tmp_202.with_mut(|__v: &mut Stream| __v.put_str(&string_bytes((&(*(( { std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::back_44 ( LvalueRef::bind((( { std___cpp2rust_flat_map_int__std_basic_string_char__std_char_traits_char___std_allocator_char____std_less_int___std_deque_int__std_allocator_int____std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______true_::values ( LvalueRef::bind(field_ptr!(d .as_pointer() , __base) ) , ) } ) ).const_cast() ) , ) } ) ).const_cast().upgrade().deref()) ))));
            }
        };
        {
            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(('\n' as i8)));
        }
    };
    object!(
        s,
        (std_flat_set_int__std_less_int___std_vector_int__std_allocator_int___),
        |s| {
            temporary!(__tmp_205: Value<Box<[ i32 ]> > = Rc::new(RefCell::new((0..4).map(|_| ZeroInitialization::zero_init()).collect())));
            temporary!(__tmp_204: Value<CxxInitializerList<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_206: Value<std_less_int_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            std_flat_set_int__std_less_int___std_vector_int__std_allocator_int___::constructor_12(
                s.clone(),
                ParameterObject::bind(temporary!(
                    __tmp_204 = Rc::new(RefCell::new(CxxInitializerList::new(
                        (temporary!(
                            __tmp_205 = Rc::new(RefCell::new(Box::<[_]>::from([5, 1, 3, 1,])))
                        )
                        .decay()),
                        4
                    )))
                )),
                LvalueRef::bind(temporary!(
                    __tmp_206 = Rc::new(RefCell::new(<std_less_int_>::default()))
                )),
            )
        }
    );
    ({ list_108(LvalueRef::bind(s.as_pointer())) });
    {
        temporary!(__tmp_212: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_211: Value<(Value<RandomAccessIterator<i32>>, Value<bool>) > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_215: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_214: Value<(Value<RandomAccessIterator<i32>>, Value<bool>) > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_218: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_217: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_220: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            match (
                match (
                    match (
                        {
                            let mut __tmp_210 = {
                                (*((*temporary!(__tmp_211, ( { temporary!(__tmp_212 = Rc::new(RefCell::new(4 ))); std___cpp2rust_flat_set_int__std_less_int___std_vector_int__std_allocator_int____true_::insert_29 ( LvalueRef::bind(field_ptr!(s .as_pointer() , __base) ) , __tmp_211.as_pointer() , RvalueRef ::bind ( __tmp_212.as_pointer() ) , ) } ) ) .upgrade().deref()) ).1.borrow())
                            };
                            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put((__tmp_210)));
                            libcc2rs::cout()
                        },
                        {
                            (*((*temporary!(__tmp_214, ( { temporary!(__tmp_215 = Rc::new(RefCell::new(4 ))); std___cpp2rust_flat_set_int__std_less_int___std_vector_int__std_allocator_int____true_::insert_29 ( LvalueRef::bind(field_ptr!(s .as_pointer() , __base) ) , __tmp_214.as_pointer() , RvalueRef ::bind ( __tmp_215.as_pointer() ) , ) } ) ) .upgrade().deref()) ).1.borrow())
                        },
                    ) {
                        (__tmp_209, mut __tmp_213) => {
                            __tmp_209.with_mut(|__v: &mut Stream| __v.put((__tmp_213)));
                            (__tmp_209).clone()
                        }
                    },
                    {
                        ((Indirection::indirection((temporary!(__tmp_217, ( { temporary!(__tmp_218 = Rc::new(RefCell::new(2 ))); std___cpp2rust_flat_set_int__std_less_int___std_vector_int__std_allocator_int____true_::lower_bound ( LvalueRef::bind(field_ptr!(s .as_pointer() , __base) ) , __tmp_217.as_pointer() , LvalueRef ::bind ( __tmp_218.as_pointer() ) , ) } ) )).bind_lvalue_const())).const_cast() .read())
                    },
                ) {
                    (__tmp_208, mut __tmp_216) => {
                        __tmp_208.with_mut(|__v: &mut Stream| __v.put((__tmp_216)));
                        (__tmp_208).clone()
                    }
                },
                {
                    (({
                        temporary!(__tmp_220 = Rc::new(RefCell::new(1)));
                        std___cpp2rust_flat_set_int__std_less_int___std_vector_int__std_allocator_int____true_::erase_42 ( LvalueRef::bind(field_ptr!(s .as_pointer() , __base) ) , LvalueRef ::bind ( __tmp_220.as_pointer() ) , )
                    }) as u64)
                },
            ) {
                (__tmp_207, mut __tmp_219) => {
                    __tmp_207.with_mut(|__v: &mut Stream| __v.put((__tmp_219)));
                }
            };
            {
                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(('\n' as i8)));
            }
        }
    };
    ({ list_108(LvalueRef::bind(s.as_pointer())) });
    object!(ms, (std_flat_multiset_std_basic_string_char__std_char_traits_char___std_allocator_char____std_less_void___std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____ ), |ms| { temporary!(__tmp_222: Value<Box<[ Vec<i8> ]> > = Rc::new(RefCell::new((0..3).map(|_| ZeroInitialization::zero_init()).collect())));temporary!(__tmp_221: Value<CxxInitializerList<Vec<i8>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));temporary!(__tmp_223: Value<std_less_void_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));std_flat_multiset_std_basic_string_char__std_char_traits_char___std_allocator_char____std_less_void___std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____::constructor_12(ms.clone(), ParameterObject::bind(temporary!(__tmp_221 = Rc::new(RefCell::new(CxxInitializerList::new((temporary!(__tmp_222 = Rc::new(RefCell::new(Box::<[_]>::from( [ {let mut __bytes = (Ptr::<i8 >::from_string_literal(b"b" ) ).to_c_bytes(); __bytes.push(0); __bytes} , {let mut __bytes = (Ptr::<i8 >::from_string_literal(b"a" ) ).to_c_bytes(); __bytes.push(0); __bytes} , {let mut __bytes = (Ptr::<i8 >::from_string_literal(b"b" ) ).to_c_bytes(); __bytes.push(0); __bytes} , ] ) ))).decay() ), 3) )))) , LvalueRef::bind(temporary!(__tmp_223 = Rc::new(RefCell::new(<std_less_void_ >::default() ))) ))  });
    {
        let __v: Value<RandomAccessIterator<Vec<i8>>> =
            Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        ({
            std___cpp2rust_flat_set_std_basic_string_char__std_char_traits_char___std_allocator_char____std_less_void___std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______false_::emplace_26_const_char__ref_arr2arr ( LvalueRef::bind(field_ptr!(ms .as_pointer() , __base) ) , __v.as_pointer() , Ptr::<i8 >::from_string_literal(b"a" ) , )
        });
    };
    ({ list_109(LvalueRef::bind(ms.as_pointer())) });
    {
        temporary!(__tmp_227: Value<std_basic_string_view_char__std_char_traits_char__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            match (
                {
                    let mut __tmp_225 = {
                        (({
                            std___cpp2rust_flat_set_std_basic_string_char__std_char_traits_char___std_allocator_char____std_less_void___std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______false_::count_50_chararr2arr ( LvalueRef::bind(field_ptr!(ms .as_pointer() , __base) ) , Ptr::<i8 >::from_string_literal(b"b" ) , )
                        }) as u64)
                    };
                    libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put((__tmp_225)));
                    libcc2rs::cout()
                },
                {
                    ({
                        temporary!(
                            __tmp_227,
                            std_basic_string_view_char__std_char_traits_char__::constructor_4(
                                __tmp_227.as_pointer(),
                                Ptr::<i8>::from_string_literal(b"c")
                            )
                        );
                        std___cpp2rust_flat_set_std_basic_string_char__std_char_traits_char___std_allocator_char____std_less_void___std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______false_::contains_52_class_std_basic_string_view_char_ ( LvalueRef::bind(field_ptr!(ms .as_pointer() , __base) ) , LvalueRef ::bind ( __tmp_227.as_pointer() ) , )
                    })
                },
            ) {
                (__tmp_224, mut __tmp_226) => {
                    __tmp_224.with_mut(|__v: &mut Stream| __v.put((__tmp_226)));
                }
            };
            {
                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(('\n' as i8)));
            }
        }
    };
    object!(
        t,
        (std_flat_set_int__std_less_int___std_vector_int__std_allocator_int___),
        |t| {
            temporary!(__tmp_229: Value<Box<[ i32 ]> > = Rc::new(RefCell::new((0..3).map(|_| ZeroInitialization::zero_init()).collect())));
            temporary!(__tmp_228: Value<CxxInitializerList<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_230: Value<std_less_int_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            std_flat_set_int__std_less_int___std_vector_int__std_allocator_int___::constructor_13(
                t.clone(),
                sorted_unique_50.with(|rc| *rc.borrow()),
                ParameterObject::bind(temporary!(
                    __tmp_228 = Rc::new(RefCell::new(CxxInitializerList::new(
                        (temporary!(
                            __tmp_229 = Rc::new(RefCell::new(Box::<[_]>::from([1, 2, 3,])))
                        )
                        .decay()),
                        3
                    )))
                )),
                LvalueRef::bind(temporary!(
                    __tmp_230 = Rc::new(RefCell::new(<std_less_int_>::default()))
                )),
            )
        }
    );
    {
        temporary!(__tmp_233: Value<std_reverse_iterator___gnu_cxx___normal_iterator_const_int_ptr__std_vector_int__std_allocator_int____ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_237: Value<Box<[ i32 ]> > = Rc::new(RefCell::new((0..3).map(|_| ZeroInitialization::zero_init()).collect())));
        temporary!(__tmp_236: Value<CxxInitializerList<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_238: Value<std_less_int_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_235: Value<std_flat_set_int__std_less_int___std_vector_int__std_allocator_int___ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            match (
                {
                    let mut __tmp_232 = {
                        ((( { std_reverse_iterator___gnu_cxx___normal_iterator_const_int_ptr__std_vector_int__std_allocator_int____ :: operator_deref ( LvalueRef::bind(temporary!(__tmp_233 = Rc::new(RefCell::new(( { std___cpp2rust_flat_set_int__std_less_int___std_vector_int__std_allocator_int____true_::rbegin ( LvalueRef::bind(field_ptr!(t .as_pointer() , __base) ) , ) } ) )))) , ) } ) ).const_cast().read())
                    };
                    libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put((__tmp_232)));
                    libcc2rs::cout()
                },
                {
                    ({
                        temporary!(__tmp_235, std_flat_set_int__std_less_int___std_vector_int__std_allocator_int___::constructor_12(__tmp_235.as_pointer(), ParameterObject::bind(temporary!(__tmp_236 = Rc::new(RefCell::new(CxxInitializerList::new((temporary!(__tmp_237 = Rc::new(RefCell::new(Box::<[_]>::from( [ 3 , 2 , 1 , ] ) ))).decay() ), 3) )))) , LvalueRef::bind(temporary!(__tmp_238 = Rc::new(RefCell::new(<std_less_int_ >::default() ))) )) );
                        operator_eq_91(
                            LvalueRef::bind(t.as_pointer()),
                            LvalueRef::bind(__tmp_235.as_pointer()),
                        )
                    })
                },
            ) {
                (__tmp_231, mut __tmp_234) => {
                    __tmp_231.with_mut(|__v: &mut Stream| __v.put((__tmp_234)));
                }
            };
            {
                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(('\n' as i8)));
            }
        }
    };
    0
}
pub fn throwing___throw_length_error_111(mut what: Ptr<i8>) {
    ::libcc2rs::throw(
        {
            let __p = Ptr::alloc(<std_length_error as ZeroInitialization>::zero_init());
            std_length_error::constructor_2(__p.clone(), (what).clone());
            __p
        },
        "std::length_error",
        [
            ("St12length_error", |__p| Box::new(__p)),
            ("St11logic_error", |__p| {
                Box::new((__p).map_non_null(|__p| field_ptr!(__p, __base)))
            }),
            ("St9exception", |__p| {
                Box::new((__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base)))
            }),
        ],
    );
}
pub fn throwing___throw_out_of_range_42(mut what: Ptr<i8>) {
    ::libcc2rs::throw(
        {
            let __p = Ptr::alloc(<std_out_of_range as ZeroInitialization>::zero_init());
            std_out_of_range::constructor_2(__p.clone(), (what).clone());
            __p
        },
        "std::out_of_range",
        [
            ("St12out_of_range", |__p| Box::new(__p)),
            ("St11logic_error", |__p| {
                Box::new((__p).map_non_null(|__p| field_ptr!(__p, __base)))
            }),
            ("St9exception", |__p| {
                Box::new((__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base)))
            }),
        ],
    );
}
pub fn basic_string_convert_31(
    self_: LvalueRef<Const<Vec<i8>>>,
) -> std_basic_string_view_char__std_char_traits_char__ {
    let self_ = self_.const_cast();
    return {
        let __v: Value<std_basic_string_view_char__std_char_traits_char__> =
            Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        std_basic_string_view_char__std_char_traits_char__::constructor_3(
            __v.as_pointer(),
            (self_.decay()),
            { ((*self_.upgrade().deref()).len() - 1) },
        );
        Rc::try_unwrap(__v).ok().unwrap().into_inner()
    };
}
pub fn char_traits_eq_44(a: LvalueRef<Const<i8>>, b: LvalueRef<Const<i8>>) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return ({ ((a.read()) as i32) } == { ((b.read()) as i32) });
}
pub fn char_traits_lt_43(a: LvalueRef<Const<i8>>, b: LvalueRef<Const<i8>>) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    {
        return ({ (((a.read()) as u8) as i32) } < { (((b.read()) as u8) as i32) });
    }
    panic!("ub: non-void function does not return a value")
}
pub fn throwing_vector_reserve_68(self_: LvalueRef<CxxVector<Vec<i8>>>, mut n: usize) {
    let self_ = self_.as_pointer();
    if ({ n } > { (*self_.upgrade().deref()).max_size() }) {
        ({ throwing___throw_length_error_111(Ptr::<i8>::from_string_literal(b"vector::reserve")) });
    }
    CxxVector::reserve(((self_).clone()).bind_lvalue(), (n));
}
pub fn throwing_vector_reserve_70(self_: LvalueRef<CxxVector<i32>>, mut n: usize) {
    let self_ = self_.as_pointer();
    if ({ n } > { (*self_.upgrade().deref()).max_size() }) {
        ({ throwing___throw_length_error_111(Ptr::<i8>::from_string_literal(b"vector::reserve")) });
    }
    CxxVector::reserve(((self_).clone()).bind_lvalue(), (n));
}
pub fn throwing_vector_reserve_72(self_: LvalueRef<CxxVector<i8>>, mut n: usize) {
    let self_ = self_.as_pointer();
    if ({ n } > { (*self_.upgrade().deref()).max_size() }) {
        ({ throwing___throw_length_error_111(Ptr::<i8>::from_string_literal(b"vector::reserve")) });
    }
    CxxVector::reserve(((self_).clone()).bind_lvalue(), (n));
}
pub struct OrphanRuleMarker;
impl Cpp17EmplaceConstructible<CxxAllocator<Vec<i8>>, (RvalueRef<Vec<i8>>,), OrphanRuleMarker>
    for Vec<i8>
{
    fn emplace_construct(
        a: LvalueRef<CxxAllocator<Vec<i8>>>,
        p: Ptr<Vec<i8>>,
        __args: (RvalueRef<Vec<i8>>,),
    ) {
        let (args,) = __args;
        let a = a.as_pointer();
        let args = args.as_pointer();
        &({
            let __p = ((p).to_any()).reinterpret_cast::<Vec<i8>>();
            (__p.clone()).write(args.with_mut(|__v: &mut Vec<i8>| __v.take_chars()));
            __p
        });
    }
}
impl Swappable for std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ {
    fn swap(t: LvalueRef<Self>, u: LvalueRef<Self>) {
        let t = t.as_pointer();
        let u = u.as_pointer();
        swap(((t).clone()).bind_lvalue(), ((u).clone()).bind_lvalue());
    }
}
impl Indirection<LvalueRef<Const<Self>>>
    for std___cpp2rust_tree_iterator_std_pair_const_int__int___false_
{
    type IndirectionResult = LvalueRef<(Value<i32>, Value<i32>)>;
    fn indirection(a: LvalueRef<Const<Self>>) -> LvalueRef<(Value<i32>, Value<i32>)> {
        let a = a.const_cast();
        LvalueRef::bind(({ Self::operator_deref(LvalueRef::bind((a).clone())) }).as_pointer())
    }
}
impl PrefixIncrement<LvalueRef<Self>>
    for std___cpp2rust_tree_iterator_std_pair_const_int__int___false_
{
    type PrefixIncrementResult = LvalueRef<Self>;
    fn prefix_increment(a: LvalueRef<Self>) -> LvalueRef<Self> {
        let a = a.as_pointer();
        LvalueRef::bind(({ Self::operator_inc_6(LvalueRef::bind((a).clone())) }).as_pointer())
    }
}
impl PostfixIncrement<LvalueRef<Self>>
    for std___cpp2rust_tree_iterator_std_pair_const_int__int___false_
{
    type PostfixIncrementResult = Self;
    fn postfix_increment(__return: Ptr<Self>, a: LvalueRef<Self>) {
        let a = a.as_pointer();
        __return.write(({ Self::operator_post_inc_7(LvalueRef::bind((a).clone()), 0) }));
    }
}
impl Constructor<(RvalueRef<Self>,)> for std_less_int_ {
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        __return.write(args.read());
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)>
    for std___cpp2rust_tree_iterator_std_pair_const_int__int___false_
{
    fn construct(__return: Ptr<Self>, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.const_cast();
        __return.write(args.read());
    }
}
impl Constructor<(RvalueRef<Self>,)>
    for std___cpp2rust_tree_iterator_std_pair_const_int__int___false_
{
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        __return.write(args.read());
    }
}
#[derive(
    Clone,
    Copy,
    Default,
    ByteRepr,
    VaArg,
    FnPtrArg,
    ZeroInitialization,
    Destructible,
    TriviallyDestructible,
)]
#[byte_size(1)]
pub struct std_ranges_views__AdjacentTransform_2_;
#[derive(
    Clone,
    Copy,
    Default,
    ByteRepr,
    VaArg,
    FnPtrArg,
    ZeroInitialization,
    Destructible,
    TriviallyDestructible,
)]
#[byte_size(1)]
pub struct std_ranges_views__Elements_1_;
#[derive(
    Clone,
    Copy,
    Default,
    ByteRepr,
    VaArg,
    FnPtrArg,
    ZeroInitialization,
    Destructible,
    TriviallyDestructible,
)]
#[byte_size(1)]
pub struct std_ranges_views__Elements_0_;
#[derive(
    Clone,
    Copy,
    Default,
    ByteRepr,
    VaArg,
    FnPtrArg,
    ZeroInitialization,
    Destructible,
    TriviallyDestructible,
)]
#[byte_size(1)]
pub struct std_ranges_empty_view_std_tuple___;
#[derive(
    Clone,
    Copy,
    Default,
    ByteRepr,
    VaArg,
    FnPtrArg,
    ZeroInitialization,
    Destructible,
    TriviallyDestructible,
)]
#[byte_size(1)]
pub struct std_ranges_views__Adjacent_2_;
pub fn __cpp2rust_init_globals() {
    let _ = npos_41.with(|_| ());
    let _ = empty_45.with(|_| ());
    let _ = elements_46.with(|_| ());
    let _ = elements_47.with(|_| ());
    let _ = adjacent_48.with(|_| ());
    let _ = adjacent_transform_49.with(|_| ());
    let _ = sorted_unique_50.with(|_| ());
}
