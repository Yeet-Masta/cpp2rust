extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
thread_local!(
    pub static in_place_index_0: Value<std_in_place_index_t_0_> =
        Rc::new(RefCell::new(<std_in_place_index_t_0_>::default()));
);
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
#[derive(CppRecord, Destructible, Memberwise)]
#[virtual_delete]
#[memberwise(copy_assign, move_assign)]
#[byte_size(8)]
pub struct std_bad_alloc {
    #[offset(0)]
    #[byte_size(8)]
    pub __base: std_exception,
}
impl std_bad_alloc {
    const __VTABLE_0: std_exception_VTable = std_exception_VTable {
        __type: TypeInfo::of::<std_bad_alloc>(c"St9bad_alloc"),
        __cast: |__this, __type| {
            let __p =
                (__this).derived_ptr::<std_bad_alloc>(offset_of_field!(std_bad_alloc, __base));
            if __type == ::std::any::TypeId::of::<()>() {
                return Some(Box::new(__p.to_any().clone()));
            }
            if __type == ::std::any::TypeId::of::<std_bad_alloc>() {
                return Some(Box::new(__p.clone()));
            }
            None
        },
        __delete: |__this| {
            let __p =
                (__this).derived_ptr::<std_bad_alloc>(offset_of_field!(std_bad_alloc, __base));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
            __p.delete();
        },
        __destroy: |__this| {
            let __p =
                (__this).derived_ptr::<std_bad_alloc>(offset_of_field!(std_bad_alloc, __base));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        what: |__this| {
            std_bad_alloc::what(LvalueRef::bind(
                (__this.const_cast())
                    .derived_ptr::<std_bad_alloc>(offset_of_field!(std_bad_alloc, __base)),
            ))
        },
    };
    pub fn what_virtual(this: LvalueRef<Const<std_bad_alloc>>) -> Ptr<i8> {
        std_exception::what_virtual(LvalueRef::bind(
            (this.const_cast()).map_non_null(|__p| field_ptr!(__p, __base)),
        ))
    }
}
impl std_bad_alloc {
    fn delete_virtual(__p: Ptr<std_bad_alloc>) {
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl std_bad_alloc {
    fn destroy_virtual(this: LvalueRef<std_bad_alloc>) {
        let __p = this.as_pointer();
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl std_bad_alloc {
    pub fn what(this: LvalueRef<Const<Self>>) -> Ptr<i8> {
        let this = this.const_cast();
        return Ptr::<i8>::from_string_literal(b"std::bad_alloc");
    }
    pub fn constructor_2(this: Ptr<Self>, _a0: LvalueRef<Const<std_bad_alloc>>) {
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
        field!(field!(this, __base), __vptr).write(VPtr::new(&std_bad_alloc::__VTABLE_0));
    }
    pub fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<std_bad_alloc>) {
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
        field!(field!(this, __base), __vptr).write(VPtr::new(&std_bad_alloc::__VTABLE_0));
    }
    pub fn constructor_1(this: Ptr<Self>) {
        std_exception::constructor_1(field_ptr!(this, __base));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
        field!(field!(this, __base), __vptr).write(VPtr::new(&std_bad_alloc::__VTABLE_0));
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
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
#[is_three_way_comparable]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std_reverse_iterator___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char____
{
    #[offset(0)]
    #[byte_size(8)]
    base_: RandomAccessIterator<i8>,
}
impl std_reverse_iterator___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char____ { pub  fn constructor_2(this: Ptr<Self>, base: ParameterObject<RandomAccessIterator<i8> >, ) { let base = base.as_pointer(); Constructor::construct( field_ptr!(this, base_) , (((base ).clone()).bind_lvalue_const(),)) ;
} pub fn base ( this: LvalueRef<Const<Self>> , __return: Ptr< RandomAccessIterator<i8> > , ) { let this = this.const_cast(); Constructor::construct( __return.clone() , ((field_ptr!(this , base_) ).bind_lvalue_const(),)) ;
return ;
;
} pub fn operator_deref ( this: LvalueRef<Const<Self>> , ) -> LvalueRef<i8 > { let this = this.const_cast(); object!(position,  RandomAccessIterator<i8>  , |position| Constructor::construct( position.clone() , ((field_ptr!(this , base_) ).bind_lvalue_const(),)) ); ;
;
PrefixDecrement::prefix_decrement((position .as_pointer() ).bind_lvalue()).as_pointer() ;
return LvalueRef ::bind ( (Indirection::indirection((position .as_pointer() ).bind_lvalue_const())).as_pointer() ) ;
} pub fn operator_inc_8 ( this: LvalueRef<Self> , ) -> LvalueRef<std_reverse_iterator___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char____ > { let this = this.as_pointer(); PrefixDecrement::prefix_decrement((field_ptr!(this , base_) ).bind_lvalue()).as_pointer() ;
return LvalueRef ::bind ( (this ).clone() ) ;
} }
impl IteratorTraits for std_reverse_iterator___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char____ { type DifferenceType = i64 ; type ValueType = i8 ; type Pointer = Ptr< i8 > ; type Reference = LvalueRef<i8 >; type IteratorCategory = RandomAccessIteratorTag ; }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___false__ { #[offset(0)] #[byte_size(8)] base_ : std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___false_ , }
impl std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___false__ { }
impl IteratorTraits for std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___false__ { type DifferenceType = i64 ; type ValueType = (Value<Vec<i8>>, Value<Op>) ; type Pointer = Ptr< (Value<Vec<i8>>, Value<Op>) > ; type Reference = LvalueRef<(Value<Vec<i8>>, Value<Op>) >; type IteratorCategory = BidirectionalIteratorTag ; }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___true__ { #[offset(0)] #[byte_size(8)] base_ : std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___true_ , }
impl std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___true__ { }
impl IteratorTraits for std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___true__ { type DifferenceType = i64 ; type ValueType = (Value<Vec<i8>>, Value<Op>) ; type Pointer = Ptr< (Value<Vec<i8>>, Value<Op>) > ; type Reference = LvalueRef<Const<(Value<Vec<i8>>, Value<Op>) >>; type IteratorCategory = BidirectionalIteratorTag ; }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false__ { #[offset(0)] #[byte_size(8)] base_ : std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_ , }
impl std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false__ { }
impl IteratorTraits for std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false__ { type DifferenceType = i64 ; type ValueType = (Value<Vec<i8>>, Value<i32>) ; type Pointer = Ptr< (Value<Vec<i8>>, Value<i32>) > ; type Reference = LvalueRef<(Value<Vec<i8>>, Value<i32>) >; type IteratorCategory = BidirectionalIteratorTag ; }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___true__ { #[offset(0)] #[byte_size(8)] base_ : std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___true_ , }
impl std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___true__ { }
impl IteratorTraits for std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___true__ { type DifferenceType = i64 ; type ValueType = (Value<Vec<i8>>, Value<i32>) ; type Pointer = Ptr< (Value<Vec<i8>>, Value<i32>) > ; type Reference = LvalueRef<Const<(Value<Vec<i8>>, Value<i32>) >>; type IteratorCategory = BidirectionalIteratorTag ; }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____false__ { #[offset(0)] #[byte_size(8)] base_ : std___cpp2rust_tree_iterator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____false_ , }
impl std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____false__ { }
impl IteratorTraits for std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____false__ { type DifferenceType = i64 ; type ValueType = (Value<std_type_index>, Value<std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr__>) ; type Pointer = Ptr< (Value<std_type_index>, Value<std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr__>) > ; type Reference = LvalueRef<(Value<std_type_index>, Value<std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr__>) >; type IteratorCategory = BidirectionalIteratorTag ; }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____true__ { #[offset(0)] #[byte_size(8)] base_ : std___cpp2rust_tree_iterator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____true_ , }
impl std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____true__ { }
impl IteratorTraits for std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____true__ { type DifferenceType = i64 ; type ValueType = (Value<std_type_index>, Value<std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr__>) ; type Pointer = Ptr< (Value<std_type_index>, Value<std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr__>) > ; type Reference = LvalueRef<Const<(Value<std_type_index>, Value<std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr__>) >>; type IteratorCategory = BidirectionalIteratorTag ; }
pub fn operator_eq_1(
    a: LvalueRef<Const<std_reverse_iterator___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char____ >>,
    b: LvalueRef<Const<std_reverse_iterator___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char____ >>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return {
        temporary!(__tmp_0: Value<RandomAccessIterator<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_1: Value<RandomAccessIterator<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        Cpp17EqualityComparable::is_equal((temporary!(__tmp_0,   { std_reverse_iterator___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char____::base ( LvalueRef::bind((a ).clone()) , __tmp_0.as_pointer() , ) }   )).bind_lvalue_const(), (temporary!(__tmp_1,   { std_reverse_iterator___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char____::base ( LvalueRef::bind((b ).clone()) , __tmp_1.as_pointer() , ) }   )).bind_lvalue_const())
    };
}
pub fn operator_sub_2(
    a: LvalueRef<Const<std_reverse_iterator___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char____ >>,
    b: LvalueRef<Const<std_reverse_iterator___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char____ >>,
) -> i64 {
    let a = a.const_cast();
    let b = b.const_cast();
    return ({
        temporary!(__tmp_3: Value<RandomAccessIterator<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_5: Value<RandomAccessIterator<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        match (
            temporary!(__tmp_3, {
                std_reverse_iterator___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char____::base ( LvalueRef::bind((b ).clone()) , __tmp_3.as_pointer() , )
            }),
            temporary!(__tmp_5, {
                std_reverse_iterator___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char____::base ( LvalueRef::bind((a ).clone()) , __tmp_5.as_pointer() , )
            }),
        ) {
            (__tmp_2, __tmp_4) => {
                let __r: Value<isize> = Rc::new(RefCell::new(0));
                Subtraction::subtraction(
                    __r.as_pointer(),
                    ((__tmp_2).clone()).bind_lvalue_const(),
                    ((__tmp_4).clone()).bind_lvalue_const(),
                );
                __r.as_pointer().read()
            }
        }
    }) as i64;
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(8)]
pub struct __mbstate_t {
    #[offset(0)]
    pub __count: i32,
    #[offset(4)]
    pub __value: u32,
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(16)]
pub struct std_fpos___mbstate_t_ {
    #[offset(0)]
    offset_: i64,
    #[offset(8)]
    #[byte_size(8)]
    state_: __mbstate_t,
}
impl std_fpos___mbstate_t_ {
    pub fn constructor_2(this: Ptr<Self>, mut offset: i64) {
        field!(this, offset_).write(offset);
        field!(this, state_).write(<__mbstate_t>::default());
    }
    pub fn to_i64(this: LvalueRef<Const<Self>>) -> i64 {
        let this = this.const_cast();
        return field!(this, offset_).read();
    }
}
#[derive(TypeTraits, CppRecord)]
#[byte_size(8)]
pub struct std___cpp2rust_lock {
    #[offset(0)]
    #[byte_size(8)]
    locked_: Ptr<bool>,
}
impl std___cpp2rust_lock {
    pub fn constructor_1(this: Ptr<Self>, locked: LvalueRef<bool>) {
        let locked = locked.as_pointer();
        field!(this, locked_).write((locked).clone());
        'loop_: while ::libcc2rs::atomic_exchange((field!(this, locked_).cloned()).clone(), true) {
            {
                libcc2rs::yield_turn();
                0
            };
        }
    }
}
impl Destructible for std___cpp2rust_lock {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        ::libcc2rs::atomic_store((field!(this, locked_).cloned()).clone(), false);
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std_type_info {
    #[offset(0)]
    #[byte_size(8)]
    name_: Ptr<i8>,
}
impl std_type_info {
    pub fn constructor_1(this: Ptr<Self>, mut name: Ptr<i8>) {
        field!(this, name_).write((name).clone());
    }
    pub fn name(this: LvalueRef<Const<Self>>) -> Ptr<i8> {
        let this = this.const_cast();
        return field!(this, name_).cloned();
    }
    pub fn before(this: LvalueRef<Const<Self>>, other: LvalueRef<Const<std_type_info>>) -> bool {
        let this = this.const_cast();
        let other = other.const_cast();
        return ({
            std_type_info::__compare(
                LvalueRef::bind(this.clone()),
                LvalueRef::bind((other).clone()),
            )
        }) < 0;
    }
    pub fn hash_code(this: LvalueRef<Const<Self>>) -> usize {
        let this = this.const_cast();
        let mut hash: usize = 14695981039346656037_u64 as usize;
        {
            let mut c: Ptr<i8> = field!(this, name_).cloned();
            'loop_: while ((c.read()) as i32) != 0 {
                'for_body: {
                    hash = (({ hash } ^ { ((c.read()) as u8) as usize }) as u64)
                        .wrapping_mul(1099511628211_u64 as u64) as usize;
                }
                c.prefix_inc();
            }
        }
        return hash;
    }
    pub fn operator_eq(
        this: LvalueRef<Const<Self>>,
        other: LvalueRef<Const<std_type_info>>,
    ) -> bool {
        let this = this.const_cast();
        let other = other.const_cast();
        return ({
            std_type_info::__compare(
                LvalueRef::bind(this.clone()),
                LvalueRef::bind((other).clone()),
            )
        }) == 0;
    }
    fn __compare(this: LvalueRef<Const<Self>>, other: LvalueRef<Const<std_type_info>>) -> i32 {
        let this = this.const_cast();
        let other = other.const_cast();
        let mut a: Ptr<i8> = field!(this, name_).cloned();
        let mut b: Ptr<i8> = field!(other, name_).cloned();
        'loop_: while (((a.read()) as i32) != 0) && ({ (a.read()) as i32 } == { (b.read()) as i32 })
        {
            a.prefix_inc();
            b.prefix_inc();
        }
        return { ((a.read()) as u8) as i32 } - { ((b.read()) as u8) as i32 };
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[virtual_delete]
#[memberwise(copy_assign, move_assign)]
#[byte_size(8)]
pub struct std_bad_cast {
    #[offset(0)]
    #[byte_size(8)]
    pub __base: std_exception,
}
impl std_bad_cast {
    const __VTABLE_0: std_exception_VTable = std_exception_VTable {
        __type: TypeInfo::of::<std_bad_cast>(c"St8bad_cast"),
        __cast: |__this, __type| {
            let __p = (__this).derived_ptr::<std_bad_cast>(offset_of_field!(std_bad_cast, __base));
            if __type == ::std::any::TypeId::of::<()>() {
                return Some(Box::new(__p.to_any().clone()));
            }
            if __type == ::std::any::TypeId::of::<std_bad_cast>() {
                return Some(Box::new(__p.clone()));
            }
            None
        },
        __delete: |__this| {
            let __p = (__this).derived_ptr::<std_bad_cast>(offset_of_field!(std_bad_cast, __base));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
            __p.delete();
        },
        __destroy: |__this| {
            let __p = (__this).derived_ptr::<std_bad_cast>(offset_of_field!(std_bad_cast, __base));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        what: |__this| {
            std_bad_cast::what(LvalueRef::bind(
                (__this.const_cast())
                    .derived_ptr::<std_bad_cast>(offset_of_field!(std_bad_cast, __base)),
            ))
        },
    };
    pub fn what_virtual(this: LvalueRef<Const<std_bad_cast>>) -> Ptr<i8> {
        std_exception::what_virtual(LvalueRef::bind(
            (this.const_cast()).map_non_null(|__p| field_ptr!(__p, __base)),
        ))
    }
}
impl std_bad_cast {
    fn delete_virtual(__p: Ptr<std_bad_cast>) {
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl std_bad_cast {
    fn destroy_virtual(this: LvalueRef<std_bad_cast>) {
        let __p = this.as_pointer();
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl std_bad_cast {
    pub fn what(this: LvalueRef<Const<Self>>) -> Ptr<i8> {
        let this = this.const_cast();
        return Ptr::<i8>::from_string_literal(b"std::bad_cast");
    }
    pub fn constructor_2(this: Ptr<Self>, _a0: LvalueRef<Const<std_bad_cast>>) {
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
        field!(field!(this, __base), __vptr).write(VPtr::new(&std_bad_cast::__VTABLE_0));
    }
    pub fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<std_bad_cast>) {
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
        field!(field!(this, __base), __vptr).write(VPtr::new(&std_bad_cast::__VTABLE_0));
    }
    pub fn constructor_1(this: Ptr<Self>) {
        std_exception::constructor_1(field_ptr!(this, __base));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
        field!(field!(this, __base), __vptr).write(VPtr::new(&std_bad_cast::__VTABLE_0));
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[virtual_delete]
#[memberwise(copy_assign, move_assign)]
#[byte_size(8)]
pub struct std_bad_typeid {
    #[offset(0)]
    #[byte_size(8)]
    pub __base: std_exception,
}
impl std_bad_typeid {
    const __VTABLE_0: std_exception_VTable = std_exception_VTable {
        __type: TypeInfo::of::<std_bad_typeid>(c"St10bad_typeid"),
        __cast: |__this, __type| {
            let __p =
                (__this).derived_ptr::<std_bad_typeid>(offset_of_field!(std_bad_typeid, __base));
            if __type == ::std::any::TypeId::of::<()>() {
                return Some(Box::new(__p.to_any().clone()));
            }
            if __type == ::std::any::TypeId::of::<std_bad_typeid>() {
                return Some(Box::new(__p.clone()));
            }
            None
        },
        __delete: |__this| {
            let __p =
                (__this).derived_ptr::<std_bad_typeid>(offset_of_field!(std_bad_typeid, __base));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
            __p.delete();
        },
        __destroy: |__this| {
            let __p =
                (__this).derived_ptr::<std_bad_typeid>(offset_of_field!(std_bad_typeid, __base));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        what: |__this| {
            std_bad_typeid::what(LvalueRef::bind(
                (__this.const_cast())
                    .derived_ptr::<std_bad_typeid>(offset_of_field!(std_bad_typeid, __base)),
            ))
        },
    };
    pub fn what_virtual(this: LvalueRef<Const<std_bad_typeid>>) -> Ptr<i8> {
        std_exception::what_virtual(LvalueRef::bind(
            (this.const_cast()).map_non_null(|__p| field_ptr!(__p, __base)),
        ))
    }
}
impl std_bad_typeid {
    fn delete_virtual(__p: Ptr<std_bad_typeid>) {
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl std_bad_typeid {
    fn destroy_virtual(this: LvalueRef<std_bad_typeid>) {
        let __p = this.as_pointer();
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl std_bad_typeid {
    pub fn what(this: LvalueRef<Const<Self>>) -> Ptr<i8> {
        let this = this.const_cast();
        return Ptr::<i8>::from_string_literal(b"std::bad_typeid");
    }
    pub fn constructor_2(this: Ptr<Self>, _a0: LvalueRef<Const<std_bad_typeid>>) {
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
        field!(field!(this, __base), __vptr).write(VPtr::new(&std_bad_typeid::__VTABLE_0));
    }
    pub fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<std_bad_typeid>) {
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
        field!(field!(this, __base), __vptr).write(VPtr::new(&std_bad_typeid::__VTABLE_0));
    }
    pub fn constructor_1(this: Ptr<Self>) {
        std_exception::constructor_1(field_ptr!(this, __base));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
        field!(field!(this, __base), __vptr).write(VPtr::new(&std_bad_typeid::__VTABLE_0));
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_plus_void_ {}
impl std_plus_void_ {
    pub fn operator_call_1_long_ref_long_ref(
        this: LvalueRef<Const<Self>>,
        a: LvalueRef<i64>,
        b: LvalueRef<i64>,
    ) -> i64 {
        let this = this.const_cast();
        let a = a.as_pointer();
        let b = b.as_pointer();
        return { a.read() } + { b.read() };
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_minus_void_ {}
impl std_minus_void_ {
    pub fn operator_call_1_long_ref_long_ref(
        this: LvalueRef<Const<Self>>,
        a: LvalueRef<i64>,
        b: LvalueRef<i64>,
    ) -> i64 {
        let this = this.const_cast();
        let a = a.as_pointer();
        let b = b.as_pointer();
        return { a.read() } - { b.read() };
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_multiplies_void_ {}
impl std_multiplies_void_ {
    pub fn operator_call_1_long_ref_long_ref(
        this: LvalueRef<Const<Self>>,
        a: LvalueRef<i64>,
        b: LvalueRef<i64>,
    ) -> i64 {
        let this = this.const_cast();
        let a = a.as_pointer();
        let b = b.as_pointer();
        return { a.read() } * { b.read() };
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
        return libcc2rs::is_lt({
            StrongOrdering::from(
                (*a.upgrade().deref()).compare_chars((*b.upgrade().deref()).chars()),
            )
        });
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_less_std_type_index_ {}
impl std_less_std_type_index_ {
    pub fn operator_call(
        this: LvalueRef<Const<Self>>,
        a: LvalueRef<Const<std_type_index>>,
        b: LvalueRef<Const<std_type_index>>,
    ) -> bool {
        let this = this.const_cast();
        let a = a.const_cast();
        let b = b.const_cast();
        return {
            std_type_index::operator_lt(LvalueRef::bind((a).clone()), LvalueRef::bind((b).clone()))
        };
    }
}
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
pub struct std___cpp2rust_mapped {}pub fn __cpp2rust_new_node_3 ( allocator: LvalueRef<Const<CxxAllocator<(Value<Vec<i8>>, Value<Op>)> >>, args_1: RvalueRef<std___cpp2rust_mapped >, args_2: RvalueRef<Vec<i8> >, ) -> Ptr< std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op__ >{
    let allocator = allocator.const_cast();
    let args_1 = args_1.as_pointer();
    let args_2 = args_2.as_pointer();
    {
        return {
            let __p = Ptr::alloc(<std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op__  as ZeroInitialization>::zero_init());
            std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op__::constructor_2_1(__p.clone(), {  *args_1.upgrade().deref()   }, RvalueRef::bind((args_2 ).clone() )) ;
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}pub fn __cpp2rust_new_node_4 ( allocator: LvalueRef<Const<CxxAllocator<(Value<Vec<i8>>, Value<i32>)> >>, args_1: RvalueRef<std___cpp2rust_mapped >, args_2: RvalueRef<Vec<i8> >, ) -> Ptr< std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__ >{
    let allocator = allocator.const_cast();
    let args_1 = args_1.as_pointer();
    let args_2 = args_2.as_pointer();
    {
        return {
            let __p = Ptr::alloc(<std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__  as ZeroInitialization>::zero_init());
            std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__::constructor_2_1(__p.clone(), {  *args_1.upgrade().deref()   }, RvalueRef::bind((args_2 ).clone() )) ;
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}pub fn __cpp2rust_new_node_5 ( allocator: LvalueRef<Const<CxxAllocator<(Value<std_type_index>, Value<std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr__>)> >>, args_1: RvalueRef<std___cpp2rust_mapped >, args_2: RvalueRef<std_type_index >, ) -> Ptr< std___cpp2rust_tree_node_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr____ >{
    let allocator = allocator.const_cast();
    let args_1 = args_1.as_pointer();
    let args_2 = args_2.as_pointer();
    {
        return {
            let __p = Ptr::alloc(<std___cpp2rust_tree_node_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr____  as ZeroInitialization>::zero_init());
            std___cpp2rust_tree_node_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr____::constructor_2_1(__p.clone(), {  *args_1.upgrade().deref()   }, RvalueRef::bind((args_2 ).clone() )) ;
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}pub fn __cpp2rust_new_node_6 ( allocator: LvalueRef<Const<CxxAllocator<(Value<Vec<i8>>, Value<Op>)> >>, args: LvalueRef<Const<(Value<Vec<i8>>, Value<Op>) >>, ) -> Ptr< std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op__ >{
    let allocator = allocator.const_cast();
    let args = args.const_cast();
    {
        return {
            let __p = Ptr::alloc(<std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op__  as ZeroInitialization>::zero_init());
            std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op__::constructor_1_2(__p.clone(), LvalueRef::bind((args ).clone() )) ;
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}pub fn __cpp2rust_new_node_7 ( allocator: LvalueRef<Const<CxxAllocator<(Value<Vec<i8>>, Value<Op>)> >>, args: RvalueRef<(Value<Vec<i8>>, Value<Op>) >, ) -> Ptr< std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op__ >{
    let allocator = allocator.const_cast();
    let args = args.as_pointer();
    {
        return {
            let __p = Ptr::alloc(<std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op__  as ZeroInitialization>::zero_init());
            std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op__::constructor_1_3(__p.clone(), RvalueRef::bind((args ).clone() )) ;
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}pub fn __cpp2rust_new_node_8 ( allocator: LvalueRef<Const<CxxAllocator<(Value<Vec<i8>>, Value<i32>)> >>, args: LvalueRef<Const<(Value<Vec<i8>>, Value<i32>) >>, ) -> Ptr< std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__ >{
    let allocator = allocator.const_cast();
    let args = args.const_cast();
    {
        return {
            let __p = Ptr::alloc(<std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__  as ZeroInitialization>::zero_init());
            std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__::constructor_1_2(__p.clone(), LvalueRef::bind((args ).clone() )) ;
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}pub fn __cpp2rust_new_node_9 ( allocator: LvalueRef<Const<CxxAllocator<(Value<Vec<i8>>, Value<i32>)> >>, args: RvalueRef<(Value<Vec<i8>>, Value<i32>) >, ) -> Ptr< std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__ >{
    let allocator = allocator.const_cast();
    let args = args.as_pointer();
    {
        return {
            let __p = Ptr::alloc(<std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__  as ZeroInitialization>::zero_init());
            std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__::constructor_1_3(__p.clone(), RvalueRef::bind((args ).clone() )) ;
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}pub fn __cpp2rust_new_node_10 ( allocator: LvalueRef<Const<CxxAllocator<(Value<std_type_index>, Value<std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr__>)> >>, args: LvalueRef<Const<(Value<std_type_index>, Value<std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr__>) >>, ) -> Ptr< std___cpp2rust_tree_node_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr____ >{
    let allocator = allocator.const_cast();
    let args = args.const_cast();
    {
        return {
            let __p = Ptr::alloc(<std___cpp2rust_tree_node_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr____  as ZeroInitialization>::zero_init());
            std___cpp2rust_tree_node_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr____::constructor_1_2(__p.clone(), LvalueRef::bind((args ).clone() )) ;
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}pub fn __cpp2rust_new_node_11 ( allocator: LvalueRef<Const<CxxAllocator<(Value<std_type_index>, Value<std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr__>)> >>, args: RvalueRef<(Value<std_type_index>, Value<std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr__>) >, ) -> Ptr< std___cpp2rust_tree_node_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr____ >{
    let allocator = allocator.const_cast();
    let args = args.as_pointer();
    {
        return {
            let __p = Ptr::alloc(<std___cpp2rust_tree_node_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr____  as ZeroInitialization>::zero_init());
            std___cpp2rust_tree_node_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr____::constructor_1_3(__p.clone(), RvalueRef::bind((args ).clone() )) ;
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_delete_12(
    allocator: LvalueRef<Const<CxxAllocator<(Value<Vec<i8>>, Value<Op>)>>>,
    mut object : Ptr< std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op__ >,
) {
    let allocator = allocator.const_cast();
    {
        {
            let __p = (object).clone();
            if !__p.is_null() {
                Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
                __p.delete();
            }
        };
    }
}
pub fn __cpp2rust_delete_13(
    allocator: LvalueRef<Const<CxxAllocator<(Value<Vec<i8>>, Value<i32>)>>>,
    mut object : Ptr< std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__ >,
) {
    let allocator = allocator.const_cast();
    {
        {
            let __p = (object).clone();
            if !__p.is_null() {
                Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
                __p.delete();
            }
        };
    }
}
pub fn __cpp2rust_delete_14(
    allocator: LvalueRef<Const<CxxAllocator<(Value<std_type_index>, Value<std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr__>)> >>,
    mut object : Ptr< std___cpp2rust_tree_node_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr____ >,
) {
    let allocator = allocator.const_cast();
    {
        {
            let __p = (object).clone();
            if !__p.is_null() {
                Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
                __p.delete();
            }
        };
    }
}
pub fn __cpp2rust_copied_15(
    __return: Ptr<CxxAllocator<(Value<Vec<i8>>, Value<Op>)>>,
    allocator: LvalueRef<Const<CxxAllocator<(Value<Vec<i8>>, Value<Op>)>>>,
) {
    let allocator = allocator.const_cast();
    {
        __return.write(CxxAllocator::zero_init());
        return;
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_copied_16(
    __return: Ptr<CxxAllocator<(Value<Vec<i8>>, Value<i32>)>>,
    allocator: LvalueRef<Const<CxxAllocator<(Value<Vec<i8>>, Value<i32>)>>>,
) {
    let allocator = allocator.const_cast();
    {
        __return.write(CxxAllocator::zero_init());
        return;
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_copied_17(
    __return: Ptr< CxxAllocator<(Value<std_type_index>, Value<std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr__>)> >,
    allocator: LvalueRef<Const<CxxAllocator<(Value<std_type_index>, Value<std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr__>)> >>,
) {
    let allocator = allocator.const_cast();
    {
        __return.write(CxxAllocator::zero_init());
        return;
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_same_allocator_18(
    a: LvalueRef<Const<CxxAllocator<(Value<Vec<i8>>, Value<Op>)>>>,
    b: LvalueRef<Const<CxxAllocator<(Value<Vec<i8>>, Value<Op>)>>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    {
        return true;
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_same_allocator_19(
    a: LvalueRef<Const<CxxAllocator<(Value<Vec<i8>>, Value<i32>)>>>,
    b: LvalueRef<Const<CxxAllocator<(Value<Vec<i8>>, Value<i32>)>>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    {
        return true;
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_same_allocator_20(
    a: LvalueRef<Const<CxxAllocator<(Value<std_type_index>, Value<std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr__>)> >>,
    b: LvalueRef<Const<CxxAllocator<(Value<std_type_index>, Value<std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr__>)> >>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    {
        return true;
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_takes_memory_21(
    a: LvalueRef<Const<CxxAllocator<(Value<Vec<i8>>, Value<Op>)>>>,
    b: LvalueRef<Const<CxxAllocator<(Value<Vec<i8>>, Value<Op>)>>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    {
        return true;
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_takes_memory_22(
    a: LvalueRef<Const<CxxAllocator<(Value<Vec<i8>>, Value<i32>)>>>,
    b: LvalueRef<Const<CxxAllocator<(Value<Vec<i8>>, Value<i32>)>>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    {
        return true;
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_takes_memory_23(
    a: LvalueRef<Const<CxxAllocator<(Value<std_type_index>, Value<std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr__>)> >>,
    b: LvalueRef<Const<CxxAllocator<(Value<std_type_index>, Value<std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr__>)> >>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    {
        return true;
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_move_allocator_24(
    allocator: LvalueRef<CxxAllocator<(Value<Vec<i8>>, Value<Op>)>>,
    other: LvalueRef<CxxAllocator<(Value<Vec<i8>>, Value<Op>)>>,
) {
    let allocator = allocator.as_pointer();
    let other = other.as_pointer();
    {}
}
pub fn __cpp2rust_move_allocator_25(
    allocator: LvalueRef<CxxAllocator<(Value<Vec<i8>>, Value<i32>)>>,
    other: LvalueRef<CxxAllocator<(Value<Vec<i8>>, Value<i32>)>>,
) {
    let allocator = allocator.as_pointer();
    let other = other.as_pointer();
    {}
}
pub fn __cpp2rust_move_allocator_26(
    allocator: LvalueRef<CxxAllocator<(Value<std_type_index>, Value<std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr__>)> >,
    other: LvalueRef<CxxAllocator<(Value<std_type_index>, Value<std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr__>)> >,
) {
    let allocator = allocator.as_pointer();
    let other = other.as_pointer();
    {}
}
pub fn __cpp2rust_copy_allocator_27(
    allocator: LvalueRef<CxxAllocator<(Value<Vec<i8>>, Value<Op>)>>,
    other: LvalueRef<Const<CxxAllocator<(Value<Vec<i8>>, Value<Op>)>>>,
) {
    let allocator = allocator.as_pointer();
    let other = other.const_cast();
    {}
}
pub fn __cpp2rust_copy_allocator_28(
    allocator: LvalueRef<CxxAllocator<(Value<Vec<i8>>, Value<i32>)>>,
    other: LvalueRef<Const<CxxAllocator<(Value<Vec<i8>>, Value<i32>)>>>,
) {
    let allocator = allocator.as_pointer();
    let other = other.const_cast();
    {}
}
pub fn __cpp2rust_copy_allocator_29(
    allocator: LvalueRef<CxxAllocator<(Value<std_type_index>, Value<std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr__>)> >,
    other: LvalueRef<Const<CxxAllocator<(Value<std_type_index>, Value<std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr__>)> >>,
) {
    let allocator = allocator.as_pointer();
    let other = other.const_cast();
    {}
}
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
    pub fn constructor_3(this: Ptr<Self>, mut chars: Ptr<i8>, mut n: usize) {
        field!(this, data_).write((chars).clone());
        field!(this, size_).write(n);
    }
    pub fn size(this: LvalueRef<Const<Self>>) -> usize {
        let this = this.const_cast();
        return field!(this, size_).read();
    }
    pub fn data(this: LvalueRef<Const<Self>>) -> Ptr<i8> {
        let this = this.const_cast();
        return field!(this, data_).cloned();
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Memberwise)]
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
    pub fn constructor_3(this: Ptr<Self>, _a0: LvalueRef<Const<std_logic_error>>) {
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
    pub fn constructor_4(this: Ptr<Self>, _a0: RvalueRef<std_logic_error>) {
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
    pub fn what(this: LvalueRef<Const<Self>>) -> Ptr<i8> {
        let this = this.const_cast();
        return field_ref!(this, __what).decay();
    }
}
impl Destructible for std_logic_error {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        field!(field!(this, __base), __vptr).write(VPtr::new(&std_logic_error::__VTABLE_0));
        Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __what)));
        Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
    }
    fn delete_object(this: Ptr<Self>) {
        Self::delete_virtual(this)
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[virtual_delete]
#[memberwise(copy_assign, move_assign)]
#[byte_size(40)]
pub struct std_invalid_argument {
    #[offset(0)]
    #[byte_size(40)]
    pub __base: std_logic_error,
}
impl std_invalid_argument {
    const __VTABLE_0: std_exception_VTable = std_exception_VTable {
        __type: TypeInfo::of::<std_invalid_argument>(c"St16invalid_argument"),
        __cast: |__this, __type| {
            let __p = (__this)
                .derived_ptr::<std_logic_error>(offset_of_field!(std_logic_error, __base))
                .derived_ptr::<std_invalid_argument>(offset_of_field!(
                    std_invalid_argument,
                    __base
                ));
            if __type == ::std::any::TypeId::of::<()>() {
                return Some(Box::new(__p.to_any().clone()));
            }
            if __type == ::std::any::TypeId::of::<std_invalid_argument>() {
                return Some(Box::new(__p.clone()));
            }
            if __type == ::std::any::TypeId::of::<std_logic_error>() {
                return Some(Box::new(
                    (__p).map_non_null(|__p| field_ptr!(__p, __base)).clone(),
                ));
            }
            None
        },
        __delete: |__this| {
            let __p = (__this)
                .derived_ptr::<std_logic_error>(offset_of_field!(std_logic_error, __base))
                .derived_ptr::<std_invalid_argument>(offset_of_field!(
                    std_invalid_argument,
                    __base
                ));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
            __p.delete();
        },
        __destroy: |__this| {
            let __p = (__this)
                .derived_ptr::<std_logic_error>(offset_of_field!(std_logic_error, __base))
                .derived_ptr::<std_invalid_argument>(offset_of_field!(
                    std_invalid_argument,
                    __base
                ));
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
impl std_invalid_argument {
    fn delete_virtual(__p: Ptr<std_invalid_argument>) {
        let __p = (__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base));
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl std_invalid_argument {
    fn destroy_virtual(this: LvalueRef<std_invalid_argument>) {
        let __p = this.as_pointer();
        let __p = (__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base));
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl std_invalid_argument {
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
            .write(VPtr::new(&std_invalid_argument::__VTABLE_0));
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
            .write(VPtr::new(&std_invalid_argument::__VTABLE_0));
    }
    pub fn constructor_4(this: Ptr<Self>, _a0: LvalueRef<Const<std_invalid_argument>>) {
        let _a0 = _a0.const_cast();
        std_logic_error::constructor_3(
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
            .write(VPtr::new(&std_invalid_argument::__VTABLE_0));
    }
    pub fn constructor_5(this: Ptr<Self>, _a0: RvalueRef<std_invalid_argument>) {
        let _a0 = _a0.as_pointer();
        std_logic_error::constructor_4(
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
            .write(VPtr::new(&std_invalid_argument::__VTABLE_0));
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
        std_logic_error::constructor_3(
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
        std_logic_error::constructor_4(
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
        std_logic_error::constructor_3(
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
        std_logic_error::constructor_4(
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
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(40)]
pub struct std_runtime_error {
    #[offset(0)]
    #[byte_size(8)]
    pub __base: std_exception,
    #[offset(8)]
    #[byte_size(32)]
    __what: Vec<i8>,
}
impl std_runtime_error {
    const __VTABLE_0: std_exception_VTable = std_exception_VTable {
        __type: TypeInfo::of::<std_runtime_error>(c"St13runtime_error"),
        __cast: |__this, __type| {
            let __p = (__this)
                .derived_ptr::<std_runtime_error>(offset_of_field!(std_runtime_error, __base));
            if __type == ::std::any::TypeId::of::<()>() {
                return Some(Box::new(__p.to_any().clone()));
            }
            if __type == ::std::any::TypeId::of::<std_runtime_error>() {
                return Some(Box::new(__p.clone()));
            }
            None
        },
        __delete: |__this| {
            let __p = (__this)
                .derived_ptr::<std_runtime_error>(offset_of_field!(std_runtime_error, __base));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
            __p.delete();
        },
        __destroy: |__this| {
            let __p = (__this)
                .derived_ptr::<std_runtime_error>(offset_of_field!(std_runtime_error, __base));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        what: |__this| {
            std_runtime_error::what(LvalueRef::bind(
                (__this.const_cast())
                    .derived_ptr::<std_runtime_error>(offset_of_field!(std_runtime_error, __base)),
            ))
        },
    };
    pub fn what_virtual(this: LvalueRef<Const<std_runtime_error>>) -> Ptr<i8> {
        std_exception::what_virtual(LvalueRef::bind(
            (this.const_cast()).map_non_null(|__p| field_ptr!(__p, __base)),
        ))
    }
}
impl std_runtime_error {
    fn delete_virtual(__p: Ptr<std_runtime_error>) {
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl std_runtime_error {
    fn destroy_virtual(this: LvalueRef<std_runtime_error>) {
        let __p = this.as_pointer();
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl std_runtime_error {
    pub fn constructor_1(this: Ptr<Self>, what: LvalueRef<Const<Vec<i8>>>) {
        let what = what.const_cast();
        std_exception::constructor_1(field_ptr!(this, __base));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
        field!(field!(this, __base), __vptr).write(VPtr::new(&std_runtime_error::__VTABLE_0));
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
        field!(field!(this, __base), __vptr).write(VPtr::new(&std_runtime_error::__VTABLE_0));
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
    pub fn constructor_3(this: Ptr<Self>, _a0: LvalueRef<Const<std_runtime_error>>) {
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
        field!(field!(this, __base), __vptr).write(VPtr::new(&std_runtime_error::__VTABLE_0));
        field!(this, __what).write(((*_a0.upgrade().deref()).__what).clone());
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __what)));
            }
        });
    }
    pub fn constructor_4(this: Ptr<Self>, _a0: RvalueRef<std_runtime_error>) {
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
        field!(field!(this, __base), __vptr).write(VPtr::new(&std_runtime_error::__VTABLE_0));
        field!(this, __what)
            .write(field!(_a0, __what).with_mut(|__v: &mut Vec<i8>| __v.take_chars()));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __what)));
            }
        });
    }
    pub fn what(this: LvalueRef<Const<Self>>) -> Ptr<i8> {
        let this = this.const_cast();
        return field_ref!(this, __what).decay();
    }
}
impl Destructible for std_runtime_error {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        field!(field!(this, __base), __vptr).write(VPtr::new(&std_runtime_error::__VTABLE_0));
        Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __what)));
        Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
    }
    fn delete_object(this: Ptr<Self>) {
        Self::delete_virtual(this)
    }
}
pub fn __cpp2rust_locale_lock_32() -> LvalueRef<bool> {
    return LvalueRef::bind(locked_33.with(|v| v.as_pointer()));
}
thread_local!(
    pub static none_34: Value<i32> = Rc::new(RefCell::new(0));
);
thread_local!(
    pub static ctype_35: Value<i32> = Rc::new(RefCell::new(1));
);
thread_local!(
    pub static numeric_36: Value<i32> = Rc::new(RefCell::new(1 << 1));
);
thread_local!(
    pub static collate_37: Value<i32> = Rc::new(RefCell::new(1 << 2));
);
thread_local!(
    pub static time_38: Value<i32> = Rc::new(RefCell::new(1 << 3));
);
thread_local!(
    pub static monetary_39: Value<i32> = Rc::new(RefCell::new(1 << 4));
);
thread_local!(
    pub static messages_40: Value<i32> = Rc::new(RefCell::new(1 << 5));
);
thread_local!(
    pub static all_41: Value<i32> = Rc::new(RefCell::new((1 << 6) - 1));
);
#[derive(TypeTraits, CppRecord)]
#[byte_size(16)]
pub struct std_locale_facet {
    #[offset(0)]
    #[byte_size(8)]
    pub __vptr: VPtr<std_locale_facet_VTable>,
    #[offset(8)]
    references_: usize,
}
pub struct std_locale_facet_VTable {
    pub __type: TypeInfo,
    pub __cast: fn(Ptr<std_locale_facet>, ::std::any::TypeId) -> Option<Box<dyn ::std::any::Any>>,
    pub __delete: fn(Ptr<std_locale_facet>),
    pub __destroy: fn(Ptr<std_locale_facet>),
}
impl std_locale_facet {
    const __VTABLE_0: std_locale_facet_VTable = std_locale_facet_VTable {
        __type: TypeInfo::of::<std_locale_facet>(c"NSt6locale5facetE"),
        __cast: |__this, __type| {
            let __p = __this;
            if __type == ::std::any::TypeId::of::<()>() {
                return Some(Box::new(__p.to_any().clone()));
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
    };
}
impl std_locale_facet {
    fn delete_virtual(__p: Ptr<std_locale_facet>) {
        let __p = __p.clone();
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl std_locale_facet {
    fn destroy_virtual(this: LvalueRef<std_locale_facet>) {
        let __p = this.as_pointer();
        let __p = __p.clone();
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl std_locale_facet {
    fn constructor_2(this: Ptr<Self>, mut references: usize) {
        field!(this, __vptr).write(VPtr::new(&std_locale_facet::__VTABLE_0));
        field!(this, references_).write(if references != 0_usize { 1 } else { 0 } as usize);
    }
}
impl Destructible for std_locale_facet {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        field!(this, __vptr).write(VPtr::new(&std_locale_facet::__VTABLE_0));
    }
    fn delete_object(this: Ptr<Self>) {
        Self::delete_virtual(this)
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(4)]
pub struct std_locale___category {
    #[offset(0)]
    pub value: i32,
}
#[derive(TypeTraits, CppRecord, Destructible, TriviallyDestructible)]
#[byte_size(16)]
pub struct std_locale_id {
    #[offset(0)]
    index_: usize,
    #[offset(8)]
    category_: i32,
}
impl std_locale_id {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn constructor_2(this: Ptr<Self>, mut category: std_locale___category) {
        field!(this, index_).write(0_usize);
        field!(this, category_).write(category.value);
    }
    pub fn __index(this: LvalueRef<Const<Self>>) -> usize {
        let this = this.const_cast();
        object!(
            lock,
            std___cpp2rust_lock::constructor_1(LvalueRef::bind(
                ({ __cpp2rust_locale_lock_32() }).as_pointer()
            ))
        );
        if field!(this, index_).read() == 0_usize {
            field!(this, index_)
                .write({ *(*last_42.with(Value::clone).borrow_mut()).prefix_inc() });
        }
        return field!(this, index_).read();
    }
    pub fn __get_category(this: LvalueRef<Const<Self>>) -> i32 {
        let this = this.const_cast();
        return field!(this, category_).read();
    }
}
impl Default for std_locale_id {
    fn default() -> Self {
        {
            std_locale_id {
                index_: 0_usize,
                category_: (0 as i32),
            }
        }
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord)]
#[byte_size(8)]
pub struct std_locale {
    #[offset(0)]
    #[byte_size(8)]
    impl__: Ptr<std___cpp2rust_locale_impl>,
}
impl std_locale {
    pub fn constructor_1(this: Ptr<Self>) {
        let _noexcept = ::libcc2rs::NoExcept::new();
        field!(this, impl__).write(Ptr::<std___cpp2rust_locale_impl>::null());
        let global: Ptr<std_locale> = ({ __cpp2rust_global_locale_43() }).as_pointer();
        object!(
            lock,
            std___cpp2rust_lock::constructor_1(LvalueRef::bind(
                ({ __cpp2rust_locale_lock_32() }).as_pointer()
            ))
        );
        field!(this, impl__).write(field!(global, impl__).cloned());
        {
            let __p = field_ptr!(field!(this, impl__).cloned(), references);
            let __a = 1_usize;
            ::libcc2rs::atomic_update(__p, |__v: usize| __v.wrapping_add(__a));
        };
    }
    pub fn constructor_2(this: Ptr<Self>, other: LvalueRef<Const<std_locale>>) {
        let other = other.const_cast();
        field!(this, impl__).write(field!(other, impl__).cloned());
        {
            let __p = field_ptr!(field!(this, impl__).cloned(), references);
            let __a = 1_usize;
            ::libcc2rs::atomic_update(__p, |__v: usize| __v.wrapping_add(__a));
        };
    }
    pub fn constructor_3(this: Ptr<Self>, mut name: Ptr<i8>) {
        field!(this, impl__).write({ std___cpp2rust_locale_impl::make((name).clone()) });
    }
    pub fn constructor_4(this: Ptr<Self>, name: LvalueRef<Const<Vec<i8>>>) {
        let name = name.const_cast();
        std_locale::constructor_3(this.clone(), name.decay());
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(this.clone()));
            }
        });
    }
    pub fn constructor_5(
        this: Ptr<Self>,
        other: LvalueRef<Const<std_locale>>,
        mut name: Ptr<i8>,
        mut categories: i32,
    ) {
        let other = other.const_cast();
        {
            temporary!(__tmp_6: Value<std_locale > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            std_locale::constructor_7(
                this.clone(),
                LvalueRef::bind((other).clone()),
                LvalueRef::bind(temporary!(
                    __tmp_6,
                    std_locale::constructor_3(__tmp_6.as_pointer(), (name).clone())
                )),
                categories,
            )
        };
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(this.clone()));
            }
        });
    }
    pub fn constructor_6(
        this: Ptr<Self>,
        other: LvalueRef<Const<std_locale>>,
        name: LvalueRef<Const<Vec<i8>>>,
        mut categories: i32,
    ) {
        let other = other.const_cast();
        let name = name.const_cast();
        std_locale::constructor_5(
            this.clone(),
            LvalueRef::bind((other).clone()),
            name.decay(),
            categories,
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(this.clone()));
            }
        });
    }
    pub fn constructor_7(
        this: Ptr<Self>,
        other: LvalueRef<Const<std_locale>>,
        one: LvalueRef<Const<std_locale>>,
        mut categories: i32,
    ) {
        let other = other.const_cast();
        let one = one.const_cast();
        field!(this, impl__).write({
            let __p = Ptr::alloc(<std___cpp2rust_locale_impl as ZeroInitialization>::zero_init());
            std___cpp2rust_locale_impl::constructor_2(
                __p.clone(),
                LvalueRef::bind(field!(other, impl__).cloned()),
            );
            __p
        });
        {
            std___cpp2rust_locale_impl::replace(
                LvalueRef::bind(field!(this, impl__).cloned()),
                LvalueRef::bind(field!(one, impl__).cloned()),
                categories,
            )
        };
    }
}
impl CopyAssignable for std_locale {
    fn copy_assign(this: LvalueRef<Self>, src: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        std_locale::copy_assign(this.clone(), LvalueRef::bind(src.const_cast()));
        this
    }
}
impl MoveAssignable for std_locale {
    fn move_assign(this: LvalueRef<Self>, src: RvalueRef<Self>) -> LvalueRef<Self> {
        std_locale::copy_assign(this.clone(), LvalueRef::bind(src.as_pointer()));
        this
    }
}
pub fn __cpp2rust_is_classic_44(name: LvalueRef<Const<Vec<i8>>>) -> bool {
    let name = name.const_cast();
    return ((Ptr::<i8>::from_string_literal(b"C")).with_c_str(|__s| {
        (*name.upgrade().deref())[..(*name.upgrade().deref()).len().saturating_sub(1)] == *__s
    })) || ((Ptr::<i8>::from_string_literal(b"POSIX")).with_c_str(|__s| {
        (*name.upgrade().deref())[..(*name.upgrade().deref()).len().saturating_sub(1)] == *__s
    }));
}
#[derive(TypeTraits, CppRecord)]
#[byte_size(24)]
pub struct std___cpp2rust_c_locale {
    #[offset(0)]
    #[byte_size(8)]
    locale_: Ptr<CLocale>,
    #[offset(8)]
    #[byte_size(8)]
    old_: Ptr<CLocale>,
    #[offset(16)]
    is_valid_: bool,
}
impl std___cpp2rust_c_locale {
    pub fn constructor_1(this: Ptr<Self>, mut category: i32, name: LvalueRef<Const<Vec<i8>>>) {
        let name = name.const_cast();
        field!(this, locale_).write(Ptr::<CLocale>::null());
        field!(this, old_).write(libcc2rs::c_uselocale(Ptr::<CLocale>::null()));
        field!(this, is_valid_).write(true);
        if (field!(this, old_).cloned() == (<Ptr<CLocale>>::from_int((-1_i64) as usize)))
            && ({
                let mut __tmp_7 = { libcc2rs::c_setlocale(category, Ptr::<i8>::null()) };
                (__tmp_7).with_c_str(|__s| {
                    (*name.upgrade().deref())[..(*name.upgrade().deref()).len().saturating_sub(1)]
                        == *__s
                })
            })
        {
            return;
        }
        let __rhs = libcc2rs::c_duplocale(field!(this, old_).cloned());
        field!(this, locale_).write(__rhs);
        let mut changed: Ptr<CLocale> = libcc2rs::c_newlocale(
            if category == 6 {
                (((((((((((1 << 0) | (1 << 1)) | (1 << 2)) | (1 << 3)) | (1 << 4)) | (1 << 5))
                    | (1 << 7))
                    | (1 << 8))
                    | (1 << 9))
                    | (1 << 10))
                    | (1 << 11))
                    | (1 << 12)
            } else {
                1 << category
            },
            name.decay(),
            field!(this, locale_).cloned(),
        );
        field!(this, is_valid_).write(!((changed).is_null()));
        if field!(this, is_valid_).read() {
            field!(this, locale_).write((changed).clone());
        }
        libcc2rs::c_uselocale(field!(this, locale_).cloned());
    }
    pub fn is_valid(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.const_cast();
        return field!(this, is_valid_).read();
    }
}
impl Destructible for std___cpp2rust_c_locale {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        if !((field!(this, locale_).cloned()).is_null()) {
            libcc2rs::c_uselocale(field!(this, old_).cloned());
            libcc2rs::c_freelocale(field!(this, locale_).cloned());
        }
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Trivial)]
#[byte_size(16)]
pub struct std___cpp2rust_locale_facet {
    #[offset(0)]
    #[byte_size(8)]
    pub facet: Ptr<std_locale_facet>,
    #[offset(8)]
    pub category: i32,
    #[offset(12)]
    pub is_made: bool,
}
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
#[byte_size(64)]
pub struct std___cpp2rust_locale_impl {
    #[offset(0)]
    pub references: usize,
    #[offset(8)]
    pub is_named: bool,
    #[offset(16)]
    #[byte_size(24)]
    pub facets: CxxVector<std___cpp2rust_locale_facet>,
    #[offset(40)]
    #[byte_size(24)]
    pub names: CxxVector<Vec<i8>>,
}
impl std___cpp2rust_locale_impl {
    pub fn constructor_1(this: Ptr<Self>, name: LvalueRef<Const<Vec<i8>>>) {
        let name = name.const_cast();
        field!(this, references).write(1_usize);
        field!(this, is_named).write(true);
        CxxVector::construct(field_ptr!(this, facets), (64_usize,));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, facets)));
            }
        });
        CxxVector::construct(
            field_ptr!(this, names),
            (7_usize, ((name).clone()).bind_lvalue_const()),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, names)));
            }
        });
    }
    pub fn constructor_2(this: Ptr<Self>, other: LvalueRef<Const<std___cpp2rust_locale_impl>>) {
        let other = other.const_cast();
        field!(this, references).write(1_usize);
        field!(this, is_named).write(field!(other, is_named).read());
        CxxVector::construct(field_ptr!(this, facets), ());
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, facets)));
            }
        });
        CxxVector::construct(
            field_ptr!(this, names),
            ((field_ptr!(other, names)).bind_lvalue_const(),),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, names)));
            }
        });
        object!(
            lock,
            std___cpp2rust_lock::constructor_1(LvalueRef::bind(
                ({ __cpp2rust_locale_lock_32() }).as_pointer()
            ))
        );
        CopyAssignable::copy_assign(
            (field_ptr!(this, facets)).bind_lvalue(),
            (field_ptr!(other, facets)).bind_lvalue_const(),
        )
        .as_pointer();
        {
            let __begin2: Value<RandomAccessIterator<std___cpp2rust_locale_facet>> =
                Rc::new(RefCell::new(((*this.upgrade().deref()).facets).begin()));
            let __end2: Value<RandomAccessIterator<std___cpp2rust_locale_facet>> =
                Rc::new(RefCell::new(((*this.upgrade().deref()).facets).end()));
            'loop_: for _ in Iterator::new(
                (__begin2.as_pointer()).bind_lvalue(),
                (__end2.as_pointer()).bind_lvalue_const(),
            ) {
                let it: Ptr<std___cpp2rust_locale_facet> =
                    (Indirection::indirection((__begin2.as_pointer()).bind_lvalue_const()))
                        .as_pointer();
                {
                    std___cpp2rust_locale_impl::acquire(field!(it, facet).cloned())
                };
            }
        }
    }
    pub fn acquire(mut facet: Ptr<std_locale_facet>) {
        if !((facet).is_null()) {
            {
                let __p = field_ptr!(facet, references_);
                let __a = 1_usize;
                ::libcc2rs::atomic_update(__p, |__v: usize| __v.wrapping_add(__a));
            };
        }
    }
    pub fn release(mut facet: Ptr<std_locale_facet>) {
        if (!((facet).is_null()))
            && ({
                let __p = field_ptr!(facet, references_);
                let __a = 1_usize;
                ::libcc2rs::atomic_update(__p, |__v: usize| __v.wrapping_sub(__a)).1
            } == 0_usize)
        {
            {
                let __p = (facet).clone();
                if !__p.is_null() {
                    let __p = __p.clone();
                    let __f = __p.with(|__s| __s.__vptr).get().__delete;
                    __f(__p);
                }
            };
        }
    }
    pub fn set(
        this: LvalueRef<Self>,
        mut index: usize,
        mut facet: Ptr<std_locale_facet>,
        mut category: i32,
        mut is_made: bool,
    ) {
        let this = this.as_pointer();
        if index >= ((*this.upgrade().deref()).facets).size() {
            {
                throwing_vector_resize_45(
                    LvalueRef::bind(field_ptr!(this, facets)),
                    (index).wrapping_add(1_usize),
                )
            };
        }
        ({ std___cpp2rust_locale_impl::acquire((facet).clone()) });
        let mut old: Ptr<std_locale_facet> =
            field!({ ((*this.upgrade().deref()).facets).element(index) }, facet).cloned();
        field!({ ((*this.upgrade().deref()).facets).element(index) }, facet).write((facet).clone());
        field!(
            { ((*this.upgrade().deref()).facets).element(index) },
            category
        )
        .write(category);
        field!(
            { ((*this.upgrade().deref()).facets).element(index) },
            is_made
        )
        .write(is_made);
        {
            std___cpp2rust_locale_impl::release((old).clone())
        };
    }
    pub fn add(
        this: LvalueRef<Self>,
        mut index: usize,
        mut facet: Ptr<std_locale_facet>,
        mut category: i32,
    ) -> Ptr<std_locale_facet> {
        let this = this.as_pointer();
        {
            std___cpp2rust_locale_impl::acquire((facet).clone())
        };
        {
            object!(
                lock,
                std___cpp2rust_lock::constructor_1(LvalueRef::bind(
                    ({ __cpp2rust_locale_lock_32() }).as_pointer()
                ))
            );
            if index >= ((*this.upgrade().deref()).facets).size() {
                {
                    throwing_vector_resize_45(
                        LvalueRef::bind(field_ptr!(this, facets)),
                        (index).wrapping_add(1_usize),
                    )
                };
            }
            if (field!({ ((*this.upgrade().deref()).facets).element(index) }, facet).cloned())
                .is_null()
            {
                field!({ ((*this.upgrade().deref()).facets).element(index) }, facet)
                    .write((facet).clone());
                field!(
                    { ((*this.upgrade().deref()).facets).element(index) },
                    category
                )
                .write(category);
                field!(
                    { ((*this.upgrade().deref()).facets).element(index) },
                    is_made
                )
                .write(true);
                return facet;
            }
        }
        ({ std___cpp2rust_locale_impl::release((facet).clone()) });
        return { std___cpp2rust_locale_impl::find(LvalueRef::bind(this.clone()), index) };
    }
    pub fn find(this: LvalueRef<Const<Self>>, mut index: usize) -> Ptr<std_locale_facet> {
        let this = this.const_cast();
        object!(
            lock,
            std___cpp2rust_lock::constructor_1(LvalueRef::bind(
                ({ __cpp2rust_locale_lock_32() }).as_pointer()
            ))
        );
        return if index < ((*this.upgrade().deref()).facets).size() {
            field!({ ((*this.upgrade().deref()).facets).element(index) }, facet).cloned()
        } else {
            Ptr::<std_locale_facet>::null()
        };
    }
    pub fn replace(
        this: LvalueRef<Self>,
        other: LvalueRef<Const<std___cpp2rust_locale_impl>>,
        mut categories: i32,
    ) {
        let this = this.as_pointer();
        let other = other.const_cast();
        object!(
            copy,
            std___cpp2rust_locale_impl::constructor_2(LvalueRef::bind((other).clone()))
        );
        {
            let mut i: usize = 1_usize;
            'loop_: while i < ((*this.upgrade().deref()).facets).size() {
                'for_body: {
                    if (field!({ ((*this.upgrade().deref()).facets).element(i) }, category).read()
                        & categories)
                        != 0
                    {
                        {
                            std___cpp2rust_locale_impl::set(
                                LvalueRef::bind(this.clone()),
                                i,
                                Ptr::<std_locale_facet>::null(),
                                0 as i32,
                                false,
                            )
                        };
                    }
                }
                i.prefix_inc();
            }
        }
        {
            let mut i: usize = 1_usize;
            'loop_: while i < ((*copy.borrow()).facets).size() {
                'for_body: {
                    if (field!({ ((*copy.borrow()).facets).element(i) }, category).read()
                        & categories)
                        != 0
                    {
                        {
                            std___cpp2rust_locale_impl::set(
                                LvalueRef::bind(this.clone()),
                                i,
                                field!({ ((*copy.borrow()).facets).element(i) }, facet).cloned(),
                                field!({ ((*copy.borrow()).facets).element(i) }, category).read(),
                                field!({ ((*copy.borrow()).facets).element(i) }, is_made).read(),
                            )
                        };
                    }
                }
                i.prefix_inc();
            }
        }
        field!(this, is_named)
            .write((field!(this, is_named).read()) && (field!(other, is_named).read()));
        {
            let mut i: i32 = 0;
            'loop_: while i < 6 {
                'for_body: {
                    if (categories & (1 << i)) != 0 {
                        match ({ ((*this.upgrade().deref()).names).element(i as usize) }, {
                            ((*other.upgrade().deref()).names).element(i as usize)
                        }) {
                            (__tmp_8, __tmp_9) => {
                                __tmp_8.write({ (*__tmp_9.upgrade().deref()).clone() });
                            }
                        };
                    }
                }
                i.prefix_inc();
            }
        }
    }
    pub fn name(this: LvalueRef<Const<Self>>, __return: Ptr<Vec<i8>>) {
        let this = this.const_cast();
        let mut same: bool = true;
        {
            let __begin2: Value<RandomAccessIterator<Vec<i8>>> =
                Rc::new(RefCell::new(((*this.upgrade().deref()).names).begin()));
            let __end2: Value<RandomAccessIterator<Vec<i8>>> =
                Rc::new(RefCell::new(((*this.upgrade().deref()).names).end()));
            'loop_: for _ in Iterator::new(
                (__begin2.as_pointer()).bind_lvalue(),
                (__end2.as_pointer()).bind_lvalue_const(),
            ) {
                let it: Ptr<Vec<i8>> =
                    (Indirection::indirection((__begin2.as_pointer()).bind_lvalue_const()))
                        .const_cast();
                same = (same)
                    && ((&(*it.upgrade().deref()))
                        == (&(*({ ((*this.upgrade().deref()).names).element(0_usize) })
                            .upgrade()
                            .deref())));
            }
        }
        if (!(field!(this, is_named).read())) || (same) {
            __return.write(if field!(this, is_named).read() {
                (*({ ((*this.upgrade().deref()).names).element(0_usize) })
                    .upgrade()
                    .deref())
                .clone()
            } else {
                {
                    let mut __bytes = (Ptr::<i8>::from_string_literal(b"*")).to_c_bytes();
                    __bytes.push(0);
                    __bytes
                }
            });
            return;
        }
        let result: Value<Vec<i8>> = Rc::new(RefCell::new(vec![0]));
        let _dtor_result = DestroyGuard::new(&result);
        {
            let mut i: i32 = 0;
            'loop_: while i < 12 {
                'for_body: {
                    if i != 0 {
                        {
                            (*result.borrow_mut()).append_chars(&[';' as i8]);
                        };
                    }
                    {
                        let mut __tmp_10 = {
                            {
                                let __idx0 = (i) as usize;
                                kinds_46.with(|rc| rc.borrow()[__idx0].clone())
                            }
                        };
                        let __s = (__tmp_10).to_c_bytes();
                        (*result.borrow_mut()).append_chars(&__s);
                    };
                    {
                        (*result.borrow_mut()).append_chars(&['=' as i8]);
                    };
                    {
                        let mut __tmp_11 = {
                            (*({
                                ((*this.upgrade().deref()).names).element(if i < 6 {
                                    {
                                        let __idx0 = (i) as usize;
                                        order_47.with(|rc| rc.borrow()[__idx0])
                                    }
                                } else {
                                    6
                                }
                                    as usize)
                            })
                            .upgrade()
                            .deref())
                            .clone()
                        };
                        (*result.borrow_mut()).append_chars((__tmp_11).chars());
                    };
                }
                i.prefix_inc();
            }
        }
        __return.write((*result.borrow_mut()).take_chars());
        return;
    }
    pub fn make(mut name: Ptr<i8>) -> Ptr<std___cpp2rust_locale_impl> {
        if (name).is_null() {
            ::libcc2rs::throw(
                {
                    let __p = Ptr::alloc(<std_runtime_error as ZeroInitialization>::zero_init());
                    std_runtime_error::constructor_2(
                        __p.clone(),
                        Ptr::<i8>::from_string_literal(b"locale::locale null not valid"),
                    );
                    __p
                },
                "runtime_error",
                [
                    ("St13runtime_error", |__p| Box::new(__p)),
                    ("St9exception", |__p| {
                        Box::new((__p).map_non_null(|__p| field_ptr!(__p, __base)))
                    }),
                ],
            );
        }
        let text: Value<Vec<i8>> = Rc::new(RefCell::new({
            let mut __bytes = (name).to_c_bytes();
            __bytes.push(0);
            __bytes
        }));
        let _dtor_text = DestroyGuard::new(&text);
        let mut impl_: Ptr<std___cpp2rust_locale_impl> = {
            let __p = Ptr::alloc(<std___cpp2rust_locale_impl as ZeroInitialization>::zero_init());
            std___cpp2rust_locale_impl::constructor_1(
                __p.clone(),
                LvalueRef::bind(text.as_pointer()),
            );
            __p
        };
        if (*text.borrow()).len() <= 1 {
            object!(other, Vec<i8>, |other| {
                temporary!(__tmp_12: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                {
                    temporary!(
                        __tmp_12 = Rc::new(RefCell::new({
                            let mut __bytes = (Ptr::<i8>::from_string_literal(b"C")).to_c_bytes();
                            __bytes.push(0);
                            __bytes
                        }))
                    );
                    std___cpp2rust_locale_impl::environment(
                        other.clone(),
                        Ptr::<i8>::from_string_literal(b"LANG"),
                        LvalueRef::bind(__tmp_12.as_pointer()),
                    )
                }
            });
            object!(any, Vec<i8>, |any| {
                temporary!(__tmp_13: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                {
                    temporary!(
                        __tmp_13 = Rc::new(RefCell::new({
                            let mut __bytes = (Ptr::<i8>::from_string_literal(b"")).to_c_bytes();
                            __bytes.push(0);
                            __bytes
                        }))
                    );
                    std___cpp2rust_locale_impl::environment(
                        any.clone(),
                        Ptr::<i8>::from_string_literal(b"LC_ALL"),
                        LvalueRef::bind(__tmp_13.as_pointer()),
                    )
                }
            });
            {
                let mut i: i32 = 0;
                'loop_: while i < 7 {
                    'for_body: {
                        {
                            temporary!(__tmp_16: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                            match (
                                { ((*impl_.upgrade().deref()).names).element(i as usize) },
                                temporary!(
                                    __tmp_16,
                                    if !((*any.borrow()).len() <= 1) {
                                        (__tmp_16.as_pointer()).write((*any.borrow()).clone());
                                    } else {
                                        if i < 6 {
                                            {
                                                std___cpp2rust_locale_impl::environment(
                                                    __tmp_16.as_pointer(),
                                                    {
                                                        let __idx0 = (i) as usize;
                                                        kinds_48
                                                            .with(|rc| rc.borrow()[__idx0].clone())
                                                    },
                                                    LvalueRef::bind(other.as_pointer()),
                                                )
                                            };
                                        } else {
                                            (__tmp_16.as_pointer())
                                                .write((*other.borrow()).clone());
                                        };
                                    }
                                ),
                            ) {
                                (__tmp_14, __tmp_15) => {
                                    __tmp_14.write(
                                        __tmp_15.with_mut(|__v: &mut Vec<i8>| __v.take_chars()),
                                    );
                                }
                            }
                        };
                    }
                    i.prefix_inc();
                }
            }
        } else if (*text.borrow()).find_chars(&['=' as i8], 0_usize) != usize::MAX {
            {
                let mut i: i32 = 0;
                'loop_: while i < 6 {
                    'for_body: {
                        let mut begin: usize = {
                            temporary!(__tmp_17: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                            (*text.borrow()).find_chars(
                                (*temporary!(
                                    __tmp_17 = Rc::new(RefCell::new({
                                        let mut __tmp2 = {
                                            let mut __bytes = ({
                                                let __idx0 = (i) as usize;
                                                kinds_48.with(|rc| rc.borrow()[__idx0].clone())
                                            })
                                            .to_c_bytes();
                                            __bytes.push(0);
                                            __bytes
                                        };
                                        __tmp2.pop();
                                        (Ptr::<i8>::from_string_literal(b"="))
                                            .with_c_str(|__s| __tmp2.extend_from_slice(__s));
                                        __tmp2.push(0);
                                        __tmp2
                                    }))
                                )
                                .upgrade()
                                .deref())
                                .chars(),
                                0_usize,
                            )
                        };
                        if begin != usize::MAX {
                            begin = ((*text.borrow()).find_chars(&['=' as i8], begin))
                                .wrapping_add(1_usize);
                            let mut end: usize = (*text.borrow()).find_chars(&[';' as i8], begin);
                            {
                                temporary!(__tmp_20: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                                match (
                                    { ((*impl_.upgrade().deref()).names).element(i as usize) },
                                    temporary!(__tmp_20, {
                                        throwing_basic_string_substr_49(
                                            __tmp_20.as_pointer(),
                                            LvalueRef::bind(text.as_pointer()),
                                            begin,
                                            if end == usize::MAX {
                                                usize::MAX
                                            } else {
                                                (end).wrapping_sub(begin)
                                            },
                                        )
                                    }),
                                ) {
                                    (__tmp_18, __tmp_19) => {
                                        __tmp_18.write(
                                            __tmp_19.with_mut(|__v: &mut Vec<i8>| __v.take_chars()),
                                        );
                                    }
                                }
                            };
                        }
                    }
                    i.prefix_inc();
                }
            }
            match ({ ((*impl_.upgrade().deref()).names).element(6_usize) }, {
                ((*impl_.upgrade().deref()).names).element(0_usize)
            }) {
                (__tmp_21, __tmp_22) => {
                    __tmp_21.write({ (*__tmp_22.upgrade().deref()).clone() });
                }
            };
        }
        {
            let __begin2: Value<RandomAccessIterator<Vec<i8>>> =
                Rc::new(RefCell::new(((*impl_.upgrade().deref()).names).begin()));
            let __end2: Value<RandomAccessIterator<Vec<i8>>> =
                Rc::new(RefCell::new(((*impl_.upgrade().deref()).names).end()));
            'loop_: for _ in Iterator::new(
                (__begin2.as_pointer()).bind_lvalue(),
                (__end2.as_pointer()).bind_lvalue_const(),
            ) {
                let it: Ptr<Vec<i8>> =
                    (Indirection::indirection((__begin2.as_pointer()).bind_lvalue_const()))
                        .as_pointer();
                if { __cpp2rust_is_classic_44(LvalueRef::bind((it).clone())) } {
                    {
                        let __s = (Ptr::<i8>::from_string_literal(b"C")).to_c_bytes();
                        it.with_mut(|__v: &mut Vec<i8>| __v.replace_chars(0, usize::MAX, &__s));
                    };
                } else if {
                    temporary!(__tmp_23: Value<std___cpp2rust_c_locale > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                    !({
                        std___cpp2rust_c_locale::is_valid(LvalueRef::bind(temporary!(
                            __tmp_23,
                            std___cpp2rust_c_locale::constructor_1(
                                __tmp_23.as_pointer(),
                                6,
                                LvalueRef::bind((it).clone())
                            )
                        )))
                    })
                } {
                    {
                        let __p = (impl_).clone();
                        if !__p.is_null() {
                            Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
                            __p.delete();
                        }
                    };
                    ::libcc2rs::throw(
                        {
                            let __p =
                                Ptr::alloc(<std_runtime_error as ZeroInitialization>::zero_init());
                            std_runtime_error::constructor_2(
                                __p.clone(),
                                Ptr::<i8>::from_string_literal(
                                    b"locale::facet::_S_create_c_locale name not valid",
                                ),
                            );
                            __p
                        },
                        "runtime_error",
                        [
                            ("St13runtime_error", |__p| Box::new(__p)),
                            ("St9exception", |__p| {
                                Box::new((__p).map_non_null(|__p| field_ptr!(__p, __base)))
                            }),
                        ],
                    );
                }
            }
        }
        return impl_;
    }
    fn environment(
        __return: Ptr<Vec<i8>>,
        mut variable: Ptr<i8>,
        other: LvalueRef<Const<Vec<i8>>>,
    ) {
        let other = other.const_cast();
        let mut value: Ptr<i8> = {
            use ::std::os::unix::ffi::OsStrExt;
            match (variable)
                .with_c_bytes(|__name| ::std::env::var_os(::std::ffi::OsStr::from_bytes(__name)))
            {
                Some(__val) => Ptr::<i8>::alloc_c_str(__val.as_bytes()),
                None => Ptr::null(),
            }
        };
        __return.write(
            if (!((value).is_null())) && (((value.read()) as i32) != (('\0' as i8) as i32)) {
                {
                    let mut __bytes = (value).to_c_bytes();
                    __bytes.push(0);
                    __bytes
                }
            } else {
                (*other.upgrade().deref()).clone()
            },
        );
        return;
    }
}
impl Destructible for std___cpp2rust_locale_impl {
    fn destroy(this: LvalueRef<Self>) {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.as_pointer();
        {
            let mut i: usize = 0_usize;
            'loop_: while i < ((*this.upgrade().deref()).facets).size() {
                'for_body: {
                    {
                        std___cpp2rust_locale_impl::set(
                            LvalueRef::bind(this.clone()),
                            i,
                            Ptr::<std_locale_facet>::null(),
                            0 as i32,
                            false,
                        )
                    };
                }
                i.prefix_inc();
            }
        }
        Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, names)));
        Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, facets)));
    }
}
impl std_locale {
    pub fn classic() -> LvalueRef<Const<std_locale>> {
        classic_50_guard.init(|| {
            let __static: Value<std_locale> = {
                let __v: Value<std_locale> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                std_locale::constructor_3(__v.as_pointer(), Ptr::<i8>::from_string_literal(b"C"));
                __v
            };
            libcc2rs::put_static_value(__static);
            let _ = classic_50.with(|_| ());
        });
        return LvalueRef::bind(classic_50.with(|v| v.as_pointer()));
    }
}
pub fn __cpp2rust_global_locale_43() -> LvalueRef<std_locale> {
    global_51_guard.init(|| {
        let __static: Value<std_locale> = {
            let __v: Value<std_locale> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std_locale::constructor_2(
                __v.as_pointer(),
                LvalueRef::bind(({ std_locale::classic() }).const_cast()),
            );
            __v
        };
        libcc2rs::put_static_value(__static);
        let _ = global_51.with(|_| ());
    });
    return LvalueRef::bind(global_51.with(|v| v.as_pointer()));
}
impl Destructible for std_locale {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        if {
            let __p = field_ptr!(field!(this, impl__).cloned(), references);
            let __a = 1_usize;
            ::libcc2rs::atomic_update(__p, |__v: usize| __v.wrapping_sub(__a)).1
        } == 0_usize
        {
            {
                let __p = field!(this, impl__).cloned();
                if !__p.is_null() {
                    Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
                    __p.delete();
                }
            };
        }
    }
}
impl std_locale {
    pub fn copy_assign(
        this: LvalueRef<Self>,
        other: LvalueRef<Const<std_locale>>,
    ) -> LvalueRef<Const<std_locale>> {
        let this = this.as_pointer();
        let other = other.const_cast();
        {
            let __p = field_ptr!(field!(other, impl__).cloned(), references);
            let __a = 1_usize;
            ::libcc2rs::atomic_update(__p, |__v: usize| __v.wrapping_add(__a));
        };
        if {
            let __p = field_ptr!(field!(this, impl__).cloned(), references);
            let __a = 1_usize;
            ::libcc2rs::atomic_update(__p, |__v: usize| __v.wrapping_sub(__a)).1
        } == 0_usize
        {
            {
                let __p = field!(this, impl__).cloned();
                if !__p.is_null() {
                    Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
                    __p.delete();
                }
            };
        }
        field!(this, impl__).write(field!(other, impl__).cloned());
        return LvalueRef::bind((this).clone());
    }
}
impl std_locale {
    pub fn name(this: LvalueRef<Const<Self>>, __return: Ptr<Vec<i8>>) {
        let this = this.const_cast();
        {
            std___cpp2rust_locale_impl::name(
                LvalueRef::bind(field!(this, impl__).cloned()),
                __return.clone(),
            )
        };
        return;
    }
}
impl std_locale {
    pub fn operator_eq(this: LvalueRef<Const<Self>>, other: LvalueRef<Const<std_locale>>) -> bool {
        let this = this.const_cast();
        let other = other.const_cast();
        return ({ field!(this, impl__).cloned() } == { field!(other, impl__).cloned() })
            || ((field!(field!(this, impl__).cloned(), is_named).read())
                && (field!(field!(other, impl__).cloned(), is_named).read())
                && (Cpp17EqualityComparable::is_equal(
                    (field_ptr!(field!(this, impl__).cloned(), names)).bind_lvalue_const(),
                    (field_ptr!(field!(other, impl__).cloned(), names)).bind_lvalue_const(),
                )));
    }
}
impl std_locale {
    pub fn global(__return: Ptr<std_locale>, loc: LvalueRef<Const<std_locale>>) {
        let loc = loc.const_cast();
        let global: Ptr<std_locale> = ({ __cpp2rust_global_locale_43() }).as_pointer();
        let old: Ptr<std_locale> = __return.clone();
        std_locale::constructor_2(__return.clone(), LvalueRef::bind((loc).clone()));
        let _returned_old = ::libcc2rs::ReturnGuard::new({
            let __object = __return.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(__object.offset(0)));
            }
        });
        {
            object!(
                lock,
                std___cpp2rust_lock::constructor_1(LvalueRef::bind(
                    ({ __cpp2rust_locale_lock_32() }).as_pointer()
                ))
            );
            swap(
                (field_ptr!(global, impl__)).bind_lvalue(),
                (field_ptr!(old, impl__)).bind_lvalue(),
            );
        }
        if {
            temporary!(__tmp_25: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            !(match (temporary!(__tmp_25, {
                std_locale::name(LvalueRef::bind((loc).clone()), __tmp_25.as_pointer())
            }),)
            {
                (__tmp_24,) => (Ptr::<i8>::from_string_literal(b"*")).with_c_str(|__s| {
                    (*__tmp_24.upgrade().deref())
                        [..(*__tmp_24.upgrade().deref()).len().saturating_sub(1)]
                        == *__s
                }),
            })
        } {
            {
                temporary!(__tmp_26: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                libcc2rs::c_setlocale(
                    6,
                    temporary!(__tmp_26, {
                        std_locale::name(LvalueRef::bind((loc).clone()), __tmp_26.as_pointer())
                    })
                    .decay(),
                )
            };
        }
        _returned_old.release();
        return;
    }
}
impl std_locale {
    pub fn __find(
        this: LvalueRef<Const<Self>>,
        which: LvalueRef<Const<std_locale_id>>,
    ) -> Ptr<std_locale_facet> {
        let this = this.const_cast();
        let which = which.const_cast();
        return {
            std___cpp2rust_locale_impl::find(LvalueRef::bind(field!(this, impl__).cloned()), {
                std_locale_id::__index(LvalueRef::bind((which).clone()))
            })
        };
    }
}
impl std_locale {
    pub fn __install(
        this: LvalueRef<Const<Self>>,
        which: LvalueRef<Const<std_locale_id>>,
        mut added: Ptr<std_locale_facet>,
    ) {
        let this = this.const_cast();
        let which = which.const_cast();
        {
            std___cpp2rust_locale_impl::set(
                LvalueRef::bind(field!(this, impl__).cloned()),
                { std_locale_id::__index(LvalueRef::bind((which).clone())) },
                (added).clone(),
                { std_locale_id::__get_category(LvalueRef::bind((which).clone())) },
                false,
            )
        };
    }
}
impl std_locale {
    pub fn __add(
        this: LvalueRef<Const<Self>>,
        which: LvalueRef<Const<std_locale_id>>,
        mut made: Ptr<std_locale_facet>,
    ) -> Ptr<std_locale_facet> {
        let this = this.const_cast();
        let which = which.const_cast();
        return {
            std___cpp2rust_locale_impl::add(
                LvalueRef::bind(field!(this, impl__).cloned()),
                { std_locale_id::__index(LvalueRef::bind((which).clone())) },
                made,
                { std_locale_id::__get_category(LvalueRef::bind((which).clone())) },
            )
        };
    }
}
impl std_locale {
    pub fn __name_of(this: LvalueRef<Const<Self>>, mut category: i32) -> LvalueRef<Const<Vec<i8>>> {
        let this = this.const_cast();
        let mut index: i32 = 0;
        'loop_: while (category >> index) != 1 {
            index.prefix_inc();
        }
        return LvalueRef::bind({
            ((*field!(this, impl__).cloned().upgrade().deref()).names).element(index as usize)
        });
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std___cpp2rust_standard_facet_std_ctype_char__ {}
impl std___cpp2rust_standard_facet_std_ctype_char__ {
    pub fn make(loc: LvalueRef<Const<std_locale>>) -> Ptr<std_ctype_char_> {
        let loc = loc.const_cast();
        let name: Ptr<Vec<i8>> =
            ({ std_locale::__name_of(LvalueRef::bind((loc).clone()), 1 as i32) }).const_cast();
        if { __cpp2rust_is_classic_44(LvalueRef::bind((name).clone())) } {
            return {
                let __p = Ptr::alloc(<std_ctype_char_ as ZeroInitialization>::zero_init());
                std_ctype_char_::constructor_1(__p.clone(), Ptr::<u16>::null(), false, 0_usize);
                __p
            };
        }
        return ({
            let __p = Ptr::alloc(<std_ctype_byname_char_ as ZeroInitialization>::zero_init());
            std_ctype_byname_char_::constructor_2(
                __p.clone(),
                LvalueRef::bind((name).clone()),
                0_usize,
            );
            __p
        })
        .map_non_null(|__p| field_ptr!(__p, __base));
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std___cpp2rust_standard_facet_std_numpunct_char__ {}
impl std___cpp2rust_standard_facet_std_numpunct_char__ {
    pub fn make(loc: LvalueRef<Const<std_locale>>) -> Ptr<std_numpunct_char_> {
        let loc = loc.const_cast();
        let name: Ptr<Vec<i8>> =
            ({ std_locale::__name_of(LvalueRef::bind((loc).clone()), 2 as i32) }).const_cast();
        if { __cpp2rust_is_classic_44(LvalueRef::bind((name).clone())) } {
            return {
                let __p = Ptr::alloc(<std_numpunct_char_ as ZeroInitialization>::zero_init());
                std_numpunct_char_::constructor_1(__p.clone(), 0_usize);
                __p
            };
        }
        return ({
            let __p = Ptr::alloc(<std_numpunct_byname_char_ as ZeroInitialization>::zero_init());
            std_numpunct_byname_char_::constructor_2(
                __p.clone(),
                LvalueRef::bind((name).clone()),
                0_usize,
            );
            __p
        })
        .map_non_null(|__p| field_ptr!(__p, __base));
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std___cpp2rust_standard_facet_std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char____
{}
impl std___cpp2rust_standard_facet_std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char____ { pub fn make ( _a0: LvalueRef<Const<std_locale >>, ) -> Ptr< std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___ > { let _a0 = _a0.const_cast(); return { let __p = Ptr::alloc(<std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___  as ZeroInitialization>::zero_init()); std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___::constructor_1(__p.clone(), 0_usize ) ;
__p } ;
} }
pub fn __cpp2rust_find_facet_52(loc: LvalueRef<Const<std_locale>>) -> Ptr<std_ctype_char_> {
    let loc = loc.const_cast();
    let mut found: Ptr<std_locale_facet> = {
        std_locale::__find(
            LvalueRef::bind((loc).clone()),
            LvalueRef::bind(id_53.with(|v| v.as_pointer())),
        )
    };
    if (found).is_null() {
        found = ({
            std___cpp2rust_standard_facet_std_ctype_char__::make(LvalueRef::bind((loc).clone()))
        })
        .map_non_null(|__p| field_ptr!(__p, __base));
        if (found).is_null() {
            return Ptr::<std_ctype_char_>::null();
        }
        found = {
            std_locale::__add(
                LvalueRef::bind((loc).clone()),
                LvalueRef::bind(id_53.with(|v| v.as_pointer())),
                (found).clone(),
            )
        };
    }
    return {
        let __p = found;
        if __p.is_null() {
            Ptr::<std_ctype_char_>::null()
        } else {
            let __p = __p.clone();
            let __f = __p.with(|__s| __s.__vptr).get().__cast;
            __f(__p.clone(), ::std::any::TypeId::of::<std_ctype_char_>())
                .map_or(Ptr::<std_ctype_char_>::null(), |__r| {
                    *__r.downcast().unwrap()
                })
        }
    };
}
pub fn __cpp2rust_find_facet_54(
    loc: LvalueRef<Const<std_locale>>,
) -> Ptr<std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___> {
    let loc = loc.const_cast();
    let mut found: Ptr<std_locale_facet> = {
        std_locale::__find(
            LvalueRef::bind((loc).clone()),
            LvalueRef::bind(id_55.with(|v| v.as_pointer())),
        )
    };
    if (found).is_null() {
        found = (  { std___cpp2rust_standard_facet_std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char____::make ( LvalueRef ::bind ( (loc ).clone() ) , ) }   ).map_non_null(|__p| field_ptr!(__p, __base)) ;
        if (found).is_null() {
            return Ptr::<std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___>::null() ;
        }
        found = {
            std_locale::__add(
                LvalueRef::bind((loc).clone()),
                LvalueRef::bind(id_55.with(|v| v.as_pointer())),
                (found).clone(),
            )
        };
    }
    return {
        let __p = found;
        if __p.is_null() {
            Ptr::<std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___>::null()
        } else {
            let __p = __p.clone();
            let __f = __p.with(|__s| __s.__vptr).get().__cast;
            __f(__p.clone(), ::std::any::TypeId::of::<std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___>()).map_or(Ptr::<std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___>::null(), |__r| *__r.downcast().unwrap())
        }
    };
}
pub fn __cpp2rust_find_facet_56(loc: LvalueRef<Const<std_locale>>) -> Ptr<std_numpunct_char_> {
    let loc = loc.const_cast();
    let mut found: Ptr<std_locale_facet> = {
        std_locale::__find(
            LvalueRef::bind((loc).clone()),
            LvalueRef::bind(id_57.with(|v| v.as_pointer())),
        )
    };
    if (found).is_null() {
        found = ({
            std___cpp2rust_standard_facet_std_numpunct_char__::make(LvalueRef::bind((loc).clone()))
        })
        .map_non_null(|__p| field_ptr!(__p, __base));
        if (found).is_null() {
            return Ptr::<std_numpunct_char_>::null();
        }
        found = {
            std_locale::__add(
                LvalueRef::bind((loc).clone()),
                LvalueRef::bind(id_57.with(|v| v.as_pointer())),
                (found).clone(),
            )
        };
    }
    return {
        let __p = found;
        if __p.is_null() {
            Ptr::<std_numpunct_char_>::null()
        } else {
            let __p = __p.clone();
            let __f = __p.with(|__s| __s.__vptr).get().__cast;
            __f(__p.clone(), ::std::any::TypeId::of::<std_numpunct_char_>())
                .map_or(Ptr::<std_numpunct_char_>::null(), |__r| {
                    *__r.downcast().unwrap()
                })
        }
    };
}
pub fn use_facet_58(loc: LvalueRef<Const<std_locale>>) -> LvalueRef<Const<std_ctype_char_>> {
    let loc = loc.const_cast();
    let mut found: Ptr<std_ctype_char_> =
        { __cpp2rust_find_facet_52(LvalueRef::bind((loc).clone())) };
    if (found).is_null() {
        ::libcc2rs::throw(
            {
                let __p = Ptr::alloc(<std_bad_cast as ZeroInitialization>::zero_init());
                std_bad_cast::constructor_1(__p.clone());
                __p
            },
            "bad_cast",
            [
                ("St8bad_cast", |__p| Box::new(__p)),
                ("St9exception", |__p| {
                    Box::new((__p).map_non_null(|__p| field_ptr!(__p, __base)))
                }),
            ],
        );
    }
    return LvalueRef::bind(found);
}
pub fn use_facet_59(
    loc: LvalueRef<Const<std_locale>>,
) -> LvalueRef<Const<std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___>> {
    let loc = loc.const_cast();
    let mut found: Ptr<std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___> =
        { __cpp2rust_find_facet_54(LvalueRef::bind((loc).clone())) };
    if (found).is_null() {
        ::libcc2rs::throw(
            {
                let __p = Ptr::alloc(<std_bad_cast as ZeroInitialization>::zero_init());
                std_bad_cast::constructor_1(__p.clone());
                __p
            },
            "bad_cast",
            [
                ("St8bad_cast", |__p| Box::new(__p)),
                ("St9exception", |__p| {
                    Box::new((__p).map_non_null(|__p| field_ptr!(__p, __base)))
                }),
            ],
        );
    }
    return LvalueRef::bind(found);
}
pub fn use_facet_60(loc: LvalueRef<Const<std_locale>>) -> LvalueRef<Const<std_numpunct_char_>> {
    let loc = loc.const_cast();
    let mut found: Ptr<std_numpunct_char_> =
        { __cpp2rust_find_facet_56(LvalueRef::bind((loc).clone())) };
    if (found).is_null() {
        ::libcc2rs::throw(
            {
                let __p = Ptr::alloc(<std_bad_cast as ZeroInitialization>::zero_init());
                std_bad_cast::constructor_1(__p.clone());
                __p
            },
            "bad_cast",
            [
                ("St8bad_cast", |__p| Box::new(__p)),
                ("St9exception", |__p| {
                    Box::new((__p).map_non_null(|__p| field_ptr!(__p, __base)))
                }),
            ],
        );
    }
    return LvalueRef::bind(found);
}
thread_local!(
    static locked_33: Value<bool> = Rc::new(RefCell::new(false));
);
thread_local!(
    static last_42: Value<usize> = Rc::new(RefCell::new(0_usize));
);
thread_local!(
    static kinds_46: Value<Box<[Ptr<i8>]>> = Rc::new(RefCell::new(Box::<[_]>::from([
        Ptr::<i8>::from_string_literal(b"LC_CTYPE"),
        Ptr::<i8>::from_string_literal(b"LC_NUMERIC"),
        Ptr::<i8>::from_string_literal(b"LC_TIME"),
        Ptr::<i8>::from_string_literal(b"LC_COLLATE"),
        Ptr::<i8>::from_string_literal(b"LC_MONETARY"),
        Ptr::<i8>::from_string_literal(b"LC_MESSAGES"),
        Ptr::<i8>::from_string_literal(b"LC_PAPER"),
        Ptr::<i8>::from_string_literal(b"LC_NAME"),
        Ptr::<i8>::from_string_literal(b"LC_ADDRESS"),
        Ptr::<i8>::from_string_literal(b"LC_TELEPHONE"),
        Ptr::<i8>::from_string_literal(b"LC_MEASUREMENT"),
        Ptr::<i8>::from_string_literal(b"LC_IDENTIFICATION"),
    ])));
);
thread_local!(
    static order_47: Value<Box<[i32]>> =
        Rc::new(RefCell::new(Box::<[_]>::from([0, 1, 3, 2, 4, 5])));
);
thread_local!(
    static kinds_48: Value<Box<[Ptr<i8>]>> = Rc::new(RefCell::new(Box::<[_]>::from([
        Ptr::<i8>::from_string_literal(b"LC_CTYPE"),
        Ptr::<i8>::from_string_literal(b"LC_NUMERIC"),
        Ptr::<i8>::from_string_literal(b"LC_COLLATE"),
        Ptr::<i8>::from_string_literal(b"LC_TIME"),
        Ptr::<i8>::from_string_literal(b"LC_MONETARY"),
        Ptr::<i8>::from_string_literal(b"LC_MESSAGES"),
    ])));
);
thread_local!(
    static classic_50: Value<std_locale> = {
        let __static: Value<std_locale> = libcc2rs::take_static_value();
        libcc2rs::register_static_destructor(|| {
            Destructible::destroy(ReferenceBinding::bind_lvalue(
                classic_50.with(Value::clone).as_pointer(),
            ))
        });
        __static
    };
);
static classic_50_guard: libcc2rs::StaticGuard = libcc2rs::StaticGuard::new();
thread_local!(
    static global_51: Value<std_locale> = {
        let __static: Value<std_locale> = libcc2rs::take_static_value();
        libcc2rs::register_static_destructor(|| {
            Destructible::destroy(ReferenceBinding::bind_lvalue(
                global_51.with(Value::clone).as_pointer(),
            ))
        });
        __static
    };
);
static global_51_guard: libcc2rs::StaticGuard = libcc2rs::StaticGuard::new();
#[derive(TypeTraits)]
#[is_three_way_comparable]
#[derive(CppRecord, Destructible)]
#[virtual_delete]
#[byte_size(8)]
pub struct std_error_category {
    #[offset(0)]
    #[byte_size(8)]
    pub __vptr: VPtr<std_error_category_VTable>,
}
pub struct std_error_category_VTable {
    pub __type: TypeInfo,
    pub __cast: fn(Ptr<std_error_category>, ::std::any::TypeId) -> Option<Box<dyn ::std::any::Any>>,
    pub __delete: fn(Ptr<std_error_category>),
    pub __destroy: fn(Ptr<std_error_category>),
    pub name: fn(LvalueRef<Const<std_error_category>>) -> Ptr<i8>,
    pub message: fn(LvalueRef<Const<std_error_category>>, Ptr<Vec<i8>>, i32),
    pub default_error_condition:
        fn(LvalueRef<Const<std_error_category>>, i32) -> std_error_condition,
    pub equivalent_8: fn(
        LvalueRef<Const<std_error_category>>,
        i32,
        LvalueRef<Const<std_error_condition>>,
    ) -> bool,
    pub equivalent_9:
        fn(LvalueRef<Const<std_error_category>>, LvalueRef<Const<std_error_code>>, i32) -> bool,
}
impl std_error_category {
    const __VTABLE_0: std_error_category_VTable = std_error_category_VTable {
        __type: TypeInfo::of::<std_error_category>(c"St14error_category"),
        __cast: |__this, __type| {
            let __p = __this;
            if __type == ::std::any::TypeId::of::<()>() {
                return Some(Box::new(__p.to_any().clone()));
            }
            None
        },
        __delete: |_| pure_virtual_call(),
        __destroy: |_| pure_virtual_call(),
        name: |__this| pure_virtual_call(),
        message: |__this, __a0, __a1| pure_virtual_call(),
        default_error_condition: |__this, __a0| {
            std_error_category::default_error_condition(LvalueRef::bind(__this.const_cast()), __a0)
        },
        equivalent_8: |__this, __a0, __a1| {
            std_error_category::equivalent_8(LvalueRef::bind(__this.const_cast()), __a0, __a1)
        },
        equivalent_9: |__this, __a0, __a1| {
            std_error_category::equivalent_9(LvalueRef::bind(__this.const_cast()), __a0, __a1)
        },
    };
    pub fn name_virtual(this: LvalueRef<Const<std_error_category>>) -> Ptr<i8> {
        let __f = this.const_cast().with(|__s| __s.__vptr).get().name;
        __f(this)
    }
    pub fn message_virtual(
        this: LvalueRef<Const<std_error_category>>,
        __a0: Ptr<Vec<i8>>,
        __a1: i32,
    ) {
        let __f = this.const_cast().with(|__s| __s.__vptr).get().message;
        __f(this, __a0, __a1)
    }
    pub fn default_error_condition_virtual(
        this: LvalueRef<Const<std_error_category>>,
        __a0: i32,
    ) -> std_error_condition {
        let __f = this
            .const_cast()
            .with(|__s| __s.__vptr)
            .get()
            .default_error_condition;
        __f(this, __a0)
    }
    pub fn equivalent_8_virtual(
        this: LvalueRef<Const<std_error_category>>,
        __a0: i32,
        __a1: LvalueRef<Const<std_error_condition>>,
    ) -> bool {
        let __f = this.const_cast().with(|__s| __s.__vptr).get().equivalent_8;
        __f(this, __a0, __a1)
    }
    pub fn equivalent_9_virtual(
        this: LvalueRef<Const<std_error_category>>,
        __a0: LvalueRef<Const<std_error_code>>,
        __a1: i32,
    ) -> bool {
        let __f = this.const_cast().with(|__s| __s.__vptr).get().equivalent_9;
        __f(this, __a0, __a1)
    }
}
impl std_error_category {
    fn delete_virtual(__p: Ptr<std_error_category>) {
        let __p = __p.clone();
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl std_error_category {
    fn destroy_virtual(this: LvalueRef<std_error_category>) {
        let __p = this.as_pointer();
        let __p = __p.clone();
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl std_error_category {
    pub fn constructor_1(this: Ptr<Self>) {
        field!(this, __vptr).write(VPtr::new(&std_error_category::__VTABLE_0));
    }
    pub fn operator_eq(
        this: LvalueRef<Const<Self>>,
        other: LvalueRef<Const<std_error_category>>,
    ) -> bool {
        let this = this.const_cast();
        let other = other.const_cast();
        return this == (other);
    }
    pub fn operator_cmp(
        this: LvalueRef<Const<Self>>,
        other: LvalueRef<Const<std_error_category>>,
    ) -> libcc2rs::StrongOrdering {
        let this = this.const_cast();
        let other = other.const_cast();
        return libcc2rs::StrongOrdering::from(std::cmp::Ord::cmp(&(this), &(other)));
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(16)]
pub struct std_error_condition {
    #[offset(0)]
    value_: i32,
    #[offset(8)]
    #[byte_size(8)]
    category_: Ptr<std_error_category>,
}
impl std_error_condition {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn constructor_2(
        this: Ptr<Self>,
        mut value: i32,
        category: LvalueRef<Const<std_error_category>>,
    ) {
        let category = category.const_cast();
        field!(this, value_).write(value);
        field!(this, category_).write((category).clone());
    }
    pub fn assign(
        this: LvalueRef<Self>,
        mut value: i32,
        category: LvalueRef<Const<std_error_category>>,
    ) {
        let this = this.as_pointer();
        let category = category.const_cast();
        field!(this, value_).write(value);
        field!(this, category_).write((category).clone());
    }
    pub fn clear(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        {
            std_error_condition::assign(
                LvalueRef::bind(this.clone()),
                0,
                LvalueRef::bind(({ generic_category_61() }).const_cast()),
            )
        };
    }
    pub fn value(this: LvalueRef<Const<Self>>) -> i32 {
        let this = this.const_cast();
        return field!(this, value_).read();
    }
    pub fn category(this: LvalueRef<Const<Self>>) -> LvalueRef<Const<std_error_category>> {
        let this = this.const_cast();
        return LvalueRef::bind(field!(this, category_).cloned());
    }
    pub fn message(this: LvalueRef<Const<Self>>, __return: Ptr<Vec<i8>>) {
        let this = this.const_cast();
        {
            std_error_category::message_virtual(
                LvalueRef::bind(field!(this, category_).cloned()),
                __return.clone(),
                field!(this, value_).read(),
            )
        };
        return;
    }
    pub fn to_bool(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.const_cast();
        return field!(this, value_).read() != 0;
    }
}
impl Default for std_error_condition {
    fn default() -> Self {
        {
            std_error_condition {
                value_: 0,
                category_: (({ generic_category_61() }).const_cast()),
            }
        }
    }
}
impl std_error_code {
    pub fn constructor_3_1(this: Ptr<Self>, mut e: std_io_errc) {
        this.write({ make_error_code_62(e) });
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(16)]
pub struct std_error_code {
    #[offset(0)]
    value_: i32,
    #[offset(8)]
    #[byte_size(8)]
    category_: Ptr<std_error_category>,
}
impl std_error_code {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn constructor_2(
        this: Ptr<Self>,
        mut value: i32,
        category: LvalueRef<Const<std_error_category>>,
    ) {
        let category = category.const_cast();
        field!(this, value_).write(value);
        field!(this, category_).write((category).clone());
    }
    pub fn assign(
        this: LvalueRef<Self>,
        mut value: i32,
        category: LvalueRef<Const<std_error_category>>,
    ) {
        let this = this.as_pointer();
        let category = category.const_cast();
        field!(this, value_).write(value);
        field!(this, category_).write((category).clone());
    }
    pub fn clear(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        {
            std_error_code::assign(
                LvalueRef::bind(this.clone()),
                0,
                LvalueRef::bind(({ system_category_63() }).const_cast()),
            )
        };
    }
    pub fn value(this: LvalueRef<Const<Self>>) -> i32 {
        let this = this.const_cast();
        return field!(this, value_).read();
    }
    pub fn category(this: LvalueRef<Const<Self>>) -> LvalueRef<Const<std_error_category>> {
        let this = this.const_cast();
        return LvalueRef::bind(field!(this, category_).cloned());
    }
    pub fn default_error_condition(this: LvalueRef<Const<Self>>) -> std_error_condition {
        let this = this.const_cast();
        return {
            std_error_category::default_error_condition_virtual(
                LvalueRef::bind(field!(this, category_).cloned()),
                field!(this, value_).read(),
            )
        };
    }
    pub fn message(this: LvalueRef<Const<Self>>, __return: Ptr<Vec<i8>>) {
        let this = this.const_cast();
        {
            std_error_category::message_virtual(
                LvalueRef::bind(field!(this, category_).cloned()),
                __return.clone(),
                field!(this, value_).read(),
            )
        };
        return;
    }
    pub fn to_bool(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.const_cast();
        return field!(this, value_).read() != 0;
    }
}
impl Default for std_error_code {
    fn default() -> Self {
        {
            std_error_code {
                value_: 0,
                category_: (({ system_category_63() }).const_cast()),
            }
        }
    }
}
pub fn operator_eq_64(
    a: LvalueRef<Const<std_error_condition>>,
    b: LvalueRef<Const<std_error_condition>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return ({
        std_error_category::operator_eq(
            LvalueRef::bind(
                ({ std_error_condition::category(LvalueRef::bind((a).clone())) }).const_cast(),
            ),
            LvalueRef::bind(
                ({ std_error_condition::category(LvalueRef::bind((b).clone())) }).const_cast(),
            ),
        )
    }) && ({ { std_error_condition::value(LvalueRef::bind((a).clone())) } } == {
        { std_error_condition::value(LvalueRef::bind((b).clone())) }
    });
}
impl std_error_category {
    pub fn default_error_condition(
        this: LvalueRef<Const<Self>>,
        mut code: i32,
    ) -> std_error_condition {
        let this = this.const_cast();
        return {
            let __v: Value<std_error_condition> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std_error_condition::constructor_2(
                __v.as_pointer(),
                code,
                LvalueRef::bind((this).clone()),
            );
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        };
    }
}
impl std_error_category {
    pub fn equivalent_8(
        this: LvalueRef<Const<Self>>,
        mut code: i32,
        condition: LvalueRef<Const<std_error_condition>>,
    ) -> bool {
        let this = this.const_cast();
        let condition = condition.const_cast();
        return {
            temporary!(__tmp_27: Value<std_error_condition > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                temporary!(
                    __tmp_27 = Rc::new(RefCell::new({
                        std_error_category::default_error_condition_virtual(
                            LvalueRef::bind(this.clone()),
                            code,
                        )
                    }))
                );
                operator_eq_64(
                    LvalueRef::bind(__tmp_27.as_pointer()),
                    LvalueRef::bind((condition).clone()),
                )
            }
        };
    }
}
impl std_error_category {
    pub fn equivalent_9(
        this: LvalueRef<Const<Self>>,
        code: LvalueRef<Const<std_error_code>>,
        mut condition: i32,
    ) -> bool {
        let this = this.const_cast();
        let code = code.const_cast();
        return ({
            std_error_category::operator_eq(
                LvalueRef::bind((this).clone()),
                LvalueRef::bind(
                    ({ std_error_code::category(LvalueRef::bind((code).clone())) }).const_cast(),
                ),
            )
        }) && ({ { std_error_code::value(LvalueRef::bind((code).clone())) } } == {
            condition
        });
    }
}
#[derive(TypeTraits)]
#[is_three_way_comparable]
#[derive(CppRecord, Destructible)]
#[virtual_delete]
#[byte_size(8)]
pub struct std___cpp2rust_generic_category {
    #[offset(0)]
    #[byte_size(8)]
    pub __base: std_error_category,
}
impl std___cpp2rust_generic_category {
    const __VTABLE_0: std_error_category_VTable = std_error_category_VTable {
        __type: TypeInfo::of::<std___cpp2rust_generic_category>(c"St27__cpp2rust_generic_category"),
        __cast: |__this, __type| {
            let __p = (__this).derived_ptr::<std___cpp2rust_generic_category>(offset_of_field!(
                std___cpp2rust_generic_category,
                __base
            ));
            if __type == ::std::any::TypeId::of::<()>() {
                return Some(Box::new(__p.to_any().clone()));
            }
            if __type == ::std::any::TypeId::of::<std___cpp2rust_generic_category>() {
                return Some(Box::new(__p.clone()));
            }
            None
        },
        __delete: |__this| {
            let __p = (__this).derived_ptr::<std___cpp2rust_generic_category>(offset_of_field!(
                std___cpp2rust_generic_category,
                __base
            ));
            __p.delete();
        },
        __destroy: |__this| {
            let __p = (__this).derived_ptr::<std___cpp2rust_generic_category>(offset_of_field!(
                std___cpp2rust_generic_category,
                __base
            ));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        name: |__this| {
            std___cpp2rust_generic_category::name(LvalueRef::bind(
                (__this.const_cast()).derived_ptr::<std___cpp2rust_generic_category>(
                    offset_of_field!(std___cpp2rust_generic_category, __base),
                ),
            ))
        },
        message: |__this, __a0, __a1| {
            std___cpp2rust_generic_category::message(
                LvalueRef::bind(
                    (__this.const_cast()).derived_ptr::<std___cpp2rust_generic_category>(
                        offset_of_field!(std___cpp2rust_generic_category, __base),
                    ),
                ),
                __a0,
                __a1,
            )
        },
        default_error_condition: |__this, __a0| {
            std_error_category::default_error_condition(LvalueRef::bind(__this.const_cast()), __a0)
        },
        equivalent_8: |__this, __a0, __a1| {
            std_error_category::equivalent_8(LvalueRef::bind(__this.const_cast()), __a0, __a1)
        },
        equivalent_9: |__this, __a0, __a1| {
            std_error_category::equivalent_9(LvalueRef::bind(__this.const_cast()), __a0, __a1)
        },
    };
    pub fn name_virtual(this: LvalueRef<Const<std___cpp2rust_generic_category>>) -> Ptr<i8> {
        std_error_category::name_virtual(LvalueRef::bind(
            (this.const_cast()).map_non_null(|__p| field_ptr!(__p, __base)),
        ))
    }
    pub fn message_virtual(
        this: LvalueRef<Const<std___cpp2rust_generic_category>>,
        __a0: Ptr<Vec<i8>>,
        __a1: i32,
    ) {
        std_error_category::message_virtual(
            LvalueRef::bind((this.const_cast()).map_non_null(|__p| field_ptr!(__p, __base))),
            __a0,
            __a1,
        )
    }
}
impl std___cpp2rust_generic_category {
    fn delete_virtual(__p: Ptr<std___cpp2rust_generic_category>) {
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl std___cpp2rust_generic_category {
    fn destroy_virtual(this: LvalueRef<std___cpp2rust_generic_category>) {
        let __p = this.as_pointer();
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl std___cpp2rust_generic_category {
    pub fn name(this: LvalueRef<Const<Self>>) -> Ptr<i8> {
        let this = this.const_cast();
        return Ptr::<i8>::from_string_literal(b"generic");
    }
    pub fn message(this: LvalueRef<Const<Self>>, __return: Ptr<Vec<i8>>, mut code: i32) {
        let this = this.const_cast();
        __return.write({
            let mut __bytes = (libcc2rs::c_strerror(code)).to_c_bytes();
            __bytes.push(0);
            __bytes
        });
        return;
    }
    pub fn constructor_1(this: Ptr<Self>) {
        std_error_category::constructor_1(field_ptr!(this, __base));
        field!(field!(this, __base), __vptr)
            .write(VPtr::new(&std___cpp2rust_generic_category::__VTABLE_0));
    }
}
#[derive(TypeTraits)]
#[is_three_way_comparable]
#[derive(CppRecord, Destructible)]
#[virtual_delete]
#[byte_size(8)]
pub struct std___cpp2rust_system_category {
    #[offset(0)]
    #[byte_size(8)]
    pub __base: std_error_category,
}
impl std___cpp2rust_system_category {
    const __VTABLE_0: std_error_category_VTable = std_error_category_VTable {
        __type: TypeInfo::of::<std___cpp2rust_system_category>(c"St26__cpp2rust_system_category"),
        __cast: |__this, __type| {
            let __p = (__this).derived_ptr::<std___cpp2rust_system_category>(offset_of_field!(
                std___cpp2rust_system_category,
                __base
            ));
            if __type == ::std::any::TypeId::of::<()>() {
                return Some(Box::new(__p.to_any().clone()));
            }
            if __type == ::std::any::TypeId::of::<std___cpp2rust_system_category>() {
                return Some(Box::new(__p.clone()));
            }
            None
        },
        __delete: |__this| {
            let __p = (__this).derived_ptr::<std___cpp2rust_system_category>(offset_of_field!(
                std___cpp2rust_system_category,
                __base
            ));
            __p.delete();
        },
        __destroy: |__this| {
            let __p = (__this).derived_ptr::<std___cpp2rust_system_category>(offset_of_field!(
                std___cpp2rust_system_category,
                __base
            ));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        name: |__this| {
            std___cpp2rust_system_category::name(LvalueRef::bind(
                (__this.const_cast()).derived_ptr::<std___cpp2rust_system_category>(
                    offset_of_field!(std___cpp2rust_system_category, __base),
                ),
            ))
        },
        message: |__this, __a0, __a1| {
            std___cpp2rust_system_category::message(
                LvalueRef::bind(
                    (__this.const_cast()).derived_ptr::<std___cpp2rust_system_category>(
                        offset_of_field!(std___cpp2rust_system_category, __base),
                    ),
                ),
                __a0,
                __a1,
            )
        },
        default_error_condition: |__this, __a0| {
            std___cpp2rust_system_category::default_error_condition(
                LvalueRef::bind(
                    (__this.const_cast()).derived_ptr::<std___cpp2rust_system_category>(
                        offset_of_field!(std___cpp2rust_system_category, __base),
                    ),
                ),
                __a0,
            )
        },
        equivalent_8: |__this, __a0, __a1| {
            std_error_category::equivalent_8(LvalueRef::bind(__this.const_cast()), __a0, __a1)
        },
        equivalent_9: |__this, __a0, __a1| {
            std_error_category::equivalent_9(LvalueRef::bind(__this.const_cast()), __a0, __a1)
        },
    };
    pub fn name_virtual(this: LvalueRef<Const<std___cpp2rust_system_category>>) -> Ptr<i8> {
        std_error_category::name_virtual(LvalueRef::bind(
            (this.const_cast()).map_non_null(|__p| field_ptr!(__p, __base)),
        ))
    }
    pub fn message_virtual(
        this: LvalueRef<Const<std___cpp2rust_system_category>>,
        __a0: Ptr<Vec<i8>>,
        __a1: i32,
    ) {
        std_error_category::message_virtual(
            LvalueRef::bind((this.const_cast()).map_non_null(|__p| field_ptr!(__p, __base))),
            __a0,
            __a1,
        )
    }
    pub fn default_error_condition_virtual(
        this: LvalueRef<Const<std___cpp2rust_system_category>>,
        __a0: i32,
    ) -> std_error_condition {
        std_error_category::default_error_condition_virtual(
            LvalueRef::bind((this.const_cast()).map_non_null(|__p| field_ptr!(__p, __base))),
            __a0,
        )
    }
}
impl std___cpp2rust_system_category {
    fn delete_virtual(__p: Ptr<std___cpp2rust_system_category>) {
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl std___cpp2rust_system_category {
    fn destroy_virtual(this: LvalueRef<std___cpp2rust_system_category>) {
        let __p = this.as_pointer();
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl std___cpp2rust_system_category {
    pub fn name(this: LvalueRef<Const<Self>>) -> Ptr<i8> {
        let this = this.const_cast();
        return Ptr::<i8>::from_string_literal(b"system");
    }
    pub fn message(this: LvalueRef<Const<Self>>, __return: Ptr<Vec<i8>>, mut code: i32) {
        let this = this.const_cast();
        __return.write({
            let mut __bytes = (libcc2rs::c_strerror(code)).to_c_bytes();
            __bytes.push(0);
            __bytes
        });
        return;
    }
    pub fn default_error_condition(
        this: LvalueRef<Const<Self>>,
        mut code: i32,
    ) -> std_error_condition {
        let this = this.const_cast();
        let mut known: bool =
            (code >= 0) && (code <= libc::EHWPOISON) && (code != 41) && (code != 58);
        if known {
            return {
                let __v: Value<std_error_condition> =
                    Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                std_error_condition::constructor_2(
                    __v.as_pointer(),
                    code,
                    LvalueRef::bind(({ generic_category_61() }).const_cast()),
                );
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            };
        }
        return {
            let __v: Value<std_error_condition> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std_error_condition::constructor_2(
                __v.as_pointer(),
                code,
                LvalueRef::bind(field_ptr!(this, __base)),
            );
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        };
    }
    pub fn constructor_1(this: Ptr<Self>) {
        std_error_category::constructor_1(field_ptr!(this, __base));
        field!(field!(this, __base), __vptr)
            .write(VPtr::new(&std___cpp2rust_system_category::__VTABLE_0));
    }
}
pub fn generic_category_61() -> LvalueRef<Const<std_error_category>> {
    let _ = category_65.with(|_| ());
    return LvalueRef::bind(field_ptr!(category_65.with(|v| v.as_pointer()), __base));
}
pub fn system_category_63() -> LvalueRef<Const<std_error_category>> {
    let _ = category_66.with(|_| ());
    return LvalueRef::bind(field_ptr!(category_66.with(|v| v.as_pointer()), __base));
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[virtual_delete]
#[memberwise(copy_assign, move_assign)]
#[byte_size(56)]
pub struct std_system_error {
    #[offset(0)]
    #[byte_size(40)]
    pub __base: std_runtime_error,
    #[offset(40)]
    #[byte_size(16)]
    code_: std_error_code,
}
impl std_system_error {
    const __VTABLE_0: std_exception_VTable = std_exception_VTable {
        __type: TypeInfo::of::<std_system_error>(c"St12system_error"),
        __cast: |__this, __type| {
            let __p = (__this)
                .derived_ptr::<std_runtime_error>(offset_of_field!(std_runtime_error, __base))
                .derived_ptr::<std_system_error>(offset_of_field!(std_system_error, __base));
            if __type == ::std::any::TypeId::of::<()>() {
                return Some(Box::new(__p.to_any().clone()));
            }
            if __type == ::std::any::TypeId::of::<std_system_error>() {
                return Some(Box::new(__p.clone()));
            }
            if __type == ::std::any::TypeId::of::<std_runtime_error>() {
                return Some(Box::new(
                    (__p).map_non_null(|__p| field_ptr!(__p, __base)).clone(),
                ));
            }
            None
        },
        __delete: |__this| {
            let __p = (__this)
                .derived_ptr::<std_runtime_error>(offset_of_field!(std_runtime_error, __base))
                .derived_ptr::<std_system_error>(offset_of_field!(std_system_error, __base));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
            __p.delete();
        },
        __destroy: |__this| {
            let __p = (__this)
                .derived_ptr::<std_runtime_error>(offset_of_field!(std_runtime_error, __base))
                .derived_ptr::<std_system_error>(offset_of_field!(std_system_error, __base));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        what: |__this| {
            std_runtime_error::what(LvalueRef::bind(
                (__this.const_cast())
                    .derived_ptr::<std_runtime_error>(offset_of_field!(std_runtime_error, __base)),
            ))
        },
    };
}
impl std_system_error {
    fn delete_virtual(__p: Ptr<std_system_error>) {
        let __p = (__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base));
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl std_system_error {
    fn destroy_virtual(this: LvalueRef<std_system_error>) {
        let __p = this.as_pointer();
        let __p = (__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base));
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl std_system_error {
    pub fn constructor_1(this: Ptr<Self>, code: std_error_code) {
        let code: Value<std_error_code> = Rc::new(RefCell::new(code));
        {
            temporary!(__tmp_28: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            std_runtime_error::constructor_1(
                field_ptr!(this, __base),
                LvalueRef::bind(temporary!(__tmp_28, {
                    std_error_code::message(
                        LvalueRef::bind(code.as_pointer()),
                        __tmp_28.as_pointer(),
                    )
                })),
            )
        };
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
        field!(field!(field!(this, __base), __base), __vptr)
            .write(VPtr::new(&std_system_error::__VTABLE_0));
        field!(this, code_).write((*code.borrow()).clone());
    }
    pub fn constructor_2(this: Ptr<Self>, code: std_error_code, what: LvalueRef<Const<Vec<i8>>>) {
        let what = what.const_cast();
        let code: Value<std_error_code> = Rc::new(RefCell::new(code));
        {
            temporary!(__tmp_30: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_29: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            std_runtime_error::constructor_1(
                field_ptr!(this, __base),
                LvalueRef::bind(temporary!(
                    __tmp_29 = Rc::new(RefCell::new({
                        let mut __s = {
                            let mut r = { (*what.upgrade().deref()).clone() };
                            r.pop();
                            (Ptr::<i8>::from_string_literal(b": "))
                                .with_c_str(|__s| r.extend_from_slice(__s));
                            r.push(0);
                            r
                        };
                        __s.append_chars(
                            (*temporary!(__tmp_30, {
                                std_error_code::message(
                                    LvalueRef::bind(code.as_pointer()),
                                    __tmp_30.as_pointer(),
                                )
                            })
                            .upgrade()
                            .deref())
                            .chars(),
                        );
                        __s
                    }))
                )),
            )
        };
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
        field!(field!(field!(this, __base), __base), __vptr)
            .write(VPtr::new(&std_system_error::__VTABLE_0));
        field!(this, code_).write((*code.borrow()).clone());
    }
    pub fn constructor_3(this: Ptr<Self>, mut code: std_error_code, mut what: Ptr<i8>) {
        {
            temporary!(__tmp_31: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            std_system_error::constructor_2(
                this.clone(),
                (code).clone(),
                LvalueRef::bind(temporary!(
                    __tmp_31 = Rc::new(RefCell::new({
                        let mut __bytes = (what).to_c_bytes();
                        __bytes.push(0);
                        __bytes
                    }))
                )),
            )
        };
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(this.clone()));
            }
        });
    }
    pub fn constructor_4(
        this: Ptr<Self>,
        mut value: i32,
        category: LvalueRef<Const<std_error_category>>,
    ) {
        let category = category.const_cast();
        std_system_error::constructor_1(this.clone(), {
            let __v: Value<std_error_code> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std_error_code::constructor_2(
                __v.as_pointer(),
                value,
                LvalueRef::bind((category).clone()),
            );
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        });
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(this.clone()));
            }
        });
    }
    pub fn constructor_5(
        this: Ptr<Self>,
        mut value: i32,
        category: LvalueRef<Const<std_error_category>>,
        what: LvalueRef<Const<Vec<i8>>>,
    ) {
        let category = category.const_cast();
        let what = what.const_cast();
        std_system_error::constructor_2(
            this.clone(),
            {
                let __v: Value<std_error_code> =
                    Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                std_error_code::constructor_2(
                    __v.as_pointer(),
                    value,
                    LvalueRef::bind((category).clone()),
                );
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            },
            LvalueRef::bind((what).clone()),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(this.clone()));
            }
        });
    }
    pub fn constructor_6(
        this: Ptr<Self>,
        mut value: i32,
        category: LvalueRef<Const<std_error_category>>,
        mut what: Ptr<i8>,
    ) {
        let category = category.const_cast();
        {
            temporary!(__tmp_32: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            std_system_error::constructor_2(
                this.clone(),
                {
                    let __v: Value<std_error_code> =
                        Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                    std_error_code::constructor_2(
                        __v.as_pointer(),
                        value,
                        LvalueRef::bind((category).clone()),
                    );
                    Rc::try_unwrap(__v).ok().unwrap().into_inner()
                },
                LvalueRef::bind(temporary!(
                    __tmp_32 = Rc::new(RefCell::new({
                        let mut __bytes = (what).to_c_bytes();
                        __bytes.push(0);
                        __bytes
                    }))
                )),
            )
        };
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(this.clone()));
            }
        });
    }
    pub fn code(this: LvalueRef<Const<Self>>) -> LvalueRef<Const<std_error_code>> {
        let this = this.const_cast();
        return LvalueRef::bind(field_ptr!(this, code_));
    }
    pub fn constructor_8(this: Ptr<Self>, _a0: LvalueRef<Const<std_system_error>>) {
        let _a0 = _a0.const_cast();
        std_runtime_error::constructor_3(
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
            .write(VPtr::new(&std_system_error::__VTABLE_0));
        field!(this, code_).write(field!(_a0, code_).cloned());
    }
    pub fn constructor_9(this: Ptr<Self>, _a0: RvalueRef<std_system_error>) {
        let _a0 = _a0.as_pointer();
        std_runtime_error::constructor_4(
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
            .write(VPtr::new(&std_system_error::__VTABLE_0));
        field!(this, code_).write({ (*_a0.upgrade().deref()).code_.clone() });
    }
}
thread_local!(
    static category_65: Value<std___cpp2rust_generic_category> = {
        let __static: Value<std___cpp2rust_generic_category> = Rc::new(RefCell::new({
            let __v: Value<std___cpp2rust_generic_category> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std___cpp2rust_generic_category::constructor_1(__v.as_pointer());
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        }));
        libcc2rs::register_static_destructor(|| {
            Destructible::destroy(ReferenceBinding::bind_lvalue(
                category_65.with(Value::clone).as_pointer(),
            ))
        });
        __static
    };
);
thread_local!(
    static category_66: Value<std___cpp2rust_system_category> = {
        let __static: Value<std___cpp2rust_system_category> = Rc::new(RefCell::new({
            let __v: Value<std___cpp2rust_system_category> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std___cpp2rust_system_category::constructor_1(__v.as_pointer());
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        }));
        libcc2rs::register_static_destructor(|| {
            Destructible::destroy(ReferenceBinding::bind_lvalue(
                category_66.with(Value::clone).as_pointer(),
            ))
        });
        __static
    };
);
pub type std__Ios_Fmtflags = i32;
pub const std__Ios_Fmtflags__S_boolalpha: std__Ios_Fmtflags = 1;
pub const std__Ios_Fmtflags__S_dec: std__Ios_Fmtflags = 2;
pub const std__Ios_Fmtflags__S_fixed: std__Ios_Fmtflags = 4;
pub const std__Ios_Fmtflags__S_hex: std__Ios_Fmtflags = 8;
pub const std__Ios_Fmtflags__S_internal: std__Ios_Fmtflags = 16;
pub const std__Ios_Fmtflags__S_left: std__Ios_Fmtflags = 32;
pub const std__Ios_Fmtflags__S_oct: std__Ios_Fmtflags = 64;
pub const std__Ios_Fmtflags__S_right: std__Ios_Fmtflags = 128;
pub const std__Ios_Fmtflags__S_scientific: std__Ios_Fmtflags = 256;
pub const std__Ios_Fmtflags__S_showbase: std__Ios_Fmtflags = 512;
pub const std__Ios_Fmtflags__S_showpoint: std__Ios_Fmtflags = 1024;
pub const std__Ios_Fmtflags__S_showpos: std__Ios_Fmtflags = 2048;
pub const std__Ios_Fmtflags__S_skipws: std__Ios_Fmtflags = 4096;
pub const std__Ios_Fmtflags__S_unitbuf: std__Ios_Fmtflags = 8192;
pub const std__Ios_Fmtflags__S_uppercase: std__Ios_Fmtflags = 16384;
pub fn operator_bitand_67(mut a: std__Ios_Fmtflags, mut b: std__Ios_Fmtflags) -> std__Ios_Fmtflags {
    return ((a as i32) & (b as i32)) as std__Ios_Fmtflags;
}
pub fn operator_bitor_68(mut a: std__Ios_Fmtflags, mut b: std__Ios_Fmtflags) -> std__Ios_Fmtflags {
    return ((a as i32) | (b as i32)) as std__Ios_Fmtflags;
}
pub fn operator_bitnot_69(mut a: std__Ios_Fmtflags) -> std__Ios_Fmtflags {
    return (!(a as i32)) as std__Ios_Fmtflags;
}
pub fn operator_bitor_assign_70(
    a: LvalueRef<std__Ios_Fmtflags>,
    mut b: std__Ios_Fmtflags,
) -> LvalueRef<Const<std__Ios_Fmtflags>> {
    let a = a.as_pointer();
    return LvalueRef::bind(
        match ({ { operator_bitor_68(a.read(), b) } }, (a).clone()) {
            (__tmp_34, __tmp_33) => {
                __tmp_33.write(__tmp_34);
                __tmp_33
            }
        },
    );
}
pub fn operator_bitand_assign_71(
    a: LvalueRef<std__Ios_Fmtflags>,
    mut b: std__Ios_Fmtflags,
) -> LvalueRef<Const<std__Ios_Fmtflags>> {
    let a = a.as_pointer();
    return LvalueRef::bind(
        match ({ { operator_bitand_67(a.read(), b) } }, (a).clone()) {
            (__tmp_36, __tmp_35) => {
                __tmp_35.write(__tmp_36);
                __tmp_35
            }
        },
    );
}
pub type std__Ios_Openmode = i32;
pub const std__Ios_Openmode__S_app: std__Ios_Openmode = 1;
pub const std__Ios_Openmode__S_ate: std__Ios_Openmode = 2;
pub const std__Ios_Openmode__S_bin: std__Ios_Openmode = 4;
pub const std__Ios_Openmode__S_in: std__Ios_Openmode = 8;
pub const std__Ios_Openmode__S_out: std__Ios_Openmode = 16;
pub const std__Ios_Openmode__S_trunc: std__Ios_Openmode = 32;
pub const std__Ios_Openmode__S_noreplace: std__Ios_Openmode = 64;
pub fn operator_bitand_72(mut a: std__Ios_Openmode, mut b: std__Ios_Openmode) -> std__Ios_Openmode {
    return ((a as i32) & (b as i32)) as std__Ios_Openmode;
}
pub fn operator_bitor_73(mut a: std__Ios_Openmode, mut b: std__Ios_Openmode) -> std__Ios_Openmode {
    return ((a as i32) | (b as i32)) as std__Ios_Openmode;
}
pub type std__Ios_Iostate = i32;
pub const std__Ios_Iostate__S_goodbit: std__Ios_Iostate = 0;
pub const std__Ios_Iostate__S_badbit: std__Ios_Iostate = 1;
pub const std__Ios_Iostate__S_eofbit: std__Ios_Iostate = 2;
pub const std__Ios_Iostate__S_failbit: std__Ios_Iostate = 4;
pub fn operator_bitand_74(mut a: std__Ios_Iostate, mut b: std__Ios_Iostate) -> std__Ios_Iostate {
    return ((a as i32) & (b as i32)) as std__Ios_Iostate;
}
pub fn operator_bitor_75(mut a: std__Ios_Iostate, mut b: std__Ios_Iostate) -> std__Ios_Iostate {
    return ((a as i32) | (b as i32)) as std__Ios_Iostate;
}
pub fn operator_bitor_assign_76(
    a: LvalueRef<std__Ios_Iostate>,
    mut b: std__Ios_Iostate,
) -> LvalueRef<Const<std__Ios_Iostate>> {
    let a = a.as_pointer();
    return LvalueRef::bind(
        match ({ { operator_bitor_75(a.read(), b) } }, (a).clone()) {
            (__tmp_38, __tmp_37) => {
                __tmp_37.write(__tmp_38);
                __tmp_37
            }
        },
    );
}
pub type std__Ios_Seekdir = i32;
pub const std__Ios_Seekdir__S_beg: std__Ios_Seekdir = 0;
pub const std__Ios_Seekdir__S_cur: std__Ios_Seekdir = 1;
pub const std__Ios_Seekdir__S_end: std__Ios_Seekdir = 2;
pub type std_io_errc = i32;
pub const std_io_errc_stream: std_io_errc = 1;
#[derive(TypeTraits)]
#[is_three_way_comparable]
#[derive(CppRecord, Destructible)]
#[virtual_delete]
#[byte_size(8)]
pub struct std___cpp2rust_iostream_category {
    #[offset(0)]
    #[byte_size(8)]
    pub __base: std_error_category,
}
impl std___cpp2rust_iostream_category {
    const __VTABLE_0: std_error_category_VTable = std_error_category_VTable {
        __type: TypeInfo::of::<std___cpp2rust_iostream_category>(
            c"St28__cpp2rust_iostream_category",
        ),
        __cast: |__this, __type| {
            let __p = (__this).derived_ptr::<std___cpp2rust_iostream_category>(offset_of_field!(
                std___cpp2rust_iostream_category,
                __base
            ));
            if __type == ::std::any::TypeId::of::<()>() {
                return Some(Box::new(__p.to_any().clone()));
            }
            if __type == ::std::any::TypeId::of::<std___cpp2rust_iostream_category>() {
                return Some(Box::new(__p.clone()));
            }
            None
        },
        __delete: |__this| {
            let __p = (__this).derived_ptr::<std___cpp2rust_iostream_category>(offset_of_field!(
                std___cpp2rust_iostream_category,
                __base
            ));
            __p.delete();
        },
        __destroy: |__this| {
            let __p = (__this).derived_ptr::<std___cpp2rust_iostream_category>(offset_of_field!(
                std___cpp2rust_iostream_category,
                __base
            ));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        name: |__this| {
            std___cpp2rust_iostream_category::name(LvalueRef::bind(
                (__this.const_cast()).derived_ptr::<std___cpp2rust_iostream_category>(
                    offset_of_field!(std___cpp2rust_iostream_category, __base),
                ),
            ))
        },
        message: |__this, __a0, __a1| {
            std___cpp2rust_iostream_category::message(
                LvalueRef::bind(
                    (__this.const_cast()).derived_ptr::<std___cpp2rust_iostream_category>(
                        offset_of_field!(std___cpp2rust_iostream_category, __base),
                    ),
                ),
                __a0,
                __a1,
            )
        },
        default_error_condition: |__this, __a0| {
            std_error_category::default_error_condition(LvalueRef::bind(__this.const_cast()), __a0)
        },
        equivalent_8: |__this, __a0, __a1| {
            std_error_category::equivalent_8(LvalueRef::bind(__this.const_cast()), __a0, __a1)
        },
        equivalent_9: |__this, __a0, __a1| {
            std_error_category::equivalent_9(LvalueRef::bind(__this.const_cast()), __a0, __a1)
        },
    };
    pub fn name_virtual(this: LvalueRef<Const<std___cpp2rust_iostream_category>>) -> Ptr<i8> {
        std_error_category::name_virtual(LvalueRef::bind(
            (this.const_cast()).map_non_null(|__p| field_ptr!(__p, __base)),
        ))
    }
    pub fn message_virtual(
        this: LvalueRef<Const<std___cpp2rust_iostream_category>>,
        __a0: Ptr<Vec<i8>>,
        __a1: i32,
    ) {
        std_error_category::message_virtual(
            LvalueRef::bind((this.const_cast()).map_non_null(|__p| field_ptr!(__p, __base))),
            __a0,
            __a1,
        )
    }
}
impl std___cpp2rust_iostream_category {
    fn delete_virtual(__p: Ptr<std___cpp2rust_iostream_category>) {
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl std___cpp2rust_iostream_category {
    fn destroy_virtual(this: LvalueRef<std___cpp2rust_iostream_category>) {
        let __p = this.as_pointer();
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl std___cpp2rust_iostream_category {
    pub fn name(this: LvalueRef<Const<Self>>) -> Ptr<i8> {
        let this = this.const_cast();
        return Ptr::<i8>::from_string_literal(b"iostream");
    }
    pub fn message(this: LvalueRef<Const<Self>>, __return: Ptr<Vec<i8>>, mut code: i32) {
        let this = this.const_cast();
        __return.write({
            let mut __bytes = (if code == (std_io_errc_stream as i32) {
                Ptr::<i8>::from_string_literal(b"iostream error")
            } else {
                Ptr::<i8>::from_string_literal(b"Unknown error")
            })
            .to_c_bytes();
            __bytes.push(0);
            __bytes
        });
        return;
    }
    pub fn constructor_1(this: Ptr<Self>) {
        std_error_category::constructor_1(field_ptr!(this, __base));
        field!(field!(this, __base), __vptr)
            .write(VPtr::new(&std___cpp2rust_iostream_category::__VTABLE_0));
    }
}
pub fn iostream_category_77() -> LvalueRef<Const<std_error_category>> {
    let _ = category_78.with(|_| ());
    return LvalueRef::bind(field_ptr!(category_78.with(|v| v.as_pointer()), __base));
}
pub fn make_error_code_62(mut code: std_io_errc) -> std_error_code {
    return {
        let __v: Value<std_error_code> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        std_error_code::constructor_2(
            __v.as_pointer(),
            code as i32,
            LvalueRef::bind(({ iostream_category_77() }).const_cast()),
        );
        Rc::try_unwrap(__v).ok().unwrap().into_inner()
    };
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Trivial)]
#[byte_size(32)]
pub struct std___cpp2rust_stream_word {
    #[offset(0)]
    pub index: i32,
    #[offset(8)]
    pub number: i64,
    #[offset(16)]
    #[byte_size(8)]
    pub pointer: AnyPtr,
    #[offset(24)]
    #[byte_size(8)]
    pub next: Ptr<std___cpp2rust_stream_word>,
}
thread_local!(
    pub static boolalpha_79: Value<std__Ios_Fmtflags> =
        Rc::new(RefCell::new(std__Ios_Fmtflags__S_boolalpha));
);
thread_local!(
    pub static dec_80: Value<std__Ios_Fmtflags> = Rc::new(RefCell::new(std__Ios_Fmtflags__S_dec));
);
thread_local!(
    pub static fixed_81: Value<std__Ios_Fmtflags> =
        Rc::new(RefCell::new(std__Ios_Fmtflags__S_fixed));
);
thread_local!(
    pub static hex_82: Value<std__Ios_Fmtflags> = Rc::new(RefCell::new(std__Ios_Fmtflags__S_hex));
);
thread_local!(
    pub static internal_83: Value<std__Ios_Fmtflags> =
        Rc::new(RefCell::new(std__Ios_Fmtflags__S_internal));
);
thread_local!(
    pub static left_84: Value<std__Ios_Fmtflags> = Rc::new(RefCell::new(std__Ios_Fmtflags__S_left));
);
thread_local!(
    pub static oct_85: Value<std__Ios_Fmtflags> = Rc::new(RefCell::new(std__Ios_Fmtflags__S_oct));
);
thread_local!(
    pub static right_86: Value<std__Ios_Fmtflags> =
        Rc::new(RefCell::new(std__Ios_Fmtflags__S_right));
);
thread_local!(
    pub static scientific_87: Value<std__Ios_Fmtflags> =
        Rc::new(RefCell::new(std__Ios_Fmtflags__S_scientific));
);
thread_local!(
    pub static showbase_88: Value<std__Ios_Fmtflags> =
        Rc::new(RefCell::new(std__Ios_Fmtflags__S_showbase));
);
thread_local!(
    pub static showpoint_89: Value<std__Ios_Fmtflags> =
        Rc::new(RefCell::new(std__Ios_Fmtflags__S_showpoint));
);
thread_local!(
    pub static showpos_90: Value<std__Ios_Fmtflags> =
        Rc::new(RefCell::new(std__Ios_Fmtflags__S_showpos));
);
thread_local!(
    pub static skipws_91: Value<std__Ios_Fmtflags> =
        Rc::new(RefCell::new(std__Ios_Fmtflags__S_skipws));
);
thread_local!(
    pub static unitbuf_92: Value<std__Ios_Fmtflags> =
        Rc::new(RefCell::new(std__Ios_Fmtflags__S_unitbuf));
);
thread_local!(
    pub static uppercase_93: Value<std__Ios_Fmtflags> =
        Rc::new(RefCell::new(std__Ios_Fmtflags__S_uppercase));
);
thread_local!(
    pub static adjustfield_94: Value<std__Ios_Fmtflags> = Rc::new(RefCell::new({
        operator_bitor_68(
            { operator_bitor_68(std__Ios_Fmtflags__S_left, std__Ios_Fmtflags__S_right) },
            std__Ios_Fmtflags__S_internal,
        )
    }));
);
thread_local!(
    pub static basefield_95: Value<std__Ios_Fmtflags> = Rc::new(RefCell::new({
        operator_bitor_68(
            { operator_bitor_68(std__Ios_Fmtflags__S_dec, std__Ios_Fmtflags__S_oct) },
            std__Ios_Fmtflags__S_hex,
        )
    }));
);
thread_local!(
    pub static floatfield_96: Value<std__Ios_Fmtflags> = Rc::new(RefCell::new({
        operator_bitor_68(std__Ios_Fmtflags__S_scientific, std__Ios_Fmtflags__S_fixed)
    }));
);
thread_local!(
    pub static badbit_97: Value<std__Ios_Iostate> =
        Rc::new(RefCell::new(std__Ios_Iostate__S_badbit));
);
thread_local!(
    pub static eofbit_98: Value<std__Ios_Iostate> =
        Rc::new(RefCell::new(std__Ios_Iostate__S_eofbit));
);
thread_local!(
    pub static failbit_99: Value<std__Ios_Iostate> =
        Rc::new(RefCell::new(std__Ios_Iostate__S_failbit));
);
thread_local!(
    pub static goodbit_100: Value<std__Ios_Iostate> =
        Rc::new(RefCell::new(std__Ios_Iostate__S_goodbit));
);
thread_local!(
    pub static app_101: Value<std__Ios_Openmode> = Rc::new(RefCell::new(std__Ios_Openmode__S_app));
);
thread_local!(
    pub static ate_102: Value<std__Ios_Openmode> = Rc::new(RefCell::new(std__Ios_Openmode__S_ate));
);
thread_local!(
    pub static binary_103: Value<std__Ios_Openmode> =
        Rc::new(RefCell::new(std__Ios_Openmode__S_bin));
);
thread_local!(
    pub static in_104: Value<std__Ios_Openmode> = Rc::new(RefCell::new(std__Ios_Openmode__S_in));
);
thread_local!(
    pub static out_105: Value<std__Ios_Openmode> = Rc::new(RefCell::new(std__Ios_Openmode__S_out));
);
thread_local!(
    pub static trunc_106: Value<std__Ios_Openmode> =
        Rc::new(RefCell::new(std__Ios_Openmode__S_trunc));
);
thread_local!(
    pub static __noreplace_107: Value<std__Ios_Openmode> =
        Rc::new(RefCell::new(std__Ios_Openmode__S_noreplace));
);
thread_local!(
    pub static beg_108: Value<std__Ios_Seekdir> = Rc::new(RefCell::new(std__Ios_Seekdir__S_beg));
);
thread_local!(
    pub static cur_109: Value<std__Ios_Seekdir> = Rc::new(RefCell::new(std__Ios_Seekdir__S_cur));
);
thread_local!(
    pub static end_110: Value<std__Ios_Seekdir> = Rc::new(RefCell::new(std__Ios_Seekdir__S_end));
);
pub type std_ios_base_event = u32;
pub const std_ios_base_event_erase_event: std_ios_base_event = 0;
pub const std_ios_base_event_imbue_event: std_ios_base_event = 1;
pub const std_ios_base_event_copyfmt_event: std_ios_base_event = 2;
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[virtual_delete]
#[memberwise(copy_assign, move_assign)]
#[byte_size(56)]
pub struct std_ios_base_failure {
    #[offset(0)]
    #[byte_size(56)]
    pub __base: std_system_error,
}
impl std_ios_base_failure {
    const __VTABLE_0: std_exception_VTable = std_exception_VTable {
        __type: TypeInfo::of::<std_ios_base_failure>(c"NSt8ios_base7failureE"),
        __cast: |__this, __type| {
            let __p = (__this)
                .derived_ptr::<std_runtime_error>(offset_of_field!(std_runtime_error, __base))
                .derived_ptr::<std_system_error>(offset_of_field!(std_system_error, __base))
                .derived_ptr::<std_ios_base_failure>(offset_of_field!(
                    std_ios_base_failure,
                    __base
                ));
            if __type == ::std::any::TypeId::of::<()>() {
                return Some(Box::new(__p.to_any().clone()));
            }
            if __type == ::std::any::TypeId::of::<std_ios_base_failure>() {
                return Some(Box::new(__p.clone()));
            }
            if __type == ::std::any::TypeId::of::<std_system_error>() {
                return Some(Box::new(
                    (__p).map_non_null(|__p| field_ptr!(__p, __base)).clone(),
                ));
            }
            if __type == ::std::any::TypeId::of::<std_runtime_error>() {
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
                .derived_ptr::<std_runtime_error>(offset_of_field!(std_runtime_error, __base))
                .derived_ptr::<std_system_error>(offset_of_field!(std_system_error, __base))
                .derived_ptr::<std_ios_base_failure>(offset_of_field!(
                    std_ios_base_failure,
                    __base
                ));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
            __p.delete();
        },
        __destroy: |__this| {
            let __p = (__this)
                .derived_ptr::<std_runtime_error>(offset_of_field!(std_runtime_error, __base))
                .derived_ptr::<std_system_error>(offset_of_field!(std_system_error, __base))
                .derived_ptr::<std_ios_base_failure>(offset_of_field!(
                    std_ios_base_failure,
                    __base
                ));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        what: |__this| {
            std_runtime_error::what(LvalueRef::bind(
                (__this.const_cast())
                    .derived_ptr::<std_runtime_error>(offset_of_field!(std_runtime_error, __base)),
            ))
        },
    };
}
impl std_ios_base_failure {
    fn delete_virtual(__p: Ptr<std_ios_base_failure>) {
        let __p = (__p)
            .map_non_null(|__p| field_ptr!(field_ptr!(field_ptr!(__p, __base), __base), __base));
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl std_ios_base_failure {
    fn destroy_virtual(this: LvalueRef<std_ios_base_failure>) {
        let __p = this.as_pointer();
        let __p = (__p)
            .map_non_null(|__p| field_ptr!(field_ptr!(field_ptr!(__p, __base), __base), __base));
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl std_ios_base_failure {
    pub fn constructor_1(
        this: Ptr<Self>,
        message: LvalueRef<Const<Vec<i8>>>,
        code: LvalueRef<Const<std_error_code>>,
    ) {
        let message = message.const_cast();
        let code = code.const_cast();
        std_system_error::constructor_2(
            field_ptr!(this, __base),
            code.read(),
            LvalueRef::bind((message).clone()),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
        field!(field!(field!(field!(this, __base), __base), __base), __vptr)
            .write(VPtr::new(&std_ios_base_failure::__VTABLE_0));
    }
    pub fn constructor_2(
        this: Ptr<Self>,
        mut message: Ptr<i8>,
        code: LvalueRef<Const<std_error_code>>,
    ) {
        let code = code.const_cast();
        std_system_error::constructor_3(field_ptr!(this, __base), code.read(), (message).clone());
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
        field!(field!(field!(field!(this, __base), __base), __base), __vptr)
            .write(VPtr::new(&std_ios_base_failure::__VTABLE_0));
    }
    pub fn constructor_4(this: Ptr<Self>, _a0: LvalueRef<Const<std_ios_base_failure>>) {
        let _a0 = _a0.const_cast();
        std_system_error::constructor_8(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
        field!(field!(field!(field!(this, __base), __base), __base), __vptr)
            .write(VPtr::new(&std_ios_base_failure::__VTABLE_0));
    }
    pub fn constructor_5(this: Ptr<Self>, _a0: RvalueRef<std_ios_base_failure>) {
        let _a0 = _a0.as_pointer();
        std_system_error::constructor_9(
            field_ptr!(this, __base),
            RvalueRef::bind(field_ptr!(_a0, __base)),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
        field!(field!(field!(field!(this, __base), __base), __base), __vptr)
            .write(VPtr::new(&std_ios_base_failure::__VTABLE_0));
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
#[byte_size(1)]
pub struct std_ios_base_Init {}
impl std_ios_base_Init {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
}
impl Destructible for std_ios_base_Init {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
    }
}
impl Default for std_ios_base_Init {
    fn default() -> Self {
        { std_ios_base_Init {} }
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Trivial)]
#[byte_size(24)]
pub struct std_ios_base___callback {
    #[offset(0)]
    #[byte_size(8)]
    pub function: FnPtr<fn(std_ios_base_event, LvalueRef<std_ios_base>, i32)>,
    #[offset(8)]
    pub index: i32,
    #[offset(16)]
    #[byte_size(8)]
    pub next: Ptr<std_ios_base___callback>,
}
#[derive(TypeTraits, CppRecord)]
#[byte_size(64)]
pub struct std_ios_base {
    #[offset(0)]
    #[byte_size(8)]
    pub __vptr: VPtr<std_ios_base_VTable>,
    #[offset(8)]
    flags_: std__Ios_Fmtflags,
    #[offset(16)]
    precision_: isize,
    #[offset(24)]
    width_: isize,
    #[offset(32)]
    state_: std__Ios_Iostate,
    #[offset(36)]
    exceptions_: std__Ios_Iostate,
    #[offset(40)]
    #[byte_size(8)]
    callbacks_: Ptr<std_ios_base___callback>,
    #[offset(48)]
    #[byte_size(8)]
    words_: Ptr<std___cpp2rust_stream_word>,
    #[offset(56)]
    #[byte_size(8)]
    locale_: std_locale,
}
pub struct std_ios_base_VTable {
    pub __type: TypeInfo,
    pub __cast: fn(Ptr<std_ios_base>, ::std::any::TypeId) -> Option<Box<dyn ::std::any::Any>>,
    pub __delete: fn(Ptr<std_ios_base>),
    pub __destroy: fn(Ptr<std_ios_base>),
}
impl std_ios_base {
    const __VTABLE_0: std_ios_base_VTable = std_ios_base_VTable {
        __type: TypeInfo::of::<std_ios_base>(c"St8ios_base"),
        __cast: |__this, __type| {
            let __p = __this;
            if __type == ::std::any::TypeId::of::<()>() {
                return Some(Box::new(__p.to_any().clone()));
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
    };
}
impl std_ios_base {
    fn delete_virtual(__p: Ptr<std_ios_base>) {
        let __p = __p.clone();
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl std_ios_base {
    fn destroy_virtual(this: LvalueRef<std_ios_base>) {
        let __p = this.as_pointer();
        let __p = __p.clone();
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl std_ios_base {
    pub fn flags_4(this: LvalueRef<Const<Self>>) -> std__Ios_Fmtflags {
        let this = this.const_cast();
        return field!(this, flags_).read();
    }
    pub fn flags_5(this: LvalueRef<Self>, mut flags: std__Ios_Fmtflags) -> std__Ios_Fmtflags {
        let this = this.as_pointer();
        let mut old: std__Ios_Fmtflags = field!(this, flags_).read();
        field!(this, flags_).write(flags);
        return old;
    }
    pub fn setf_6(this: LvalueRef<Self>, mut flags: std__Ios_Fmtflags) -> std__Ios_Fmtflags {
        let this = this.as_pointer();
        let mut old: std__Ios_Fmtflags = field!(this, flags_).read();
        operator_bitor_assign_70(LvalueRef::bind(field_ptr!(this, flags_)), flags);
        return old;
    }
    pub fn setf_7(
        this: LvalueRef<Self>,
        mut flags: std__Ios_Fmtflags,
        mut mask: std__Ios_Fmtflags,
    ) -> std__Ios_Fmtflags {
        let this = this.as_pointer();
        let mut old: std__Ios_Fmtflags = field!(this, flags_).read();
        let __rhs = {
            operator_bitor_68(
                { operator_bitand_67(field!(this, flags_).read(), { operator_bitnot_69(mask) }) },
                { operator_bitand_67(flags, mask) },
            )
        };
        field!(this, flags_).write(__rhs);
        return old;
    }
    pub fn unsetf(this: LvalueRef<Self>, mut mask: std__Ios_Fmtflags) {
        let this = this.as_pointer();
        operator_bitand_assign_71(LvalueRef::bind(field_ptr!(this, flags_)), {
            operator_bitnot_69(mask)
        });
    }
    pub fn precision_9(this: LvalueRef<Const<Self>>) -> isize {
        let this = this.const_cast();
        return field!(this, precision_).read();
    }
    pub fn precision_10(this: LvalueRef<Self>, mut precision: isize) -> isize {
        let this = this.as_pointer();
        let mut old: isize = field!(this, precision_).read();
        field!(this, precision_).write(precision);
        return old;
    }
    pub fn width_11(this: LvalueRef<Const<Self>>) -> isize {
        let this = this.const_cast();
        return field!(this, width_).read();
    }
    pub fn width_12(this: LvalueRef<Self>, mut width: isize) -> isize {
        let this = this.as_pointer();
        let mut old: isize = field!(this, width_).read();
        field!(this, width_).write(width);
        return old;
    }
    pub fn sync_with_stdio(mut sync: bool) -> bool {
        let mut old: bool = synced_111.with(|rc| *rc.borrow());
        synced_111.with(|rc| *rc.borrow_mut() = sync);
        return old;
    }
    pub fn imbue(
        this: LvalueRef<Self>,
        __return: Ptr<std_locale>,
        loc: LvalueRef<Const<std_locale>>,
    ) {
        let this = this.as_pointer();
        let loc = loc.const_cast();
        let old: Ptr<std_locale> = __return.clone();
        std_locale::constructor_2(__return.clone(), LvalueRef::bind(field_ptr!(this, locale_)));
        let _returned_old = ::libcc2rs::ReturnGuard::new({
            let __object = __return.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(__object.offset(0)));
            }
        });
        std_locale::copy_assign(
            LvalueRef::bind(field_ptr!(this, locale_)),
            LvalueRef::bind((loc).clone()),
        );
        {
            std_ios_base::__notify(
                LvalueRef::bind(this.clone()),
                std_ios_base_event_imbue_event,
            )
        };
        _returned_old.release();
        return;
    }
    pub fn getloc(this: LvalueRef<Const<Self>>, __return: Ptr<std_locale>) {
        let this = this.const_cast();
        std_locale::constructor_2(__return.clone(), LvalueRef::bind(field_ptr!(this, locale_)));
        return;
    }
    pub fn _M_getloc(this: LvalueRef<Const<Self>>) -> LvalueRef<Const<std_locale>> {
        let this = this.const_cast();
        return LvalueRef::bind(field_ptr!(this, locale_));
    }
    pub fn xalloc() -> i32 {
        return (*next_112.with(Value::clone).borrow_mut()).postfix_inc();
    }
    pub fn iword(this: LvalueRef<Self>, mut index: i32) -> LvalueRef<i64> {
        let this = this.as_pointer();
        let word: Ptr<std___cpp2rust_stream_word> =
            ({ std_ios_base::__word(LvalueRef::bind(this.clone()), index) }).as_pointer();
        {
            std_ios_base::__check_word(LvalueRef::bind(this.clone()), index)
        };
        return LvalueRef::bind(field_ptr!(word, number));
    }
    pub fn pword(this: LvalueRef<Self>, mut index: i32) -> LvalueRef<AnyPtr> {
        let this = this.as_pointer();
        let word: Ptr<std___cpp2rust_stream_word> =
            ({ std_ios_base::__word(LvalueRef::bind(this.clone()), index) }).as_pointer();
        {
            std_ios_base::__check_word(LvalueRef::bind(this.clone()), index)
        };
        return LvalueRef::bind(field_ptr!(word, pointer));
    }
    pub fn register_callback(
        this: LvalueRef<Self>,
        mut function: FnPtr<fn(std_ios_base_event, LvalueRef<std_ios_base>, i32)>,
        mut index: i32,
    ) {
        let this = this.as_pointer();
        field!(this, callbacks_).write(Ptr::alloc(std_ios_base___callback {
            function: (function).clone(),
            index: index,
            next: field!(this, callbacks_).cloned(),
        }));
    }
    fn constructor_2(this: Ptr<Self>) {
        field!(this, __vptr).write(VPtr::new(&std_ios_base::__VTABLE_0));
        field!(this, flags_)
            .write({ operator_bitor_68(4096 as std__Ios_Fmtflags, 2 as std__Ios_Fmtflags) });
        field!(this, precision_).write(6_isize);
        field!(this, width_).write(0_isize);
        field!(this, state_).write(0 as std__Ios_Iostate);
        field!(this, exceptions_).write(0 as std__Ios_Iostate);
        field!(this, callbacks_).write(Ptr::<std_ios_base___callback>::null());
        field!(this, words_).write(Ptr::<std___cpp2rust_stream_word>::null());
        std_locale::constructor_1(field_ptr!(this, locale_));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, locale_)));
            }
        });
    }
    fn __notify(this: LvalueRef<Self>, mut event: std_ios_base_event) {
        let this = this.as_pointer();
        {
            let mut it: Ptr<std_ios_base___callback> = field!(this, callbacks_).cloned();
            'loop_: while !((it).is_null()) {
                'for_body: {
                    {
                        field!(it, function).cloned().call(
                            event,
                            LvalueRef::bind((this).clone()),
                            field!(it, index).read(),
                        )
                    };
                }
                it = field!(it, next).cloned();
            }
        }
    }
    fn __forget(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        'loop_: while !((field!(this, callbacks_).cloned()).is_null()) {
            let mut next: Ptr<std_ios_base___callback> =
                field!(field!(this, callbacks_).cloned(), next).cloned();
            field!(this, callbacks_).cloned().delete();
            field!(this, callbacks_).write((next).clone());
        }
        'loop_: while !((field!(this, words_).cloned()).is_null()) {
            let mut next: Ptr<std___cpp2rust_stream_word> =
                field!(field!(this, words_).cloned(), next).cloned();
            field!(this, words_).cloned().delete();
            field!(this, words_).write((next).clone());
        }
    }
    fn __check_word(this: LvalueRef<Self>, mut index: i32) {
        let this = this.as_pointer();
        if (index < 0) || (index == 2147483647) {
            let word: Ptr<std___cpp2rust_stream_word> =
                ({ std_ios_base::__word(LvalueRef::bind(this.clone()), index) }).as_pointer();
            field!(word, number).write(0_i64);
            field!(word, pointer).write(AnyPtr::default());
            operator_bitor_assign_76(
                LvalueRef::bind(field_ptr!(this, state_)),
                1 as std__Ios_Iostate,
            );
            if ({ operator_bitand_74(field!(this, exceptions_).read(), 1 as std__Ios_Iostate) })
                != 0
            {
                {
                    temporary!(__tmp_39: Value<std_error_code > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                    ::libcc2rs::throw(
                        {
                            let __p = Ptr::alloc(
                                <std_ios_base_failure as ZeroInitialization>::zero_init(),
                            );
                            std_ios_base_failure::constructor_2(
                                __p.clone(),
                                Ptr::<i8>::from_string_literal(b"ios_base::iword"),
                                LvalueRef::bind(temporary!(
                                    __tmp_39,
                                    std_error_code::constructor_3_1(
                                        __tmp_39.as_pointer(),
                                        std_io_errc_stream
                                    )
                                )),
                            );
                            __p
                        },
                        "failure",
                        [
                            ("NSt8ios_base7failureE", |__p| Box::new(__p)),
                            ("St12system_error", |__p| {
                                Box::new((__p).map_non_null(|__p| field_ptr!(__p, __base)))
                            }),
                            ("St13runtime_error", |__p| {
                                Box::new((__p).map_non_null(|__p| {
                                    field_ptr!(field_ptr!(__p, __base), __base)
                                }))
                            }),
                            ("St9exception", |__p| {
                                Box::new((__p).map_non_null(|__p| {
                                    field_ptr!(field_ptr!(field_ptr!(__p, __base), __base), __base)
                                }))
                            }),
                        ],
                    )
                };
            }
        }
    }
    fn __word(this: LvalueRef<Self>, mut index: i32) -> LvalueRef<std___cpp2rust_stream_word> {
        let this = this.as_pointer();
        {
            let mut it: Ptr<std___cpp2rust_stream_word> = field!(this, words_).cloned();
            'loop_: while !((it).is_null()) {
                'for_body: {
                    if { field!(it, index).read() } == { index } {
                        return LvalueRef::bind(it);
                    }
                }
                it = field!(it, next).cloned();
            }
        }
        field!(this, words_).write(Ptr::alloc(std___cpp2rust_stream_word {
            index: index,
            number: 0_i64,
            pointer: AnyPtr::default(),
            next: field!(this, words_).cloned(),
        }));
        return LvalueRef::bind(field!(this, words_).cloned());
    }
    fn __copy_format(this: LvalueRef<Self>, other: LvalueRef<Const<std_ios_base>>) {
        let this = this.as_pointer();
        let other = other.const_cast();
        {
            std_ios_base::__forget(LvalueRef::bind(this.clone()))
        };
        let mut last: Ptr<Ptr<std_ios_base___callback>> = field_ptr!(this, callbacks_);
        {
            let mut it: Ptr<std_ios_base___callback> = field!(other, callbacks_).cloned();
            'loop_: while !((it).is_null()) {
                'for_body: {
                    last.write(Ptr::alloc(std_ios_base___callback {
                        function: field!(it, function).cloned(),
                        index: field!(it, index).read(),
                        next: Ptr::<std_ios_base___callback>::null(),
                    }));
                    last = field_ptr!(last.read(), next);
                }
                it = field!(it, next).cloned();
            }
        }
        {
            let mut it: Ptr<std___cpp2rust_stream_word> = field!(other, words_).cloned();
            'loop_: while !((it).is_null()) {
                'for_body: {
                    let word: Ptr<std___cpp2rust_stream_word> = ({
                        std_ios_base::__word(
                            LvalueRef::bind(this.clone()),
                            field!(it, index).read(),
                        )
                    })
                    .as_pointer();
                    field!(word, number).write(field!(it, number).read());
                    field!(word, pointer).write(field!(it, pointer).cloned());
                }
                it = field!(it, next).cloned();
            }
        }
        field!(this, flags_).write(field!(other, flags_).read());
        field!(this, precision_).write(field!(other, precision_).read());
        field!(this, width_).write(field!(other, width_).read());
        std_locale::copy_assign(
            LvalueRef::bind(field_ptr!(this, locale_)),
            LvalueRef::bind(field_ptr!(other, locale_)),
        );
    }
    fn __swap_format(this: LvalueRef<Self>, other: LvalueRef<std_ios_base>) {
        let this = this.as_pointer();
        let other = other.as_pointer();
        swap(
            (field_ptr!(this, flags_)).bind_lvalue(),
            (field_ptr!(other, flags_)).bind_lvalue(),
        );
        swap(
            ((field_ptr!(this, precision_)).reinterpret_cast::<i64>()).bind_lvalue(),
            ((field_ptr!(other, precision_)).reinterpret_cast::<i64>()).bind_lvalue(),
        );
        swap(
            ((field_ptr!(this, width_)).reinterpret_cast::<i64>()).bind_lvalue(),
            ((field_ptr!(other, width_)).reinterpret_cast::<i64>()).bind_lvalue(),
        );
        swap(
            (field_ptr!(this, state_)).bind_lvalue(),
            (field_ptr!(other, state_)).bind_lvalue(),
        );
        swap(
            (field_ptr!(this, exceptions_)).bind_lvalue(),
            (field_ptr!(other, exceptions_)).bind_lvalue(),
        );
        swap(
            (field_ptr!(this, callbacks_)).bind_lvalue(),
            (field_ptr!(other, callbacks_)).bind_lvalue(),
        );
        swap(
            (field_ptr!(this, words_)).bind_lvalue(),
            (field_ptr!(other, words_)).bind_lvalue(),
        );
        swap(
            (field_ptr!(this, locale_)).bind_lvalue(),
            (field_ptr!(other, locale_)).bind_lvalue(),
        );
    }
}
impl Destructible for std_ios_base {
    fn destroy(this: LvalueRef<Self>) {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.as_pointer();
        field!(this, __vptr).write(VPtr::new(&std_ios_base::__VTABLE_0));
        {
            std_ios_base::__notify(
                LvalueRef::bind(this.clone()),
                std_ios_base_event_erase_event,
            )
        };
        {
            std_ios_base::__forget(LvalueRef::bind(this.clone()))
        };
        Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, locale_)));
    }
    fn delete_object(this: Ptr<Self>) {
        Self::delete_virtual(this)
    }
}
pub fn dec_113(stream: LvalueRef<std_ios_base>) -> LvalueRef<std_ios_base> {
    let stream = stream.as_pointer();
    {
        std_ios_base::setf_7(
            LvalueRef::bind((stream).clone()),
            2 as std__Ios_Fmtflags,
            74 as std__Ios_Fmtflags,
        )
    };
    return LvalueRef::bind((stream).clone());
}
pub fn hex_114(stream: LvalueRef<std_ios_base>) -> LvalueRef<std_ios_base> {
    let stream = stream.as_pointer();
    {
        std_ios_base::setf_7(
            LvalueRef::bind((stream).clone()),
            8 as std__Ios_Fmtflags,
            74 as std__Ios_Fmtflags,
        )
    };
    return LvalueRef::bind((stream).clone());
}
thread_local!(
    static category_78: Value<std___cpp2rust_iostream_category> = {
        let __static: Value<std___cpp2rust_iostream_category> = Rc::new(RefCell::new({
            let __v: Value<std___cpp2rust_iostream_category> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std___cpp2rust_iostream_category::constructor_1(__v.as_pointer());
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        }));
        libcc2rs::register_static_destructor(|| {
            Destructible::destroy(ReferenceBinding::bind_lvalue(
                category_78.with(Value::clone).as_pointer(),
            ))
        });
        __static
    };
);
thread_local!(
    static synced_111: Value<bool> = Rc::new(RefCell::new(true));
);
thread_local!(
    static next_112: Value<i32> = Rc::new(RefCell::new(0));
);
#[derive(TypeTraits, CppRecord, MoveAssignable)]
#[byte_size(64)]
pub struct std_basic_streambuf_char__std_char_traits_char__ {
    #[offset(0)]
    #[byte_size(8)]
    pub __vptr: VPtr<std_basic_streambuf_char__std_char_traits_char___VTable>,
    #[offset(8)]
    #[byte_size(8)]
    eback_: Ptr<i8>,
    #[offset(16)]
    #[byte_size(8)]
    gptr_: Ptr<i8>,
    #[offset(24)]
    #[byte_size(8)]
    egptr_: Ptr<i8>,
    #[offset(32)]
    #[byte_size(8)]
    pbase_: Ptr<i8>,
    #[offset(40)]
    #[byte_size(8)]
    pptr_: Ptr<i8>,
    #[offset(48)]
    #[byte_size(8)]
    epptr_: Ptr<i8>,
    #[offset(56)]
    #[byte_size(8)]
    locale_: std_locale,
}
pub struct std_basic_streambuf_char__std_char_traits_char___VTable {
    pub __type: TypeInfo,
    pub __cast: fn(
        Ptr<std_basic_streambuf_char__std_char_traits_char__>,
        ::std::any::TypeId,
    ) -> Option<Box<dyn ::std::any::Any>>,
    pub __delete: fn(Ptr<std_basic_streambuf_char__std_char_traits_char__>),
    pub __destroy: fn(Ptr<std_basic_streambuf_char__std_char_traits_char__>),
    pub imbue: fn(
        LvalueRef<std_basic_streambuf_char__std_char_traits_char__>,
        LvalueRef<Const<std_locale>>,
    ),
    pub setbuf: fn(
        LvalueRef<std_basic_streambuf_char__std_char_traits_char__>,
        Ptr<i8>,
        isize,
    ) -> Ptr<std_basic_streambuf_char__std_char_traits_char__>,
    pub seekoff: fn(
        LvalueRef<std_basic_streambuf_char__std_char_traits_char__>,
        i64,
        std__Ios_Seekdir,
        std__Ios_Openmode,
    ) -> std_fpos___mbstate_t_,
    pub seekpos: fn(
        LvalueRef<std_basic_streambuf_char__std_char_traits_char__>,
        std_fpos___mbstate_t_,
        std__Ios_Openmode,
    ) -> std_fpos___mbstate_t_,
    pub sync: fn(LvalueRef<std_basic_streambuf_char__std_char_traits_char__>) -> i32,
    pub showmanyc: fn(LvalueRef<std_basic_streambuf_char__std_char_traits_char__>) -> isize,
    pub xsgetn:
        fn(LvalueRef<std_basic_streambuf_char__std_char_traits_char__>, Ptr<i8>, isize) -> isize,
    pub underflow: fn(LvalueRef<std_basic_streambuf_char__std_char_traits_char__>) -> i32,
    pub uflow: fn(LvalueRef<std_basic_streambuf_char__std_char_traits_char__>) -> i32,
    pub pbackfail: fn(LvalueRef<std_basic_streambuf_char__std_char_traits_char__>, i32) -> i32,
    pub xsputn:
        fn(LvalueRef<std_basic_streambuf_char__std_char_traits_char__>, Ptr<i8>, isize) -> isize,
    pub overflow: fn(LvalueRef<std_basic_streambuf_char__std_char_traits_char__>, i32) -> i32,
}
impl std_basic_streambuf_char__std_char_traits_char__ {
    const __VTABLE_0: std_basic_streambuf_char__std_char_traits_char___VTable =
        std_basic_streambuf_char__std_char_traits_char___VTable {
            __type: TypeInfo::of::<std_basic_streambuf_char__std_char_traits_char__>(
                c"St15basic_streambufIcSt11char_traitsIcEE",
            ),
            __cast: |__this, __type| {
                let __p = __this;
                if __type == ::std::any::TypeId::of::<()>() {
                    return Some(Box::new(__p.to_any().clone()));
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
            imbue: |__this, __a0| {
                std_basic_streambuf_char__std_char_traits_char__::imbue(
                    LvalueRef::bind(__this.as_pointer()),
                    __a0,
                )
            },
            setbuf: |__this, __a0, __a1| {
                std_basic_streambuf_char__std_char_traits_char__::setbuf(
                    LvalueRef::bind(__this.as_pointer()),
                    __a0,
                    __a1,
                )
            },
            seekoff: |__this, __a0, __a1, __a2| {
                std_basic_streambuf_char__std_char_traits_char__::seekoff(
                    LvalueRef::bind(__this.as_pointer()),
                    __a0,
                    __a1,
                    __a2,
                )
            },
            seekpos: |__this, __a0, __a1| {
                std_basic_streambuf_char__std_char_traits_char__::seekpos(
                    LvalueRef::bind(__this.as_pointer()),
                    __a0,
                    __a1,
                )
            },
            sync: |__this| {
                std_basic_streambuf_char__std_char_traits_char__::sync(LvalueRef::bind(
                    __this.as_pointer(),
                ))
            },
            showmanyc: |__this| {
                std_basic_streambuf_char__std_char_traits_char__::showmanyc(LvalueRef::bind(
                    __this.as_pointer(),
                ))
            },
            xsgetn: |__this, __a0, __a1| {
                std_basic_streambuf_char__std_char_traits_char__::xsgetn(
                    LvalueRef::bind(__this.as_pointer()),
                    __a0,
                    __a1,
                )
            },
            underflow: |__this| {
                std_basic_streambuf_char__std_char_traits_char__::underflow(LvalueRef::bind(
                    __this.as_pointer(),
                ))
            },
            uflow: |__this| {
                std_basic_streambuf_char__std_char_traits_char__::uflow(LvalueRef::bind(
                    __this.as_pointer(),
                ))
            },
            pbackfail: |__this, __a0| {
                std_basic_streambuf_char__std_char_traits_char__::pbackfail(
                    LvalueRef::bind(__this.as_pointer()),
                    __a0,
                )
            },
            xsputn: |__this, __a0, __a1| {
                std_basic_streambuf_char__std_char_traits_char__::xsputn(
                    LvalueRef::bind(__this.as_pointer()),
                    __a0,
                    __a1,
                )
            },
            overflow: |__this, __a0| {
                std_basic_streambuf_char__std_char_traits_char__::overflow(
                    LvalueRef::bind(__this.as_pointer()),
                    __a0,
                )
            },
        };
    pub fn imbue_virtual(
        this: LvalueRef<std_basic_streambuf_char__std_char_traits_char__>,
        __a0: LvalueRef<Const<std_locale>>,
    ) {
        let __f = this.as_pointer().with(|__s| __s.__vptr).get().imbue;
        __f(this, __a0)
    }
    pub fn setbuf_virtual(
        this: LvalueRef<std_basic_streambuf_char__std_char_traits_char__>,
        __a0: Ptr<i8>,
        __a1: isize,
    ) -> Ptr<std_basic_streambuf_char__std_char_traits_char__> {
        let __f = this.as_pointer().with(|__s| __s.__vptr).get().setbuf;
        __f(this, __a0, __a1)
    }
    pub fn seekoff_virtual(
        this: LvalueRef<std_basic_streambuf_char__std_char_traits_char__>,
        __a0: i64,
        __a1: std__Ios_Seekdir,
        __a2: std__Ios_Openmode,
    ) -> std_fpos___mbstate_t_ {
        let __f = this.as_pointer().with(|__s| __s.__vptr).get().seekoff;
        __f(this, __a0, __a1, __a2)
    }
    pub fn seekpos_virtual(
        this: LvalueRef<std_basic_streambuf_char__std_char_traits_char__>,
        __a0: std_fpos___mbstate_t_,
        __a1: std__Ios_Openmode,
    ) -> std_fpos___mbstate_t_ {
        let __f = this.as_pointer().with(|__s| __s.__vptr).get().seekpos;
        __f(this, __a0, __a1)
    }
    pub fn sync_virtual(this: LvalueRef<std_basic_streambuf_char__std_char_traits_char__>) -> i32 {
        let __f = this.as_pointer().with(|__s| __s.__vptr).get().sync;
        __f(this)
    }
    pub fn showmanyc_virtual(
        this: LvalueRef<std_basic_streambuf_char__std_char_traits_char__>,
    ) -> isize {
        let __f = this.as_pointer().with(|__s| __s.__vptr).get().showmanyc;
        __f(this)
    }
    pub fn xsgetn_virtual(
        this: LvalueRef<std_basic_streambuf_char__std_char_traits_char__>,
        __a0: Ptr<i8>,
        __a1: isize,
    ) -> isize {
        let __f = this.as_pointer().with(|__s| __s.__vptr).get().xsgetn;
        __f(this, __a0, __a1)
    }
    pub fn underflow_virtual(
        this: LvalueRef<std_basic_streambuf_char__std_char_traits_char__>,
    ) -> i32 {
        let __f = this.as_pointer().with(|__s| __s.__vptr).get().underflow;
        __f(this)
    }
    pub fn uflow_virtual(this: LvalueRef<std_basic_streambuf_char__std_char_traits_char__>) -> i32 {
        let __f = this.as_pointer().with(|__s| __s.__vptr).get().uflow;
        __f(this)
    }
    pub fn pbackfail_virtual(
        this: LvalueRef<std_basic_streambuf_char__std_char_traits_char__>,
        __a0: i32,
    ) -> i32 {
        let __f = this.as_pointer().with(|__s| __s.__vptr).get().pbackfail;
        __f(this, __a0)
    }
    pub fn xsputn_virtual(
        this: LvalueRef<std_basic_streambuf_char__std_char_traits_char__>,
        __a0: Ptr<i8>,
        __a1: isize,
    ) -> isize {
        let __f = this.as_pointer().with(|__s| __s.__vptr).get().xsputn;
        __f(this, __a0, __a1)
    }
    pub fn overflow_virtual(
        this: LvalueRef<std_basic_streambuf_char__std_char_traits_char__>,
        __a0: i32,
    ) -> i32 {
        let __f = this.as_pointer().with(|__s| __s.__vptr).get().overflow;
        __f(this, __a0)
    }
}
impl std_basic_streambuf_char__std_char_traits_char__ {
    fn delete_virtual(__p: Ptr<std_basic_streambuf_char__std_char_traits_char__>) {
        let __p = __p.clone();
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl std_basic_streambuf_char__std_char_traits_char__ {
    fn destroy_virtual(this: LvalueRef<std_basic_streambuf_char__std_char_traits_char__>) {
        let __p = this.as_pointer();
        let __p = __p.clone();
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl std_basic_streambuf_char__std_char_traits_char__ {
    pub fn pubsync(this: LvalueRef<Self>) -> i32 {
        let this = this.as_pointer();
        return {
            std_basic_streambuf_char__std_char_traits_char__::sync_virtual(LvalueRef::bind(
                this.clone(),
            ))
        };
    }
    pub fn snextc(this: LvalueRef<Self>) -> i32 {
        let this = this.as_pointer();
        return if {
            temporary!(__tmp_40: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_41: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                temporary!(
                    __tmp_40 = Rc::new(RefCell::new({
                        std_basic_streambuf_char__std_char_traits_char__::sbumpc(LvalueRef::bind(
                            this.clone(),
                        ))
                    }))
                );
                temporary!(__tmp_41 = Rc::new(RefCell::new(({ char_traits_eof_115() }) as i32)));
                char_traits_eq_int_type_116(
                    LvalueRef::bind(__tmp_40.as_pointer()),
                    LvalueRef::bind(__tmp_41.as_pointer()),
                )
            }
        } {
            ({ char_traits_eof_115() }) as i32
        } else {
            {
                std_basic_streambuf_char__std_char_traits_char__::sgetc(LvalueRef::bind(
                    this.clone(),
                ))
            }
        };
    }
    pub fn sbumpc(this: LvalueRef<Self>) -> i32 {
        let this = this.as_pointer();
        if { field!(this, gptr_).cloned() } != { field!(this, egptr_).cloned() } {
            let mut c: i32 =
                ({ char_traits_to_int_type_117(LvalueRef::bind(field!(this, gptr_).cloned())) })
                    as i32;
            field!(this, gptr_).with_mut(|__v| {
                __v.prefix_inc();
            });
            return c;
        }
        return {
            std_basic_streambuf_char__std_char_traits_char__::uflow_virtual(LvalueRef::bind(
                this.clone(),
            ))
        };
    }
    pub fn sgetc(this: LvalueRef<Self>) -> i32 {
        let this = this.as_pointer();
        return if { field!(this, gptr_).cloned() } != { field!(this, egptr_).cloned() } {
            ({ char_traits_to_int_type_117(LvalueRef::bind(field!(this, gptr_).cloned())) }) as i32
        } else {
            {
                std_basic_streambuf_char__std_char_traits_char__::underflow_virtual(
                    LvalueRef::bind(this.clone()),
                )
            }
        };
    }
    pub fn sputc(this: LvalueRef<Self>, c: i8) -> i32 {
        let this = this.as_pointer();
        let c: Value<i8> = Rc::new(RefCell::new(c));
        if { field!(this, pptr_).cloned() } != { field!(this, epptr_).cloned() } {
            field!(this, pptr_).cloned().write({ *c.borrow() });
            field!(this, pptr_).with_mut(|__v| {
                __v.prefix_inc();
            });
            return ({ char_traits_to_int_type_117(LvalueRef::bind(c.as_pointer())) }) as i32;
        }
        return {
            std_basic_streambuf_char__std_char_traits_char__::overflow_virtual(
                LvalueRef::bind(this.clone()),
                ({ char_traits_to_int_type_117(LvalueRef::bind(c.as_pointer())) }) as i32,
            )
        };
    }
    pub fn sputn(this: LvalueRef<Self>, mut chars: Ptr<i8>, mut n: isize) -> isize {
        let this = this.as_pointer();
        return {
            std_basic_streambuf_char__std_char_traits_char__::xsputn_virtual(
                LvalueRef::bind(this.clone()),
                chars,
                n,
            )
        };
    }
    fn constructor_1(this: Ptr<Self>) {
        field!(this, __vptr).write(VPtr::new(
            &std_basic_streambuf_char__std_char_traits_char__::__VTABLE_0,
        ));
        field!(this, eback_).write(Ptr::<i8>::null());
        field!(this, gptr_).write(Ptr::<i8>::null());
        field!(this, egptr_).write(Ptr::<i8>::null());
        field!(this, pbase_).write(Ptr::<i8>::null());
        field!(this, pptr_).write(Ptr::<i8>::null());
        field!(this, epptr_).write(Ptr::<i8>::null());
        std_locale::constructor_1(field_ptr!(this, locale_));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, locale_)));
            }
        });
    }
    fn constructor_2(
        this: Ptr<Self>,
        other: LvalueRef<Const<std_basic_streambuf_char__std_char_traits_char__>>,
    ) {
        let other = other.const_cast();
        field!(this, __vptr).write(VPtr::new(
            &std_basic_streambuf_char__std_char_traits_char__::__VTABLE_0,
        ));
        field!(this, eback_).write(field!(other, eback_).cloned());
        field!(this, gptr_).write(field!(other, gptr_).cloned());
        field!(this, egptr_).write(field!(other, egptr_).cloned());
        field!(this, pbase_).write(field!(other, pbase_).cloned());
        field!(this, pptr_).write(field!(other, pptr_).cloned());
        field!(this, epptr_).write(field!(other, epptr_).cloned());
        std_locale::constructor_2(
            field_ptr!(this, locale_),
            LvalueRef::bind(field_ptr!(other, locale_)),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, locale_)));
            }
        });
    }
    fn eback(this: LvalueRef<Const<Self>>) -> Ptr<i8> {
        let this = this.const_cast();
        return field!(this, eback_).cloned();
    }
    fn gptr(this: LvalueRef<Const<Self>>) -> Ptr<i8> {
        let this = this.const_cast();
        return field!(this, gptr_).cloned();
    }
    fn egptr(this: LvalueRef<Const<Self>>) -> Ptr<i8> {
        let this = this.const_cast();
        return field!(this, egptr_).cloned();
    }
    fn gbump(this: LvalueRef<Self>, mut n: i32) {
        let this = this.as_pointer();
        {
            let _ptr = field!(this, gptr_);
            _ptr.write(_ptr.read() + n)
        };
    }
    fn setg(this: LvalueRef<Self>, mut begin: Ptr<i8>, mut next: Ptr<i8>, mut end: Ptr<i8>) {
        let this = this.as_pointer();
        field!(this, eback_).write((begin).clone());
        field!(this, gptr_).write((next).clone());
        field!(this, egptr_).write((end).clone());
    }
    fn pbase(this: LvalueRef<Const<Self>>) -> Ptr<i8> {
        let this = this.const_cast();
        return field!(this, pbase_).cloned();
    }
    fn pptr(this: LvalueRef<Const<Self>>) -> Ptr<i8> {
        let this = this.const_cast();
        return field!(this, pptr_).cloned();
    }
    fn epptr(this: LvalueRef<Const<Self>>) -> Ptr<i8> {
        let this = this.const_cast();
        return field!(this, epptr_).cloned();
    }
    fn pbump(this: LvalueRef<Self>, mut n: i32) {
        let this = this.as_pointer();
        {
            let _ptr = field!(this, pptr_);
            _ptr.write(_ptr.read() + n)
        };
    }
    fn setp(this: LvalueRef<Self>, mut begin: Ptr<i8>, mut end: Ptr<i8>) {
        let this = this.as_pointer();
        field!(this, pbase_).write((begin).clone());
        field!(this, pptr_).write((begin).clone());
        field!(this, epptr_).write((end).clone());
    }
    fn imbue(this: LvalueRef<Self>, _a0: LvalueRef<Const<std_locale>>) {
        let this = this.as_pointer();
        let _a0 = _a0.const_cast();
    }
    fn setbuf(
        this: LvalueRef<Self>,
        mut _a0: Ptr<i8>,
        mut _a1: isize,
    ) -> Ptr<std_basic_streambuf_char__std_char_traits_char__> {
        let this = this.as_pointer();
        return (this).clone();
    }
    fn seekoff(
        this: LvalueRef<Self>,
        mut _a0: i64,
        mut _a1: std__Ios_Seekdir,
        mut _a2: std__Ios_Openmode,
    ) -> std_fpos___mbstate_t_ {
        let this = this.as_pointer();
        return {
            let __v: Value<std_fpos___mbstate_t_> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std_fpos___mbstate_t_::constructor_2(__v.as_pointer(), -1_i32 as i64);
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        };
    }
    fn seekpos(
        this: LvalueRef<Self>,
        mut _a0: std_fpos___mbstate_t_,
        mut _a1: std__Ios_Openmode,
    ) -> std_fpos___mbstate_t_ {
        let this = this.as_pointer();
        return {
            let __v: Value<std_fpos___mbstate_t_> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std_fpos___mbstate_t_::constructor_2(__v.as_pointer(), -1_i32 as i64);
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        };
    }
    fn sync(this: LvalueRef<Self>) -> i32 {
        let this = this.as_pointer();
        return 0;
    }
    fn showmanyc(this: LvalueRef<Self>) -> isize {
        let this = this.as_pointer();
        return 0_isize;
    }
    fn xsgetn(this: LvalueRef<Self>, mut chars: Ptr<i8>, mut n: isize) -> isize {
        let this = this.as_pointer();
        let mut read: isize = 0_isize;
        'loop_: while read < n {
            let mut available: isize =
                (field!(this, egptr_).cloned() - field!(this, gptr_).cloned()) as i64 as isize;
            if available > 0_isize {
                let mut count: isize = if available < (n - read) {
                    available
                } else {
                    n - read
                };
                {
                    char_traits_copy_118(
                        chars.offset((read) as isize),
                        field!(this, gptr_).cloned(),
                        count as usize,
                    )
                };
                {
                    let _ptr = field!(this, gptr_);
                    _ptr.write(_ptr.read() + count)
                };
                read += count;
                continue 'loop_;
            }
            let c: Value<i32> = Rc::new(RefCell::new({
                std_basic_streambuf_char__std_char_traits_char__::uflow_virtual(LvalueRef::bind(
                    this.clone(),
                ))
            }));
            if {
                temporary!(__tmp_42: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                {
                    temporary!(
                        __tmp_42 = Rc::new(RefCell::new(({ char_traits_eof_115() }) as i32))
                    );
                    char_traits_eq_int_type_116(
                        LvalueRef::bind(c.as_pointer()),
                        LvalueRef::bind(__tmp_42.as_pointer()),
                    )
                }
            } {
                break;
            }
            let __rhs = ({ char_traits_to_char_type_119(LvalueRef::bind(c.as_pointer())) }) as i8;
            elem!(chars, read).write(__rhs);
            read.prefix_inc();
        }
        return read;
    }
    fn underflow(this: LvalueRef<Self>) -> i32 {
        let this = this.as_pointer();
        return ({ char_traits_eof_115() }) as i32;
    }
    fn uflow(this: LvalueRef<Self>) -> i32 {
        let this = this.as_pointer();
        if {
            temporary!(__tmp_43: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_44: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                temporary!(
                    __tmp_43 = Rc::new(RefCell::new({
                        std_basic_streambuf_char__std_char_traits_char__::underflow_virtual(
                            LvalueRef::bind(this.clone()),
                        )
                    }))
                );
                temporary!(__tmp_44 = Rc::new(RefCell::new(({ char_traits_eof_115() }) as i32)));
                char_traits_eq_int_type_116(
                    LvalueRef::bind(__tmp_43.as_pointer()),
                    LvalueRef::bind(__tmp_44.as_pointer()),
                )
            }
        } {
            return ({ char_traits_eof_115() }) as i32;
        }
        let mut c: i32 =
            ({ char_traits_to_int_type_117(LvalueRef::bind(field!(this, gptr_).cloned())) }) as i32;
        field!(this, gptr_).with_mut(|__v| {
            __v.prefix_inc();
        });
        return c;
    }
    fn pbackfail(this: LvalueRef<Self>, mut _a0: i32) -> i32 {
        let this = this.as_pointer();
        return ({ char_traits_eof_115() }) as i32;
    }
    fn xsputn(this: LvalueRef<Self>, mut chars: Ptr<i8>, mut n: isize) -> isize {
        let this = this.as_pointer();
        let mut written: isize = 0_isize;
        'loop_: while written < n {
            let mut available: isize =
                (field!(this, epptr_).cloned() - field!(this, pptr_).cloned()) as i64 as isize;
            if available > 0_isize {
                let mut count: isize = if available < (n - written) {
                    available
                } else {
                    n - written
                };
                {
                    char_traits_copy_118(
                        field!(this, pptr_).cloned(),
                        chars.offset((written) as isize),
                        count as usize,
                    )
                };
                {
                    let _ptr = field!(this, pptr_);
                    _ptr.write(_ptr.read() + count)
                };
                written += count;
                continue 'loop_;
            }
            if {
                temporary!(__tmp_45: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                temporary!(__tmp_46: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                {
                    temporary!(
                        __tmp_45 = Rc::new(RefCell::new({
                            std_basic_streambuf_char__std_char_traits_char__::overflow_virtual(
                                LvalueRef::bind(this.clone()),
                                ({
                                    char_traits_to_int_type_117(LvalueRef::bind(
                                        chars.offset((written) as isize),
                                    ))
                                }) as i32,
                            )
                        }))
                    );
                    temporary!(
                        __tmp_46 = Rc::new(RefCell::new(({ char_traits_eof_115() }) as i32))
                    );
                    char_traits_eq_int_type_116(
                        LvalueRef::bind(__tmp_45.as_pointer()),
                        LvalueRef::bind(__tmp_46.as_pointer()),
                    )
                }
            } {
                break;
            }
            written.prefix_inc();
        }
        return written;
    }
    fn overflow(this: LvalueRef<Self>, mut _a0: i32) -> i32 {
        let this = this.as_pointer();
        return ({ char_traits_eof_115() }) as i32;
    }
}
impl Destructible for std_basic_streambuf_char__std_char_traits_char__ {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        field!(this, __vptr).write(VPtr::new(
            &std_basic_streambuf_char__std_char_traits_char__::__VTABLE_0,
        ));
        Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, locale_)));
    }
    fn delete_object(this: Ptr<Self>) {
        Self::delete_virtual(this)
    }
}
impl CopyAssignable for std_basic_streambuf_char__std_char_traits_char__ {
    fn copy_assign(
        this: LvalueRef<Self>,
        other: LvalueRef<Const<std_basic_streambuf_char__std_char_traits_char__>>,
    ) -> LvalueRef<std_basic_streambuf_char__std_char_traits_char__> {
        let this = this.as_pointer();
        let other = other.const_cast();
        field!(this, eback_).write(field!(other, eback_).cloned());
        field!(this, gptr_).write(field!(other, gptr_).cloned());
        field!(this, egptr_).write(field!(other, egptr_).cloned());
        field!(this, pbase_).write(field!(other, pbase_).cloned());
        field!(this, pptr_).write(field!(other, pptr_).cloned());
        field!(this, epptr_).write(field!(other, epptr_).cloned());
        std_locale::copy_assign(
            LvalueRef::bind(field_ptr!(this, locale_)),
            LvalueRef::bind(field_ptr!(other, locale_)),
        );
        return LvalueRef::bind((this).clone());
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(16)]
pub struct std_ostreambuf_iterator_char__std_char_traits_char__ {
    #[offset(0)]
    #[byte_size(8)]
    buffer_: Ptr<std_basic_streambuf_char__std_char_traits_char__>,
    #[offset(8)]
    failed_: bool,
}
impl std_ostreambuf_iterator_char__std_char_traits_char__ {
    pub fn constructor_2(
        this: Ptr<Self>,
        stream: LvalueRef<std_basic_ostream_char__std_char_traits_char__>,
    ) {
        let stream = stream.as_pointer();
        field!(this, buffer_).write({
            std_basic_ios_char__std_char_traits_char__::rdbuf_16(LvalueRef::bind(
                field!(stream, __vbase_ptr).cloned(),
            ))
        });
        field!(this, failed_).write((field!(this, buffer_).cloned()).is_null());
    }
    pub fn operator_assign_4(
        this: LvalueRef<Self>,
        mut value: i8,
    ) -> LvalueRef<std_ostreambuf_iterator_char__std_char_traits_char__> {
        let this = this.as_pointer();
        if (!(field!(this, failed_).read()))
            && (({
                std_basic_streambuf_char__std_char_traits_char__::sputc(
                    LvalueRef::bind(field!(this, buffer_).cloned()),
                    value,
                )
            }) == (-1_i32 as i32))
        {
            field!(this, failed_).write(true);
        }
        return LvalueRef::bind((this).clone());
    }
    pub fn operator_deref(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std_ostreambuf_iterator_char__std_char_traits_char__> {
        let this = this.as_pointer();
        return LvalueRef::bind((this).clone());
    }
    pub fn operator_inc_6(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std_ostreambuf_iterator_char__std_char_traits_char__> {
        let this = this.as_pointer();
        return LvalueRef::bind((this).clone());
    }
    pub fn failed(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.const_cast();
        return field!(this, failed_).read();
    }
}
impl IteratorTraits for std_ostreambuf_iterator_char__std_char_traits_char__ {
    type DifferenceType = isize;
    type ValueType = ();
    type Pointer = ();
    type Reference = ();
    type IteratorCategory = OutputIteratorTag;
}
thread_local!(
    pub static upper_120: Value<u16> = Rc::new(RefCell::new((1 << 8) as u16));
);
thread_local!(
    pub static lower_121: Value<u16> = Rc::new(RefCell::new((1 << 9) as u16));
);
thread_local!(
    pub static alpha_122: Value<u16> = Rc::new(RefCell::new((1 << 10) as u16));
);
thread_local!(
    pub static digit_123: Value<u16> = Rc::new(RefCell::new((1 << 11) as u16));
);
thread_local!(
    pub static xdigit_124: Value<u16> = Rc::new(RefCell::new((1 << 12) as u16));
);
thread_local!(
    pub static space_125: Value<u16> = Rc::new(RefCell::new((1 << 13) as u16));
);
thread_local!(
    pub static print_126: Value<u16> = Rc::new(RefCell::new((1 << 14) as u16));
);
thread_local!(
    pub static graph_127: Value<u16> =
        Rc::new(RefCell::new((((1 << 10) | (1 << 11)) | (1 << 2)) as u16));
);
thread_local!(
    pub static cntrl_128: Value<u16> = Rc::new(RefCell::new((1 << 1) as u16));
);
thread_local!(
    pub static punct_129: Value<u16> = Rc::new(RefCell::new((1 << 2) as u16));
);
thread_local!(
    pub static alnum_130: Value<u16> = Rc::new(RefCell::new(((1 << 10) | (1 << 11)) as u16));
);
thread_local!(
    pub static blank_131: Value<u16> = Rc::new(RefCell::new(1_u16));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_ctype_base {}
impl std_ctype_base {
    pub fn __classic_mask(mut c: i32) -> u16 {
        if (c >= (('a' as i8) as i32)) && (c <= (('z' as i8) as i32)) {
            return (((((512 as u16) as i32) | ((1024 as u16) as i32)) | ((16384 as u16) as i32))
                | (if c <= (('f' as i8) as i32) {
                    (4096 as u16) as i32
                } else {
                    0
                })) as u16;
        }
        if (c >= (('A' as i8) as i32)) && (c <= (('Z' as i8) as i32)) {
            return (((((256 as u16) as i32) | ((1024 as u16) as i32)) | ((16384 as u16) as i32))
                | (if c <= (('F' as i8) as i32) {
                    (4096 as u16) as i32
                } else {
                    0
                })) as u16;
        }
        if (c >= (('0' as i8) as i32)) && (c <= (('9' as i8) as i32)) {
            return ((((2048 as u16) as i32) | ((4096 as u16) as i32)) | ((16384 as u16) as i32))
                as u16;
        }
        if c == ((' ' as i8) as i32) {
            return ((((8192 as u16) as i32) | ((1 as u16) as i32)) | ((16384 as u16) as i32))
                as u16;
        }
        if c == (('\t' as i8) as i32) {
            return ((((8192 as u16) as i32) | ((1 as u16) as i32)) | ((2 as u16) as i32)) as u16;
        }
        if (c >= (('\n' as i8) as i32)) && (c <= (('\r' as i8) as i32)) {
            return (((8192 as u16) as i32) | ((2 as u16) as i32)) as u16;
        }
        if ((c >= 0) && (c < ((' ' as i8) as i32))) || (c == 127) {
            return 2 as u16;
        }
        return if (c > ((' ' as i8) as i32)) && (c < 127) {
            (((4 as u16) as i32) | ((16384 as u16) as i32)) as u16
        } else {
            0_u16
        };
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(512)]
pub struct std___cpp2rust_ctype_table {
    #[offset(0)]
    #[byte_size(512)]
    #[array_len(256)]
    pub masks: Box<[u16]>,
}
impl std___cpp2rust_ctype_table {
    pub fn constructor_1(this: Ptr<Self>) {
        field!(this, masks).write((0..256).map(|_| 0_u16).collect::<Box<[u16]>>());
        {
            let mut c: i32 = 0;
            'loop_: while c < 256 {
                'for_body: {
                    let __rhs = { std_ctype_base::__classic_mask(c) };
                    array_elem!(this, masks, c).write(__rhs);
                }
                c.prefix_inc();
            }
        }
    }
    pub fn use_c_library(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        {
            let mut c: i32 = 0;
            'loop_: while c < 256 {
                'for_body: {
                    let mut mask: i32 = 0;
                    mask |= if libcc2rs::ctype::isupper(c) != 0 {
                        (256 as u16) as i32
                    } else {
                        0
                    };
                    mask |= if libcc2rs::ctype::islower(c) != 0 {
                        (512 as u16) as i32
                    } else {
                        0
                    };
                    mask |= if libcc2rs::ctype::isalpha(c) != 0 {
                        (1024 as u16) as i32
                    } else {
                        0
                    };
                    mask |= if libcc2rs::ctype::isdigit(c) != 0 {
                        (2048 as u16) as i32
                    } else {
                        0
                    };
                    mask |= if libcc2rs::ctype::isxdigit(c) != 0 {
                        (4096 as u16) as i32
                    } else {
                        0
                    };
                    mask |= if libcc2rs::ctype::isspace(c) != 0 {
                        (8192 as u16) as i32
                    } else {
                        0
                    };
                    mask |= if libcc2rs::ctype::isprint(c) != 0 {
                        (16384 as u16) as i32
                    } else {
                        0
                    };
                    mask |= if libcc2rs::ctype::iscntrl(c) != 0 {
                        (2 as u16) as i32
                    } else {
                        0
                    };
                    mask |= if libcc2rs::ctype::ispunct(c) != 0 {
                        (4 as u16) as i32
                    } else {
                        0
                    };
                    mask |= if libcc2rs::ctype::isblank(c) != 0 {
                        (1 as u16) as i32
                    } else {
                        0
                    };
                    array_elem!(this, masks, c).write(mask as u16);
                }
                c.prefix_inc();
            }
        }
    }
}
thread_local!(
    pub static table_size_132: Value<usize> = Rc::new(RefCell::new(256_usize));
);
#[derive(TypeTraits, CppRecord)]
#[byte_size(32)]
pub struct std_ctype_char_ {
    #[offset(0)]
    #[byte_size(16)]
    pub __base: std_locale_facet,
    #[offset(0)]
    #[byte_size(1)]
    pub __base_1: std_ctype_base,
    #[offset(0)]
    #[byte_size(8)]
    pub __vptr: VPtr<std_ctype_char__VTable>,
    #[offset(16)]
    #[byte_size(8)]
    table_: Ptr<u16>,
    #[offset(24)]
    #[byte_size(8)]
    owned_: Ptr<u16>,
}
pub struct std_ctype_char__VTable {
    pub __type: TypeInfo,
    pub __cast: fn(Ptr<std_ctype_char_>, ::std::any::TypeId) -> Option<Box<dyn ::std::any::Any>>,
    pub do_toupper_17: fn(LvalueRef<Const<std_ctype_char_>>, i8) -> i8,
    pub do_toupper_18: fn(LvalueRef<Const<std_ctype_char_>>, Ptr<i8>, Ptr<i8>) -> Ptr<i8>,
    pub do_tolower_19: fn(LvalueRef<Const<std_ctype_char_>>, i8) -> i8,
    pub do_tolower_20: fn(LvalueRef<Const<std_ctype_char_>>, Ptr<i8>, Ptr<i8>) -> Ptr<i8>,
    pub do_widen_21: fn(LvalueRef<Const<std_ctype_char_>>, i8) -> i8,
    pub do_widen_22: fn(LvalueRef<Const<std_ctype_char_>>, Ptr<i8>, Ptr<i8>, Ptr<i8>) -> Ptr<i8>,
    pub do_narrow_23: fn(LvalueRef<Const<std_ctype_char_>>, i8, i8) -> i8,
    pub do_narrow_24:
        fn(LvalueRef<Const<std_ctype_char_>>, Ptr<i8>, Ptr<i8>, i8, Ptr<i8>) -> Ptr<i8>,
}
impl std_ctype_char_ {
    const __VTABLE_0: std_locale_facet_VTable = std_locale_facet_VTable {
        __type: TypeInfo::of::<std_ctype_char_>(c"St5ctypeIcE"),
        __cast: |__this, __type| {
            let __p =
                (__this).derived_ptr::<std_ctype_char_>(offset_of_field!(std_ctype_char_, __base));
            if __type == ::std::any::TypeId::of::<()>() {
                return Some(Box::new(__p.to_any().clone()));
            }
            if __type == ::std::any::TypeId::of::<std_ctype_char_>() {
                return Some(Box::new(__p.clone()));
            }
            if __type == ::std::any::TypeId::of::<std_ctype_base>() {
                return Some(Box::new(
                    (__p).map_non_null(|__p| field_ptr!(__p, __base_1)).clone(),
                ));
            }
            None
        },
        __delete: |__this| {
            let __p =
                (__this).derived_ptr::<std_ctype_char_>(offset_of_field!(std_ctype_char_, __base));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
            __p.delete();
        },
        __destroy: |__this| {
            let __p =
                (__this).derived_ptr::<std_ctype_char_>(offset_of_field!(std_ctype_char_, __base));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
    };
    const __VTABLE_1: std_ctype_char__VTable = std_ctype_char__VTable {
        __type: TypeInfo::of::<std_ctype_char_>(c"St5ctypeIcE"),
        __cast: |__this, __type| {
            let __p = __this;
            if __type == ::std::any::TypeId::of::<()>() {
                return Some(Box::new(__p.to_any().clone()));
            }
            None
        },
        do_toupper_17: |__this, __a0| {
            std_ctype_char_::do_toupper_17(LvalueRef::bind(__this.const_cast()), __a0)
        },
        do_toupper_18: |__this, __a0, __a1| {
            std_ctype_char_::do_toupper_18(LvalueRef::bind(__this.const_cast()), __a0, __a1)
        },
        do_tolower_19: |__this, __a0| {
            std_ctype_char_::do_tolower_19(LvalueRef::bind(__this.const_cast()), __a0)
        },
        do_tolower_20: |__this, __a0, __a1| {
            std_ctype_char_::do_tolower_20(LvalueRef::bind(__this.const_cast()), __a0, __a1)
        },
        do_widen_21: |__this, __a0| {
            std_ctype_char_::do_widen_21(LvalueRef::bind(__this.const_cast()), __a0)
        },
        do_widen_22: |__this, __a0, __a1, __a2| {
            std_ctype_char_::do_widen_22(LvalueRef::bind(__this.const_cast()), __a0, __a1, __a2)
        },
        do_narrow_23: |__this, __a0, __a1| {
            std_ctype_char_::do_narrow_23(LvalueRef::bind(__this.const_cast()), __a0, __a1)
        },
        do_narrow_24: |__this, __a0, __a1, __a2, __a3| {
            std_ctype_char_::do_narrow_24(
                LvalueRef::bind(__this.const_cast()),
                __a0,
                __a1,
                __a2,
                __a3,
            )
        },
    };
    pub fn do_toupper_17_virtual(this: LvalueRef<Const<std_ctype_char_>>, __a0: i8) -> i8 {
        let __f = this.const_cast().with(|__s| __s.__vptr).get().do_toupper_17;
        __f(this, __a0)
    }
    pub fn do_toupper_18_virtual(
        this: LvalueRef<Const<std_ctype_char_>>,
        __a0: Ptr<i8>,
        __a1: Ptr<i8>,
    ) -> Ptr<i8> {
        let __f = this.const_cast().with(|__s| __s.__vptr).get().do_toupper_18;
        __f(this, __a0, __a1)
    }
    pub fn do_tolower_19_virtual(this: LvalueRef<Const<std_ctype_char_>>, __a0: i8) -> i8 {
        let __f = this.const_cast().with(|__s| __s.__vptr).get().do_tolower_19;
        __f(this, __a0)
    }
    pub fn do_tolower_20_virtual(
        this: LvalueRef<Const<std_ctype_char_>>,
        __a0: Ptr<i8>,
        __a1: Ptr<i8>,
    ) -> Ptr<i8> {
        let __f = this.const_cast().with(|__s| __s.__vptr).get().do_tolower_20;
        __f(this, __a0, __a1)
    }
    pub fn do_widen_21_virtual(this: LvalueRef<Const<std_ctype_char_>>, __a0: i8) -> i8 {
        let __f = this.const_cast().with(|__s| __s.__vptr).get().do_widen_21;
        __f(this, __a0)
    }
    pub fn do_widen_22_virtual(
        this: LvalueRef<Const<std_ctype_char_>>,
        __a0: Ptr<i8>,
        __a1: Ptr<i8>,
        __a2: Ptr<i8>,
    ) -> Ptr<i8> {
        let __f = this.const_cast().with(|__s| __s.__vptr).get().do_widen_22;
        __f(this, __a0, __a1, __a2)
    }
    pub fn do_narrow_23_virtual(this: LvalueRef<Const<std_ctype_char_>>, __a0: i8, __a1: i8) -> i8 {
        let __f = this.const_cast().with(|__s| __s.__vptr).get().do_narrow_23;
        __f(this, __a0, __a1)
    }
    pub fn do_narrow_24_virtual(
        this: LvalueRef<Const<std_ctype_char_>>,
        __a0: Ptr<i8>,
        __a1: Ptr<i8>,
        __a2: i8,
        __a3: Ptr<i8>,
    ) -> Ptr<i8> {
        let __f = this.const_cast().with(|__s| __s.__vptr).get().do_narrow_24;
        __f(this, __a0, __a1, __a2, __a3)
    }
}
impl std_ctype_char_ {
    fn delete_virtual(__p: Ptr<std_ctype_char_>) {
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl std_ctype_char_ {
    fn destroy_virtual(this: LvalueRef<std_ctype_char_>) {
        let __p = this.as_pointer();
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl std_ctype_char_ {
    pub fn constructor_1(
        this: Ptr<Self>,
        mut table: Ptr<u16>,
        mut del: bool,
        mut references: usize,
    ) {
        std_locale_facet::constructor_2(field_ptr!(this, __base), references);
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
        field!(this, __base_1).write(<std_ctype_base>::default());
        field!(field!(this, __base), __vptr).write(VPtr::new(&std_ctype_char_::__VTABLE_0));
        field!(this, __vptr).write(VPtr::new(&std_ctype_char_::__VTABLE_1));
        field!(this, table_).write(if !((table).is_null()) {
            (table).clone()
        } else {
            { std_ctype_char_::classic_table() }
        });
        field!(this, owned_).write(if (!((table).is_null())) && (del) {
            (table).clone()
        } else {
            Ptr::<u16>::null()
        });
    }
    pub fn is_2(this: LvalueRef<Const<Self>>, mut kinds: u16, mut c: i8) -> bool {
        let this = this.const_cast();
        return ({ (elem!(field!(this, table_).cloned(), c as u8).read()) as i32 } & {
            kinds as i32
        }) != 0;
    }
    pub fn is_3(
        this: LvalueRef<Const<Self>>,
        mut begin: Ptr<i8>,
        mut end: Ptr<i8>,
        mut kinds: Ptr<u16>,
    ) -> Ptr<i8> {
        let this = this.const_cast();
        'loop_: while { (begin).clone() } != { (end).clone() } {
            'for_body: {
                kinds.write(elem!(field!(this, table_).cloned(), (begin.read()) as u8).read());
                kinds.prefix_inc();
            }
            begin.prefix_inc();
        }
        return end;
    }
    pub fn scan_is(
        this: LvalueRef<Const<Self>>,
        mut kinds: u16,
        mut begin: Ptr<i8>,
        mut end: Ptr<i8>,
    ) -> Ptr<i8> {
        let this = this.const_cast();
        'loop_: while ({ (begin).clone() } != { (end).clone() })
            && (!({ std_ctype_char_::is_2(LvalueRef::bind(this.clone()), kinds, begin.read()) }))
        {
            begin.prefix_inc();
        }
        return begin;
    }
    pub fn scan_not(
        this: LvalueRef<Const<Self>>,
        mut kinds: u16,
        mut begin: Ptr<i8>,
        mut end: Ptr<i8>,
    ) -> Ptr<i8> {
        let this = this.const_cast();
        'loop_: while ({ (begin).clone() } != { (end).clone() })
            && ({ std_ctype_char_::is_2(LvalueRef::bind(this.clone()), kinds, begin.read()) })
        {
            begin.prefix_inc();
        }
        return begin;
    }
    pub fn toupper_6(this: LvalueRef<Const<Self>>, mut c: i8) -> i8 {
        let this = this.const_cast();
        return { std_ctype_char_::do_toupper_17_virtual(LvalueRef::bind(this.clone()), c) };
    }
    pub fn toupper_7(
        this: LvalueRef<Const<Self>>,
        mut begin: Ptr<i8>,
        mut end: Ptr<i8>,
    ) -> Ptr<i8> {
        let this = this.const_cast();
        return {
            std_ctype_char_::do_toupper_18_virtual(LvalueRef::bind(this.clone()), begin, end)
        };
    }
    pub fn tolower_8(this: LvalueRef<Const<Self>>, mut c: i8) -> i8 {
        let this = this.const_cast();
        return { std_ctype_char_::do_tolower_19_virtual(LvalueRef::bind(this.clone()), c) };
    }
    pub fn tolower_9(
        this: LvalueRef<Const<Self>>,
        mut begin: Ptr<i8>,
        mut end: Ptr<i8>,
    ) -> Ptr<i8> {
        let this = this.const_cast();
        return {
            std_ctype_char_::do_tolower_20_virtual(LvalueRef::bind(this.clone()), begin, end)
        };
    }
    pub fn widen_10(this: LvalueRef<Const<Self>>, mut c: i8) -> i8 {
        let this = this.const_cast();
        return { std_ctype_char_::do_widen_21_virtual(LvalueRef::bind(this.clone()), c) };
    }
    pub fn widen_11(
        this: LvalueRef<Const<Self>>,
        mut begin: Ptr<i8>,
        mut end: Ptr<i8>,
        mut to: Ptr<i8>,
    ) -> Ptr<i8> {
        let this = this.const_cast();
        return {
            std_ctype_char_::do_widen_22_virtual(LvalueRef::bind(this.clone()), begin, end, to)
        };
    }
    pub fn narrow_12(this: LvalueRef<Const<Self>>, mut c: i8, mut other: i8) -> i8 {
        let this = this.const_cast();
        return { std_ctype_char_::do_narrow_23_virtual(LvalueRef::bind(this.clone()), c, other) };
    }
    pub fn narrow_13(
        this: LvalueRef<Const<Self>>,
        mut begin: Ptr<i8>,
        mut end: Ptr<i8>,
        mut other: i8,
        mut to: Ptr<i8>,
    ) -> Ptr<i8> {
        let this = this.const_cast();
        return {
            std_ctype_char_::do_narrow_24_virtual(
                LvalueRef::bind(this.clone()),
                begin,
                end,
                other,
                to,
            )
        };
    }
    pub fn table(this: LvalueRef<Const<Self>>) -> Ptr<u16> {
        let this = this.const_cast();
        return field!(this, table_).cloned();
    }
    pub fn classic_table() -> Ptr<u16> {
        let _noexcept = ::libcc2rs::NoExcept::new();
        table_133_guard.init(|| {
            let __static: Value<std___cpp2rust_ctype_table> = Rc::new(RefCell::new({
                let __v: Value<std___cpp2rust_ctype_table> =
                    Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                std___cpp2rust_ctype_table::constructor_1(__v.as_pointer());
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            }));
            libcc2rs::put_static_value(__static);
            let _ = table_133.with(|_| ());
        });
        return array_field_ptr!(table_133.with(|v| v.as_pointer()), masks);
    }
    fn do_toupper_17(this: LvalueRef<Const<Self>>, mut c: i8) -> i8 {
        let this = this.const_cast();
        return if ((c as i32) >= (('a' as i8) as i32)) && ((c as i32) <= (('z' as i8) as i32)) {
            (((c as i32) - (('a' as i8) as i32)) + (('A' as i8) as i32)) as i8
        } else {
            c
        };
    }
    fn do_toupper_18(
        this: LvalueRef<Const<Self>>,
        mut begin: Ptr<i8>,
        mut end: Ptr<i8>,
    ) -> Ptr<i8> {
        let this = this.const_cast();
        'loop_: while { (begin).clone() } != { (end).clone() } {
            'for_body: {
                let __rhs = {
                    std_ctype_char_::do_toupper_17_virtual(
                        LvalueRef::bind(this.clone()),
                        begin.read(),
                    )
                };
                begin.write(__rhs);
            }
            begin.prefix_inc();
        }
        return end;
    }
    fn do_tolower_19(this: LvalueRef<Const<Self>>, mut c: i8) -> i8 {
        let this = this.const_cast();
        return if ((c as i32) >= (('A' as i8) as i32)) && ((c as i32) <= (('Z' as i8) as i32)) {
            (((c as i32) - (('A' as i8) as i32)) + (('a' as i8) as i32)) as i8
        } else {
            c
        };
    }
    fn do_tolower_20(
        this: LvalueRef<Const<Self>>,
        mut begin: Ptr<i8>,
        mut end: Ptr<i8>,
    ) -> Ptr<i8> {
        let this = this.const_cast();
        'loop_: while { (begin).clone() } != { (end).clone() } {
            'for_body: {
                let __rhs = {
                    std_ctype_char_::do_tolower_19_virtual(
                        LvalueRef::bind(this.clone()),
                        begin.read(),
                    )
                };
                begin.write(__rhs);
            }
            begin.prefix_inc();
        }
        return end;
    }
    fn do_widen_21(this: LvalueRef<Const<Self>>, mut c: i8) -> i8 {
        let this = this.const_cast();
        return c;
    }
    fn do_widen_22(
        this: LvalueRef<Const<Self>>,
        mut begin: Ptr<i8>,
        mut end: Ptr<i8>,
        mut to: Ptr<i8>,
    ) -> Ptr<i8> {
        let this = this.const_cast();
        'loop_: while { (begin).clone() } != { (end).clone() } {
            'for_body: {
                let __rhs = {
                    std_ctype_char_::do_widen_21_virtual(
                        LvalueRef::bind(this.clone()),
                        begin.read(),
                    )
                };
                to.write(__rhs);
                to.prefix_inc();
            }
            begin.prefix_inc();
        }
        return end;
    }
    fn do_narrow_23(this: LvalueRef<Const<Self>>, mut c: i8, mut _a1: i8) -> i8 {
        let this = this.const_cast();
        return c;
    }
    fn do_narrow_24(
        this: LvalueRef<Const<Self>>,
        mut begin: Ptr<i8>,
        mut end: Ptr<i8>,
        mut other: i8,
        mut to: Ptr<i8>,
    ) -> Ptr<i8> {
        let this = this.const_cast();
        'loop_: while { (begin).clone() } != { (end).clone() } {
            'for_body: {
                let __rhs = {
                    std_ctype_char_::do_narrow_23_virtual(
                        LvalueRef::bind(this.clone()),
                        begin.read(),
                        other,
                    )
                };
                to.write(__rhs);
                to.prefix_inc();
            }
            begin.prefix_inc();
        }
        return end;
    }
    fn __use_table(this: LvalueRef<Self>, mut table: Ptr<u16>) {
        let this = this.as_pointer();
        field!(this, table_).write((table).clone());
    }
}
impl Destructible for std_ctype_char_ {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        field!(field!(this, __base), __vptr).write(VPtr::new(&std_ctype_char_::__VTABLE_0));
        field!(this, __vptr).write(VPtr::new(&std_ctype_char_::__VTABLE_1));
        if !((field!(this, owned_).cloned()).is_null()) {
            field!(this, owned_).cloned().delete();
        }
        Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
    }
    fn delete_object(this: Ptr<Self>) {
        Self::delete_virtual(this)
    }
}
thread_local!(
    pub static id_53: Value<std_locale_id> = Rc::new(RefCell::new({
        let __v: Value<std_locale_id> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        std_locale_id::constructor_2(
            __v.as_pointer(),
            std_locale___category { value: (1 as i32) },
        );
        Rc::try_unwrap(__v).ok().unwrap().into_inner()
    }));
);
#[derive(TypeTraits, CppRecord)]
#[byte_size(584)]
pub struct std_ctype_byname_char_ {
    #[offset(0)]
    #[byte_size(32)]
    pub __base: std_ctype_char_,
    #[offset(32)]
    #[byte_size(32)]
    name_: Vec<i8>,
    #[offset(64)]
    is_classic_: bool,
    #[offset(66)]
    #[byte_size(512)]
    masks_: std___cpp2rust_ctype_table,
}
impl std_ctype_byname_char_ {
    const __VTABLE_0: std_locale_facet_VTable = std_locale_facet_VTable {
        __type: TypeInfo::of::<std_ctype_byname_char_>(c"St12ctype_bynameIcE"),
        __cast: |__this, __type| {
            let __p = (__this)
                .derived_ptr::<std_ctype_char_>(offset_of_field!(std_ctype_char_, __base))
                .derived_ptr::<std_ctype_byname_char_>(offset_of_field!(
                    std_ctype_byname_char_,
                    __base
                ));
            if __type == ::std::any::TypeId::of::<()>() {
                return Some(Box::new(__p.to_any().clone()));
            }
            if __type == ::std::any::TypeId::of::<std_ctype_byname_char_>() {
                return Some(Box::new(__p.clone()));
            }
            if __type == ::std::any::TypeId::of::<std_ctype_char_>() {
                return Some(Box::new(
                    (__p).map_non_null(|__p| field_ptr!(__p, __base)).clone(),
                ));
            }
            if __type == ::std::any::TypeId::of::<std_ctype_base>() {
                return Some(Box::new(
                    (__p)
                        .map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base_1))
                        .clone(),
                ));
            }
            None
        },
        __delete: |__this| {
            let __p = (__this)
                .derived_ptr::<std_ctype_char_>(offset_of_field!(std_ctype_char_, __base))
                .derived_ptr::<std_ctype_byname_char_>(offset_of_field!(
                    std_ctype_byname_char_,
                    __base
                ));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
            __p.delete();
        },
        __destroy: |__this| {
            let __p = (__this)
                .derived_ptr::<std_ctype_char_>(offset_of_field!(std_ctype_char_, __base))
                .derived_ptr::<std_ctype_byname_char_>(offset_of_field!(
                    std_ctype_byname_char_,
                    __base
                ));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
    };
    const __VTABLE_1: std_ctype_char__VTable = std_ctype_char__VTable {
        __type: TypeInfo::of::<std_ctype_byname_char_>(c"St12ctype_bynameIcE"),
        __cast: |__this, __type| {
            let __p = (__this).derived_ptr::<std_ctype_byname_char_>(offset_of_field!(
                std_ctype_byname_char_,
                __base
            ));
            if __type == ::std::any::TypeId::of::<()>() {
                return Some(Box::new(__p.to_any().clone()));
            }
            if __type == ::std::any::TypeId::of::<std_ctype_byname_char_>() {
                return Some(Box::new(__p.clone()));
            }
            None
        },
        do_toupper_17: |__this, __a0| {
            std_ctype_byname_char_::do_toupper(
                LvalueRef::bind((__this.const_cast()).derived_ptr::<std_ctype_byname_char_>(
                    offset_of_field!(std_ctype_byname_char_, __base),
                )),
                __a0,
            )
        },
        do_toupper_18: |__this, __a0, __a1| {
            std_ctype_char_::do_toupper_18(LvalueRef::bind(__this.const_cast()), __a0, __a1)
        },
        do_tolower_19: |__this, __a0| {
            std_ctype_byname_char_::do_tolower(
                LvalueRef::bind((__this.const_cast()).derived_ptr::<std_ctype_byname_char_>(
                    offset_of_field!(std_ctype_byname_char_, __base),
                )),
                __a0,
            )
        },
        do_tolower_20: |__this, __a0, __a1| {
            std_ctype_char_::do_tolower_20(LvalueRef::bind(__this.const_cast()), __a0, __a1)
        },
        do_widen_21: |__this, __a0| {
            std_ctype_char_::do_widen_21(LvalueRef::bind(__this.const_cast()), __a0)
        },
        do_widen_22: |__this, __a0, __a1, __a2| {
            std_ctype_char_::do_widen_22(LvalueRef::bind(__this.const_cast()), __a0, __a1, __a2)
        },
        do_narrow_23: |__this, __a0, __a1| {
            std_ctype_char_::do_narrow_23(LvalueRef::bind(__this.const_cast()), __a0, __a1)
        },
        do_narrow_24: |__this, __a0, __a1, __a2, __a3| {
            std_ctype_char_::do_narrow_24(
                LvalueRef::bind(__this.const_cast()),
                __a0,
                __a1,
                __a2,
                __a3,
            )
        },
    };
    pub fn do_toupper_virtual(this: LvalueRef<Const<std_ctype_byname_char_>>, __a0: i8) -> i8 {
        std_ctype_char_::do_toupper_17_virtual(
            LvalueRef::bind((this.const_cast()).map_non_null(|__p| field_ptr!(__p, __base))),
            __a0,
        )
    }
    pub fn do_tolower_virtual(this: LvalueRef<Const<std_ctype_byname_char_>>, __a0: i8) -> i8 {
        std_ctype_char_::do_tolower_19_virtual(
            LvalueRef::bind((this.const_cast()).map_non_null(|__p| field_ptr!(__p, __base))),
            __a0,
        )
    }
}
impl std_ctype_byname_char_ {
    fn delete_virtual(__p: Ptr<std_ctype_byname_char_>) {
        let __p = (__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base));
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl std_ctype_byname_char_ {
    fn destroy_virtual(this: LvalueRef<std_ctype_byname_char_>) {
        let __p = this.as_pointer();
        let __p = (__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base));
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl std_ctype_byname_char_ {
    pub fn constructor_1(this: Ptr<Self>, mut name: Ptr<i8>, mut references: usize) {
        {
            temporary!(__tmp_47: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            std_ctype_byname_char_::constructor_2(
                this.clone(),
                LvalueRef::bind(temporary!(
                    __tmp_47 = Rc::new(RefCell::new({
                        let mut __bytes = (name).to_c_bytes();
                        __bytes.push(0);
                        __bytes
                    }))
                )),
                references,
            )
        };
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(this.clone()));
            }
        });
    }
    pub fn constructor_2(this: Ptr<Self>, name: LvalueRef<Const<Vec<i8>>>, mut references: usize) {
        let name = name.const_cast();
        std_ctype_char_::constructor_1(
            field_ptr!(this, __base),
            Ptr::<u16>::null(),
            false,
            references,
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
        field!(field!(field!(this, __base), __base), __vptr)
            .write(VPtr::new(&std_ctype_byname_char_::__VTABLE_0));
        field!(field!(this, __base), __vptr).write(VPtr::new(&std_ctype_byname_char_::__VTABLE_1));
        field!(this, name_).write((*name.upgrade().deref()).clone());
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, name_)));
            }
        });
        field!(this, is_classic_)
            .write({ __cpp2rust_is_classic_44(LvalueRef::bind((name).clone())) });
        std___cpp2rust_ctype_table::constructor_1(field_ptr!(this, masks_));
        if !(field!(this, is_classic_).read()) {
            object!(
                guard,
                std___cpp2rust_c_locale::constructor_1(
                    0,
                    LvalueRef::bind(field_ref!(this, name_).as_pointer())
                )
            );
            {
                std___cpp2rust_ctype_table::use_c_library(LvalueRef::bind(field_ptr!(this, masks_)))
            };
            {
                std_ctype_char_::__use_table(
                    LvalueRef::bind(field_ptr!(this, __base)),
                    array_field_ptr!(field_ptr!(this, masks_), masks),
                )
            };
        }
    }
    fn do_toupper(this: LvalueRef<Const<Self>>, mut c: i8) -> i8 {
        let this = this.const_cast();
        if field!(this, is_classic_).read() {
            return {
                std_ctype_char_::do_toupper_17(LvalueRef::bind(field_ptr!(this, __base)), c)
            };
        }
        object!(
            guard,
            std___cpp2rust_c_locale::constructor_1(
                0,
                LvalueRef::bind(field_ref!(this, name_).as_pointer())
            )
        );
        return ({
            let mut __tmp_48 = { (c as u8) as i32 };
            if (0..=255).contains(&(__tmp_48)) {
                ((__tmp_48) as u8).to_ascii_uppercase() as i32
            } else {
                __tmp_48
            }
        }) as i8;
    }
    fn do_tolower(this: LvalueRef<Const<Self>>, mut c: i8) -> i8 {
        let this = this.const_cast();
        if field!(this, is_classic_).read() {
            return {
                std_ctype_char_::do_tolower_19(LvalueRef::bind(field_ptr!(this, __base)), c)
            };
        }
        object!(
            guard,
            std___cpp2rust_c_locale::constructor_1(
                0,
                LvalueRef::bind(field_ref!(this, name_).as_pointer())
            )
        );
        return (libcc2rs::ctype::tolower((c as u8) as i32)) as i8;
    }
}
impl Destructible for std_ctype_byname_char_ {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        field!(field!(field!(this, __base), __base), __vptr)
            .write(VPtr::new(&std_ctype_byname_char_::__VTABLE_0));
        field!(field!(this, __base), __vptr).write(VPtr::new(&std_ctype_byname_char_::__VTABLE_1));
        Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, name_)));
        Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
    }
    fn delete_object(this: Ptr<Self>) {
        Self::delete_virtual(this)
    }
}
pub fn __cpp2rust_widen_134(__return: Ptr<Vec<i8>>, mut text: Ptr<i8>) {
    let result: Value<Vec<i8>> = Rc::new(RefCell::new(vec![0]));
    let _dtor_result = DestroyGuard::new(&result);
    'loop_: while ((text.read()) as i32) != (('\0' as i8) as i32) {
        'for_body: {
            {
                let mut __tmp_49 = { (text.read()) as i8 };
                result.with_mut(|__b0| {
                    (*__b0).pop();
                    (*__b0).push(__tmp_49);
                    (*__b0).push(0)
                })
            };
        }
        text.prefix_inc();
    }
    __return.write((*result.borrow_mut()).take_chars());
    return;
}
pub fn __cpp2rust_from_locale_135(mut text: Ptr<i8>, result: LvalueRef<Vec<i8>>) {
    let result = result.as_pointer();
    {
        let __s = (text).to_c_bytes();
        result.with_mut(|__v: &mut Vec<i8>| __v.replace_chars(0, usize::MAX, &__s));
    };
}
pub fn __cpp2rust_character_136(mut text: Ptr<i8>, mut other: i8) -> i8 {
    let chars: Value<Vec<i8>> = Rc::new(RefCell::new(vec![0]));
    let _dtor_chars = DestroyGuard::new(&chars);
    {
        __cpp2rust_from_locale_135((text).clone(), LvalueRef::bind(chars.as_pointer()))
    };
    return if ((*chars.borrow()).len() - 1) == 1_usize {
        { (*chars.borrow())[0_usize] }
    } else {
        other as i8
    };
}
pub fn __cpp2rust_grouping_137(__return: Ptr<Vec<i8>>, mut grouping: Ptr<i8>) {
    let result: Value<Vec<i8>> = Rc::new(RefCell::new({
        let mut __bytes = (grouping).to_c_bytes();
        __bytes.push(0);
        __bytes
    }));
    let _dtor_result = DestroyGuard::new(&result);
    __return.write(
        if (!((*result.borrow()).len() <= 1))
            && ((({ (*result.borrow())[0_usize] } as i32) <= 0)
                || (({ (*result.borrow())[0_usize] } as i32) == 127))
        {
            vec![0]
        } else {
            (*result.borrow()).clone()
        },
    );
    return;
}
thread_local!(
    pub static id_57: Value<std_locale_id> = Rc::new(RefCell::new({
        let __v: Value<std_locale_id> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        std_locale_id::constructor_2(
            __v.as_pointer(),
            std_locale___category { value: (2 as i32) },
        );
        Rc::try_unwrap(__v).ok().unwrap().into_inner()
    }));
);
#[derive(TypeTraits, CppRecord)]
#[byte_size(56)]
pub struct std_numpunct_char_ {
    #[offset(0)]
    #[byte_size(16)]
    pub __base: std_locale_facet,
    #[offset(0)]
    #[byte_size(8)]
    pub __vptr: VPtr<std_numpunct_char__VTable>,
    #[offset(16)]
    point_: i8,
    #[offset(17)]
    separator_: i8,
    #[offset(24)]
    #[byte_size(32)]
    grouping_: Vec<i8>,
}
pub struct std_numpunct_char__VTable {
    pub __type: TypeInfo,
    pub __cast: fn(Ptr<std_numpunct_char_>, ::std::any::TypeId) -> Option<Box<dyn ::std::any::Any>>,
    pub do_decimal_point: fn(LvalueRef<Const<std_numpunct_char_>>) -> i8,
    pub do_thousands_sep: fn(LvalueRef<Const<std_numpunct_char_>>) -> i8,
    pub do_grouping: fn(LvalueRef<Const<std_numpunct_char_>>, Ptr<Vec<i8>>),
    pub do_truename: fn(LvalueRef<Const<std_numpunct_char_>>, Ptr<Vec<i8>>),
    pub do_falsename: fn(LvalueRef<Const<std_numpunct_char_>>, Ptr<Vec<i8>>),
}
impl std_numpunct_char_ {
    const __VTABLE_0: std_locale_facet_VTable = std_locale_facet_VTable {
        __type: TypeInfo::of::<std_numpunct_char_>(c"NSt7__cxx118numpunctIcEE"),
        __cast: |__this, __type| {
            let __p = (__this)
                .derived_ptr::<std_numpunct_char_>(offset_of_field!(std_numpunct_char_, __base));
            if __type == ::std::any::TypeId::of::<()>() {
                return Some(Box::new(__p.to_any().clone()));
            }
            if __type == ::std::any::TypeId::of::<std_numpunct_char_>() {
                return Some(Box::new(__p.clone()));
            }
            None
        },
        __delete: |__this| {
            let __p = (__this)
                .derived_ptr::<std_numpunct_char_>(offset_of_field!(std_numpunct_char_, __base));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
            __p.delete();
        },
        __destroy: |__this| {
            let __p = (__this)
                .derived_ptr::<std_numpunct_char_>(offset_of_field!(std_numpunct_char_, __base));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
    };
    const __VTABLE_1: std_numpunct_char__VTable = std_numpunct_char__VTable {
        __type: TypeInfo::of::<std_numpunct_char_>(c"NSt7__cxx118numpunctIcEE"),
        __cast: |__this, __type| {
            let __p = __this;
            if __type == ::std::any::TypeId::of::<()>() {
                return Some(Box::new(__p.to_any().clone()));
            }
            None
        },
        do_decimal_point: |__this| {
            std_numpunct_char_::do_decimal_point(LvalueRef::bind(__this.const_cast()))
        },
        do_thousands_sep: |__this| {
            std_numpunct_char_::do_thousands_sep(LvalueRef::bind(__this.const_cast()))
        },
        do_grouping: |__this, __a0| {
            std_numpunct_char_::do_grouping(LvalueRef::bind(__this.const_cast()), __a0)
        },
        do_truename: |__this, __a0| {
            std_numpunct_char_::do_truename(LvalueRef::bind(__this.const_cast()), __a0)
        },
        do_falsename: |__this, __a0| {
            std_numpunct_char_::do_falsename(LvalueRef::bind(__this.const_cast()), __a0)
        },
    };
    pub fn do_decimal_point_virtual(this: LvalueRef<Const<std_numpunct_char_>>) -> i8 {
        let __f = this
            .const_cast()
            .with(|__s| __s.__vptr)
            .get()
            .do_decimal_point;
        __f(this)
    }
    pub fn do_thousands_sep_virtual(this: LvalueRef<Const<std_numpunct_char_>>) -> i8 {
        let __f = this
            .const_cast()
            .with(|__s| __s.__vptr)
            .get()
            .do_thousands_sep;
        __f(this)
    }
    pub fn do_grouping_virtual(this: LvalueRef<Const<std_numpunct_char_>>, __a0: Ptr<Vec<i8>>) {
        let __f = this.const_cast().with(|__s| __s.__vptr).get().do_grouping;
        __f(this, __a0)
    }
    pub fn do_truename_virtual(this: LvalueRef<Const<std_numpunct_char_>>, __a0: Ptr<Vec<i8>>) {
        let __f = this.const_cast().with(|__s| __s.__vptr).get().do_truename;
        __f(this, __a0)
    }
    pub fn do_falsename_virtual(this: LvalueRef<Const<std_numpunct_char_>>, __a0: Ptr<Vec<i8>>) {
        let __f = this.const_cast().with(|__s| __s.__vptr).get().do_falsename;
        __f(this, __a0)
    }
}
impl std_numpunct_char_ {
    fn delete_virtual(__p: Ptr<std_numpunct_char_>) {
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl std_numpunct_char_ {
    fn destroy_virtual(this: LvalueRef<std_numpunct_char_>) {
        let __p = this.as_pointer();
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl std_numpunct_char_ {
    pub fn constructor_1(this: Ptr<Self>, mut references: usize) {
        std_locale_facet::constructor_2(field_ptr!(this, __base), references);
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
        field!(field!(this, __base), __vptr).write(VPtr::new(&std_numpunct_char_::__VTABLE_0));
        field!(this, __vptr).write(VPtr::new(&std_numpunct_char_::__VTABLE_1));
        field!(this, point_).write('.' as i8);
        field!(this, separator_).write(',' as i8);
        field!(this, grouping_).write(vec![0]);
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, grouping_)));
            }
        });
    }
    pub fn decimal_point(this: LvalueRef<Const<Self>>) -> i8 {
        let this = this.const_cast();
        return { std_numpunct_char_::do_decimal_point_virtual(LvalueRef::bind(this.clone())) };
    }
    pub fn thousands_sep(this: LvalueRef<Const<Self>>) -> i8 {
        let this = this.const_cast();
        return { std_numpunct_char_::do_thousands_sep_virtual(LvalueRef::bind(this.clone())) };
    }
    pub fn grouping(this: LvalueRef<Const<Self>>, __return: Ptr<Vec<i8>>) {
        let this = this.const_cast();
        {
            std_numpunct_char_::do_grouping_virtual(LvalueRef::bind(this.clone()), __return.clone())
        };
        return;
    }
    pub fn truename(this: LvalueRef<Const<Self>>, __return: Ptr<Vec<i8>>) {
        let this = this.const_cast();
        {
            std_numpunct_char_::do_truename_virtual(LvalueRef::bind(this.clone()), __return.clone())
        };
        return;
    }
    pub fn falsename(this: LvalueRef<Const<Self>>, __return: Ptr<Vec<i8>>) {
        let this = this.const_cast();
        {
            std_numpunct_char_::do_falsename_virtual(
                LvalueRef::bind(this.clone()),
                __return.clone(),
            )
        };
        return;
    }
    fn do_decimal_point(this: LvalueRef<Const<Self>>) -> i8 {
        let this = this.const_cast();
        return field!(this, point_).read();
    }
    fn do_thousands_sep(this: LvalueRef<Const<Self>>) -> i8 {
        let this = this.const_cast();
        return field!(this, separator_).read();
    }
    fn do_grouping(this: LvalueRef<Const<Self>>, __return: Ptr<Vec<i8>>) {
        let this = this.const_cast();
        __return.write(((*this.upgrade().deref()).grouping_).clone());
        return;
    }
    fn do_truename(this: LvalueRef<Const<Self>>, __return: Ptr<Vec<i8>>) {
        let this = this.const_cast();
        {
            __cpp2rust_widen_134(__return.clone(), Ptr::<i8>::from_string_literal(b"true"))
        };
        return;
    }
    fn do_falsename(this: LvalueRef<Const<Self>>, __return: Ptr<Vec<i8>>) {
        let this = this.const_cast();
        {
            __cpp2rust_widen_134(__return.clone(), Ptr::<i8>::from_string_literal(b"false"))
        };
        return;
    }
}
impl Destructible for std_numpunct_char_ {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        field!(field!(this, __base), __vptr).write(VPtr::new(&std_numpunct_char_::__VTABLE_0));
        field!(this, __vptr).write(VPtr::new(&std_numpunct_char_::__VTABLE_1));
        Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, grouping_)));
        Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
    }
    fn delete_object(this: Ptr<Self>) {
        Self::delete_virtual(this)
    }
}
#[derive(TypeTraits, CppRecord)]
#[byte_size(56)]
pub struct std_numpunct_byname_char_ {
    #[offset(0)]
    #[byte_size(56)]
    pub __base: std_numpunct_char_,
}
impl std_numpunct_byname_char_ {
    const __VTABLE_0: std_locale_facet_VTable = std_locale_facet_VTable {
        __type: TypeInfo::of::<std_numpunct_byname_char_>(c"NSt7__cxx1115numpunct_bynameIcEE"),
        __cast: |__this, __type| {
            let __p = (__this)
                .derived_ptr::<std_numpunct_char_>(offset_of_field!(std_numpunct_char_, __base))
                .derived_ptr::<std_numpunct_byname_char_>(offset_of_field!(
                    std_numpunct_byname_char_,
                    __base
                ));
            if __type == ::std::any::TypeId::of::<()>() {
                return Some(Box::new(__p.to_any().clone()));
            }
            if __type == ::std::any::TypeId::of::<std_numpunct_byname_char_>() {
                return Some(Box::new(__p.clone()));
            }
            if __type == ::std::any::TypeId::of::<std_numpunct_char_>() {
                return Some(Box::new(
                    (__p).map_non_null(|__p| field_ptr!(__p, __base)).clone(),
                ));
            }
            None
        },
        __delete: |__this| {
            let __p = (__this)
                .derived_ptr::<std_numpunct_char_>(offset_of_field!(std_numpunct_char_, __base))
                .derived_ptr::<std_numpunct_byname_char_>(offset_of_field!(
                    std_numpunct_byname_char_,
                    __base
                ));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
            __p.delete();
        },
        __destroy: |__this| {
            let __p = (__this)
                .derived_ptr::<std_numpunct_char_>(offset_of_field!(std_numpunct_char_, __base))
                .derived_ptr::<std_numpunct_byname_char_>(offset_of_field!(
                    std_numpunct_byname_char_,
                    __base
                ));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
    };
    const __VTABLE_1: std_numpunct_char__VTable = std_numpunct_char__VTable {
        __type: TypeInfo::of::<std_numpunct_byname_char_>(c"NSt7__cxx1115numpunct_bynameIcEE"),
        __cast: |__this, __type| {
            let __p = (__this).derived_ptr::<std_numpunct_byname_char_>(offset_of_field!(
                std_numpunct_byname_char_,
                __base
            ));
            if __type == ::std::any::TypeId::of::<()>() {
                return Some(Box::new(__p.to_any().clone()));
            }
            if __type == ::std::any::TypeId::of::<std_numpunct_byname_char_>() {
                return Some(Box::new(__p.clone()));
            }
            None
        },
        do_decimal_point: |__this| {
            std_numpunct_char_::do_decimal_point(LvalueRef::bind(__this.const_cast()))
        },
        do_thousands_sep: |__this| {
            std_numpunct_char_::do_thousands_sep(LvalueRef::bind(__this.const_cast()))
        },
        do_grouping: |__this, __a0| {
            std_numpunct_char_::do_grouping(LvalueRef::bind(__this.const_cast()), __a0)
        },
        do_truename: |__this, __a0| {
            std_numpunct_char_::do_truename(LvalueRef::bind(__this.const_cast()), __a0)
        },
        do_falsename: |__this, __a0| {
            std_numpunct_char_::do_falsename(LvalueRef::bind(__this.const_cast()), __a0)
        },
    };
}
impl std_numpunct_byname_char_ {
    fn delete_virtual(__p: Ptr<std_numpunct_byname_char_>) {
        let __p = (__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base));
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl std_numpunct_byname_char_ {
    fn destroy_virtual(this: LvalueRef<std_numpunct_byname_char_>) {
        let __p = this.as_pointer();
        let __p = (__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base));
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl std_numpunct_byname_char_ {
    pub fn constructor_2(this: Ptr<Self>, name: LvalueRef<Const<Vec<i8>>>, mut references: usize) {
        let name = name.const_cast();
        std_numpunct_char_::constructor_1(field_ptr!(this, __base), references);
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
        field!(field!(field!(this, __base), __base), __vptr)
            .write(VPtr::new(&std_numpunct_byname_char_::__VTABLE_0));
        field!(field!(this, __base), __vptr)
            .write(VPtr::new(&std_numpunct_byname_char_::__VTABLE_1));
        if !({ __cpp2rust_is_classic_44(LvalueRef::bind((name).clone())) }) {
            object!(
                characters,
                std___cpp2rust_c_locale::constructor_1(0, LvalueRef::bind((name).clone()))
            );
            object!(
                guard,
                std___cpp2rust_c_locale::constructor_1(1, LvalueRef::bind((name).clone()))
            );
            let __rhs = {
                __cpp2rust_character_136(libcc2rs::c_nl_langinfo((65536_u32) as i32), '.' as i8)
            };
            field!(field!(this, __base), point_).write(__rhs);
            let mut separator: Ptr<i8> = libcc2rs::c_nl_langinfo((65537_u32) as i32);
            if ((separator.read()) as i32) != (('\0' as i8) as i32) {
                let __rhs = { __cpp2rust_character_136((separator).clone(), ',' as i8) };
                field!(field!(this, __base), separator_).write(__rhs);
                {
                    temporary!(__tmp_50: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                    {
                        field!(field!(this, __base), grouping_).write(
                            (temporary!(__tmp_50, {
                                __cpp2rust_grouping_137(
                                    __tmp_50.as_pointer(),
                                    libcc2rs::c_nl_langinfo((65538_u32) as i32),
                                )
                            }))
                            .with_mut(|__v: &mut Vec<i8>| __v.take_chars()),
                        );
                    }
                };
            }
        }
    }
}
impl Destructible for std_numpunct_byname_char_ {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        field!(field!(field!(this, __base), __base), __vptr)
            .write(VPtr::new(&std_numpunct_byname_char_::__VTABLE_0));
        field!(field!(this, __base), __vptr)
            .write(VPtr::new(&std_numpunct_byname_char_::__VTABLE_1));
        Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
    }
    fn delete_object(this: Ptr<Self>) {
        Self::delete_virtual(this)
    }
}
pub fn __cpp2rust_group_138(
    __return: Ptr<Vec<i8>>,
    digits: LvalueRef<Const<Vec<i8>>>,
    mut separator: i8,
    grouping: LvalueRef<Const<Vec<i8>>>,
) {
    let digits = digits.const_cast();
    let grouping = grouping.const_cast();
    if (*grouping.upgrade().deref()).len() <= 1 {
        __return.write((*digits.upgrade().deref()).clone());
        return;
    }
    let reversed: Value<Vec<i8>> = Rc::new(RefCell::new(vec![0]));
    let _dtor_reversed = DestroyGuard::new(&reversed);
    let mut group: usize = 0_usize;
    let mut count: i32 = 0;
    {
        let mut i: usize = (*digits.upgrade().deref()).len() - 1;
        'loop_: while i > 0_usize {
            'for_body: {
                let mut size: i8 = index!(grouping, group).read();
                if ((size as i32) > 0) && ((size as i32) != 127) && (count == (size as i32)) {
                    reversed.with_mut(|__b0| {
                        (*__b0).pop();
                        (*__b0).push(separator);
                        (*__b0).push(0)
                    });
                    count = 0;
                    if { (group).wrapping_add(1_usize) } < {
                        (*grouping.upgrade().deref()).len() - 1
                    } {
                        group.prefix_inc();
                    }
                }
                {
                    let mut __tmp_51 = { index!(digits, (i).wrapping_sub(1_usize)).read() };
                    reversed.with_mut(|__b0| {
                        (*__b0).pop();
                        (*__b0).push(__tmp_51);
                        (*__b0).push(0)
                    })
                };
                count.prefix_inc();
            }
            i.prefix_dec();
        }
    }
    {
        temporary!(__tmp_52: Value<CxxAllocator<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(__tmp_52 = Rc::new(RefCell::new(CxxAllocator::zero_init())));
            basic_string_construct_139(
                __return.clone(),
                { basic_string_rbegin_140(LvalueRef::bind(reversed.as_pointer())) },
                { basic_string_rend_141(LvalueRef::bind(reversed.as_pointer())) },
                LvalueRef::bind(__tmp_52.as_pointer()),
            )
        }
    };
    return;
}
pub fn __cpp2rust_put_142(
    out: std_ostreambuf_iterator_char__std_char_traits_char__,
    stream: LvalueRef<std_ios_base>,
    mut fill: i8,
    text: LvalueRef<Const<Vec<i8>>>,
    mut prefix: usize,
) -> std_ostreambuf_iterator_char__std_char_traits_char__ {
    let stream = stream.as_pointer();
    let text = text.const_cast();
    let out: Value<std_ostreambuf_iterator_char__std_char_traits_char__> =
        Rc::new(RefCell::new(out));
    let mut width: isize = { std_ios_base::width_11(LvalueRef::bind((stream).clone())) };
    let mut padding: usize = if ({ width } > { ((*text.upgrade().deref()).len() - 1) as isize }) {
        (width as usize).wrapping_sub((*text.upgrade().deref()).len() - 1)
    } else {
        0_usize
    };
    {
        std_ios_base::width_12(LvalueRef::bind((stream).clone()), 0_isize)
    };
    let mut adjust: std__Ios_Fmtflags = {
        operator_bitand_67(
            { std_ios_base::flags_4(LvalueRef::bind((stream).clone())) },
            176 as std__Ios_Fmtflags,
        )
    };
    let mut before: usize = if (adjust as i32) == ((32 as std__Ios_Fmtflags) as i32) {
        (*text.upgrade().deref()).len() - 1
    } else {
        if (adjust as i32) == ((16 as std__Ios_Fmtflags) as i32) {
            prefix
        } else {
            0_usize
        }
    };
    {
        let mut i: usize = 0_usize;
        'loop_: while { i } <= { (*text.upgrade().deref()).len() - 1 } {
            'for_body: {
                if i == before {
                    'loop_: while padding > 0_usize {
                        'for_body: {
                            std_ostreambuf_iterator_char__std_char_traits_char__ :: operator_assign_4 ( LvalueRef::bind((  { std_ostreambuf_iterator_char__std_char_traits_char__ :: operator_deref ( LvalueRef::bind(out .as_pointer() ) , ) }   ).as_pointer() ) , fill , ) ;
                            std_ostreambuf_iterator_char__std_char_traits_char__::operator_inc_6(
                                LvalueRef::bind(out.as_pointer()),
                            );
                        }
                        padding.prefix_dec();
                    }
                }
                if { i } < { (*text.upgrade().deref()).len() - 1 } {
                    std_ostreambuf_iterator_char__std_char_traits_char__ :: operator_assign_4 ( LvalueRef::bind((  { std_ostreambuf_iterator_char__std_char_traits_char__ :: operator_deref ( LvalueRef::bind(out .as_pointer() ) , ) }   ).as_pointer() ) ,   index!(text, i ) .read()   , ) ;
                    std_ostreambuf_iterator_char__std_char_traits_char__::operator_inc_6(
                        LvalueRef::bind(out.as_pointer()),
                    );
                }
            }
            i.prefix_inc();
        }
    }
    return (*out.borrow()).clone();
}
thread_local!(
    pub static id_55: Value<std_locale_id> = Rc::new(RefCell::new({
        let __v: Value<std_locale_id> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        std_locale_id::constructor_2(
            __v.as_pointer(),
            std_locale___category { value: (2 as i32) },
        );
        Rc::try_unwrap(__v).ok().unwrap().into_inner()
    }));
);
#[derive(TypeTraits, CppRecord)]
#[byte_size(16)]
pub struct std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___ {
    #[offset(0)]
    #[byte_size(16)]
    pub __base: std_locale_facet,
    #[offset(0)]
    #[byte_size(8)]
    pub __vptr:
        VPtr<std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char____VTable>,
}
pub struct std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char____VTable {
    pub __type: TypeInfo,
    pub __cast: fn(
        Ptr<std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___>,
        ::std::any::TypeId,
    ) -> Option<Box<dyn ::std::any::Any>>,
    pub do_put_11: fn(
        LvalueRef<Const<std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___>>,
        std_ostreambuf_iterator_char__std_char_traits_char__,
        LvalueRef<std_ios_base>,
        i8,
        bool,
    ) -> std_ostreambuf_iterator_char__std_char_traits_char__,
    pub do_put_12: fn(
        LvalueRef<Const<std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___>>,
        std_ostreambuf_iterator_char__std_char_traits_char__,
        LvalueRef<std_ios_base>,
        i8,
        i64,
    ) -> std_ostreambuf_iterator_char__std_char_traits_char__,
    pub do_put_13: fn(
        LvalueRef<Const<std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___>>,
        std_ostreambuf_iterator_char__std_char_traits_char__,
        LvalueRef<std_ios_base>,
        i8,
        i64,
    ) -> std_ostreambuf_iterator_char__std_char_traits_char__,
    pub do_put_14: fn(
        LvalueRef<Const<std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___>>,
        std_ostreambuf_iterator_char__std_char_traits_char__,
        LvalueRef<std_ios_base>,
        i8,
        u64,
    ) -> std_ostreambuf_iterator_char__std_char_traits_char__,
    pub do_put_15: fn(
        LvalueRef<Const<std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___>>,
        std_ostreambuf_iterator_char__std_char_traits_char__,
        LvalueRef<std_ios_base>,
        i8,
        u64,
    ) -> std_ostreambuf_iterator_char__std_char_traits_char__,
    pub do_put_16: fn(
        LvalueRef<Const<std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___>>,
        std_ostreambuf_iterator_char__std_char_traits_char__,
        LvalueRef<std_ios_base>,
        i8,
        f64,
    ) -> std_ostreambuf_iterator_char__std_char_traits_char__,
    pub do_put_17: fn(
        LvalueRef<Const<std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___>>,
        std_ostreambuf_iterator_char__std_char_traits_char__,
        LvalueRef<std_ios_base>,
        i8,
        f64,
    ) -> std_ostreambuf_iterator_char__std_char_traits_char__,
    pub do_put_18: fn(
        LvalueRef<Const<std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___>>,
        std_ostreambuf_iterator_char__std_char_traits_char__,
        LvalueRef<std_ios_base>,
        i8,
        AnyPtr,
    ) -> std_ostreambuf_iterator_char__std_char_traits_char__,
}
impl std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___ {
    const __VTABLE_0: std_locale_facet_VTable = std_locale_facet_VTable {
        __type: TypeInfo::of::<
            std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___,
        >(c"St7num_putIcSt19ostreambuf_iteratorIcSt11char_traitsIcEEE"),
        __cast: |__this, __type| {
            let __p = (__this).derived_ptr::<std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___>(offset_of_field!(std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___, __base));
            if __type == ::std::any::TypeId::of::<()>() {
                return Some(Box::new(__p.to_any().clone()));
            }
            if __type
                == ::std::any::TypeId::of::<
                    std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___,
                >()
            {
                return Some(Box::new(__p.clone()));
            }
            None
        },
        __delete: |__this| {
            let __p = (__this).derived_ptr::<std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___>(offset_of_field!(std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___, __base));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
            __p.delete();
        },
        __destroy: |__this| {
            let __p = (__this).derived_ptr::<std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___>(offset_of_field!(std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___, __base));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
    };
    const __VTABLE_1:
        std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char____VTable =
        std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char____VTable {
            __type: TypeInfo::of::<
                std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___,
            >(c"St7num_putIcSt19ostreambuf_iteratorIcSt11char_traitsIcEEE"),
            __cast: |__this, __type| {
                let __p = __this;
                if __type == ::std::any::TypeId::of::<()>() {
                    return Some(Box::new(__p.to_any().clone()));
                }
                None
            },
            do_put_11: |__this, __a0, __a1, __a2, __a3| {
                std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___::do_put_11(
                    LvalueRef::bind(__this.const_cast()),
                    __a0,
                    __a1,
                    __a2,
                    __a3,
                )
            },
            do_put_12: |__this, __a0, __a1, __a2, __a3| {
                std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___::do_put_12(
                    LvalueRef::bind(__this.const_cast()),
                    __a0,
                    __a1,
                    __a2,
                    __a3,
                )
            },
            do_put_13: |__this, __a0, __a1, __a2, __a3| {
                std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___::do_put_13(
                    LvalueRef::bind(__this.const_cast()),
                    __a0,
                    __a1,
                    __a2,
                    __a3,
                )
            },
            do_put_14: |__this, __a0, __a1, __a2, __a3| {
                std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___::do_put_14(
                    LvalueRef::bind(__this.const_cast()),
                    __a0,
                    __a1,
                    __a2,
                    __a3,
                )
            },
            do_put_15: |__this, __a0, __a1, __a2, __a3| {
                std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___::do_put_15(
                    LvalueRef::bind(__this.const_cast()),
                    __a0,
                    __a1,
                    __a2,
                    __a3,
                )
            },
            do_put_16: |__this, __a0, __a1, __a2, __a3| {
                std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___::do_put_16(
                    LvalueRef::bind(__this.const_cast()),
                    __a0,
                    __a1,
                    __a2,
                    __a3,
                )
            },
            do_put_17: |__this, __a0, __a1, __a2, __a3| {
                std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___::do_put_17(
                    LvalueRef::bind(__this.const_cast()),
                    __a0,
                    __a1,
                    __a2,
                    __a3,
                )
            },
            do_put_18: |__this, __a0, __a1, __a2, __a3| {
                std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___::do_put_18(
                    LvalueRef::bind(__this.const_cast()),
                    __a0,
                    __a1,
                    __a2,
                    __a3,
                )
            },
        };
    pub fn do_put_11_virtual(
        this: LvalueRef<
            Const<std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___>,
        >,
        __a0: std_ostreambuf_iterator_char__std_char_traits_char__,
        __a1: LvalueRef<std_ios_base>,
        __a2: i8,
        __a3: bool,
    ) -> std_ostreambuf_iterator_char__std_char_traits_char__ {
        let __f = this.const_cast().with(|__s| __s.__vptr).get().do_put_11;
        __f(this, __a0, __a1, __a2, __a3)
    }
    pub fn do_put_12_virtual(
        this: LvalueRef<
            Const<std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___>,
        >,
        __a0: std_ostreambuf_iterator_char__std_char_traits_char__,
        __a1: LvalueRef<std_ios_base>,
        __a2: i8,
        __a3: i64,
    ) -> std_ostreambuf_iterator_char__std_char_traits_char__ {
        let __f = this.const_cast().with(|__s| __s.__vptr).get().do_put_12;
        __f(this, __a0, __a1, __a2, __a3)
    }
    pub fn do_put_13_virtual(
        this: LvalueRef<
            Const<std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___>,
        >,
        __a0: std_ostreambuf_iterator_char__std_char_traits_char__,
        __a1: LvalueRef<std_ios_base>,
        __a2: i8,
        __a3: i64,
    ) -> std_ostreambuf_iterator_char__std_char_traits_char__ {
        let __f = this.const_cast().with(|__s| __s.__vptr).get().do_put_13;
        __f(this, __a0, __a1, __a2, __a3)
    }
    pub fn do_put_14_virtual(
        this: LvalueRef<
            Const<std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___>,
        >,
        __a0: std_ostreambuf_iterator_char__std_char_traits_char__,
        __a1: LvalueRef<std_ios_base>,
        __a2: i8,
        __a3: u64,
    ) -> std_ostreambuf_iterator_char__std_char_traits_char__ {
        let __f = this.const_cast().with(|__s| __s.__vptr).get().do_put_14;
        __f(this, __a0, __a1, __a2, __a3)
    }
    pub fn do_put_15_virtual(
        this: LvalueRef<
            Const<std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___>,
        >,
        __a0: std_ostreambuf_iterator_char__std_char_traits_char__,
        __a1: LvalueRef<std_ios_base>,
        __a2: i8,
        __a3: u64,
    ) -> std_ostreambuf_iterator_char__std_char_traits_char__ {
        let __f = this.const_cast().with(|__s| __s.__vptr).get().do_put_15;
        __f(this, __a0, __a1, __a2, __a3)
    }
    pub fn do_put_16_virtual(
        this: LvalueRef<
            Const<std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___>,
        >,
        __a0: std_ostreambuf_iterator_char__std_char_traits_char__,
        __a1: LvalueRef<std_ios_base>,
        __a2: i8,
        __a3: f64,
    ) -> std_ostreambuf_iterator_char__std_char_traits_char__ {
        let __f = this.const_cast().with(|__s| __s.__vptr).get().do_put_16;
        __f(this, __a0, __a1, __a2, __a3)
    }
    pub fn do_put_17_virtual(
        this: LvalueRef<
            Const<std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___>,
        >,
        __a0: std_ostreambuf_iterator_char__std_char_traits_char__,
        __a1: LvalueRef<std_ios_base>,
        __a2: i8,
        __a3: f64,
    ) -> std_ostreambuf_iterator_char__std_char_traits_char__ {
        let __f = this.const_cast().with(|__s| __s.__vptr).get().do_put_17;
        __f(this, __a0, __a1, __a2, __a3)
    }
    pub fn do_put_18_virtual(
        this: LvalueRef<
            Const<std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___>,
        >,
        __a0: std_ostreambuf_iterator_char__std_char_traits_char__,
        __a1: LvalueRef<std_ios_base>,
        __a2: i8,
        __a3: AnyPtr,
    ) -> std_ostreambuf_iterator_char__std_char_traits_char__ {
        let __f = this.const_cast().with(|__s| __s.__vptr).get().do_put_18;
        __f(this, __a0, __a1, __a2, __a3)
    }
}
impl std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___ {
    fn delete_virtual(
        __p: Ptr<std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___>,
    ) {
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___ {
    fn destroy_virtual(
        this: LvalueRef<std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___>,
    ) {
        let __p = this.as_pointer();
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___ {
    pub fn constructor_1(this: Ptr<Self>, mut references: usize) {
        std_locale_facet::constructor_2(field_ptr!(this, __base), references);
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
        field!(field!(this, __base), __vptr).write(VPtr::new(
            &std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___::__VTABLE_0,
        ));
        field!(this, __vptr).write(VPtr::new(
            &std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___::__VTABLE_1,
        ));
    }
    pub fn put_3(
        this: LvalueRef<Const<Self>>,
        mut out: std_ostreambuf_iterator_char__std_char_traits_char__,
        stream: LvalueRef<std_ios_base>,
        mut fill: i8,
        mut value: i64,
    ) -> std_ostreambuf_iterator_char__std_char_traits_char__ {
        let this = this.const_cast();
        let stream = stream.as_pointer();
        return {
            std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___::do_put_12_virtual ( LvalueRef::bind(this.clone()) , out , LvalueRef ::bind ( (stream ).clone() ) , fill , value , )
        };
    }
    pub fn put_5(
        this: LvalueRef<Const<Self>>,
        mut out: std_ostreambuf_iterator_char__std_char_traits_char__,
        stream: LvalueRef<std_ios_base>,
        mut fill: i8,
        mut value: u64,
    ) -> std_ostreambuf_iterator_char__std_char_traits_char__ {
        let this = this.const_cast();
        let stream = stream.as_pointer();
        return {
            std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___::do_put_14_virtual ( LvalueRef::bind(this.clone()) , out , LvalueRef ::bind ( (stream ).clone() ) , fill , value , )
        };
    }
    fn do_put_11(
        this: LvalueRef<Const<Self>>,
        mut out: std_ostreambuf_iterator_char__std_char_traits_char__,
        stream: LvalueRef<std_ios_base>,
        mut fill: i8,
        mut value: bool,
    ) -> std_ostreambuf_iterator_char__std_char_traits_char__ {
        let this = this.const_cast();
        let stream = stream.as_pointer();
        if (({
            operator_bitand_67(
                { std_ios_base::flags_4(LvalueRef::bind((stream).clone())) },
                1 as std__Ios_Fmtflags,
            )
        }) as i32)
            == (((0) as std__Ios_Fmtflags) as i32)
        {
            return {
                std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___::do_put_12_virtual ( LvalueRef::bind(this.clone()) , out , LvalueRef ::bind ( (stream ).clone() ) , fill ,   value as i64   , )
            };
        }
        let names: Ptr<std_numpunct_char_> = ({
            use_facet_60(LvalueRef::bind(
                ({ std_ios_base::_M_getloc(LvalueRef::bind((stream).clone())) }).const_cast(),
            ))
        })
        .const_cast();
        return {
            temporary!(__tmp_53: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                temporary!(
                    __tmp_53,
                    if value {
                        {
                            std_numpunct_char_::truename(
                                LvalueRef::bind((names).clone()),
                                __tmp_53.as_pointer(),
                            )
                        };
                    } else {
                        {
                            std_numpunct_char_::falsename(
                                LvalueRef::bind((names).clone()),
                                __tmp_53.as_pointer(),
                            )
                        };
                    }
                );
                __cpp2rust_put_142(
                    out,
                    LvalueRef::bind((stream).clone()),
                    fill,
                    LvalueRef::bind(__tmp_53.as_pointer()),
                    0_usize,
                )
            }
        };
    }
    fn do_put_12(
        this: LvalueRef<Const<Self>>,
        mut out: std_ostreambuf_iterator_char__std_char_traits_char__,
        stream: LvalueRef<std_ios_base>,
        mut fill: i8,
        mut value: i64,
    ) -> std_ostreambuf_iterator_char__std_char_traits_char__ {
        let this = this.const_cast();
        let stream = stream.as_pointer();
        return {
            std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___::__put_signed(
                LvalueRef::bind(this.clone()),
                out,
                LvalueRef::bind((stream).clone()),
                fill,
                value,
            )
        };
    }
    fn do_put_13(
        this: LvalueRef<Const<Self>>,
        mut out: std_ostreambuf_iterator_char__std_char_traits_char__,
        stream: LvalueRef<std_ios_base>,
        mut fill: i8,
        mut value: i64,
    ) -> std_ostreambuf_iterator_char__std_char_traits_char__ {
        let this = this.const_cast();
        let stream = stream.as_pointer();
        return {
            std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___::__put_signed(
                LvalueRef::bind(this.clone()),
                out,
                LvalueRef::bind((stream).clone()),
                fill,
                value,
            )
        };
    }
    fn do_put_14(
        this: LvalueRef<Const<Self>>,
        mut out: std_ostreambuf_iterator_char__std_char_traits_char__,
        stream: LvalueRef<std_ios_base>,
        mut fill: i8,
        mut value: u64,
    ) -> std_ostreambuf_iterator_char__std_char_traits_char__ {
        let this = this.const_cast();
        let stream = stream.as_pointer();
        return {
            std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___::__put_integer(
                LvalueRef::bind(this.clone()),
                out,
                LvalueRef::bind((stream).clone()),
                fill,
                value,
                Ptr::<i8>::from_string_literal(b""),
            )
        };
    }
    fn do_put_15(
        this: LvalueRef<Const<Self>>,
        mut out: std_ostreambuf_iterator_char__std_char_traits_char__,
        stream: LvalueRef<std_ios_base>,
        mut fill: i8,
        mut value: u64,
    ) -> std_ostreambuf_iterator_char__std_char_traits_char__ {
        let this = this.const_cast();
        let stream = stream.as_pointer();
        return {
            std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___::__put_integer(
                LvalueRef::bind(this.clone()),
                out,
                LvalueRef::bind((stream).clone()),
                fill,
                value,
                Ptr::<i8>::from_string_literal(b""),
            )
        };
    }
    fn do_put_16(
        this: LvalueRef<Const<Self>>,
        mut out: std_ostreambuf_iterator_char__std_char_traits_char__,
        stream: LvalueRef<std_ios_base>,
        mut fill: i8,
        mut value: f64,
    ) -> std_ostreambuf_iterator_char__std_char_traits_char__ {
        let this = this.const_cast();
        let stream = stream.as_pointer();
        return {
            std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___::__put_float_24_double ( LvalueRef::bind(this.clone()) , out , LvalueRef ::bind ( (stream ).clone() ) , fill , value , Ptr::<i8 >::from_string_literal(b"" ) , )
        };
    }
    fn do_put_17(
        this: LvalueRef<Const<Self>>,
        mut out: std_ostreambuf_iterator_char__std_char_traits_char__,
        stream: LvalueRef<std_ios_base>,
        mut fill: i8,
        mut value: f64,
    ) -> std_ostreambuf_iterator_char__std_char_traits_char__ {
        let this = this.const_cast();
        let stream = stream.as_pointer();
        return {
            std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___::__put_float_24_long_double ( LvalueRef::bind(this.clone()) , out , LvalueRef ::bind ( (stream ).clone() ) , fill , value , Ptr::<i8 >::from_string_literal(b"L" ) , )
        };
    }
    fn do_put_18(
        this: LvalueRef<Const<Self>>,
        mut out: std_ostreambuf_iterator_char__std_char_traits_char__,
        stream: LvalueRef<std_ios_base>,
        mut fill: i8,
        mut value: AnyPtr,
    ) -> std_ostreambuf_iterator_char__std_char_traits_char__ {
        let this = this.const_cast();
        let stream = stream.as_pointer();
        let mut flags: std__Ios_Fmtflags =
            { std_ios_base::flags_4(LvalueRef::bind((stream).clone())) };
        {
            std_ios_base::flags_5(LvalueRef::bind((stream).clone()), {
                operator_bitor_68(
                    {
                        operator_bitor_68(
                            {
                                operator_bitand_67(flags, {
                                    operator_bitnot_69({
                                        operator_bitor_68(
                                            74 as std__Ios_Fmtflags,
                                            16384 as std__Ios_Fmtflags,
                                        )
                                    })
                                })
                            },
                            8 as std__Ios_Fmtflags,
                        )
                    },
                    512 as std__Ios_Fmtflags,
                )
            })
        };
        out = {
            std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___::__put_integer(
                LvalueRef::bind(this.clone()),
                (out).clone(),
                LvalueRef::bind((stream).clone()),
                fill,
                value.to_int() as u64,
                Ptr::<i8>::from_string_literal(b""),
            )
        };
        {
            std_ios_base::flags_5(LvalueRef::bind((stream).clone()), flags)
        };
        return out;
    }
    fn __has(stream: LvalueRef<std_ios_base>, mut flag: std__Ios_Fmtflags) -> bool {
        let stream = stream.as_pointer();
        return (({
            operator_bitand_67(
                { std_ios_base::flags_4(LvalueRef::bind((stream).clone())) },
                flag,
            )
        }) as i32)
            != (((0) as std__Ios_Fmtflags) as i32);
    }
    fn __put_signed(
        this: LvalueRef<Const<Self>>,
        mut out: std_ostreambuf_iterator_char__std_char_traits_char__,
        stream: LvalueRef<std_ios_base>,
        mut fill: i8,
        mut value: i64,
    ) -> std_ostreambuf_iterator_char__std_char_traits_char__ {
        let this = this.const_cast();
        let stream = stream.as_pointer();
        let mut base: std__Ios_Fmtflags = {
            operator_bitand_67(
                { std_ios_base::flags_4(LvalueRef::bind((stream).clone())) },
                74 as std__Ios_Fmtflags,
            )
        };
        if ((base as i32) == ((64 as std__Ios_Fmtflags) as i32))
            || ((base as i32) == ((8 as std__Ios_Fmtflags) as i32))
        {
            return {
                std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___::__put_integer ( LvalueRef::bind(this.clone()) , out , LvalueRef ::bind ( (stream ).clone() ) , fill ,   { std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___::__to_unsigned ( value , ) }   , Ptr::<i8 >::from_string_literal(b"" ) , )
            };
        }
        let mut magnitude: u64 = value as u64;
        if value < 0_i64 {
            return {
                std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___::__put_integer ( LvalueRef::bind(this.clone()) , out , LvalueRef ::bind ( (stream ).clone() ) , fill , ( 0_u64 ) . wrapping_sub ( magnitude ) , Ptr::<i8 >::from_string_literal(b"-" ) , )
            };
        }
        return {
            std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___::__put_integer(
                LvalueRef::bind(this.clone()),
                out,
                LvalueRef::bind((stream).clone()),
                fill,
                magnitude,
                if {
                    std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___::__has(
                        LvalueRef::bind((stream).clone()),
                        2048 as std__Ios_Fmtflags,
                    )
                } {
                    Ptr::<i8>::from_string_literal(b"+")
                } else {
                    Ptr::<i8>::from_string_literal(b"")
                },
            )
        };
    }
    fn __to_unsigned(mut value: i64) -> u64 {
        return value as u64;
    }
    fn __widen(
        __return: Ptr<Vec<i8>>,
        kinds: LvalueRef<Const<std_ctype_char_>>,
        mut text: Ptr<i8>,
    ) {
        let kinds = kinds.const_cast();
        let result: Value<Vec<i8>> = Rc::new(RefCell::new(vec![0]));
        let _dtor_result = DestroyGuard::new(&result);
        'loop_: while ((text.read()) as i32) != (('\0' as i8) as i32) {
            'for_body: {
                {
                    let mut __tmp_54 = {
                        { std_ctype_char_::widen_10(LvalueRef::bind((kinds).clone()), text.read()) }
                    };
                    result.with_mut(|__b0| {
                        (*__b0).pop();
                        (*__b0).push(__tmp_54);
                        (*__b0).push(0)
                    })
                };
            }
            text.prefix_inc();
        }
        __return.write((*result.borrow_mut()).take_chars());
        return;
    }
    fn __put_integer(
        this: LvalueRef<Const<Self>>,
        mut out: std_ostreambuf_iterator_char__std_char_traits_char__,
        stream: LvalueRef<std_ios_base>,
        mut fill: i8,
        mut value: u64,
        mut sign: Ptr<i8>,
    ) -> std_ostreambuf_iterator_char__std_char_traits_char__ {
        let this = this.const_cast();
        let stream = stream.as_pointer();
        let mut base: std__Ios_Fmtflags = {
            operator_bitand_67(
                { std_ios_base::flags_4(LvalueRef::bind((stream).clone())) },
                74 as std__Ios_Fmtflags,
            )
        };
        let kinds: Ptr<std_ctype_char_> = ({
            use_facet_58(LvalueRef::bind(
                ({ std_ios_base::_M_getloc(LvalueRef::bind((stream).clone())) }).const_cast(),
            ))
        })
        .const_cast();
        let mut upper: bool = {
            std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___::__has(
                LvalueRef::bind((stream).clone()),
                16384 as std__Ios_Fmtflags,
            )
        };
        let mut radix: u32 = if (base as i32) == ((64 as std__Ios_Fmtflags) as i32) {
            8
        } else {
            if (base as i32) == ((8 as std__Ios_Fmtflags) as i32) {
                16
            } else {
                10
            }
        } as u32;
        object!(prefix, Vec<i8>, |prefix| ({
            std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___::__widen(
                prefix.clone(),
                LvalueRef::bind((kinds).clone()),
                (sign).clone(),
            )
        }));
        let mut has_base: bool = (value != 0_u64)
            && ({
                std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___::__has(
                    LvalueRef::bind((stream).clone()),
                    512 as std__Ios_Fmtflags,
                )
            });
        if (has_base) && (radix == 16_u32) {
            {
                temporary!(__tmp_55: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                {
                    (*prefix.borrow_mut()) = (temporary!(__tmp_55,   { std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___::__widen ( __tmp_55.as_pointer() , LvalueRef ::bind ( (kinds ).clone() ) , if upper { Ptr::<i8 >::from_string_literal(b"0X" ) } else { Ptr::<i8 >::from_string_literal(b"0x" ) } , ) }   ) ).with_mut(|__v: &mut Vec<i8>| __v.take_chars()) ;
                }
            };
        }
        let reversed: Value<Vec<i8>> = Rc::new(RefCell::new(vec![0]));
        let _dtor_reversed = DestroyGuard::new(&reversed);
        let mut __do_while = true;
        'loop_: while __do_while || (value != 0_u64) {
            __do_while = false;
            let mut digit: u32 = ((value).wrapping_rem(radix as u64)) as u32;
            {
                let mut __tmp_56 = {
                    {
                        std_ctype_char_::widen_10(
                            LvalueRef::bind((kinds).clone()),
                            if digit < 10_u32 {
                                (('0' as i8) as u32).wrapping_add(digit)
                            } else {
                                ((if upper { 'A' as i8 } else { 'a' as i8 }) as u32)
                                    .wrapping_add((digit).wrapping_sub(10_u32))
                            } as i8,
                        )
                    }
                };
                reversed.with_mut(|__b0| {
                    (*__b0).pop();
                    (*__b0).push(__tmp_56);
                    (*__b0).push(0)
                })
            };
            value = { (value).wrapping_div(radix as u64) };
        }
        object!(digits, Vec<i8>, |digits| {
            temporary!(__tmp_57: Value<CxxAllocator<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                temporary!(__tmp_57 = Rc::new(RefCell::new(CxxAllocator::zero_init())));
                basic_string_construct_139(
                    digits.clone(),
                    { basic_string_rbegin_140(LvalueRef::bind(reversed.as_pointer())) },
                    { basic_string_rend_141(LvalueRef::bind(reversed.as_pointer())) },
                    LvalueRef::bind(__tmp_57.as_pointer()),
                )
            }
        });
        let marks: Ptr<std_numpunct_char_> = ({
            use_facet_60(LvalueRef::bind(
                ({ std_ios_base::_M_getloc(LvalueRef::bind((stream).clone())) }).const_cast(),
            ))
        })
        .const_cast();
        {
            temporary!(__tmp_59: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_58: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                (*digits.borrow_mut()) = (temporary!(__tmp_58, {
                    temporary!(__tmp_59, {
                        std_numpunct_char_::grouping(
                            LvalueRef::bind((marks).clone()),
                            __tmp_59.as_pointer(),
                        )
                    });
                    __cpp2rust_group_138(
                        __tmp_58.as_pointer(),
                        LvalueRef::bind(digits.as_pointer()),
                        { std_numpunct_char_::thousands_sep(LvalueRef::bind((marks).clone())) },
                        LvalueRef::bind(__tmp_59.as_pointer()),
                    )
                }))
                .with_mut(|__v: &mut Vec<i8>| __v.take_chars());
            }
        };
        if (has_base) && (radix == 8_u32) {
            {
                temporary!(__tmp_60: Value<RandomAccessIterator<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                {
                    let __v: Value<RandomAccessIterator<i8>> =
                        Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                    {
                        temporary!(
                            __tmp_60,
                            Constructor::construct(
                                __tmp_60.as_pointer(),
                                (((Rc::new(RefCell::new(RandomAccessIterator::Vec(
                                    digits.decay()
                                ))))
                                .as_pointer())
                                .bind_lvalue_const(),)
                            )
                        );
                        basic_string_insert_143(
                            __v.as_pointer(),
                            LvalueRef::bind(digits.as_pointer()),
                            ParameterObject::bind(__tmp_60.as_pointer()),
                            {
                                std_ctype_char_::widen_10(
                                    LvalueRef::bind((kinds).clone()),
                                    '0' as i8,
                                )
                            },
                        )
                    };
                }
            };
        }
        return {
            temporary!(__tmp_61: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                temporary!(
                    __tmp_61 = Rc::new(RefCell::new({
                        let mut __s = { (*prefix.borrow()).clone() };
                        __s.append_chars((*digits.borrow()).chars());
                        __s
                    }))
                );
                __cpp2rust_put_142(
                    out,
                    LvalueRef::bind((stream).clone()),
                    fill,
                    LvalueRef::bind(__tmp_61.as_pointer()),
                    { (*prefix.borrow()).len() - 1 },
                )
            }
        };
    }
    fn __put_float_24_double(
        this: LvalueRef<Const<Self>>,
        mut out: std_ostreambuf_iterator_char__std_char_traits_char__,
        stream: LvalueRef<std_ios_base>,
        mut fill: i8,
        mut value: f64,
        mut length: Ptr<i8>,
    ) -> std_ostreambuf_iterator_char__std_char_traits_char__ {
        let this = this.const_cast();
        let stream = stream.as_pointer();
        let mut kind: std__Ios_Fmtflags = {
            operator_bitand_67(
                { std_ios_base::flags_4(LvalueRef::bind((stream).clone())) },
                260 as std__Ios_Fmtflags,
            )
        };
        let mut upper: bool = {
            std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___::__has(
                LvalueRef::bind((stream).clone()),
                16384 as std__Ios_Fmtflags,
            )
        };
        let mut is_hex: bool = (kind as i32) == ((260 as std__Ios_Fmtflags) as i32);
        let format: Value<Vec<i8>> = Rc::new(RefCell::new({
            let mut __bytes = (Ptr::<i8>::from_string_literal(b"%")).to_c_bytes();
            __bytes.push(0);
            __bytes
        }));
        let _dtor_format = DestroyGuard::new(&format);
        if {
            std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___::__has(
                LvalueRef::bind((stream).clone()),
                2048 as std__Ios_Fmtflags,
            )
        } {
            {
                (*format.borrow_mut()).append_chars(&['+' as i8]);
            };
        }
        if {
            std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___::__has(
                LvalueRef::bind((stream).clone()),
                1024 as std__Ios_Fmtflags,
            )
        } {
            {
                (*format.borrow_mut()).append_chars(&['#' as i8]);
            };
        }
        if !(is_hex) {
            {
                let __s = (Ptr::<i8>::from_string_literal(b".*")).to_c_bytes();
                (*format.borrow_mut()).append_chars(&__s);
            };
        }
        {
            let __s = (length).to_c_bytes();
            (*format.borrow_mut()).append_chars(&__s);
        };
        {
            let mut __tmp_62 = {
                if is_hex {
                    if upper { 'A' as i8 } else { 'a' as i8 }
                } else {
                    if (kind as i32) == ((4 as std__Ios_Fmtflags) as i32) {
                        if upper { 'F' as i8 } else { 'f' as i8 }
                    } else {
                        if (kind as i32) == ((256 as std__Ios_Fmtflags) as i32) {
                            if upper { 'E' as i8 } else { 'e' as i8 }
                        } else {
                            if upper { 'G' as i8 } else { 'g' as i8 }
                        }
                    }
                }
            };
            (*format.borrow_mut()).append_chars(&[__tmp_62]);
        };
        let mut precision: i32 =
            ({ std_ios_base::precision_9(LvalueRef::bind((stream).clone())) }) as i32;
        let mut size: i32 = if is_hex {
            {
                let __b = (format.decay()).with_c_bytes(|__fmt| {
                    libcc2rs::format_c(__fmt, &Box::<[VaArg]>::from([(value).into()]))
                });
                if (0_usize) > 0 {
                    let __n = ::std::cmp::min(__b.len(), (0_usize) - 1);
                    (Ptr::<i8>::null()).write_c_bytes(&__b[..__n]);
                    elem!(Ptr::<i8>::null(), __n).write(0);
                }
                __b.len() as i32
            }
        } else {
            {
                let __b = (format.decay()).with_c_bytes(|__fmt| {
                    libcc2rs::format_c(
                        __fmt,
                        &Box::<[VaArg]>::from([(precision).into(), (value).into()]),
                    )
                });
                if (0_usize) > 0 {
                    let __n = ::std::cmp::min(__b.len(), (0_usize) - 1);
                    (Ptr::<i8>::null()).write_c_bytes(&__b[..__n]);
                    elem!(Ptr::<i8>::null(), __n).write(0);
                }
                __b.len() as i32
            }
        };
        object!(text, CxxVector<i8>, |text| {
            temporary!(__tmp_63: Value<CxxAllocator<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                temporary!(__tmp_63 = Rc::new(RefCell::new(CxxAllocator::zero_init())));
                throwing_vector_construct_144(
                    text.clone(),
                    (size as usize).wrapping_add(1_usize),
                    LvalueRef::bind(__tmp_63.as_pointer()),
                )
            }
        });
        if is_hex {
            {
                let mut __tmp_64 = { { (*text.borrow()).data() } };
                let mut __tmp_65 = { (*text.borrow()).size() };
                let __b = (format.decay()).with_c_bytes(|__fmt| {
                    libcc2rs::format_c(__fmt, &Box::<[VaArg]>::from([(value).into()]))
                });
                if (__tmp_65) > 0 {
                    let __n = ::std::cmp::min(__b.len(), (__tmp_65) - 1);
                    (__tmp_64).write_c_bytes(&__b[..__n]);
                    elem!(__tmp_64, __n).write(0);
                }
                __b.len() as i32
            };
        } else {
            {
                let mut __tmp_66 = { { (*text.borrow()).data() } };
                let mut __tmp_67 = { (*text.borrow()).size() };
                let __b = (format.decay()).with_c_bytes(|__fmt| {
                    libcc2rs::format_c(
                        __fmt,
                        &Box::<[VaArg]>::from([(precision).into(), (value).into()]),
                    )
                });
                if (__tmp_67) > 0 {
                    let __n = ::std::cmp::min(__b.len(), (__tmp_67) - 1);
                    (__tmp_66).write_c_bytes(&__b[..__n]);
                    elem!(__tmp_66, __n).write(0);
                }
                __b.len() as i32
            };
        }
        let kinds: Ptr<std_ctype_char_> = ({
            use_facet_58(LvalueRef::bind(
                ({ std_ios_base::_M_getloc(LvalueRef::bind((stream).clone())) }).const_cast(),
            ))
        })
        .const_cast();
        let mut next: usize = 0_usize;
        let mut end: usize = size as usize;
        let result: Value<Vec<i8>> = Rc::new(RefCell::new(vec![0]));
        let _dtor_result = DestroyGuard::new(&result);
        if (((({ (*text.borrow()).element(0_usize) }).read()) as i32) == (('-' as i8) as i32))
            || (((({ (*text.borrow()).element(0_usize) }).read()) as i32) == (('+' as i8) as i32))
        {
            {
                let mut __tmp_68 = {
                    {
                        std_ctype_char_::widen_10(
                            LvalueRef::bind((kinds).clone()),
                            ({ (*text.borrow()).element(next) }).read(),
                        )
                    }
                };
                result.with_mut(|__b0| {
                    (*__b0).pop();
                    (*__b0).push(__tmp_68);
                    (*__b0).push(0)
                })
            };
            next.prefix_inc();
        }
        if (is_hex)
            && ((end).wrapping_sub(next) > 2_usize)
            && (((({ (*text.borrow()).element(next) }).read()) as i32) == (('0' as i8) as i32))
            && ((((({ (*text.borrow()).element((next).wrapping_add(1_usize)) }).read()) as i32)
                == (('x' as i8) as i32))
                || (((({ (*text.borrow()).element((next).wrapping_add(1_usize)) }).read()) as i32)
                    == (('X' as i8) as i32)))
        {
            {
                let mut __tmp_69 = {
                    {
                        std_ctype_char_::widen_10(
                            LvalueRef::bind((kinds).clone()),
                            ({ (*text.borrow()).element(next) }).read(),
                        )
                    }
                };
                result.with_mut(|__b0| {
                    (*__b0).pop();
                    (*__b0).push(__tmp_69);
                    (*__b0).push(0)
                })
            };
            {
                let mut __tmp_70 = {
                    {
                        std_ctype_char_::widen_10(
                            LvalueRef::bind((kinds).clone()),
                            ({ (*text.borrow()).element((next).wrapping_add(1_usize)) }).read(),
                        )
                    }
                };
                result.with_mut(|__b0| {
                    (*__b0).pop();
                    (*__b0).push(__tmp_70);
                    (*__b0).push(0)
                })
            };
            next = { (next).wrapping_add(2_usize) };
        }
        let mut prefix: usize = (*result.borrow()).len() - 1;
        let marks: Ptr<std_numpunct_char_> = ({
            use_facet_60(LvalueRef::bind(
                ({ std_ios_base::_M_getloc(LvalueRef::bind((stream).clone())) }).const_cast(),
            ))
        })
        .const_cast();
        let digits: Value<Vec<i8>> = Rc::new(RefCell::new(vec![0]));
        let _dtor_digits = DestroyGuard::new(&digits);
        'loop_: while (next < end)
            && (((({ (*text.borrow()).element(next) }).read()) as i32) >= (('0' as i8) as i32))
            && (((({ (*text.borrow()).element(next) }).read()) as i32) <= (('9' as i8) as i32))
        {
            {
                let mut __tmp_71 = {
                    {
                        std_ctype_char_::widen_10(
                            LvalueRef::bind((kinds).clone()),
                            ({ (*text.borrow()).element(next) }).read(),
                        )
                    }
                };
                digits.with_mut(|__b0| {
                    (*__b0).pop();
                    (*__b0).push(__tmp_71);
                    (*__b0).push(0)
                })
            };
            next.prefix_inc();
        }
        {
            temporary!(__tmp_73: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                let mut __tmp_72 = {
                    if is_hex {
                        (*digits.borrow()).clone()
                    } else {
                        {
                            let __v: Value<Vec<i8>> =
                                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                            {
                                temporary!(__tmp_73, {
                                    std_numpunct_char_::grouping(
                                        LvalueRef::bind((marks).clone()),
                                        __tmp_73.as_pointer(),
                                    )
                                });
                                __cpp2rust_group_138(
                                    __v.as_pointer(),
                                    LvalueRef::bind(digits.as_pointer()),
                                    {
                                        std_numpunct_char_::thousands_sep(LvalueRef::bind(
                                            (marks).clone(),
                                        ))
                                    },
                                    LvalueRef::bind(__tmp_73.as_pointer()),
                                )
                            };
                            Rc::try_unwrap(__v).ok().unwrap().into_inner()
                        }
                    }
                };
                (*result.borrow_mut()).append_chars((__tmp_72).chars());
            }
        };
        if (next < end)
            && (!((*digits.borrow()).len() <= 1))
            && (((({ (*text.borrow()).element(next) }).read()) as i32) != (('e' as i8) as i32))
            && (((({ (*text.borrow()).element(next) }).read()) as i32) != (('E' as i8) as i32))
            && (((({ (*text.borrow()).element(next) }).read()) as i32) != (('p' as i8) as i32))
            && (((({ (*text.borrow()).element(next) }).read()) as i32) != (('P' as i8) as i32))
        {
            {
                let mut __tmp_74 =
                    { { std_numpunct_char_::decimal_point(LvalueRef::bind((marks).clone())) } };
                result.with_mut(|__b0| {
                    (*__b0).pop();
                    (*__b0).push(__tmp_74);
                    (*__b0).push(0)
                })
            };
            next.prefix_inc();
        }
        'loop_: while next < end {
            'for_body: {
                {
                    let mut __tmp_75 = {
                        {
                            std_ctype_char_::widen_10(
                                LvalueRef::bind((kinds).clone()),
                                ({ (*text.borrow()).element(next) }).read(),
                            )
                        }
                    };
                    result.with_mut(|__b0| {
                        (*__b0).pop();
                        (*__b0).push(__tmp_75);
                        (*__b0).push(0)
                    })
                };
            }
            next.prefix_inc();
        }
        return {
            __cpp2rust_put_142(
                out,
                LvalueRef::bind((stream).clone()),
                fill,
                LvalueRef::bind(result.as_pointer()),
                prefix,
            )
        };
    }
    fn __put_float_24_long_double(
        this: LvalueRef<Const<Self>>,
        mut out: std_ostreambuf_iterator_char__std_char_traits_char__,
        stream: LvalueRef<std_ios_base>,
        mut fill: i8,
        mut value: f64,
        mut length: Ptr<i8>,
    ) -> std_ostreambuf_iterator_char__std_char_traits_char__ {
        let this = this.const_cast();
        let stream = stream.as_pointer();
        let mut kind: std__Ios_Fmtflags = {
            operator_bitand_67(
                { std_ios_base::flags_4(LvalueRef::bind((stream).clone())) },
                260 as std__Ios_Fmtflags,
            )
        };
        let mut upper: bool = {
            std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___::__has(
                LvalueRef::bind((stream).clone()),
                16384 as std__Ios_Fmtflags,
            )
        };
        let mut is_hex: bool = (kind as i32) == ((260 as std__Ios_Fmtflags) as i32);
        let format: Value<Vec<i8>> = Rc::new(RefCell::new({
            let mut __bytes = (Ptr::<i8>::from_string_literal(b"%")).to_c_bytes();
            __bytes.push(0);
            __bytes
        }));
        let _dtor_format = DestroyGuard::new(&format);
        if {
            std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___::__has(
                LvalueRef::bind((stream).clone()),
                2048 as std__Ios_Fmtflags,
            )
        } {
            {
                (*format.borrow_mut()).append_chars(&['+' as i8]);
            };
        }
        if {
            std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___::__has(
                LvalueRef::bind((stream).clone()),
                1024 as std__Ios_Fmtflags,
            )
        } {
            {
                (*format.borrow_mut()).append_chars(&['#' as i8]);
            };
        }
        if !(is_hex) {
            {
                let __s = (Ptr::<i8>::from_string_literal(b".*")).to_c_bytes();
                (*format.borrow_mut()).append_chars(&__s);
            };
        }
        {
            let __s = (length).to_c_bytes();
            (*format.borrow_mut()).append_chars(&__s);
        };
        {
            let mut __tmp_76 = {
                if is_hex {
                    if upper { 'A' as i8 } else { 'a' as i8 }
                } else {
                    if (kind as i32) == ((4 as std__Ios_Fmtflags) as i32) {
                        if upper { 'F' as i8 } else { 'f' as i8 }
                    } else {
                        if (kind as i32) == ((256 as std__Ios_Fmtflags) as i32) {
                            if upper { 'E' as i8 } else { 'e' as i8 }
                        } else {
                            if upper { 'G' as i8 } else { 'g' as i8 }
                        }
                    }
                }
            };
            (*format.borrow_mut()).append_chars(&[__tmp_76]);
        };
        let mut precision: i32 =
            ({ std_ios_base::precision_9(LvalueRef::bind((stream).clone())) }) as i32;
        let mut size: i32 = if is_hex {
            {
                let __b = (format.decay()).with_c_bytes(|__fmt| {
                    libcc2rs::format_c(__fmt, &Box::<[VaArg]>::from([(value).into()]))
                });
                if (0_usize) > 0 {
                    let __n = ::std::cmp::min(__b.len(), (0_usize) - 1);
                    (Ptr::<i8>::null()).write_c_bytes(&__b[..__n]);
                    elem!(Ptr::<i8>::null(), __n).write(0);
                }
                __b.len() as i32
            }
        } else {
            {
                let __b = (format.decay()).with_c_bytes(|__fmt| {
                    libcc2rs::format_c(
                        __fmt,
                        &Box::<[VaArg]>::from([(precision).into(), (value).into()]),
                    )
                });
                if (0_usize) > 0 {
                    let __n = ::std::cmp::min(__b.len(), (0_usize) - 1);
                    (Ptr::<i8>::null()).write_c_bytes(&__b[..__n]);
                    elem!(Ptr::<i8>::null(), __n).write(0);
                }
                __b.len() as i32
            }
        };
        object!(text, CxxVector<i8>, |text| {
            temporary!(__tmp_77: Value<CxxAllocator<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                temporary!(__tmp_77 = Rc::new(RefCell::new(CxxAllocator::zero_init())));
                throwing_vector_construct_144(
                    text.clone(),
                    (size as usize).wrapping_add(1_usize),
                    LvalueRef::bind(__tmp_77.as_pointer()),
                )
            }
        });
        if is_hex {
            {
                let mut __tmp_78 = { { (*text.borrow()).data() } };
                let mut __tmp_79 = { (*text.borrow()).size() };
                let __b = (format.decay()).with_c_bytes(|__fmt| {
                    libcc2rs::format_c(__fmt, &Box::<[VaArg]>::from([(value).into()]))
                });
                if (__tmp_79) > 0 {
                    let __n = ::std::cmp::min(__b.len(), (__tmp_79) - 1);
                    (__tmp_78).write_c_bytes(&__b[..__n]);
                    elem!(__tmp_78, __n).write(0);
                }
                __b.len() as i32
            };
        } else {
            {
                let mut __tmp_80 = { { (*text.borrow()).data() } };
                let mut __tmp_81 = { (*text.borrow()).size() };
                let __b = (format.decay()).with_c_bytes(|__fmt| {
                    libcc2rs::format_c(
                        __fmt,
                        &Box::<[VaArg]>::from([(precision).into(), (value).into()]),
                    )
                });
                if (__tmp_81) > 0 {
                    let __n = ::std::cmp::min(__b.len(), (__tmp_81) - 1);
                    (__tmp_80).write_c_bytes(&__b[..__n]);
                    elem!(__tmp_80, __n).write(0);
                }
                __b.len() as i32
            };
        }
        let kinds: Ptr<std_ctype_char_> = ({
            use_facet_58(LvalueRef::bind(
                ({ std_ios_base::_M_getloc(LvalueRef::bind((stream).clone())) }).const_cast(),
            ))
        })
        .const_cast();
        let mut next: usize = 0_usize;
        let mut end: usize = size as usize;
        let result: Value<Vec<i8>> = Rc::new(RefCell::new(vec![0]));
        let _dtor_result = DestroyGuard::new(&result);
        if (((({ (*text.borrow()).element(0_usize) }).read()) as i32) == (('-' as i8) as i32))
            || (((({ (*text.borrow()).element(0_usize) }).read()) as i32) == (('+' as i8) as i32))
        {
            {
                let mut __tmp_82 = {
                    {
                        std_ctype_char_::widen_10(
                            LvalueRef::bind((kinds).clone()),
                            ({ (*text.borrow()).element(next) }).read(),
                        )
                    }
                };
                result.with_mut(|__b0| {
                    (*__b0).pop();
                    (*__b0).push(__tmp_82);
                    (*__b0).push(0)
                })
            };
            next.prefix_inc();
        }
        if (is_hex)
            && ((end).wrapping_sub(next) > 2_usize)
            && (((({ (*text.borrow()).element(next) }).read()) as i32) == (('0' as i8) as i32))
            && ((((({ (*text.borrow()).element((next).wrapping_add(1_usize)) }).read()) as i32)
                == (('x' as i8) as i32))
                || (((({ (*text.borrow()).element((next).wrapping_add(1_usize)) }).read()) as i32)
                    == (('X' as i8) as i32)))
        {
            {
                let mut __tmp_83 = {
                    {
                        std_ctype_char_::widen_10(
                            LvalueRef::bind((kinds).clone()),
                            ({ (*text.borrow()).element(next) }).read(),
                        )
                    }
                };
                result.with_mut(|__b0| {
                    (*__b0).pop();
                    (*__b0).push(__tmp_83);
                    (*__b0).push(0)
                })
            };
            {
                let mut __tmp_84 = {
                    {
                        std_ctype_char_::widen_10(
                            LvalueRef::bind((kinds).clone()),
                            ({ (*text.borrow()).element((next).wrapping_add(1_usize)) }).read(),
                        )
                    }
                };
                result.with_mut(|__b0| {
                    (*__b0).pop();
                    (*__b0).push(__tmp_84);
                    (*__b0).push(0)
                })
            };
            next = { (next).wrapping_add(2_usize) };
        }
        let mut prefix: usize = (*result.borrow()).len() - 1;
        let marks: Ptr<std_numpunct_char_> = ({
            use_facet_60(LvalueRef::bind(
                ({ std_ios_base::_M_getloc(LvalueRef::bind((stream).clone())) }).const_cast(),
            ))
        })
        .const_cast();
        let digits: Value<Vec<i8>> = Rc::new(RefCell::new(vec![0]));
        let _dtor_digits = DestroyGuard::new(&digits);
        'loop_: while (next < end)
            && (((({ (*text.borrow()).element(next) }).read()) as i32) >= (('0' as i8) as i32))
            && (((({ (*text.borrow()).element(next) }).read()) as i32) <= (('9' as i8) as i32))
        {
            {
                let mut __tmp_85 = {
                    {
                        std_ctype_char_::widen_10(
                            LvalueRef::bind((kinds).clone()),
                            ({ (*text.borrow()).element(next) }).read(),
                        )
                    }
                };
                digits.with_mut(|__b0| {
                    (*__b0).pop();
                    (*__b0).push(__tmp_85);
                    (*__b0).push(0)
                })
            };
            next.prefix_inc();
        }
        {
            temporary!(__tmp_87: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                let mut __tmp_86 = {
                    if is_hex {
                        (*digits.borrow()).clone()
                    } else {
                        {
                            let __v: Value<Vec<i8>> =
                                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                            {
                                temporary!(__tmp_87, {
                                    std_numpunct_char_::grouping(
                                        LvalueRef::bind((marks).clone()),
                                        __tmp_87.as_pointer(),
                                    )
                                });
                                __cpp2rust_group_138(
                                    __v.as_pointer(),
                                    LvalueRef::bind(digits.as_pointer()),
                                    {
                                        std_numpunct_char_::thousands_sep(LvalueRef::bind(
                                            (marks).clone(),
                                        ))
                                    },
                                    LvalueRef::bind(__tmp_87.as_pointer()),
                                )
                            };
                            Rc::try_unwrap(__v).ok().unwrap().into_inner()
                        }
                    }
                };
                (*result.borrow_mut()).append_chars((__tmp_86).chars());
            }
        };
        if (next < end)
            && (!((*digits.borrow()).len() <= 1))
            && (((({ (*text.borrow()).element(next) }).read()) as i32) != (('e' as i8) as i32))
            && (((({ (*text.borrow()).element(next) }).read()) as i32) != (('E' as i8) as i32))
            && (((({ (*text.borrow()).element(next) }).read()) as i32) != (('p' as i8) as i32))
            && (((({ (*text.borrow()).element(next) }).read()) as i32) != (('P' as i8) as i32))
        {
            {
                let mut __tmp_88 =
                    { { std_numpunct_char_::decimal_point(LvalueRef::bind((marks).clone())) } };
                result.with_mut(|__b0| {
                    (*__b0).pop();
                    (*__b0).push(__tmp_88);
                    (*__b0).push(0)
                })
            };
            next.prefix_inc();
        }
        'loop_: while next < end {
            'for_body: {
                {
                    let mut __tmp_89 = {
                        {
                            std_ctype_char_::widen_10(
                                LvalueRef::bind((kinds).clone()),
                                ({ (*text.borrow()).element(next) }).read(),
                            )
                        }
                    };
                    result.with_mut(|__b0| {
                        (*__b0).pop();
                        (*__b0).push(__tmp_89);
                        (*__b0).push(0)
                    })
                };
            }
            next.prefix_inc();
        }
        return {
            __cpp2rust_put_142(
                out,
                LvalueRef::bind((stream).clone()),
                fill,
                LvalueRef::bind(result.as_pointer()),
                prefix,
            )
        };
    }
}
impl Destructible for std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___ {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        field!(field!(this, __base), __vptr).write(VPtr::new(
            &std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___::__VTABLE_0,
        ));
        field!(this, __vptr).write(VPtr::new(
            &std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___::__VTABLE_1,
        ));
        Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
    }
    fn delete_object(this: Ptr<Self>) {
        Self::delete_virtual(this)
    }
}
thread_local!(
    static table_133: Value<std___cpp2rust_ctype_table> = libcc2rs::take_static_value();
);
static table_133_guard: libcc2rs::StaticGuard = libcc2rs::StaticGuard::new();
#[derive(TypeTraits, CppRecord)]
#[byte_size(88)]
pub struct std_basic_ios_char__std_char_traits_char__ {
    #[offset(0)]
    #[byte_size(64)]
    pub __base: std_ios_base,
    #[offset(64)]
    #[byte_size(8)]
    buffer_: Ptr<std_basic_streambuf_char__std_char_traits_char__>,
    #[offset(72)]
    #[byte_size(8)]
    tie_: Ptr<std_basic_ostream_char__std_char_traits_char__>,
    #[offset(80)]
    fill_: i8,
    #[offset(81)]
    has_fill_: bool,
}
impl std_basic_ios_char__std_char_traits_char__ {
    const __VTABLE_0: std_ios_base_VTable = std_ios_base_VTable {
        __type: TypeInfo::of::<std_basic_ios_char__std_char_traits_char__>(
            c"St9basic_iosIcSt11char_traitsIcEE",
        ),
        __cast: |__this, __type| {
            let __p = (__this).derived_ptr::<std_basic_ios_char__std_char_traits_char__>(
                offset_of_field!(std_basic_ios_char__std_char_traits_char__, __base),
            );
            if __type == ::std::any::TypeId::of::<()>() {
                return Some(Box::new(__p.to_any().clone()));
            }
            if __type == ::std::any::TypeId::of::<std_basic_ios_char__std_char_traits_char__>() {
                return Some(Box::new(__p.clone()));
            }
            None
        },
        __delete: |__this| {
            let __p = (__this).derived_ptr::<std_basic_ios_char__std_char_traits_char__>(
                offset_of_field!(std_basic_ios_char__std_char_traits_char__, __base),
            );
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
            __p.delete();
        },
        __destroy: |__this| {
            let __p = (__this).derived_ptr::<std_basic_ios_char__std_char_traits_char__>(
                offset_of_field!(std_basic_ios_char__std_char_traits_char__, __base),
            );
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
    };
}
impl std_basic_ios_char__std_char_traits_char__ {
    fn delete_virtual(__p: Ptr<std_basic_ios_char__std_char_traits_char__>) {
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl std_basic_ios_char__std_char_traits_char__ {
    fn destroy_virtual(this: LvalueRef<std_basic_ios_char__std_char_traits_char__>) {
        let __p = this.as_pointer();
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl std_basic_ios_char__std_char_traits_char__ {
    pub fn to_bool(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.const_cast();
        return !({
            std_basic_ios_char__std_char_traits_char__::fail(LvalueRef::bind(this.clone()))
        });
    }
    pub fn operator_not(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.const_cast();
        return { std_basic_ios_char__std_char_traits_char__::fail(LvalueRef::bind(this.clone())) };
    }
    pub fn clear(this: LvalueRef<Self>, mut state: std__Ios_Iostate) {
        let this = this.as_pointer();
        let __rhs = if !((field!(this, buffer_).cloned()).is_null()) {
            state
        } else {
            { operator_bitor_75(state, 1 as std__Ios_Iostate) }
        };
        field!(field!(this, __base), state_).write(__rhs);
        if (({
            operator_bitand_74(
                field!(field!(this, __base), exceptions_).read(),
                field!(field!(this, __base), state_).read(),
            )
        }) as i32)
            != ((0 as std__Ios_Iostate) as i32)
        {
            {
                temporary!(__tmp_90: Value<std_error_code > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                ::libcc2rs::throw(
                    {
                        let __p =
                            Ptr::alloc(<std_ios_base_failure as ZeroInitialization>::zero_init());
                        std_ios_base_failure::constructor_2(
                            __p.clone(),
                            Ptr::<i8>::from_string_literal(b"basic_ios::clear"),
                            LvalueRef::bind(temporary!(
                                __tmp_90 = Rc::new(RefCell::new({
                                    make_error_code_62(std_io_errc_stream)
                                }))
                            )),
                        );
                        __p
                    },
                    "failure",
                    [
                        ("NSt8ios_base7failureE", |__p| Box::new(__p)),
                        ("St12system_error", |__p| {
                            Box::new((__p).map_non_null(|__p| field_ptr!(__p, __base)))
                        }),
                        ("St13runtime_error", |__p| {
                            Box::new(
                                (__p).map_non_null(|__p| {
                                    field_ptr!(field_ptr!(__p, __base), __base)
                                }),
                            )
                        }),
                        ("St9exception", |__p| {
                            Box::new((__p).map_non_null(|__p| {
                                field_ptr!(field_ptr!(field_ptr!(__p, __base), __base), __base)
                            }))
                        }),
                    ],
                )
            };
        }
    }
    pub fn setstate(this: LvalueRef<Self>, mut state: std__Ios_Iostate) {
        let this = this.as_pointer();
        {
            std_basic_ios_char__std_char_traits_char__::clear(LvalueRef::bind(this.clone()), {
                operator_bitor_75(field!(field!(this, __base), state_).read(), state)
            })
        };
    }
    pub fn good(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.const_cast();
        return (field!(field!(this, __base), state_).read() as i32)
            == ((0 as std__Ios_Iostate) as i32);
    }
    pub fn fail(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.const_cast();
        return (({
            operator_bitand_74(field!(field!(this, __base), state_).read(), {
                operator_bitor_75(1 as std__Ios_Iostate, 4 as std__Ios_Iostate)
            })
        }) as i32)
            != ((0 as std__Ios_Iostate) as i32);
    }
    pub fn bad(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.const_cast();
        return (({
            operator_bitand_74(
                field!(field!(this, __base), state_).read(),
                1 as std__Ios_Iostate,
            )
        }) as i32)
            != ((0 as std__Ios_Iostate) as i32);
    }
    pub fn tie_14(
        this: LvalueRef<Const<Self>>,
    ) -> Ptr<std_basic_ostream_char__std_char_traits_char__> {
        let this = this.const_cast();
        return field!(this, tie_).cloned();
    }
    pub fn tie_15(
        this: LvalueRef<Self>,
        mut stream: Ptr<std_basic_ostream_char__std_char_traits_char__>,
    ) -> Ptr<std_basic_ostream_char__std_char_traits_char__> {
        let this = this.as_pointer();
        let mut old: Ptr<std_basic_ostream_char__std_char_traits_char__> =
            field!(this, tie_).cloned();
        field!(this, tie_).write((stream).clone());
        return old;
    }
    pub fn rdbuf_16(
        this: LvalueRef<Const<Self>>,
    ) -> Ptr<std_basic_streambuf_char__std_char_traits_char__> {
        let this = this.const_cast();
        return field!(this, buffer_).cloned();
    }
    pub fn fill_19(this: LvalueRef<Const<Self>>) -> i8 {
        let this = this.const_cast();
        return if field!(this, has_fill_).read() {
            field!(this, fill_).read()
        } else {
            {
                std_basic_ios_char__std_char_traits_char__::widen(
                    LvalueRef::bind(this.clone()),
                    ' ' as i8,
                )
            }
        };
    }
    pub fn fill_20(this: LvalueRef<Self>, mut c: i8) -> i8 {
        let this = this.as_pointer();
        let mut old: i8 =
            { std_basic_ios_char__std_char_traits_char__::fill_19(LvalueRef::bind(this.clone())) };
        field!(this, fill_).write(c);
        field!(this, has_fill_).write(true);
        return old;
    }
    pub fn widen(this: LvalueRef<Const<Self>>, mut c: i8) -> i8 {
        let this = this.const_cast();
        return {
            std_ctype_char_::widen_10(
                LvalueRef::bind(
                    ({
                        use_facet_58(LvalueRef::bind(field_ptr!(
                            field_ptr!(this, __base),
                            locale_
                        )))
                    })
                    .const_cast(),
                ),
                c,
            )
        };
    }
    pub fn __set_bad(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        operator_bitor_assign_76(
            LvalueRef::bind(field_ptr!(field_ptr!(this, __base), state_)),
            1 as std__Ios_Iostate,
        );
        if (({
            operator_bitand_74(
                field!(field!(this, __base), exceptions_).read(),
                1 as std__Ios_Iostate,
            )
        }) as i32)
            != ((0 as std__Ios_Iostate) as i32)
        {
            ::libcc2rs::rethrow();
        }
    }
    pub fn __set_state(this: LvalueRef<Self>, mut state: std__Ios_Iostate) {
        let this = this.as_pointer();
        operator_bitor_assign_76(
            LvalueRef::bind(field_ptr!(field_ptr!(this, __base), state_)),
            state,
        );
    }
    fn constructor_2(this: Ptr<Self>) {
        std_ios_base::constructor_2(field_ptr!(this, __base));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
        field!(field!(this, __base), __vptr).write(VPtr::new(
            &std_basic_ios_char__std_char_traits_char__::__VTABLE_0,
        ));
        field!(this, buffer_)
            .write(Ptr::<std_basic_streambuf_char__std_char_traits_char__>::null());
        field!(this, tie_).write(Ptr::<std_basic_ostream_char__std_char_traits_char__>::null());
        field!(this, fill_).write(0_i8);
        field!(this, has_fill_).write(false);
    }
    fn init(
        this: LvalueRef<Self>,
        mut buffer: Ptr<std_basic_streambuf_char__std_char_traits_char__>,
    ) {
        let this = this.as_pointer();
        let __rhs = { operator_bitor_68(4096 as std__Ios_Fmtflags, 2 as std__Ios_Fmtflags) };
        field!(field!(this, __base), flags_).write(__rhs);
        field!(field!(this, __base), precision_).write(6_isize);
        field!(field!(this, __base), width_).write(0_isize);
        field!(field!(this, __base), exceptions_).write(0 as std__Ios_Iostate);
        field!(this, tie_).write(Ptr::<std_basic_ostream_char__std_char_traits_char__>::null());
        field!(this, has_fill_).write(false);
        field!(this, buffer_).write((buffer).clone());
        field!(field!(this, __base), state_).write(if !((buffer).is_null()) {
            goodbit_100.with(|rc| *rc.borrow())
        } else {
            badbit_97.with(|rc| *rc.borrow())
        });
    }
    fn swap(this: LvalueRef<Self>, other: LvalueRef<std_basic_ios_char__std_char_traits_char__>) {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.as_pointer();
        let other = other.as_pointer();
        {
            std_ios_base::__swap_format(
                LvalueRef::bind(field_ptr!(this, __base)),
                LvalueRef::bind(field_ptr!(other, __base)),
            )
        };
        swap(
            (field_ptr!(this, tie_)).bind_lvalue(),
            (field_ptr!(other, tie_)).bind_lvalue(),
        );
        swap(
            (field_ptr!(this, fill_)).bind_lvalue(),
            (field_ptr!(other, fill_)).bind_lvalue(),
        );
        swap(
            (field_ptr!(this, has_fill_)).bind_lvalue(),
            (field_ptr!(other, has_fill_)).bind_lvalue(),
        );
    }
}
impl Destructible for std_basic_ios_char__std_char_traits_char__ {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        field!(field!(this, __base), __vptr).write(VPtr::new(
            &std_basic_ios_char__std_char_traits_char__::__VTABLE_0,
        ));
        Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
    }
    fn delete_object(this: Ptr<Self>) {
        Self::delete_virtual(this)
    }
}
#[derive(TypeTraits, CppRecord)]
#[byte_size(16)]
pub struct std_basic_ostream_char__sentry {
    #[offset(0)]
    #[byte_size(8)]
    stream_: Ptr<std_basic_ostream_char__std_char_traits_char__>,
    #[offset(8)]
    ok_: bool,
}
impl std_basic_ostream_char__sentry {
    pub fn constructor_1(
        this: Ptr<Self>,
        stream: LvalueRef<std_basic_ostream_char__std_char_traits_char__>,
    ) {
        let stream = stream.as_pointer();
        field!(this, stream_).write((stream).clone());
        field!(this, ok_).write(false);
        if (!(({
            std_basic_ios_char__std_char_traits_char__::tie_14(LvalueRef::bind(
                field!(stream, __vbase_ptr).cloned(),
            ))
        })
        .is_null()))
            && ({
                std_basic_ios_char__std_char_traits_char__::good(LvalueRef::bind(
                    field!(stream, __vbase_ptr).cloned(),
                ))
            })
        {
            {
                std_basic_ostream_char__std_char_traits_char__::flush(LvalueRef::bind({
                    std_basic_ios_char__std_char_traits_char__::tie_14(LvalueRef::bind(
                        field!(stream, __vbase_ptr).cloned(),
                    ))
                }))
            };
        }
        if {
            std_basic_ios_char__std_char_traits_char__::good(LvalueRef::bind(
                field!(stream, __vbase_ptr).cloned(),
            ))
        } {
            field!(this, ok_).write(true);
        } else if {
            std_basic_ios_char__std_char_traits_char__::bad(LvalueRef::bind(
                field!(stream, __vbase_ptr).cloned(),
            ))
        } {
            {
                std_basic_ios_char__std_char_traits_char__::setstate(
                    LvalueRef::bind(field!(stream, __vbase_ptr).cloned()),
                    4 as std__Ios_Iostate,
                )
            };
        }
    }
    pub fn to_bool(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.const_cast();
        return field!(this, ok_).read();
    }
}
impl Destructible for std_basic_ostream_char__sentry {
    fn destroy(this: LvalueRef<Self>) {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.as_pointer();
        if ((({
            operator_bitand_67(
                {
                    std_ios_base::flags_4(LvalueRef::bind(field_ptr!(
                        field!(field!(this, stream_).cloned(), __vbase_ptr).cloned(),
                        __base
                    )))
                },
                8192 as std__Ios_Fmtflags,
            )
        }) as i32)
            != (((0) as std__Ios_Fmtflags) as i32))
            && (!(libcc2rs::uncaught_exceptions() > 0))
            && ({
                std_basic_ios_char__std_char_traits_char__::good(LvalueRef::bind(
                    field!(field!(this, stream_).cloned(), __vbase_ptr).cloned(),
                ))
            })
            && (!(({
                std_basic_ios_char__std_char_traits_char__::rdbuf_16(LvalueRef::bind(
                    field!(field!(this, stream_).cloned(), __vbase_ptr).cloned(),
                ))
            })
            .is_null()))
            && (({
                std_basic_streambuf_char__std_char_traits_char__::pubsync(LvalueRef::bind({
                    std_basic_ios_char__std_char_traits_char__::rdbuf_16(LvalueRef::bind(
                        field!(field!(this, stream_).cloned(), __vbase_ptr).cloned(),
                    ))
                }))
            }) == -1_i32)
        {
            {
                std_basic_ios_char__std_char_traits_char__::__set_state(
                    LvalueRef::bind(field!(field!(this, stream_).cloned(), __vbase_ptr).cloned()),
                    1 as std__Ios_Iostate,
                )
            };
        }
    }
}
#[derive(TypeTraits, CppRecord)]
#[byte_size(96)]
pub struct std_basic_ostream_char__std_char_traits_char__ {
    #[offset(0)]
    #[byte_size(8)]
    pub __vbase_ptr: Ptr<std_basic_ios_char__std_char_traits_char__>,
    #[offset(8)]
    #[byte_size(88)]
    pub __vbase: VirtualBase<std_basic_ios_char__std_char_traits_char__>,
}
impl std_basic_ostream_char__std_char_traits_char__ {
    const __VTABLE_0: std_ios_base_VTable = std_ios_base_VTable {
        __type: TypeInfo::of::<std_basic_ostream_char__std_char_traits_char__>(c"So"),
        __cast: |__this, __type| {
            let __p = VirtualBase::<std_basic_ios_char__std_char_traits_char__>::owner::<
                std_basic_ostream_char__std_char_traits_char__,
            >(
                &(__this).derived_ptr::<std_basic_ios_char__std_char_traits_char__>(
                    offset_of_field!(std_basic_ios_char__std_char_traits_char__, __base),
                ),
            );
            if __type == ::std::any::TypeId::of::<()>() {
                return Some(Box::new(__p.to_any().clone()));
            }
            if __type == ::std::any::TypeId::of::<std_basic_ostream_char__std_char_traits_char__>()
            {
                return Some(Box::new(__p.clone()));
            }
            if __type == ::std::any::TypeId::of::<std_basic_ios_char__std_char_traits_char__>() {
                return Some(Box::new(
                    (__p)
                        .map_non_null(|__p| __p.with(|__s| __s.__vbase_ptr.clone()))
                        .clone(),
                ));
            }
            None
        },
        __delete: |__this| {
            let __p = VirtualBase::<std_basic_ios_char__std_char_traits_char__>::owner::<
                std_basic_ostream_char__std_char_traits_char__,
            >(
                &(__this).derived_ptr::<std_basic_ios_char__std_char_traits_char__>(
                    offset_of_field!(std_basic_ios_char__std_char_traits_char__, __base),
                ),
            );
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
            __p.delete();
        },
        __destroy: |__this| {
            let __p = VirtualBase::<std_basic_ios_char__std_char_traits_char__>::owner::<
                std_basic_ostream_char__std_char_traits_char__,
            >(
                &(__this).derived_ptr::<std_basic_ios_char__std_char_traits_char__>(
                    offset_of_field!(std_basic_ios_char__std_char_traits_char__, __base),
                ),
            );
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
    };
}
impl std_basic_ostream_char__std_char_traits_char__ {
    fn delete_virtual(__p: Ptr<std_basic_ostream_char__std_char_traits_char__>) {
        let __p =
            (__p).map_non_null(|__p| field_ptr!(__p.with(|__s| __s.__vbase_ptr.clone()), __base));
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl std_basic_ostream_char__std_char_traits_char__ {
    fn destroy_virtual(this: LvalueRef<std_basic_ostream_char__std_char_traits_char__>) {
        let __p = this.as_pointer();
        let __p =
            (__p).map_non_null(|__p| field_ptr!(__p.with(|__s| __s.__vbase_ptr.clone()), __base));
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl std_basic_ostream_char__std_char_traits_char__ {
    pub fn constructor_1(
        this: Ptr<Self>,
        mut buffer: Ptr<std_basic_streambuf_char__std_char_traits_char__>,
    ) {
        Self::constructor_1_base(this, true, buffer)
    }
    pub fn constructor_1_base(
        this: Ptr<Self>,
        __complete: bool,
        mut buffer: Ptr<std_basic_streambuf_char__std_char_traits_char__>,
    ) {
        field!(this, __vbase_ptr).write(VirtualBase::init(
            field_ptr!(this, __vbase),
            __complete,
            this.clone().with(|__s| __s.__vbase_ptr.clone()),
        ));
        if __complete {
            std_basic_ios_char__std_char_traits_char__::constructor_2(
                this.clone().with(|__s| __s.__vbase_ptr.clone()),
            );
        }
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __vbase)));
            }
        });
        VirtualBase::set_owner(
            this.clone().with(|__s| __s.__vbase_ptr.clone()),
            this.clone(),
        );
        field!(
            field!(this.with(|__s| __s.__vbase_ptr.clone()), __base),
            __vptr
        )
        .write(VPtr::new(
            &std_basic_ostream_char__std_char_traits_char__::__VTABLE_0,
        ));
        {
            std_basic_ios_char__std_char_traits_char__::init(
                LvalueRef::bind(field!(this, __vbase_ptr).cloned()),
                (buffer).clone(),
            )
        };
    }
    pub fn operator_shl_5(
        this: LvalueRef<Self>,
        mut manipulator: FnPtr<fn(LvalueRef<std_ios_base>) -> LvalueRef<std_ios_base>>,
    ) -> LvalueRef<std_basic_ostream_char__std_char_traits_char__> {
        let this = this.as_pointer();
        {
            manipulator.call(LvalueRef::bind(field_ptr!(
                field!(this, __vbase_ptr).cloned(),
                __base
            )))
        };
        return LvalueRef::bind((this).clone());
    }
    pub fn operator_shl_10(
        this: LvalueRef<Self>,
        mut value: u32,
    ) -> LvalueRef<std_basic_ostream_char__std_char_traits_char__> {
        let this = this.as_pointer();
        return LvalueRef::bind(
            ({
                std_basic_ostream_char__std_char_traits_char__::__insert_37_unsigned_long(
                    LvalueRef::bind(this.clone()),
                    value as u64,
                )
            })
            .as_pointer(),
        );
    }
    pub fn operator_shl_11(
        this: LvalueRef<Self>,
        mut value: i64,
    ) -> LvalueRef<std_basic_ostream_char__std_char_traits_char__> {
        let this = this.as_pointer();
        return LvalueRef::bind(
            ({
                std_basic_ostream_char__std_char_traits_char__::__insert_37_long(
                    LvalueRef::bind(this.clone()),
                    value,
                )
            })
            .as_pointer(),
        );
    }
    pub fn operator_shl_12(
        this: LvalueRef<Self>,
        mut value: u64,
    ) -> LvalueRef<std_basic_ostream_char__std_char_traits_char__> {
        let this = this.as_pointer();
        return LvalueRef::bind(
            ({
                std_basic_ostream_char__std_char_traits_char__::__insert_37_unsigned_long(
                    LvalueRef::bind(this.clone()),
                    value,
                )
            })
            .as_pointer(),
        );
    }
    pub fn flush(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std_basic_ostream_char__std_char_traits_char__> {
        let this = this.as_pointer();
        if !(({
            std_basic_ios_char__std_char_traits_char__::rdbuf_16(LvalueRef::bind(
                field!(this, __vbase_ptr).cloned(),
            ))
        })
        .is_null())
        {
            object!(
                ok,
                std_basic_ostream_char__sentry::constructor_1(LvalueRef::bind((this).clone()))
            );
            if { std_basic_ostream_char__sentry::to_bool(LvalueRef::bind(ok.as_pointer())) } {
                let mut state: std__Ios_Iostate = 0 as std__Ios_Iostate;
                match ::libcc2rs::catch::<()>(&["..."], || {
                    if ({
                        std_basic_streambuf_char__std_char_traits_char__::pubsync(LvalueRef::bind(
                            {
                                std_basic_ios_char__std_char_traits_char__::rdbuf_16(
                                    LvalueRef::bind(field!(this, __vbase_ptr).cloned()),
                                )
                            },
                        ))
                    }) == -1_i32
                    {
                        state = 1 as std__Ios_Iostate;
                    };
                    ::libcc2rs::Flow::Next
                }) {
                    Ok(::libcc2rs::Flow::Next) => {}
                    Err(__caught) => {
                        {
                            std_basic_ios_char__std_char_traits_char__::__set_bad(LvalueRef::bind(
                                field!(this, __vbase_ptr).cloned(),
                            ))
                        };
                    }
                    _ => unreachable!(),
                };
                if (state as i32) != ((0 as std__Ios_Iostate) as i32) {
                    {
                        std_basic_ios_char__std_char_traits_char__::setstate(
                            LvalueRef::bind(field!(this, __vbase_ptr).cloned()),
                            state,
                        )
                    };
                }
            }
        }
        return LvalueRef::bind((this).clone());
    }
    pub fn __put_text(
        this: LvalueRef<Self>,
        mut chars: Ptr<i8>,
        mut n: isize,
    ) -> LvalueRef<std_basic_ostream_char__std_char_traits_char__> {
        let this = this.as_pointer();
        object!(
            ok,
            std_basic_ostream_char__sentry::constructor_1(LvalueRef::bind((this).clone()))
        );
        if { std_basic_ostream_char__sentry::to_bool(LvalueRef::bind(ok.as_pointer())) } {
            let mut good: bool = true;
            match ::libcc2rs::catch::<()>(&["..."], || {
                let mut padding: isize = if ({
                    std_ios_base::width_11(LvalueRef::bind(field_ptr!(
                        field!(this, __vbase_ptr).cloned(),
                        __base
                    )))
                }) > n
                {
                    ({
                        std_ios_base::width_11(LvalueRef::bind(field_ptr!(
                            field!(this, __vbase_ptr).cloned(),
                            __base
                        )))
                    }) - n
                } else {
                    0_isize
                };
                let mut left: bool = (({
                    operator_bitand_67(
                        {
                            std_ios_base::flags_4(LvalueRef::bind(field_ptr!(
                                field!(this, __vbase_ptr).cloned(),
                                __base
                            )))
                        },
                        176 as std__Ios_Fmtflags,
                    )
                }) as i32)
                    == ((32 as std__Ios_Fmtflags) as i32);
                good = ((left)
                    || ({
                        std_basic_ostream_char__std_char_traits_char__::__pad(
                            LvalueRef::bind(this.clone()),
                            padding,
                        )
                    }))
                    && ({
                        {
                            std_basic_streambuf_char__std_char_traits_char__::sputn(
                                LvalueRef::bind({
                                    std_basic_ios_char__std_char_traits_char__::rdbuf_16(
                                        LvalueRef::bind(field!(this, __vbase_ptr).cloned()),
                                    )
                                }),
                                (chars).clone(),
                                n,
                            )
                        }
                    } == { n })
                    && ((!(left))
                        || ({
                            std_basic_ostream_char__std_char_traits_char__::__pad(
                                LvalueRef::bind(this.clone()),
                                padding,
                            )
                        }));
                {
                    std_ios_base::width_12(
                        LvalueRef::bind(field_ptr!(field!(this, __vbase_ptr).cloned(), __base)),
                        0_isize,
                    )
                };
                ::libcc2rs::Flow::Next
            }) {
                Ok(::libcc2rs::Flow::Next) => {}
                Err(__caught) => {
                    {
                        std_basic_ios_char__std_char_traits_char__::__set_bad(LvalueRef::bind(
                            field!(this, __vbase_ptr).cloned(),
                        ))
                    };
                }
                _ => unreachable!(),
            };
            if !(good) {
                {
                    std_basic_ios_char__std_char_traits_char__::setstate(
                        LvalueRef::bind(field!(this, __vbase_ptr).cloned()),
                        1 as std__Ios_Iostate,
                    )
                };
            }
        }
        return LvalueRef::bind((this).clone());
    }
    fn constructor_2(this: Ptr<Self>) {
        Self::constructor_2_base(this, true)
    }
    fn constructor_2_base(this: Ptr<Self>, __complete: bool) {
        field!(this, __vbase_ptr).write(VirtualBase::init(
            field_ptr!(this, __vbase),
            __complete,
            this.clone().with(|__s| __s.__vbase_ptr.clone()),
        ));
        if __complete {
            std_basic_ios_char__std_char_traits_char__::constructor_2(
                this.clone().with(|__s| __s.__vbase_ptr.clone()),
            );
        }
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __vbase)));
            }
        });
        VirtualBase::set_owner(
            this.clone().with(|__s| __s.__vbase_ptr.clone()),
            this.clone(),
        );
        field!(
            field!(this.with(|__s| __s.__vbase_ptr.clone()), __base),
            __vptr
        )
        .write(VPtr::new(
            &std_basic_ostream_char__std_char_traits_char__::__VTABLE_0,
        ));
        {
            std_basic_ios_char__std_char_traits_char__::init(
                LvalueRef::bind(field!(this, __vbase_ptr).cloned()),
                Ptr::<std_basic_streambuf_char__std_char_traits_char__>::null(),
            )
        };
    }
    fn swap(
        this: LvalueRef<Self>,
        other: LvalueRef<std_basic_ostream_char__std_char_traits_char__>,
    ) {
        let this = this.as_pointer();
        let other = other.as_pointer();
        {
            std_basic_ios_char__std_char_traits_char__::swap(
                LvalueRef::bind(field!(this, __vbase_ptr).cloned()),
                LvalueRef::bind(field!(other, __vbase_ptr).cloned()),
            )
        };
    }
    fn __pad(this: LvalueRef<Self>, mut n: isize) -> bool {
        let this = this.as_pointer();
        let mut fill: i8 = {
            std_basic_ios_char__std_char_traits_char__::fill_19(LvalueRef::bind(
                field!(this, __vbase_ptr).cloned(),
            ))
        };
        'loop_: while n > 0_isize {
            'for_body: {
                if {
                    temporary!(__tmp_91: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                    temporary!(__tmp_92: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                    {
                        temporary!(
                            __tmp_91 = Rc::new(RefCell::new({
                                std_basic_streambuf_char__std_char_traits_char__::sputc(
                                    LvalueRef::bind({
                                        std_basic_ios_char__std_char_traits_char__::rdbuf_16(
                                            LvalueRef::bind(field!(this, __vbase_ptr).cloned()),
                                        )
                                    }),
                                    fill,
                                )
                            }))
                        );
                        temporary!(
                            __tmp_92 = Rc::new(RefCell::new(({ char_traits_eof_115() }) as i32))
                        );
                        char_traits_eq_int_type_116(
                            LvalueRef::bind(__tmp_91.as_pointer()),
                            LvalueRef::bind(__tmp_92.as_pointer()),
                        )
                    }
                } {
                    return false;
                }
            }
            n.prefix_dec();
        }
        return true;
    }
    fn __insert_37_long(
        this: LvalueRef<Self>,
        mut value: i64,
    ) -> LvalueRef<std_basic_ostream_char__std_char_traits_char__> {
        let this = this.as_pointer();
        object!(
            ok,
            std_basic_ostream_char__sentry::constructor_1(LvalueRef::bind((this).clone()))
        );
        if { std_basic_ostream_char__sentry::to_bool(LvalueRef::bind(ok.as_pointer())) } {
            let mut state: std__Ios_Iostate = 0 as std__Ios_Iostate;
            match ::libcc2rs::catch::<()>(&["..."], || {
                object!(
                    out,
                    std_ostreambuf_iterator_char__std_char_traits_char__::constructor_2(
                        LvalueRef::bind((this).clone())
                    )
                );
                if {
                    temporary!(__tmp_93: Value<std_ostreambuf_iterator_char__std_char_traits_char__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                    {
                        std_ostreambuf_iterator_char__std_char_traits_char__::failed(
                            LvalueRef::bind(temporary!(
                                __tmp_93 = Rc::new(RefCell::new({
                                    std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___::put_3 ( LvalueRef::bind((  { use_facet_59 ( LvalueRef ::bind ( (  { std_ios_base::_M_getloc ( LvalueRef::bind(field_ptr!(field!(this , __vbase_ptr).cloned() , __base) ) , ) }   ).const_cast() ) , ) }   ).const_cast() ) , { ( *out.borrow()  ).clone()  } , LvalueRef ::bind ( field_ptr!(field!(this , __vbase_ptr).cloned() , __base) ) ,   { std_basic_ios_char__std_char_traits_char__::fill_19 ( LvalueRef::bind(field!(this , __vbase_ptr).cloned() ) , ) }   , value , )
                                }))
                            )),
                        )
                    }
                } {
                    state = 1 as std__Ios_Iostate;
                };
                ::libcc2rs::Flow::Next
            }) {
                Ok(::libcc2rs::Flow::Next) => {}
                Err(__caught) => {
                    {
                        std_basic_ios_char__std_char_traits_char__::__set_bad(LvalueRef::bind(
                            field!(this, __vbase_ptr).cloned(),
                        ))
                    };
                }
                _ => unreachable!(),
            };
            if (state as i32) != ((0 as std__Ios_Iostate) as i32) {
                {
                    std_basic_ios_char__std_char_traits_char__::setstate(
                        LvalueRef::bind(field!(this, __vbase_ptr).cloned()),
                        state,
                    )
                };
            }
        }
        return LvalueRef::bind((this).clone());
    }
    fn __insert_37_unsigned_long(
        this: LvalueRef<Self>,
        mut value: u64,
    ) -> LvalueRef<std_basic_ostream_char__std_char_traits_char__> {
        let this = this.as_pointer();
        object!(
            ok,
            std_basic_ostream_char__sentry::constructor_1(LvalueRef::bind((this).clone()))
        );
        if { std_basic_ostream_char__sentry::to_bool(LvalueRef::bind(ok.as_pointer())) } {
            let mut state: std__Ios_Iostate = 0 as std__Ios_Iostate;
            match ::libcc2rs::catch::<()>(&["..."], || {
                object!(
                    out,
                    std_ostreambuf_iterator_char__std_char_traits_char__::constructor_2(
                        LvalueRef::bind((this).clone())
                    )
                );
                if {
                    temporary!(__tmp_94: Value<std_ostreambuf_iterator_char__std_char_traits_char__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                    {
                        std_ostreambuf_iterator_char__std_char_traits_char__::failed(
                            LvalueRef::bind(temporary!(
                                __tmp_94 = Rc::new(RefCell::new({
                                    std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___::put_5 ( LvalueRef::bind((  { use_facet_59 ( LvalueRef ::bind ( (  { std_ios_base::_M_getloc ( LvalueRef::bind(field_ptr!(field!(this , __vbase_ptr).cloned() , __base) ) , ) }   ).const_cast() ) , ) }   ).const_cast() ) , { ( *out.borrow()  ).clone()  } , LvalueRef ::bind ( field_ptr!(field!(this , __vbase_ptr).cloned() , __base) ) ,   { std_basic_ios_char__std_char_traits_char__::fill_19 ( LvalueRef::bind(field!(this , __vbase_ptr).cloned() ) , ) }   , value , )
                                }))
                            )),
                        )
                    }
                } {
                    state = 1 as std__Ios_Iostate;
                };
                ::libcc2rs::Flow::Next
            }) {
                Ok(::libcc2rs::Flow::Next) => {}
                Err(__caught) => {
                    {
                        std_basic_ios_char__std_char_traits_char__::__set_bad(LvalueRef::bind(
                            field!(this, __vbase_ptr).cloned(),
                        ))
                    };
                }
                _ => unreachable!(),
            };
            if (state as i32) != ((0 as std__Ios_Iostate) as i32) {
                {
                    std_basic_ios_char__std_char_traits_char__::setstate(
                        LvalueRef::bind(field!(this, __vbase_ptr).cloned()),
                        state,
                    )
                };
            }
        }
        return LvalueRef::bind((this).clone());
    }
}
impl Destructible for std_basic_ostream_char__std_char_traits_char__ {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        VirtualBase::set_owner(
            this.clone().with(|__s| __s.__vbase_ptr.clone()),
            this.clone(),
        );
        field!(
            field!(this.with(|__s| __s.__vbase_ptr.clone()), __base),
            __vptr
        )
        .write(VPtr::new(
            &std_basic_ostream_char__std_char_traits_char__::__VTABLE_0,
        ));
        Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __vbase)));
    }
    fn delete_object(this: Ptr<Self>) {
        Self::delete_virtual(this)
    }
}
impl MoveAssignable for std_basic_ostream_char__std_char_traits_char__ {
    fn move_assign(
        this: LvalueRef<Self>,
        other: RvalueRef<std_basic_ostream_char__std_char_traits_char__>,
    ) -> LvalueRef<std_basic_ostream_char__std_char_traits_char__> {
        let this = this.as_pointer();
        let other = other.as_pointer();
        {
            std_basic_ostream_char__std_char_traits_char__::swap(
                LvalueRef::bind(this.clone()),
                LvalueRef::bind((other).clone()),
            )
        };
        return LvalueRef::bind((this).clone());
    }
}
pub fn operator_shl_145(
    out: LvalueRef<std_basic_ostream_char__std_char_traits_char__>,
    c: i8,
) -> LvalueRef<std_basic_ostream_char__std_char_traits_char__> {
    let out = out.as_pointer();
    let c: Value<i8> = Rc::new(RefCell::new(c));
    return LvalueRef::bind(
        ({
            std_basic_ostream_char__std_char_traits_char__::__put_text(
                LvalueRef::bind((out).clone()),
                c.as_pointer(),
                1_isize,
            )
        })
        .as_pointer(),
    );
}
pub fn operator_shl_146(
    out: LvalueRef<std_basic_ostream_char__std_char_traits_char__>,
    mut text: Ptr<i8>,
) -> LvalueRef<std_basic_ostream_char__std_char_traits_char__> {
    let out = out.as_pointer();
    if (text).is_null() {
        {
            std_basic_ios_char__std_char_traits_char__::setstate(
                LvalueRef::bind(field!(out, __vbase_ptr).cloned()),
                1 as std__Ios_Iostate,
            )
        };
        return LvalueRef::bind((out).clone());
    }
    return LvalueRef::bind(
        ({
            std_basic_ostream_char__std_char_traits_char__::__put_text(
                LvalueRef::bind((out).clone()),
                (text).clone(),
                (({ char_traits_length_147((text).clone()) }) as usize) as isize,
            )
        })
        .as_pointer(),
    );
}
pub fn operator_shl_148(
    out: LvalueRef<std_basic_ostream_char__std_char_traits_char__>,
    text: LvalueRef<Const<Vec<i8>>>,
) -> LvalueRef<std_basic_ostream_char__std_char_traits_char__> {
    let out = out.as_pointer();
    let text = text.const_cast();
    return LvalueRef::bind(
        ({
            std_basic_ostream_char__std_char_traits_char__::__put_text(
                LvalueRef::bind((out).clone()),
                text.decay(),
                { ((*text.upgrade().deref()).len() - 1) as isize },
            )
        })
        .as_pointer(),
    );
}
#[derive(TypeTraits, CppRecord, Destructible, TriviallyDestructible)]
#[byte_size(1)]
pub struct std_basic_istream_char__sentry {
    #[offset(0)]
    ok_: bool,
}
impl std_basic_istream_char__sentry {
    pub fn constructor_1(
        this: Ptr<Self>,
        stream: LvalueRef<std_basic_istream_char__std_char_traits_char__>,
        mut keep_spaces: bool,
    ) {
        let stream = stream.as_pointer();
        field!(this, ok_).write(false);
        let mut state: std__Ios_Iostate = 0 as std__Ios_Iostate;
        if {
            std_basic_ios_char__std_char_traits_char__::good(LvalueRef::bind(
                field!(stream, __vbase_ptr).cloned(),
            ))
        } {
            match ::libcc2rs::catch::<()>(&["..."], || {
                if !(({
                    std_basic_ios_char__std_char_traits_char__::tie_14(LvalueRef::bind(
                        field!(stream, __vbase_ptr).cloned(),
                    ))
                })
                .is_null())
                {
                    {
                        std_basic_ostream_char__std_char_traits_char__::flush(LvalueRef::bind({
                            std_basic_ios_char__std_char_traits_char__::tie_14(LvalueRef::bind(
                                field!(stream, __vbase_ptr).cloned(),
                            ))
                        }))
                    };
                }
                if (!(keep_spaces))
                    && ((({
                        operator_bitand_67(
                            {
                                std_ios_base::flags_4(LvalueRef::bind(field_ptr!(
                                    field!(stream, __vbase_ptr).cloned(),
                                    __base
                                )))
                            },
                            4096 as std__Ios_Fmtflags,
                        )
                    }) as i32)
                        != (((0) as std__Ios_Fmtflags) as i32))
                {
                    state = {
                        std_basic_istream_char__std_char_traits_char__::__skip_spaces(
                            LvalueRef::bind((stream).clone()),
                        )
                    };
                };
                ::libcc2rs::Flow::Next
            }) {
                Ok(::libcc2rs::Flow::Next) => {}
                Err(__caught) => {
                    {
                        std_basic_ios_char__std_char_traits_char__::__set_bad(LvalueRef::bind(
                            field!(stream, __vbase_ptr).cloned(),
                        ))
                    };
                }
                _ => unreachable!(),
            };
        }
        if ({
            std_basic_ios_char__std_char_traits_char__::good(LvalueRef::bind(
                field!(stream, __vbase_ptr).cloned(),
            ))
        }) && ((state as i32) == ((0 as std__Ios_Iostate) as i32))
        {
            field!(this, ok_).write(true);
        } else {
            {
                std_basic_ios_char__std_char_traits_char__::setstate(
                    LvalueRef::bind(field!(stream, __vbase_ptr).cloned()),
                    { operator_bitor_75(state, 4 as std__Ios_Iostate) },
                )
            };
        }
    }
    pub fn to_bool(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.const_cast();
        return field!(this, ok_).read();
    }
}
#[derive(TypeTraits, CppRecord)]
#[byte_size(104)]
pub struct std_basic_istream_char__std_char_traits_char__ {
    #[offset(0)]
    #[byte_size(8)]
    pub __vbase_ptr: Ptr<std_basic_ios_char__std_char_traits_char__>,
    #[offset(8)]
    #[byte_size(88)]
    pub __vbase: VirtualBase<std_basic_ios_char__std_char_traits_char__>,
    #[offset(96)]
    count_: isize,
}
impl std_basic_istream_char__std_char_traits_char__ {
    const __VTABLE_0: std_ios_base_VTable = std_ios_base_VTable {
        __type: TypeInfo::of::<std_basic_istream_char__std_char_traits_char__>(c"Si"),
        __cast: |__this, __type| {
            let __p = VirtualBase::<std_basic_ios_char__std_char_traits_char__>::owner::<
                std_basic_istream_char__std_char_traits_char__,
            >(
                &(__this).derived_ptr::<std_basic_ios_char__std_char_traits_char__>(
                    offset_of_field!(std_basic_ios_char__std_char_traits_char__, __base),
                ),
            );
            if __type == ::std::any::TypeId::of::<()>() {
                return Some(Box::new(__p.to_any().clone()));
            }
            if __type == ::std::any::TypeId::of::<std_basic_istream_char__std_char_traits_char__>()
            {
                return Some(Box::new(__p.clone()));
            }
            if __type == ::std::any::TypeId::of::<std_basic_ios_char__std_char_traits_char__>() {
                return Some(Box::new(
                    (__p)
                        .map_non_null(|__p| __p.with(|__s| __s.__vbase_ptr.clone()))
                        .clone(),
                ));
            }
            None
        },
        __delete: |__this| {
            let __p = VirtualBase::<std_basic_ios_char__std_char_traits_char__>::owner::<
                std_basic_istream_char__std_char_traits_char__,
            >(
                &(__this).derived_ptr::<std_basic_ios_char__std_char_traits_char__>(
                    offset_of_field!(std_basic_ios_char__std_char_traits_char__, __base),
                ),
            );
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
            __p.delete();
        },
        __destroy: |__this| {
            let __p = VirtualBase::<std_basic_ios_char__std_char_traits_char__>::owner::<
                std_basic_istream_char__std_char_traits_char__,
            >(
                &(__this).derived_ptr::<std_basic_ios_char__std_char_traits_char__>(
                    offset_of_field!(std_basic_ios_char__std_char_traits_char__, __base),
                ),
            );
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
    };
}
impl std_basic_istream_char__std_char_traits_char__ {
    fn delete_virtual(__p: Ptr<std_basic_istream_char__std_char_traits_char__>) {
        let __p =
            (__p).map_non_null(|__p| field_ptr!(__p.with(|__s| __s.__vbase_ptr.clone()), __base));
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl std_basic_istream_char__std_char_traits_char__ {
    fn destroy_virtual(this: LvalueRef<std_basic_istream_char__std_char_traits_char__>) {
        let __p = this.as_pointer();
        let __p =
            (__p).map_non_null(|__p| field_ptr!(__p.with(|__s| __s.__vbase_ptr.clone()), __base));
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl std_basic_istream_char__std_char_traits_char__ {
    pub fn constructor_1(
        this: Ptr<Self>,
        mut buffer: Ptr<std_basic_streambuf_char__std_char_traits_char__>,
    ) {
        Self::constructor_1_base(this, true, buffer)
    }
    pub fn constructor_1_base(
        this: Ptr<Self>,
        __complete: bool,
        mut buffer: Ptr<std_basic_streambuf_char__std_char_traits_char__>,
    ) {
        field!(this, __vbase_ptr).write(VirtualBase::init(
            field_ptr!(this, __vbase),
            __complete,
            this.clone().with(|__s| __s.__vbase_ptr.clone()),
        ));
        if __complete {
            std_basic_ios_char__std_char_traits_char__::constructor_2(
                this.clone().with(|__s| __s.__vbase_ptr.clone()),
            );
        }
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __vbase)));
            }
        });
        VirtualBase::set_owner(
            this.clone().with(|__s| __s.__vbase_ptr.clone()),
            this.clone(),
        );
        field!(
            field!(this.with(|__s| __s.__vbase_ptr.clone()), __base),
            __vptr
        )
        .write(VPtr::new(
            &std_basic_istream_char__std_char_traits_char__::__VTABLE_0,
        ));
        field!(this, count_).write(0_isize);
        {
            std_basic_ios_char__std_char_traits_char__::init(
                LvalueRef::bind(field!(this, __vbase_ptr).cloned()),
                (buffer).clone(),
            )
        };
    }
    pub fn __is_end(c: i32) -> bool {
        let c: Value<i32> = Rc::new(RefCell::new(c));
        return {
            temporary!(__tmp_95: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                temporary!(__tmp_95 = Rc::new(RefCell::new(({ char_traits_eof_115() }) as i32)));
                char_traits_eq_int_type_116(
                    LvalueRef::bind(c.as_pointer()),
                    LvalueRef::bind(__tmp_95.as_pointer()),
                )
            }
        };
    }
    pub fn __skip_spaces(this: LvalueRef<Self>) -> std__Ios_Iostate {
        let this = this.as_pointer();
        let kinds: Ptr<std_ctype_char_> = ({
            use_facet_58(LvalueRef::bind(
                ({
                    std_ios_base::_M_getloc(LvalueRef::bind(field_ptr!(
                        field!(this, __vbase_ptr).cloned(),
                        __base
                    )))
                })
                .const_cast(),
            ))
        })
        .const_cast();
        let c: Value<i32> = Rc::new(RefCell::new({
            std_basic_streambuf_char__std_char_traits_char__::sgetc(LvalueRef::bind({
                std_basic_ios_char__std_char_traits_char__::rdbuf_16(LvalueRef::bind(
                    field!(this, __vbase_ptr).cloned(),
                ))
            }))
        }));
        'loop_: while (!({
            std_basic_istream_char__std_char_traits_char__::__is_end({ *c.borrow() })
        })) && ({
            std_ctype_char_::is_2(
                LvalueRef::bind((kinds).clone()),
                8192 as u16,
                ({ char_traits_to_char_type_119(LvalueRef::bind(c.as_pointer())) }) as i8,
            )
        }) {
            let __rhs = {
                std_basic_streambuf_char__std_char_traits_char__::snextc(LvalueRef::bind({
                    std_basic_ios_char__std_char_traits_char__::rdbuf_16(LvalueRef::bind(
                        field!(this, __vbase_ptr).cloned(),
                    ))
                }))
            };
            (*c.borrow_mut()) = __rhs;
        }
        return if { std_basic_istream_char__std_char_traits_char__::__is_end({ *c.borrow() }) } {
            eofbit_98.with(|rc| *rc.borrow())
        } else {
            goodbit_100.with(|rc| *rc.borrow())
        };
    }
    fn constructor_2(this: Ptr<Self>) {
        Self::constructor_2_base(this, true)
    }
    fn constructor_2_base(this: Ptr<Self>, __complete: bool) {
        field!(this, __vbase_ptr).write(VirtualBase::init(
            field_ptr!(this, __vbase),
            __complete,
            this.clone().with(|__s| __s.__vbase_ptr.clone()),
        ));
        if __complete {
            std_basic_ios_char__std_char_traits_char__::constructor_2(
                this.clone().with(|__s| __s.__vbase_ptr.clone()),
            );
        }
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __vbase)));
            }
        });
        VirtualBase::set_owner(
            this.clone().with(|__s| __s.__vbase_ptr.clone()),
            this.clone(),
        );
        field!(
            field!(this.with(|__s| __s.__vbase_ptr.clone()), __base),
            __vptr
        )
        .write(VPtr::new(
            &std_basic_istream_char__std_char_traits_char__::__VTABLE_0,
        ));
        field!(this, count_).write(0_isize);
        {
            std_basic_ios_char__std_char_traits_char__::init(
                LvalueRef::bind(field!(this, __vbase_ptr).cloned()),
                Ptr::<std_basic_streambuf_char__std_char_traits_char__>::null(),
            )
        };
    }
    fn swap(
        this: LvalueRef<Self>,
        other: LvalueRef<std_basic_istream_char__std_char_traits_char__>,
    ) {
        let this = this.as_pointer();
        let other = other.as_pointer();
        {
            std_basic_ios_char__std_char_traits_char__::swap(
                LvalueRef::bind(field!(this, __vbase_ptr).cloned()),
                LvalueRef::bind(field!(other, __vbase_ptr).cloned()),
            )
        };
        swap(
            ((field_ptr!(this, count_)).reinterpret_cast::<i64>()).bind_lvalue(),
            ((field_ptr!(other, count_)).reinterpret_cast::<i64>()).bind_lvalue(),
        );
    }
    pub fn __get_word_41_class__lambda_at_istream_718_1__class__lambda_at_istream_718_1_(
        this: LvalueRef<Self>,
        mut n: isize,
        start: FnPtr<fn()>,
        put: FnPtr<fn(i8)>,
    ) -> bool {
        let this = this.as_pointer();
        let start: Value<FnPtr<fn()>> = Rc::new(RefCell::new(start));
        let put: Value<FnPtr<fn(i8)>> = Rc::new(RefCell::new(put));
        let state: Value<std__Ios_Iostate> = Rc::new(RefCell::new(0 as std__Ios_Iostate));
        let mut read: isize = 0_isize;
        object!(
            ok,
            std_basic_istream_char__sentry::constructor_1(LvalueRef::bind((this).clone()), false)
        );
        if { std_basic_istream_char__sentry::to_bool(LvalueRef::bind(ok.as_pointer())) } {
            match ::libcc2rs::catch::<()>(&["..."], || {
                {
                    (*start.borrow()).call()
                };
                let kinds: Ptr<std_ctype_char_> = ({
                    use_facet_58(LvalueRef::bind(
                        ({
                            std_ios_base::_M_getloc(LvalueRef::bind(field_ptr!(
                                field!(this, __vbase_ptr).cloned(),
                                __base
                            )))
                        })
                        .const_cast(),
                    ))
                })
                .const_cast();
                let c: Value<i32> = Rc::new(RefCell::new({
                    std_basic_streambuf_char__std_char_traits_char__::sgetc(LvalueRef::bind({
                        std_basic_ios_char__std_char_traits_char__::rdbuf_16(LvalueRef::bind(
                            field!(this, __vbase_ptr).cloned(),
                        ))
                    }))
                }));
                'loop_: while (read < n)
                    && (!({
                        std_basic_istream_char__std_char_traits_char__::__is_end({ *c.borrow() })
                    }))
                    && (!({
                        std_ctype_char_::is_2(
                            LvalueRef::bind((kinds).clone()),
                            8192 as u16,
                            ({ char_traits_to_char_type_119(LvalueRef::bind(c.as_pointer())) })
                                as i8,
                        )
                    }))
                {
                    {
                        (*put.borrow()).call(
                            ({ char_traits_to_char_type_119(LvalueRef::bind(c.as_pointer())) })
                                as i8,
                        )
                    };
                    read.prefix_inc();
                    let __rhs = {
                        std_basic_streambuf_char__std_char_traits_char__::snextc(LvalueRef::bind({
                            std_basic_ios_char__std_char_traits_char__::rdbuf_16(LvalueRef::bind(
                                field!(this, __vbase_ptr).cloned(),
                            ))
                        }))
                    };
                    (*c.borrow_mut()) = __rhs;
                }
                if (read < n)
                    && ({
                        std_basic_istream_char__std_char_traits_char__::__is_end({ *c.borrow() })
                    })
                {
                    (*state.borrow_mut()) = 2 as std__Ios_Iostate;
                }
                ({
                    std_ios_base::width_12(
                        LvalueRef::bind(field_ptr!(field!(this, __vbase_ptr).cloned(), __base)),
                        0_isize,
                    )
                });
                ::libcc2rs::Flow::Next
            }) {
                Ok(::libcc2rs::Flow::Next) => {}
                Err(__caught) => {
                    {
                        std_basic_ios_char__std_char_traits_char__::__set_bad(LvalueRef::bind(
                            field!(this, __vbase_ptr).cloned(),
                        ))
                    };
                }
                _ => unreachable!(),
            };
            if read == 0_isize {
                operator_bitor_assign_76(
                    LvalueRef::bind(state.as_pointer()),
                    4 as std__Ios_Iostate,
                );
            }
            if ((*state.borrow()) as i32) != ((0 as std__Ios_Iostate) as i32) {
                {
                    std_basic_ios_char__std_char_traits_char__::setstate(
                        LvalueRef::bind(field!(this, __vbase_ptr).cloned()),
                        { *state.borrow() },
                    )
                };
            }
        }
        return if { std_basic_istream_char__sentry::to_bool(LvalueRef::bind(ok.as_pointer())) } {
            true
        } else {
            false
        };
    }
    pub fn __get_line_42_class_std_basic_string_char_(
        this: LvalueRef<Self>,
        text: LvalueRef<Vec<i8>>,
        delimiter: i8,
    ) {
        let this = this.as_pointer();
        let text = text.as_pointer();
        let delimiter: Value<i8> = Rc::new(RefCell::new(delimiter));
        let state: Value<std__Ios_Iostate> = Rc::new(RefCell::new(0 as std__Ios_Iostate));
        object!(
            ok,
            std_basic_istream_char__sentry::constructor_1(LvalueRef::bind((this).clone()), true)
        );
        if { std_basic_istream_char__sentry::to_bool(LvalueRef::bind(ok.as_pointer())) } {
            let mut extracted: bool = false;
            match ::libcc2rs::catch::<()>(&["..."], || {
                text.with_mut(|__b0| {
                    (*__b0).clear();
                    (*__b0).push(0)
                });
                let c: Value<i32> = Rc::new(RefCell::new({
                    std_basic_streambuf_char__std_char_traits_char__::sgetc(LvalueRef::bind({
                        std_basic_ios_char__std_char_traits_char__::rdbuf_16(LvalueRef::bind(
                            field!(this, __vbase_ptr).cloned(),
                        ))
                    }))
                }));
                'loop_: while {
                    temporary!(__tmp_96: Value<i8 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                    (!({
                        std_basic_istream_char__std_char_traits_char__::__is_end({ *c.borrow() })
                    })) && (!({
                        temporary!(
                            __tmp_96 = Rc::new(RefCell::new(
                                ({ char_traits_to_char_type_119(LvalueRef::bind(c.as_pointer()),) })
                                    as i8
                            ))
                        );
                        char_traits_eq_149(
                            LvalueRef::bind(__tmp_96.as_pointer()),
                            LvalueRef::bind(delimiter.as_pointer()),
                        )
                    }))
                } {
                    {
                        let mut __tmp_97 = {
                            ({ char_traits_to_char_type_119(LvalueRef::bind(c.as_pointer())) })
                                as i8
                        };
                        text.with_mut(|__b0| {
                            (*__b0).pop();
                            (*__b0).push(__tmp_97);
                            (*__b0).push(0)
                        })
                    };
                    extracted = true;
                    let __rhs = {
                        std_basic_streambuf_char__std_char_traits_char__::snextc(LvalueRef::bind({
                            std_basic_ios_char__std_char_traits_char__::rdbuf_16(LvalueRef::bind(
                                field!(this, __vbase_ptr).cloned(),
                            ))
                        }))
                    };
                    (*c.borrow_mut()) = __rhs;
                }
                if { std_basic_istream_char__std_char_traits_char__::__is_end({ *c.borrow() }) } {
                    (*state.borrow_mut()) = 2 as std__Ios_Iostate;
                } else {
                    extracted = true;
                    {
                        std_basic_streambuf_char__std_char_traits_char__::sbumpc(LvalueRef::bind({
                            std_basic_ios_char__std_char_traits_char__::rdbuf_16(LvalueRef::bind(
                                field!(this, __vbase_ptr).cloned(),
                            ))
                        }))
                    };
                };
                ::libcc2rs::Flow::Next
            }) {
                Ok(::libcc2rs::Flow::Next) => {}
                Err(__caught) => {
                    {
                        std_basic_ios_char__std_char_traits_char__::__set_bad(LvalueRef::bind(
                            field!(this, __vbase_ptr).cloned(),
                        ))
                    };
                }
                _ => unreachable!(),
            };
            if !(extracted) {
                operator_bitor_assign_76(
                    LvalueRef::bind(state.as_pointer()),
                    4 as std__Ios_Iostate,
                );
            }
            if ((*state.borrow()) as i32) != ((0 as std__Ios_Iostate) as i32) {
                {
                    std_basic_ios_char__std_char_traits_char__::setstate(
                        LvalueRef::bind(field!(this, __vbase_ptr).cloned()),
                        { *state.borrow() },
                    )
                };
            }
        }
    }
}
impl Destructible for std_basic_istream_char__std_char_traits_char__ {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        VirtualBase::set_owner(
            this.clone().with(|__s| __s.__vbase_ptr.clone()),
            this.clone(),
        );
        field!(
            field!(this.with(|__s| __s.__vbase_ptr.clone()), __base),
            __vptr
        )
        .write(VPtr::new(
            &std_basic_istream_char__std_char_traits_char__::__VTABLE_0,
        ));
        field!(this, count_).write(0_isize);
        Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __vbase)));
    }
    fn delete_object(this: Ptr<Self>) {
        Self::delete_virtual(this)
    }
}
impl MoveAssignable for std_basic_istream_char__std_char_traits_char__ {
    fn move_assign(
        this: LvalueRef<Self>,
        other: RvalueRef<std_basic_istream_char__std_char_traits_char__>,
    ) -> LvalueRef<std_basic_istream_char__std_char_traits_char__> {
        let this = this.as_pointer();
        let other = other.as_pointer();
        {
            std_basic_istream_char__std_char_traits_char__::swap(
                LvalueRef::bind(this.clone()),
                LvalueRef::bind((other).clone()),
            )
        };
        return LvalueRef::bind((this).clone());
    }
}
pub fn operator_shr_150(
    in_: LvalueRef<std_basic_istream_char__std_char_traits_char__>,
    text: LvalueRef<Vec<i8>>,
) -> LvalueRef<std_basic_istream_char__std_char_traits_char__> {
    let in_ = in_.as_pointer();
    let text = text.as_pointer();
    let mut n: isize = {
        std_ios_base::width_11(LvalueRef::bind(field_ptr!(
            field!(in_, __vbase_ptr).cloned(),
            __base
        )))
    };
    {
        std_basic_istream_char__std_char_traits_char__::__get_word_41_class__lambda_at_istream_718_1__class__lambda_at_istream_718_1_ ( LvalueRef::bind((in_ ).clone()) ,   if   n > 0_isize   {   n as i64   } else { <i64 >::MAX } as isize   , lambda! ( { let text : Ptr< Vec<i8> > = (text ).clone() ;
} , | | { text.with_mut(|__b0| {(*__b0).clear(); (*__b0).push(0)}) ;
} ) , lambda! ( { let text : Ptr< Vec<i8> > = (text ).clone() ;
} , | mut c : i8 , | { { let mut __tmp_98 = { c  }; text.with_mut(|__b0| {(*__b0).pop(); (*__b0).push( __tmp_98  ); (*__b0).push(0)}) } ;
} ) , )
    };
    return LvalueRef::bind((in_).clone());
}
pub fn getline_151(
    in_: LvalueRef<std_basic_istream_char__std_char_traits_char__>,
    text: LvalueRef<Vec<i8>>,
) -> LvalueRef<std_basic_istream_char__std_char_traits_char__> {
    let in_ = in_.as_pointer();
    let text = text.as_pointer();
    {
        std_basic_istream_char__std_char_traits_char__::__get_line_42_class_std_basic_string_char_(
            LvalueRef::bind((in_).clone()),
            LvalueRef::bind((text).clone()),
            {
                std_basic_ios_char__std_char_traits_char__::widen(
                    LvalueRef::bind(field!(in_, __vbase_ptr).cloned()),
                    '\n' as i8,
                )
            },
        )
    };
    return LvalueRef::bind((in_).clone());
}
#[derive(TypeTraits, CppRecord)]
#[byte_size(296)]
pub struct std_basic_iostream_char__std_char_traits_char__ {
    #[offset(0)]
    #[byte_size(8)]
    pub __vbase_ptr: Ptr<std_basic_ios_char__std_char_traits_char__>,
    #[offset(8)]
    #[byte_size(88)]
    pub __vbase: VirtualBase<std_basic_ios_char__std_char_traits_char__>,
    #[offset(96)]
    #[byte_size(104)]
    pub __base: std_basic_istream_char__std_char_traits_char__,
    #[offset(200)]
    #[byte_size(96)]
    pub __base_1: std_basic_ostream_char__std_char_traits_char__,
}
impl std_basic_iostream_char__std_char_traits_char__ {
    const __VTABLE_0: std_ios_base_VTable = std_ios_base_VTable {
        __type: TypeInfo::of::<std_basic_iostream_char__std_char_traits_char__>(c"Sd"),
        __cast: |__this, __type| {
            let __p = VirtualBase::<std_basic_ios_char__std_char_traits_char__>::owner::<
                std_basic_iostream_char__std_char_traits_char__,
            >(
                &(__this).derived_ptr::<std_basic_ios_char__std_char_traits_char__>(
                    offset_of_field!(std_basic_ios_char__std_char_traits_char__, __base),
                ),
            );
            if __type == ::std::any::TypeId::of::<()>() {
                return Some(Box::new(__p.to_any().clone()));
            }
            if __type == ::std::any::TypeId::of::<std_basic_iostream_char__std_char_traits_char__>()
            {
                return Some(Box::new(__p.clone()));
            }
            if __type == ::std::any::TypeId::of::<std_basic_istream_char__std_char_traits_char__>()
            {
                return Some(Box::new(
                    (__p).map_non_null(|__p| field_ptr!(__p, __base)).clone(),
                ));
            }
            if __type == ::std::any::TypeId::of::<std_basic_ios_char__std_char_traits_char__>() {
                return Some(Box::new(
                    (__p)
                        .map_non_null(|__p| __p.with(|__s| __s.__vbase_ptr.clone()))
                        .clone(),
                ));
            }
            if __type == ::std::any::TypeId::of::<std_basic_ostream_char__std_char_traits_char__>()
            {
                return Some(Box::new(
                    (__p).map_non_null(|__p| field_ptr!(__p, __base_1)).clone(),
                ));
            }
            if __type
                == ::std::any::TypeId::of::<(
                    std_basic_istream_char__std_char_traits_char__,
                    std_basic_iostream_char__std_char_traits_char__,
                )>()
            {
                return Some(Box::new(__p.clone()));
            }
            if __type
                == ::std::any::TypeId::of::<(
                    std_basic_istream_char__std_char_traits_char__,
                    std_basic_ostream_char__std_char_traits_char__,
                )>()
            {
                return Some(Box::new(
                    (__p).map_non_null(|__p| field_ptr!(__p, __base_1)).clone(),
                ));
            }
            if __type
                == ::std::any::TypeId::of::<(
                    std_basic_ostream_char__std_char_traits_char__,
                    std_basic_iostream_char__std_char_traits_char__,
                )>()
            {
                return Some(Box::new(__p.clone()));
            }
            if __type
                == ::std::any::TypeId::of::<(
                    std_basic_ostream_char__std_char_traits_char__,
                    std_basic_istream_char__std_char_traits_char__,
                )>()
            {
                return Some(Box::new(
                    (__p).map_non_null(|__p| field_ptr!(__p, __base)).clone(),
                ));
            }
            None
        },
        __delete: |__this| {
            let __p = VirtualBase::<std_basic_ios_char__std_char_traits_char__>::owner::<
                std_basic_iostream_char__std_char_traits_char__,
            >(
                &(__this).derived_ptr::<std_basic_ios_char__std_char_traits_char__>(
                    offset_of_field!(std_basic_ios_char__std_char_traits_char__, __base),
                ),
            );
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
            __p.delete();
        },
        __destroy: |__this| {
            let __p = VirtualBase::<std_basic_ios_char__std_char_traits_char__>::owner::<
                std_basic_iostream_char__std_char_traits_char__,
            >(
                &(__this).derived_ptr::<std_basic_ios_char__std_char_traits_char__>(
                    offset_of_field!(std_basic_ios_char__std_char_traits_char__, __base),
                ),
            );
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
    };
}
impl std_basic_iostream_char__std_char_traits_char__ {
    fn delete_virtual(__p: Ptr<std_basic_iostream_char__std_char_traits_char__>) {
        let __p =
            (__p).map_non_null(|__p| field_ptr!(__p.with(|__s| __s.__vbase_ptr.clone()), __base));
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl std_basic_iostream_char__std_char_traits_char__ {
    fn destroy_virtual(this: LvalueRef<std_basic_iostream_char__std_char_traits_char__>) {
        let __p = this.as_pointer();
        let __p =
            (__p).map_non_null(|__p| field_ptr!(__p.with(|__s| __s.__vbase_ptr.clone()), __base));
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl std_basic_iostream_char__std_char_traits_char__ {}
thread_local!(
    static kWords_152: Value<usize> = Rc::new(RefCell::new(if 8_u64 == 0_u64 {
        1_u64
    } else {
        (((8_u64 as u64).wrapping_add(63_u64)) as u64).wrapping_div(64_u64)
    } as usize));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Clone, CppRecord, VaArg, Destructible, TriviallyDestructible, MoveAssignable)]
#[byte_size(16)]
pub struct std_bitset_8__reference {
    #[offset(0)]
    #[byte_size(8)]
    set_: Ptr<std_bitset_8_>,
    #[offset(8)]
    pos_: usize,
}
impl std_bitset_8__reference {}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std_bitset_8_ {
    #[offset(0)]
    #[byte_size(8)]
    #[array_len(1)]
    words_: Box<[u64]>,
}
impl std_bitset_8_ {
    pub fn constructor_2(this: Ptr<Self>, mut value: u64) {
        field!(this, words_).write(Box::<[_]>::from([if 8_u64 < 64_u64 {
            value & (((1_u64 << ((8_u64 as u64).wrapping_rem(64_u64))) as u64).wrapping_sub(1_u64))
        } else {
            value
        }]));
    }
    pub fn __get(this: LvalueRef<Const<Self>>, mut pos: usize) -> bool {
        let this = this.const_cast();
        return (((array_elem!(this, words_, (pos).wrapping_div(64_usize)).read())
            >> ((pos).wrapping_rem(64_usize)))
            & 1_u64)
            != 0_u64;
    }
    pub fn to_string_30_char_struct_std_char_traits_char__class_std_allocator_char_(
        this: LvalueRef<Const<Self>>,
        __return: Ptr<Vec<i8>>,
        mut zero: i8,
        mut one: i8,
    ) {
        let this = this.const_cast();
        let str: Value<Vec<i8>> = Rc::new(RefCell::new(
            vec![zero; (8_u64 as usize) as usize]
                .iter()
                .cloned()
                .chain(std::iter::once(0))
                .collect::<Vec<_>>(),
        ));
        let _dtor_str = DestroyGuard::new(&str);
        {
            let mut i: usize = 0_usize;
            'loop_: while i < (8_u64 as usize) {
                'for_body: {
                    if { std_bitset_8_::__get(LvalueRef::bind(this.clone()), i) } {
                        (*str.borrow_mut())[(((8_u64 as u64).wrapping_sub(1_u64) as u64)
                            .wrapping_sub(i as u64))
                            as usize] = one;
                    }
                }
                i.prefix_inc();
            }
        }
        __return.write((*str.borrow_mut()).take_chars());
        return;
    }
}
pub fn operator_shl_153(
    os: LvalueRef<std_basic_ostream_char__std_char_traits_char__>,
    set: LvalueRef<Const<std_bitset_8_>>,
) -> LvalueRef<std_basic_ostream_char__std_char_traits_char__> {
    let os = os.as_pointer();
    let set = set.const_cast();
    let facet: Ptr<std_ctype_char_> = {
        temporary!(__tmp_99: Value<std_locale > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            temporary!(__tmp_99, {
                std_ios_base::getloc(
                    LvalueRef::bind(field_ptr!(field!(os, __vbase_ptr).cloned(), __base)),
                    __tmp_99.as_pointer(),
                )
            });
            use_facet_58(LvalueRef::bind(__tmp_99.as_pointer()))
        })
        .const_cast()
    };
    return LvalueRef::bind({
        temporary!(__tmp_100: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        (  { temporary!(__tmp_100,   { std_bitset_8_::to_string_30_char_struct_std_char_traits_char__class_std_allocator_char_ ( LvalueRef::bind((set ).clone()) , __tmp_100.as_pointer() ,   { std_ctype_char_::widen_10 ( LvalueRef::bind((facet ).clone()) ,   '0' as i8   , ) }   ,   { std_ctype_char_::widen_10 ( LvalueRef::bind((facet ).clone()) ,   '1' as i8   , ) }   , ) }   ); operator_shl_148 ( LvalueRef ::bind ( (os ).clone() ) , LvalueRef ::bind ( __tmp_100.as_pointer() ) , ) }   ).as_pointer()
    });
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[virtual_delete]
#[memberwise(copy_assign, move_assign)]
#[byte_size(8)]
pub struct std_bad_function_call {
    #[offset(0)]
    #[byte_size(8)]
    pub __base: std_exception,
}
impl std_bad_function_call {
    const __VTABLE_0: std_exception_VTable = std_exception_VTable {
        __type: TypeInfo::of::<std_bad_function_call>(c"St17bad_function_call"),
        __cast: |__this, __type| {
            let __p = (__this).derived_ptr::<std_bad_function_call>(offset_of_field!(
                std_bad_function_call,
                __base
            ));
            if __type == ::std::any::TypeId::of::<()>() {
                return Some(Box::new(__p.to_any().clone()));
            }
            if __type == ::std::any::TypeId::of::<std_bad_function_call>() {
                return Some(Box::new(__p.clone()));
            }
            None
        },
        __delete: |__this| {
            let __p = (__this).derived_ptr::<std_bad_function_call>(offset_of_field!(
                std_bad_function_call,
                __base
            ));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
            __p.delete();
        },
        __destroy: |__this| {
            let __p = (__this).derived_ptr::<std_bad_function_call>(offset_of_field!(
                std_bad_function_call,
                __base
            ));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        what: |__this| {
            std_bad_function_call::what(LvalueRef::bind(
                (__this.const_cast()).derived_ptr::<std_bad_function_call>(offset_of_field!(
                    std_bad_function_call,
                    __base
                )),
            ))
        },
    };
    pub fn what_virtual(this: LvalueRef<Const<std_bad_function_call>>) -> Ptr<i8> {
        std_exception::what_virtual(LvalueRef::bind(
            (this.const_cast()).map_non_null(|__p| field_ptr!(__p, __base)),
        ))
    }
}
impl std_bad_function_call {
    fn delete_virtual(__p: Ptr<std_bad_function_call>) {
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl std_bad_function_call {
    fn destroy_virtual(this: LvalueRef<std_bad_function_call>) {
        let __p = this.as_pointer();
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl std_bad_function_call {
    pub fn what(this: LvalueRef<Const<Self>>) -> Ptr<i8> {
        let this = this.const_cast();
        return Ptr::<i8>::from_string_literal(b"bad_function_call");
    }
    pub fn constructor_2(this: Ptr<Self>, _a0: LvalueRef<Const<std_bad_function_call>>) {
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
        field!(field!(this, __base), __vptr).write(VPtr::new(&std_bad_function_call::__VTABLE_0));
    }
    pub fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<std_bad_function_call>) {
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
        field!(field!(this, __base), __vptr).write(VPtr::new(&std_bad_function_call::__VTABLE_0));
    }
    pub fn constructor_1(this: Ptr<Self>) {
        std_exception::constructor_1(field_ptr!(this, __base));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
        field!(field!(this, __base), __vptr).write(VPtr::new(&std_bad_function_call::__VTABLE_0));
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord)]
#[byte_size(8)]
pub struct std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr__ { #[offset(0)] #[byte_size(8)] callable_ : Ptr< std___cpp2rust_callable_base_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_ > , }
impl std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr__ { pub  fn constructor_1(this: Ptr<Self>, ) { this.write(<Self as Default>::default()); } pub  fn constructor_3(this: Ptr<Self>, other: LvalueRef<Const<std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr__ >>, ) { let other = other.const_cast(); field!(this, callable_).write(Ptr::<std___cpp2rust_callable_base_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_>::null() ); if ! ( ( field!(other, callable_).cloned() ).is_null() ) { let __rhs =   { std___cpp2rust_callable_base_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_::clone_virtual ( LvalueRef::bind(field!(other, callable_).cloned() ) , ) }   ;
field!(this , callable_) .write( __rhs ) ;
} } pub  fn constructor_4(this: Ptr<Self>, other: RvalueRef<std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr__ >, ) { let other = other.as_pointer(); field!(this, callable_).write(field!(other, callable_).cloned() ); field!(other, callable_) .write( Ptr::<std___cpp2rust_callable_base_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_>::null() ) ;
} pub fn operator_call ( this: LvalueRef<Const<Self>> , __return: Ptr< Vec<i8> > , mut args : AnyPtr , ) { let this = this.const_cast(); if ( field!(this , callable_).cloned() ).is_null() {   { throwing___throw_bad_function_call_154 ( ) }   ;
} ( { std___cpp2rust_callable_base_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_::call_virtual ( LvalueRef::bind(field!(this , callable_).cloned() ) , __return.clone() , (args ).clone() , ) } ) ;
return ;
;
} pub fn operator_assign_10_class__lambda_at_program_virtual_machine_cpp_160_21__0 ( this: LvalueRef<Self> , f: RvalueRef<FnPtr<fn(Ptr< Vec<i8> > ,AnyPtr ,)> >, ) -> LvalueRef<std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr__ > { let this = this.as_pointer(); let f = f.as_pointer(); let mut callable : Ptr< std___cpp2rust_callable_base_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_ > =   { std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr__::make_17_class__lambda_at_program_virtual_machine_cpp_160_21_ ( RvalueRef ::bind ( (f ).clone() ) , ) }   ;
;
;
{ let __p = field!(this , callable_).cloned() ; if !__p.is_null() { let __p = __p.clone(); let __f = __p.with(|__s| __s.__vptr).get().__delete; __f(__p); } } ;
field!(this , callable_) .write( (callable ).clone() ) ;
return LvalueRef ::bind ( (this ).clone() ) ;
} pub fn operator_assign_10_class__lambda_at_program_virtual_machine_cpp_160_21__0_2 ( this: LvalueRef<Self> , f: RvalueRef<FnPtr<fn(Ptr< Vec<i8> > ,AnyPtr ,)> >, ) -> LvalueRef<std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr__ > { let this = this.as_pointer(); let f = f.as_pointer(); let mut callable : Ptr< std___cpp2rust_callable_base_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_ > =   { std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr__::make_17_class__lambda_at_program_virtual_machine_cpp_160_21__2 ( RvalueRef ::bind ( (f ).clone() ) , ) }   ;
;
;
{ let __p = field!(this , callable_).cloned() ; if !__p.is_null() { let __p = __p.clone(); let __f = __p.with(|__s| __s.__vptr).get().__delete; __f(__p); } } ;
field!(this , callable_) .write( (callable ).clone() ) ;
return LvalueRef ::bind ( (this ).clone() ) ;
} fn make_17_class__lambda_at_program_virtual_machine_cpp_160_21_ ( f: RvalueRef<FnPtr<fn(Ptr< Vec<i8> > ,AnyPtr ,)> >, ) -> Ptr< std___cpp2rust_callable_base_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_ > { let f = f.as_pointer(); ;
;
{ } return ({ let __p = Ptr::alloc(<std___cpp2rust_callable__lambda_at_program_virtual_machine_cpp_160_21___std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_  as ZeroInitialization>::zero_init()); std___cpp2rust_callable__lambda_at_program_virtual_machine_cpp_160_21___std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_::constructor_2(__p.clone(), RvalueRef::bind((f ).clone() )) ;
__p } ).map_non_null(|__p| field_ptr!(__p, __base)) ;
} fn make_17_class__lambda_at_program_virtual_machine_cpp_160_21__2 ( f: RvalueRef<FnPtr<fn(Ptr< Vec<i8> > ,AnyPtr ,)> >, ) -> Ptr< std___cpp2rust_callable_base_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_ > { let f = f.as_pointer(); ;
;
{ } return ({ let __p = Ptr::alloc(<std___cpp2rust_callable__lambda_at_program_virtual_machine_cpp_160_21___std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr__2  as ZeroInitialization>::zero_init()); std___cpp2rust_callable__lambda_at_program_virtual_machine_cpp_160_21___std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr__2::constructor_2(__p.clone(), RvalueRef::bind((f ).clone() )) ;
__p } ).map_non_null(|__p| field_ptr!(__p, __base)) ;
} }
impl Destructible for std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr__ { fn destroy ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); { let __p = field!(this , callable_).cloned() ; if !__p.is_null() { let __p = __p.clone(); let __f = __p.with(|__s| __s.__vptr).get().__delete; __f(__p); } } ;
} }
impl Default for std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr__ { fn default() -> Self { { std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr__ { callable_ : Ptr::<std___cpp2rust_callable_base_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_>::null() , } } } }
#[derive(TypeTraits, CppRecord, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
#[byte_size(8)]
pub struct std___cpp2rust_callable_base_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_ { #[offset(0)] #[byte_size(8)] pub __vptr: VPtr<std___cpp2rust_callable_base_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr__VTable>, }
pub struct std___cpp2rust_callable_base_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr__VTable { pub __type: TypeInfo, pub __cast:  fn(Ptr< std___cpp2rust_callable_base_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_ > , ::std::any::TypeId) -> Option<Box<dyn ::std::any::Any>>, pub __delete:  fn(Ptr< std___cpp2rust_callable_base_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_ > ), pub __destroy:  fn(Ptr< std___cpp2rust_callable_base_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_ > ), pub call:  fn(LvalueRef<std___cpp2rust_callable_base_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_>, Ptr< Vec<i8> > ,AnyPtr ) , pub clone:  fn(LvalueRef<Const<std___cpp2rust_callable_base_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_>>, )  -> Ptr< std___cpp2rust_callable_base_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_ > , pub type_:  fn(LvalueRef<Const<std___cpp2rust_callable_base_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_>>, )  -> LvalueRef<Const<std_type_info >>, }
impl std___cpp2rust_callable_base_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_ { const __VTABLE_0: std___cpp2rust_callable_base_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr__VTable = std___cpp2rust_callable_base_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr__VTable {__type: TypeInfo::of::<std___cpp2rust_callable_base_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_>(c"St24__cpp2rust_callable_baseINSt7__cxx1112basic_stringIcSt11char_traitsIcESaIcEEEJPKvEE"),__cast: |__this, __type|  { let __p = __this; if __type == ::std::any::TypeId::of::<()>() { return Some(Box::new(__p.to_any().clone())); } None },__delete: |_| pure_virtual_call(),__destroy: |_| pure_virtual_call(),call: |__this, __a0,__a1,| pure_virtual_call(),clone: |__this, | pure_virtual_call(),type_: |__this, | pure_virtual_call(),}; pub  fn call_virtual(this: LvalueRef<std___cpp2rust_callable_base_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_>, __a0: Ptr< Vec<i8> > ,__a1: AnyPtr ,) { let __f = this.as_pointer().with(|__s| __s.__vptr).get().call; __f(this, __a0,__a1,) } pub  fn clone_virtual(this: LvalueRef<Const<std___cpp2rust_callable_base_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_>>, )  -> Ptr< std___cpp2rust_callable_base_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_ > { let __f = this.const_cast().with(|__s| __s.__vptr).get().clone; __f(this, ) } pub  fn type__virtual(this: LvalueRef<Const<std___cpp2rust_callable_base_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_>>, )  -> LvalueRef<Const<std_type_info >> { let __f = this.const_cast().with(|__s| __s.__vptr).get().type_; __f(this, ) } }
impl std___cpp2rust_callable_base_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_ {  fn delete_virtual(__p: Ptr< std___cpp2rust_callable_base_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_ > ) { let __p = __p.clone(); let __f = __p.with(|__s| __s.__vptr).get().__delete; __f(__p); } }
impl std___cpp2rust_callable_base_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_ {  fn destroy_virtual(this: LvalueRef<std___cpp2rust_callable_base_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_>) { let __p = this.as_pointer(); let __p = __p.clone(); let __f = __p.with(|__s| __s.__vptr).get().__destroy; __f(__p); } }
impl std___cpp2rust_callable_base_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_ { pub  fn constructor_2(this: Ptr<Self>, _a0: LvalueRef<Const<std___cpp2rust_callable_base_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_ >>, ) { let _a0 = _a0.const_cast(); field!(this, __vptr).write(VPtr::new(&std___cpp2rust_callable_base_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_::__VTABLE_0)); } pub  fn constructor_1(this: Ptr<Self>, ) { field!(this, __vptr).write(VPtr::new(&std___cpp2rust_callable_base_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_::__VTABLE_0)); } }
impl Destructible for std___cpp2rust_callable_base_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_ { fn destroy ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); field!(this, __vptr).write(VPtr::new(&std___cpp2rust_callable_base_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_::__VTABLE_0)); }  fn delete_object(this: Ptr<Self>) { Self::delete_virtual(this) } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible)]
#[virtual_delete]
#[byte_size(16)]
pub struct std___cpp2rust_callable__lambda_at_program_virtual_machine_cpp_160_21___std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_ { #[offset(0)] #[byte_size(8)] pub __base : std___cpp2rust_callable_base_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_ , #[offset(8)] #[byte_size(1)] f_ : FnPtr<fn(Ptr< Vec<i8> > ,AnyPtr ,)> , }
impl std___cpp2rust_callable__lambda_at_program_virtual_machine_cpp_160_21___std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_ { const __VTABLE_0: std___cpp2rust_callable_base_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr__VTable = std___cpp2rust_callable_base_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr__VTable {__type: TypeInfo::of::<std___cpp2rust_callable__lambda_at_program_virtual_machine_cpp_160_21___std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_>(c"St19__cpp2rust_callableIZN8Registry3regIiZ4mainE3$_0EERS0_T0_EUlPKvE_NSt7__cxx1112basic_stringIcSt11char_traitsIcESaIcEEEJS6_EE"),__cast: |__this, __type|  { let __p = (__this).derived_ptr::<std___cpp2rust_callable__lambda_at_program_virtual_machine_cpp_160_21___std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_>(offset_of_field!(std___cpp2rust_callable__lambda_at_program_virtual_machine_cpp_160_21___std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_, __base)); if __type == ::std::any::TypeId::of::<()>() { return Some(Box::new(__p.to_any().clone())); }if __type == ::std::any::TypeId::of::<std___cpp2rust_callable__lambda_at_program_virtual_machine_cpp_160_21___std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_>() { return Some(Box::new(__p.clone())); } None },__delete: |__this|  { let __p = (__this).derived_ptr::<std___cpp2rust_callable__lambda_at_program_virtual_machine_cpp_160_21___std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_>(offset_of_field!(std___cpp2rust_callable__lambda_at_program_virtual_machine_cpp_160_21___std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_, __base)); Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));__p.delete(); },__destroy: |__this|  { let __p = (__this).derived_ptr::<std___cpp2rust_callable__lambda_at_program_virtual_machine_cpp_160_21___std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_>(offset_of_field!(std___cpp2rust_callable__lambda_at_program_virtual_machine_cpp_160_21___std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_, __base)); Destructible::destroy(ReferenceBinding::bind_lvalue(__p)) },call: |__this, __a0,__a1,|  { std___cpp2rust_callable__lambda_at_program_virtual_machine_cpp_160_21___std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_::call(LvalueRef::bind((__this.as_pointer()).derived_ptr::<std___cpp2rust_callable__lambda_at_program_virtual_machine_cpp_160_21___std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_>(offset_of_field!(std___cpp2rust_callable__lambda_at_program_virtual_machine_cpp_160_21___std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_, __base))), __a0,__a1,) },clone: |__this, |  { std___cpp2rust_callable__lambda_at_program_virtual_machine_cpp_160_21___std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_::clone(LvalueRef::bind((__this.const_cast()).derived_ptr::<std___cpp2rust_callable__lambda_at_program_virtual_machine_cpp_160_21___std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_>(offset_of_field!(std___cpp2rust_callable__lambda_at_program_virtual_machine_cpp_160_21___std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_, __base))), ) },type_: |__this, |  { std___cpp2rust_callable__lambda_at_program_virtual_machine_cpp_160_21___std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_::type_(LvalueRef::bind((__this.const_cast()).derived_ptr::<std___cpp2rust_callable__lambda_at_program_virtual_machine_cpp_160_21___std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_>(offset_of_field!(std___cpp2rust_callable__lambda_at_program_virtual_machine_cpp_160_21___std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_, __base))), ) },}; pub  fn call_virtual(this: LvalueRef<std___cpp2rust_callable__lambda_at_program_virtual_machine_cpp_160_21___std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_>, __a0: Ptr< Vec<i8> > ,__a1: AnyPtr ,) { std___cpp2rust_callable_base_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_::call_virtual(LvalueRef::bind((this.as_pointer()).map_non_null(|__p| field_ptr!(__p, __base))), __a0,__a1,) } pub  fn clone_virtual(this: LvalueRef<Const<std___cpp2rust_callable__lambda_at_program_virtual_machine_cpp_160_21___std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_>>, )  -> Ptr< std___cpp2rust_callable_base_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_ > { std___cpp2rust_callable_base_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_::clone_virtual(LvalueRef::bind((this.const_cast()).map_non_null(|__p| field_ptr!(__p, __base))), ) } pub  fn type__virtual(this: LvalueRef<Const<std___cpp2rust_callable__lambda_at_program_virtual_machine_cpp_160_21___std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_>>, )  -> LvalueRef<Const<std_type_info >> { std___cpp2rust_callable_base_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_::type__virtual(LvalueRef::bind((this.const_cast()).map_non_null(|__p| field_ptr!(__p, __base))), ) } }
impl std___cpp2rust_callable__lambda_at_program_virtual_machine_cpp_160_21___std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_ {  fn delete_virtual(__p: Ptr< std___cpp2rust_callable__lambda_at_program_virtual_machine_cpp_160_21___std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_ > ) { let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base)); let __f = __p.with(|__s| __s.__vptr).get().__delete; __f(__p); } }
impl std___cpp2rust_callable__lambda_at_program_virtual_machine_cpp_160_21___std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_ {  fn destroy_virtual(this: LvalueRef<std___cpp2rust_callable__lambda_at_program_virtual_machine_cpp_160_21___std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_>) { let __p = this.as_pointer(); let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base)); let __f = __p.with(|__s| __s.__vptr).get().__destroy; __f(__p); } }
impl std___cpp2rust_callable__lambda_at_program_virtual_machine_cpp_160_21___std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_ { pub  fn constructor_1(this: Ptr<Self>, f: LvalueRef<Const<FnPtr<fn(Ptr< Vec<i8> > ,AnyPtr ,)> >>, ) { let f = f.const_cast(); std___cpp2rust_callable_base_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_::constructor_1(field_ptr!(this, __base)) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
 } }); field!(field!(this, __base), __vptr).write(VPtr::new(&std___cpp2rust_callable__lambda_at_program_virtual_machine_cpp_160_21___std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_::__VTABLE_0)); field!(this, f_).write((*f.upgrade().deref()) .copy_from() ); } pub  fn constructor_2(this: Ptr<Self>, f: RvalueRef<FnPtr<fn(Ptr< Vec<i8> > ,AnyPtr ,)> >, ) { let f = f.as_pointer(); std___cpp2rust_callable_base_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_::constructor_1(field_ptr!(this, __base)) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
 } }); field!(field!(this, __base), __vptr).write(VPtr::new(&std___cpp2rust_callable__lambda_at_program_virtual_machine_cpp_160_21___std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_::__VTABLE_0)); field!(this, f_).write((*f.upgrade().deref()) .move_from() ); } pub fn call ( this: LvalueRef<Self> , __return: Ptr< Vec<i8> > , mut args : AnyPtr , ) { let this = this.as_pointer(); {   { ({ ((*this .upgrade().deref()) . f_ ).clone() }) .call ( __return.clone() , (args ).clone() , ) }   ;
return ;
;
} panic!("ub: non-void function does not return a value") } pub fn clone ( this: LvalueRef<Const<Self>> , ) -> Ptr< std___cpp2rust_callable_base_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_ > { let this = this.const_cast(); return ({ let __p = Ptr::alloc(<std___cpp2rust_callable__lambda_at_program_virtual_machine_cpp_160_21___std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_  as ZeroInitialization>::zero_init()); std___cpp2rust_callable__lambda_at_program_virtual_machine_cpp_160_21___std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_::constructor_1(__p.clone(), LvalueRef::bind(field_ptr!(this , f_) )) ;
__p } ).map_non_null(|__p| field_ptr!(__p, __base)) ;
} pub fn type_ ( this: LvalueRef<Const<Self>> , ) -> LvalueRef<Const<std_type_info >> { let _noexcept = ::libcc2rs::NoExcept::new(); let this = this.const_cast(); return LvalueRef ::bind ( (  { type_info_of_155 ( Ptr::<i8 >::from_string_literal(b"ZN8Registry3regIiZ4mainE3$_0EERS_T0_EUlPKvE_" ) , ) }   ).const_cast() ) ;
} pub  fn constructor_4(this: Ptr<Self>, _a0: LvalueRef<Const<std___cpp2rust_callable__lambda_at_program_virtual_machine_cpp_160_21___std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_ >>, ) { let _a0 = _a0.const_cast(); std___cpp2rust_callable_base_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_::constructor_2(field_ptr!(this, __base), LvalueRef::bind(field_ptr!(_a0 , __base) )) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
 } }); field!(field!(this, __base), __vptr).write(VPtr::new(&std___cpp2rust_callable__lambda_at_program_virtual_machine_cpp_160_21___std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_::__VTABLE_0)); field!(this, f_).write((*_a0.upgrade().deref()) . f_ .copy_from() ); } pub  fn constructor_5(this: Ptr<Self>, _a0: RvalueRef<std___cpp2rust_callable__lambda_at_program_virtual_machine_cpp_160_21___std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_ >, ) { let _a0 = _a0.as_pointer(); std___cpp2rust_callable_base_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_::constructor_2(field_ptr!(this, __base), LvalueRef::bind(field_ptr!(_a0 , __base) )) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
 } }); field!(field!(this, __base), __vptr).write(VPtr::new(&std___cpp2rust_callable__lambda_at_program_virtual_machine_cpp_160_21___std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_::__VTABLE_0)); field!(this, f_).write((*_a0.upgrade().deref()) . f_ .move_from() ); } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible)]
#[virtual_delete]
#[byte_size(16)]
pub struct std___cpp2rust_callable__lambda_at_program_virtual_machine_cpp_160_21___std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr__2 { #[offset(0)] #[byte_size(8)] pub __base : std___cpp2rust_callable_base_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_ , #[offset(8)] #[byte_size(1)] f_ : FnPtr<fn(Ptr< Vec<i8> > ,AnyPtr ,)> , }
impl std___cpp2rust_callable__lambda_at_program_virtual_machine_cpp_160_21___std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr__2 { const __VTABLE_0: std___cpp2rust_callable_base_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr__VTable = std___cpp2rust_callable_base_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr__VTable {__type: TypeInfo::of::<std___cpp2rust_callable__lambda_at_program_virtual_machine_cpp_160_21___std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr__2>(c"St19__cpp2rust_callableIZN8Registry3regINSt7__cxx1112basic_stringIcSt11char_traitsIcESaIcEEEZ4mainE3$_0EERS0_T0_EUlPKvE_S7_JSC_EE"),__cast: |__this, __type|  { let __p = (__this).derived_ptr::<std___cpp2rust_callable__lambda_at_program_virtual_machine_cpp_160_21___std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr__2>(offset_of_field!(std___cpp2rust_callable__lambda_at_program_virtual_machine_cpp_160_21___std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr__2, __base)); if __type == ::std::any::TypeId::of::<()>() { return Some(Box::new(__p.to_any().clone())); }if __type == ::std::any::TypeId::of::<std___cpp2rust_callable__lambda_at_program_virtual_machine_cpp_160_21___std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr__2>() { return Some(Box::new(__p.clone())); } None },__delete: |__this|  { let __p = (__this).derived_ptr::<std___cpp2rust_callable__lambda_at_program_virtual_machine_cpp_160_21___std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr__2>(offset_of_field!(std___cpp2rust_callable__lambda_at_program_virtual_machine_cpp_160_21___std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr__2, __base)); Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));__p.delete(); },__destroy: |__this|  { let __p = (__this).derived_ptr::<std___cpp2rust_callable__lambda_at_program_virtual_machine_cpp_160_21___std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr__2>(offset_of_field!(std___cpp2rust_callable__lambda_at_program_virtual_machine_cpp_160_21___std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr__2, __base)); Destructible::destroy(ReferenceBinding::bind_lvalue(__p)) },call: |__this, __a0,__a1,|  { std___cpp2rust_callable__lambda_at_program_virtual_machine_cpp_160_21___std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr__2::call(LvalueRef::bind((__this.as_pointer()).derived_ptr::<std___cpp2rust_callable__lambda_at_program_virtual_machine_cpp_160_21___std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr__2>(offset_of_field!(std___cpp2rust_callable__lambda_at_program_virtual_machine_cpp_160_21___std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr__2, __base))), __a0,__a1,) },clone: |__this, |  { std___cpp2rust_callable__lambda_at_program_virtual_machine_cpp_160_21___std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr__2::clone(LvalueRef::bind((__this.const_cast()).derived_ptr::<std___cpp2rust_callable__lambda_at_program_virtual_machine_cpp_160_21___std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr__2>(offset_of_field!(std___cpp2rust_callable__lambda_at_program_virtual_machine_cpp_160_21___std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr__2, __base))), ) },type_: |__this, |  { std___cpp2rust_callable__lambda_at_program_virtual_machine_cpp_160_21___std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr__2::type_(LvalueRef::bind((__this.const_cast()).derived_ptr::<std___cpp2rust_callable__lambda_at_program_virtual_machine_cpp_160_21___std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr__2>(offset_of_field!(std___cpp2rust_callable__lambda_at_program_virtual_machine_cpp_160_21___std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr__2, __base))), ) },}; pub  fn call_virtual(this: LvalueRef<std___cpp2rust_callable__lambda_at_program_virtual_machine_cpp_160_21___std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr__2>, __a0: Ptr< Vec<i8> > ,__a1: AnyPtr ,) { std___cpp2rust_callable_base_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_::call_virtual(LvalueRef::bind((this.as_pointer()).map_non_null(|__p| field_ptr!(__p, __base))), __a0,__a1,) } pub  fn clone_virtual(this: LvalueRef<Const<std___cpp2rust_callable__lambda_at_program_virtual_machine_cpp_160_21___std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr__2>>, )  -> Ptr< std___cpp2rust_callable_base_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_ > { std___cpp2rust_callable_base_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_::clone_virtual(LvalueRef::bind((this.const_cast()).map_non_null(|__p| field_ptr!(__p, __base))), ) } pub  fn type__virtual(this: LvalueRef<Const<std___cpp2rust_callable__lambda_at_program_virtual_machine_cpp_160_21___std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr__2>>, )  -> LvalueRef<Const<std_type_info >> { std___cpp2rust_callable_base_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_::type__virtual(LvalueRef::bind((this.const_cast()).map_non_null(|__p| field_ptr!(__p, __base))), ) } }
impl std___cpp2rust_callable__lambda_at_program_virtual_machine_cpp_160_21___std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr__2 {  fn delete_virtual(__p: Ptr< std___cpp2rust_callable__lambda_at_program_virtual_machine_cpp_160_21___std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr__2 > ) { let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base)); let __f = __p.with(|__s| __s.__vptr).get().__delete; __f(__p); } }
impl std___cpp2rust_callable__lambda_at_program_virtual_machine_cpp_160_21___std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr__2 {  fn destroy_virtual(this: LvalueRef<std___cpp2rust_callable__lambda_at_program_virtual_machine_cpp_160_21___std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr__2>) { let __p = this.as_pointer(); let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base)); let __f = __p.with(|__s| __s.__vptr).get().__destroy; __f(__p); } }
impl std___cpp2rust_callable__lambda_at_program_virtual_machine_cpp_160_21___std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr__2 { pub  fn constructor_1(this: Ptr<Self>, f: LvalueRef<Const<FnPtr<fn(Ptr< Vec<i8> > ,AnyPtr ,)> >>, ) { let f = f.const_cast(); std___cpp2rust_callable_base_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_::constructor_1(field_ptr!(this, __base)) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
 } }); field!(field!(this, __base), __vptr).write(VPtr::new(&std___cpp2rust_callable__lambda_at_program_virtual_machine_cpp_160_21___std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr__2::__VTABLE_0)); field!(this, f_).write((*f.upgrade().deref()) .copy_from() ); } pub  fn constructor_2(this: Ptr<Self>, f: RvalueRef<FnPtr<fn(Ptr< Vec<i8> > ,AnyPtr ,)> >, ) { let f = f.as_pointer(); std___cpp2rust_callable_base_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_::constructor_1(field_ptr!(this, __base)) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
 } }); field!(field!(this, __base), __vptr).write(VPtr::new(&std___cpp2rust_callable__lambda_at_program_virtual_machine_cpp_160_21___std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr__2::__VTABLE_0)); field!(this, f_).write((*f.upgrade().deref()) .move_from() ); } pub fn call ( this: LvalueRef<Self> , __return: Ptr< Vec<i8> > , mut args : AnyPtr , ) { let this = this.as_pointer(); {   { ({ ((*this .upgrade().deref()) . f_ ).clone() }) .call ( __return.clone() , (args ).clone() , ) }   ;
return ;
;
} panic!("ub: non-void function does not return a value") } pub fn clone ( this: LvalueRef<Const<Self>> , ) -> Ptr< std___cpp2rust_callable_base_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_ > { let this = this.const_cast(); return ({ let __p = Ptr::alloc(<std___cpp2rust_callable__lambda_at_program_virtual_machine_cpp_160_21___std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr__2  as ZeroInitialization>::zero_init()); std___cpp2rust_callable__lambda_at_program_virtual_machine_cpp_160_21___std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr__2::constructor_1(__p.clone(), LvalueRef::bind(field_ptr!(this , f_) )) ;
__p } ).map_non_null(|__p| field_ptr!(__p, __base)) ;
} pub fn type_ ( this: LvalueRef<Const<Self>> , ) -> LvalueRef<Const<std_type_info >> { let _noexcept = ::libcc2rs::NoExcept::new(); let this = this.const_cast(); return LvalueRef ::bind ( (  { type_info_of_155 ( Ptr::<i8 >::from_string_literal(b"ZN8Registry3regINSt7__cxx1112basic_stringIcSt11char_traitsIcESaIcEEEZ4mainE3$_0EERS_T0_EUlPKvE_" ) , ) }   ).const_cast() ) ;
} pub  fn constructor_4(this: Ptr<Self>, _a0: LvalueRef<Const<std___cpp2rust_callable__lambda_at_program_virtual_machine_cpp_160_21___std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr__2 >>, ) { let _a0 = _a0.const_cast(); std___cpp2rust_callable_base_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_::constructor_2(field_ptr!(this, __base), LvalueRef::bind(field_ptr!(_a0 , __base) )) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
 } }); field!(field!(this, __base), __vptr).write(VPtr::new(&std___cpp2rust_callable__lambda_at_program_virtual_machine_cpp_160_21___std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr__2::__VTABLE_0)); field!(this, f_).write((*_a0.upgrade().deref()) . f_ .copy_from() ); } pub  fn constructor_5(this: Ptr<Self>, _a0: RvalueRef<std___cpp2rust_callable__lambda_at_program_virtual_machine_cpp_160_21___std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr__2 >, ) { let _a0 = _a0.as_pointer(); std___cpp2rust_callable_base_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_::constructor_2(field_ptr!(this, __base), LvalueRef::bind(field_ptr!(_a0 , __base) )) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
 } }); field!(field!(this, __base), __vptr).write(VPtr::new(&std___cpp2rust_callable__lambda_at_program_virtual_machine_cpp_160_21___std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr__2::__VTABLE_0)); field!(this, f_).write((*_a0.upgrade().deref()) . f_ .move_from() ); } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____Op_
{}
impl std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____Op_ { pub fn key ( value: LvalueRef<Const<(Value<Vec<i8>>, Value<Op>) >>, ) -> LvalueRef<Const<Vec<i8> >> { let value = value.const_cast(); return LvalueRef ::bind ( ( *value.upgrade().deref()  ).0 .as_pointer() ) ;
} }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int_
{}
impl std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int_ { pub fn key ( value: LvalueRef<Const<(Value<Vec<i8>>, Value<i32>) >>, ) -> LvalueRef<Const<Vec<i8> >> { let value = value.const_cast(); return LvalueRef ::bind ( ( *value.upgrade().deref()  ).0 .as_pointer() ) ;
} }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std___cpp2rust_key_of_map_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr___
{}
impl std___cpp2rust_key_of_map_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr___ { pub fn key ( value: LvalueRef<Const<(Value<std_type_index>, Value<std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr__>) >>, ) -> LvalueRef<Const<std_type_index >> { let value = value.const_cast(); return LvalueRef ::bind ( ( *value.upgrade().deref()  ).0 .as_pointer() ) ;
} }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
#[byte_size(16)]
pub struct std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___ { #[offset(0)] #[byte_size(8)] pub __node_ : Ptr< std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op__ > , #[offset(8)] #[byte_size(8)] pub __allocator_ : Ptr< CxxAllocator<(Value<Vec<i8>>, Value<Op>)> > , }
impl std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___ { pub  fn constructor_1(this: Ptr<Self>, ) { this.write(<Self as Default>::default()); } pub  fn constructor_3(this: Ptr<Self>, other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___ >, ) { let other = other.as_pointer(); field!(this, __node_).write(field!(other, __node_).cloned() ); field!(this, __allocator_).write(field!(other, __allocator_).cloned() ); field!(other, __node_) .write( Ptr::<std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op__>::null() ) ;
field!(other, __allocator_) .write( Ptr::<CxxAllocator<(Value<Vec<i8>>, Value<Op>)>>::null() ) ;
} pub fn swap ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___ >, ) { let this = this.as_pointer(); let other = other.as_pointer(); let mut node : Ptr< std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op__ > = field!(this , __node_).cloned() ;
;
;
field!(this , __node_) .write( field!(other, __node_).cloned() ) ;
field!(other, __node_) .write( (node ).clone() ) ;
let mut allocator : Ptr< CxxAllocator<(Value<Vec<i8>>, Value<Op>)> > = field!(this , __allocator_).cloned() ;
;
;
field!(this , __allocator_) .write( field!(other, __allocator_).cloned() ) ;
field!(other, __allocator_) .write( (allocator ).clone() ) ;
} }
impl MoveAssignable for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___ { fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___ >, ) -> LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___ > { let this = this.as_pointer(); let other = other.as_pointer(); object!(taken, std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___::constructor_3(RvalueRef::bind((other ).clone() ))); ;
;
if   this != ( other )   {   { std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___::swap ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( taken .as_pointer() ) , ) }   ;
} return LvalueRef ::bind ( (this ).clone() ) ;
} }
impl Destructible for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___ { fn destroy ( this: LvalueRef<Self> , ) { let _noexcept = ::libcc2rs::NoExcept::new(); let this = this.as_pointer(); if ! ( ( field!(this , __node_).cloned() ).is_null() ) {   { __cpp2rust_delete_12 ( LvalueRef ::bind ( field!(this , __allocator_).cloned() ) , field!(this , __node_).cloned() , ) }   ;
} { let __p = field!(this , __allocator_).cloned() ;
if !__p.is_null() { Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone())); __p.delete(); } } ;
} }
impl Default for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___ { fn default() -> Self { { std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___ { __node_ : Ptr::<std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op__>::null() , __allocator_ : Ptr::<CxxAllocator<(Value<Vec<i8>>, Value<Op>)>>::null() , } } } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
#[byte_size(16)]
pub struct std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___ { #[offset(0)] #[byte_size(8)] pub __node_ : Ptr< std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__ > , #[offset(8)] #[byte_size(8)] pub __allocator_ : Ptr< CxxAllocator<(Value<Vec<i8>>, Value<i32>)> > , }
impl std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___ { pub  fn constructor_1(this: Ptr<Self>, ) { this.write(<Self as Default>::default()); } pub  fn constructor_3(this: Ptr<Self>, other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___ >, ) { let other = other.as_pointer(); field!(this, __node_).write(field!(other, __node_).cloned() ); field!(this, __allocator_).write(field!(other, __allocator_).cloned() ); field!(other, __node_) .write( Ptr::<std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__>::null() ) ;
field!(other, __allocator_) .write( Ptr::<CxxAllocator<(Value<Vec<i8>>, Value<i32>)>>::null() ) ;
} pub fn swap ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___ >, ) { let this = this.as_pointer(); let other = other.as_pointer(); let mut node : Ptr< std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__ > = field!(this , __node_).cloned() ;
;
;
field!(this , __node_) .write( field!(other, __node_).cloned() ) ;
field!(other, __node_) .write( (node ).clone() ) ;
let mut allocator : Ptr< CxxAllocator<(Value<Vec<i8>>, Value<i32>)> > = field!(this , __allocator_).cloned() ;
;
;
field!(this , __allocator_) .write( field!(other, __allocator_).cloned() ) ;
field!(other, __allocator_) .write( (allocator ).clone() ) ;
} }
impl MoveAssignable for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___ { fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___ >, ) -> LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___ > { let this = this.as_pointer(); let other = other.as_pointer(); object!(taken, std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___::constructor_3(RvalueRef::bind((other ).clone() ))); ;
;
if   this != ( other )   {   { std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___::swap ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( taken .as_pointer() ) , ) }   ;
} return LvalueRef ::bind ( (this ).clone() ) ;
} }
impl Destructible for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___ { fn destroy ( this: LvalueRef<Self> , ) { let _noexcept = ::libcc2rs::NoExcept::new(); let this = this.as_pointer(); if ! ( ( field!(this , __node_).cloned() ).is_null() ) {   { __cpp2rust_delete_13 ( LvalueRef ::bind ( field!(this , __allocator_).cloned() ) , field!(this , __node_).cloned() , ) }   ;
} { let __p = field!(this , __allocator_).cloned() ;
if !__p.is_null() { Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone())); __p.delete(); } } ;
} }
impl Default for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___ { fn default() -> Self { { std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___ { __node_ : Ptr::<std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__>::null() , __allocator_ : Ptr::<CxxAllocator<(Value<Vec<i8>>, Value<i32>)>>::null() , } } } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
#[byte_size(16)]
pub struct std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr______std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std_allocator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____ { #[offset(0)] #[byte_size(8)] pub __node_ : Ptr< std___cpp2rust_tree_node_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr____ > , #[offset(8)] #[byte_size(8)] pub __allocator_ : Ptr< CxxAllocator<(Value<std_type_index>, Value<std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr__>)> > , }
impl std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr______std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std_allocator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____ { pub  fn constructor_1(this: Ptr<Self>, ) { this.write(<Self as Default>::default()); } pub  fn constructor_3(this: Ptr<Self>, other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr______std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std_allocator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____ >, ) { let other = other.as_pointer(); field!(this, __node_).write(field!(other, __node_).cloned() ); field!(this, __allocator_).write(field!(other, __allocator_).cloned() ); field!(other, __node_) .write( Ptr::<std___cpp2rust_tree_node_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr____>::null() ) ;
field!(other, __allocator_) .write( Ptr::<CxxAllocator<(Value<std_type_index>, Value<std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr__>)>>::null() ) ;
} pub fn swap ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr______std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std_allocator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____ >, ) { let this = this.as_pointer(); let other = other.as_pointer(); let mut node : Ptr< std___cpp2rust_tree_node_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr____ > = field!(this , __node_).cloned() ;
;
;
field!(this , __node_) .write( field!(other, __node_).cloned() ) ;
field!(other, __node_) .write( (node ).clone() ) ;
let mut allocator : Ptr< CxxAllocator<(Value<std_type_index>, Value<std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr__>)> > = field!(this , __allocator_).cloned() ;
;
;
field!(this , __allocator_) .write( field!(other, __allocator_).cloned() ) ;
field!(other, __allocator_) .write( (allocator ).clone() ) ;
} }
impl MoveAssignable for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr______std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std_allocator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____ { fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr______std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std_allocator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____ >, ) -> LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr______std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std_allocator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____ > { let this = this.as_pointer(); let other = other.as_pointer(); object!(taken, std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr______std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std_allocator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____::constructor_3(RvalueRef::bind((other ).clone() ))); ;
;
if   this != ( other )   {   { std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr______std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std_allocator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____::swap ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( taken .as_pointer() ) , ) }   ;
} return LvalueRef ::bind ( (this ).clone() ) ;
} }
impl Destructible for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr______std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std_allocator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____ { fn destroy ( this: LvalueRef<Self> , ) { let _noexcept = ::libcc2rs::NoExcept::new(); let this = this.as_pointer(); if ! ( ( field!(this , __node_).cloned() ).is_null() ) {   { __cpp2rust_delete_14 ( LvalueRef ::bind ( field!(this , __allocator_).cloned() ) , field!(this , __node_).cloned() , ) }   ;
} { let __p = field!(this , __allocator_).cloned() ;
if !__p.is_null() { Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone())); __p.delete(); } } ;
} }
impl Default for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr______std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std_allocator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____ { fn default() -> Self { { std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr______std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std_allocator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____ { __node_ : Ptr::<std___cpp2rust_tree_node_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr____>::null() , __allocator_ : Ptr::<CxxAllocator<(Value<std_type_index>, Value<std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr__>)>>::null() , } } } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(move_assign)]
#[byte_size(32)]
pub struct std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op____ { #[offset(0)] #[byte_size(8)] pub position : std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___false_ , #[offset(8)] pub inserted : bool , #[offset(16)] #[byte_size(16)] pub node : std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___ , }
impl std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op____ { pub  fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op____ >, ) { let _a0 = _a0.as_pointer(); field!(this, position).write({ (*_a0.upgrade().deref()) . position .clone() } ); field!(this, inserted).write({ (*_a0.upgrade().deref()) . inserted  } ); std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___::constructor_3(field_ptr!(this, node), RvalueRef::bind(field_ptr!(_a0 , node) )) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, node)));
 } }); } pub  fn constructor_1(this: Ptr<Self>, ) { this.write(<Self as Default>::default()); } }
impl Default for std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op____ { fn default() -> Self { { std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op____ { position : <std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___false_ >::default() , inserted : false , node : <std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___ >::default() , } } } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(move_assign)]
#[byte_size(32)]
pub struct std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____ { #[offset(0)] #[byte_size(8)] pub position : std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_ , #[offset(8)] pub inserted : bool , #[offset(16)] #[byte_size(16)] pub node : std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___ , }
impl std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____ { pub  fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____ >, ) { let _a0 = _a0.as_pointer(); field!(this, position).write({ (*_a0.upgrade().deref()) . position .clone() } ); field!(this, inserted).write({ (*_a0.upgrade().deref()) . inserted  } ); std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___::constructor_3(field_ptr!(this, node), RvalueRef::bind(field_ptr!(_a0 , node) )) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, node)));
 } }); } pub  fn constructor_1(this: Ptr<Self>, ) { this.write(<Self as Default>::default()); } }
impl Default for std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____ { fn default() -> Self { { std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____ { position : <std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_ >::default() , inserted : false , node : <std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___ >::default() , } } } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(move_assign)]
#[byte_size(32)]
pub struct std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr______std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std_allocator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr______ { #[offset(0)] #[byte_size(8)] pub position : std___cpp2rust_tree_iterator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____false_ , #[offset(8)] pub inserted : bool , #[offset(16)] #[byte_size(16)] pub node : std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr______std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std_allocator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____ , }
impl std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr______std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std_allocator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr______ { pub  fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr______std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std_allocator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr______ >, ) { let _a0 = _a0.as_pointer(); field!(this, position).write({ (*_a0.upgrade().deref()) . position .clone() } ); field!(this, inserted).write({ (*_a0.upgrade().deref()) . inserted  } ); std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr______std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std_allocator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____::constructor_3(field_ptr!(this, node), RvalueRef::bind(field_ptr!(_a0 , node) )) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, node)));
 } }); } pub  fn constructor_1(this: Ptr<Self>, ) { this.write(<Self as Default>::default()); } }
impl Default for std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr______std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std_allocator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr______ { fn default() -> Self { { std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr______std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std_allocator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr______ { position : <std___cpp2rust_tree_iterator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____false_ >::default() , inserted : false , node : <std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr______std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std_allocator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____ >::default() , } } } }
#[derive(TypeTraits, CppRecord, Destructible)]
#[virtual_delete]
#[byte_size(120)]
pub struct std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__ {
    #[offset(0)]
    #[byte_size(64)]
    pub __base: std_basic_streambuf_char__std_char_traits_char__,
    #[offset(64)]
    mode_: std__Ios_Openmode,
    #[offset(72)]
    #[byte_size(8)]
    buffer_: Ptr<i8>,
    #[offset(80)]
    size_: usize,
    #[offset(88)]
    #[byte_size(24)]
    data_: CxxVector<i8>,
    #[offset(112)]
    #[byte_size(1)]
    allocator_: CxxAllocator<i8>,
}
impl std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__ {
    const __VTABLE_0: std_basic_streambuf_char__std_char_traits_char___VTable =
        std_basic_streambuf_char__std_char_traits_char___VTable {
            __type: TypeInfo::of::<
                std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__,
            >(c"NSt7__cxx1115basic_stringbufIcSt11char_traitsIcESaIcEEE"),
            __cast: |__this, __type| {
                let __p = (__this).derived_ptr::<std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__>(offset_of_field!(std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__, __base));
                if __type == ::std::any::TypeId::of::<()>() {
                    return Some(Box::new(__p.to_any().clone()));
                }
                if __type
                    == ::std::any::TypeId::of::<
                        std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__,
                    >()
                {
                    return Some(Box::new(__p.clone()));
                }
                None
            },
            __delete: |__this| {
                let __p = (__this).derived_ptr::<std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__>(offset_of_field!(std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__, __base));
                Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
                __p.delete();
            },
            __destroy: |__this| {
                let __p = (__this).derived_ptr::<std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__>(offset_of_field!(std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__, __base));
                Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
            },
            imbue: |__this, __a0| {
                std_basic_streambuf_char__std_char_traits_char__::imbue(
                    LvalueRef::bind(__this.as_pointer()),
                    __a0,
                )
            },
            setbuf: |__this, __a0, __a1| {
                std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__::setbuf(LvalueRef::bind((__this.as_pointer()).derived_ptr::<std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__>(offset_of_field!(std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__, __base))), __a0,__a1,)
            },
            seekoff: |__this, __a0, __a1, __a2| {
                std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__::seekoff(LvalueRef::bind((__this.as_pointer()).derived_ptr::<std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__>(offset_of_field!(std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__, __base))), __a0,__a1,__a2,)
            },
            seekpos: |__this, __a0, __a1| {
                std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__::seekpos(LvalueRef::bind((__this.as_pointer()).derived_ptr::<std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__>(offset_of_field!(std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__, __base))), __a0,__a1,)
            },
            sync: |__this| {
                std_basic_streambuf_char__std_char_traits_char__::sync(LvalueRef::bind(
                    __this.as_pointer(),
                ))
            },
            showmanyc: |__this| {
                std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__::showmanyc(LvalueRef::bind((__this.as_pointer()).derived_ptr::<std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__>(offset_of_field!(std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__, __base))), )
            },
            xsgetn: |__this, __a0, __a1| {
                std_basic_streambuf_char__std_char_traits_char__::xsgetn(
                    LvalueRef::bind(__this.as_pointer()),
                    __a0,
                    __a1,
                )
            },
            underflow: |__this| {
                std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__::underflow(LvalueRef::bind((__this.as_pointer()).derived_ptr::<std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__>(offset_of_field!(std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__, __base))), )
            },
            uflow: |__this| {
                std_basic_streambuf_char__std_char_traits_char__::uflow(LvalueRef::bind(
                    __this.as_pointer(),
                ))
            },
            pbackfail: |__this, __a0| {
                std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__::pbackfail(LvalueRef::bind((__this.as_pointer()).derived_ptr::<std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__>(offset_of_field!(std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__, __base))), __a0,)
            },
            xsputn: |__this, __a0, __a1| {
                std_basic_streambuf_char__std_char_traits_char__::xsputn(
                    LvalueRef::bind(__this.as_pointer()),
                    __a0,
                    __a1,
                )
            },
            overflow: |__this, __a0| {
                std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__::overflow(LvalueRef::bind((__this.as_pointer()).derived_ptr::<std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__>(offset_of_field!(std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__, __base))), __a0,)
            },
        };
    pub fn underflow_virtual(
        this: LvalueRef<std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__>,
    ) -> i32 {
        std_basic_streambuf_char__std_char_traits_char__::underflow_virtual(LvalueRef::bind(
            (this.as_pointer()).map_non_null(|__p| field_ptr!(__p, __base)),
        ))
    }
    pub fn showmanyc_virtual(
        this: LvalueRef<std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__>,
    ) -> isize {
        std_basic_streambuf_char__std_char_traits_char__::showmanyc_virtual(LvalueRef::bind(
            (this.as_pointer()).map_non_null(|__p| field_ptr!(__p, __base)),
        ))
    }
    pub fn pbackfail_virtual(
        this: LvalueRef<std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__>,
        __a0: i32,
    ) -> i32 {
        std_basic_streambuf_char__std_char_traits_char__::pbackfail_virtual(
            LvalueRef::bind((this.as_pointer()).map_non_null(|__p| field_ptr!(__p, __base))),
            __a0,
        )
    }
    pub fn overflow_virtual(
        this: LvalueRef<std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__>,
        __a0: i32,
    ) -> i32 {
        std_basic_streambuf_char__std_char_traits_char__::overflow_virtual(
            LvalueRef::bind((this.as_pointer()).map_non_null(|__p| field_ptr!(__p, __base))),
            __a0,
        )
    }
    pub fn setbuf_virtual(
        this: LvalueRef<std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__>,
        __a0: Ptr<i8>,
        __a1: isize,
    ) -> Ptr<std_basic_streambuf_char__std_char_traits_char__> {
        std_basic_streambuf_char__std_char_traits_char__::setbuf_virtual(
            LvalueRef::bind((this.as_pointer()).map_non_null(|__p| field_ptr!(__p, __base))),
            __a0,
            __a1,
        )
    }
    pub fn seekoff_virtual(
        this: LvalueRef<std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__>,
        __a0: i64,
        __a1: std__Ios_Seekdir,
        __a2: std__Ios_Openmode,
    ) -> std_fpos___mbstate_t_ {
        std_basic_streambuf_char__std_char_traits_char__::seekoff_virtual(
            LvalueRef::bind((this.as_pointer()).map_non_null(|__p| field_ptr!(__p, __base))),
            __a0,
            __a1,
            __a2,
        )
    }
    pub fn seekpos_virtual(
        this: LvalueRef<std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__>,
        __a0: std_fpos___mbstate_t_,
        __a1: std__Ios_Openmode,
    ) -> std_fpos___mbstate_t_ {
        std_basic_streambuf_char__std_char_traits_char__::seekpos_virtual(
            LvalueRef::bind((this.as_pointer()).map_non_null(|__p| field_ptr!(__p, __base))),
            __a0,
            __a1,
        )
    }
}
impl std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__ {
    fn delete_virtual(
        __p: Ptr<std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__>,
    ) {
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__ {
    fn destroy_virtual(
        this: LvalueRef<std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__>,
    ) {
        let __p = this.as_pointer();
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__ {
    pub fn constructor_2(this: Ptr<Self>, mut mode: std__Ios_Openmode) {
        std_basic_streambuf_char__std_char_traits_char__::constructor_1(field_ptr!(this, __base));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
        field!(field!(this, __base), __vptr).write(VPtr::new(
            &std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__::__VTABLE_0,
        ));
        field!(this, mode_).write(mode);
        field!(this, buffer_).write(Ptr::<i8>::null());
        field!(this, size_).write(0_usize);
        CxxVector::construct(field_ptr!(this, data_), ());
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, data_)));
            }
        });
        field!(this, allocator_).write(CxxAllocator::zero_init());
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, allocator_)));
            }
        });
    }
    pub fn constructor_3(
        this: Ptr<Self>,
        text: LvalueRef<Const<Vec<i8>>>,
        mut mode: std__Ios_Openmode,
    ) {
        let text = text.const_cast();
        std_basic_streambuf_char__std_char_traits_char__::constructor_1(field_ptr!(this, __base));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
        field!(field!(this, __base), __vptr).write(VPtr::new(
            &std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__::__VTABLE_0,
        ));
        field!(this, mode_).write(mode);
        field!(this, buffer_).write(Ptr::<i8>::null());
        field!(this, size_).write(0_usize);
        CxxVector::construct(field_ptr!(this, data_), ());
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, data_)));
            }
        });
        {
            basic_string_get_allocator_156(
                field_ptr!(this, allocator_),
                LvalueRef::bind((text).clone()),
            )
        };
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, allocator_)));
            }
        });
        {
            std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__::__set(
                LvalueRef::bind(this.clone()),
                text.decay(),
                { (*text.upgrade().deref()).len() - 1 },
            )
        };
    }
    pub fn str_21(this: LvalueRef<Const<Self>>, __return: Ptr<Vec<i8>>) {
        let this = this.const_cast();
        __return .write ( { let mut __tmp_101 = {   { std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__::__data_37 ( LvalueRef::bind(this.clone()) , ) }    };let mut __tmp_102 = {   { std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__::__end ( LvalueRef::bind(this.clone()) , ) }    }; let mut __v = Vec::with_capacity((__tmp_102 ) + 1); (__tmp_101 ).with_slice( __tmp_102  , |__s| __v.extend_from_slice(__s)); __v.push(0); __v } ) ;
        return;
    }
    fn underflow(this: LvalueRef<Self>) -> i32 {
        let this = this.as_pointer();
        if !({
            std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__::__has(
                LvalueRef::bind(this.clone()),
                8 as std__Ios_Openmode,
            )
        }) {
            return ({ char_traits_eof_115() }) as i32;
        }
        ({
            std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__::__update(
                LvalueRef::bind(this.clone()),
            )
        });
        if ({
            std_basic_streambuf_char__std_char_traits_char__::gptr(LvalueRef::bind(field_ptr!(
                this, __base
            )))
        }) == ({
            std_basic_streambuf_char__std_char_traits_char__::egptr(LvalueRef::bind(field_ptr!(
                this, __base
            )))
        }) {
            return ({ char_traits_eof_115() }) as i32;
        }
        return ({
            char_traits_to_int_type_117(LvalueRef::bind({
                std_basic_streambuf_char__std_char_traits_char__::gptr(LvalueRef::bind(field_ptr!(
                    this, __base
                )))
            }))
        }) as i32;
    }
    fn showmanyc(this: LvalueRef<Self>) -> isize {
        let this = this.as_pointer();
        if !({
            std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__::__has(
                LvalueRef::bind(this.clone()),
                8 as std__Ios_Openmode,
            )
        }) {
            return -1_i32 as isize;
        }
        ({
            std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__::__update(
                LvalueRef::bind(this.clone()),
            )
        });
        return (({
            std_basic_streambuf_char__std_char_traits_char__::egptr(LvalueRef::bind(field_ptr!(
                this, __base
            )))
        }) - ({
            std_basic_streambuf_char__std_char_traits_char__::gptr(LvalueRef::bind(field_ptr!(
                this, __base
            )))
        })) as i64 as isize;
    }
    fn pbackfail(this: LvalueRef<Self>, c: i32) -> i32 {
        let this = this.as_pointer();
        let c: Value<i32> = Rc::new(RefCell::new(c));
        if ({
            std_basic_streambuf_char__std_char_traits_char__::eback(LvalueRef::bind(field_ptr!(
                this, __base
            )))
        }) == ({
            std_basic_streambuf_char__std_char_traits_char__::gptr(LvalueRef::bind(field_ptr!(
                this, __base
            )))
        }) {
            return ({ char_traits_eof_115() }) as i32;
        }
        if {
            temporary!(__tmp_103: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                temporary!(__tmp_103 = Rc::new(RefCell::new(({ char_traits_eof_115() }) as i32)));
                char_traits_eq_int_type_116(
                    LvalueRef::bind(c.as_pointer()),
                    LvalueRef::bind(__tmp_103.as_pointer()),
                )
            }
        } {
            {
                std_basic_streambuf_char__std_char_traits_char__::gbump(
                    LvalueRef::bind(field_ptr!(this, __base)),
                    -1_i32,
                )
            };
            return ({ char_traits_not_eof_157(LvalueRef::bind(c.as_pointer())) }) as i32;
        }
        let mut same: bool = {
            temporary!(__tmp_104: Value<i8 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                temporary!(
                    __tmp_104 = Rc::new(RefCell::new(
                        ({ char_traits_to_char_type_119(LvalueRef::bind(c.as_pointer()),) }) as i8
                    ))
                );
                char_traits_eq_149(
                    LvalueRef::bind(__tmp_104.as_pointer()),
                    LvalueRef::bind(
                        ({
                            std_basic_streambuf_char__std_char_traits_char__::gptr(LvalueRef::bind(
                                field_ptr!(this, __base),
                            ))
                        })
                        .offset((-1_i32) as isize),
                    ),
                )
            }
        };
        if (!(same))
            && (!({
                std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__::__has(
                    LvalueRef::bind(this.clone()),
                    16 as std__Ios_Openmode,
                )
            }))
        {
            return ({ char_traits_eof_115() }) as i32;
        }
        ({
            std_basic_streambuf_char__std_char_traits_char__::gbump(
                LvalueRef::bind(field_ptr!(this, __base)),
                -1_i32,
            )
        });
        if !(same) {
            let __rhs = ({ char_traits_to_char_type_119(LvalueRef::bind(c.as_pointer())) }) as i8;
            ({
                std_basic_streambuf_char__std_char_traits_char__::gptr(LvalueRef::bind(field_ptr!(
                    this, __base
                )))
            })
            .write(__rhs);
        }
        return *c.borrow();
    }
    fn overflow(this: LvalueRef<Self>, c: i32) -> i32 {
        let this = this.as_pointer();
        let c: Value<i32> = Rc::new(RefCell::new(c));
        if !({
            std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__::__has(
                LvalueRef::bind(this.clone()),
                16 as std__Ios_Openmode,
            )
        }) {
            return ({ char_traits_eof_115() }) as i32;
        }
        if {
            temporary!(__tmp_105: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                temporary!(__tmp_105 = Rc::new(RefCell::new(({ char_traits_eof_115() }) as i32)));
                char_traits_eq_int_type_116(
                    LvalueRef::bind(c.as_pointer()),
                    LvalueRef::bind(__tmp_105.as_pointer()),
                )
            }
        } {
            return ({ char_traits_not_eof_157(LvalueRef::bind(c.as_pointer())) }) as i32;
        }
        let mut grows: bool = ({
            std_basic_streambuf_char__std_char_traits_char__::pptr(LvalueRef::bind(field_ptr!(
                this, __base
            )))
        }) == ({
            std_basic_streambuf_char__std_char_traits_char__::epptr(LvalueRef::bind(field_ptr!(
                this, __base
            )))
        });
        if grows {
            {
                std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__::__update(
                    LvalueRef::bind(this.clone()),
                )
            };
            let mut read: usize = {
                std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__::__offset(
                    {
                        std_basic_streambuf_char__std_char_traits_char__::eback(LvalueRef::bind(
                            field_ptr!(this, __base),
                        ))
                    },
                    {
                        std_basic_streambuf_char__std_char_traits_char__::gptr(LvalueRef::bind(
                            field_ptr!(this, __base),
                        ))
                    },
                )
            };
            let mut written: usize = {
                std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__::__offset(
                    {
                        std_basic_streambuf_char__std_char_traits_char__::pbase(LvalueRef::bind(
                            field_ptr!(this, __base),
                        ))
                    },
                    {
                        std_basic_streambuf_char__std_char_traits_char__::pptr(LvalueRef::bind(
                            field_ptr!(this, __base),
                        ))
                    },
                )
            };
            if !((field!(this, buffer_).cloned()).is_null()) {
                CxxVector::assign_iterators(
                    (field_ptr!(this, data_)).bind_lvalue(),
                    ((Rc::new(RefCell::new(field!(this, buffer_).cloned()))).as_pointer())
                        .bind_parameter_object(),
                    ((Rc::new(RefCell::new(
                        field!(this, buffer_)
                            .cloned()
                            .offset((field!(this, size_).read()) as isize),
                    )))
                    .as_pointer())
                    .bind_parameter_object(),
                );
                field!(this, buffer_).write(Ptr::<i8>::null());
            }
            ({
                throwing_vector_resize_158(LvalueRef::bind(field_ptr!(this, data_)), {
                    if ((*this.upgrade().deref()).data_).size() < 256_usize {
                        512_usize
                    } else {
                        (2_usize).wrapping_mul(((*this.upgrade().deref()).data_).size())
                    }
                })
            });
            {
                std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__::__set_pointers ( LvalueRef::bind(this.clone()) , read , written , )
            };
        }
        let __rhs = ({ char_traits_to_char_type_119(LvalueRef::bind(c.as_pointer())) }) as i8;
        ({
            std_basic_streambuf_char__std_char_traits_char__::pptr(LvalueRef::bind(field_ptr!(
                this, __base
            )))
        })
        .write(__rhs);
        {
            std_basic_streambuf_char__std_char_traits_char__::pbump(
                LvalueRef::bind(field_ptr!(this, __base)),
                1,
            )
        };
        if grows {
            {
                std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__::__update(
                    LvalueRef::bind(this.clone()),
                )
            };
        }
        return *c.borrow();
    }
    fn setbuf(
        this: LvalueRef<Self>,
        mut chars: Ptr<i8>,
        mut n: isize,
    ) -> Ptr<std_basic_streambuf_char__std_char_traits_char__> {
        let this = this.as_pointer();
        if (!((chars).is_null())) && (n >= 0_isize) {
            field!(this, buffer_).write((chars).clone());
            field!(this, size_).write(n as usize);
            {
                std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__::__set_pointers ( LvalueRef::bind(this.clone()) , 0_usize , 0_usize , )
            };
        }
        return field_ptr!(this, __base);
    }
    fn seekoff(
        this: LvalueRef<Self>,
        mut offset: i64,
        mut from: std__Ios_Seekdir,
        mut which: std__Ios_Openmode,
    ) -> std_fpos___mbstate_t_ {
        let this = this.as_pointer();
        let mut reads: bool = {
            std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__::__is(
                which,
                8 as std__Ios_Openmode,
            )
        };
        let mut writes: bool = {
            std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__::__is(
                which,
                16 as std__Ios_Openmode,
            )
        };
        if ((!(reads)) && (!(writes)))
            || ((reads)
                && (!({
                    std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__::__has(
                        LvalueRef::bind(this.clone()),
                        8 as std__Ios_Openmode,
                    )
                })))
            || ((writes)
                && (!({
                    std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__::__has(
                        LvalueRef::bind(this.clone()),
                        16 as std__Ios_Openmode,
                    )
                })))
            || ((reads) && (writes) && ((from as i32) == ((1 as std__Ios_Seekdir) as i32)))
        {
            return {
                let __v: Value<std_fpos___mbstate_t_> =
                    Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                std_fpos___mbstate_t_::constructor_2(__v.as_pointer(), -1_i32 as i64);
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            };
        }
        ({
            std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__::__update(
                LvalueRef::bind(this.clone()),
            )
        });
        let mut base: i64 = 0_i64;
        if (from as i32) == ((2 as std__Ios_Seekdir) as i32) {
            base = field!(this, size_).read() as i64;
        } else if (from as i32) == ((1 as std__Ios_Seekdir) as i32) {
            base = if reads {
                (({
                    std_basic_streambuf_char__std_char_traits_char__::gptr(LvalueRef::bind(
                        field_ptr!(this, __base),
                    ))
                }) - ({
                    std_basic_streambuf_char__std_char_traits_char__::eback(LvalueRef::bind(
                        field_ptr!(this, __base),
                    ))
                })) as i64
            } else {
                (({
                    std_basic_streambuf_char__std_char_traits_char__::pptr(LvalueRef::bind(
                        field_ptr!(this, __base),
                    ))
                }) - ({
                    std_basic_streambuf_char__std_char_traits_char__::pbase(LvalueRef::bind(
                        field_ptr!(this, __base),
                    ))
                })) as i64
            };
        }
        let mut target: i64 = base + offset;
        if (target < 0_i64) || (target > (field!(this, size_).read() as i64)) {
            return {
                let __v: Value<std_fpos___mbstate_t_> =
                    Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                std_fpos___mbstate_t_::constructor_2(__v.as_pointer(), -1_i32 as i64);
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            };
        }
        let mut read: usize = {
            std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__::__offset(
                {
                    std_basic_streambuf_char__std_char_traits_char__::eback(LvalueRef::bind(
                        field_ptr!(this, __base),
                    ))
                },
                {
                    std_basic_streambuf_char__std_char_traits_char__::gptr(LvalueRef::bind(
                        field_ptr!(this, __base),
                    ))
                },
            )
        };
        let mut written: usize = {
            std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__::__offset(
                {
                    std_basic_streambuf_char__std_char_traits_char__::pbase(LvalueRef::bind(
                        field_ptr!(this, __base),
                    ))
                },
                {
                    std_basic_streambuf_char__std_char_traits_char__::pptr(LvalueRef::bind(
                        field_ptr!(this, __base),
                    ))
                },
            )
        };
        {
            std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__::__set_pointers(
                LvalueRef::bind(this.clone()),
                if reads { target as usize } else { read },
                if writes { target as usize } else { written },
            )
        };
        return {
            let __v: Value<std_fpos___mbstate_t_> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std_fpos___mbstate_t_::constructor_2(__v.as_pointer(), target);
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        };
    }
    fn seekpos(
        this: LvalueRef<Self>,
        position: std_fpos___mbstate_t_,
        mut which: std__Ios_Openmode,
    ) -> std_fpos___mbstate_t_ {
        let this = this.as_pointer();
        let position: Value<std_fpos___mbstate_t_> = Rc::new(RefCell::new(position));
        return {
            std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__::seekoff_virtual(
                LvalueRef::bind(this.clone()),
                { std_fpos___mbstate_t_::to_i64(LvalueRef::bind(position.as_pointer())) },
                0 as std__Ios_Seekdir,
                which,
            )
        };
    }
    fn __is(mut mode: std__Ios_Openmode, mut bit: std__Ios_Openmode) -> bool {
        return (({ operator_bitand_72(mode, bit) }) as i32) != (((0) as std__Ios_Openmode) as i32);
    }
    fn __has(this: LvalueRef<Const<Self>>, mut bit: std__Ios_Openmode) -> bool {
        let this = this.const_cast();
        return {
            std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__::__is(
                field!(this, mode_).read(),
                bit,
            )
        };
    }
    fn __offset(mut begin: Ptr<i8>, mut next: Ptr<i8>) -> usize {
        return ((next - begin) as i64) as usize;
    }
    fn __end(this: LvalueRef<Const<Self>>) -> usize {
        let this = this.const_cast();
        let mut written: usize = {
            std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__::__offset(
                {
                    std_basic_streambuf_char__std_char_traits_char__::pbase(LvalueRef::bind(
                        field_ptr!(this, __base),
                    ))
                },
                {
                    std_basic_streambuf_char__std_char_traits_char__::pptr(LvalueRef::bind(
                        field_ptr!(this, __base),
                    ))
                },
            )
        };
        return if written > field!(this, size_).read() {
            written
        } else {
            field!(this, size_).read()
        };
    }
    fn __update(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        let mut end: usize = {
            std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__::__end(
                LvalueRef::bind(this.clone()),
            )
        };
        if end != field!(this, size_).read() {
            field!(this, size_).write(end);
        }
        if {
            std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__::__has(
                LvalueRef::bind(this.clone()),
                8 as std__Ios_Openmode,
            )
        } {
            let mut read: usize = {
                std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__::__offset(
                    {
                        std_basic_streambuf_char__std_char_traits_char__::eback(LvalueRef::bind(
                            field_ptr!(this, __base),
                        ))
                    },
                    {
                        std_basic_streambuf_char__std_char_traits_char__::gptr(LvalueRef::bind(
                            field_ptr!(this, __base),
                        ))
                    },
                )
            };
            let mut data: Ptr<i8> = {
                std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__::__data_36(
                    LvalueRef::bind(this.clone()),
                )
            };
            {
                std_basic_streambuf_char__std_char_traits_char__::setg(
                    LvalueRef::bind(field_ptr!(this, __base)),
                    (data).clone(),
                    data.offset((read) as isize),
                    data.offset((field!(this, size_).read()) as isize),
                )
            };
        }
    }
    fn __data_36(this: LvalueRef<Self>) -> Ptr<i8> {
        let this = this.as_pointer();
        return if !((field!(this, buffer_).cloned()).is_null()) {
            field!(this, buffer_).cloned()
        } else {
            { ((*this.upgrade().deref()).data_).data() }
        };
    }
    fn __data_37(this: LvalueRef<Const<Self>>) -> Ptr<i8> {
        let this = this.const_cast();
        return if !((field!(this, buffer_).cloned()).is_null()) {
            field!(this, buffer_).cloned()
        } else {
            { ((*this.upgrade().deref()).data_).data() }
        };
    }
    fn __set_pointers(this: LvalueRef<Self>, mut read: usize, mut written: usize) {
        let this = this.as_pointer();
        let mut data: Ptr<i8> = {
            std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__::__data_36(
                LvalueRef::bind(this.clone()),
            )
        };
        if {
            std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__::__has(
                LvalueRef::bind(this.clone()),
                8 as std__Ios_Openmode,
            )
        } {
            {
                std_basic_streambuf_char__std_char_traits_char__::setg(
                    LvalueRef::bind(field_ptr!(this, __base)),
                    (data).clone(),
                    data.offset((read) as isize),
                    data.offset((field!(this, size_).read()) as isize),
                )
            };
        }
        if {
            std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__::__has(
                LvalueRef::bind(this.clone()),
                16 as std__Ios_Openmode,
            )
        } {
            {
                std_basic_streambuf_char__std_char_traits_char__::setp(
                    LvalueRef::bind(field_ptr!(this, __base)),
                    (data).clone(),
                    {
                        data.offset(
                            (if !((field!(this, buffer_).cloned()).is_null()) {
                                field!(this, size_).read()
                            } else {
                                ((*this.upgrade().deref()).data_).size()
                            }) as isize,
                        )
                    },
                )
            };
            'loop_: while written > 0_usize {
                let mut count: i32 = if written > ((1 << 30) as usize) {
                    1 << 30
                } else {
                    written as i32
                };
                {
                    std_basic_streambuf_char__std_char_traits_char__::pbump(
                        LvalueRef::bind(field_ptr!(this, __base)),
                        count,
                    )
                };
                written = { (written).wrapping_sub(count as usize) };
            }
        }
    }
    fn __set(this: LvalueRef<Self>, mut chars: Ptr<i8>, mut n: usize) {
        let this = this.as_pointer();
        object!(data, CxxVector<i8>, |data| {
            temporary!(__tmp_106: Value<CxxAllocator<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                temporary!(__tmp_106 = Rc::new(RefCell::new(CxxAllocator::zero_init())));
                throwing_vector_construct_144(
                    data.clone(),
                    if n < 1_usize { 1_usize } else { n },
                    LvalueRef::bind(__tmp_106.as_pointer()),
                )
            }
        });
        {
            let mut i: usize = 0_usize;
            'loop_: while i < n {
                'for_body: {
                    ({ (*data.borrow()).element(i) }).write(elem!(chars, i).read());
                }
                i.prefix_inc();
            }
        }
        Swappable::swap(
            (field_ptr!(this, data_)).bind_lvalue(),
            (data.as_pointer()).bind_lvalue(),
        );
        field!(this, buffer_).write(Ptr::<i8>::null());
        field!(this, size_).write(n);
        {
            std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__::__set_pointers(
                LvalueRef::bind(this.clone()),
                0_usize,
                if {
                    std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__::__is(
                        field!(this, mode_).read(),
                        { operator_bitor_73(2 as std__Ios_Openmode, 1 as std__Ios_Openmode) },
                    )
                } {
                    n
                } else {
                    0_usize
                },
            )
        };
    }
}
#[derive(TypeTraits, CppRecord)]
#[byte_size(320)]
pub struct std_basic_istringstream_char__std_char_traits_char___std_allocator_char__ {
    #[offset(0)]
    #[byte_size(8)]
    pub __vbase_ptr: Ptr<std_basic_ios_char__std_char_traits_char__>,
    #[offset(8)]
    #[byte_size(88)]
    pub __vbase: VirtualBase<std_basic_ios_char__std_char_traits_char__>,
    #[offset(96)]
    #[byte_size(104)]
    pub __base: std_basic_istream_char__std_char_traits_char__,
    #[offset(200)]
    #[byte_size(120)]
    buffer_: std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__,
}
impl std_basic_istringstream_char__std_char_traits_char___std_allocator_char__ {
    const __VTABLE_0: std_ios_base_VTable = std_ios_base_VTable {
        __type: TypeInfo::of::<
            std_basic_istringstream_char__std_char_traits_char___std_allocator_char__,
        >(c"NSt7__cxx1119basic_istringstreamIcSt11char_traitsIcESaIcEEE"),
        __cast: |__this, __type| {
            let __p = VirtualBase::<std_basic_ios_char__std_char_traits_char__>::owner::<
                std_basic_istringstream_char__std_char_traits_char___std_allocator_char__,
            >(
                &(__this).derived_ptr::<std_basic_ios_char__std_char_traits_char__>(
                    offset_of_field!(std_basic_ios_char__std_char_traits_char__, __base),
                ),
            );
            if __type == ::std::any::TypeId::of::<()>() {
                return Some(Box::new(__p.to_any().clone()));
            }
            if __type
                == ::std::any::TypeId::of::<
                    std_basic_istringstream_char__std_char_traits_char___std_allocator_char__,
                >()
            {
                return Some(Box::new(__p.clone()));
            }
            if __type == ::std::any::TypeId::of::<std_basic_istream_char__std_char_traits_char__>()
            {
                return Some(Box::new(
                    (__p).map_non_null(|__p| field_ptr!(__p, __base)).clone(),
                ));
            }
            if __type == ::std::any::TypeId::of::<std_basic_ios_char__std_char_traits_char__>() {
                return Some(Box::new(
                    (__p)
                        .map_non_null(|__p| __p.with(|__s| __s.__vbase_ptr.clone()))
                        .clone(),
                ));
            }
            if __type
                == ::std::any::TypeId::of::<(
                    std_basic_istream_char__std_char_traits_char__,
                    std_basic_istringstream_char__std_char_traits_char___std_allocator_char__,
                )>()
            {
                return Some(Box::new(__p.clone()));
            }
            None
        },
        __delete: |__this| {
            let __p = VirtualBase::<std_basic_ios_char__std_char_traits_char__>::owner::<
                std_basic_istringstream_char__std_char_traits_char___std_allocator_char__,
            >(
                &(__this).derived_ptr::<std_basic_ios_char__std_char_traits_char__>(
                    offset_of_field!(std_basic_ios_char__std_char_traits_char__, __base),
                ),
            );
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
            __p.delete();
        },
        __destroy: |__this| {
            let __p = VirtualBase::<std_basic_ios_char__std_char_traits_char__>::owner::<
                std_basic_istringstream_char__std_char_traits_char___std_allocator_char__,
            >(
                &(__this).derived_ptr::<std_basic_ios_char__std_char_traits_char__>(
                    offset_of_field!(std_basic_ios_char__std_char_traits_char__, __base),
                ),
            );
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
    };
}
impl std_basic_istringstream_char__std_char_traits_char___std_allocator_char__ {
    fn delete_virtual(
        __p: Ptr<std_basic_istringstream_char__std_char_traits_char___std_allocator_char__>,
    ) {
        let __p =
            (__p).map_non_null(|__p| field_ptr!(__p.with(|__s| __s.__vbase_ptr.clone()), __base));
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl std_basic_istringstream_char__std_char_traits_char___std_allocator_char__ {
    fn destroy_virtual(
        this: LvalueRef<std_basic_istringstream_char__std_char_traits_char___std_allocator_char__>,
    ) {
        let __p = this.as_pointer();
        let __p =
            (__p).map_non_null(|__p| field_ptr!(__p.with(|__s| __s.__vbase_ptr.clone()), __base));
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl std_basic_istringstream_char__std_char_traits_char___std_allocator_char__ {
    pub fn constructor_3(
        this: Ptr<Self>,
        text: LvalueRef<Const<Vec<i8>>>,
        mut mode: std__Ios_Openmode,
    ) {
        Self::constructor_3_base(this, true, text, mode)
    }
    pub fn constructor_3_base(
        this: Ptr<Self>,
        __complete: bool,
        text: LvalueRef<Const<Vec<i8>>>,
        mut mode: std__Ios_Openmode,
    ) {
        let text = text.const_cast();
        field!(this, __vbase_ptr).write(VirtualBase::init(
            field_ptr!(this, __vbase),
            __complete,
            this.clone().with(|__s| __s.__vbase_ptr.clone()),
        ));
        if __complete {
            std_basic_ios_char__std_char_traits_char__::constructor_2(
                this.clone().with(|__s| __s.__vbase_ptr.clone()),
            );
        }
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __vbase)));
            }
        });
        (field_ptr!(field_ptr!(this, __base), __vbase_ptr))
            .write(this.clone().with(|__s| __s.__vbase_ptr.clone()));
        std_basic_istream_char__std_char_traits_char__::constructor_2_base(
            field_ptr!(this, __base),
            false,
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
        VirtualBase::set_owner(
            this.clone().with(|__s| __s.__vbase_ptr.clone()),
            this.clone(),
        );
        field!(
            field!(this.with(|__s| __s.__vbase_ptr.clone()), __base),
            __vptr
        )
        .write(VPtr::new(
            &std_basic_istringstream_char__std_char_traits_char___std_allocator_char__::__VTABLE_0,
        ));
        std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__::constructor_3(
            field_ptr!(this, buffer_),
            LvalueRef::bind((text).clone()),
            { operator_bitor_73(mode, 8 as std__Ios_Openmode) },
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, buffer_)));
            }
        });
        {
            std_basic_ios_char__std_char_traits_char__::init(
                LvalueRef::bind(field!(this, __vbase_ptr).cloned()),
                field_ptr!(field_ptr!(this, buffer_), __base),
            )
        };
    }
}
impl Destructible for std_basic_istringstream_char__std_char_traits_char___std_allocator_char__ {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        VirtualBase::set_owner(
            this.clone().with(|__s| __s.__vbase_ptr.clone()),
            this.clone(),
        );
        field!(
            field!(this.with(|__s| __s.__vbase_ptr.clone()), __base),
            __vptr
        )
        .write(VPtr::new(
            &std_basic_istringstream_char__std_char_traits_char___std_allocator_char__::__VTABLE_0,
        ));
        Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, buffer_)));
        Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
        Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __vbase)));
    }
    fn delete_object(this: Ptr<Self>) {
        Self::delete_virtual(this)
    }
}
#[derive(TypeTraits, CppRecord)]
#[byte_size(312)]
pub struct std_basic_ostringstream_char__std_char_traits_char___std_allocator_char__ {
    #[offset(0)]
    #[byte_size(8)]
    pub __vbase_ptr: Ptr<std_basic_ios_char__std_char_traits_char__>,
    #[offset(8)]
    #[byte_size(88)]
    pub __vbase: VirtualBase<std_basic_ios_char__std_char_traits_char__>,
    #[offset(96)]
    #[byte_size(96)]
    pub __base: std_basic_ostream_char__std_char_traits_char__,
    #[offset(192)]
    #[byte_size(120)]
    buffer_: std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__,
}
impl std_basic_ostringstream_char__std_char_traits_char___std_allocator_char__ {
    const __VTABLE_0: std_ios_base_VTable = std_ios_base_VTable {
        __type: TypeInfo::of::<
            std_basic_ostringstream_char__std_char_traits_char___std_allocator_char__,
        >(c"NSt7__cxx1119basic_ostringstreamIcSt11char_traitsIcESaIcEEE"),
        __cast: |__this, __type| {
            let __p = VirtualBase::<std_basic_ios_char__std_char_traits_char__>::owner::<
                std_basic_ostringstream_char__std_char_traits_char___std_allocator_char__,
            >(
                &(__this).derived_ptr::<std_basic_ios_char__std_char_traits_char__>(
                    offset_of_field!(std_basic_ios_char__std_char_traits_char__, __base),
                ),
            );
            if __type == ::std::any::TypeId::of::<()>() {
                return Some(Box::new(__p.to_any().clone()));
            }
            if __type
                == ::std::any::TypeId::of::<
                    std_basic_ostringstream_char__std_char_traits_char___std_allocator_char__,
                >()
            {
                return Some(Box::new(__p.clone()));
            }
            if __type == ::std::any::TypeId::of::<std_basic_ostream_char__std_char_traits_char__>()
            {
                return Some(Box::new(
                    (__p).map_non_null(|__p| field_ptr!(__p, __base)).clone(),
                ));
            }
            if __type == ::std::any::TypeId::of::<std_basic_ios_char__std_char_traits_char__>() {
                return Some(Box::new(
                    (__p)
                        .map_non_null(|__p| __p.with(|__s| __s.__vbase_ptr.clone()))
                        .clone(),
                ));
            }
            if __type
                == ::std::any::TypeId::of::<(
                    std_basic_ostream_char__std_char_traits_char__,
                    std_basic_ostringstream_char__std_char_traits_char___std_allocator_char__,
                )>()
            {
                return Some(Box::new(__p.clone()));
            }
            None
        },
        __delete: |__this| {
            let __p = VirtualBase::<std_basic_ios_char__std_char_traits_char__>::owner::<
                std_basic_ostringstream_char__std_char_traits_char___std_allocator_char__,
            >(
                &(__this).derived_ptr::<std_basic_ios_char__std_char_traits_char__>(
                    offset_of_field!(std_basic_ios_char__std_char_traits_char__, __base),
                ),
            );
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
            __p.delete();
        },
        __destroy: |__this| {
            let __p = VirtualBase::<std_basic_ios_char__std_char_traits_char__>::owner::<
                std_basic_ostringstream_char__std_char_traits_char___std_allocator_char__,
            >(
                &(__this).derived_ptr::<std_basic_ios_char__std_char_traits_char__>(
                    offset_of_field!(std_basic_ios_char__std_char_traits_char__, __base),
                ),
            );
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
    };
}
impl std_basic_ostringstream_char__std_char_traits_char___std_allocator_char__ {
    fn delete_virtual(
        __p: Ptr<std_basic_ostringstream_char__std_char_traits_char___std_allocator_char__>,
    ) {
        let __p =
            (__p).map_non_null(|__p| field_ptr!(__p.with(|__s| __s.__vbase_ptr.clone()), __base));
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl std_basic_ostringstream_char__std_char_traits_char___std_allocator_char__ {
    fn destroy_virtual(
        this: LvalueRef<std_basic_ostringstream_char__std_char_traits_char___std_allocator_char__>,
    ) {
        let __p = this.as_pointer();
        let __p =
            (__p).map_non_null(|__p| field_ptr!(__p.with(|__s| __s.__vbase_ptr.clone()), __base));
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl std_basic_ostringstream_char__std_char_traits_char___std_allocator_char__ {
    pub fn constructor_1(this: Ptr<Self>) {
        Self::constructor_1_base(this, true)
    }
    pub fn constructor_1_base(this: Ptr<Self>, __complete: bool) {
        field!(this, __vbase_ptr).write(VirtualBase::init(
            field_ptr!(this, __vbase),
            __complete,
            this.clone().with(|__s| __s.__vbase_ptr.clone()),
        ));
        if __complete {
            std_basic_ios_char__std_char_traits_char__::constructor_2(
                this.clone().with(|__s| __s.__vbase_ptr.clone()),
            );
        }
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __vbase)));
            }
        });
        (field_ptr!(field_ptr!(this, __base), __vbase_ptr))
            .write(this.clone().with(|__s| __s.__vbase_ptr.clone()));
        std_basic_ostream_char__std_char_traits_char__::constructor_2_base(
            field_ptr!(this, __base),
            false,
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
        VirtualBase::set_owner(
            this.clone().with(|__s| __s.__vbase_ptr.clone()),
            this.clone(),
        );
        field!(
            field!(this.with(|__s| __s.__vbase_ptr.clone()), __base),
            __vptr
        )
        .write(VPtr::new(
            &std_basic_ostringstream_char__std_char_traits_char___std_allocator_char__::__VTABLE_0,
        ));
        std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__::constructor_2(
            field_ptr!(this, buffer_),
            16 as std__Ios_Openmode,
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, buffer_)));
            }
        });
        {
            std_basic_ios_char__std_char_traits_char__::init(
                LvalueRef::bind(field!(this, __vbase_ptr).cloned()),
                field_ptr!(field_ptr!(this, buffer_), __base),
            )
        };
    }
    pub fn str_18(this: LvalueRef<Const<Self>>, __return: Ptr<Vec<i8>>) {
        let this = this.const_cast();
        {
            std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__::str_21(
                LvalueRef::bind(field_ptr!(this, buffer_)),
                __return.clone(),
            )
        };
        return;
    }
}
impl Destructible for std_basic_ostringstream_char__std_char_traits_char___std_allocator_char__ {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        VirtualBase::set_owner(
            this.clone().with(|__s| __s.__vbase_ptr.clone()),
            this.clone(),
        );
        field!(
            field!(this.with(|__s| __s.__vbase_ptr.clone()), __base),
            __vptr
        )
        .write(VPtr::new(
            &std_basic_ostringstream_char__std_char_traits_char___std_allocator_char__::__VTABLE_0,
        ));
        Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, buffer_)));
        Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
        Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __vbase)));
    }
    fn delete_object(this: Ptr<Self>) {
        Self::delete_virtual(this)
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(4)]
pub struct std___cpp2rust_set_width {
    #[offset(0)]
    pub width: i32,
}
impl std___cpp2rust_set_width {
    pub fn apply(this: LvalueRef<Const<Self>>, stream: LvalueRef<std_ios_base>) {
        let this = this.const_cast();
        let stream = stream.as_pointer();
        {
            std_ios_base::width_12(
                LvalueRef::bind((stream).clone()),
                field!(this, width).read() as isize,
            )
        };
    }
}
pub fn operator_shl_159(
    stream: LvalueRef<std_basic_ostream_char__std_char_traits_char__>,
    value: LvalueRef<Const<std___cpp2rust_set_width>>,
) -> LvalueRef<std_basic_ostream_char__std_char_traits_char__> {
    let stream = stream.as_pointer();
    let value = value.const_cast();
    {
        std___cpp2rust_set_width::apply(
            LvalueRef::bind((value).clone()),
            LvalueRef::bind(field_ptr!(field!(stream, __vbase_ptr).cloned(), __base)),
        )
    };
    return LvalueRef::bind((stream).clone());
}
pub fn setw_160(mut width: i32) -> std___cpp2rust_set_width {
    return std___cpp2rust_set_width { width: width };
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std___cpp2rust_set_fill_char_ {
    #[offset(0)]
    pub fill: i8,
}
pub fn operator_shl_161(
    out: LvalueRef<std_basic_ostream_char__std_char_traits_char__>,
    value: LvalueRef<Const<std___cpp2rust_set_fill_char_>>,
) -> LvalueRef<std_basic_ostream_char__std_char_traits_char__> {
    let out = out.as_pointer();
    let value = value.const_cast();
    {
        std_basic_ios_char__std_char_traits_char__::fill_20(
            LvalueRef::bind(field!(out, __vbase_ptr).cloned()),
            field!(value, fill).read(),
        )
    };
    return LvalueRef::bind((out).clone());
}
pub fn setfill_162(mut fill: i8) -> std___cpp2rust_set_fill_char_ {
    return std___cpp2rust_set_fill_char_ { fill: fill };
}
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[virtual_delete]
#[memberwise(copy_assign, move_assign)]
#[byte_size(80)]
pub struct std___cpp2rust_stdio_buffer_char_ {
    #[offset(0)]
    #[byte_size(64)]
    pub __base: std_basic_streambuf_char__std_char_traits_char__,
    #[offset(64)]
    #[byte_size(8)]
    file_: Ptr<CFile>,
    #[offset(72)]
    last_: i32,
}
impl std___cpp2rust_stdio_buffer_char_ {
    const __VTABLE_0: std_basic_streambuf_char__std_char_traits_char___VTable =
        std_basic_streambuf_char__std_char_traits_char___VTable {
            __type: TypeInfo::of::<std___cpp2rust_stdio_buffer_char_>(
                c"St23__cpp2rust_stdio_bufferIcE",
            ),
            __cast: |__this, __type| {
                let __p = (__this).derived_ptr::<std___cpp2rust_stdio_buffer_char_>(
                    offset_of_field!(std___cpp2rust_stdio_buffer_char_, __base),
                );
                if __type == ::std::any::TypeId::of::<()>() {
                    return Some(Box::new(__p.to_any().clone()));
                }
                if __type == ::std::any::TypeId::of::<std___cpp2rust_stdio_buffer_char_>() {
                    return Some(Box::new(__p.clone()));
                }
                None
            },
            __delete: |__this| {
                let __p = (__this).derived_ptr::<std___cpp2rust_stdio_buffer_char_>(
                    offset_of_field!(std___cpp2rust_stdio_buffer_char_, __base),
                );
                Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
                __p.delete();
            },
            __destroy: |__this| {
                let __p = (__this).derived_ptr::<std___cpp2rust_stdio_buffer_char_>(
                    offset_of_field!(std___cpp2rust_stdio_buffer_char_, __base),
                );
                Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
            },
            imbue: |__this, __a0| {
                std_basic_streambuf_char__std_char_traits_char__::imbue(
                    LvalueRef::bind(__this.as_pointer()),
                    __a0,
                )
            },
            setbuf: |__this, __a0, __a1| {
                std_basic_streambuf_char__std_char_traits_char__::setbuf(
                    LvalueRef::bind(__this.as_pointer()),
                    __a0,
                    __a1,
                )
            },
            seekoff: |__this, __a0, __a1, __a2| {
                std_basic_streambuf_char__std_char_traits_char__::seekoff(
                    LvalueRef::bind(__this.as_pointer()),
                    __a0,
                    __a1,
                    __a2,
                )
            },
            seekpos: |__this, __a0, __a1| {
                std_basic_streambuf_char__std_char_traits_char__::seekpos(
                    LvalueRef::bind(__this.as_pointer()),
                    __a0,
                    __a1,
                )
            },
            sync: |__this| {
                std___cpp2rust_stdio_buffer_char_::sync(LvalueRef::bind(
                    (__this.as_pointer()).derived_ptr::<std___cpp2rust_stdio_buffer_char_>(
                        offset_of_field!(std___cpp2rust_stdio_buffer_char_, __base),
                    ),
                ))
            },
            showmanyc: |__this| {
                std_basic_streambuf_char__std_char_traits_char__::showmanyc(LvalueRef::bind(
                    __this.as_pointer(),
                ))
            },
            xsgetn: |__this, __a0, __a1| {
                std___cpp2rust_stdio_buffer_char_::xsgetn(
                    LvalueRef::bind(
                        (__this.as_pointer()).derived_ptr::<std___cpp2rust_stdio_buffer_char_>(
                            offset_of_field!(std___cpp2rust_stdio_buffer_char_, __base),
                        ),
                    ),
                    __a0,
                    __a1,
                )
            },
            underflow: |__this| {
                std___cpp2rust_stdio_buffer_char_::underflow(LvalueRef::bind(
                    (__this.as_pointer()).derived_ptr::<std___cpp2rust_stdio_buffer_char_>(
                        offset_of_field!(std___cpp2rust_stdio_buffer_char_, __base),
                    ),
                ))
            },
            uflow: |__this| {
                std___cpp2rust_stdio_buffer_char_::uflow(LvalueRef::bind(
                    (__this.as_pointer()).derived_ptr::<std___cpp2rust_stdio_buffer_char_>(
                        offset_of_field!(std___cpp2rust_stdio_buffer_char_, __base),
                    ),
                ))
            },
            pbackfail: |__this, __a0| {
                std___cpp2rust_stdio_buffer_char_::pbackfail(
                    LvalueRef::bind(
                        (__this.as_pointer()).derived_ptr::<std___cpp2rust_stdio_buffer_char_>(
                            offset_of_field!(std___cpp2rust_stdio_buffer_char_, __base),
                        ),
                    ),
                    __a0,
                )
            },
            xsputn: |__this, __a0, __a1| {
                std___cpp2rust_stdio_buffer_char_::xsputn(
                    LvalueRef::bind(
                        (__this.as_pointer()).derived_ptr::<std___cpp2rust_stdio_buffer_char_>(
                            offset_of_field!(std___cpp2rust_stdio_buffer_char_, __base),
                        ),
                    ),
                    __a0,
                    __a1,
                )
            },
            overflow: |__this, __a0| {
                std___cpp2rust_stdio_buffer_char_::overflow(
                    LvalueRef::bind(
                        (__this.as_pointer()).derived_ptr::<std___cpp2rust_stdio_buffer_char_>(
                            offset_of_field!(std___cpp2rust_stdio_buffer_char_, __base),
                        ),
                    ),
                    __a0,
                )
            },
        };
    pub fn sync_virtual(this: LvalueRef<std___cpp2rust_stdio_buffer_char_>) -> i32 {
        std_basic_streambuf_char__std_char_traits_char__::sync_virtual(LvalueRef::bind(
            (this.as_pointer()).map_non_null(|__p| field_ptr!(__p, __base)),
        ))
    }
    pub fn xsgetn_virtual(
        this: LvalueRef<std___cpp2rust_stdio_buffer_char_>,
        __a0: Ptr<i8>,
        __a1: isize,
    ) -> isize {
        std_basic_streambuf_char__std_char_traits_char__::xsgetn_virtual(
            LvalueRef::bind((this.as_pointer()).map_non_null(|__p| field_ptr!(__p, __base))),
            __a0,
            __a1,
        )
    }
    pub fn underflow_virtual(this: LvalueRef<std___cpp2rust_stdio_buffer_char_>) -> i32 {
        std_basic_streambuf_char__std_char_traits_char__::underflow_virtual(LvalueRef::bind(
            (this.as_pointer()).map_non_null(|__p| field_ptr!(__p, __base)),
        ))
    }
    pub fn uflow_virtual(this: LvalueRef<std___cpp2rust_stdio_buffer_char_>) -> i32 {
        std_basic_streambuf_char__std_char_traits_char__::uflow_virtual(LvalueRef::bind(
            (this.as_pointer()).map_non_null(|__p| field_ptr!(__p, __base)),
        ))
    }
    pub fn pbackfail_virtual(this: LvalueRef<std___cpp2rust_stdio_buffer_char_>, __a0: i32) -> i32 {
        std_basic_streambuf_char__std_char_traits_char__::pbackfail_virtual(
            LvalueRef::bind((this.as_pointer()).map_non_null(|__p| field_ptr!(__p, __base))),
            __a0,
        )
    }
    pub fn xsputn_virtual(
        this: LvalueRef<std___cpp2rust_stdio_buffer_char_>,
        __a0: Ptr<i8>,
        __a1: isize,
    ) -> isize {
        std_basic_streambuf_char__std_char_traits_char__::xsputn_virtual(
            LvalueRef::bind((this.as_pointer()).map_non_null(|__p| field_ptr!(__p, __base))),
            __a0,
            __a1,
        )
    }
    pub fn overflow_virtual(this: LvalueRef<std___cpp2rust_stdio_buffer_char_>, __a0: i32) -> i32 {
        std_basic_streambuf_char__std_char_traits_char__::overflow_virtual(
            LvalueRef::bind((this.as_pointer()).map_non_null(|__p| field_ptr!(__p, __base))),
            __a0,
        )
    }
}
impl std___cpp2rust_stdio_buffer_char_ {
    fn delete_virtual(__p: Ptr<std___cpp2rust_stdio_buffer_char_>) {
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl std___cpp2rust_stdio_buffer_char_ {
    fn destroy_virtual(this: LvalueRef<std___cpp2rust_stdio_buffer_char_>) {
        let __p = this.as_pointer();
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl std___cpp2rust_stdio_buffer_char_ {
    pub fn constructor_1(this: Ptr<Self>, mut file: Ptr<CFile>) {
        std_basic_streambuf_char__std_char_traits_char__::constructor_1(field_ptr!(this, __base));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
        field!(field!(this, __base), __vptr)
            .write(VPtr::new(&std___cpp2rust_stdio_buffer_char_::__VTABLE_0));
        field!(this, file_).write((file).clone());
        field!(this, last_).write(-1_i32);
    }
    fn sync(this: LvalueRef<Self>) -> i32 {
        let this = this.as_pointer();
        return if libcc2rs::c_fflush(field!(this, file_).cloned()) == 0 {
            0
        } else {
            -1_i32
        };
    }
    fn xsgetn(this: LvalueRef<Self>, mut chars: Ptr<i8>, mut n: isize) -> isize {
        let this = this.as_pointer();
        let mut read: isize = (libcc2rs::c_fread(
            (chars).to_any(),
            1_usize,
            n as usize,
            field!(this, file_).cloned(),
        )) as isize;
        field!(this, last_).write(if read > 0_isize {
            ((elem!(chars, read - 1_isize).read()) as u8) as i32
        } else {
            -1_i32
        });
        return read;
    }
    fn underflow(this: LvalueRef<Self>) -> i32 {
        let this = this.as_pointer();
        let mut c: i32 = (field!(this, file_).cloned()).getc();
        return if c == (-1_i32) {
            -1_i32
        } else {
            (field!(this, file_).cloned()).with_mut(|__f| __f.ungetc(c))
        };
    }
    fn uflow(this: LvalueRef<Self>) -> i32 {
        let this = this.as_pointer();
        let __rhs = (field!(this, file_).cloned()).getc();
        field!(this, last_).write(__rhs);
        return field!(this, last_).read();
    }
    fn pbackfail(this: LvalueRef<Self>, mut c: i32) -> i32 {
        let this = this.as_pointer();
        let mut back: i32 = if c == (-1_i32) {
            field!(this, last_).read()
        } else {
            c
        };
        field!(this, last_).write(-1_i32);
        return if back == (-1_i32) {
            -1_i32
        } else {
            (field!(this, file_).cloned()).with_mut(|__f| __f.ungetc(back))
        };
    }
    fn xsputn(this: LvalueRef<Self>, mut chars: Ptr<i8>, mut n: isize) -> isize {
        let this = this.as_pointer();
        return (libcc2rs::c_fwrite(
            (chars).to_any(),
            1_usize,
            n as usize,
            field!(this, file_).cloned(),
        )) as isize;
    }
    fn overflow(this: LvalueRef<Self>, mut c: i32) -> i32 {
        let this = this.as_pointer();
        if c == (-1_i32) {
            return if libcc2rs::c_fflush(field!(this, file_).cloned()) == 0 {
                0
            } else {
                -1_i32
            };
        }
        return match (field!(this, file_).cloned()).write_stream(&[(c) as u8]) {
            1 => (c) as u8 as i32,
            _ => -1,
        };
    }
    pub fn constructor_3(
        this: Ptr<Self>,
        _a0: LvalueRef<Const<std___cpp2rust_stdio_buffer_char_>>,
    ) {
        let _a0 = _a0.const_cast();
        std_basic_streambuf_char__std_char_traits_char__::constructor_2(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
        field!(field!(this, __base), __vptr)
            .write(VPtr::new(&std___cpp2rust_stdio_buffer_char_::__VTABLE_0));
        field!(this, file_).write(field!(_a0, file_).cloned());
        field!(this, last_).write(field!(_a0, last_).read());
    }
    pub fn constructor_4(this: Ptr<Self>, _a0: RvalueRef<std___cpp2rust_stdio_buffer_char_>) {
        let _a0 = _a0.as_pointer();
        std_basic_streambuf_char__std_char_traits_char__::constructor_2(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
        field!(field!(this, __base), __vptr)
            .write(VPtr::new(&std___cpp2rust_stdio_buffer_char_::__VTABLE_0));
        field!(this, file_).write({ (*_a0.upgrade().deref()).file_.clone() });
        field!(this, last_).write({ (*_a0.upgrade().deref()).last_ });
    }
}
thread_local!(
    pub static __cpp2rust_cout_buffer_163: Value<std___cpp2rust_stdio_buffer_char_> = {
        let __static: Value<std___cpp2rust_stdio_buffer_char_> = {
            let __v: Value<std___cpp2rust_stdio_buffer_char_> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std___cpp2rust_stdio_buffer_char_::constructor_1(
                __v.as_pointer(),
                libcc2rs::c_stdout(),
            );
            __v
        };
        libcc2rs::register_static_destructor(|| {
            Destructible::destroy(ReferenceBinding::bind_lvalue(
                __cpp2rust_cout_buffer_163.with(Value::clone).as_pointer(),
            ))
        });
        __static
    };
);
thread_local!(
    pub static cout_165: Value<std_basic_ostream_char__std_char_traits_char__> = {
        let __static: Value<std_basic_ostream_char__std_char_traits_char__> = {
            let __v: Value<std_basic_ostream_char__std_char_traits_char__> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std_basic_ostream_char__std_char_traits_char__::constructor_1(
                __v.as_pointer(),
                field_ptr!(__cpp2rust_cout_buffer_163.with(|v| v.as_pointer()), __base),
            );
            __v
        };
        libcc2rs::register_static_destructor(|| {
            Destructible::destroy(ReferenceBinding::bind_lvalue(
                cout_165.with(Value::clone).as_pointer(),
            ))
        });
        __static
    };
);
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
impl std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op__ { pub  fn constructor_1_2(this: Ptr<Self>, args: LvalueRef<Const<(Value<Vec<i8>>, Value<Op>) >>, ) { let args = args.const_cast(); field!(this, __base).write(<std___cpp2rust_tree_link >::default() ); Constructor::construct( field_ptr!(this, value) , (((args ).clone()).bind_lvalue_const(),)) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, value)));
 } }); } }
impl std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op__ { pub  fn constructor_1_3(this: Ptr<Self>, args: RvalueRef<(Value<Vec<i8>>, Value<Op>) >, ) { let args = args.as_pointer(); field!(this, __base).write(<std___cpp2rust_tree_link >::default() ); Constructor::construct( field_ptr!(this, value) , (((args ).clone()).bind_rvalue(),)) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, value)));
 } }); } }
impl std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op__ { pub  fn constructor_2_1(this: Ptr<Self>, mut _a0: std___cpp2rust_mapped , key: RvalueRef<Vec<i8> >, ) { let key = key.as_pointer(); field!(this, __base).write(<std___cpp2rust_tree_link >::default() ); { ((field_ptr!(this, value)).with(|__p| __p.0.as_pointer())).write(key.with_mut(|__v: &mut Vec<i8>| __v.take_chars()) ) ;
((field_ptr!(this, value)).with(|__p| __p.1.as_pointer())).write(<Op >::default() ) ;
} ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, value)));
 } }); } }
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Destructible, CopyAssignable, MoveAssignable)]
#[byte_size(72)]
pub struct std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op__
{
    #[offset(0)]
    #[byte_size(32)]
    pub __base: std___cpp2rust_tree_link,
    #[offset(32)]
    #[byte_size(40)]
    pub value: (Value<Vec<i8>>, Value<Op>),
}
impl std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op__ { pub  fn constructor_6(this: Ptr<Self>, _a0: RvalueRef<std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op__ >, ) { let _a0 = _a0.as_pointer(); field!(this, __base).write({ (*_a0.upgrade().deref()) . __base .clone() } ); Constructor::construct( field_ptr!(this, value) , ((field_ptr!(_a0 , value) ).bind_rvalue(),)) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, value)));
 } }); } }
impl std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__ { pub  fn constructor_1_2(this: Ptr<Self>, args: LvalueRef<Const<(Value<Vec<i8>>, Value<i32>) >>, ) { let args = args.const_cast(); field!(this, __base).write(<std___cpp2rust_tree_link >::default() ); Constructor::construct( field_ptr!(this, value) , (((args ).clone()).bind_lvalue_const(),)) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, value)));
 } }); } }
impl std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__ { pub  fn constructor_1_3(this: Ptr<Self>, args: RvalueRef<(Value<Vec<i8>>, Value<i32>) >, ) { let args = args.as_pointer(); field!(this, __base).write(<std___cpp2rust_tree_link >::default() ); Constructor::construct( field_ptr!(this, value) , (((args ).clone()).bind_rvalue(),)) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, value)));
 } }); } }
impl std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__ { pub  fn constructor_2_1(this: Ptr<Self>, mut _a0: std___cpp2rust_mapped , key: RvalueRef<Vec<i8> >, ) { let key = key.as_pointer(); field!(this, __base).write(<std___cpp2rust_tree_link >::default() ); { ((field_ptr!(this, value)).with(|__p| __p.0.as_pointer())).write(key.with_mut(|__v: &mut Vec<i8>| __v.take_chars()) ) ;
((field_ptr!(this, value)).with(|__p| __p.1.as_pointer())).write(0_i32 ) ;
} ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, value)));
 } }); } }
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Destructible, CopyAssignable, MoveAssignable)]
#[byte_size(72)]
pub struct std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__
{
    #[offset(0)]
    #[byte_size(32)]
    pub __base: std___cpp2rust_tree_link,
    #[offset(32)]
    #[byte_size(40)]
    pub value: (Value<Vec<i8>>, Value<i32>),
}
impl std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__ { pub  fn constructor_6(this: Ptr<Self>, _a0: RvalueRef<std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__ >, ) { let _a0 = _a0.as_pointer(); field!(this, __base).write({ (*_a0.upgrade().deref()) . __base .clone() } ); Constructor::construct( field_ptr!(this, value) , ((field_ptr!(_a0 , value) ).bind_rvalue(),)) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, value)));
 } }); } }
impl std___cpp2rust_tree_node_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr____ { pub  fn constructor_1_2(this: Ptr<Self>, args: LvalueRef<Const<(Value<std_type_index>, Value<std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr__>) >>, ) { let args = args.const_cast(); field!(this, __base).write(<std___cpp2rust_tree_link >::default() ); Constructor::construct( field_ptr!(this, value) , (((args ).clone()).bind_lvalue_const(),)) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, value)));
 } }); } }
impl std___cpp2rust_tree_node_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr____ { pub  fn constructor_1_3(this: Ptr<Self>, args: RvalueRef<(Value<std_type_index>, Value<std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr__>) >, ) { let args = args.as_pointer(); field!(this, __base).write(<std___cpp2rust_tree_link >::default() ); Constructor::construct( field_ptr!(this, value) , (((args ).clone()).bind_rvalue(),)) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, value)));
 } }); } }
impl std___cpp2rust_tree_node_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr____ { pub  fn constructor_2_1(this: Ptr<Self>, mut _a0: std___cpp2rust_mapped , key: RvalueRef<std_type_index >, ) { let key = key.as_pointer(); field!(this, __base).write(<std___cpp2rust_tree_link >::default() ); { ((field_ptr!(this, value)).with(|__p| __p.0.as_pointer())).write(( *key.upgrade().deref()  ).clone() ) ;
((field_ptr!(this, value)).with(|__p| __p.1.as_pointer())).write(<std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr__ >::default() ) ;
} ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, value)));
 } }); } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible)]
#[byte_size(48)]
pub struct std___cpp2rust_tree_node_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr____ { #[offset(0)] #[byte_size(32)] pub __base : std___cpp2rust_tree_link , #[offset(32)] #[byte_size(16)] pub value : (Value<std_type_index>, Value<std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr__>) , }
impl std___cpp2rust_tree_node_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr____ { pub  fn constructor_5(this: Ptr<Self>, _a0: LvalueRef<Const<std___cpp2rust_tree_node_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr____ >>, ) { let _a0 = _a0.const_cast(); field!(this, __base).write(field!(_a0, __base).cloned() ); Constructor::construct( field_ptr!(this, value) , ((field_ptr!(_a0 , value) ).bind_lvalue_const(),)) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, value)));
 } }); } pub  fn constructor_6(this: Ptr<Self>, _a0: RvalueRef<std___cpp2rust_tree_node_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr____ >, ) { let _a0 = _a0.as_pointer(); field!(this, __base).write({ (*_a0.upgrade().deref()) . __base .clone() } ); Constructor::construct( field_ptr!(this, value) , ((field_ptr!(_a0 , value) ).bind_rvalue(),)) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, value)));
 } }); } }
pub fn __cpp2rust_tree_next_166(
    mut link: Ptr<std___cpp2rust_tree_link>,
) -> Ptr<std___cpp2rust_tree_link> {
    if !((field!(link, right).cloned()).is_null()) {
        link = field!(link, right).cloned();
        'loop_: while !((field!(link, left).cloned()).is_null()) {
            link = field!(link, left).cloned();
        }
        return link;
    }
    let mut parent: Ptr<std___cpp2rust_tree_link> = field!(link, parent).cloned();
    'loop_: while { (link).clone() } == { field!(parent, right).cloned() } {
        link = (parent).clone();
        parent = field!(parent, parent).cloned();
    }
    return if { field!(link, right).cloned() } != { (parent).clone() } {
        (parent).clone()
    } else {
        (link).clone()
    };
}
pub fn __cpp2rust_tree_previous_167(
    mut link: Ptr<std___cpp2rust_tree_link>,
) -> Ptr<std___cpp2rust_tree_link> {
    if (field!(link, red).read())
        && (((field!(link, parent).cloned()).is_null())
            || ({ field!(field!(link, parent).cloned(), parent).cloned() } == { (link).clone() }))
    {
        return field!(link, right).cloned();
    }
    if !((field!(link, left).cloned()).is_null()) {
        link = field!(link, left).cloned();
        'loop_: while !((field!(link, right).cloned()).is_null()) {
            link = field!(link, right).cloned();
        }
        return link;
    }
    let mut parent: Ptr<std___cpp2rust_tree_link> = field!(link, parent).cloned();
    'loop_: while { (link).clone() } == { field!(parent, left).cloned() } {
        link = (parent).clone();
        parent = field!(parent, parent).cloned();
    }
    return parent;
}
pub fn __cpp2rust_tree_replace_168(
    mut header: Ptr<std___cpp2rust_tree_link>,
    mut from: Ptr<std___cpp2rust_tree_link>,
    mut to: Ptr<std___cpp2rust_tree_link>,
) {
    let mut parent: Ptr<std___cpp2rust_tree_link> = field!(from, parent).cloned();
    if { (parent).clone() } == { (header).clone() } {
        field!(header, parent).write((to).clone());
    } else if { (from).clone() } == { field!(parent, left).cloned() } {
        field!(parent, left).write((to).clone());
    } else {
        field!(parent, right).write((to).clone());
    }
    if !((to).is_null()) {
        field!(to, parent).write((parent).clone());
    }
}
pub fn __cpp2rust_tree_rotate_left_169(
    mut header: Ptr<std___cpp2rust_tree_link>,
    mut link: Ptr<std___cpp2rust_tree_link>,
) {
    let mut up: Ptr<std___cpp2rust_tree_link> = field!(link, right).cloned();
    field!(link, right).write(field!(up, left).cloned());
    if !((field!(up, left).cloned()).is_null()) {
        field!(field!(up, left).cloned(), parent).write((link).clone());
    }
    ({ __cpp2rust_tree_replace_168((header).clone(), (link).clone(), (up).clone()) });
    field!(up, left).write((link).clone());
    field!(link, parent).write((up).clone());
}
pub fn __cpp2rust_tree_rotate_right_170(
    mut header: Ptr<std___cpp2rust_tree_link>,
    mut link: Ptr<std___cpp2rust_tree_link>,
) {
    let mut up: Ptr<std___cpp2rust_tree_link> = field!(link, left).cloned();
    field!(link, left).write(field!(up, right).cloned());
    if !((field!(up, right).cloned()).is_null()) {
        field!(field!(up, right).cloned(), parent).write((link).clone());
    }
    ({ __cpp2rust_tree_replace_168((header).clone(), (link).clone(), (up).clone()) });
    field!(up, right).write((link).clone());
    field!(link, parent).write((up).clone());
}
pub fn __cpp2rust_tree_insert_171(
    mut header: Ptr<std___cpp2rust_tree_link>,
    mut parent: Ptr<std___cpp2rust_tree_link>,
    mut left: bool,
    mut link: Ptr<std___cpp2rust_tree_link>,
) {
    field!(link, parent).write((parent).clone());
    field!(link, left).write(Ptr::<std___cpp2rust_tree_link>::null());
    field!(link, right).write(Ptr::<std___cpp2rust_tree_link>::null());
    field!(link, red).write(true);
    if { (parent).clone() } == { (header).clone() } {
        field!(header, parent).write((link).clone());
        field!(header, left).write((link).clone());
        field!(header, right).write((link).clone());
    } else if left {
        field!(parent, left).write((link).clone());
        if { (parent).clone() } == { field!(header, left).cloned() } {
            field!(header, left).write((link).clone());
        }
    } else {
        field!(parent, right).write((link).clone());
        if { (parent).clone() } == { field!(header, right).cloned() } {
            field!(header, right).write((link).clone());
        }
    }
    'loop_: while ({ (link).clone() } != { field!(header, parent).cloned() })
        && (field!(field!(link, parent).cloned(), red).read())
    {
        parent = field!(link, parent).cloned();
        let mut grandparent: Ptr<std___cpp2rust_tree_link> = field!(parent, parent).cloned();
        let mut parent_left: bool = { (parent).clone() } == { field!(grandparent, left).cloned() };
        let mut uncle: Ptr<std___cpp2rust_tree_link> = if parent_left {
            field!(grandparent, right).cloned()
        } else {
            field!(grandparent, left).cloned()
        };
        if (!((uncle).is_null())) && (field!(uncle, red).read()) {
            field!(parent, red).write(false);
            field!(uncle, red).write(false);
            field!(grandparent, red).write(true);
            link = (grandparent).clone();
            continue 'loop_;
        }
        if parent_left {
            if { (link).clone() } == { field!(parent, right).cloned() } {
                {
                    __cpp2rust_tree_rotate_left_169((header).clone(), (parent).clone())
                };
                link = (parent).clone();
                parent = field!(link, parent).cloned();
            }
            field!(parent, red).write(false);
            field!(grandparent, red).write(true);
            {
                __cpp2rust_tree_rotate_right_170((header).clone(), (grandparent).clone())
            };
        } else {
            if { (link).clone() } == { field!(parent, left).cloned() } {
                {
                    __cpp2rust_tree_rotate_right_170((header).clone(), (parent).clone())
                };
                link = (parent).clone();
                parent = field!(link, parent).cloned();
            }
            field!(parent, red).write(false);
            field!(grandparent, red).write(true);
            {
                __cpp2rust_tree_rotate_left_169((header).clone(), (grandparent).clone())
            };
        }
    }
    field!(field!(header, parent).cloned(), red).write(false);
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___false_
{
    #[offset(0)]
    #[byte_size(8)]
    pub __link_: Ptr<std___cpp2rust_tree_link>,
}
impl std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___false_ { pub  fn constructor_1(this: Ptr<Self>, ) { this.write(<Self as Default>::default()); } pub  fn constructor_2(this: Ptr<Self>, mut link: Ptr< std___cpp2rust_tree_link > , ) { field!(this, __link_).write((link ).clone() ); } pub fn operator_deref ( this: LvalueRef<Const<Self>> , ) -> LvalueRef<(Value<Vec<i8>>, Value<Op>) > { let this = this.const_cast(); return LvalueRef ::bind ( field_ptr!((field!(this , __link_).cloned() ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op__>(offset_of_field!(std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op__, __base))) , value) ) ;
} pub fn operator_arrow ( this: LvalueRef<Const<Self>> , ) -> Ptr< (Value<Vec<i8>>, Value<Op>) > { let this = this.const_cast(); return   field_ptr!((field!(this , __link_).cloned() ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op__>(offset_of_field!(std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op__, __base))) , value)   ;
} pub fn operator_inc_6 ( this: LvalueRef<Self> , ) -> LvalueRef<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___false_ > { let this = this.as_pointer(); let __rhs =   { __cpp2rust_tree_next_166 ( field!(this , __link_).cloned() , ) }   ;
field!(this , __link_) .write( __rhs ) ;
return LvalueRef ::bind ( (this ).clone() ) ;
} pub fn operator_post_inc_7 ( this: LvalueRef<Self> , mut _a0 : i32 , ) -> std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___false_ { let this = this.as_pointer(); let mut old : std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___false_ = (  * this .upgrade().deref()   ).clone() ;
;
;
let __rhs =   { __cpp2rust_tree_next_166 ( field!(this , __link_).cloned() , ) }   ;
field!(this , __link_) .write( __rhs ) ;
return old ;
} }
impl IteratorTraits for std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___false_ { type DifferenceType = isize ; type ValueType = (Value<Vec<i8>>, Value<Op>) ; type Pointer = Ptr< (Value<Vec<i8>>, Value<Op>) > ; type Reference = LvalueRef<(Value<Vec<i8>>, Value<Op>) >; type IteratorCategory = BidirectionalIteratorTag ; }
impl Default for std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___false_ { fn default() -> Self { { std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___false_ { __link_ : Ptr::<std___cpp2rust_tree_link>::null() , } } } }
impl std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___true_ { pub  fn constructor_3_1(this: Ptr<Self>, other: LvalueRef<Const<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___false_ >>, ) { let other = other.const_cast(); field!(this, __link_).write(field!(other, __link_).cloned() ); } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___true_
{
    #[offset(0)]
    #[byte_size(8)]
    pub __link_: Ptr<std___cpp2rust_tree_link>,
}
impl std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___true_ { }
impl IteratorTraits for std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___true_ { type DifferenceType = isize ; type ValueType = (Value<Vec<i8>>, Value<Op>) ; type Pointer = Ptr< (Value<Vec<i8>>, Value<Op>) > ; type Reference = LvalueRef<Const<(Value<Vec<i8>>, Value<Op>) >>; type IteratorCategory = BidirectionalIteratorTag ; }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_
{
    #[offset(0)]
    #[byte_size(8)]
    pub __link_: Ptr<std___cpp2rust_tree_link>,
}
impl std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_ { pub  fn constructor_1(this: Ptr<Self>, ) { this.write(<Self as Default>::default()); } pub  fn constructor_2(this: Ptr<Self>, mut link: Ptr< std___cpp2rust_tree_link > , ) { field!(this, __link_).write((link ).clone() ); } pub fn operator_deref ( this: LvalueRef<Const<Self>> , ) -> LvalueRef<(Value<Vec<i8>>, Value<i32>) > { let this = this.const_cast(); return LvalueRef ::bind ( field_ptr!((field!(this , __link_).cloned() ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__>(offset_of_field!(std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__, __base))) , value) ) ;
} pub fn operator_arrow ( this: LvalueRef<Const<Self>> , ) -> Ptr< (Value<Vec<i8>>, Value<i32>) > { let this = this.const_cast(); return   field_ptr!((field!(this , __link_).cloned() ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__>(offset_of_field!(std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__, __base))) , value)   ;
} pub fn operator_inc_6 ( this: LvalueRef<Self> , ) -> LvalueRef<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_ > { let this = this.as_pointer(); let __rhs =   { __cpp2rust_tree_next_166 ( field!(this , __link_).cloned() , ) }   ;
field!(this , __link_) .write( __rhs ) ;
return LvalueRef ::bind ( (this ).clone() ) ;
} pub fn operator_post_inc_7 ( this: LvalueRef<Self> , mut _a0 : i32 , ) -> std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_ { let this = this.as_pointer(); let mut old : std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_ = (  * this .upgrade().deref()   ).clone() ;
;
;
let __rhs =   { __cpp2rust_tree_next_166 ( field!(this , __link_).cloned() , ) }   ;
field!(this , __link_) .write( __rhs ) ;
return old ;
} }
impl IteratorTraits for std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_ { type DifferenceType = isize ; type ValueType = (Value<Vec<i8>>, Value<i32>) ; type Pointer = Ptr< (Value<Vec<i8>>, Value<i32>) > ; type Reference = LvalueRef<(Value<Vec<i8>>, Value<i32>) >; type IteratorCategory = BidirectionalIteratorTag ; }
impl Default for std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_ { fn default() -> Self { { std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_ { __link_ : Ptr::<std___cpp2rust_tree_link>::null() , } } } }
impl std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___true_ { pub  fn constructor_3_1(this: Ptr<Self>, other: LvalueRef<Const<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_ >>, ) { let other = other.const_cast(); field!(this, __link_).write(field!(other, __link_).cloned() ); } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___true_
{
    #[offset(0)]
    #[byte_size(8)]
    pub __link_: Ptr<std___cpp2rust_tree_link>,
}
impl std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___true_ { }
impl IteratorTraits for std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___true_ { type DifferenceType = isize ; type ValueType = (Value<Vec<i8>>, Value<i32>) ; type Pointer = Ptr< (Value<Vec<i8>>, Value<i32>) > ; type Reference = LvalueRef<Const<(Value<Vec<i8>>, Value<i32>) >>; type IteratorCategory = BidirectionalIteratorTag ; }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std___cpp2rust_tree_iterator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____false_
{
    #[offset(0)]
    #[byte_size(8)]
    pub __link_: Ptr<std___cpp2rust_tree_link>,
}
impl std___cpp2rust_tree_iterator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____false_ { pub  fn constructor_1(this: Ptr<Self>, ) { this.write(<Self as Default>::default()); } pub  fn constructor_2(this: Ptr<Self>, mut link: Ptr< std___cpp2rust_tree_link > , ) { field!(this, __link_).write((link ).clone() ); } pub fn operator_deref ( this: LvalueRef<Const<Self>> , ) -> LvalueRef<(Value<std_type_index>, Value<std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr__>) > { let this = this.const_cast(); return LvalueRef ::bind ( field_ptr!((field!(this , __link_).cloned() ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tree_node_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr____>(offset_of_field!(std___cpp2rust_tree_node_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr____, __base))) , value) ) ;
} pub fn operator_arrow ( this: LvalueRef<Const<Self>> , ) -> Ptr< (Value<std_type_index>, Value<std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr__>) > { let this = this.const_cast(); return   field_ptr!((field!(this , __link_).cloned() ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tree_node_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr____>(offset_of_field!(std___cpp2rust_tree_node_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr____, __base))) , value)   ;
} pub fn operator_inc_6 ( this: LvalueRef<Self> , ) -> LvalueRef<std___cpp2rust_tree_iterator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____false_ > { let this = this.as_pointer(); let __rhs =   { __cpp2rust_tree_next_166 ( field!(this , __link_).cloned() , ) }   ;
field!(this , __link_) .write( __rhs ) ;
return LvalueRef ::bind ( (this ).clone() ) ;
} pub fn operator_post_inc_7 ( this: LvalueRef<Self> , mut _a0 : i32 , ) -> std___cpp2rust_tree_iterator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____false_ { let this = this.as_pointer(); let mut old : std___cpp2rust_tree_iterator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____false_ = (  * this .upgrade().deref()   ).clone() ;
;
;
let __rhs =   { __cpp2rust_tree_next_166 ( field!(this , __link_).cloned() , ) }   ;
field!(this , __link_) .write( __rhs ) ;
return old ;
} }
impl IteratorTraits for std___cpp2rust_tree_iterator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____false_ { type DifferenceType = isize ; type ValueType = (Value<std_type_index>, Value<std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr__>) ; type Pointer = Ptr< (Value<std_type_index>, Value<std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr__>) > ; type Reference = LvalueRef<(Value<std_type_index>, Value<std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr__>) >; type IteratorCategory = BidirectionalIteratorTag ; }
impl Default for std___cpp2rust_tree_iterator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____false_ { fn default() -> Self { { std___cpp2rust_tree_iterator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____false_ { __link_ : Ptr::<std___cpp2rust_tree_link>::null() , } } } }
impl std___cpp2rust_tree_iterator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____true_ { pub  fn constructor_3_1(this: Ptr<Self>, other: LvalueRef<Const<std___cpp2rust_tree_iterator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____false_ >>, ) { let other = other.const_cast(); field!(this, __link_).write(field!(other, __link_).cloned() ); } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std___cpp2rust_tree_iterator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____true_
{
    #[offset(0)]
    #[byte_size(8)]
    pub __link_: Ptr<std___cpp2rust_tree_link>,
}
impl std___cpp2rust_tree_iterator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____true_ { pub  fn constructor_2(this: Ptr<Self>, mut link: Ptr< std___cpp2rust_tree_link > , ) { field!(this, __link_).write((link ).clone() ); } pub fn operator_arrow ( this: LvalueRef<Const<Self>> , ) -> Ptr< (Value<std_type_index>, Value<std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr__>) > { let this = this.const_cast(); return   field_ptr!((field!(this , __link_).cloned() ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tree_node_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr____>(offset_of_field!(std___cpp2rust_tree_node_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr____, __base))) , value)   ;
} }
impl IteratorTraits for std___cpp2rust_tree_iterator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____true_ { type DifferenceType = isize ; type ValueType = (Value<std_type_index>, Value<std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr__>) ; type Pointer = Ptr< (Value<std_type_index>, Value<std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr__>) > ; type Reference = LvalueRef<Const<(Value<std_type_index>, Value<std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr__>) >>; type IteratorCategory = BidirectionalIteratorTag ; }
pub fn operator_eq_172(
    a: LvalueRef<Const<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___false_ >>,
    b: LvalueRef<Const<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___false_ >>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return { field!(a, __link_).cloned() } == { field!(b, __link_).cloned() };
}
pub fn operator_eq_173(
    a: LvalueRef<Const<std___cpp2rust_tree_iterator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____true_ >>,
    b: LvalueRef<Const<std___cpp2rust_tree_iterator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____true_ >>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return { field!(a, __link_).cloned() } == { field!(b, __link_).cloned() };
}
pub fn operator_eq_174(
    a: LvalueRef<Const<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_ >>,
    b: LvalueRef<Const<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_ >>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return { field!(a, __link_).cloned() } == { field!(b, __link_).cloned() };
}
pub fn operator_eq_175(
    a: LvalueRef<Const<std___cpp2rust_tree_iterator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____false_ >>,
    b: LvalueRef<Const<std___cpp2rust_tree_iterator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____false_ >>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return { field!(a, __link_).cloned() } == { field!(b, __link_).cloned() };
}
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord)]
#[byte_size(24)]
pub struct std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op____true_
{
    #[offset(0)]
    #[byte_size(8)]
    header_: Ptr<std___cpp2rust_tree_link>,
    #[offset(8)]
    size_: usize,
    #[offset(16)]
    #[byte_size(1)]
    compare_: std_less_std_basic_string_char__std_char_traits_char___std_allocator_char___,
    #[offset(17)]
    #[byte_size(1)]
    allocator_: CxxAllocator<(Value<Vec<i8>>, Value<Op>)>,
}
impl std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op____true_ { pub  fn constructor_1(this: Ptr<Self>, ) { field!(this, header_).write(Ptr::alloc( <std___cpp2rust_tree_link >::default() ) ); field!(this, size_).write(0_usize ); field!(this, compare_).write(<std_less_std_basic_string_char__std_char_traits_char___std_allocator_char___ >::default() ); field!(this, allocator_).write(CxxAllocator::zero_init() ); let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, allocator_)));
 } });   { std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op____true_::__reset ( LvalueRef::bind(this.clone()) , ) }   ;
} pub  fn constructor_10(this: Ptr<Self>, other: LvalueRef<Const<std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op____true_ >>, ) { let other = other.const_cast(); field!(this, header_).write(Ptr::alloc( <std___cpp2rust_tree_link >::default() ) ); field!(this, size_).write(0_usize ); field!(this, compare_).write(field!(other, compare_).read() );   { __cpp2rust_copied_15 ( field_ptr!(this, allocator_) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) }   ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, allocator_)));
 } });   { std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op____true_::__reset ( LvalueRef::bind(this.clone()) , ) }   ;
  { std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op____true_::__copy_from ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) }   ;
} pub  fn constructor_12(this: Ptr<Self>, other: RvalueRef<std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op____true_ >, ) { let other = other.as_pointer(); field!(this, header_).write(field!(other, header_).cloned() ); field!(this, size_).write(field!(other, size_).read() ); field!(this, compare_).write(field!(other, compare_).read() ); field!(this, allocator_).write(Default::default() ); let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, allocator_)));
 } }); let __rhs = Ptr::alloc( <std___cpp2rust_tree_link >::default() ) ;
field!(other, header_) .write( __rhs ) ;
  { std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op____true_::__reset ( LvalueRef::bind((other ).clone()) , ) }   ;
} pub fn begin_18 ( this: LvalueRef<Self> , ) -> std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___false_ { let this = this.as_pointer(); return { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___false_::constructor_2(__v.as_pointer(), field!(field!(this , header_).cloned() , left).cloned() ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} pub fn end_21 ( this: LvalueRef<Self> , ) -> std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___false_ { let this = this.as_pointer(); return { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___false_::constructor_2(__v.as_pointer(), field!(this , header_).cloned() ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} pub fn clear ( this: LvalueRef<Self> , ) { let _noexcept = ::libcc2rs::NoExcept::new(); let this = this.as_pointer();   { std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op____true_::__destroy ( LvalueRef::bind(this.clone()) , field!(field!(this , header_).cloned() , parent).cloned() , ) }   ;
  { std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op____true_::__reset ( LvalueRef::bind(this.clone()) , ) }   ;
} pub fn find_56 ( this: LvalueRef<Self> , key: LvalueRef<Const<Vec<i8> >>, ) -> std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___false_ { let this = this.as_pointer(); let key = key.const_cast(); return { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___false_::constructor_2(__v.as_pointer(),   { std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op____true_::__find_83_class_std_basic_string_char_ ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (key ).clone() ) , ) }   ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} pub fn lower_bound_60 ( this: LvalueRef<Self> , key: LvalueRef<Const<Vec<i8> >>, ) -> std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___false_ { let this = this.as_pointer(); let key = key.const_cast(); return { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___false_::constructor_2(__v.as_pointer(),   { std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op____true_::__lower_bound_81_class_std_basic_string_char_ ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (key ).clone() ) , ) }   ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} fn __delete ( this: LvalueRef<Const<Self>> , mut node : Ptr< std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op__ > , ) { let this = this.const_cast();   { __cpp2rust_delete_12 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , (node ).clone() , ) }   ;
} fn __take ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op____true_ >, ) { let this = this.as_pointer(); let other = other.as_pointer(); if   { __cpp2rust_same_allocator_18 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) }   { swap((field_ptr!(this , header_) ).bind_lvalue(), (field_ptr!(other , header_) ).bind_lvalue()) ;
swap(((field_ptr!(this , size_) ).reinterpret_cast::<u64 >()).bind_lvalue(), ((field_ptr!(other , size_) ).reinterpret_cast::<u64 >()).bind_lvalue()) ;
;
return ;
;
} { let position : Value<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___false_ > = Rc::new(RefCell::new(  { std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op____true_::begin_18 ( LvalueRef::bind((other ).clone()) , ) }   )) ;
;
;
'loop_: while { temporary!(__tmp_107: Value<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));! (   { temporary!(__tmp_107 = Rc::new(RefCell::new(  { std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op____true_::end_21 ( LvalueRef::bind((other ).clone()) , ) }   ))); operator_eq_172 ( LvalueRef ::bind ( position .as_pointer() ) , LvalueRef ::bind ( __tmp_107.as_pointer() ) , ) }   ) } { 'for_body: { { temporary!(__tmp_108: Value<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));  { std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op____true_::__insert_hint ( LvalueRef::bind(this.clone()) , { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___true_::constructor_3_1(__v.as_pointer(), LvalueRef::bind(temporary!(__tmp_108 = Rc::new(RefCell::new(  { std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op____true_::end_21 ( LvalueRef::bind(this.clone()) , ) }   ))) )) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ,   { std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op____true_::__new_77_struct_std_pair_const_class_std_basic_string_char___enum_Op_ ( LvalueRef::bind(this.clone()) , RvalueRef ::bind ( (  { std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___false_ :: operator_deref ( LvalueRef::bind(position .as_pointer() ) , ) }   ).as_pointer() ) , ) }   , ) }   } ;
} std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___false_ :: operator_inc_6 ( LvalueRef::bind(position .as_pointer() ) , ) ;
} } ( { std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op____true_::clear ( LvalueRef::bind((other ).clone()) , ) } ) ;
} fn __key ( mut link : Ptr< std___cpp2rust_tree_link > , ) -> LvalueRef<Const<Vec<i8> >> { return LvalueRef ::bind ( (  { std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____Op_::key ( LvalueRef ::bind ( field_ptr!((link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op__>(offset_of_field!(std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op__, __base))) , value) ) , ) }   ).const_cast() ) ;
} fn __unique_parent ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<Vec<i8> >>, ) -> Ptr< std___cpp2rust_tree_link > { let this = this.const_cast(); let key = key.const_cast(); let mut parent : Ptr< std___cpp2rust_tree_link > = field!(this , header_).cloned() ;
;
;
let mut link : Ptr< std___cpp2rust_tree_link > = field!(field!(this , header_).cloned() , parent).cloned() ;
;
;
let mut left : bool = true ;
;
;
'loop_: while ! ( ( link ).is_null() ) { parent = (link ).clone() ;
left =   { std_less_std_basic_string_char__std_char_traits_char___std_allocator_char___ :: operator_call ( LvalueRef::bind(field_ptr!(this , compare_) ) , LvalueRef ::bind ( (key ).clone() ) , LvalueRef ::bind ( (  { std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op____true_::__key ( (link ).clone() , ) }   ).const_cast() ) , ) }   ;
link = if left { field!(link , left).cloned() } else { field!(link , right).cloned() } ;
} let mut previous : Ptr< std___cpp2rust_tree_link > = (parent ).clone() ;
;
;
if left { if  { (parent ).clone() } == { field!(field!(this , header_).cloned() , left).cloned()  }  { return parent ;
} previous =   { __cpp2rust_tree_previous_167 ( (parent ).clone() , ) }   ;
} return if   { std_less_std_basic_string_char__std_char_traits_char___std_allocator_char___ :: operator_call ( LvalueRef::bind(field_ptr!(this , compare_) ) , LvalueRef ::bind ( (  { std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op____true_::__key ( previous , ) }   ).const_cast() ) , LvalueRef ::bind ( (key ).clone() ) , ) }   { parent } else { Ptr::<std___cpp2rust_tree_link>::null() } ;
} fn __attach ( this: LvalueRef<Self> , mut parent : Ptr< std___cpp2rust_tree_link > , mut node : Ptr< std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op__ > , ) -> std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___false_ { let this = this.as_pointer(); let mut left : bool = (  { (parent ).clone() } == { field!(this , header_).cloned()  }  ) || (   { std_less_std_basic_string_char__std_char_traits_char___std_allocator_char___ :: operator_call ( LvalueRef::bind(field_ptr!(this , compare_) ) , LvalueRef ::bind ( (  { std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____Op_::key ( LvalueRef ::bind ( field_ptr!(node , value) ) , ) }   ).const_cast() ) , LvalueRef ::bind ( (  { std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op____true_::__key ( (parent ).clone() , ) }   ).const_cast() ) , ) }   ) ;
;
;
  { __cpp2rust_tree_insert_171 ( field!(this , header_).cloned() , (parent ).clone() , left , (node ).map_non_null(|__p| field_ptr!(__p, __base)) , ) }   ;
field!(this , size_) .with_mut(|__v| { __v. prefix_inc (); }) ;
return { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___false_::constructor_2(__v.as_pointer(), (node ).map_non_null(|__p| field_ptr!(__p, __base)) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} fn __insert_node ( this: LvalueRef<Self> , __return: Ptr< (Value<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___false_>, Value<bool>) > , mut node : Ptr< std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op__ > , ) { let this = this.as_pointer(); { let mut parent : Ptr< std___cpp2rust_tree_link > =   { std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op____true_::__unique_parent ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (  { std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____Op_::key ( LvalueRef ::bind ( field_ptr!(node , value) ) , ) }   ).const_cast() ) , ) }   ;
;
;
if ( parent ).is_null() { let mut position : std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___false_ =   { std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op____true_::lower_bound_60 ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (  { std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____Op_::key ( LvalueRef ::bind ( field_ptr!(node , value) ) , ) }   ).const_cast() ) , ) }   ;
;
;
  { std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op____true_::__delete ( LvalueRef::bind(this.clone()) , (node ).clone() , ) }   ;
__return .write ( (Rc::new(RefCell::new( (position ).clone() )), Rc::new(RefCell::new( false  ))) ) ;
return ;
;
} __return .write ( (Rc::new(RefCell::new(   { std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op____true_::__attach ( LvalueRef::bind(this.clone()) , (parent ).clone() , (node ).clone() , ) }    )), Rc::new(RefCell::new( true  ))) ) ;
return ;
;
} panic!("ub: non-void function does not return a value") } fn __insert_hint ( this: LvalueRef<Self> , mut hint : std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___true_ , mut node : Ptr< std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op__ > , ) -> std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___false_ { let this = this.as_pointer(); { return { temporary!(__tmp_109: Value<(Value<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___false_>, Value<bool>) > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));( *( *temporary!(__tmp_109,   { std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op____true_::__insert_node ( LvalueRef::bind(this.clone()) , __tmp_109.as_pointer() , node , ) }   ) .upgrade().deref()  ).0.borrow()  ).clone() } ;
} panic!("ub: non-void function does not return a value") } fn __reset ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); field!(field!(this , header_).cloned() , parent) .write( Ptr::<std___cpp2rust_tree_link>::null() ) ;
field!(field!(this , header_).cloned() , left) .write( field!(this , header_).cloned() ) ;
field!(field!(this , header_).cloned() , right) .write( field!(this , header_).cloned() ) ;
field!(this , size_) .write( 0_usize ) ;
} fn __destroy ( this: LvalueRef<Self> , mut link : Ptr< std___cpp2rust_tree_link > , ) { let this = this.as_pointer(); 'loop_: while ! ( ( link ).is_null() ) {   { std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op____true_::__destroy ( LvalueRef::bind(this.clone()) , field!(link , right).cloned() , ) }   ;
let mut left : Ptr< std___cpp2rust_tree_link > = field!(link , left).cloned() ;
;
;
  { std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op____true_::__delete ( LvalueRef::bind(this.clone()) , (link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op__>(offset_of_field!(std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op__, __base))) , ) }   ;
link = (left ).clone() ;
} } fn __copy ( this: LvalueRef<Self> , mut from : Ptr< std___cpp2rust_tree_link > , mut parent : Ptr< std___cpp2rust_tree_link > , ) -> Ptr< std___cpp2rust_tree_link > { let this = this.as_pointer(); let mut top : Ptr< std___cpp2rust_tree_link > = Ptr::<std___cpp2rust_tree_link>::null() ;
;
;
'loop_: while ! ( ( from ).is_null() ) { let mut link : Ptr< std___cpp2rust_tree_link > = (  { std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op____true_::__new_77_const_struct_std_pair_const_class_std_basic_string_char___enum_Op__ref ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( field_ptr!((from ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op__>(offset_of_field!(std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op__, __base))) , value) ) , ) }   ).map_non_null(|__p| field_ptr!(__p, __base)) ;
;
;
field!(link , red) .write( field!(from , red).read() ) ;
field!(link , parent) .write( (parent ).clone() ) ;
if ( top ).is_null() { top = (link ).clone() ;
} else { field!(parent , left) .write( (link ).clone() ) ;
} let __rhs =   { std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op____true_::__copy ( LvalueRef::bind(this.clone()) , field!(from , right).cloned() , (link ).clone() , ) }   ;
field!(link , right) .write( __rhs ) ;
parent = (link ).clone() ;
from = field!(from , left).cloned() ;
} return top ;
} fn __copy_from ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op____true_ >>, ) { let this = this.as_pointer(); let other = other.const_cast(); if   field!(other, size_).read() == 0_usize   { ;
return ;
;
} let __rhs =   { std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op____true_::__copy ( LvalueRef::bind(this.clone()) , field!(field!(other, header_).cloned() , parent).cloned() , field!(this , header_).cloned() , ) }   ;
field!(field!(this , header_).cloned() , parent) .write( __rhs ) ;
field!(field!(this , header_).cloned() , left) .write( field!(field!(this , header_).cloned() , parent).cloned() ) ;
'loop_: while ! ( ( field!(field!(field!(this , header_).cloned() , left).cloned() , left).cloned() ).is_null() ) { field!(field!(this , header_).cloned() , left) .write( field!(field!(field!(this , header_).cloned() , left).cloned() , left).cloned() ) ;
} field!(field!(this , header_).cloned() , right) .write( field!(field!(this , header_).cloned() , parent).cloned() ) ;
'loop_: while ! ( ( field!(field!(field!(this , header_).cloned() , right).cloned() , right).cloned() ).is_null() ) { field!(field!(this , header_).cloned() , right) .write( field!(field!(field!(this , header_).cloned() , right).cloned() , right).cloned() ) ;
} field!(this , size_) .write( field!(other, size_).read() ) ;
} fn __new_77_struct_std___cpp2rust_mapped_class_std_basic_string_char_ ( this: LvalueRef<Const<Self>> , args_0: RvalueRef<std___cpp2rust_mapped >, args_1: RvalueRef<Vec<i8> >, ) -> Ptr< std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op__ > { let this = this.const_cast(); let args_0 = args_0.as_pointer(); let args_1 = args_1.as_pointer(); return   { __cpp2rust_new_node_3 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , RvalueRef ::bind ( (args_0 ).clone() ) , RvalueRef ::bind ( (args_1 ).clone() ) , ) }   ;
} fn __new_77_const_struct_std_pair_const_class_std_basic_string_char___enum_Op__ref ( this: LvalueRef<Const<Self>> , args: LvalueRef<Const<(Value<Vec<i8>>, Value<Op>) >>, ) -> Ptr< std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op__ > { let this = this.const_cast(); let args = args.const_cast(); return   { __cpp2rust_new_node_6 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( (args ).clone() ) , ) }   ;
} fn __new_77_struct_std_pair_const_class_std_basic_string_char___enum_Op_ ( this: LvalueRef<Const<Self>> , args: RvalueRef<(Value<Vec<i8>>, Value<Op>) >, ) -> Ptr< std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op__ > { let this = this.const_cast(); let args = args.as_pointer(); return   { __cpp2rust_new_node_7 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , RvalueRef ::bind ( (args ).clone() ) , ) }   ;
} fn __lower_bound_81_class_std_basic_string_char_ ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<Vec<i8> >>, ) -> Ptr< std___cpp2rust_tree_link > { let this = this.const_cast(); let key = key.const_cast(); let mut bound : Ptr< std___cpp2rust_tree_link > = field!(this , header_).cloned() ;
;
;
let mut link : Ptr< std___cpp2rust_tree_link > = field!(field!(this , header_).cloned() , parent).cloned() ;
;
;
'loop_: while ! ( ( link ).is_null() ) { if ! (   { std_less_std_basic_string_char__std_char_traits_char___std_allocator_char___ :: operator_call ( LvalueRef::bind(field_ptr!(this , compare_) ) , LvalueRef ::bind ( (  { std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op____true_::__key ( (link ).clone() , ) }   ).const_cast() ) , LvalueRef ::bind ( (key ).clone() ) , ) }   ) { bound = (link ).clone() ;
link = field!(link , left).cloned() ;
} else { link = field!(link , right).cloned() ;
} } return bound ;
} fn __find_83_class_std_basic_string_char_ ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<Vec<i8> >>, ) -> Ptr< std___cpp2rust_tree_link > { let this = this.const_cast(); let key = key.const_cast(); let mut bound : Ptr< std___cpp2rust_tree_link > =   { std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op____true_::__lower_bound_81_class_std_basic_string_char_ ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (key ).clone() ) , ) }   ;
;
;
return if (  { (bound ).clone() } == { field!(this , header_).cloned()  }  ) || (   { std_less_std_basic_string_char__std_char_traits_char___std_allocator_char___ :: operator_call ( LvalueRef::bind(field_ptr!(this , compare_) ) , LvalueRef ::bind ( (key ).clone() ) , LvalueRef ::bind ( (  { std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op____true_::__key ( (bound ).clone() , ) }   ).const_cast() ) , ) }   ) { field!(this , header_).cloned() } else { (bound ).clone() } ;
} }
impl Destructible for std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op____true_ { fn destroy ( this: LvalueRef<Self> , ) { let _noexcept = ::libcc2rs::NoExcept::new(); let this = this.as_pointer();   { std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op____true_::__destroy ( LvalueRef::bind(this.clone()) , field!(field!(this , header_).cloned() , parent).cloned() , ) }   ;
field!(this , header_).cloned() .delete() ;
Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, allocator_)));
} }
impl CopyAssignable for std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op____true_ { fn copy_assign ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op____true_ >>, ) -> LvalueRef<std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op____true_ > { let this = this.as_pointer(); let other = other.const_cast(); if   this != ( other )   {   { std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op____true_::clear ( LvalueRef::bind(this.clone()) , ) }   ;
field!(this , compare_) .write( field!(other, compare_).read() ) ;
  { __cpp2rust_copy_allocator_27 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) }   ;
  { std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op____true_::__copy_from ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) }   ;
} return LvalueRef ::bind ( (this ).clone() ) ;
} }
impl MoveAssignable for std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op____true_ { fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op____true_ >, ) -> LvalueRef<std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op____true_ > { let this = this.as_pointer(); let other = other.as_pointer(); if   this != ( other )   {   { std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op____true_::clear ( LvalueRef::bind(this.clone()) , ) }   ;
if   { __cpp2rust_takes_memory_21 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) }   {   { __cpp2rust_move_allocator_24 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) }   ;
swap((field_ptr!(this , header_) ).bind_lvalue(), (field_ptr!(other , header_) ).bind_lvalue()) ;
swap(((field_ptr!(this , size_) ).reinterpret_cast::<u64 >()).bind_lvalue(), ((field_ptr!(other , size_) ).reinterpret_cast::<u64 >()).bind_lvalue()) ;
} else {   { std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op____true_::__take ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) }   ;
} field!(this , compare_) .write( field!(other, compare_).read() ) ;
} return LvalueRef ::bind ( (this ).clone() ) ;
} }
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord)]
#[byte_size(24)]
pub struct std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_
{
    #[offset(0)]
    #[byte_size(8)]
    header_: Ptr<std___cpp2rust_tree_link>,
    #[offset(8)]
    size_: usize,
    #[offset(16)]
    #[byte_size(1)]
    compare_: std_less_std_basic_string_char__std_char_traits_char___std_allocator_char___,
    #[offset(17)]
    #[byte_size(1)]
    allocator_: CxxAllocator<(Value<Vec<i8>>, Value<i32>)>,
}
impl std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_ { pub  fn constructor_1(this: Ptr<Self>, ) { field!(this, header_).write(Ptr::alloc( <std___cpp2rust_tree_link >::default() ) ); field!(this, size_).write(0_usize ); field!(this, compare_).write(<std_less_std_basic_string_char__std_char_traits_char___std_allocator_char___ >::default() ); field!(this, allocator_).write(CxxAllocator::zero_init() ); let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, allocator_)));
 } });   { std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_::__reset ( LvalueRef::bind(this.clone()) , ) }   ;
} pub  fn constructor_10(this: Ptr<Self>, other: LvalueRef<Const<std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_ >>, ) { let other = other.const_cast(); field!(this, header_).write(Ptr::alloc( <std___cpp2rust_tree_link >::default() ) ); field!(this, size_).write(0_usize ); field!(this, compare_).write(field!(other, compare_).read() );   { __cpp2rust_copied_16 ( field_ptr!(this, allocator_) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) }   ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, allocator_)));
 } });   { std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_::__reset ( LvalueRef::bind(this.clone()) , ) }   ;
  { std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_::__copy_from ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) }   ;
} pub  fn constructor_12(this: Ptr<Self>, other: RvalueRef<std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_ >, ) { let other = other.as_pointer(); field!(this, header_).write(field!(other, header_).cloned() ); field!(this, size_).write(field!(other, size_).read() ); field!(this, compare_).write(field!(other, compare_).read() ); field!(this, allocator_).write(Default::default() ); let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, allocator_)));
 } }); let __rhs = Ptr::alloc( <std___cpp2rust_tree_link >::default() ) ;
field!(other, header_) .write( __rhs ) ;
  { std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_::__reset ( LvalueRef::bind((other ).clone()) , ) }   ;
} pub fn begin_18 ( this: LvalueRef<Self> , ) -> std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_ { let this = this.as_pointer(); return { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_::constructor_2(__v.as_pointer(), field!(field!(this , header_).cloned() , left).cloned() ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} pub fn end_21 ( this: LvalueRef<Self> , ) -> std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_ { let this = this.as_pointer(); return { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_::constructor_2(__v.as_pointer(), field!(this , header_).cloned() ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} pub fn clear ( this: LvalueRef<Self> , ) { let _noexcept = ::libcc2rs::NoExcept::new(); let this = this.as_pointer();   { std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_::__destroy ( LvalueRef::bind(this.clone()) , field!(field!(this , header_).cloned() , parent).cloned() , ) }   ;
  { std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_::__reset ( LvalueRef::bind(this.clone()) , ) }   ;
} pub fn find_56 ( this: LvalueRef<Self> , key: LvalueRef<Const<Vec<i8> >>, ) -> std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_ { let this = this.as_pointer(); let key = key.const_cast(); return { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_::constructor_2(__v.as_pointer(),   { std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_::__find_83_class_std_basic_string_char_ ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (key ).clone() ) , ) }   ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} pub fn lower_bound_60 ( this: LvalueRef<Self> , key: LvalueRef<Const<Vec<i8> >>, ) -> std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_ { let this = this.as_pointer(); let key = key.const_cast(); return { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_::constructor_2(__v.as_pointer(),   { std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_::__lower_bound_81_class_std_basic_string_char_ ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (key ).clone() ) , ) }   ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} fn __delete ( this: LvalueRef<Const<Self>> , mut node : Ptr< std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__ > , ) { let this = this.const_cast();   { __cpp2rust_delete_13 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , (node ).clone() , ) }   ;
} fn __take ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_ >, ) { let this = this.as_pointer(); let other = other.as_pointer(); if   { __cpp2rust_same_allocator_19 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) }   { swap((field_ptr!(this , header_) ).bind_lvalue(), (field_ptr!(other , header_) ).bind_lvalue()) ;
swap(((field_ptr!(this , size_) ).reinterpret_cast::<u64 >()).bind_lvalue(), ((field_ptr!(other , size_) ).reinterpret_cast::<u64 >()).bind_lvalue()) ;
;
return ;
;
} { let position : Value<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_ > = Rc::new(RefCell::new(  { std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_::begin_18 ( LvalueRef::bind((other ).clone()) , ) }   )) ;
;
;
'loop_: while { temporary!(__tmp_110: Value<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));! (   { temporary!(__tmp_110 = Rc::new(RefCell::new(  { std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_::end_21 ( LvalueRef::bind((other ).clone()) , ) }   ))); operator_eq_174 ( LvalueRef ::bind ( position .as_pointer() ) , LvalueRef ::bind ( __tmp_110.as_pointer() ) , ) }   ) } { 'for_body: { { temporary!(__tmp_111: Value<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));  { std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_::__insert_hint ( LvalueRef::bind(this.clone()) , { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___true_::constructor_3_1(__v.as_pointer(), LvalueRef::bind(temporary!(__tmp_111 = Rc::new(RefCell::new(  { std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_::end_21 ( LvalueRef::bind(this.clone()) , ) }   ))) )) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ,   { std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_::__new_77_struct_std_pair_const_class_std_basic_string_char___int_ ( LvalueRef::bind(this.clone()) , RvalueRef ::bind ( (  { std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_ :: operator_deref ( LvalueRef::bind(position .as_pointer() ) , ) }   ).as_pointer() ) , ) }   , ) }   } ;
} std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_ :: operator_inc_6 ( LvalueRef::bind(position .as_pointer() ) , ) ;
} } ( { std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_::clear ( LvalueRef::bind((other ).clone()) , ) } ) ;
} fn __key ( mut link : Ptr< std___cpp2rust_tree_link > , ) -> LvalueRef<Const<Vec<i8> >> { return LvalueRef ::bind ( (  { std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int_::key ( LvalueRef ::bind ( field_ptr!((link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__>(offset_of_field!(std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__, __base))) , value) ) , ) }   ).const_cast() ) ;
} fn __unique_parent ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<Vec<i8> >>, ) -> Ptr< std___cpp2rust_tree_link > { let this = this.const_cast(); let key = key.const_cast(); let mut parent : Ptr< std___cpp2rust_tree_link > = field!(this , header_).cloned() ;
;
;
let mut link : Ptr< std___cpp2rust_tree_link > = field!(field!(this , header_).cloned() , parent).cloned() ;
;
;
let mut left : bool = true ;
;
;
'loop_: while ! ( ( link ).is_null() ) { parent = (link ).clone() ;
left =   { std_less_std_basic_string_char__std_char_traits_char___std_allocator_char___ :: operator_call ( LvalueRef::bind(field_ptr!(this , compare_) ) , LvalueRef ::bind ( (key ).clone() ) , LvalueRef ::bind ( (  { std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_::__key ( (link ).clone() , ) }   ).const_cast() ) , ) }   ;
link = if left { field!(link , left).cloned() } else { field!(link , right).cloned() } ;
} let mut previous : Ptr< std___cpp2rust_tree_link > = (parent ).clone() ;
;
;
if left { if  { (parent ).clone() } == { field!(field!(this , header_).cloned() , left).cloned()  }  { return parent ;
} previous =   { __cpp2rust_tree_previous_167 ( (parent ).clone() , ) }   ;
} return if   { std_less_std_basic_string_char__std_char_traits_char___std_allocator_char___ :: operator_call ( LvalueRef::bind(field_ptr!(this , compare_) ) , LvalueRef ::bind ( (  { std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_::__key ( previous , ) }   ).const_cast() ) , LvalueRef ::bind ( (key ).clone() ) , ) }   { parent } else { Ptr::<std___cpp2rust_tree_link>::null() } ;
} fn __attach ( this: LvalueRef<Self> , mut parent : Ptr< std___cpp2rust_tree_link > , mut node : Ptr< std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__ > , ) -> std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_ { let this = this.as_pointer(); let mut left : bool = (  { (parent ).clone() } == { field!(this , header_).cloned()  }  ) || (   { std_less_std_basic_string_char__std_char_traits_char___std_allocator_char___ :: operator_call ( LvalueRef::bind(field_ptr!(this , compare_) ) , LvalueRef ::bind ( (  { std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int_::key ( LvalueRef ::bind ( field_ptr!(node , value) ) , ) }   ).const_cast() ) , LvalueRef ::bind ( (  { std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_::__key ( (parent ).clone() , ) }   ).const_cast() ) , ) }   ) ;
;
;
  { __cpp2rust_tree_insert_171 ( field!(this , header_).cloned() , (parent ).clone() , left , (node ).map_non_null(|__p| field_ptr!(__p, __base)) , ) }   ;
field!(this , size_) .with_mut(|__v| { __v. prefix_inc (); }) ;
return { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_::constructor_2(__v.as_pointer(), (node ).map_non_null(|__p| field_ptr!(__p, __base)) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} fn __insert_node ( this: LvalueRef<Self> , __return: Ptr< (Value<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_>, Value<bool>) > , mut node : Ptr< std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__ > , ) { let this = this.as_pointer(); { let mut parent : Ptr< std___cpp2rust_tree_link > =   { std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_::__unique_parent ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (  { std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int_::key ( LvalueRef ::bind ( field_ptr!(node , value) ) , ) }   ).const_cast() ) , ) }   ;
;
;
if ( parent ).is_null() { let mut position : std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_ =   { std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_::lower_bound_60 ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (  { std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int_::key ( LvalueRef ::bind ( field_ptr!(node , value) ) , ) }   ).const_cast() ) , ) }   ;
;
;
  { std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_::__delete ( LvalueRef::bind(this.clone()) , (node ).clone() , ) }   ;
__return .write ( (Rc::new(RefCell::new( (position ).clone() )), Rc::new(RefCell::new( false  ))) ) ;
return ;
;
} __return .write ( (Rc::new(RefCell::new(   { std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_::__attach ( LvalueRef::bind(this.clone()) , (parent ).clone() , (node ).clone() , ) }    )), Rc::new(RefCell::new( true  ))) ) ;
return ;
;
} panic!("ub: non-void function does not return a value") } fn __insert_hint ( this: LvalueRef<Self> , mut hint : std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___true_ , mut node : Ptr< std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__ > , ) -> std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_ { let this = this.as_pointer(); { return { temporary!(__tmp_112: Value<(Value<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_>, Value<bool>) > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));( *( *temporary!(__tmp_112,   { std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_::__insert_node ( LvalueRef::bind(this.clone()) , __tmp_112.as_pointer() , node , ) }   ) .upgrade().deref()  ).0.borrow()  ).clone() } ;
} panic!("ub: non-void function does not return a value") } fn __reset ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); field!(field!(this , header_).cloned() , parent) .write( Ptr::<std___cpp2rust_tree_link>::null() ) ;
field!(field!(this , header_).cloned() , left) .write( field!(this , header_).cloned() ) ;
field!(field!(this , header_).cloned() , right) .write( field!(this , header_).cloned() ) ;
field!(this , size_) .write( 0_usize ) ;
} fn __destroy ( this: LvalueRef<Self> , mut link : Ptr< std___cpp2rust_tree_link > , ) { let this = this.as_pointer(); 'loop_: while ! ( ( link ).is_null() ) {   { std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_::__destroy ( LvalueRef::bind(this.clone()) , field!(link , right).cloned() , ) }   ;
let mut left : Ptr< std___cpp2rust_tree_link > = field!(link , left).cloned() ;
;
;
  { std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_::__delete ( LvalueRef::bind(this.clone()) , (link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__>(offset_of_field!(std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__, __base))) , ) }   ;
link = (left ).clone() ;
} } fn __copy ( this: LvalueRef<Self> , mut from : Ptr< std___cpp2rust_tree_link > , mut parent : Ptr< std___cpp2rust_tree_link > , ) -> Ptr< std___cpp2rust_tree_link > { let this = this.as_pointer(); let mut top : Ptr< std___cpp2rust_tree_link > = Ptr::<std___cpp2rust_tree_link>::null() ;
;
;
'loop_: while ! ( ( from ).is_null() ) { let mut link : Ptr< std___cpp2rust_tree_link > = (  { std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_::__new_77_const_struct_std_pair_const_class_std_basic_string_char___int__ref ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( field_ptr!((from ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__>(offset_of_field!(std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__, __base))) , value) ) , ) }   ).map_non_null(|__p| field_ptr!(__p, __base)) ;
;
;
field!(link , red) .write( field!(from , red).read() ) ;
field!(link , parent) .write( (parent ).clone() ) ;
if ( top ).is_null() { top = (link ).clone() ;
} else { field!(parent , left) .write( (link ).clone() ) ;
} let __rhs =   { std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_::__copy ( LvalueRef::bind(this.clone()) , field!(from , right).cloned() , (link ).clone() , ) }   ;
field!(link , right) .write( __rhs ) ;
parent = (link ).clone() ;
from = field!(from , left).cloned() ;
} return top ;
} fn __copy_from ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_ >>, ) { let this = this.as_pointer(); let other = other.const_cast(); if   field!(other, size_).read() == 0_usize   { ;
return ;
;
} let __rhs =   { std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_::__copy ( LvalueRef::bind(this.clone()) , field!(field!(other, header_).cloned() , parent).cloned() , field!(this , header_).cloned() , ) }   ;
field!(field!(this , header_).cloned() , parent) .write( __rhs ) ;
field!(field!(this , header_).cloned() , left) .write( field!(field!(this , header_).cloned() , parent).cloned() ) ;
'loop_: while ! ( ( field!(field!(field!(this , header_).cloned() , left).cloned() , left).cloned() ).is_null() ) { field!(field!(this , header_).cloned() , left) .write( field!(field!(field!(this , header_).cloned() , left).cloned() , left).cloned() ) ;
} field!(field!(this , header_).cloned() , right) .write( field!(field!(this , header_).cloned() , parent).cloned() ) ;
'loop_: while ! ( ( field!(field!(field!(this , header_).cloned() , right).cloned() , right).cloned() ).is_null() ) { field!(field!(this , header_).cloned() , right) .write( field!(field!(field!(this , header_).cloned() , right).cloned() , right).cloned() ) ;
} field!(this , size_) .write( field!(other, size_).read() ) ;
} fn __new_77_struct_std___cpp2rust_mapped_class_std_basic_string_char_ ( this: LvalueRef<Const<Self>> , args_0: RvalueRef<std___cpp2rust_mapped >, args_1: RvalueRef<Vec<i8> >, ) -> Ptr< std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__ > { let this = this.const_cast(); let args_0 = args_0.as_pointer(); let args_1 = args_1.as_pointer(); return   { __cpp2rust_new_node_4 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , RvalueRef ::bind ( (args_0 ).clone() ) , RvalueRef ::bind ( (args_1 ).clone() ) , ) }   ;
} fn __new_77_const_struct_std_pair_const_class_std_basic_string_char___int__ref ( this: LvalueRef<Const<Self>> , args: LvalueRef<Const<(Value<Vec<i8>>, Value<i32>) >>, ) -> Ptr< std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__ > { let this = this.const_cast(); let args = args.const_cast(); return   { __cpp2rust_new_node_8 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( (args ).clone() ) , ) }   ;
} fn __new_77_struct_std_pair_const_class_std_basic_string_char___int_ ( this: LvalueRef<Const<Self>> , args: RvalueRef<(Value<Vec<i8>>, Value<i32>) >, ) -> Ptr< std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__ > { let this = this.const_cast(); let args = args.as_pointer(); return   { __cpp2rust_new_node_9 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , RvalueRef ::bind ( (args ).clone() ) , ) }   ;
} fn __lower_bound_81_class_std_basic_string_char_ ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<Vec<i8> >>, ) -> Ptr< std___cpp2rust_tree_link > { let this = this.const_cast(); let key = key.const_cast(); let mut bound : Ptr< std___cpp2rust_tree_link > = field!(this , header_).cloned() ;
;
;
let mut link : Ptr< std___cpp2rust_tree_link > = field!(field!(this , header_).cloned() , parent).cloned() ;
;
;
'loop_: while ! ( ( link ).is_null() ) { if ! (   { std_less_std_basic_string_char__std_char_traits_char___std_allocator_char___ :: operator_call ( LvalueRef::bind(field_ptr!(this , compare_) ) , LvalueRef ::bind ( (  { std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_::__key ( (link ).clone() , ) }   ).const_cast() ) , LvalueRef ::bind ( (key ).clone() ) , ) }   ) { bound = (link ).clone() ;
link = field!(link , left).cloned() ;
} else { link = field!(link , right).cloned() ;
} } return bound ;
} fn __find_83_class_std_basic_string_char_ ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<Vec<i8> >>, ) -> Ptr< std___cpp2rust_tree_link > { let this = this.const_cast(); let key = key.const_cast(); let mut bound : Ptr< std___cpp2rust_tree_link > =   { std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_::__lower_bound_81_class_std_basic_string_char_ ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (key ).clone() ) , ) }   ;
;
;
return if (  { (bound ).clone() } == { field!(this , header_).cloned()  }  ) || (   { std_less_std_basic_string_char__std_char_traits_char___std_allocator_char___ :: operator_call ( LvalueRef::bind(field_ptr!(this , compare_) ) , LvalueRef ::bind ( (key ).clone() ) , LvalueRef ::bind ( (  { std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_::__key ( (bound ).clone() , ) }   ).const_cast() ) , ) }   ) { field!(this , header_).cloned() } else { (bound ).clone() } ;
} }
impl Destructible for std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_ { fn destroy ( this: LvalueRef<Self> , ) { let _noexcept = ::libcc2rs::NoExcept::new(); let this = this.as_pointer();   { std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_::__destroy ( LvalueRef::bind(this.clone()) , field!(field!(this , header_).cloned() , parent).cloned() , ) }   ;
field!(this , header_).cloned() .delete() ;
Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, allocator_)));
} }
impl CopyAssignable for std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_ { fn copy_assign ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_ >>, ) -> LvalueRef<std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_ > { let this = this.as_pointer(); let other = other.const_cast(); if   this != ( other )   {   { std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_::clear ( LvalueRef::bind(this.clone()) , ) }   ;
field!(this , compare_) .write( field!(other, compare_).read() ) ;
  { __cpp2rust_copy_allocator_28 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) }   ;
  { std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_::__copy_from ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) }   ;
} return LvalueRef ::bind ( (this ).clone() ) ;
} }
impl MoveAssignable for std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_ { fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_ >, ) -> LvalueRef<std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_ > { let this = this.as_pointer(); let other = other.as_pointer(); if   this != ( other )   {   { std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_::clear ( LvalueRef::bind(this.clone()) , ) }   ;
if   { __cpp2rust_takes_memory_22 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) }   {   { __cpp2rust_move_allocator_25 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) }   ;
swap((field_ptr!(this , header_) ).bind_lvalue(), (field_ptr!(other , header_) ).bind_lvalue()) ;
swap(((field_ptr!(this , size_) ).reinterpret_cast::<u64 >()).bind_lvalue(), ((field_ptr!(other , size_) ).reinterpret_cast::<u64 >()).bind_lvalue()) ;
} else {   { std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_::__take ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) }   ;
} field!(this , compare_) .write( field!(other, compare_).read() ) ;
} return LvalueRef ::bind ( (this ).clone() ) ;
} }
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord)]
#[byte_size(24)]
pub struct std___cpp2rust_tree_std_type_index__std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std___cpp2rust_key_of_map_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std_less_std_type_index___std_allocator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr______true_ { #[offset(0)] #[byte_size(8)] header_ : Ptr< std___cpp2rust_tree_link > , #[offset(8)] size_ : usize , #[offset(16)] #[byte_size(1)] compare_ : std_less_std_type_index_ , #[offset(17)] #[byte_size(1)] allocator_ : CxxAllocator<(Value<std_type_index>, Value<std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr__>)> , }
impl std___cpp2rust_tree_std_type_index__std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std___cpp2rust_key_of_map_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std_less_std_type_index___std_allocator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr______true_ { pub  fn constructor_1(this: Ptr<Self>, ) { field!(this, header_).write(Ptr::alloc( <std___cpp2rust_tree_link >::default() ) ); field!(this, size_).write(0_usize ); field!(this, compare_).write(<std_less_std_type_index_ >::default() ); field!(this, allocator_).write(CxxAllocator::zero_init() ); let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, allocator_)));
 } });   { std___cpp2rust_tree_std_type_index__std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std___cpp2rust_key_of_map_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std_less_std_type_index___std_allocator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr______true_::__reset ( LvalueRef::bind(this.clone()) , ) }   ;
} pub  fn constructor_10(this: Ptr<Self>, other: LvalueRef<Const<std___cpp2rust_tree_std_type_index__std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std___cpp2rust_key_of_map_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std_less_std_type_index___std_allocator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr______true_ >>, ) { let other = other.const_cast(); field!(this, header_).write(Ptr::alloc( <std___cpp2rust_tree_link >::default() ) ); field!(this, size_).write(0_usize ); field!(this, compare_).write(field!(other, compare_).read() );   { __cpp2rust_copied_17 ( field_ptr!(this, allocator_) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) }   ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, allocator_)));
 } });   { std___cpp2rust_tree_std_type_index__std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std___cpp2rust_key_of_map_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std_less_std_type_index___std_allocator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr______true_::__reset ( LvalueRef::bind(this.clone()) , ) }   ;
  { std___cpp2rust_tree_std_type_index__std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std___cpp2rust_key_of_map_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std_less_std_type_index___std_allocator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr______true_::__copy_from ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) }   ;
} pub  fn constructor_12(this: Ptr<Self>, other: RvalueRef<std___cpp2rust_tree_std_type_index__std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std___cpp2rust_key_of_map_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std_less_std_type_index___std_allocator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr______true_ >, ) { let other = other.as_pointer(); field!(this, header_).write(field!(other, header_).cloned() ); field!(this, size_).write(field!(other, size_).read() ); field!(this, compare_).write(field!(other, compare_).read() ); field!(this, allocator_).write(Default::default() ); let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, allocator_)));
 } }); let __rhs = Ptr::alloc( <std___cpp2rust_tree_link >::default() ) ;
field!(other, header_) .write( __rhs ) ;
  { std___cpp2rust_tree_std_type_index__std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std___cpp2rust_key_of_map_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std_less_std_type_index___std_allocator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr______true_::__reset ( LvalueRef::bind((other ).clone()) , ) }   ;
} pub fn begin_18 ( this: LvalueRef<Self> , ) -> std___cpp2rust_tree_iterator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____false_ { let this = this.as_pointer(); return { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____false_::constructor_2(__v.as_pointer(), field!(field!(this , header_).cloned() , left).cloned() ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} pub fn end_21 ( this: LvalueRef<Self> , ) -> std___cpp2rust_tree_iterator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____false_ { let this = this.as_pointer(); return { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____false_::constructor_2(__v.as_pointer(), field!(this , header_).cloned() ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} pub fn end_22 ( this: LvalueRef<Const<Self>> , ) -> std___cpp2rust_tree_iterator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____true_ { let this = this.const_cast(); return { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____true_::constructor_2(__v.as_pointer(), field!(this , header_).cloned() ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} pub fn clear ( this: LvalueRef<Self> , ) { let _noexcept = ::libcc2rs::NoExcept::new(); let this = this.as_pointer();   { std___cpp2rust_tree_std_type_index__std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std___cpp2rust_key_of_map_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std_less_std_type_index___std_allocator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr______true_::__destroy ( LvalueRef::bind(this.clone()) , field!(field!(this , header_).cloned() , parent).cloned() , ) }   ;
  { std___cpp2rust_tree_std_type_index__std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std___cpp2rust_key_of_map_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std_less_std_type_index___std_allocator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr______true_::__reset ( LvalueRef::bind(this.clone()) , ) }   ;
} pub fn find_57 ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<std_type_index >>, ) -> std___cpp2rust_tree_iterator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____true_ { let this = this.const_cast(); let key = key.const_cast(); return { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____true_::constructor_2(__v.as_pointer(),   { std___cpp2rust_tree_std_type_index__std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std___cpp2rust_key_of_map_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std_less_std_type_index___std_allocator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr______true_::__find_83_class_std_type_index ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (key ).clone() ) , ) }   ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} pub fn lower_bound_60 ( this: LvalueRef<Self> , key: LvalueRef<Const<std_type_index >>, ) -> std___cpp2rust_tree_iterator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____false_ { let this = this.as_pointer(); let key = key.const_cast(); return { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____false_::constructor_2(__v.as_pointer(),   { std___cpp2rust_tree_std_type_index__std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std___cpp2rust_key_of_map_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std_less_std_type_index___std_allocator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr______true_::__lower_bound_81_class_std_type_index ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (key ).clone() ) , ) }   ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} fn __delete ( this: LvalueRef<Const<Self>> , mut node : Ptr< std___cpp2rust_tree_node_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr____ > , ) { let this = this.const_cast();   { __cpp2rust_delete_14 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , (node ).clone() , ) }   ;
} fn __take ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_tree_std_type_index__std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std___cpp2rust_key_of_map_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std_less_std_type_index___std_allocator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr______true_ >, ) { let this = this.as_pointer(); let other = other.as_pointer(); if   { __cpp2rust_same_allocator_20 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) }   { swap((field_ptr!(this , header_) ).bind_lvalue(), (field_ptr!(other , header_) ).bind_lvalue()) ;
swap(((field_ptr!(this , size_) ).reinterpret_cast::<u64 >()).bind_lvalue(), ((field_ptr!(other , size_) ).reinterpret_cast::<u64 >()).bind_lvalue()) ;
;
return ;
;
} { let position : Value<std___cpp2rust_tree_iterator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____false_ > = Rc::new(RefCell::new(  { std___cpp2rust_tree_std_type_index__std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std___cpp2rust_key_of_map_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std_less_std_type_index___std_allocator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr______true_::begin_18 ( LvalueRef::bind((other ).clone()) , ) }   )) ;
;
;
'loop_: while { temporary!(__tmp_113: Value<std___cpp2rust_tree_iterator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));! (   { temporary!(__tmp_113 = Rc::new(RefCell::new(  { std___cpp2rust_tree_std_type_index__std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std___cpp2rust_key_of_map_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std_less_std_type_index___std_allocator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr______true_::end_21 ( LvalueRef::bind((other ).clone()) , ) }   ))); operator_eq_175 ( LvalueRef ::bind ( position .as_pointer() ) , LvalueRef ::bind ( __tmp_113.as_pointer() ) , ) }   ) } { 'for_body: { { temporary!(__tmp_114: Value<std___cpp2rust_tree_iterator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));  { std___cpp2rust_tree_std_type_index__std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std___cpp2rust_key_of_map_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std_less_std_type_index___std_allocator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr______true_::__insert_hint ( LvalueRef::bind(this.clone()) , { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____true_::constructor_3_1(__v.as_pointer(), LvalueRef::bind(temporary!(__tmp_114 = Rc::new(RefCell::new(  { std___cpp2rust_tree_std_type_index__std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std___cpp2rust_key_of_map_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std_less_std_type_index___std_allocator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr______true_::end_21 ( LvalueRef::bind(this.clone()) , ) }   ))) )) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ,   { std___cpp2rust_tree_std_type_index__std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std___cpp2rust_key_of_map_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std_less_std_type_index___std_allocator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr______true_::__new_77_struct_std_pair_const_class_std_type_index__class_std_function_class_std_basic_string_char___const_void_ptr____ ( LvalueRef::bind(this.clone()) , RvalueRef ::bind ( (  { std___cpp2rust_tree_iterator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____false_ :: operator_deref ( LvalueRef::bind(position .as_pointer() ) , ) }   ).as_pointer() ) , ) }   , ) }   } ;
} std___cpp2rust_tree_iterator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____false_ :: operator_inc_6 ( LvalueRef::bind(position .as_pointer() ) , ) ;
} } ( { std___cpp2rust_tree_std_type_index__std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std___cpp2rust_key_of_map_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std_less_std_type_index___std_allocator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr______true_::clear ( LvalueRef::bind((other ).clone()) , ) } ) ;
} fn __key ( mut link : Ptr< std___cpp2rust_tree_link > , ) -> LvalueRef<Const<std_type_index >> { return LvalueRef ::bind ( (  { std___cpp2rust_key_of_map_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr___::key ( LvalueRef ::bind ( field_ptr!((link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tree_node_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr____>(offset_of_field!(std___cpp2rust_tree_node_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr____, __base))) , value) ) , ) }   ).const_cast() ) ;
} fn __unique_parent ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<std_type_index >>, ) -> Ptr< std___cpp2rust_tree_link > { let this = this.const_cast(); let key = key.const_cast(); let mut parent : Ptr< std___cpp2rust_tree_link > = field!(this , header_).cloned() ;
;
;
let mut link : Ptr< std___cpp2rust_tree_link > = field!(field!(this , header_).cloned() , parent).cloned() ;
;
;
let mut left : bool = true ;
;
;
'loop_: while ! ( ( link ).is_null() ) { parent = (link ).clone() ;
left =   { std_less_std_type_index_ :: operator_call ( LvalueRef::bind(field_ptr!(this , compare_) ) , LvalueRef ::bind ( (key ).clone() ) , LvalueRef ::bind ( (  { std___cpp2rust_tree_std_type_index__std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std___cpp2rust_key_of_map_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std_less_std_type_index___std_allocator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr______true_::__key ( (link ).clone() , ) }   ).const_cast() ) , ) }   ;
link = if left { field!(link , left).cloned() } else { field!(link , right).cloned() } ;
} let mut previous : Ptr< std___cpp2rust_tree_link > = (parent ).clone() ;
;
;
if left { if  { (parent ).clone() } == { field!(field!(this , header_).cloned() , left).cloned()  }  { return parent ;
} previous =   { __cpp2rust_tree_previous_167 ( (parent ).clone() , ) }   ;
} return if   { std_less_std_type_index_ :: operator_call ( LvalueRef::bind(field_ptr!(this , compare_) ) , LvalueRef ::bind ( (  { std___cpp2rust_tree_std_type_index__std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std___cpp2rust_key_of_map_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std_less_std_type_index___std_allocator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr______true_::__key ( previous , ) }   ).const_cast() ) , LvalueRef ::bind ( (key ).clone() ) , ) }   { parent } else { Ptr::<std___cpp2rust_tree_link>::null() } ;
} fn __attach ( this: LvalueRef<Self> , mut parent : Ptr< std___cpp2rust_tree_link > , mut node : Ptr< std___cpp2rust_tree_node_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr____ > , ) -> std___cpp2rust_tree_iterator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____false_ { let this = this.as_pointer(); let mut left : bool = (  { (parent ).clone() } == { field!(this , header_).cloned()  }  ) || (   { std_less_std_type_index_ :: operator_call ( LvalueRef::bind(field_ptr!(this , compare_) ) , LvalueRef ::bind ( (  { std___cpp2rust_key_of_map_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr___::key ( LvalueRef ::bind ( field_ptr!(node , value) ) , ) }   ).const_cast() ) , LvalueRef ::bind ( (  { std___cpp2rust_tree_std_type_index__std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std___cpp2rust_key_of_map_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std_less_std_type_index___std_allocator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr______true_::__key ( (parent ).clone() , ) }   ).const_cast() ) , ) }   ) ;
;
;
  { __cpp2rust_tree_insert_171 ( field!(this , header_).cloned() , (parent ).clone() , left , (node ).map_non_null(|__p| field_ptr!(__p, __base)) , ) }   ;
field!(this , size_) .with_mut(|__v| { __v. prefix_inc (); }) ;
return { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____false_::constructor_2(__v.as_pointer(), (node ).map_non_null(|__p| field_ptr!(__p, __base)) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} fn __insert_node ( this: LvalueRef<Self> , __return: Ptr< (Value<std___cpp2rust_tree_iterator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____false_>, Value<bool>) > , mut node : Ptr< std___cpp2rust_tree_node_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr____ > , ) { let this = this.as_pointer(); { let mut parent : Ptr< std___cpp2rust_tree_link > =   { std___cpp2rust_tree_std_type_index__std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std___cpp2rust_key_of_map_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std_less_std_type_index___std_allocator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr______true_::__unique_parent ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (  { std___cpp2rust_key_of_map_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr___::key ( LvalueRef ::bind ( field_ptr!(node , value) ) , ) }   ).const_cast() ) , ) }   ;
;
;
if ( parent ).is_null() { let mut position : std___cpp2rust_tree_iterator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____false_ =   { std___cpp2rust_tree_std_type_index__std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std___cpp2rust_key_of_map_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std_less_std_type_index___std_allocator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr______true_::lower_bound_60 ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (  { std___cpp2rust_key_of_map_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr___::key ( LvalueRef ::bind ( field_ptr!(node , value) ) , ) }   ).const_cast() ) , ) }   ;
;
;
  { std___cpp2rust_tree_std_type_index__std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std___cpp2rust_key_of_map_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std_less_std_type_index___std_allocator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr______true_::__delete ( LvalueRef::bind(this.clone()) , (node ).clone() , ) }   ;
__return .write ( (Rc::new(RefCell::new( (position ).clone() )), Rc::new(RefCell::new( false  ))) ) ;
return ;
;
} __return .write ( (Rc::new(RefCell::new(   { std___cpp2rust_tree_std_type_index__std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std___cpp2rust_key_of_map_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std_less_std_type_index___std_allocator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr______true_::__attach ( LvalueRef::bind(this.clone()) , (parent ).clone() , (node ).clone() , ) }    )), Rc::new(RefCell::new( true  ))) ) ;
return ;
;
} panic!("ub: non-void function does not return a value") } fn __insert_hint ( this: LvalueRef<Self> , mut hint : std___cpp2rust_tree_iterator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____true_ , mut node : Ptr< std___cpp2rust_tree_node_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr____ > , ) -> std___cpp2rust_tree_iterator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____false_ { let this = this.as_pointer(); { return { temporary!(__tmp_115: Value<(Value<std___cpp2rust_tree_iterator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____false_>, Value<bool>) > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));( *( *temporary!(__tmp_115,   { std___cpp2rust_tree_std_type_index__std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std___cpp2rust_key_of_map_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std_less_std_type_index___std_allocator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr______true_::__insert_node ( LvalueRef::bind(this.clone()) , __tmp_115.as_pointer() , node , ) }   ) .upgrade().deref()  ).0.borrow()  ).clone() } ;
} panic!("ub: non-void function does not return a value") } fn __reset ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); field!(field!(this , header_).cloned() , parent) .write( Ptr::<std___cpp2rust_tree_link>::null() ) ;
field!(field!(this , header_).cloned() , left) .write( field!(this , header_).cloned() ) ;
field!(field!(this , header_).cloned() , right) .write( field!(this , header_).cloned() ) ;
field!(this , size_) .write( 0_usize ) ;
} fn __destroy ( this: LvalueRef<Self> , mut link : Ptr< std___cpp2rust_tree_link > , ) { let this = this.as_pointer(); 'loop_: while ! ( ( link ).is_null() ) {   { std___cpp2rust_tree_std_type_index__std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std___cpp2rust_key_of_map_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std_less_std_type_index___std_allocator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr______true_::__destroy ( LvalueRef::bind(this.clone()) , field!(link , right).cloned() , ) }   ;
let mut left : Ptr< std___cpp2rust_tree_link > = field!(link , left).cloned() ;
;
;
  { std___cpp2rust_tree_std_type_index__std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std___cpp2rust_key_of_map_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std_less_std_type_index___std_allocator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr______true_::__delete ( LvalueRef::bind(this.clone()) , (link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tree_node_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr____>(offset_of_field!(std___cpp2rust_tree_node_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr____, __base))) , ) }   ;
link = (left ).clone() ;
} } fn __copy ( this: LvalueRef<Self> , mut from : Ptr< std___cpp2rust_tree_link > , mut parent : Ptr< std___cpp2rust_tree_link > , ) -> Ptr< std___cpp2rust_tree_link > { let this = this.as_pointer(); let mut top : Ptr< std___cpp2rust_tree_link > = Ptr::<std___cpp2rust_tree_link>::null() ;
;
;
'loop_: while ! ( ( from ).is_null() ) { let mut link : Ptr< std___cpp2rust_tree_link > = (  { std___cpp2rust_tree_std_type_index__std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std___cpp2rust_key_of_map_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std_less_std_type_index___std_allocator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr______true_::__new_77_const_struct_std_pair_const_class_std_type_index__class_std_function_class_std_basic_string_char___const_void_ptr_____ref ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( field_ptr!((from ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tree_node_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr____>(offset_of_field!(std___cpp2rust_tree_node_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr____, __base))) , value) ) , ) }   ).map_non_null(|__p| field_ptr!(__p, __base)) ;
;
;
field!(link , red) .write( field!(from , red).read() ) ;
field!(link , parent) .write( (parent ).clone() ) ;
if ( top ).is_null() { top = (link ).clone() ;
} else { field!(parent , left) .write( (link ).clone() ) ;
} let __rhs =   { std___cpp2rust_tree_std_type_index__std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std___cpp2rust_key_of_map_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std_less_std_type_index___std_allocator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr______true_::__copy ( LvalueRef::bind(this.clone()) , field!(from , right).cloned() , (link ).clone() , ) }   ;
field!(link , right) .write( __rhs ) ;
parent = (link ).clone() ;
from = field!(from , left).cloned() ;
} return top ;
} fn __copy_from ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_tree_std_type_index__std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std___cpp2rust_key_of_map_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std_less_std_type_index___std_allocator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr______true_ >>, ) { let this = this.as_pointer(); let other = other.const_cast(); if   field!(other, size_).read() == 0_usize   { ;
return ;
;
} let __rhs =   { std___cpp2rust_tree_std_type_index__std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std___cpp2rust_key_of_map_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std_less_std_type_index___std_allocator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr______true_::__copy ( LvalueRef::bind(this.clone()) , field!(field!(other, header_).cloned() , parent).cloned() , field!(this , header_).cloned() , ) }   ;
field!(field!(this , header_).cloned() , parent) .write( __rhs ) ;
field!(field!(this , header_).cloned() , left) .write( field!(field!(this , header_).cloned() , parent).cloned() ) ;
'loop_: while ! ( ( field!(field!(field!(this , header_).cloned() , left).cloned() , left).cloned() ).is_null() ) { field!(field!(this , header_).cloned() , left) .write( field!(field!(field!(this , header_).cloned() , left).cloned() , left).cloned() ) ;
} field!(field!(this , header_).cloned() , right) .write( field!(field!(this , header_).cloned() , parent).cloned() ) ;
'loop_: while ! ( ( field!(field!(field!(this , header_).cloned() , right).cloned() , right).cloned() ).is_null() ) { field!(field!(this , header_).cloned() , right) .write( field!(field!(field!(this , header_).cloned() , right).cloned() , right).cloned() ) ;
} field!(this , size_) .write( field!(other, size_).read() ) ;
} fn __new_77_struct_std___cpp2rust_mapped_class_std_type_index ( this: LvalueRef<Const<Self>> , args_0: RvalueRef<std___cpp2rust_mapped >, args_1: RvalueRef<std_type_index >, ) -> Ptr< std___cpp2rust_tree_node_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr____ > { let this = this.const_cast(); let args_0 = args_0.as_pointer(); let args_1 = args_1.as_pointer(); return   { __cpp2rust_new_node_5 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , RvalueRef ::bind ( (args_0 ).clone() ) , RvalueRef ::bind ( (args_1 ).clone() ) , ) }   ;
} fn __new_77_const_struct_std_pair_const_class_std_type_index__class_std_function_class_std_basic_string_char___const_void_ptr_____ref ( this: LvalueRef<Const<Self>> , args: LvalueRef<Const<(Value<std_type_index>, Value<std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr__>) >>, ) -> Ptr< std___cpp2rust_tree_node_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr____ > { let this = this.const_cast(); let args = args.const_cast(); return   { __cpp2rust_new_node_10 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( (args ).clone() ) , ) }   ;
} fn __new_77_struct_std_pair_const_class_std_type_index__class_std_function_class_std_basic_string_char___const_void_ptr____ ( this: LvalueRef<Const<Self>> , args: RvalueRef<(Value<std_type_index>, Value<std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr__>) >, ) -> Ptr< std___cpp2rust_tree_node_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr____ > { let this = this.const_cast(); let args = args.as_pointer(); return   { __cpp2rust_new_node_11 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , RvalueRef ::bind ( (args ).clone() ) , ) }   ;
} fn __lower_bound_81_class_std_type_index ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<std_type_index >>, ) -> Ptr< std___cpp2rust_tree_link > { let this = this.const_cast(); let key = key.const_cast(); let mut bound : Ptr< std___cpp2rust_tree_link > = field!(this , header_).cloned() ;
;
;
let mut link : Ptr< std___cpp2rust_tree_link > = field!(field!(this , header_).cloned() , parent).cloned() ;
;
;
'loop_: while ! ( ( link ).is_null() ) { if ! (   { std_less_std_type_index_ :: operator_call ( LvalueRef::bind(field_ptr!(this , compare_) ) , LvalueRef ::bind ( (  { std___cpp2rust_tree_std_type_index__std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std___cpp2rust_key_of_map_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std_less_std_type_index___std_allocator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr______true_::__key ( (link ).clone() , ) }   ).const_cast() ) , LvalueRef ::bind ( (key ).clone() ) , ) }   ) { bound = (link ).clone() ;
link = field!(link , left).cloned() ;
} else { link = field!(link , right).cloned() ;
} } return bound ;
} fn __find_83_class_std_type_index ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<std_type_index >>, ) -> Ptr< std___cpp2rust_tree_link > { let this = this.const_cast(); let key = key.const_cast(); let mut bound : Ptr< std___cpp2rust_tree_link > =   { std___cpp2rust_tree_std_type_index__std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std___cpp2rust_key_of_map_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std_less_std_type_index___std_allocator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr______true_::__lower_bound_81_class_std_type_index ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (key ).clone() ) , ) }   ;
;
;
return if (  { (bound ).clone() } == { field!(this , header_).cloned()  }  ) || (   { std_less_std_type_index_ :: operator_call ( LvalueRef::bind(field_ptr!(this , compare_) ) , LvalueRef ::bind ( (key ).clone() ) , LvalueRef ::bind ( (  { std___cpp2rust_tree_std_type_index__std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std___cpp2rust_key_of_map_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std_less_std_type_index___std_allocator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr______true_::__key ( (bound ).clone() , ) }   ).const_cast() ) , ) }   ) { field!(this , header_).cloned() } else { (bound ).clone() } ;
} }
impl Destructible for std___cpp2rust_tree_std_type_index__std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std___cpp2rust_key_of_map_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std_less_std_type_index___std_allocator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr______true_ { fn destroy ( this: LvalueRef<Self> , ) { let _noexcept = ::libcc2rs::NoExcept::new(); let this = this.as_pointer();   { std___cpp2rust_tree_std_type_index__std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std___cpp2rust_key_of_map_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std_less_std_type_index___std_allocator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr______true_::__destroy ( LvalueRef::bind(this.clone()) , field!(field!(this , header_).cloned() , parent).cloned() , ) }   ;
field!(this , header_).cloned() .delete() ;
Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, allocator_)));
} }
impl CopyAssignable for std___cpp2rust_tree_std_type_index__std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std___cpp2rust_key_of_map_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std_less_std_type_index___std_allocator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr______true_ { fn copy_assign ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_tree_std_type_index__std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std___cpp2rust_key_of_map_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std_less_std_type_index___std_allocator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr______true_ >>, ) -> LvalueRef<std___cpp2rust_tree_std_type_index__std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std___cpp2rust_key_of_map_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std_less_std_type_index___std_allocator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr______true_ > { let this = this.as_pointer(); let other = other.const_cast(); if   this != ( other )   {   { std___cpp2rust_tree_std_type_index__std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std___cpp2rust_key_of_map_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std_less_std_type_index___std_allocator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr______true_::clear ( LvalueRef::bind(this.clone()) , ) }   ;
field!(this , compare_) .write( field!(other, compare_).read() ) ;
  { __cpp2rust_copy_allocator_29 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) }   ;
  { std___cpp2rust_tree_std_type_index__std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std___cpp2rust_key_of_map_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std_less_std_type_index___std_allocator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr______true_::__copy_from ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) }   ;
} return LvalueRef ::bind ( (this ).clone() ) ;
} }
impl MoveAssignable for std___cpp2rust_tree_std_type_index__std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std___cpp2rust_key_of_map_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std_less_std_type_index___std_allocator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr______true_ { fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_tree_std_type_index__std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std___cpp2rust_key_of_map_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std_less_std_type_index___std_allocator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr______true_ >, ) -> LvalueRef<std___cpp2rust_tree_std_type_index__std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std___cpp2rust_key_of_map_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std_less_std_type_index___std_allocator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr______true_ > { let this = this.as_pointer(); let other = other.as_pointer(); if   this != ( other )   {   { std___cpp2rust_tree_std_type_index__std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std___cpp2rust_key_of_map_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std_less_std_type_index___std_allocator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr______true_::clear ( LvalueRef::bind(this.clone()) , ) }   ;
if   { __cpp2rust_takes_memory_23 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) }   {   { __cpp2rust_move_allocator_26 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) }   ;
swap((field_ptr!(this , header_) ).bind_lvalue(), (field_ptr!(other , header_) ).bind_lvalue()) ;
swap(((field_ptr!(this , size_) ).reinterpret_cast::<u64 >()).bind_lvalue(), ((field_ptr!(other , size_) ).reinterpret_cast::<u64 >()).bind_lvalue()) ;
} else {   { std___cpp2rust_tree_std_type_index__std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std___cpp2rust_key_of_map_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std_less_std_type_index___std_allocator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr______true_::__take ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) }   ;
} field!(this , compare_) .write( field!(other, compare_).read() ) ;
} return LvalueRef ::bind ( (this ).clone() ) ;
} }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(1)]
pub struct std_map_std_basic_string_char___Op__value_compare {
    #[offset(0)]
    #[byte_size(1)]
    compare_: std_less_std_basic_string_char__std_char_traits_char___std_allocator_char___,
}
impl std_map_std_basic_string_char___Op__value_compare {}
#[derive(TypeTraits)]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(24)]
pub struct std_map_std_basic_string_char__std_char_traits_char___std_allocator_char____Op__std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___ { #[offset(0)] #[byte_size(24)] pub __base : std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op____true_ , }
impl std_map_std_basic_string_char__std_char_traits_char___std_allocator_char____Op__std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___ { pub  fn constructor_1(this: Ptr<Self>, ) { std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op____true_::constructor_1(field_ptr!(this, __base)) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
 } }); } pub fn operator_index_5 ( this: LvalueRef<Self> , key: RvalueRef<Vec<i8> >, ) -> LvalueRef<Op > { let this = this.as_pointer(); let key = key.as_pointer(); return LvalueRef ::bind ( { temporary!(__tmp_117: Value<(Value<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___false_>, Value<bool>) > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));temporary!(__tmp_116: Value<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));(  * ( { std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___false_ :: operator_arrow ( LvalueRef::bind(temporary!(__tmp_116 = Rc::new(RefCell::new(( *( *temporary!(__tmp_117,   { std_map_std_basic_string_char__std_char_traits_char___std_allocator_char____Op__std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___::try_emplace_10 ( LvalueRef::bind(this.clone()) , __tmp_117.as_pointer() , RvalueRef ::bind ( (key ).clone() ) , ) }   ) .upgrade().deref()  ).0.borrow()  ).clone())))) , ) } ) .upgrade().deref()   ).1 .as_pointer() } ) ;
} pub  fn constructor_3(this: Ptr<Self>, _a0: LvalueRef<Const<std_map_std_basic_string_char__std_char_traits_char___std_allocator_char____Op__std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___ >>, ) { let _a0 = _a0.const_cast(); std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op____true_::constructor_10(field_ptr!(this, __base), LvalueRef::bind(field_ptr!(_a0 , __base) )) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
 } }); } pub  fn constructor_4(this: Ptr<Self>, _a0: RvalueRef<std_map_std_basic_string_char__std_char_traits_char___std_allocator_char____Op__std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___ >, ) { let _a0 = _a0.as_pointer(); std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op____true_::constructor_12(field_ptr!(this, __base), RvalueRef::bind(field_ptr!(_a0 , __base) )) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
 } }); } pub fn try_emplace_10 ( this: LvalueRef<Self> , __return: Ptr< (Value<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___false_>, Value<bool>) > , key: RvalueRef<Vec<i8> >, ) { let this = this.as_pointer(); let key = key.as_pointer();   { std_map_std_basic_string_char__std_char_traits_char___std_allocator_char____Op__std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___::__try_emplace_17_class_std_basic_string_char_ ( LvalueRef::bind(this.clone()) , __return.clone() , RvalueRef ::bind ( (key ).clone() ) , ) }   ;
return ;
;
} fn __try_emplace_17_class_std_basic_string_char_ ( this: LvalueRef<Self> , __return: Ptr< (Value<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___false_>, Value<bool>) > , key: RvalueRef<Vec<i8> >, ) { let this = this.as_pointer(); let key = key.as_pointer(); let mut parent : Ptr< std___cpp2rust_tree_link > =   { std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op____true_::__unique_parent ( LvalueRef::bind(field_ptr!(this , __base) ) , LvalueRef ::bind ( (key ).clone() ) , ) }   ;
;
;
if ( parent ).is_null() { __return .write ( (Rc::new(RefCell::new(   { std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op____true_::lower_bound_60 ( LvalueRef::bind(field_ptr!(this , __base) ) , LvalueRef ::bind ( (key ).clone() ) , ) }    )), Rc::new(RefCell::new( false  ))) ) ;
return ;
;
} __return .write ( { temporary!(__tmp_118: Value<std___cpp2rust_mapped > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));(Rc::new(RefCell::new(   { std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op____true_::__attach ( LvalueRef::bind(field_ptr!(this , __base) ) , (parent ).clone() ,   { temporary!(__tmp_118 = Rc::new(RefCell::new(<std___cpp2rust_mapped >::default() ))); std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op____true_::__new_77_struct_std___cpp2rust_mapped_class_std_basic_string_char_ ( LvalueRef::bind(field_ptr!(this , __base) ) , RvalueRef ::bind ( __tmp_118.as_pointer() ) , RvalueRef ::bind ( (key ).clone() ) , ) }   , ) }    )), Rc::new(RefCell::new( true  ))) } ) ;
return ;
;
} }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(1)]
pub struct std_map_std_basic_string_char___int__value_compare {
    #[offset(0)]
    #[byte_size(1)]
    compare_: std_less_std_basic_string_char__std_char_traits_char___std_allocator_char___,
}
impl std_map_std_basic_string_char___int__value_compare {}
#[derive(TypeTraits)]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(24)]
pub struct std_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int__std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___ { #[offset(0)] #[byte_size(24)] pub __base : std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_ , }
impl std_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int__std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___ { pub  fn constructor_1(this: Ptr<Self>, ) { std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_::constructor_1(field_ptr!(this, __base)) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
 } }); } pub fn operator_index_5 ( this: LvalueRef<Self> , key: RvalueRef<Vec<i8> >, ) -> LvalueRef<i32 > { let this = this.as_pointer(); let key = key.as_pointer(); return LvalueRef ::bind ( { temporary!(__tmp_120: Value<(Value<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_>, Value<bool>) > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));temporary!(__tmp_119: Value<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));(  * ( { std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_ :: operator_arrow ( LvalueRef::bind(temporary!(__tmp_119 = Rc::new(RefCell::new(( *( *temporary!(__tmp_120,   { std_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int__std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___::try_emplace_10 ( LvalueRef::bind(this.clone()) , __tmp_120.as_pointer() , RvalueRef ::bind ( (key ).clone() ) , ) }   ) .upgrade().deref()  ).0.borrow()  ).clone())))) , ) } ) .upgrade().deref()   ).1 .as_pointer() } ) ;
} pub fn at_6 ( this: LvalueRef<Self> , key: LvalueRef<Const<Vec<i8> >>, ) -> LvalueRef<i32 > { let this = this.as_pointer(); let key = key.const_cast(); let position : Value<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_ > = Rc::new(RefCell::new(  { std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_::find_56 ( LvalueRef::bind(field_ptr!(this , __base) ) , LvalueRef ::bind ( (key ).clone() ) , ) }   )) ;
;
;
if { temporary!(__tmp_121: Value<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));  { temporary!(__tmp_121 = Rc::new(RefCell::new(  { std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_::end_21 ( LvalueRef::bind(field_ptr!(this , __base) ) , ) }   ))); operator_eq_174 ( LvalueRef ::bind ( position .as_pointer() ) , LvalueRef ::bind ( __tmp_121.as_pointer() ) , ) }   } {   { throwing___throw_out_of_range_176 ( Ptr::<i8 >::from_string_literal(b"map::at" ) , ) }   ;
} return LvalueRef ::bind ( (  * ( { std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_ :: operator_arrow ( LvalueRef::bind(position .as_pointer() ) , ) } ) .upgrade().deref()   ).1 .as_pointer() ) ;
} pub  fn constructor_3(this: Ptr<Self>, _a0: LvalueRef<Const<std_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int__std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___ >>, ) { let _a0 = _a0.const_cast(); std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_::constructor_10(field_ptr!(this, __base), LvalueRef::bind(field_ptr!(_a0 , __base) )) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
 } }); } pub  fn constructor_4(this: Ptr<Self>, _a0: RvalueRef<std_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int__std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___ >, ) { let _a0 = _a0.as_pointer(); std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_::constructor_12(field_ptr!(this, __base), RvalueRef::bind(field_ptr!(_a0 , __base) )) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
 } }); } pub fn try_emplace_10 ( this: LvalueRef<Self> , __return: Ptr< (Value<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_>, Value<bool>) > , key: RvalueRef<Vec<i8> >, ) { let this = this.as_pointer(); let key = key.as_pointer();   { std_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int__std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___::__try_emplace_17_class_std_basic_string_char_ ( LvalueRef::bind(this.clone()) , __return.clone() , RvalueRef ::bind ( (key ).clone() ) , ) }   ;
return ;
;
} fn __try_emplace_17_class_std_basic_string_char_ ( this: LvalueRef<Self> , __return: Ptr< (Value<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_>, Value<bool>) > , key: RvalueRef<Vec<i8> >, ) { let this = this.as_pointer(); let key = key.as_pointer(); let mut parent : Ptr< std___cpp2rust_tree_link > =   { std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_::__unique_parent ( LvalueRef::bind(field_ptr!(this , __base) ) , LvalueRef ::bind ( (key ).clone() ) , ) }   ;
;
;
if ( parent ).is_null() { __return .write ( (Rc::new(RefCell::new(   { std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_::lower_bound_60 ( LvalueRef::bind(field_ptr!(this , __base) ) , LvalueRef ::bind ( (key ).clone() ) , ) }    )), Rc::new(RefCell::new( false  ))) ) ;
return ;
;
} __return .write ( { temporary!(__tmp_122: Value<std___cpp2rust_mapped > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));(Rc::new(RefCell::new(   { std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_::__attach ( LvalueRef::bind(field_ptr!(this , __base) ) , (parent ).clone() ,   { temporary!(__tmp_122 = Rc::new(RefCell::new(<std___cpp2rust_mapped >::default() ))); std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_::__new_77_struct_std___cpp2rust_mapped_class_std_basic_string_char_ ( LvalueRef::bind(field_ptr!(this , __base) ) , RvalueRef ::bind ( __tmp_122.as_pointer() ) , RvalueRef ::bind ( (key ).clone() ) , ) }   , ) }    )), Rc::new(RefCell::new( true  ))) } ) ;
return ;
;
} }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(1)]
pub struct std_map_std_type_index__std_function_std_basic_string_char___const_void_ptr____value_compare
{
    #[offset(0)]
    #[byte_size(1)]
    compare_: std_less_std_type_index_,
}
impl std_map_std_type_index__std_function_std_basic_string_char___const_void_ptr____value_compare {}
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(24)]
pub struct std_map_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr____std_less_std_type_index___std_allocator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____ { #[offset(0)] #[byte_size(24)] pub __base : std___cpp2rust_tree_std_type_index__std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std___cpp2rust_key_of_map_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std_less_std_type_index___std_allocator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr______true_ , }
impl std_map_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr____std_less_std_type_index___std_allocator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____ { pub  fn constructor_1(this: Ptr<Self>, ) { std___cpp2rust_tree_std_type_index__std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std___cpp2rust_key_of_map_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std_less_std_type_index___std_allocator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr______true_::constructor_1(field_ptr!(this, __base)) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
 } }); } pub fn operator_index_5 ( this: LvalueRef<Self> , key: RvalueRef<std_type_index >, ) -> LvalueRef<std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr__ > { let this = this.as_pointer(); let key = key.as_pointer(); return LvalueRef ::bind ( { temporary!(__tmp_124: Value<(Value<std___cpp2rust_tree_iterator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____false_>, Value<bool>) > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));temporary!(__tmp_123: Value<std___cpp2rust_tree_iterator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));(  * ( { std___cpp2rust_tree_iterator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____false_ :: operator_arrow ( LvalueRef::bind(temporary!(__tmp_123 = Rc::new(RefCell::new(( *( *temporary!(__tmp_124,   { std_map_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr____std_less_std_type_index___std_allocator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____::try_emplace_10 ( LvalueRef::bind(this.clone()) , __tmp_124.as_pointer() , RvalueRef ::bind ( (key ).clone() ) , ) }   ) .upgrade().deref()  ).0.borrow()  ).clone())))) , ) } ) .upgrade().deref()   ).1 .as_pointer() } ) ;
} pub  fn constructor_3(this: Ptr<Self>, _a0: LvalueRef<Const<std_map_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr____std_less_std_type_index___std_allocator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____ >>, ) { let _a0 = _a0.const_cast(); std___cpp2rust_tree_std_type_index__std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std___cpp2rust_key_of_map_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std_less_std_type_index___std_allocator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr______true_::constructor_10(field_ptr!(this, __base), LvalueRef::bind(field_ptr!(_a0 , __base) )) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
 } }); } pub  fn constructor_4(this: Ptr<Self>, _a0: RvalueRef<std_map_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr____std_less_std_type_index___std_allocator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____ >, ) { let _a0 = _a0.as_pointer(); std___cpp2rust_tree_std_type_index__std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std___cpp2rust_key_of_map_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std_less_std_type_index___std_allocator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr______true_::constructor_12(field_ptr!(this, __base), RvalueRef::bind(field_ptr!(_a0 , __base) )) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
 } }); } pub fn try_emplace_10 ( this: LvalueRef<Self> , __return: Ptr< (Value<std___cpp2rust_tree_iterator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____false_>, Value<bool>) > , key: RvalueRef<std_type_index >, ) { let this = this.as_pointer(); let key = key.as_pointer();   { std_map_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr____std_less_std_type_index___std_allocator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____::__try_emplace_17_class_std_type_index ( LvalueRef::bind(this.clone()) , __return.clone() , RvalueRef ::bind ( (key ).clone() ) , ) }   ;
return ;
;
} fn __try_emplace_17_class_std_type_index ( this: LvalueRef<Self> , __return: Ptr< (Value<std___cpp2rust_tree_iterator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____false_>, Value<bool>) > , key: RvalueRef<std_type_index >, ) { let this = this.as_pointer(); let key = key.as_pointer(); let mut parent : Ptr< std___cpp2rust_tree_link > =   { std___cpp2rust_tree_std_type_index__std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std___cpp2rust_key_of_map_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std_less_std_type_index___std_allocator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr______true_::__unique_parent ( LvalueRef::bind(field_ptr!(this , __base) ) , LvalueRef ::bind ( (key ).clone() ) , ) }   ;
;
;
if ( parent ).is_null() { __return .write ( (Rc::new(RefCell::new(   { std___cpp2rust_tree_std_type_index__std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std___cpp2rust_key_of_map_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std_less_std_type_index___std_allocator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr______true_::lower_bound_60 ( LvalueRef::bind(field_ptr!(this , __base) ) , LvalueRef ::bind ( (key ).clone() ) , ) }    )), Rc::new(RefCell::new( false  ))) ) ;
return ;
;
} __return .write ( { temporary!(__tmp_125: Value<std___cpp2rust_mapped > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));(Rc::new(RefCell::new(   { std___cpp2rust_tree_std_type_index__std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std___cpp2rust_key_of_map_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std_less_std_type_index___std_allocator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr______true_::__attach ( LvalueRef::bind(field_ptr!(this , __base) ) , (parent ).clone() ,   { temporary!(__tmp_125 = Rc::new(RefCell::new(<std___cpp2rust_mapped >::default() ))); std___cpp2rust_tree_std_type_index__std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std___cpp2rust_key_of_map_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std_less_std_type_index___std_allocator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr______true_::__new_77_struct_std___cpp2rust_mapped_class_std_type_index ( LvalueRef::bind(field_ptr!(this , __base) ) , RvalueRef ::bind ( __tmp_125.as_pointer() ) , RvalueRef ::bind ( (key ).clone() ) , ) }   , ) }    )), Rc::new(RefCell::new( true  ))) } ) ;
return ;
;
} }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std_type_index {
    #[offset(0)]
    #[byte_size(8)]
    info_: Ptr<std_type_info>,
}
impl std_type_index {
    pub fn constructor_1(this: Ptr<Self>, info: LvalueRef<Const<std_type_info>>) {
        let info = info.const_cast();
        field!(this, info_).write((info).clone());
    }
    pub fn name(this: LvalueRef<Const<Self>>) -> Ptr<i8> {
        let this = this.const_cast();
        return { std_type_info::name(LvalueRef::bind(field!(this, info_).cloned())) };
    }
    pub fn hash_code(this: LvalueRef<Const<Self>>) -> usize {
        let this = this.const_cast();
        return { std_type_info::hash_code(LvalueRef::bind(field!(this, info_).cloned())) };
    }
    pub fn operator_eq(
        this: LvalueRef<Const<Self>>,
        other: LvalueRef<Const<std_type_index>>,
    ) -> bool {
        let this = this.const_cast();
        let other = other.const_cast();
        return {
            std_type_info::operator_eq(
                LvalueRef::bind(field!(this, info_).cloned()),
                LvalueRef::bind(field!(other, info_).cloned()),
            )
        };
    }
    pub fn operator_cmp(
        this: LvalueRef<Const<Self>>,
        other: LvalueRef<Const<std_type_index>>,
    ) -> libcc2rs::StrongOrdering {
        let this = this.const_cast();
        let other = other.const_cast();
        if {
            std_type_info::operator_eq(
                LvalueRef::bind(field!(this, info_).cloned()),
                LvalueRef::bind(field!(other, info_).cloned()),
            )
        } {
            return *libcc2rs::strong_ordering_equal().upgrade().deref();
        }
        return if {
            std_type_info::before(
                LvalueRef::bind(field!(this, info_).cloned()),
                LvalueRef::bind(field!(other, info_).cloned()),
            )
        } {
            *libcc2rs::strong_ordering_less().upgrade().deref()
        } else {
            *libcc2rs::strong_ordering_greater().upgrade().deref()
        };
    }
    pub fn operator_lt(
        this: LvalueRef<Const<Self>>,
        other: LvalueRef<Const<std_type_index>>,
    ) -> bool {
        let this = this.const_cast();
        let other = other.const_cast();
        return {
            std_type_info::before(
                LvalueRef::bind(field!(this, info_).cloned()),
                LvalueRef::bind(field!(other, info_).cloned()),
            )
        };
    }
    pub fn operator_gt(
        this: LvalueRef<Const<Self>>,
        other: LvalueRef<Const<std_type_index>>,
    ) -> bool {
        let this = this.const_cast();
        let other = other.const_cast();
        return {
            std_type_info::before(
                LvalueRef::bind(field!(other, info_).cloned()),
                LvalueRef::bind(field!(this, info_).cloned()),
            )
        };
    }
    pub fn operator_le(
        this: LvalueRef<Const<Self>>,
        other: LvalueRef<Const<std_type_index>>,
    ) -> bool {
        let this = this.const_cast();
        let other = other.const_cast();
        return !({
            std_type_info::before(
                LvalueRef::bind(field!(other, info_).cloned()),
                LvalueRef::bind(field!(this, info_).cloned()),
            )
        });
    }
    pub fn operator_ge(
        this: LvalueRef<Const<Self>>,
        other: LvalueRef<Const<std_type_index>>,
    ) -> bool {
        let this = this.const_cast();
        let other = other.const_cast();
        return !({
            std_type_info::before(
                LvalueRef::bind(field!(this, info_).cloned()),
                LvalueRef::bind(field!(other, info_).cloned()),
            )
        });
    }
}
pub type Op = u8;
pub const Op_Push: Op = 0;
pub const Op_Add: Op = 1;
pub const Op_Sub: Op = 2;
pub const Op_Mul: Op = 3;
pub const Op_Jmp: Op = 4;
pub const Op_Jz: Op = 5;
pub const Op_Load: Op = 6;
pub const Op_Store: Op = 7;
pub const Op_Print: Op = 8;
pub const Op_Call: Op = 9;
pub const Op_Ret: Op = 10;
pub const Op_Halt: Op = 11;
pub fn operator_shl_177(
    os: LvalueRef<std_basic_ostream_char__std_char_traits_char__>,
    mut o: Op,
) -> LvalueRef<std_basic_ostream_char__std_char_traits_char__> {
    let os = os.as_pointer();
    return LvalueRef::bind(
        ({
            operator_shl_146(LvalueRef::bind((os).clone()), {
                let __idx0 = (o as i32) as usize;
                n_178.with(|rc| rc.borrow()[__idx0].clone())
            })
        })
        .as_pointer(),
    );
}
thread_local!(
    static n_178: Value<Box<[Ptr<i8>]>> = Rc::new(RefCell::new(Box::<[_]>::from([
        Ptr::<i8>::from_string_literal(b"push"),
        Ptr::<i8>::from_string_literal(b"add"),
        Ptr::<i8>::from_string_literal(b"sub"),
        Ptr::<i8>::from_string_literal(b"mul"),
        Ptr::<i8>::from_string_literal(b"jmp"),
        Ptr::<i8>::from_string_literal(b"jz"),
        Ptr::<i8>::from_string_literal(b"load"),
        Ptr::<i8>::from_string_literal(b"store"),
        Ptr::<i8>::from_string_literal(b"print"),
        Ptr::<i8>::from_string_literal(b"call"),
        Ptr::<i8>::from_string_literal(b"ret"),
        Ptr::<i8>::from_string_literal(b"halt"),
    ])));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct Insn {
    #[offset(0)]
    #[byte_size(1)]
    pub op: Op,
    #[offset(4)]
    pub arg: i32,
}
impl Insn {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
}
impl Default for Insn {
    fn default() -> Self {
        {
            Insn {
                op: <Op>::default(),
                arg: 0,
            }
        }
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[virtual_delete]
#[memberwise(copy_assign, move_assign)]
#[byte_size(48)]
pub struct VmError {
    #[offset(0)]
    #[byte_size(40)]
    pub __base: std_runtime_error,
    #[offset(40)]
    pc_: usize,
}
impl VmError {
    const __VTABLE_0: std_exception_VTable = std_exception_VTable {
        __type: TypeInfo::of::<VmError>(c"7VmError"),
        __cast: |__this, __type| {
            let __p = (__this)
                .derived_ptr::<std_runtime_error>(offset_of_field!(std_runtime_error, __base))
                .derived_ptr::<VmError>(offset_of_field!(VmError, __base));
            if __type == ::std::any::TypeId::of::<()>() {
                return Some(Box::new(__p.to_any().clone()));
            }
            if __type == ::std::any::TypeId::of::<VmError>() {
                return Some(Box::new(__p.clone()));
            }
            if __type == ::std::any::TypeId::of::<std_runtime_error>() {
                return Some(Box::new(
                    (__p).map_non_null(|__p| field_ptr!(__p, __base)).clone(),
                ));
            }
            None
        },
        __delete: |__this| {
            let __p = (__this)
                .derived_ptr::<std_runtime_error>(offset_of_field!(std_runtime_error, __base))
                .derived_ptr::<VmError>(offset_of_field!(VmError, __base));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
            __p.delete();
        },
        __destroy: |__this| {
            let __p = (__this)
                .derived_ptr::<std_runtime_error>(offset_of_field!(std_runtime_error, __base))
                .derived_ptr::<VmError>(offset_of_field!(VmError, __base));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        what: |__this| {
            std_runtime_error::what(LvalueRef::bind(
                (__this.const_cast())
                    .derived_ptr::<std_runtime_error>(offset_of_field!(std_runtime_error, __base)),
            ))
        },
    };
}
impl VmError {
    fn delete_virtual(__p: Ptr<VmError>) {
        let __p = (__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base));
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl VmError {
    fn destroy_virtual(this: LvalueRef<VmError>) {
        let __p = this.as_pointer();
        let __p = (__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base));
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl VmError {
    pub fn constructor_1(this: Ptr<Self>, m: LvalueRef<Const<Vec<i8>>>, mut pc: usize) {
        let m = m.const_cast();
        {
            temporary!(__tmp_127: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_126: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            std_runtime_error::constructor_1(
                field_ptr!(this, __base),
                LvalueRef::bind(temporary!(
                    __tmp_126 = Rc::new(RefCell::new({
                        let mut __s = {
                            let mut r = { (*m.upgrade().deref()).clone() };
                            r.pop();
                            (Ptr::<i8>::from_string_literal(b" at "))
                                .with_c_str(|__s| r.extend_from_slice(__s));
                            r.push(0);
                            r
                        };
                        __s.append_chars(
                            (*temporary!(
                                __tmp_127 = Rc::new(RefCell::new(
                                    u64::format_into(pc as u64, &mut std::fmt::NumBuffer::new())
                                        .bytes()
                                        .map(|__b| __b as i8)
                                        .chain([0])
                                        .collect::<Vec<_>>()
                                ))
                            )
                            .upgrade()
                            .deref())
                            .chars(),
                        );
                        __s
                    }))
                )),
            )
        };
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
        field!(field!(field!(this, __base), __base), __vptr).write(VPtr::new(&VmError::__VTABLE_0));
        field!(this, pc_).write(pc);
    }
    pub fn pc(this: LvalueRef<Const<Self>>) -> usize {
        let this = this.const_cast();
        return field!(this, pc_).read();
    }
    pub fn constructor_3(this: Ptr<Self>, _a0: LvalueRef<Const<VmError>>) {
        let _a0 = _a0.const_cast();
        std_runtime_error::constructor_3(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
        field!(field!(field!(this, __base), __base), __vptr).write(VPtr::new(&VmError::__VTABLE_0));
        field!(this, pc_).write(field!(_a0, pc_).read());
    }
    pub fn constructor_4(this: Ptr<Self>, _a0: RvalueRef<VmError>) {
        let _a0 = _a0.as_pointer();
        std_runtime_error::constructor_4(
            field_ptr!(this, __base),
            RvalueRef::bind(field_ptr!(_a0, __base)),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
        field!(field!(field!(this, __base), __base), __vptr).write(VPtr::new(&VmError::__VTABLE_0));
        field!(this, pc_).write({ (*_a0.upgrade().deref()).pc_ });
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Destructible, CopyAssignable, MoveAssignable)]
#[byte_size(136)]
pub struct Vm {
    #[offset(0)]
    #[byte_size(24)]
    st_: CxxVector<i64>,
    #[offset(24)]
    #[byte_size(24)]
    calls_: CxxVector<u64>,
    #[offset(48)]
    #[byte_size(64)]
    #[array_len(8)]
    mem_: Box<[i64]>,
    #[offset(112)]
    #[byte_size(8)]
    out_: Ptr<std_basic_ostream_char__std_char_traits_char__>,
    #[offset(120)]
    pc_: usize,
    #[offset(128)]
    run_: bool,
}
impl Vm {
    fn pop(this: LvalueRef<Self>) -> i64 {
        let this = this.as_pointer();
        if ((*this.upgrade().deref()).st_).empty() {
            {
                temporary!(__tmp_128: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                ::libcc2rs::throw(
                    {
                        let __p = Ptr::alloc(<VmError as ZeroInitialization>::zero_init());
                        VmError::constructor_1(
                            __p.clone(),
                            LvalueRef::bind(temporary!(
                                __tmp_128 = Rc::new(RefCell::new({
                                    let mut __bytes =
                                        (Ptr::<i8>::from_string_literal(b"underflow")).to_c_bytes();
                                    __bytes.push(0);
                                    __bytes
                                }))
                            )),
                            field!(this, pc_).read(),
                        );
                        __p
                    },
                    "VmError",
                    [
                        ("7VmError", |__p| Box::new(__p)),
                        ("St13runtime_error", |__p| {
                            Box::new((__p).map_non_null(|__p| field_ptr!(__p, __base)))
                        }),
                        ("St9exception", |__p| {
                            Box::new(
                                (__p).map_non_null(|__p| {
                                    field_ptr!(field_ptr!(__p, __base), __base)
                                }),
                            )
                        }),
                    ],
                )
            };
        }
        let mut v: i64 = ({ ((*this.upgrade().deref()).st_).back() }).read();
        CxxVector::pop_back((field_ptr!(this, st_)).bind_lvalue());
        return v;
    }
    fn push(this: LvalueRef<Self>, mut a: i32) {
        let this = this.as_pointer();
        CxxVector::push_back((field_ptr!(this, st_)).bind_lvalue(), a as i64);
    }
    fn jmp(this: LvalueRef<Self>, mut a: i32) {
        let this = this.as_pointer();
        field!(this, pc_).write(a as usize);
    }
    fn jz(this: LvalueRef<Self>, mut a: i32) {
        let this = this.as_pointer();
        if !(({ Vm::pop(LvalueRef::bind(this.clone())) }) != 0) {
            field!(this, pc_).write(a as usize);
        }
    }
    fn load(this: LvalueRef<Self>, mut a: i32) {
        let this = this.as_pointer();
        CxxVector::push_back(
            (field_ptr!(this, st_)).bind_lvalue(),
            ({
                array_at_180(
                    LvalueRef::bind(field_ref!(this, mem_).as_pointer()),
                    a as usize,
                )
            })
            .as_pointer()
            .read(),
        );
    }
    fn store(this: LvalueRef<Self>, mut a: i32) {
        let this = this.as_pointer();
        let __rhs = { Vm::pop(LvalueRef::bind(this.clone())) };
        ({
            array_at_180(
                LvalueRef::bind(field_ref!(this, mem_).as_pointer()),
                a as usize,
            )
        })
        .as_pointer()
        .write(__rhs);
    }
    fn print(this: LvalueRef<Self>, mut _a0: i32) {
        let this = this.as_pointer();
        operator_shl_145(
            LvalueRef::bind(
                ({
                    std_basic_ostream_char__std_char_traits_char__::operator_shl_11(
                        LvalueRef::bind((field!(this, out_).cloned()).clone()),
                        { Vm::pop(LvalueRef::bind(this.clone())) },
                    )
                })
                .as_pointer(),
            ),
            ' ' as i8,
        );
    }
    fn call(this: LvalueRef<Self>, mut a: i32) {
        let this = this.as_pointer();
        CxxVector::push_back(
            (field_ptr!(this, calls_)).bind_lvalue(),
            field!(this, pc_).read() as u64,
        );
        field!(this, pc_).write(a as usize);
    }
    fn ret(this: LvalueRef<Self>, mut _a0: i32) {
        let this = this.as_pointer();
        let __rhs = (({ ((*this.upgrade().deref()).calls_).back() }).read()) as usize;
        field!(this, pc_).write(__rhs);
        CxxVector::pop_back((field_ptr!(this, calls_)).bind_lvalue());
    }
    fn halt(this: LvalueRef<Self>, mut _a0: i32) {
        let this = this.as_pointer();
        field!(this, run_).write(false);
    }
    pub fn constructor_1(
        this: Ptr<Self>,
        o: LvalueRef<std_basic_ostream_char__std_char_traits_char__>,
    ) {
        let o = o.as_pointer();
        CxxVector::construct(field_ptr!(this, st_), ());
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, st_)));
            }
        });
        CxxVector::construct(field_ptr!(this, calls_), ());
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, calls_)));
            }
        });
        field!(this, mem_).write(Box::<[i64]>::from(std::array::from_fn::<_, 8, _>(|_| {
            0_i64
        })));
        field!(this, out_).write((o).clone());
        field!(this, pc_).write(0_usize);
        field!(this, run_).write(true);
    }
    pub fn exec(this: LvalueRef<Self>, p: LvalueRef<Const<CxxVector<Insn>>>) {
        let this = this.as_pointer();
        let p = p.const_cast();
        {
            field!(this, pc_).write(0_usize);
            field!(this, run_).write(true)
        };
        'loop_: while (field!(this, run_).read())
            && ({ field!(this, pc_).read() } < { (*p.upgrade().deref()).size() })
        {
            let __decomp_181: Value<Insn> = Rc::new(RefCell::new(
                *{
                    let mut __tmp_129 = { field!(this, pc_).with_mut(|__v| __v.postfix_inc()) };
                    { (*p.upgrade().deref()).element(__tmp_129) }
                }
                .upgrade()
                .deref(),
            ));
            {
                (elem!(
                    table__179.with(|v| v.decay()),
                    { (*__decomp_181.borrow()).op } as usize
                )
                .read())
                .call(LvalueRef::bind((this).clone()), {
                    (*__decomp_181.borrow()).arg
                })
            };
        }
    }
    pub fn constructor_4(this: Ptr<Self>, _a0: RvalueRef<Vm>) {
        let _a0 = _a0.as_pointer();
        CxxVector::construct(
            field_ptr!(this, st_),
            ((field_ptr!(_a0, st_)).bind_rvalue(),),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, st_)));
            }
        });
        CxxVector::construct(
            field_ptr!(this, calls_),
            ((field_ptr!(_a0, calls_)).bind_rvalue(),),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, calls_)));
            }
        });
        {
            (field_ptr!(this, mem_))
                .write((0..8).map(|_| ZeroInitialization::zero_init()).collect());
            let __p: Ptr<i64> = (field_ptr!(this, mem_)).decay();
            for __i in 0..8 {
                Constructor::construct(
                    __p.offset(__i),
                    ((field_ref!(_a0, mem_).decay()).offset(__i).bind_rvalue(),),
                );
            }
        };
        field!(this, out_).write(({ (*_a0.upgrade().deref()).out_.clone() }).clone());
        field!(this, pc_).write({ (*_a0.upgrade().deref()).pc_ });
        field!(this, run_).write({ (*_a0.upgrade().deref()).run_ });
    }
    fn bin_2_struct_std_plus_void_(this: LvalueRef<Self>, mut _a0: i32) {
        let this = this.as_pointer();
        let b: Value<i64> = Rc::new(RefCell::new({ Vm::pop(LvalueRef::bind(this.clone())) }));
        let a: Value<i64> = Rc::new(RefCell::new({ Vm::pop(LvalueRef::bind(this.clone())) }));
        {
            temporary!(__tmp_130: Value<std_plus_void_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            CxxVector::push_back((field_ptr!(this, st_)).bind_lvalue(), {
                std_plus_void_::operator_call_1_long_ref_long_ref(
                    LvalueRef::bind(temporary!(
                        __tmp_130 = Rc::new(RefCell::new(<std_plus_void_>::default()))
                    )),
                    LvalueRef::bind(a.as_pointer()),
                    LvalueRef::bind(b.as_pointer()),
                )
            })
        };
    }
    fn bin_2_struct_std_minus_void_(this: LvalueRef<Self>, mut _a0: i32) {
        let this = this.as_pointer();
        let b: Value<i64> = Rc::new(RefCell::new({ Vm::pop(LvalueRef::bind(this.clone())) }));
        let a: Value<i64> = Rc::new(RefCell::new({ Vm::pop(LvalueRef::bind(this.clone())) }));
        {
            temporary!(__tmp_131: Value<std_minus_void_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            CxxVector::push_back((field_ptr!(this, st_)).bind_lvalue(), {
                std_minus_void_::operator_call_1_long_ref_long_ref(
                    LvalueRef::bind(temporary!(
                        __tmp_131 = Rc::new(RefCell::new(<std_minus_void_>::default()))
                    )),
                    LvalueRef::bind(a.as_pointer()),
                    LvalueRef::bind(b.as_pointer()),
                )
            })
        };
    }
    fn bin_2_struct_std_multiplies_void_(this: LvalueRef<Self>, mut _a0: i32) {
        let this = this.as_pointer();
        let b: Value<i64> = Rc::new(RefCell::new({ Vm::pop(LvalueRef::bind(this.clone())) }));
        let a: Value<i64> = Rc::new(RefCell::new({ Vm::pop(LvalueRef::bind(this.clone())) }));
        {
            temporary!(__tmp_132: Value<std_multiplies_void_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            CxxVector::push_back((field_ptr!(this, st_)).bind_lvalue(), {
                std_multiplies_void_::operator_call_1_long_ref_long_ref(
                    LvalueRef::bind(temporary!(
                        __tmp_132 = Rc::new(RefCell::new(<std_multiplies_void_>::default()))
                    )),
                    LvalueRef::bind(a.as_pointer()),
                    LvalueRef::bind(b.as_pointer()),
                )
            })
        };
    }
}
thread_local!(
    static table__179: Value<Box<[MemberFunctionPointer<FnPtr<fn(LvalueRef<Vm>, i32)>>]>> =
        Rc::new(RefCell::new(Box::<
            [MemberFunctionPointer<FnPtr<fn(LvalueRef<Vm>, i32)>>],
        >::from([
            MemberFunctionPointer::new(FnPtr::<fn(LvalueRef<Vm>, i32)>::new(Vm::push)),
            MemberFunctionPointer::new(FnPtr::<fn(LvalueRef<Vm>, i32)>::new(
                Vm::bin_2_struct_std_plus_void_,
            )),
            MemberFunctionPointer::new(FnPtr::<fn(LvalueRef<Vm>, i32)>::new(
                Vm::bin_2_struct_std_minus_void_,
            )),
            MemberFunctionPointer::new(FnPtr::<fn(LvalueRef<Vm>, i32)>::new(
                Vm::bin_2_struct_std_multiplies_void_,
            )),
            MemberFunctionPointer::new(FnPtr::<fn(LvalueRef<Vm>, i32)>::new(Vm::jmp)),
            MemberFunctionPointer::new(FnPtr::<fn(LvalueRef<Vm>, i32)>::new(Vm::jz)),
            MemberFunctionPointer::new(FnPtr::<fn(LvalueRef<Vm>, i32)>::new(Vm::load)),
            MemberFunctionPointer::new(FnPtr::<fn(LvalueRef<Vm>, i32)>::new(Vm::store)),
            MemberFunctionPointer::new(FnPtr::<fn(LvalueRef<Vm>, i32)>::new(Vm::print)),
            MemberFunctionPointer::new(FnPtr::<fn(LvalueRef<Vm>, i32)>::new(Vm::call)),
            MemberFunctionPointer::new(FnPtr::<fn(LvalueRef<Vm>, i32)>::new(Vm::ret)),
            MemberFunctionPointer::new(FnPtr::<fn(LvalueRef<Vm>, i32)>::new(Vm::halt)),
        ])));
);
pub fn assemble_182(
    __return: Ptr<CxxVector<Insn>>,
    in_: LvalueRef<std_basic_istream_char__std_char_traits_char__>,
) {
    let in_ = in_.as_pointer();
    object!(ops, std_map_std_basic_string_char__std_char_traits_char___std_allocator_char____Op__std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___::constructor_1());
    {
        let mut i: i32 = 0;
        'loop_: while i <= (Op_Halt as i32) {
            'for_body: {
                object!(os, std_basic_ostringstream_char__std_char_traits_char___std_allocator_char__::constructor_1());
                operator_shl_177(
                    LvalueRef::bind(field_ptr!(os.as_pointer(), __base)),
                    (i) as Op,
                );
                {
                    temporary!(__tmp_133: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                    (  { let __object = ops .as_pointer() ; temporary!(__tmp_133,   { std_basic_ostringstream_char__std_char_traits_char___std_allocator_char__::str_18 ( LvalueRef::bind(os .as_pointer() ) , __tmp_133.as_pointer() , ) }   ); std_map_std_basic_string_char__std_char_traits_char___std_allocator_char____Op__std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___ :: operator_index_5 ( LvalueRef::bind(__object) , RvalueRef ::bind ( __tmp_133.as_pointer() ) , ) }   ).as_pointer() .write(   ( i ) as Op   )
                };
            }
            i.prefix_inc();
        }
    }
    object!(labels, std_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int__std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___::constructor_1());
    object!(mut fix, CxxVector<(Value<u64>, Value<Vec<i8>>)>, |fix| {
        CxxVector::construct(fix, ())
    });
    object!(p, CxxVector<Insn>, |p| CxxVector::construct(p.clone(), ()));
    let line: Value<Vec<i8>> = Rc::new(RefCell::new(vec![0]));
    let _dtor_line = DestroyGuard::new(&line);
    let mut no: i32 = 0;
    'loop_: while {
        std_basic_ios_char__std_char_traits_char__::to_bool(LvalueRef::bind(
            field!(
                ({
                    getline_151(
                        LvalueRef::bind((in_).clone()),
                        LvalueRef::bind(line.as_pointer()),
                    )
                })
                .as_pointer(),
                __vbase_ptr
            )
            .cloned(),
        ))
    } {
        no.prefix_inc();
        {
            let mut c: usize = (*line.borrow()).find_chars(&[';' as i8], 0_usize);
            if c != usize::MAX {
                {
                    throwing_basic_string_erase_183(
                        LvalueRef::bind(line.as_pointer()),
                        c,
                        usize::MAX,
                    )
                };
            }
        }
        object!(ls, std_basic_istringstream_char__std_char_traits_char___std_allocator_char__::constructor_3(LvalueRef::bind(line .as_pointer() ),  8 as std__Ios_Openmode   ));
        let w: Value<Vec<i8>> = Rc::new(RefCell::new(vec![0]));
        let _dtor_w = DestroyGuard::new(&w);
        if {
            std_basic_ios_char__std_char_traits_char__::operator_not(LvalueRef::bind(
                ({
                    operator_shr_150(
                        LvalueRef::bind(field_ptr!(ls.as_pointer(), __base)),
                        LvalueRef::bind(w.as_pointer()),
                    )
                })
                .as_pointer()
                .with(|__s| (__s).__vbase_ptr.clone()),
            ))
        } {
            continue 'loop_;
        }
        if (({
            let __n = (*w.borrow()).len() - 2;
            w.decay().offset((__n) as isize)
        }
        .read()) as i32)
            == ((':' as i8) as i32)
        {
            {
                temporary!(__tmp_134: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                let __rhs = ((*p.borrow()).size()) as i32;
                (  { let __object = labels .as_pointer() ; temporary!(__tmp_134,   { throwing_basic_string_substr_49 ( __tmp_134.as_pointer() , LvalueRef ::bind ( w .as_pointer() ) , 0_usize , { (  ( *w.borrow()  ).len() - 1  ) . wrapping_sub ( 1_usize )  } , ) }   ); std_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int__std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___ :: operator_index_5 ( LvalueRef::bind(__object) , RvalueRef ::bind ( __tmp_134.as_pointer() ) , ) }   ).as_pointer() .write( __rhs )
            };
            continue 'loop_;
        }
        let it : Value<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___false_ > = Rc::new(RefCell::new(  { std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op____true_::find_56 ( LvalueRef::bind(field_ptr!(ops .as_pointer() , __base) ) , LvalueRef ::bind ( w .as_pointer() ) , ) }   )) ;
        if {
            temporary!(__tmp_135: Value<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                temporary!(
                    __tmp_135 = Rc::new(RefCell::new({
                        std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op____true_::end_21 ( LvalueRef::bind(field_ptr!(ops .as_pointer() , __base) ) , )
                    }))
                );
                operator_eq_172(
                    LvalueRef::bind(it.as_pointer()),
                    LvalueRef::bind(__tmp_135.as_pointer()),
                )
            }
        } {
            {
                temporary!(__tmp_137: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                temporary!(__tmp_136: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                ::libcc2rs::throw(
                    {
                        let __p =
                            Ptr::alloc(<std_invalid_argument as ZeroInitialization>::zero_init());
                        std_invalid_argument::constructor_1(
                            __p.clone(),
                            LvalueRef::bind(temporary!(
                                __tmp_136 = Rc::new(RefCell::new({
                                    let mut __s = {
                                        let mut __tmp2 = {
                                            let mut __s =
                                                (Ptr::<i8>::from_string_literal(b"line "))
                                                    .to_c_bytes();
                                            __s.extend_from_slice(
                                                &(*temporary!(
                                                    __tmp_137 = Rc::new(RefCell::new(
                                                        i32::format_into(
                                                            no,
                                                            &mut std::fmt::NumBuffer::new()
                                                        )
                                                        .bytes()
                                                        .map(|__b| __b as i8)
                                                        .chain([0])
                                                        .collect::<Vec<_>>()
                                                    ))
                                                )
                                                .upgrade()
                                                .deref()),
                                            );
                                            __s
                                        };
                                        __tmp2.pop();
                                        (Ptr::<i8>::from_string_literal(b": "))
                                            .with_c_str(|__s| __tmp2.extend_from_slice(__s));
                                        __tmp2.push(0);
                                        __tmp2
                                    };
                                    __s.append_chars((*w.borrow()).chars());
                                    __s
                                }))
                            )),
                        );
                        __p
                    },
                    "std::invalid_argument",
                    [
                        ("St16invalid_argument", |__p| Box::new(__p)),
                        ("St11logic_error", |__p| {
                            Box::new((__p).map_non_null(|__p| field_ptr!(__p, __base)))
                        }),
                        ("St9exception", |__p| {
                            Box::new(
                                (__p).map_non_null(|__p| {
                                    field_ptr!(field_ptr!(__p, __base), __base)
                                }),
                            )
                        }),
                    ],
                )
            };
        }
        let mut in_ : Insn = Insn { op : (*(  * ( { std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___false_ :: operator_arrow ( LvalueRef::bind(it .as_pointer() ) , ) } ) .upgrade().deref()   ).1.borrow()) , arg : 0 , } ;
        {
            let a: Value<Vec<i8>> = Rc::new(RefCell::new(vec![0]));
            let _dtor_a = DestroyGuard::new(&a);
            if {
                std_basic_ios_char__std_char_traits_char__::to_bool(LvalueRef::bind(
                    field!(
                        ({
                            operator_shr_150(
                                LvalueRef::bind(field_ptr!(ls.as_pointer(), __base)),
                                LvalueRef::bind(a.as_pointer()),
                            )
                        })
                        .as_pointer(),
                        __vbase_ptr
                    )
                    .cloned(),
                ))
            } {
                let used: Value<usize> = Rc::new(RefCell::new(0_usize));
                match ::libcc2rs::catch::<()>(&["St16invalid_argument"], || {
                    in_.arg = { stoi_184(LvalueRef::bind(a.as_pointer()), used.as_pointer(), 0) };
                    ::libcc2rs::Flow::Next
                }) {
                    Ok(::libcc2rs::Flow::Next) => {}
                    Err(__caught) => {
                        if let Some(__thrown) =
                            __caught.get::<Ptr<std_invalid_argument>>("St16invalid_argument")
                        {
                            CxxVector::emplace_back(
                                &mut fix,
                                (
                                    <RvalueRef<u64>>::bind(
                                        ({ Rc::new(RefCell::new(((*p.borrow()).size()) as u64)) })
                                            .as_pointer(),
                                    ),
                                    <LvalueRef<Vec<i8>>>::bind(a.as_pointer()),
                                ),
                            );
                        } else {
                            unreachable!()
                        }
                    }
                    _ => unreachable!(),
                };
            }
        }
        CxxVector::push_back((p.as_pointer()).bind_lvalue(), in_);
    }
    {
        let __begin1: Value<RandomAccessIterator<(Value<u64>, Value<Vec<i8>>)>> =
            Rc::new(RefCell::new((fix).begin()));
        let __end1: Value<RandomAccessIterator<(Value<u64>, Value<Vec<i8>>)>> =
            Rc::new(RefCell::new((fix).end()));
        'loop_: for _ in Iterator::new(
            (__begin1.as_pointer()).bind_lvalue(),
            (__end1.as_pointer()).bind_lvalue_const(),
        ) {
            let __decomp_185: Ptr<(Value<u64>, Value<Vec<i8>>)> =
                (Indirection::indirection((__begin1.as_pointer()).bind_lvalue_const()))
                    .as_pointer();
            let i: Ptr<u64> = {
                (*__decomp_185.upgrade().deref())
                    .get_value::<0>()
                    .as_pointer()
            };
            let l: Ptr<Vec<i8>> = {
                (*__decomp_185.upgrade().deref())
                    .get_value::<1>()
                    .as_pointer()
            };
            let __rhs =  (  { std_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int__std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___::at_6 ( LvalueRef::bind(labels .as_pointer() ) , LvalueRef ::bind ( (l ).clone() ) , ) }   ).as_pointer().read()  ;
            field!({ (*p.borrow()).element((i.read()) as usize) }, arg).write(__rhs);
        }
    }
    CxxVector::construct(__return.clone(), ((p.as_pointer()).bind_rvalue(),));
    return;
}
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(24)]
pub struct Registry { #[offset(0)] #[byte_size(24)] f_ : std_map_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr____std_less_std_type_index___std_allocator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____ , }
impl Registry {
    pub fn constructor_1(this: Ptr<Self>) {
        std_map_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr____std_less_std_type_index___std_allocator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____::constructor_1(field_ptr!(this, f_)) ;
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, f_)));
            }
        });
    }
    pub fn constructor_2(this: Ptr<Self>, _a0: LvalueRef<Const<Registry>>) {
        let _a0 = _a0.const_cast();
        std_map_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr____std_less_std_type_index___std_allocator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____::constructor_3(field_ptr!(this, f_), LvalueRef::bind(field_ptr!(_a0 , f_) )) ;
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, f_)));
            }
        });
    }
    pub fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<Registry>) {
        let _a0 = _a0.as_pointer();
        std_map_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr____std_less_std_type_index___std_allocator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____::constructor_4(field_ptr!(this, f_), RvalueRef::bind(field_ptr!(_a0 , f_) )) ;
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, f_)));
            }
        });
    }
    pub fn reg_1_int_class__lambda_at_program_virtual_machine_cpp_231_14_(
        this: LvalueRef<Self>,
        f: FnPtr<fn(Ptr<Vec<i8>>, i32)>,
    ) -> LvalueRef<Registry> {
        let this = this.as_pointer();
        let f: Value<FnPtr<fn(Ptr<Vec<i8>>, i32)>> = Rc::new(RefCell::new(f));
        {
            temporary!(__tmp_138: Value<std_type_index > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_139: Value<FnPtr<fn(Ptr< Vec<i8> > ,AnyPtr ,)> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                temporary!(
                    __tmp_139 = Rc::new(RefCell::new(lambda!(
                        {
                            let f: Value<FnPtr<fn(Ptr<Vec<i8>>, i32)>> =
                                Rc::new(RefCell::new((*f.borrow()).copy_from()));
                        },
                        |__return: Ptr<Vec<i8>>, mut p: AnyPtr| {
                            {
                                (*f.borrow())
                                    .call(__return.clone(), p.reinterpret_cast::<i32>().read())
                            };
                            return;
                        }
                    )))
                );
                std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr__ :: operator_assign_10_class__lambda_at_program_virtual_machine_cpp_160_21__0 ( LvalueRef::bind((  { let __object = field_ptr!(this , f_) ; temporary!(__tmp_138, std_type_index::constructor_1(__tmp_138.as_pointer(), LvalueRef::bind((  { type_info_of_155 ( Ptr::<i8 >::from_string_literal(b"i" ) , ) }   ).const_cast() )) ); std_map_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr____std_less_std_type_index___std_allocator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____ :: operator_index_5 ( LvalueRef::bind(__object) , RvalueRef ::bind ( __tmp_138.as_pointer() ) , ) }   ).as_pointer() ) , RvalueRef ::bind ( __tmp_139.as_pointer() ) , )
            }
        };
        return LvalueRef::bind((this).clone());
    }
    pub fn reg_1_class_std_basic_string_char__class__lambda_at_program_virtual_machine_cpp_233_24_(
        this: LvalueRef<Self>,
        f: FnPtr<fn(Ptr<Vec<i8>>, LvalueRef<Const<Vec<i8>>>)>,
    ) -> LvalueRef<Registry> {
        let this = this.as_pointer();
        let f: Value<FnPtr<fn(Ptr<Vec<i8>>, LvalueRef<Const<Vec<i8>>>)>> = Rc::new(RefCell::new(f));
        {
            temporary!(__tmp_140: Value<std_type_index > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_141: Value<FnPtr<fn(Ptr< Vec<i8> > ,AnyPtr ,)> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                temporary!(
                    __tmp_141 = Rc::new(RefCell::new(lambda!(
                        {
                            let f: Value<FnPtr<fn(Ptr<Vec<i8>>, LvalueRef<Const<Vec<i8>>>)>> =
                                Rc::new(RefCell::new((*f.borrow()).copy_from()));
                        },
                        |__return: Ptr<Vec<i8>>, mut p: AnyPtr| {
                            {
                                (*f.borrow()).call(
                                    __return.clone(),
                                    LvalueRef::bind(p.reinterpret_cast::<Vec<i8>>()),
                                )
                            };
                            return;
                        }
                    )))
                );
                std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr__ :: operator_assign_10_class__lambda_at_program_virtual_machine_cpp_160_21__0_2 ( LvalueRef::bind((  { let __object = field_ptr!(this , f_) ; temporary!(__tmp_140, std_type_index::constructor_1(__tmp_140.as_pointer(), LvalueRef::bind((  { type_info_of_155 ( Ptr::<i8 >::from_string_literal(b"NSt7__cxx1112basic_stringIcSt11char_traitsIcESaIcEEE" ) , ) }   ).const_cast() )) ); std_map_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr____std_less_std_type_index___std_allocator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____ :: operator_index_5 ( LvalueRef::bind(__object) , RvalueRef ::bind ( __tmp_140.as_pointer() ) , ) }   ).as_pointer() ) , RvalueRef ::bind ( __tmp_141.as_pointer() ) , )
            }
        };
        return LvalueRef::bind((this).clone());
    }
    pub fn show_2_int(
        this: LvalueRef<Const<Self>>,
        __return: Ptr<Vec<i8>>,
        t: LvalueRef<Const<i32>>,
    ) {
        let this = this.const_cast();
        let t = t.const_cast();
        let it : Value<std___cpp2rust_tree_iterator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____true_ > = Rc::new(RefCell::new({ temporary!(__tmp_142: Value<std_type_index > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));  { let __object = field_ptr!(field_ptr!(this , f_) , __base) ; temporary!(__tmp_142, std_type_index::constructor_1(__tmp_142.as_pointer(), LvalueRef::bind((  { type_info_of_155 ( Ptr::<i8 >::from_string_literal(b"i" ) , ) }   ).const_cast() )) ); std___cpp2rust_tree_std_type_index__std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std___cpp2rust_key_of_map_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std_less_std_type_index___std_allocator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr______true_::find_57 ( LvalueRef::bind(__object) , LvalueRef ::bind ( __tmp_142.as_pointer() ) , ) }   } )) ;
        if {
            temporary!(__tmp_143: Value<std___cpp2rust_tree_iterator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                temporary!(
                    __tmp_143 = Rc::new(RefCell::new({
                        std___cpp2rust_tree_std_type_index__std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std___cpp2rust_key_of_map_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std_less_std_type_index___std_allocator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr______true_::end_22 ( LvalueRef::bind(field_ptr!(field_ptr!(this , f_) , __base) ) , )
                    }))
                );
                operator_eq_173(
                    LvalueRef::bind(it.as_pointer()),
                    LvalueRef::bind(__tmp_143.as_pointer()),
                )
            }
        } {
            (__return.clone()).write({
                let mut __bytes = (Ptr::<i8>::from_string_literal(b"?")).to_c_bytes();
                __bytes.push(0);
                __bytes
            });
        } else {
            std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr__ :: operator_call ( LvalueRef::bind({ (  * ( { std___cpp2rust_tree_iterator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____true_ :: operator_arrow ( LvalueRef::bind(it .as_pointer() ) , ) } ) .upgrade().deref()   ).1 .as_pointer()  }) , __return.clone() , (  t   ).to_any() , ) ;
        };
        return;
    }
    pub fn show_2_class_std_basic_string_char_(
        this: LvalueRef<Const<Self>>,
        __return: Ptr<Vec<i8>>,
        t: LvalueRef<Const<Vec<i8>>>,
    ) {
        let this = this.const_cast();
        let t = t.const_cast();
        let it : Value<std___cpp2rust_tree_iterator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____true_ > = Rc::new(RefCell::new({ temporary!(__tmp_144: Value<std_type_index > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));  { let __object = field_ptr!(field_ptr!(this , f_) , __base) ; temporary!(__tmp_144, std_type_index::constructor_1(__tmp_144.as_pointer(), LvalueRef::bind((  { type_info_of_155 ( Ptr::<i8 >::from_string_literal(b"NSt7__cxx1112basic_stringIcSt11char_traitsIcESaIcEEE" ) , ) }   ).const_cast() )) ); std___cpp2rust_tree_std_type_index__std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std___cpp2rust_key_of_map_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std_less_std_type_index___std_allocator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr______true_::find_57 ( LvalueRef::bind(__object) , LvalueRef ::bind ( __tmp_144.as_pointer() ) , ) }   } )) ;
        if {
            temporary!(__tmp_145: Value<std___cpp2rust_tree_iterator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                temporary!(
                    __tmp_145 = Rc::new(RefCell::new({
                        std___cpp2rust_tree_std_type_index__std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std___cpp2rust_key_of_map_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std_less_std_type_index___std_allocator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr______true_::end_22 ( LvalueRef::bind(field_ptr!(field_ptr!(this , f_) , __base) ) , )
                    }))
                );
                operator_eq_173(
                    LvalueRef::bind(it.as_pointer()),
                    LvalueRef::bind(__tmp_145.as_pointer()),
                )
            }
        } {
            (__return.clone()).write({
                let mut __bytes = (Ptr::<i8>::from_string_literal(b"?")).to_c_bytes();
                __bytes.push(0);
                __bytes
            });
        } else {
            std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr__ :: operator_call ( LvalueRef::bind({ (  * ( { std___cpp2rust_tree_iterator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____true_ :: operator_arrow ( LvalueRef::bind(it .as_pointer() ) , ) } ) .upgrade().deref()   ).1 .as_pointer()  }) , __return.clone() , (  t   ).to_any() , ) ;
        };
        return;
    }
    pub fn show_2_double(
        this: LvalueRef<Const<Self>>,
        __return: Ptr<Vec<i8>>,
        t: LvalueRef<Const<f64>>,
    ) {
        let this = this.const_cast();
        let t = t.const_cast();
        let it : Value<std___cpp2rust_tree_iterator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____true_ > = Rc::new(RefCell::new({ temporary!(__tmp_146: Value<std_type_index > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));  { let __object = field_ptr!(field_ptr!(this , f_) , __base) ; temporary!(__tmp_146, std_type_index::constructor_1(__tmp_146.as_pointer(), LvalueRef::bind((  { type_info_of_155 ( Ptr::<i8 >::from_string_literal(b"d" ) , ) }   ).const_cast() )) ); std___cpp2rust_tree_std_type_index__std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std___cpp2rust_key_of_map_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std_less_std_type_index___std_allocator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr______true_::find_57 ( LvalueRef::bind(__object) , LvalueRef ::bind ( __tmp_146.as_pointer() ) , ) }   } )) ;
        if {
            temporary!(__tmp_147: Value<std___cpp2rust_tree_iterator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                temporary!(
                    __tmp_147 = Rc::new(RefCell::new({
                        std___cpp2rust_tree_std_type_index__std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std___cpp2rust_key_of_map_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std_less_std_type_index___std_allocator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr______true_::end_22 ( LvalueRef::bind(field_ptr!(field_ptr!(this , f_) , __base) ) , )
                    }))
                );
                operator_eq_173(
                    LvalueRef::bind(it.as_pointer()),
                    LvalueRef::bind(__tmp_147.as_pointer()),
                )
            }
        } {
            (__return.clone()).write({
                let mut __bytes = (Ptr::<i8>::from_string_literal(b"?")).to_c_bytes();
                __bytes.push(0);
                __bytes
            });
        } else {
            std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr__ :: operator_call ( LvalueRef::bind({ (  * ( { std___cpp2rust_tree_iterator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____true_ :: operator_arrow ( LvalueRef::bind(it .as_pointer() ) , ) } ) .upgrade().deref()   ).1 .as_pointer()  }) , __return.clone() , (  t   ).to_any() , ) ;
        };
        return;
    }
}
pub fn crc_186(s: LvalueRef<Const<Vec<i8>>>) -> u32 {
    let s = s.const_cast();
    let mut c: u32 = !0_u32;
    {
        let __begin1: Value<RandomAccessIterator<i8>> =
            Rc::new(RefCell::new(RandomAccessIterator::Vec(s.decay())));
        let __end1: Value<RandomAccessIterator<i8>> = Rc::new(RefCell::new(
            RandomAccessIterator::Vec((s.decay()).to_last()),
        ));
        'loop_: for _ in Iterator::new(
            (__begin1.as_pointer()).bind_lvalue(),
            (__end1.as_pointer()).bind_lvalue_const(),
        ) {
            let mut ch: u8 =
                ((Indirection::indirection((__begin1.as_pointer()).bind_lvalue_const()))
                    .const_cast()
                    .read()) as u8;
            c = (elem!(
                t_187.with(|v| v.decay()),
                ((c ^ (ch as u32)) & 255_u32) as usize
            )
            .read())
                ^ (c >> 8);
        }
    }
    return !c;
}
thread_local!(
    static t_187: Value<Box<[u32]>> = Rc::new(RefCell::new({
        let __v: Value<Box<[u32]>> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        {
            ({
                (FnPtr::<fn(Ptr<Box<[u32]>>)>::new(|__return: Ptr<Box<[u32]>>| {
                    let a: Value<Box<[u32]>> =
                        Rc::new(RefCell::new(Box::<[u32]>::from(std::array::from_fn::<
                            _,
                            256,
                            _,
                        >(
                            |_| 0_u32
                        ))));
                    {
                        let mut i: u32 = 0_u32;
                        'loop_: while i < 256_u32 {
                            'for_body: {
                                let mut c: u32 = i;
                                {
                                    let mut k: i32 = 0;
                                    'loop_: while k < 8 {
                                        'for_body: {
                                            c = if (c & 1_u32) != 0 {
                                                3988292384_u32 ^ (c >> 1)
                                            } else {
                                                c >> 1
                                            };
                                        }
                                        k.prefix_inc();
                                    }
                                }
                                (*a.borrow_mut())[i as usize] = c;
                            }
                            i.prefix_inc();
                        }
                    }
                    {
                        (__return.clone())
                            .write((0..256).map(|_| ZeroInitialization::zero_init()).collect());
                        let __p: Ptr<u32> = (__return.clone()).decay();
                        for __i in 0..256 {
                            Constructor::construct(
                                __p.offset(__i),
                                ((a.decay()).offset(__i).bind_rvalue(),),
                            );
                        }
                    };
                    return;
                }))
                .clone()
            })
            .call(__v.as_pointer())
        };
        Rc::try_unwrap(__v).ok().unwrap().into_inner()
    }));
);
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    object!(
        src,
        std_basic_istringstream_char__std_char_traits_char___std_allocator_char__,
        |src| {
            temporary!(__tmp_148: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            std_basic_istringstream_char__std_char_traits_char___std_allocator_char__::constructor_3(
                src.clone(),
                LvalueRef::bind(temporary!(
                    __tmp_148 = Rc::new(RefCell::new({
                        let mut __bytes = (Ptr::<i8 >::from_string_literal(b"\n  push 5\n  store 0        ; n\n  push 1\n  store 1\nloop: \n  load 0\n  jz done\n  load 1\n  load 0\n  mul\n  store 1\n  load 0\n  push 0x1\n  sub\n  store 0\n  jmp loop\ndone:\n  load 1\n  print\n  call f\n  halt\nf:\n  push 7\n  print\n  ret\n" ) ).to_c_bytes();
                        __bytes.push(0);
                        __bytes
                    }))
                )),
                8 as std__Ios_Openmode,
            )
        }
    );
    object!(p, CxxVector<Insn>, |p| ({
        assemble_182(
            p.clone(),
            LvalueRef::bind(field_ptr!(src.as_pointer(), __base)),
        )
    }));
    object!(
        out,
        std_basic_ostringstream_char__std_char_traits_char___std_allocator_char__::constructor_1()
    );
    object!(
        vm,
        Vm::constructor_1(LvalueRef::bind(field_ptr!(out.as_pointer(), __base)))
    );
    {
        Vm::exec(
            LvalueRef::bind(vm.as_pointer()),
            LvalueRef::bind(p.as_pointer()),
        )
    };
    {
        let __chain0: Ptr<std_basic_ostream_char__std_char_traits_char__> = {
            temporary!(__tmp_149: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            (  { let _out: Ptr< std_basic_ostream_char__std_char_traits_char__ >  = (  { operator_shl_145 ( LvalueRef ::bind ( (  { std_basic_ostream_char__std_char_traits_char__ :: operator_shl_12 ( LvalueRef::bind(cout_165.with(|v| v.as_pointer()) ) , {   ( ( *p.borrow()  ).size() ) as u64    } , ) }   ).as_pointer() ) ,   ' ' as i8   , ) }   ).as_pointer() ; temporary!(__tmp_149,   { std_basic_ostringstream_char__std_char_traits_char___std_allocator_char__::str_18 ( LvalueRef::bind(out .as_pointer() ) , __tmp_149.as_pointer() , ) }   ); operator_shl_148 ( LvalueRef ::bind ( _out ) , LvalueRef ::bind ( __tmp_149.as_pointer() ) , ) }   ).as_pointer()
        };
        operator_shl_145(
            LvalueRef::bind(
                ({
                    operator_shl_177(
                        LvalueRef::bind(
                            ({
                                operator_shl_177(
                                    LvalueRef::bind((__chain0).clone()),
                                    field!({ (*p.borrow()).element(0_usize) }, op).read(),
                                )
                            })
                            .as_pointer(),
                        ),
                        field!({ (*p.borrow()).back() }, op).read(),
                    )
                })
                .as_pointer(),
            ),
            '\n' as i8,
        );
    }
    match ::libcc2rs::catch::<()>(&["7VmError"], || {
        {
            temporary!(__tmp_150: Value<CxxVector<Insn> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                temporary!(
                    __tmp_150,
                    CxxVector::construct(
                        __tmp_150.as_pointer(),
                        (((Rc::new(RefCell::new(CxxInitializerList::new(
                            (Rc::new(RefCell::new(Box::<[_]>::from([Insn {
                                op: Op_Add,
                                arg: 0,
                            },]))))
                            .decay(),
                            1
                        ))))
                        .as_pointer())
                        .bind_parameter_object(),)
                    )
                );
                Vm::exec(
                    LvalueRef::bind(vm.as_pointer()),
                    LvalueRef::bind(__tmp_150.as_pointer()),
                )
            }
        };
        ::libcc2rs::Flow::Next
    }) {
        Ok(::libcc2rs::Flow::Next) => {}
        Err(__caught) => {
            if let Some(__thrown) = __caught.get::<Ptr<VmError>>("7VmError") {
                let e: Ptr<VmError> = (__thrown).clone();
                operator_shl_145(
                    LvalueRef::bind(
                        ({
                            std_basic_ostream_char__std_char_traits_char__::operator_shl_12(
                                LvalueRef::bind(
                                    ({
                                        operator_shl_145(
                                            LvalueRef::bind(
                                                ({
                                                    operator_shl_146(
                                                        LvalueRef::bind(
                                                            cout_165.with(|v| v.as_pointer()),
                                                        ),
                                                        {
                                                            std_runtime_error::what_virtual(
                                                                LvalueRef::bind(field_ptr!(
                                                                    e, __base
                                                                )),
                                                            )
                                                        },
                                                    )
                                                })
                                                .as_pointer(),
                                            ),
                                            ' ' as i8,
                                        )
                                    })
                                    .as_pointer(),
                                ),
                                ({ VmError::pc(LvalueRef::bind((e).clone())) }) as u64,
                            )
                        })
                        .as_pointer(),
                    ),
                    '\n' as i8,
                );
            } else {
                unreachable!()
            }
        }
        _ => unreachable!(),
    };
    match ::libcc2rs::catch::<()>(&["St9exception"], || {
        object!(
            bad,
            std_basic_istringstream_char__std_char_traits_char___std_allocator_char__,
            |bad| {
                temporary!(__tmp_151: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                std_basic_istringstream_char__std_char_traits_char___std_allocator_char__::constructor_3(bad.clone(), LvalueRef::bind(temporary!(__tmp_151 = Rc::new(RefCell::new({let mut __bytes = (Ptr::<i8 >::from_string_literal(b"push 1\nfoo" ) ).to_c_bytes(); __bytes.push(0); __bytes} ))) ),  8 as std__Ios_Openmode   )
            }
        );
        {
            temporary!(__tmp_152: Value<CxxVector<Insn> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                temporary!(__tmp_152, {
                    assemble_182(
                        __tmp_152.as_pointer(),
                        LvalueRef::bind(field_ptr!(bad.as_pointer(), __base)),
                    )
                });
            }
        };
        ::libcc2rs::Flow::Next
    }) {
        Ok(::libcc2rs::Flow::Next) => {}
        Err(__caught) => {
            if let Some(__thrown) = __caught.get::<Ptr<std_exception>>("St9exception") {
                let e: Ptr<std_exception> = (__thrown).clone();
                operator_shl_145(
                    LvalueRef::bind(
                        ({
                            operator_shl_146(LvalueRef::bind(cout_165.with(|v| v.as_pointer())), {
                                std_exception::what_virtual(LvalueRef::bind((e).clone()))
                            })
                        })
                        .as_pointer(),
                    ),
                    '\n' as i8,
                );
            } else {
                unreachable!()
            }
        }
        _ => unreachable!(),
    };
    object!(r, Registry::constructor_1());
    {
        Registry::reg_1_class_std_basic_string_char__class__lambda_at_program_virtual_machine_cpp_233_24_ ( LvalueRef::bind((  { Registry::reg_1_int_class__lambda_at_program_virtual_machine_cpp_231_14_ ( LvalueRef::bind(r .as_pointer() ) , { FnPtr::<fn(Ptr< Vec<i8> > ,i32 ,)>::new ( | __return: Ptr< Vec<i8> > , mut i : i32 , | { { __return .write ( { temporary!(__tmp_153: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));{let mut __s = (Ptr::<i8 >::from_string_literal(b"int " ) ).to_c_bytes(); __s.extend_from_slice( &(*temporary!(__tmp_153 = Rc::new(RefCell::new(i32::format_into( i  , &mut std::fmt::NumBuffer::new()).bytes().map(|__b| __b as i8).chain([0]).collect::<Vec<_>>() ))) .upgrade().deref())  ); __s} } ) ;
return ;
;
} } )  } , ) }   ).as_pointer() ) , { FnPtr::<fn(Ptr< Vec<i8> > ,LvalueRef<Const<Vec<i8> >>,)>::new ( | __return: Ptr< Vec<i8> > , s: LvalueRef<Const<Vec<i8> >>, | { { let s = s.const_cast(); __return .write ( {let mut __s =  {let mut __s = vec![   '\"' as i8    ]; __s.extend_from_slice( &(*s.upgrade().deref())  ); __s}  ; __s.append_chars(&[   '\"' as i8    ]); __s} ) ;
return ;
;
} } )  } , )
    };
    {
        temporary!(__tmp_155: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_154: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_157: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_156: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_159: Value<f64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_158: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        operator_shl_145(
            LvalueRef::bind(
                ({
                    let _out: Ptr<std_basic_ostream_char__std_char_traits_char__> = ({
                        let _out: Ptr<std_basic_ostream_char__std_char_traits_char__> = ({
                            temporary!(__tmp_154, {
                                temporary!(__tmp_155 = Rc::new(RefCell::new(4)));
                                Registry::show_2_int(
                                    LvalueRef::bind(r.as_pointer()),
                                    __tmp_154.as_pointer(),
                                    LvalueRef::bind(__tmp_155.as_pointer()),
                                )
                            });
                            operator_shl_148(
                                LvalueRef::bind(cout_165.with(|v| v.as_pointer())),
                                LvalueRef::bind(__tmp_154.as_pointer()),
                            )
                        })
                        .as_pointer();
                        temporary!(__tmp_156, {
                            temporary!(
                                __tmp_157 = Rc::new(RefCell::new({
                                    let mut __bytes =
                                        (Ptr::<i8>::from_string_literal(b"s")).to_c_bytes();
                                    __bytes.push(0);
                                    __bytes
                                }))
                            );
                            Registry::show_2_class_std_basic_string_char_(
                                LvalueRef::bind(r.as_pointer()),
                                __tmp_156.as_pointer(),
                                LvalueRef::bind(__tmp_157.as_pointer()),
                            )
                        });
                        operator_shl_148(
                            LvalueRef::bind(_out),
                            LvalueRef::bind(__tmp_156.as_pointer()),
                        )
                    })
                    .as_pointer();
                    temporary!(__tmp_158, {
                        temporary!(__tmp_159 = Rc::new(RefCell::new(2_f64)));
                        Registry::show_2_double(
                            LvalueRef::bind(r.as_pointer()),
                            __tmp_158.as_pointer(),
                            LvalueRef::bind(__tmp_159.as_pointer()),
                        )
                    });
                    operator_shl_148(
                        LvalueRef::bind(_out),
                        LvalueRef::bind(__tmp_158.as_pointer()),
                    )
                })
                .as_pointer(),
            ),
            '\n' as i8,
        )
    };
    {
        let __chain0: Ptr<std_basic_ostream_char__std_char_traits_char__> = {
            temporary!(__tmp_160: Value<std___cpp2rust_set_width > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_161: Value<std___cpp2rust_set_fill_char_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            ({
                let _out: Ptr<std_basic_ostream_char__std_char_traits_char__> = ({
                    let _stream: Ptr<std_basic_ostream_char__std_char_traits_char__> = ({
                        std_basic_ostream_char__std_char_traits_char__::operator_shl_5(
                            LvalueRef::bind(cout_165.with(|v| v.as_pointer())),
                            FnPtr::<fn(LvalueRef<std_ios_base>) -> LvalueRef<std_ios_base>>::new(
                                hex_114,
                            ),
                        )
                    })
                    .as_pointer();
                    temporary!(__tmp_160 = Rc::new(RefCell::new({ setw_160(8,) })));
                    operator_shl_159(
                        LvalueRef::bind(_stream),
                        LvalueRef::bind(__tmp_160.as_pointer()),
                    )
                })
                .as_pointer();
                temporary!(__tmp_161 = Rc::new(RefCell::new({ setfill_162('0' as i8,) })));
                operator_shl_161(
                    LvalueRef::bind(_out),
                    LvalueRef::bind(__tmp_161.as_pointer()),
                )
            })
            .as_pointer()
        };
        let __chain1: Ptr<std_basic_ostream_char__std_char_traits_char__> = {
            temporary!(__tmp_162: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            (  { operator_shl_145 ( LvalueRef ::bind ( (  { std_basic_ostream_char__std_char_traits_char__ :: operator_shl_5 ( LvalueRef::bind((  { std_basic_ostream_char__std_char_traits_char__ :: operator_shl_10 ( LvalueRef::bind((__chain0 ).clone()) ,   { temporary!(__tmp_162 = Rc::new(RefCell::new({let mut __bytes = (Ptr::<i8 >::from_string_literal(b"123456789" ) ).to_c_bytes(); __bytes.push(0); __bytes} ))); crc_186 ( LvalueRef ::bind ( __tmp_162.as_pointer() ) , ) }   , ) }   ).as_pointer() ) , FnPtr::<fn(LvalueRef<std_ios_base >,) -> LvalueRef<std_ios_base >>::new(dec_113) , ) }   ).as_pointer() ) ,   ' ' as i8   , ) }   ).as_pointer()
        };
        {
            temporary!(__tmp_163: Value<std_bitset_8_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            operator_shl_145(
                LvalueRef::bind(
                    ({
                        temporary!(
                            __tmp_163,
                            std_bitset_8_::constructor_2(__tmp_163.as_pointer(), 165_u64)
                        );
                        operator_shl_153(
                            LvalueRef::bind((__chain1).clone()),
                            LvalueRef::bind(__tmp_163.as_pointer()),
                        )
                    })
                    .as_pointer(),
                ),
                '\n' as i8,
            )
        };
    }
    0
}
pub fn array_at_180(self_: LvalueRef<Box<[i64]>>, mut n: usize) -> LvalueRef<i64> {
    let self_ = self_.as_pointer();
    if n >= (8_u64 as usize) {
        {
            throwing___throw_out_of_range_176(Ptr::<i8>::from_string_literal(b"array::at"))
        };
    }
    return LvalueRef::bind(self_.decay().offset(n));
}
pub fn type_info_of_155(mut name: Ptr<i8>) -> LvalueRef<Const<std_type_info>> {
    if (name).is_null() {
        {
            throwing___throw_bad_typeid_190()
        };
    }
    {
        let mut node: Ptr<Node_188> = (*first_189.with(Value::clone).borrow()).clone();
        'loop_: while !((node).is_null()) {
            'for_body: {
                if {
                    let mut __it1 =
                        ({ std_type_info::name(LvalueRef::bind(field_ptr!(node, info))) })
                            .to_c_string_iterator();
                    let mut __it2 = (name).to_c_string_iterator();
                    loop {
                        let __c1 = __it1.next();
                        let __c2 = __it2.next();
                        if __c1 != __c2 {
                            break (__c1.unwrap_or(0) as u8 as i32)
                                - (__c2.unwrap_or(0) as u8 as i32);
                        }
                        if __c1.is_none() {
                            break 0;
                        }
                    }
                } == 0
                {
                    return LvalueRef::bind(field_ptr!(node, info));
                }
            }
            node = field!(node, next).cloned();
        }
    }
    let __rhs = {
        let __p = Ptr::alloc(<Node_188 as ZeroInitialization>::zero_init());
        {
            std_type_info::constructor_1(field_ptr!(__p.clone(), info), (name).clone());
            (field_ptr!(__p.clone(), next)).write((*first_189.with(Value::clone).borrow()).clone());
        };
        __p
    };
    first_189.with(|rc| *rc.borrow_mut() = __rhs);
    return LvalueRef::bind(field_ptr!(*first_189.with(Value::clone).borrow(), info));
}
pub fn throwing___throw_invalid_argument_191(mut what: Ptr<i8>) {
    ::libcc2rs::throw(
        {
            let __p = Ptr::alloc(<std_invalid_argument as ZeroInitialization>::zero_init());
            std_invalid_argument::constructor_2(__p.clone(), (what).clone());
            __p
        },
        "std::invalid_argument",
        [
            ("St16invalid_argument", |__p| Box::new(__p)),
            ("St11logic_error", |__p| {
                Box::new((__p).map_non_null(|__p| field_ptr!(__p, __base)))
            }),
            ("St9exception", |__p| {
                Box::new((__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base)))
            }),
        ],
    );
}
pub fn throwing___throw_length_error_192(mut what: Ptr<i8>) {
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
pub fn throwing___throw_out_of_range_176(mut what: Ptr<i8>) {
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
pub fn throwing___throw_bad_alloc_193() {
    ::libcc2rs::throw(
        {
            let __p = Ptr::alloc(<std_bad_alloc as ZeroInitialization>::zero_init());
            std_bad_alloc::constructor_1(__p.clone());
            __p
        },
        "std::bad_alloc",
        [
            ("St9bad_alloc", |__p| Box::new(__p)),
            ("St9exception", |__p| {
                Box::new((__p).map_non_null(|__p| field_ptr!(__p, __base)))
            }),
        ],
    );
}
pub fn throwing___throw_bad_typeid_190() {
    ::libcc2rs::throw(
        {
            let __p = Ptr::alloc(<std_bad_typeid as ZeroInitialization>::zero_init());
            std_bad_typeid::constructor_1(__p.clone());
            __p
        },
        "std::bad_typeid",
        [
            ("St10bad_typeid", |__p| Box::new(__p)),
            ("St9exception", |__p| {
                Box::new((__p).map_non_null(|__p| field_ptr!(__p, __base)))
            }),
        ],
    );
}
pub fn throwing___throw_bad_function_call_154() {
    ::libcc2rs::throw(
        {
            let __p = Ptr::alloc(<std_bad_function_call as ZeroInitialization>::zero_init());
            std_bad_function_call::constructor_1(__p.clone());
            __p
        },
        "std::bad_function_call",
        [
            ("St17bad_function_call", |__p| Box::new(__p)),
            ("St9exception", |__p| {
                Box::new((__p).map_non_null(|__p| field_ptr!(__p, __base)))
            }),
        ],
    );
}
pub fn basic_string_construct_139(
    __return: Ptr<Vec<i8>>,
    first : std_reverse_iterator___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char____,
    last : std_reverse_iterator___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char____,
    _a2: LvalueRef<Const<CxxAllocator<i8>>>,
) {
    let _a2 = _a2.const_cast();
    let first : Value<std_reverse_iterator___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char____ >  = Rc::new(RefCell::new(first)) ;
    let last : Value<std_reverse_iterator___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char____ >  = Rc::new(RefCell::new(last)) ;
    let string: Value<Vec<i8>> = Rc::new(RefCell::new(vec![0]));
    let _dtor_string = DestroyGuard::new(&string);
    'loop_: while !({
        operator_eq_1(
            LvalueRef::bind(first.as_pointer()),
            LvalueRef::bind(last.as_pointer()),
        )
    }) {
        'for_body: {
            {
                let mut __tmp_164 = {
                    (  { std_reverse_iterator___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char____ :: operator_deref ( LvalueRef::bind(first .as_pointer() ) , ) }   ).as_pointer().read()
                };
                string.with_mut(|__b0| {
                    (*__b0).pop();
                    (*__b0).push(__tmp_164);
                    (*__b0).push(0)
                })
            };
        }
        std_reverse_iterator___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char____ :: operator_inc_8 ( LvalueRef::bind(first .as_pointer() ) , ) ;
    }
    __return.write((*string.borrow_mut()).take_chars());
    return;
}pub fn basic_string_rbegin_140 ( self_: LvalueRef<Vec<i8> >, ) -> std_reverse_iterator___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char____{
    let self_ = self_.as_pointer();
    {
        temporary!(__tmp_165: Value<RandomAccessIterator<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        return {
            let __v: Value<std_reverse_iterator___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char____ > = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std_reverse_iterator___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char____::constructor_2(__v.as_pointer(), ParameterObject::bind(temporary!(__tmp_165 = Rc::new(RefCell::new(RandomAccessIterator::Vec((self_ .decay()).to_last()) )))) ) ;
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        };
    };
}pub fn basic_string_rend_141 ( self_: LvalueRef<Vec<i8> >, ) -> std_reverse_iterator___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char____{
    let self_ = self_.as_pointer();
    {
        temporary!(__tmp_166: Value<RandomAccessIterator<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        return {
            let __v: Value<std_reverse_iterator___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char____ > = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std_reverse_iterator___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char____::constructor_2(__v.as_pointer(), ParameterObject::bind(temporary!(__tmp_166 = Rc::new(RefCell::new(RandomAccessIterator::Vec( self_ .decay() ) )))) ) ;
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        };
    };
}
pub fn basic_string_insert_143(
    __return: Ptr<RandomAccessIterator<i8>>,
    self_: LvalueRef<Vec<i8>>,
    position: ParameterObject<RandomAccessIterator<i8>>,
    mut c: i8,
) {
    let position = position.as_pointer();
    let self_ = self_.as_pointer();
    let mut pos: usize = {
        temporary!(__tmp_168: Value<RandomAccessIterator<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        (match (temporary!(
            __tmp_168 = Rc::new(RefCell::new(RandomAccessIterator::Vec(self_.decay())))
        ),)
        {
            (__tmp_167,) => {
                let __r: Value<isize> = Rc::new(RefCell::new(0));
                Subtraction::subtraction(
                    __r.as_pointer(),
                    ((position).clone()).bind_lvalue_const(),
                    ((__tmp_167).clone()).bind_lvalue_const(),
                );
                __r.as_pointer().read()
            }
        }) as usize
    };
    {
        temporary!(__tmp_169: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(
                __tmp_169 = Rc::new(RefCell::new(
                    vec![c; (1_usize) as usize]
                        .iter()
                        .cloned()
                        .chain(std::iter::once(0))
                        .collect::<Vec<_>>()
                ))
            );
            throwing_basic_string_insert_194(
                LvalueRef::bind((self_).clone()),
                pos,
                LvalueRef::bind(__tmp_169.as_pointer()),
            )
        }
    };
    {
        temporary!(__tmp_170: Value<RandomAccessIterator<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __n: Value<isize> = Rc::new(RefCell::new(pos as isize));
            Addition::addition(
                __return.clone(),
                (temporary!(
                    __tmp_170 = Rc::new(RefCell::new(RandomAccessIterator::Vec(self_.decay())))
                ))
                .bind_lvalue_const(),
                __n.as_pointer().bind_lvalue_const(),
            )
        }
    };
    return;
}
pub fn stoi_184(string: LvalueRef<Const<Vec<i8>>>, mut end: Ptr<usize>, mut base: i32) -> i32 {
    let string = string.const_cast();
    let mut begin: Ptr<i8> = string.decay();
    let after: Value<Ptr<i8>> = Rc::new(RefCell::new(Ptr::<i8>::null()));
    let mut saved: i32 = libcc2rs::cpp2rust_errno().read();
    libcc2rs::cpp2rust_errno().write(0);
    let mut value: i64 = libcc2rs::c_strtol((begin).clone(), after.as_pointer(), base);
    if { (*after.borrow()).clone() } == { (begin).clone() } {
        {
            throwing___throw_invalid_argument_191(Ptr::<i8>::from_string_literal(b"stoi"))
        };
    }
    if ((libcc2rs::cpp2rust_errno().read()) == libc::ERANGE) || (value != ((value as i32) as i64)) {
        {
            throwing___throw_out_of_range_176(Ptr::<i8>::from_string_literal(b"stoi"))
        };
    }
    libcc2rs::cpp2rust_errno().write(saved);
    if !((end).is_null()) {
        end.write({ (((*after.borrow()).clone() - (begin).clone()) as i64) as usize });
    }
    return value as i32;
}
pub fn basic_string_get_allocator_156(
    __return: Ptr<CxxAllocator<i8>>,
    _a0: LvalueRef<Const<Vec<i8>>>,
) {
    let _a0 = _a0.const_cast();
    __return.write(CxxAllocator::zero_init());
    return;
}
pub fn char_traits_eq_149(a: LvalueRef<Const<i8>>, b: LvalueRef<Const<i8>>) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return { (a.read()) as i32 } == { (b.read()) as i32 };
}
pub fn char_traits_length_147(mut chars: Ptr<i8>) -> usize {
    let mut n: usize = 0_usize;
    'loop_: while ((elem!(chars, n).read()) as i32) != (0_i8 as i32) {
        n.prefix_inc();
    }
    return n;
}
pub fn char_traits_copy_118(mut to: Ptr<i8>, mut from: Ptr<i8>, mut n: usize) -> Ptr<i8> {
    {
        let mut i: usize = 0_usize;
        'loop_: while i < n {
            'for_body: {
                elem!(to, i).write(elem!(from, i).read());
            }
            i.prefix_inc();
        }
    }
    return to;
}
pub fn char_traits_eof_115() -> i32 {
    return -1_i32 as i32;
}
pub fn char_traits_to_int_type_117(c: LvalueRef<Const<i8>>) -> i32 {
    let c = c.const_cast();
    {
        return ((c.read()) as u8) as i32;
    }
    panic!("ub: non-void function does not return a value")
}
pub fn char_traits_to_char_type_119(c: LvalueRef<Const<i32>>) -> i8 {
    let c = c.const_cast();
    return (c.read()) as i8;
}
pub fn char_traits_eq_int_type_116(a: LvalueRef<Const<i32>>, b: LvalueRef<Const<i32>>) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return { a.read() } == { b.read() };
}
pub fn char_traits_not_eof_157(c: LvalueRef<Const<i32>>) -> i32 {
    let c = c.const_cast();
    return if (c.read()) == (-1_i32 as i32) {
        0
    } else {
        c.read()
    };
}
pub fn check_position_195(self_: LvalueRef<Const<Vec<i8>>>, mut pos: usize, mut name: Ptr<i8>) {
    let self_ = self_.const_cast();
    if ({ pos } > { (*self_.upgrade().deref()).len() - 1 }) {
        {
            temporary!(__tmp_172: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_173: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_171: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                throwing___throw_out_of_range_176(
                    temporary!(
                        __tmp_171 = Rc::new(RefCell::new({
                            let mut __tmp2 = {
                                let mut __s = {
                                    let mut __tmp2 = {
                                        let mut __s = {
                                            let mut __tmp2 = {
                                                let mut __tmp2 = {
                                                    let mut __bytes =
                                                        (Ptr::<i8>::from_string_literal(
                                                            b"basic_string::",
                                                        ))
                                                        .to_c_bytes();
                                                    __bytes.push(0);
                                                    __bytes
                                                };
                                                __tmp2.pop();
                                                (name).with_c_str(|__s| {
                                                    __tmp2.extend_from_slice(__s)
                                                });
                                                __tmp2.push(0);
                                                __tmp2
                                            };
                                            __tmp2.pop();
                                            (Ptr::<i8>::from_string_literal(b": __pos (which is "))
                                                .with_c_str(|__s| __tmp2.extend_from_slice(__s));
                                            __tmp2.push(0);
                                            __tmp2
                                        };
                                        __s.append_chars(
                                            (*temporary!(
                                                __tmp_172 = Rc::new(RefCell::new(
                                                    u64::format_into(
                                                        pos as u64,
                                                        &mut std::fmt::NumBuffer::new()
                                                    )
                                                    .bytes()
                                                    .map(|__b| __b as i8)
                                                    .chain([0])
                                                    .collect::<Vec<_>>()
                                                ))
                                            )
                                            .upgrade()
                                            .deref())
                                            .chars(),
                                        );
                                        __s
                                    };
                                    __tmp2.pop();
                                    (Ptr::<i8>::from_string_literal(
                                        b") > this->size() (which is ",
                                    ))
                                    .with_c_str(|__s| __tmp2.extend_from_slice(__s));
                                    __tmp2.push(0);
                                    __tmp2
                                };
                                __s.append_chars(
                                    (*temporary!(
                                        __tmp_173 = Rc::new(RefCell::new(
                                            u64::format_into(
                                                { ((*self_.upgrade().deref()).len() - 1) as u64 },
                                                &mut std::fmt::NumBuffer::new()
                                            )
                                            .bytes()
                                            .map(|__b| __b as i8)
                                            .chain([0])
                                            .collect::<Vec<_>>()
                                        ))
                                    )
                                    .upgrade()
                                    .deref())
                                    .chars(),
                                );
                                __s
                            };
                            __tmp2.pop();
                            (Ptr::<i8>::from_string_literal(b")"))
                                .with_c_str(|__s| __tmp2.extend_from_slice(__s));
                            __tmp2.push(0);
                            __tmp2
                        }))
                    )
                    .decay(),
                )
            }
        };
    }
}
pub fn throwing_basic_string_substr_49(
    __return: Ptr<Vec<i8>>,
    self_: LvalueRef<Const<Vec<i8>>>,
    mut pos: usize,
    mut n: usize,
) {
    let self_ = self_.const_cast();
    {
        check_position_195(
            LvalueRef::bind((self_).clone()),
            pos,
            Ptr::<i8>::from_string_literal(b"substr"),
        )
    };
    __return.write({
        let mut __tmp1 = (*self_.upgrade().deref())[(pos)
            ..::std::cmp::min(
                (pos).saturating_add(n),
                (*self_.upgrade().deref()).len().saturating_sub(1),
            )]
            .to_vec();
        __tmp1.push(0);
        __tmp1
    });
    return;
}
pub fn throwing_basic_string_erase_183(
    self_: LvalueRef<Vec<i8>>,
    mut pos: usize,
    mut n: usize,
) -> LvalueRef<Vec<i8>> {
    let self_ = self_.as_pointer();
    {
        check_position_195(
            LvalueRef::bind((self_).clone()),
            pos,
            Ptr::<i8>::from_string_literal(b"erase"),
        )
    };
    return LvalueRef::bind({
        self_.with_mut(|__v: &mut Vec<i8>| __v.replace_chars(pos, n, &[]));
        (self_).clone()
    });
}
pub fn throwing_basic_string_insert_194(
    self_: LvalueRef<Vec<i8>>,
    mut pos: usize,
    other: LvalueRef<Const<Vec<i8>>>,
) -> LvalueRef<Vec<i8>> {
    let self_ = self_.as_pointer();
    let other = other.const_cast();
    {
        check_position_195(
            LvalueRef::bind((self_).clone()),
            pos,
            Ptr::<i8>::from_string_literal(b"insert"),
        )
    };
    return LvalueRef::bind({
        let mut __tmp_174 = { (*other.upgrade().deref()).clone() };
        self_.with_mut(|__v: &mut Vec<i8>| __v.insert_chars(pos, (__tmp_174).chars()));
        (self_).clone()
    });
}
pub fn check_memory_of_vector_196(mut n: usize) {
    if n > (((1_usize << 47) as u64).wrapping_div(16usize as u64) as usize) {
        {
            throwing___throw_bad_alloc_193()
        };
    }
}
pub fn check_memory_of_vector_197(mut n: usize) {
    if n > (((1_usize << 47) as u64).wrapping_div(::std::mem::size_of::<i8>() as u64) as usize) {
        {
            throwing___throw_bad_alloc_193()
        };
    }
}
pub fn throwing_vector_construct_144(
    __return: Ptr<CxxVector<i8>>,
    mut n: usize,
    allocator: LvalueRef<Const<CxxAllocator<i8>>>,
) {
    let allocator = allocator.const_cast();
    if n > ((9223372036854775807_usize as u64).wrapping_div(::std::mem::size_of::<i8>() as u64)
        as usize)
    {
        {
            throwing___throw_length_error_192(Ptr::<i8>::from_string_literal(
                b"cannot create std::vector larger than max_size()",
            ))
        };
    }
    ({ check_memory_of_vector_197(n) });
    CxxVector::construct(__return.clone(), (n,));
    return;
}
pub fn throwing_vector_resize_45(
    self_: LvalueRef<CxxVector<std___cpp2rust_locale_facet>>,
    mut n: usize,
) {
    let self_ = self_.as_pointer();
    if ({ n } > { (*self_.upgrade().deref()).max_size() }) {
        {
            throwing___throw_length_error_192(Ptr::<i8>::from_string_literal(
                b"vector::_M_default_append",
            ))
        };
    }
    ({ check_memory_of_vector_196(n) });
    CxxVector::resize(((self_).clone()).bind_lvalue(), n);
}
pub fn throwing_vector_resize_158(self_: LvalueRef<CxxVector<i8>>, mut n: usize) {
    let self_ = self_.as_pointer();
    if ({ n } > { (*self_.upgrade().deref()).max_size() }) {
        {
            throwing___throw_length_error_192(Ptr::<i8>::from_string_literal(
                b"vector::_M_default_append",
            ))
        };
    }
    ({ check_memory_of_vector_197(n) });
    CxxVector::resize(((self_).clone()).bind_lvalue(), n);
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(16)]
pub struct Node_188 {
    #[offset(0)]
    #[byte_size(8)]
    pub info: std_type_info,
    #[offset(8)]
    #[byte_size(8)]
    pub next: Ptr<Node_188>,
}
thread_local!(
    static first_189: Value<Ptr<Node_188>> = Rc::new(RefCell::new(Ptr::<Node_188>::null()));
);
pub struct OrphanRuleMarker;
impl
    Cpp17EmplaceConstructible<
        CxxAllocator<(Value<u64>, Value<Vec<i8>>)>,
        (RvalueRef<u64>, LvalueRef<Vec<i8>>),
        OrphanRuleMarker,
    > for (Value<u64>, Value<Vec<i8>>)
{
    fn emplace_construct(
        a: LvalueRef<CxxAllocator<(Value<u64>, Value<Vec<i8>>)>>,
        p: Ptr<(Value<u64>, Value<Vec<i8>>)>,
        __args: (RvalueRef<u64>, LvalueRef<Vec<i8>>),
    ) {
        let (args_2, args_3) = __args;
        let a = a.as_pointer();
        let args_2 = args_2.as_pointer();
        let args_3 = args_3.as_pointer();
        &({
            let __p = ((p).to_any()).reinterpret_cast::<(Value<u64>, Value<Vec<i8>>)>();
            (__p.clone()).write((
                Rc::new(RefCell::new(args_2.read())),
                Rc::new(RefCell::new({ (*args_3.upgrade().deref()).clone() })),
            ));
            __p
        });
    }
}
impl Constructor<(RvalueRef<Self>,)> for std_locale {
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        std_locale::constructor_2(__return.clone(), LvalueRef::bind((args).clone()));
    }
}
impl Swappable for std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___false_ { fn swap ( t: LvalueRef<Self >, u: LvalueRef<Self >, ) { let t = t.as_pointer(); let u = u.as_pointer(); swap(((t ).clone()).bind_lvalue(), ((u ).clone()).bind_lvalue()) ;
} }
impl Indirection<LvalueRef<Const<Self >>> for std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___false_ { type IndirectionResult = LvalueRef<(Value<Vec<i8>>, Value<Op>) >; fn indirection ( a: LvalueRef<Const<Self >>, ) -> LvalueRef<(Value<Vec<i8>>, Value<Op>) > { let a = a.const_cast(); LvalueRef ::bind ( (  { Self :: operator_deref ( LvalueRef::bind((a ).clone()) , ) }   ).as_pointer() ) } }
impl PrefixIncrement<LvalueRef<Self >> for std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___false_ { type PrefixIncrementResult = LvalueRef<Self >; fn prefix_increment ( a: LvalueRef<Self >, ) -> LvalueRef<Self > { let a = a.as_pointer(); LvalueRef ::bind ( (  { Self :: operator_inc_6 ( LvalueRef::bind((a ).clone()) , ) }   ).as_pointer() ) } }
impl PostfixIncrement<LvalueRef<Self >> for std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___false_ { type PostfixIncrementResult = Self ; fn postfix_increment ( __return: Ptr< Self > , a: LvalueRef<Self >, ) { let a = a.as_pointer(); __return .write (   { Self :: operator_post_inc_7 ( LvalueRef::bind((a ).clone()) , 0 , ) }   ) ;
} }
impl Swappable for std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_ { fn swap ( t: LvalueRef<Self >, u: LvalueRef<Self >, ) { let t = t.as_pointer(); let u = u.as_pointer(); swap(((t ).clone()).bind_lvalue(), ((u ).clone()).bind_lvalue()) ;
} }
impl Indirection<LvalueRef<Const<Self >>> for std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_ { type IndirectionResult = LvalueRef<(Value<Vec<i8>>, Value<i32>) >; fn indirection ( a: LvalueRef<Const<Self >>, ) -> LvalueRef<(Value<Vec<i8>>, Value<i32>) > { let a = a.const_cast(); LvalueRef ::bind ( (  { Self :: operator_deref ( LvalueRef::bind((a ).clone()) , ) }   ).as_pointer() ) } }
impl PrefixIncrement<LvalueRef<Self >> for std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_ { type PrefixIncrementResult = LvalueRef<Self >; fn prefix_increment ( a: LvalueRef<Self >, ) -> LvalueRef<Self > { let a = a.as_pointer(); LvalueRef ::bind ( (  { Self :: operator_inc_6 ( LvalueRef::bind((a ).clone()) , ) }   ).as_pointer() ) } }
impl PostfixIncrement<LvalueRef<Self >> for std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_ { type PostfixIncrementResult = Self ; fn postfix_increment ( __return: Ptr< Self > , a: LvalueRef<Self >, ) { let a = a.as_pointer(); __return .write (   { Self :: operator_post_inc_7 ( LvalueRef::bind((a ).clone()) , 0 , ) }   ) ;
} }
impl Swappable for std___cpp2rust_tree_iterator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____false_ { fn swap ( t: LvalueRef<Self >, u: LvalueRef<Self >, ) { let t = t.as_pointer(); let u = u.as_pointer(); swap(((t ).clone()).bind_lvalue(), ((u ).clone()).bind_lvalue()) ;
} }
impl Indirection<LvalueRef<Const<Self >>> for std___cpp2rust_tree_iterator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____false_ { type IndirectionResult = LvalueRef<(Value<std_type_index>, Value<std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr__>) >; fn indirection ( a: LvalueRef<Const<Self >>, ) -> LvalueRef<(Value<std_type_index>, Value<std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr__>) > { let a = a.const_cast(); LvalueRef ::bind ( (  { Self :: operator_deref ( LvalueRef::bind((a ).clone()) , ) }   ).as_pointer() ) } }
impl PrefixIncrement<LvalueRef<Self >> for std___cpp2rust_tree_iterator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____false_ { type PrefixIncrementResult = LvalueRef<Self >; fn prefix_increment ( a: LvalueRef<Self >, ) -> LvalueRef<Self > { let a = a.as_pointer(); LvalueRef ::bind ( (  { Self :: operator_inc_6 ( LvalueRef::bind((a ).clone()) , ) }   ).as_pointer() ) } }
impl PostfixIncrement<LvalueRef<Self >> for std___cpp2rust_tree_iterator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____false_ { type PostfixIncrementResult = Self ; fn postfix_increment ( __return: Ptr< Self > , a: LvalueRef<Self >, ) { let a = a.as_pointer(); __return .write (   { Self :: operator_post_inc_7 ( LvalueRef::bind((a ).clone()) , 0 , ) }   ) ;
} }
impl Constructor<(LvalueRef<Const<Self>>,)> for std_type_index {
    fn construct(__return: Ptr<Self>, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.const_cast();
        __return.write(args.read());
    }
}
impl Constructor<(LvalueRef<Const<Self >>,)> for std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr__ { fn construct ( __return: Ptr< Self > , __args: (LvalueRef<Const<Self >>,) ) { let (args,) = __args; let args = args.const_cast(); std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr__::constructor_3(__return.clone(), LvalueRef::bind((args ).clone() )) ;
} }
impl Constructor<(RvalueRef<Const<Self>>,)> for std_type_index {
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.const_cast();
        __return.write(args.read());
    }
}
impl Constructor<(RvalueRef<Self >,)> for std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr__ { fn construct ( __return: Ptr< Self > , __args: (RvalueRef<Self >,) ) { let (args,) = __args; let args = args.as_pointer(); std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr__::constructor_4(__return.clone(), RvalueRef::bind((args ).clone() )) ;
} }
impl Constructor<()> for std___cpp2rust_locale_facet {
    fn construct(__return: Ptr<Self>, __args: ()) {
        let () = __args;
        __return.write(<Self>::default());
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)> for std___cpp2rust_locale_facet {
    fn construct(__return: Ptr<Self>, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.const_cast();
        __return.write(args.read());
    }
}
impl Constructor<(RvalueRef<Self>,)> for std___cpp2rust_locale_facet {
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        __return.write(args.read());
    }
}
impl Constructor<(LvalueRef<Const<Self >>,)> for std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___false_ { fn construct ( __return: Ptr< Self > , __args: (LvalueRef<Const<Self >>,) ) { let (args,) = __args; let args = args.const_cast(); __return .write ( args.read() ) ;
} }
impl Constructor<(LvalueRef<Const<Self >>,)> for std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_ { fn construct ( __return: Ptr< Self > , __args: (LvalueRef<Const<Self >>,) ) { let (args,) = __args; let args = args.const_cast(); __return .write ( args.read() ) ;
} }
impl Constructor<(LvalueRef<Const<Self >>,)> for std___cpp2rust_tree_iterator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____false_ { fn construct ( __return: Ptr< Self > , __args: (LvalueRef<Const<Self >>,) ) { let (args,) = __args; let args = args.const_cast(); __return .write ( args.read() ) ;
} }
impl Constructor<(RvalueRef<Self>,)> for std_type_index {
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        __return.write(args.read());
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)> for Insn {
    fn construct(__return: Ptr<Self>, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.const_cast();
        __return.write(args.read());
    }
}
impl Constructor<(RvalueRef<Self >,)> for std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___false_ { fn construct ( __return: Ptr< Self > , __args: (RvalueRef<Self >,) ) { let (args,) = __args; let args = args.as_pointer(); __return .write ( args.read() ) ;
} }
impl Constructor<(RvalueRef<Self >,)> for std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_ { fn construct ( __return: Ptr< Self > , __args: (RvalueRef<Self >,) ) { let (args,) = __args; let args = args.as_pointer(); __return .write ( args.read() ) ;
} }
impl Constructor<(RvalueRef<Self >,)> for std___cpp2rust_tree_iterator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____false_ { fn construct ( __return: Ptr< Self > , __args: (RvalueRef<Self >,) ) { let (args,) = __args; let args = args.as_pointer(); __return .write ( args.read() ) ;
} }
impl Constructor<(RvalueRef<Self>,)> for Insn {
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
pub struct std_in_place_index_t_0_;
impl Destructible for std_basic_iostream_char__std_char_traits_char__ {
    fn destroy(this: LvalueRef<Self>) {
        unreachable!("std_basic_iostream_char__std_char_traits_char__::destroy is never defined")
    }
}
impl MoveAssignable for std_basic_iostream_char__std_char_traits_char__ {
    fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!(
            "std_basic_iostream_char__std_char_traits_char__::move_assign is never defined"
        )
    }
}
impl MoveAssignable for std_basic_istringstream_char__std_char_traits_char___std_allocator_char__ {
    fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!(
            "std_basic_istringstream_char__std_char_traits_char___std_allocator_char__::move_assign is never defined"
        )
    }
}
impl MoveAssignable for std_basic_ostringstream_char__std_char_traits_char___std_allocator_char__ {
    fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!(
            "std_basic_ostringstream_char__std_char_traits_char___std_allocator_char__::move_assign is never defined"
        )
    }
}
impl MoveAssignable for std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__ {
    fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!(
            "std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__::move_assign is never defined"
        )
    }
}
impl CopyAssignable for std_bitset_8__reference {
    fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        unreachable!("std_bitset_8__reference::copy_assign is never defined")
    }
}
impl CopyAssignable for std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr__ { fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> { unreachable!("std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr__::copy_assign is never defined") } }
impl MoveAssignable for std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr__ { fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> { unreachable!("std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr__::move_assign is never defined") } }
pub fn __cpp2rust_init_globals() {
    let _ = in_place_index_0.with(|_| ());
    let _ = none_34.with(|_| ());
    let _ = ctype_35.with(|_| ());
    let _ = numeric_36.with(|_| ());
    let _ = collate_37.with(|_| ());
    let _ = time_38.with(|_| ());
    let _ = monetary_39.with(|_| ());
    let _ = messages_40.with(|_| ());
    let _ = all_41.with(|_| ());
    let _ = boolalpha_79.with(|_| ());
    let _ = dec_80.with(|_| ());
    let _ = fixed_81.with(|_| ());
    let _ = hex_82.with(|_| ());
    let _ = internal_83.with(|_| ());
    let _ = left_84.with(|_| ());
    let _ = oct_85.with(|_| ());
    let _ = right_86.with(|_| ());
    let _ = scientific_87.with(|_| ());
    let _ = showbase_88.with(|_| ());
    let _ = showpoint_89.with(|_| ());
    let _ = showpos_90.with(|_| ());
    let _ = skipws_91.with(|_| ());
    let _ = unitbuf_92.with(|_| ());
    let _ = uppercase_93.with(|_| ());
    let _ = adjustfield_94.with(|_| ());
    let _ = basefield_95.with(|_| ());
    let _ = floatfield_96.with(|_| ());
    let _ = badbit_97.with(|_| ());
    let _ = eofbit_98.with(|_| ());
    let _ = failbit_99.with(|_| ());
    let _ = goodbit_100.with(|_| ());
    let _ = app_101.with(|_| ());
    let _ = ate_102.with(|_| ());
    let _ = binary_103.with(|_| ());
    let _ = in_104.with(|_| ());
    let _ = out_105.with(|_| ());
    let _ = trunc_106.with(|_| ());
    let _ = __noreplace_107.with(|_| ());
    let _ = beg_108.with(|_| ());
    let _ = cur_109.with(|_| ());
    let _ = end_110.with(|_| ());
    let _ = upper_120.with(|_| ());
    let _ = lower_121.with(|_| ());
    let _ = alpha_122.with(|_| ());
    let _ = digit_123.with(|_| ());
    let _ = xdigit_124.with(|_| ());
    let _ = space_125.with(|_| ());
    let _ = print_126.with(|_| ());
    let _ = graph_127.with(|_| ());
    let _ = cntrl_128.with(|_| ());
    let _ = punct_129.with(|_| ());
    let _ = alnum_130.with(|_| ());
    let _ = blank_131.with(|_| ());
    let _ = table_size_132.with(|_| ());
    let _ = id_53.with(|_| ());
    let _ = id_57.with(|_| ());
    let _ = id_55.with(|_| ());
    let _ = kWords_152.with(|_| ());
    let _ = __cpp2rust_cout_buffer_163.with(|_| ());
    let _ = cout_165.with(|_| ());
    let _ = table__179.with(|_| ());
}
