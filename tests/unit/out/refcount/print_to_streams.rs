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
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(8)]
pub struct __mbstate_t {
    #[offset(0)]
    pub __count: i32,
    #[offset(4)]
    pub __value: u32,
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
        field!(field!(this, __base), __vptr).write(VPtr::new(&std_bad_cast::__VTABLE_0));
    }
    pub fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<std_bad_cast>) {
        let _a0 = _a0.as_pointer();
        std_exception::constructor_2(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        field!(field!(this, __base), __vptr).write(VPtr::new(&std_bad_cast::__VTABLE_0));
    }
    pub fn constructor_1(this: Ptr<Self>) {
        std_exception::constructor_1(field_ptr!(this, __base));
        field!(field!(this, __base), __vptr).write(VPtr::new(&std_bad_cast::__VTABLE_0));
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_default_sentinel_t {}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___
{
    #[offset(0)]
    #[byte_size(8)]
    container_: Ptr<Vec<i8>>,
}
impl std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___ {
    pub fn constructor_1(this: Ptr<Self>, container: LvalueRef<Vec<i8>>) {
        let container = container.as_pointer();
        field!(this, container_).write((container).clone());
    }    pub fn operator_assign_2 ( this: LvalueRef<Self> , value: LvalueRef<Const<i8 >>, ) -> LvalueRef<std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___ >{
        let this = this.as_pointer();
        let value = value.const_cast();
        {
            let mut __tmp_0 = { field!(this, container_).cloned() };
            let mut __tmp_1 = { value.read() };
            __tmp_0.with_mut(|__b0| {
                (*__b0).pop();
                (*__b0).push(__tmp_1);
                (*__b0).push(0)
            })
        };
        return LvalueRef::bind((this).clone());
    }    pub fn operator_deref ( this: LvalueRef<Self> , ) -> LvalueRef<std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___ >{
        let this = this.as_pointer();
        return LvalueRef::bind((this).clone());
    }
    pub fn operator_post_inc_6(
        this: LvalueRef<Self>,
        mut _a0: i32,
    ) -> std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___
    {
        let this = this.as_pointer();
        return (*this.upgrade().deref()).clone();
    }
}
impl IteratorTraits
    for std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___
{
    type DifferenceType = isize;
    type ValueType = ();
    type Pointer = ();
    type Reference = ();
    type IteratorCategory = OutputIteratorTag;
}
pub fn back_inserter_0(
    container: LvalueRef<Vec<i8>>,
) -> std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___ {
    let container = container.as_pointer();
    return {
        let __v: Value<std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___ > = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___::constructor_1(__v.as_pointer(), LvalueRef::bind((container ).clone() )) ;
        Rc::try_unwrap(__v).ok().unwrap().into_inner()
    };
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
pub struct std_reverse_iterator_char_ptr_ {
    #[offset(0)]
    #[byte_size(8)]
    base_: Ptr<i8>,
}
impl std_reverse_iterator_char_ptr_ {}
impl IteratorTraits for std_reverse_iterator_char_ptr_ {
    type DifferenceType = isize;
    type ValueType = i8;
    type Pointer = Ptr<i8>;
    type Reference = LvalueRef<i8>;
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
pub fn operator_eq_1(
    a: LvalueRef<Const<std_reverse_iterator___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char____ >>,
    b: LvalueRef<Const<std_reverse_iterator___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char____ >>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return {
        temporary!(__tmp_2: Value<RandomAccessIterator<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_3: Value<RandomAccessIterator<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        Cpp17EqualityComparable::is_equal((temporary!(__tmp_2,   { std_reverse_iterator___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char____::base ( LvalueRef::bind((a ).clone()) , __tmp_2.as_pointer() , ) }   )).bind_lvalue_const(), (temporary!(__tmp_3,   { std_reverse_iterator___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char____::base ( LvalueRef::bind((b ).clone()) , __tmp_3.as_pointer() , ) }   )).bind_lvalue_const())
    };
}
pub fn operator_sub_2(
    a: LvalueRef<Const<std_reverse_iterator___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char____ >>,
    b: LvalueRef<Const<std_reverse_iterator___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char____ >>,
) -> isize {
    let a = a.const_cast();
    let b = b.const_cast();
    return {
        temporary!(__tmp_5: Value<RandomAccessIterator<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_7: Value<RandomAccessIterator<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        match (
            temporary!(__tmp_5, {
                std_reverse_iterator___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char____::base ( LvalueRef::bind((b ).clone()) , __tmp_5.as_pointer() , )
            }),
            temporary!(__tmp_7, {
                std_reverse_iterator___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char____::base ( LvalueRef::bind((a ).clone()) , __tmp_7.as_pointer() , )
            }),
        ) {
            (__tmp_4, __tmp_6) => {
                let __r: Value<isize> = Rc::new(RefCell::new(0));
                Subtraction::subtraction(
                    __r.as_pointer(),
                    ((__tmp_4).clone()).bind_lvalue_const(),
                    ((__tmp_6).clone()).bind_lvalue_const(),
                );
                __r.as_pointer().read()
            }
        }
    };
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_ranges___access__Begin {}
impl std_ranges___access__Begin {
    fn _S_noexcept_1_class_std_basic_string_char__ref() -> bool {
        {
            {
                return true;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    fn _S_noexcept_1_char__ref_arr16arr() -> bool {
        {
            return true;
        }
        panic!("ub: non-void function does not return a value")
    }
    fn _S_noexcept_1_class_std_span_char__ref() -> bool {
        {
            {
                return true;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    fn _S_noexcept_1_class_std_vector_char__ref() -> bool {
        {
            {
                return true;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    fn _S_noexcept_1_const_class_std_span_char__ref() -> bool {
        {
            {
                return true;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    pub fn operator_call_2_class_std_basic_string_char__ref(
        this: LvalueRef<Const<Self>>,
        __return: Ptr<RandomAccessIterator<i8>>,
        t_: LvalueRef<Vec<i8>>,
    ) {
        let this = this.const_cast();
        let t_ = t_.as_pointer();
        {
            {
                __return.write(RandomAccessIterator::Vec(t_.decay()));
                return;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    pub fn operator_call_2_char__ref_arr16arr(
        this: LvalueRef<Const<Self>>,
        t_: Ptr<i8>,
    ) -> Ptr<i8> {
        let this = this.const_cast();
        {
            const _: () = assert!(true, "is_lvalue_reference_v<_Tp>");;
            return t_.offset((0) as isize);
        }
        panic!("ub: non-void function does not return a value")
    }
    pub fn operator_call_2_class_std_span_char__ref(
        this: LvalueRef<Const<Self>>,
        t_: LvalueRef<std_span_char__18446744073709551615_>,
    ) -> Ptr<i8> {
        let this = this.const_cast();
        let t_ = t_.as_pointer();
        {
            {
                return {
                    std_span_char__18446744073709551615_::begin(LvalueRef::bind((t_).clone()))
                };
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    pub fn operator_call_2_class_std_vector_char__ref(
        this: LvalueRef<Const<Self>>,
        __return: Ptr<RandomAccessIterator<i8>>,
        t_: LvalueRef<CxxVector<i8>>,
    ) {
        let this = this.const_cast();
        let t_ = t_.as_pointer();
        {
            {
                __return.write((*t_.upgrade().deref()).begin());
                return;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    pub fn operator_call_2_const_class_std_span_char__ref(
        this: LvalueRef<Const<Self>>,
        t_: LvalueRef<Const<std_span_char__18446744073709551615_>>,
    ) -> Ptr<i8> {
        let this = this.const_cast();
        let t_ = t_.const_cast();
        {
            {
                return {
                    std_span_char__18446744073709551615_::begin(LvalueRef::bind((t_).clone()))
                };
            }
        }
        panic!("ub: non-void function does not return a value")
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_ranges___access__End {}
impl std_ranges___access__End {
    fn _S_noexcept_1_class_std_basic_string_char__ref() -> bool {
        {
            {
                return true;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    fn _S_noexcept_1_char__ref_arr16arr() -> bool {
        {
            return true;
        }
        panic!("ub: non-void function does not return a value")
    }
    fn _S_noexcept_1_class_std_span_char__ref() -> bool {
        {
            {
                return true;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    fn _S_noexcept_1_class_std_vector_char__ref() -> bool {
        {
            {
                return true;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    fn _S_noexcept_1_const_class_std_span_char__ref() -> bool {
        {
            {
                return true;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    pub fn operator_call_2_class_std_basic_string_char__ref(
        this: LvalueRef<Const<Self>>,
        __return: Ptr<RandomAccessIterator<i8>>,
        t_: LvalueRef<Vec<i8>>,
    ) {
        let this = this.const_cast();
        let t_ = t_.as_pointer();
        {
            {
                __return.write(RandomAccessIterator::Vec((t_.decay()).to_last()));
                return;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    pub fn operator_call_2_char__ref_arr16arr(
        this: LvalueRef<Const<Self>>,
        t_: Ptr<i8>,
    ) -> Ptr<i8> {
        let this = this.const_cast();
        {
            const _: () = assert!(true, "is_lvalue_reference_v<_Tp>");;
            return t_.offset((16 as usize) as isize);
        }
        panic!("ub: non-void function does not return a value")
    }
    pub fn operator_call_2_class_std_span_char__ref(
        this: LvalueRef<Const<Self>>,
        t_: LvalueRef<std_span_char__18446744073709551615_>,
    ) -> Ptr<i8> {
        let this = this.const_cast();
        let t_ = t_.as_pointer();
        {
            {
                return {
                    std_span_char__18446744073709551615_::end(LvalueRef::bind((t_).clone()))
                };
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    pub fn operator_call_2_class_std_vector_char__ref(
        this: LvalueRef<Const<Self>>,
        __return: Ptr<RandomAccessIterator<i8>>,
        t_: LvalueRef<CxxVector<i8>>,
    ) {
        let this = this.const_cast();
        let t_ = t_.as_pointer();
        {
            {
                __return.write((*t_.upgrade().deref()).end());
                return;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    pub fn operator_call_2_const_class_std_span_char__ref(
        this: LvalueRef<Const<Self>>,
        t_: LvalueRef<Const<std_span_char__18446744073709551615_>>,
    ) -> Ptr<i8> {
        let this = this.const_cast();
        let t_ = t_.const_cast();
        {
            {
                return {
                    std_span_char__18446744073709551615_::end(LvalueRef::bind((t_).clone()))
                };
            }
        }
        panic!("ub: non-void function does not return a value")
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_ranges___access__Size {}
impl std_ranges___access__Size {
    fn _S_noexcept_1_class_std_basic_string_char__ref() -> bool {
        {
            {
                return true;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    fn _S_noexcept_1_char__ref_arr16arr() -> bool {
        {
            return true;
        }
        panic!("ub: non-void function does not return a value")
    }
    fn _S_noexcept_1_class_std_span_char__ref() -> bool {
        {
            {
                return true;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    fn _S_noexcept_1_class_std_vector_char__ref() -> bool {
        {
            {
                return true;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    fn _S_noexcept_1_const_class_std_span_char__ref() -> bool {
        {
            {
                return true;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    pub fn operator_call_2_class_std_basic_string_char__ref(
        this: LvalueRef<Const<Self>>,
        t_: LvalueRef<Vec<i8>>,
    ) -> usize {
        let this = this.const_cast();
        let t_ = t_.as_pointer();
        {
            {
                return (*t_.upgrade().deref()).len() - 1;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    pub fn operator_call_2_char__ref_arr16arr(this: LvalueRef<Const<Self>>, t_: Ptr<i8>) -> usize {
        let this = this.const_cast();
        {
            return 16 as usize;
        }
        panic!("ub: non-void function does not return a value")
    }
    pub fn operator_call_2_class_std_span_char__ref(
        this: LvalueRef<Const<Self>>,
        t_: LvalueRef<std_span_char__18446744073709551615_>,
    ) -> usize {
        let this = this.const_cast();
        let t_ = t_.as_pointer();
        {
            {
                return {
                    std_span_char__18446744073709551615_::size(LvalueRef::bind((t_).clone()))
                };
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    pub fn operator_call_2_class_std_vector_char__ref(
        this: LvalueRef<Const<Self>>,
        t_: LvalueRef<CxxVector<i8>>,
    ) -> usize {
        let this = this.const_cast();
        let t_ = t_.as_pointer();
        {
            {
                return (*t_.upgrade().deref()).size();
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    pub fn operator_call_2_const_class_std_span_char__ref(
        this: LvalueRef<Const<Self>>,
        t_: LvalueRef<Const<std_span_char__18446744073709551615_>>,
    ) -> usize {
        let this = this.const_cast();
        let t_ = t_.const_cast();
        {
            {
                return {
                    std_span_char__18446744073709551615_::size(LvalueRef::bind((t_).clone()))
                };
            }
        }
        panic!("ub: non-void function does not return a value")
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_ranges___access__Data {}
impl std_ranges___access__Data {
    fn _S_noexcept_1_class_std_basic_string_char__ref() -> bool {
        {
            return true;
        }
        panic!("ub: non-void function does not return a value")
    }
    fn _S_noexcept_1_char__ref_arr16arr() -> bool {
        {
            return true;
        }
        panic!("ub: non-void function does not return a value")
    }
    fn _S_noexcept_1_class_std_span_char__ref() -> bool {
        {
            return true;
        }
        panic!("ub: non-void function does not return a value")
    }
    fn _S_noexcept_1_class_std_vector_char__ref() -> bool {
        {
            return true;
        }
        panic!("ub: non-void function does not return a value")
    }
    fn _S_noexcept_1_const_class_std_span_char__ref() -> bool {
        {
            return true;
        }
        panic!("ub: non-void function does not return a value")
    }
    pub fn operator_call_2_class_std_basic_string_char__ref(
        this: LvalueRef<Const<Self>>,
        t_: LvalueRef<Vec<i8>>,
    ) -> Ptr<i8> {
        let this = this.const_cast();
        let t_ = t_.as_pointer();
        {
            return t_.decay();
        }
        panic!("ub: non-void function does not return a value")
    }
    pub fn operator_call_2_char__ref_arr16arr(
        this: LvalueRef<Const<Self>>,
        t_: Ptr<i8>,
    ) -> Ptr<i8> {
        let this = this.const_cast();
        {
            return {
                temporary!(__tmp_8: Value<std_ranges___access__Begin > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                {
                    to_address_3({
                        std_ranges___access__Begin::operator_call_2_char__ref_arr16arr(
                            LvalueRef::bind(temporary!(
                                __tmp_8 =
                                    Rc::new(RefCell::new(<std_ranges___access__Begin>::default()))
                            )),
                            (t_).clone(),
                        )
                    })
                }
            };
        }
        panic!("ub: non-void function does not return a value")
    }
    pub fn operator_call_2_class_std_span_char__ref(
        this: LvalueRef<Const<Self>>,
        t_: LvalueRef<std_span_char__18446744073709551615_>,
    ) -> Ptr<i8> {
        let this = this.const_cast();
        let t_ = t_.as_pointer();
        {
            return { std_span_char__18446744073709551615_::data(LvalueRef::bind((t_).clone())) };
        }
        panic!("ub: non-void function does not return a value")
    }
    pub fn operator_call_2_class_std_vector_char__ref(
        this: LvalueRef<Const<Self>>,
        t_: LvalueRef<CxxVector<i8>>,
    ) -> Ptr<i8> {
        let this = this.const_cast();
        let t_ = t_.as_pointer();
        {
            return { (*t_.upgrade().deref()).data() };
        }
        panic!("ub: non-void function does not return a value")
    }
    pub fn operator_call_2_const_class_std_span_char__ref(
        this: LvalueRef<Const<Self>>,
        t_: LvalueRef<Const<std_span_char__18446744073709551615_>>,
    ) -> Ptr<i8> {
        let this = this.const_cast();
        let t_ = t_.const_cast();
        {
            return { std_span_char__18446744073709551615_::data(LvalueRef::bind((t_).clone())) };
        }
        panic!("ub: non-void function does not return a value")
    }
}
thread_local!(
    pub static size_4: Value<std_ranges___access__Size> =
        Rc::new(RefCell::new(<std_ranges___access__Size>::default()));
);
thread_local!(
    pub static data_5: Value<std_ranges___access__Data> =
        Rc::new(RefCell::new(<std_ranges___access__Data>::default()));
);
impl std_basic_string_view_char__std_char_traits_char__ {
    pub fn constructor_5_1(this: Ptr<Self>, mut first: Ptr<i8>, mut last: Ptr<i8>) {
        field!(this, data_).write(if { (first).clone() } == { (last).clone() } {
            Ptr::<i8>::null()
        } else {
            (first).clone()
        });
        field!(this, size_).write((((last).clone() - (first).clone()) as i64) as usize);
    }
}
impl std_basic_string_view_char__std_char_traits_char__ {
    pub fn constructor_6_2(
        this: Ptr<Self>,
        range: RvalueRef<std_span_char__18446744073709551615_>,
    ) {
        let range = range.as_pointer();
        field!(this, data_).write({
            std_ranges___access__Data::operator_call_2_class_std_span_char__ref(
                LvalueRef::bind(data_5.with(|v| v.as_pointer())),
                LvalueRef::bind((range).clone()),
            )
        });
        field!(this, size_).write({
            std_ranges___access__Size::operator_call_2_class_std_span_char__ref(
                LvalueRef::bind(size_4.with(|v| v.as_pointer())),
                LvalueRef::bind((range).clone()),
            )
        });
    }
}
impl std_basic_string_view_char__std_char_traits_char__ {
    pub fn constructor_6_3(this: Ptr<Self>, range: LvalueRef<CxxVector<i8>>) {
        let range = range.as_pointer();
        field!(this, data_).write({
            std_ranges___access__Data::operator_call_2_class_std_vector_char__ref(
                LvalueRef::bind(data_5.with(|v| v.as_pointer())),
                LvalueRef::bind((range).clone()),
            )
        });
        field!(this, size_).write({
            std_ranges___access__Size::operator_call_2_class_std_vector_char__ref(
                LvalueRef::bind(size_4.with(|v| v.as_pointer())),
                LvalueRef::bind((range).clone()),
            )
        });
    }
}
thread_local!(
    pub static npos_6: Value<usize> = Rc::new(RefCell::new(-1_i32 as usize));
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
        field!(this, size_).write({
            std_basic_string_view_char__std_char_traits_char__::__length((chars).clone())
        });
    }
    pub fn begin(this: LvalueRef<Const<Self>>) -> Ptr<i8> {
        let this = this.const_cast();
        return field!(this, data_).cloned();
    }
    pub fn end(this: LvalueRef<Const<Self>>) -> Ptr<i8> {
        let this = this.const_cast();
        return field!(this, data_)
            .cloned()
            .offset((field!(this, size_).read()) as isize);
    }
    pub fn size(this: LvalueRef<Const<Self>>) -> usize {
        let this = this.const_cast();
        return field!(this, size_).read();
    }
    pub fn operator_index(this: LvalueRef<Const<Self>>, mut pos: usize) -> LvalueRef<Const<i8>> {
        let this = this.const_cast();
        return LvalueRef::bind(field!(this, data_).cloned().offset((pos) as isize));
    }
    pub fn data(this: LvalueRef<Const<Self>>) -> Ptr<i8> {
        let this = this.const_cast();
        return field!(this, data_).cloned();
    }
    pub fn substr(
        this: LvalueRef<Const<Self>>,
        mut pos: usize,
        mut n: usize,
    ) -> std_basic_string_view_char__std_char_traits_char__ {
        let this = this.const_cast();
        if pos > field!(this, size_).read() {
            std::process::abort();
        }
        return {
            let __v: Value<std_basic_string_view_char__std_char_traits_char__> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std_basic_string_view_char__std_char_traits_char__::constructor_3(
                __v.as_pointer(),
                field!(this, data_).cloned().offset((pos) as isize),
                if n < (field!(this, size_).read()).wrapping_sub(pos) {
                    n
                } else {
                    (field!(this, size_).read()).wrapping_sub(pos)
                },
            );
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        };
    }
    pub fn compare_31(
        this: LvalueRef<Const<Self>>,
        mut other: std_basic_string_view_char__std_char_traits_char__,
    ) -> i32 {
        let this = this.const_cast();
        {
            let mut i: usize = 0_usize;
            'loop_: while (i < field!(this, size_).read()) && (i < other.size_) {
                'for_body: {
                    if {
                        char_traits_lt_7(
                            LvalueRef::bind(field!(this, data_).cloned().offset((i) as isize)),
                            LvalueRef::bind(other.data_.offset((i) as isize)),
                        )
                    } {
                        return -1_i32;
                    }
                    if {
                        char_traits_lt_7(
                            LvalueRef::bind(other.data_.offset((i) as isize)),
                            LvalueRef::bind(field!(this, data_).cloned().offset((i) as isize)),
                        )
                    } {
                        return 1;
                    }
                }
                i.prefix_inc();
            }
        }
        return if field!(this, size_).read() < other.size_ {
            -1_i32
        } else {
            if field!(this, size_).read() > other.size_ {
                1
            } else {
                0
            }
        };
    }
    pub fn find_47(this: LvalueRef<Const<Self>>, c: i8, mut pos: usize) -> usize {
        let this = this.const_cast();
        let c: Value<i8> = Rc::new(RefCell::new(c));
        'loop_: while pos < field!(this, size_).read() {
            'for_body: {
                if {
                    char_traits_eq_8(
                        LvalueRef::bind(field!(this, data_).cloned().offset((pos) as isize)),
                        LvalueRef::bind(c.as_pointer()),
                    )
                } {
                    return pos;
                }
            }
            pos.prefix_inc();
        }
        return 18446744073709551615 as usize;
    }
    fn __length(mut chars: Ptr<i8>) -> usize {
        let mut n: usize = 0_usize;
        'loop_: while {
            temporary!(__tmp_9: Value<i8 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            !({
                temporary!(__tmp_9 = Rc::new(RefCell::new(0_i8)));
                char_traits_eq_8(
                    LvalueRef::bind(chars.offset((n) as isize)),
                    LvalueRef::bind(__tmp_9.as_pointer()),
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
pub fn operator_eq_9(
    a: std_basic_string_view_char__std_char_traits_char__,
    b: std_basic_string_view_char__std_char_traits_char__,
) -> bool {
    let a: Value<std_basic_string_view_char__std_char_traits_char__> = Rc::new(RefCell::new(a));
    let b: Value<std_basic_string_view_char__std_char_traits_char__> = Rc::new(RefCell::new(b));
    return (({
        std_basic_string_view_char__std_char_traits_char__::size(LvalueRef::bind(a.as_pointer()))
    }) == ({
        std_basic_string_view_char__std_char_traits_char__::size(LvalueRef::bind(b.as_pointer()))
    })) && (({
        std_basic_string_view_char__std_char_traits_char__::compare_31(
            LvalueRef::bind(a.as_pointer()),
            { (*b.borrow()).clone() },
        )
    }) == 0);
}
pub fn operator_shl_10(
    out: LvalueRef<std_basic_ostream_char__std_char_traits_char__>,
    chars: std_basic_string_view_char__std_char_traits_char__,
) -> LvalueRef<std_basic_ostream_char__std_char_traits_char__> {
    let out = out.as_pointer();
    let chars: Value<std_basic_string_view_char__std_char_traits_char__> =
        Rc::new(RefCell::new(chars));
    {
        return LvalueRef::bind({
            temporary!(__tmp_10: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            ({
                temporary!(
                    __tmp_10 = Rc::new(RefCell::new({
                        let mut __tmp_11 = {
                            {
                                std_basic_string_view_char__std_char_traits_char__::data(
                                    LvalueRef::bind(chars.as_pointer()),
                                )
                            }
                        };
                        let mut __tmp_12 = {
                            {
                                std_basic_string_view_char__std_char_traits_char__::size(
                                    LvalueRef::bind(chars.as_pointer()),
                                )
                            }
                        };
                        let mut __v = Vec::with_capacity((__tmp_12) + 1);
                        (__tmp_11).with_slice(__tmp_12, |__s| __v.extend_from_slice(__s));
                        __v.push(0);
                        __v
                    }))
                );
                operator_shl_11(
                    LvalueRef::bind((out).clone()),
                    LvalueRef::bind(__tmp_10.as_pointer()),
                )
            })
            .as_pointer()
        });
    }
    panic!("ub: non-void function does not return a value")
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
        field!(field!(this, __base), __vptr).write(VPtr::new(&std_runtime_error::__VTABLE_0));
        field!(this, __what).write((*what.upgrade().deref()).clone());
    }
    pub fn constructor_2(this: Ptr<Self>, mut what: Ptr<i8>) {
        std_exception::constructor_1(field_ptr!(this, __base));
        field!(field!(this, __base), __vptr).write(VPtr::new(&std_runtime_error::__VTABLE_0));
        field!(this, __what).write({
            let mut __bytes = (what).to_c_bytes();
            __bytes.push(0);
            __bytes
        });
    }
    pub fn constructor_3(this: Ptr<Self>, _a0: LvalueRef<Const<std_runtime_error>>) {
        let _a0 = _a0.const_cast();
        std_exception::constructor_2(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        field!(field!(this, __base), __vptr).write(VPtr::new(&std_runtime_error::__VTABLE_0));
        field!(this, __what).write(((*_a0.upgrade().deref()).__what).clone());
    }
    pub fn constructor_4(this: Ptr<Self>, _a0: RvalueRef<std_runtime_error>) {
        let _a0 = _a0.as_pointer();
        std_exception::constructor_2(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        field!(field!(this, __base), __vptr).write(VPtr::new(&std_runtime_error::__VTABLE_0));
        field!(this, __what)
            .write(field!(_a0, __what).with_mut(|__v: &mut Vec<i8>| __v.take_chars()));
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
pub fn __cpp2rust_locale_lock_13() -> LvalueRef<bool> {
    return LvalueRef::bind(locked_14.with(|v| v.as_pointer()));
}
thread_local!(
    pub static none_15: Value<i32> = Rc::new(RefCell::new(0));
);
thread_local!(
    pub static ctype_16: Value<i32> = Rc::new(RefCell::new(1));
);
thread_local!(
    pub static numeric_17: Value<i32> = Rc::new(RefCell::new(1 << 1));
);
thread_local!(
    pub static collate_18: Value<i32> = Rc::new(RefCell::new(1 << 2));
);
thread_local!(
    pub static time_19: Value<i32> = Rc::new(RefCell::new(1 << 3));
);
thread_local!(
    pub static monetary_20: Value<i32> = Rc::new(RefCell::new(1 << 4));
);
thread_local!(
    pub static messages_21: Value<i32> = Rc::new(RefCell::new(1 << 5));
);
thread_local!(
    pub static all_22: Value<i32> = Rc::new(RefCell::new((1 << 6) - 1));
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
                ({ __cpp2rust_locale_lock_13() }).as_pointer()
            ))
        );
        if field!(this, index_).read() == 0_usize {
            field!(this, index_)
                .write({ *(*last_23.with(Value::clone).borrow_mut()).prefix_inc() });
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
        field!(this, impl__).write(Ptr::<std___cpp2rust_locale_impl>::null());
        let global: Ptr<std_locale> = ({ __cpp2rust_global_locale_24() }).as_pointer();
        object!(
            lock,
            std___cpp2rust_lock::constructor_1(LvalueRef::bind(
                ({ __cpp2rust_locale_lock_13() }).as_pointer()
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
    }
    pub fn constructor_5(
        this: Ptr<Self>,
        other: LvalueRef<Const<std_locale>>,
        mut name: Ptr<i8>,
        mut categories: i32,
    ) {
        let other = other.const_cast();
        {
            temporary!(__tmp_13: Value<std_locale > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            std_locale::constructor_7(
                this.clone(),
                LvalueRef::bind((other).clone()),
                LvalueRef::bind(temporary!(
                    __tmp_13,
                    std_locale::constructor_3(__tmp_13.as_pointer(), (name).clone())
                )),
                categories,
            )
        };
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
pub fn __cpp2rust_is_classic_25(name: LvalueRef<Const<Vec<i8>>>) -> bool {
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
                let mut __tmp_14 = { libcc2rs::c_setlocale(category, Ptr::<i8>::null()) };
                (__tmp_14).with_c_str(|__s| {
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
        CxxVector::construct(
            field_ptr!(this, names),
            (7_usize, ((name).clone()).bind_lvalue_const()),
        );
    }
    pub fn constructor_2(this: Ptr<Self>, other: LvalueRef<Const<std___cpp2rust_locale_impl>>) {
        let other = other.const_cast();
        field!(this, references).write(1_usize);
        field!(this, is_named).write(field!(other, is_named).read());
        CxxVector::construct(field_ptr!(this, facets), ());
        CxxVector::construct(
            field_ptr!(this, names),
            ((field_ptr!(other, names)).bind_lvalue_const(),),
        );
        object!(
            lock,
            std___cpp2rust_lock::constructor_1(LvalueRef::bind(
                ({ __cpp2rust_locale_lock_13() }).as_pointer()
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
            CxxVector::resize(
                (field_ptr!(this, facets)).bind_lvalue(),
                (index).wrapping_add(1_usize),
            );
        }
        ({ std___cpp2rust_locale_impl::acquire((facet).clone()) });
        let mut old: Ptr<std_locale_facet> =
            field!({ ((*this.upgrade().deref()).facets).element(index) }, facet).cloned();
        let __rhs = (facet).clone();
        field!({ ((*this.upgrade().deref()).facets).element(index) }, facet).write(__rhs);
        let __rhs = category;
        field!(
            { ((*this.upgrade().deref()).facets).element(index) },
            category
        )
        .write(__rhs);
        let __rhs = is_made;
        field!(
            { ((*this.upgrade().deref()).facets).element(index) },
            is_made
        )
        .write(__rhs);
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
                    ({ __cpp2rust_locale_lock_13() }).as_pointer()
                ))
            );
            if index >= ((*this.upgrade().deref()).facets).size() {
                CxxVector::resize(
                    (field_ptr!(this, facets)).bind_lvalue(),
                    (index).wrapping_add(1_usize),
                );
            }
            if (field!({ ((*this.upgrade().deref()).facets).element(index) }, facet).cloned())
                .is_null()
            {
                let __rhs = (facet).clone();
                field!({ ((*this.upgrade().deref()).facets).element(index) }, facet).write(__rhs);
                let __rhs = category;
                field!(
                    { ((*this.upgrade().deref()).facets).element(index) },
                    category
                )
                .write(__rhs);
                field!(
                    { ((*this.upgrade().deref()).facets).element(index) },
                    is_made
                )
                .write(true);
                return (facet).clone();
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
                ({ __cpp2rust_locale_lock_13() }).as_pointer()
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
                        match (
                            { ((*other.upgrade().deref()).names).element(i as usize) },
                            { ((*this.upgrade().deref()).names).element(i as usize) },
                        ) {
                            (__tmp_15, __tmp_16) => {
                                __tmp_16.write({ (*__tmp_15.upgrade().deref()).clone() });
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
                        let mut __tmp_17 = {
                            {
                                let __idx0 = (i) as usize;
                                kinds_26.with(|rc| rc.borrow()[__idx0].clone())
                            }
                        };
                        let __s = (__tmp_17).to_c_bytes();
                        (*result.borrow_mut()).append_chars(&__s);
                    };
                    {
                        (*result.borrow_mut()).append_chars(&['=' as i8]);
                    };
                    {
                        let mut __tmp_18 = {
                            (*({
                                ((*this.upgrade().deref()).names).element(if i < 6 {
                                    {
                                        let __idx0 = (i) as usize;
                                        order_27.with(|rc| rc.borrow()[__idx0])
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
                        (*result.borrow_mut()).append_chars((__tmp_18).chars());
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
                temporary!(__tmp_19: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                {
                    temporary!(
                        __tmp_19 = Rc::new(RefCell::new({
                            let mut __bytes = (Ptr::<i8>::from_string_literal(b"C")).to_c_bytes();
                            __bytes.push(0);
                            __bytes
                        }))
                    );
                    std___cpp2rust_locale_impl::environment(
                        other.clone(),
                        Ptr::<i8>::from_string_literal(b"LANG"),
                        LvalueRef::bind(__tmp_19.as_pointer()),
                    )
                }
            });
            object!(any, Vec<i8>, |any| {
                temporary!(__tmp_20: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                {
                    temporary!(
                        __tmp_20 = Rc::new(RefCell::new({
                            let mut __bytes = (Ptr::<i8>::from_string_literal(b"")).to_c_bytes();
                            __bytes.push(0);
                            __bytes
                        }))
                    );
                    std___cpp2rust_locale_impl::environment(
                        any.clone(),
                        Ptr::<i8>::from_string_literal(b"LC_ALL"),
                        LvalueRef::bind(__tmp_20.as_pointer()),
                    )
                }
            });
            {
                let mut i: i32 = 0;
                'loop_: while i < 7 {
                    'for_body: {
                        {
                            temporary!(__tmp_22: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                            match (
                                temporary!(
                                    __tmp_22,
                                    if !((*any.borrow()).len() <= 1) {
                                        (__tmp_22.as_pointer()).write((*any.borrow()).clone());
                                    } else {
                                        if i < 6 {
                                            {
                                                std___cpp2rust_locale_impl::environment(
                                                    __tmp_22.as_pointer(),
                                                    {
                                                        let __idx0 = (i) as usize;
                                                        kinds_28
                                                            .with(|rc| rc.borrow()[__idx0].clone())
                                                    },
                                                    LvalueRef::bind(other.as_pointer()),
                                                )
                                            };
                                        } else {
                                            (__tmp_22.as_pointer())
                                                .write((*other.borrow()).clone());
                                        };
                                    }
                                ),
                                { ((*impl_.upgrade().deref()).names).element(i as usize) },
                            ) {
                                (__tmp_21, __tmp_23) => {
                                    __tmp_23.write(
                                        __tmp_21.with_mut(|__v: &mut Vec<i8>| __v.take_chars()),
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
                            temporary!(__tmp_24: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                            (*text.borrow()).find_chars(
                                (*temporary!(
                                    __tmp_24 = Rc::new(RefCell::new({
                                        let mut __tmp2 = {
                                            let mut __bytes = ({
                                                let __idx0 = (i) as usize;
                                                kinds_28.with(|rc| rc.borrow()[__idx0].clone())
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
                                temporary!(__tmp_26: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                                match (
                                    temporary!(
                                        __tmp_26 = Rc::new(RefCell::new({
                                            let mut __tmp1 = (*text.borrow())[(begin)
                                                ..::std::cmp::min(
                                                    (begin).saturating_add(if end == usize::MAX {
                                                        usize::MAX
                                                    } else {
                                                        (end).wrapping_sub(begin)
                                                    }),
                                                    (*text.borrow()).len().saturating_sub(1),
                                                )]
                                                .to_vec();
                                            __tmp1.push(0);
                                            __tmp1
                                        }))
                                    ),
                                    { ((*impl_.upgrade().deref()).names).element(i as usize) },
                                ) {
                                    (__tmp_25, __tmp_27) => {
                                        __tmp_27.write(
                                            __tmp_25.with_mut(|__v: &mut Vec<i8>| __v.take_chars()),
                                        );
                                    }
                                }
                            };
                        }
                    }
                    i.prefix_inc();
                }
            }
            match ({ ((*impl_.upgrade().deref()).names).element(0_usize) }, {
                ((*impl_.upgrade().deref()).names).element(6_usize)
            }) {
                (__tmp_28, __tmp_29) => {
                    __tmp_29.write({ (*__tmp_28.upgrade().deref()).clone() });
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
                if { __cpp2rust_is_classic_25(LvalueRef::bind((it).clone())) } {
                    {
                        let __s = (Ptr::<i8>::from_string_literal(b"C")).to_c_bytes();
                        it.with_mut(|__v: &mut Vec<i8>| __v.replace_chars(0, usize::MAX, &__s));
                    };
                } else if {
                    temporary!(__tmp_30: Value<std___cpp2rust_c_locale > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                    !({
                        std___cpp2rust_c_locale::is_valid(LvalueRef::bind(temporary!(
                            __tmp_30,
                            std___cpp2rust_c_locale::constructor_1(
                                __tmp_30.as_pointer(),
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
        return (impl_).clone();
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
        let _ = classic_29.with(|_| ());
        return LvalueRef::bind(classic_29.with(|v| v.as_pointer()));
    }
}
pub fn __cpp2rust_global_locale_24() -> LvalueRef<std_locale> {
    let _ = global_30.with(|_| ());
    return LvalueRef::bind(global_30.with(|v| v.as_pointer()));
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
        let global: Ptr<std_locale> = ({ __cpp2rust_global_locale_24() }).as_pointer();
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
                    ({ __cpp2rust_locale_lock_13() }).as_pointer()
                ))
            );
            swap(
                (field_ptr!(global, impl__)).bind_lvalue(),
                (field_ptr!(old, impl__)).bind_lvalue(),
            );
        }
        if {
            temporary!(__tmp_32: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            !(match (temporary!(__tmp_32, {
                std_locale::name(LvalueRef::bind((loc).clone()), __tmp_32.as_pointer())
            }),)
            {
                (__tmp_31,) => (Ptr::<i8>::from_string_literal(b"*")).with_c_str(|__s| {
                    (*__tmp_31.upgrade().deref())
                        [..(*__tmp_31.upgrade().deref()).len().saturating_sub(1)]
                        == *__s
                }),
            })
        } {
            {
                temporary!(__tmp_33: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                libcc2rs::c_setlocale(
                    6,
                    temporary!(__tmp_33, {
                        std_locale::name(LvalueRef::bind((loc).clone()), __tmp_33.as_pointer())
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
        if { __cpp2rust_is_classic_25(LvalueRef::bind((name).clone())) } {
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
        if { __cpp2rust_is_classic_25(LvalueRef::bind((name).clone())) } {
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
pub fn __cpp2rust_find_facet_31(loc: LvalueRef<Const<std_locale>>) -> Ptr<std_ctype_char_> {
    let loc = loc.const_cast();
    let mut found: Ptr<std_locale_facet> = {
        std_locale::__find(
            LvalueRef::bind((loc).clone()),
            LvalueRef::bind(id_32.with(|v| v.as_pointer())),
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
                LvalueRef::bind(id_32.with(|v| v.as_pointer())),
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
pub fn __cpp2rust_find_facet_33(loc: LvalueRef<Const<std_locale>>) -> Ptr<std_numpunct_char_> {
    let loc = loc.const_cast();
    let mut found: Ptr<std_locale_facet> = {
        std_locale::__find(
            LvalueRef::bind((loc).clone()),
            LvalueRef::bind(id_34.with(|v| v.as_pointer())),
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
                LvalueRef::bind(id_34.with(|v| v.as_pointer())),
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
pub fn __cpp2rust_find_facet_35(
    loc: LvalueRef<Const<std_locale>>,
) -> Ptr<std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___> {
    let loc = loc.const_cast();
    let mut found: Ptr<std_locale_facet> = {
        std_locale::__find(
            LvalueRef::bind((loc).clone()),
            LvalueRef::bind(id_36.with(|v| v.as_pointer())),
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
                LvalueRef::bind(id_36.with(|v| v.as_pointer())),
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
pub fn use_facet_37(loc: LvalueRef<Const<std_locale>>) -> LvalueRef<Const<std_ctype_char_>> {
    let loc = loc.const_cast();
    let mut found: Ptr<std_ctype_char_> =
        { __cpp2rust_find_facet_31(LvalueRef::bind((loc).clone())) };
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
pub fn use_facet_38(loc: LvalueRef<Const<std_locale>>) -> LvalueRef<Const<std_numpunct_char_>> {
    let loc = loc.const_cast();
    let mut found: Ptr<std_numpunct_char_> =
        { __cpp2rust_find_facet_33(LvalueRef::bind((loc).clone())) };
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
pub fn use_facet_39(
    loc: LvalueRef<Const<std_locale>>,
) -> LvalueRef<Const<std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___>> {
    let loc = loc.const_cast();
    let mut found: Ptr<std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___> =
        { __cpp2rust_find_facet_35(LvalueRef::bind((loc).clone())) };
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
    static locked_14: Value<bool> = Rc::new(RefCell::new(false));
);
thread_local!(
    static last_23: Value<usize> = Rc::new(RefCell::new(0_usize));
);
thread_local!(
    static kinds_26: Value<Box<[Ptr<i8>]>> = Rc::new(RefCell::new(Box::<[_]>::from([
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
    static order_27: Value<Box<[i32]>> =
        Rc::new(RefCell::new(Box::<[_]>::from([0, 1, 3, 2, 4, 5])));
);
thread_local!(
    static kinds_28: Value<Box<[Ptr<i8>]>> = Rc::new(RefCell::new(Box::<[_]>::from([
        Ptr::<i8>::from_string_literal(b"LC_CTYPE"),
        Ptr::<i8>::from_string_literal(b"LC_NUMERIC"),
        Ptr::<i8>::from_string_literal(b"LC_COLLATE"),
        Ptr::<i8>::from_string_literal(b"LC_TIME"),
        Ptr::<i8>::from_string_literal(b"LC_MONETARY"),
        Ptr::<i8>::from_string_literal(b"LC_MESSAGES"),
    ])));
);
thread_local!(
    static classic_29: Value<std_locale> = {
        let __static: Value<std_locale> = {
            let __v: Value<std_locale> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std_locale::constructor_3(__v.as_pointer(), Ptr::<i8>::from_string_literal(b"C"));
            __v
        };
        libcc2rs::register_static_destructor(|| {
            Destructible::destroy(ReferenceBinding::bind_lvalue(
                classic_29.with(Value::clone).as_pointer(),
            ))
        });
        __static
    };
);
thread_local!(
    static global_30: Value<std_locale> = {
        let __static: Value<std_locale> = {
            let __v: Value<std_locale> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std_locale::constructor_2(
                __v.as_pointer(),
                LvalueRef::bind(({ std_locale::classic() }).const_cast()),
            );
            __v
        };
        libcc2rs::register_static_destructor(|| {
            Destructible::destroy(ReferenceBinding::bind_lvalue(
                global_30.with(Value::clone).as_pointer(),
            ))
        });
        __static
    };
);
pub type std_errc = i32;
pub const std_errc_address_family_not_supported: std_errc = 97;
pub const std_errc_address_in_use: std_errc = 98;
pub const std_errc_address_not_available: std_errc = 99;
pub const std_errc_already_connected: std_errc = 106;
pub const std_errc_argument_list_too_long: std_errc = 7;
pub const std_errc_argument_out_of_domain: std_errc = 33;
pub const std_errc_bad_address: std_errc = 14;
pub const std_errc_bad_file_descriptor: std_errc = 9;
pub const std_errc_bad_message: std_errc = 74;
pub const std_errc_broken_pipe: std_errc = 32;
pub const std_errc_connection_aborted: std_errc = 103;
pub const std_errc_connection_already_in_progress: std_errc = 114;
pub const std_errc_connection_refused: std_errc = 111;
pub const std_errc_connection_reset: std_errc = 104;
pub const std_errc_cross_device_link: std_errc = 18;
pub const std_errc_destination_address_required: std_errc = 89;
pub const std_errc_device_or_resource_busy: std_errc = 16;
pub const std_errc_directory_not_empty: std_errc = 39;
pub const std_errc_executable_format_error: std_errc = 8;
pub const std_errc_file_exists: std_errc = 17;
pub const std_errc_file_too_large: std_errc = 27;
pub const std_errc_filename_too_long: std_errc = 36;
pub const std_errc_function_not_supported: std_errc = 38;
pub const std_errc_host_unreachable: std_errc = 113;
pub const std_errc_identifier_removed: std_errc = 43;
pub const std_errc_illegal_byte_sequence: std_errc = 84;
pub const std_errc_inappropriate_io_control_operation: std_errc = 25;
pub const std_errc_interrupted: std_errc = 4;
pub const std_errc_invalid_argument: std_errc = 22;
pub const std_errc_invalid_seek: std_errc = 29;
pub const std_errc_io_error: std_errc = 5;
pub const std_errc_is_a_directory: std_errc = 21;
pub const std_errc_message_size: std_errc = 90;
pub const std_errc_network_down: std_errc = 100;
pub const std_errc_network_reset: std_errc = 102;
pub const std_errc_network_unreachable: std_errc = 101;
pub const std_errc_no_buffer_space: std_errc = 105;
pub const std_errc_no_child_process: std_errc = 10;
pub const std_errc_no_link: std_errc = 67;
pub const std_errc_no_lock_available: std_errc = 37;
pub const std_errc_no_message_available: std_errc = 61;
pub const std_errc_no_message: std_errc = 42;
pub const std_errc_no_protocol_option: std_errc = 92;
pub const std_errc_no_space_on_device: std_errc = 28;
pub const std_errc_no_stream_resources: std_errc = 63;
pub const std_errc_no_such_device_or_address: std_errc = 6;
pub const std_errc_no_such_device: std_errc = 19;
pub const std_errc_no_such_file_or_directory: std_errc = 2;
pub const std_errc_no_such_process: std_errc = 3;
pub const std_errc_not_a_directory: std_errc = 20;
pub const std_errc_not_a_socket: std_errc = 88;
pub const std_errc_not_a_stream: std_errc = 60;
pub const std_errc_not_connected: std_errc = 107;
pub const std_errc_not_enough_memory: std_errc = 12;
pub const std_errc_not_supported: std_errc = 95;
pub const std_errc_operation_canceled: std_errc = 125;
pub const std_errc_operation_in_progress: std_errc = 115;
pub const std_errc_operation_not_permitted: std_errc = 1;
pub const std_errc_operation_not_supported: std_errc = 95;
pub const std_errc_operation_would_block: std_errc = 11;
pub const std_errc_owner_dead: std_errc = 130;
pub const std_errc_permission_denied: std_errc = 13;
pub const std_errc_protocol_error: std_errc = 71;
pub const std_errc_protocol_not_supported: std_errc = 93;
pub const std_errc_read_only_file_system: std_errc = 30;
pub const std_errc_resource_deadlock_would_occur: std_errc = 35;
pub const std_errc_resource_unavailable_try_again: std_errc = 11;
pub const std_errc_result_out_of_range: std_errc = 34;
pub const std_errc_state_not_recoverable: std_errc = 131;
pub const std_errc_stream_timeout: std_errc = 62;
pub const std_errc_text_file_busy: std_errc = 26;
pub const std_errc_timed_out: std_errc = 110;
pub const std_errc_too_many_files_open_in_system: std_errc = 23;
pub const std_errc_too_many_files_open: std_errc = 24;
pub const std_errc_too_many_links: std_errc = 31;
pub const std_errc_too_many_symbolic_link_levels: std_errc = 40;
pub const std_errc_value_too_large: std_errc = 75;
pub const std_errc_wrong_protocol_type: std_errc = 91;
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
                LvalueRef::bind(({ generic_category_40() }).const_cast()),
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
                category_: (({ generic_category_40() }).const_cast()),
            }
        }
    }
}
impl std_error_code {
    pub fn constructor_3_1(this: Ptr<Self>, mut e: std_io_errc) {
        this.write({ make_error_code_41(e) });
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
                LvalueRef::bind(({ system_category_42() }).const_cast()),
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
                category_: (({ system_category_42() }).const_cast()),
            }
        }
    }
}
pub fn operator_eq_43(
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
            temporary!(__tmp_34: Value<std_error_condition > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                temporary!(
                    __tmp_34 = Rc::new(RefCell::new({
                        std_error_category::default_error_condition_virtual(
                            LvalueRef::bind(this.clone()),
                            code,
                        )
                    }))
                );
                operator_eq_43(
                    LvalueRef::bind(__tmp_34.as_pointer()),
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
                    LvalueRef::bind(({ generic_category_40() }).const_cast()),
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
pub fn generic_category_40() -> LvalueRef<Const<std_error_category>> {
    let _ = category_44.with(|_| ());
    return LvalueRef::bind(field_ptr!(category_44.with(|v| v.as_pointer()), __base));
}
pub fn system_category_42() -> LvalueRef<Const<std_error_category>> {
    let _ = category_45.with(|_| ());
    return LvalueRef::bind(field_ptr!(category_45.with(|v| v.as_pointer()), __base));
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
            temporary!(__tmp_35: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            std_runtime_error::constructor_1(
                field_ptr!(this, __base),
                LvalueRef::bind(temporary!(__tmp_35, {
                    std_error_code::message(
                        LvalueRef::bind(code.as_pointer()),
                        __tmp_35.as_pointer(),
                    )
                })),
            )
        };
        field!(field!(field!(this, __base), __base), __vptr)
            .write(VPtr::new(&std_system_error::__VTABLE_0));
        field!(this, code_).write((*code.borrow()).clone());
    }
    pub fn constructor_2(this: Ptr<Self>, code: std_error_code, what: LvalueRef<Const<Vec<i8>>>) {
        let what = what.const_cast();
        let code: Value<std_error_code> = Rc::new(RefCell::new(code));
        {
            temporary!(__tmp_37: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_36: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            std_runtime_error::constructor_1(
                field_ptr!(this, __base),
                LvalueRef::bind(temporary!(
                    __tmp_36 = Rc::new(RefCell::new({
                        let mut __s = {
                            let mut r = { (*what.upgrade().deref()).clone() };
                            r.pop();
                            (Ptr::<i8>::from_string_literal(b": "))
                                .with_c_str(|__s| r.extend_from_slice(__s));
                            r.push(0);
                            r
                        };
                        __s.append_chars(
                            (*temporary!(__tmp_37, {
                                std_error_code::message(
                                    LvalueRef::bind(code.as_pointer()),
                                    __tmp_37.as_pointer(),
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
        field!(field!(field!(this, __base), __base), __vptr)
            .write(VPtr::new(&std_system_error::__VTABLE_0));
        field!(this, code_).write((*code.borrow()).clone());
    }
    pub fn constructor_3(this: Ptr<Self>, mut code: std_error_code, mut what: Ptr<i8>) {
        {
            temporary!(__tmp_38: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            std_system_error::constructor_2(
                this.clone(),
                (code).clone(),
                LvalueRef::bind(temporary!(
                    __tmp_38 = Rc::new(RefCell::new({
                        let mut __bytes = (what).to_c_bytes();
                        __bytes.push(0);
                        __bytes
                    }))
                )),
            )
        };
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
    }
    pub fn constructor_6(
        this: Ptr<Self>,
        mut value: i32,
        category: LvalueRef<Const<std_error_category>>,
        mut what: Ptr<i8>,
    ) {
        let category = category.const_cast();
        {
            temporary!(__tmp_39: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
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
                    __tmp_39 = Rc::new(RefCell::new({
                        let mut __bytes = (what).to_c_bytes();
                        __bytes.push(0);
                        __bytes
                    }))
                )),
            )
        };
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
        field!(field!(field!(this, __base), __base), __vptr)
            .write(VPtr::new(&std_system_error::__VTABLE_0));
        field!(this, code_).write({ (*_a0.upgrade().deref()).code_.clone() });
    }
}
thread_local!(
    static category_44: Value<std___cpp2rust_generic_category> = {
        let __static: Value<std___cpp2rust_generic_category> = Rc::new(RefCell::new({
            let __v: Value<std___cpp2rust_generic_category> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std___cpp2rust_generic_category::constructor_1(__v.as_pointer());
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        }));
        libcc2rs::register_static_destructor(|| {
            Destructible::destroy(ReferenceBinding::bind_lvalue(
                category_44.with(Value::clone).as_pointer(),
            ))
        });
        __static
    };
);
thread_local!(
    static category_45: Value<std___cpp2rust_system_category> = {
        let __static: Value<std___cpp2rust_system_category> = Rc::new(RefCell::new({
            let __v: Value<std___cpp2rust_system_category> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std___cpp2rust_system_category::constructor_1(__v.as_pointer());
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        }));
        libcc2rs::register_static_destructor(|| {
            Destructible::destroy(ReferenceBinding::bind_lvalue(
                category_45.with(Value::clone).as_pointer(),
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
pub fn operator_bitand_46(mut a: std__Ios_Fmtflags, mut b: std__Ios_Fmtflags) -> std__Ios_Fmtflags {
    return ((a as i32) & (b as i32)) as std__Ios_Fmtflags;
}
pub fn operator_bitor_47(mut a: std__Ios_Fmtflags, mut b: std__Ios_Fmtflags) -> std__Ios_Fmtflags {
    return ((a as i32) | (b as i32)) as std__Ios_Fmtflags;
}
pub fn operator_bitnot_48(mut a: std__Ios_Fmtflags) -> std__Ios_Fmtflags {
    return (!(a as i32)) as std__Ios_Fmtflags;
}
pub fn operator_bitor_assign_49(
    a: LvalueRef<std__Ios_Fmtflags>,
    mut b: std__Ios_Fmtflags,
) -> LvalueRef<Const<std__Ios_Fmtflags>> {
    let a = a.as_pointer();
    return LvalueRef::bind(
        match ({ { operator_bitor_47(a.read(), b) } }, (a).clone()) {
            (__tmp_41, __tmp_40) => {
                __tmp_40.write(__tmp_41);
                __tmp_40
            }
        },
    );
}
pub fn operator_bitand_assign_50(
    a: LvalueRef<std__Ios_Fmtflags>,
    mut b: std__Ios_Fmtflags,
) -> LvalueRef<Const<std__Ios_Fmtflags>> {
    let a = a.as_pointer();
    return LvalueRef::bind(
        match ({ { operator_bitand_46(a.read(), b) } }, (a).clone()) {
            (__tmp_43, __tmp_42) => {
                __tmp_42.write(__tmp_43);
                __tmp_42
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
pub fn operator_bitand_51(mut a: std__Ios_Openmode, mut b: std__Ios_Openmode) -> std__Ios_Openmode {
    return ((a as i32) & (b as i32)) as std__Ios_Openmode;
}
pub fn operator_bitor_52(mut a: std__Ios_Openmode, mut b: std__Ios_Openmode) -> std__Ios_Openmode {
    return ((a as i32) | (b as i32)) as std__Ios_Openmode;
}
pub type std__Ios_Iostate = i32;
pub const std__Ios_Iostate__S_goodbit: std__Ios_Iostate = 0;
pub const std__Ios_Iostate__S_badbit: std__Ios_Iostate = 1;
pub const std__Ios_Iostate__S_eofbit: std__Ios_Iostate = 2;
pub const std__Ios_Iostate__S_failbit: std__Ios_Iostate = 4;
pub fn operator_bitand_53(mut a: std__Ios_Iostate, mut b: std__Ios_Iostate) -> std__Ios_Iostate {
    return ((a as i32) & (b as i32)) as std__Ios_Iostate;
}
pub fn operator_bitor_54(mut a: std__Ios_Iostate, mut b: std__Ios_Iostate) -> std__Ios_Iostate {
    return ((a as i32) | (b as i32)) as std__Ios_Iostate;
}
pub fn operator_bitor_assign_55(
    a: LvalueRef<std__Ios_Iostate>,
    mut b: std__Ios_Iostate,
) -> LvalueRef<Const<std__Ios_Iostate>> {
    let a = a.as_pointer();
    return LvalueRef::bind(
        match ({ { operator_bitor_54(a.read(), b) } }, (a).clone()) {
            (__tmp_45, __tmp_44) => {
                __tmp_44.write(__tmp_45);
                __tmp_44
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
pub fn iostream_category_56() -> LvalueRef<Const<std_error_category>> {
    let _ = category_57.with(|_| ());
    return LvalueRef::bind(field_ptr!(category_57.with(|v| v.as_pointer()), __base));
}
pub fn make_error_code_41(mut code: std_io_errc) -> std_error_code {
    return {
        let __v: Value<std_error_code> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        std_error_code::constructor_2(
            __v.as_pointer(),
            code as i32,
            LvalueRef::bind(({ iostream_category_56() }).const_cast()),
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
    pub static boolalpha_58: Value<std__Ios_Fmtflags> =
        Rc::new(RefCell::new(std__Ios_Fmtflags__S_boolalpha));
);
thread_local!(
    pub static dec_59: Value<std__Ios_Fmtflags> = Rc::new(RefCell::new(std__Ios_Fmtflags__S_dec));
);
thread_local!(
    pub static fixed_60: Value<std__Ios_Fmtflags> =
        Rc::new(RefCell::new(std__Ios_Fmtflags__S_fixed));
);
thread_local!(
    pub static hex_61: Value<std__Ios_Fmtflags> = Rc::new(RefCell::new(std__Ios_Fmtflags__S_hex));
);
thread_local!(
    pub static internal_62: Value<std__Ios_Fmtflags> =
        Rc::new(RefCell::new(std__Ios_Fmtflags__S_internal));
);
thread_local!(
    pub static left_63: Value<std__Ios_Fmtflags> = Rc::new(RefCell::new(std__Ios_Fmtflags__S_left));
);
thread_local!(
    pub static oct_64: Value<std__Ios_Fmtflags> = Rc::new(RefCell::new(std__Ios_Fmtflags__S_oct));
);
thread_local!(
    pub static right_65: Value<std__Ios_Fmtflags> =
        Rc::new(RefCell::new(std__Ios_Fmtflags__S_right));
);
thread_local!(
    pub static scientific_66: Value<std__Ios_Fmtflags> =
        Rc::new(RefCell::new(std__Ios_Fmtflags__S_scientific));
);
thread_local!(
    pub static showbase_67: Value<std__Ios_Fmtflags> =
        Rc::new(RefCell::new(std__Ios_Fmtflags__S_showbase));
);
thread_local!(
    pub static showpoint_68: Value<std__Ios_Fmtflags> =
        Rc::new(RefCell::new(std__Ios_Fmtflags__S_showpoint));
);
thread_local!(
    pub static showpos_69: Value<std__Ios_Fmtflags> =
        Rc::new(RefCell::new(std__Ios_Fmtflags__S_showpos));
);
thread_local!(
    pub static skipws_70: Value<std__Ios_Fmtflags> =
        Rc::new(RefCell::new(std__Ios_Fmtflags__S_skipws));
);
thread_local!(
    pub static unitbuf_71: Value<std__Ios_Fmtflags> =
        Rc::new(RefCell::new(std__Ios_Fmtflags__S_unitbuf));
);
thread_local!(
    pub static uppercase_72: Value<std__Ios_Fmtflags> =
        Rc::new(RefCell::new(std__Ios_Fmtflags__S_uppercase));
);
thread_local!(
    pub static adjustfield_73: Value<std__Ios_Fmtflags> = Rc::new(RefCell::new({
        operator_bitor_47(
            { operator_bitor_47(std__Ios_Fmtflags__S_left, std__Ios_Fmtflags__S_right) },
            std__Ios_Fmtflags__S_internal,
        )
    }));
);
thread_local!(
    pub static basefield_74: Value<std__Ios_Fmtflags> = Rc::new(RefCell::new({
        operator_bitor_47(
            { operator_bitor_47(std__Ios_Fmtflags__S_dec, std__Ios_Fmtflags__S_oct) },
            std__Ios_Fmtflags__S_hex,
        )
    }));
);
thread_local!(
    pub static floatfield_75: Value<std__Ios_Fmtflags> = Rc::new(RefCell::new({
        operator_bitor_47(std__Ios_Fmtflags__S_scientific, std__Ios_Fmtflags__S_fixed)
    }));
);
thread_local!(
    pub static badbit_76: Value<std__Ios_Iostate> =
        Rc::new(RefCell::new(std__Ios_Iostate__S_badbit));
);
thread_local!(
    pub static eofbit_77: Value<std__Ios_Iostate> =
        Rc::new(RefCell::new(std__Ios_Iostate__S_eofbit));
);
thread_local!(
    pub static failbit_78: Value<std__Ios_Iostate> =
        Rc::new(RefCell::new(std__Ios_Iostate__S_failbit));
);
thread_local!(
    pub static goodbit_79: Value<std__Ios_Iostate> =
        Rc::new(RefCell::new(std__Ios_Iostate__S_goodbit));
);
thread_local!(
    pub static app_80: Value<std__Ios_Openmode> = Rc::new(RefCell::new(std__Ios_Openmode__S_app));
);
thread_local!(
    pub static ate_81: Value<std__Ios_Openmode> = Rc::new(RefCell::new(std__Ios_Openmode__S_ate));
);
thread_local!(
    pub static binary_82: Value<std__Ios_Openmode> =
        Rc::new(RefCell::new(std__Ios_Openmode__S_bin));
);
thread_local!(
    pub static in_83: Value<std__Ios_Openmode> = Rc::new(RefCell::new(std__Ios_Openmode__S_in));
);
thread_local!(
    pub static out_84: Value<std__Ios_Openmode> = Rc::new(RefCell::new(std__Ios_Openmode__S_out));
);
thread_local!(
    pub static trunc_85: Value<std__Ios_Openmode> =
        Rc::new(RefCell::new(std__Ios_Openmode__S_trunc));
);
thread_local!(
    pub static noreplace_86: Value<std__Ios_Openmode> =
        Rc::new(RefCell::new(std__Ios_Openmode__S_noreplace));
);
thread_local!(
    pub static beg_87: Value<std__Ios_Seekdir> = Rc::new(RefCell::new(std__Ios_Seekdir__S_beg));
);
thread_local!(
    pub static cur_88: Value<std__Ios_Seekdir> = Rc::new(RefCell::new(std__Ios_Seekdir__S_cur));
);
thread_local!(
    pub static end_89: Value<std__Ios_Seekdir> = Rc::new(RefCell::new(std__Ios_Seekdir__S_end));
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
        field!(field!(field!(field!(this, __base), __base), __base), __vptr)
            .write(VPtr::new(&std_ios_base_failure::__VTABLE_0));
    }
    pub fn constructor_4(this: Ptr<Self>, _a0: LvalueRef<Const<std_ios_base_failure>>) {
        let _a0 = _a0.const_cast();
        std_system_error::constructor_8(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        field!(field!(field!(field!(this, __base), __base), __base), __vptr)
            .write(VPtr::new(&std_ios_base_failure::__VTABLE_0));
    }
    pub fn constructor_5(this: Ptr<Self>, _a0: RvalueRef<std_ios_base_failure>) {
        let _a0 = _a0.as_pointer();
        std_system_error::constructor_9(
            field_ptr!(this, __base),
            RvalueRef::bind(field_ptr!(_a0, __base)),
        );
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
        operator_bitor_assign_49(LvalueRef::bind(field_ptr!(this, flags_)), flags);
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
            operator_bitor_47(
                { operator_bitand_46(field!(this, flags_).read(), { operator_bitnot_48(mask) }) },
                { operator_bitand_46(flags, mask) },
            )
        };
        field!(this, flags_).write(__rhs);
        return old;
    }
    pub fn unsetf(this: LvalueRef<Self>, mut mask: std__Ios_Fmtflags) {
        let this = this.as_pointer();
        operator_bitand_assign_50(LvalueRef::bind(field_ptr!(this, flags_)), {
            operator_bitnot_48(mask)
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
        let mut old: bool = synced_90.with(|rc| *rc.borrow());
        synced_90.with(|rc| *rc.borrow_mut() = sync);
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
        return (*next_91.with(Value::clone).borrow_mut()).postfix_inc();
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
            .write({ operator_bitor_47(4096 as std__Ios_Fmtflags, 2 as std__Ios_Fmtflags) });
        field!(this, precision_).write(6_isize);
        field!(this, width_).write(0_isize);
        field!(this, state_).write(0 as std__Ios_Iostate);
        field!(this, exceptions_).write(0 as std__Ios_Iostate);
        field!(this, callbacks_).write(Ptr::<std_ios_base___callback>::null());
        field!(this, words_).write(Ptr::<std___cpp2rust_stream_word>::null());
        std_locale::constructor_1(field_ptr!(this, locale_));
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
            operator_bitor_assign_55(
                LvalueRef::bind(field_ptr!(this, state_)),
                1 as std__Ios_Iostate,
            );
            if ({ operator_bitand_53(field!(this, exceptions_).read(), 1 as std__Ios_Iostate) })
                != 0
            {
                {
                    temporary!(__tmp_46: Value<std_error_code > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                    ::libcc2rs::throw(
                        {
                            let __p = Ptr::alloc(
                                <std_ios_base_failure as ZeroInitialization>::zero_init(),
                            );
                            std_ios_base_failure::constructor_2(
                                __p.clone(),
                                Ptr::<i8>::from_string_literal(b"ios_base::iword"),
                                LvalueRef::bind(temporary!(
                                    __tmp_46,
                                    std_error_code::constructor_3_1(
                                        __tmp_46.as_pointer(),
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
thread_local!(
    static category_57: Value<std___cpp2rust_iostream_category> = {
        let __static: Value<std___cpp2rust_iostream_category> = Rc::new(RefCell::new({
            let __v: Value<std___cpp2rust_iostream_category> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std___cpp2rust_iostream_category::constructor_1(__v.as_pointer());
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        }));
        libcc2rs::register_static_destructor(|| {
            Destructible::destroy(ReferenceBinding::bind_lvalue(
                category_57.with(Value::clone).as_pointer(),
            ))
        });
        __static
    };
);
thread_local!(
    static synced_90: Value<bool> = Rc::new(RefCell::new(true));
);
thread_local!(
    static next_91: Value<i32> = Rc::new(RefCell::new(0));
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
    pub fn sbumpc(this: LvalueRef<Self>) -> i32 {
        let this = this.as_pointer();
        if { field!(this, gptr_).cloned() } != { field!(this, egptr_).cloned() } {
            let mut c: i32 =
                ({ char_traits_to_int_type_92(LvalueRef::bind(field!(this, gptr_).cloned())) })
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
            ({ char_traits_to_int_type_92(LvalueRef::bind(field!(this, gptr_).cloned())) }) as i32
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
            return ({ char_traits_to_int_type_92(LvalueRef::bind(c.as_pointer())) }) as i32;
        }
        return {
            std_basic_streambuf_char__std_char_traits_char__::overflow_virtual(
                LvalueRef::bind(this.clone()),
                ({ char_traits_to_int_type_92(LvalueRef::bind(c.as_pointer())) }) as i32,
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
                    char_traits_copy_93(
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
                temporary!(__tmp_47: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                {
                    temporary!(__tmp_47 = Rc::new(RefCell::new(({ char_traits_eof_94() }) as i32)));
                    char_traits_eq_int_type_95(
                        LvalueRef::bind(c.as_pointer()),
                        LvalueRef::bind(__tmp_47.as_pointer()),
                    )
                }
            } {
                break;
            }
            let __rhs = ({ char_traits_to_char_type_96(LvalueRef::bind(c.as_pointer())) }) as i8;
            elem!(chars, read).write(__rhs);
            read.prefix_inc();
        }
        return read;
    }
    fn underflow(this: LvalueRef<Self>) -> i32 {
        let this = this.as_pointer();
        return ({ char_traits_eof_94() }) as i32;
    }
    fn uflow(this: LvalueRef<Self>) -> i32 {
        let this = this.as_pointer();
        if {
            temporary!(__tmp_48: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_49: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                temporary!(
                    __tmp_48 = Rc::new(RefCell::new({
                        std_basic_streambuf_char__std_char_traits_char__::underflow_virtual(
                            LvalueRef::bind(this.clone()),
                        )
                    }))
                );
                temporary!(__tmp_49 = Rc::new(RefCell::new(({ char_traits_eof_94() }) as i32)));
                char_traits_eq_int_type_95(
                    LvalueRef::bind(__tmp_48.as_pointer()),
                    LvalueRef::bind(__tmp_49.as_pointer()),
                )
            }
        } {
            return ({ char_traits_eof_94() }) as i32;
        }
        let mut c: i32 =
            ({ char_traits_to_int_type_92(LvalueRef::bind(field!(this, gptr_).cloned())) }) as i32;
        field!(this, gptr_).with_mut(|__v| {
            __v.prefix_inc();
        });
        return c;
    }
    fn pbackfail(this: LvalueRef<Self>, mut _a0: i32) -> i32 {
        let this = this.as_pointer();
        return ({ char_traits_eof_94() }) as i32;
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
                    char_traits_copy_93(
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
                temporary!(__tmp_50: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                temporary!(__tmp_51: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                {
                    temporary!(
                        __tmp_50 = Rc::new(RefCell::new({
                            std_basic_streambuf_char__std_char_traits_char__::overflow_virtual(
                                LvalueRef::bind(this.clone()),
                                ({
                                    char_traits_to_int_type_92(LvalueRef::bind(
                                        chars.offset((written) as isize),
                                    ))
                                }) as i32,
                            )
                        }))
                    );
                    temporary!(__tmp_51 = Rc::new(RefCell::new(({ char_traits_eof_94() }) as i32)));
                    char_traits_eq_int_type_95(
                        LvalueRef::bind(__tmp_50.as_pointer()),
                        LvalueRef::bind(__tmp_51.as_pointer()),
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
        return ({ char_traits_eof_94() }) as i32;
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
#[derive(TypeTraits, CppRecord, MoveAssignable)]
#[byte_size(64)]
pub struct std_basic_streambuf_wchar_t__std_char_traits_wchar_t__ {
    #[offset(0)]
    #[byte_size(8)]
    pub __vptr: VPtr<std_basic_streambuf_wchar_t__std_char_traits_wchar_t___VTable>,
    #[offset(8)]
    #[byte_size(8)]
    eback_: Ptr<i32>,
    #[offset(16)]
    #[byte_size(8)]
    gptr_: Ptr<i32>,
    #[offset(24)]
    #[byte_size(8)]
    egptr_: Ptr<i32>,
    #[offset(32)]
    #[byte_size(8)]
    pbase_: Ptr<i32>,
    #[offset(40)]
    #[byte_size(8)]
    pptr_: Ptr<i32>,
    #[offset(48)]
    #[byte_size(8)]
    epptr_: Ptr<i32>,
    #[offset(56)]
    #[byte_size(8)]
    locale_: std_locale,
}
pub struct std_basic_streambuf_wchar_t__std_char_traits_wchar_t___VTable {
    pub __type: TypeInfo,
    pub __cast: fn(
        Ptr<std_basic_streambuf_wchar_t__std_char_traits_wchar_t__>,
        ::std::any::TypeId,
    ) -> Option<Box<dyn ::std::any::Any>>,
    pub __delete: fn(Ptr<std_basic_streambuf_wchar_t__std_char_traits_wchar_t__>),
    pub __destroy: fn(Ptr<std_basic_streambuf_wchar_t__std_char_traits_wchar_t__>),
    pub imbue: fn(
        LvalueRef<std_basic_streambuf_wchar_t__std_char_traits_wchar_t__>,
        LvalueRef<Const<std_locale>>,
    ),
    pub setbuf: fn(
        LvalueRef<std_basic_streambuf_wchar_t__std_char_traits_wchar_t__>,
        Ptr<i32>,
        isize,
    ) -> Ptr<std_basic_streambuf_wchar_t__std_char_traits_wchar_t__>,
    pub seekoff: fn(
        LvalueRef<std_basic_streambuf_wchar_t__std_char_traits_wchar_t__>,
        i64,
        std__Ios_Seekdir,
        std__Ios_Openmode,
    ) -> std_fpos___mbstate_t_,
    pub seekpos: fn(
        LvalueRef<std_basic_streambuf_wchar_t__std_char_traits_wchar_t__>,
        std_fpos___mbstate_t_,
        std__Ios_Openmode,
    ) -> std_fpos___mbstate_t_,
    pub sync: fn(LvalueRef<std_basic_streambuf_wchar_t__std_char_traits_wchar_t__>) -> i32,
    pub showmanyc: fn(LvalueRef<std_basic_streambuf_wchar_t__std_char_traits_wchar_t__>) -> isize,
    pub xsgetn: fn(
        LvalueRef<std_basic_streambuf_wchar_t__std_char_traits_wchar_t__>,
        Ptr<i32>,
        isize,
    ) -> isize,
    pub underflow: fn(LvalueRef<std_basic_streambuf_wchar_t__std_char_traits_wchar_t__>) -> u32,
    pub uflow: fn(LvalueRef<std_basic_streambuf_wchar_t__std_char_traits_wchar_t__>) -> u32,
    pub pbackfail:
        fn(LvalueRef<std_basic_streambuf_wchar_t__std_char_traits_wchar_t__>, u32) -> u32,
    pub xsputn: fn(
        LvalueRef<std_basic_streambuf_wchar_t__std_char_traits_wchar_t__>,
        Ptr<i32>,
        isize,
    ) -> isize,
    pub overflow: fn(LvalueRef<std_basic_streambuf_wchar_t__std_char_traits_wchar_t__>, u32) -> u32,
}
impl std_basic_streambuf_wchar_t__std_char_traits_wchar_t__ {
    const __VTABLE_0: std_basic_streambuf_wchar_t__std_char_traits_wchar_t___VTable =
        std_basic_streambuf_wchar_t__std_char_traits_wchar_t___VTable {
            __type: TypeInfo::of::<std_basic_streambuf_wchar_t__std_char_traits_wchar_t__>(
                c"St15basic_streambufIwSt11char_traitsIwEE",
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
                std_basic_streambuf_wchar_t__std_char_traits_wchar_t__::imbue(
                    LvalueRef::bind(__this.as_pointer()),
                    __a0,
                )
            },
            setbuf: |__this, __a0, __a1| {
                std_basic_streambuf_wchar_t__std_char_traits_wchar_t__::setbuf(
                    LvalueRef::bind(__this.as_pointer()),
                    __a0,
                    __a1,
                )
            },
            seekoff: |__this, __a0, __a1, __a2| {
                std_basic_streambuf_wchar_t__std_char_traits_wchar_t__::seekoff(
                    LvalueRef::bind(__this.as_pointer()),
                    __a0,
                    __a1,
                    __a2,
                )
            },
            seekpos: |__this, __a0, __a1| {
                std_basic_streambuf_wchar_t__std_char_traits_wchar_t__::seekpos(
                    LvalueRef::bind(__this.as_pointer()),
                    __a0,
                    __a1,
                )
            },
            sync: |__this| {
                std_basic_streambuf_wchar_t__std_char_traits_wchar_t__::sync(LvalueRef::bind(
                    __this.as_pointer(),
                ))
            },
            showmanyc: |__this| {
                std_basic_streambuf_wchar_t__std_char_traits_wchar_t__::showmanyc(LvalueRef::bind(
                    __this.as_pointer(),
                ))
            },
            xsgetn: |__this, __a0, __a1| {
                std_basic_streambuf_wchar_t__std_char_traits_wchar_t__::xsgetn(
                    LvalueRef::bind(__this.as_pointer()),
                    __a0,
                    __a1,
                )
            },
            underflow: |__this| {
                std_basic_streambuf_wchar_t__std_char_traits_wchar_t__::underflow(LvalueRef::bind(
                    __this.as_pointer(),
                ))
            },
            uflow: |__this| {
                std_basic_streambuf_wchar_t__std_char_traits_wchar_t__::uflow(LvalueRef::bind(
                    __this.as_pointer(),
                ))
            },
            pbackfail: |__this, __a0| {
                std_basic_streambuf_wchar_t__std_char_traits_wchar_t__::pbackfail(
                    LvalueRef::bind(__this.as_pointer()),
                    __a0,
                )
            },
            xsputn: |__this, __a0, __a1| {
                std_basic_streambuf_wchar_t__std_char_traits_wchar_t__::xsputn(
                    LvalueRef::bind(__this.as_pointer()),
                    __a0,
                    __a1,
                )
            },
            overflow: |__this, __a0| {
                std_basic_streambuf_wchar_t__std_char_traits_wchar_t__::overflow(
                    LvalueRef::bind(__this.as_pointer()),
                    __a0,
                )
            },
        };
    pub fn imbue_virtual(
        this: LvalueRef<std_basic_streambuf_wchar_t__std_char_traits_wchar_t__>,
        __a0: LvalueRef<Const<std_locale>>,
    ) {
        let __f = this.as_pointer().with(|__s| __s.__vptr).get().imbue;
        __f(this, __a0)
    }
    pub fn setbuf_virtual(
        this: LvalueRef<std_basic_streambuf_wchar_t__std_char_traits_wchar_t__>,
        __a0: Ptr<i32>,
        __a1: isize,
    ) -> Ptr<std_basic_streambuf_wchar_t__std_char_traits_wchar_t__> {
        let __f = this.as_pointer().with(|__s| __s.__vptr).get().setbuf;
        __f(this, __a0, __a1)
    }
    pub fn seekoff_virtual(
        this: LvalueRef<std_basic_streambuf_wchar_t__std_char_traits_wchar_t__>,
        __a0: i64,
        __a1: std__Ios_Seekdir,
        __a2: std__Ios_Openmode,
    ) -> std_fpos___mbstate_t_ {
        let __f = this.as_pointer().with(|__s| __s.__vptr).get().seekoff;
        __f(this, __a0, __a1, __a2)
    }
    pub fn seekpos_virtual(
        this: LvalueRef<std_basic_streambuf_wchar_t__std_char_traits_wchar_t__>,
        __a0: std_fpos___mbstate_t_,
        __a1: std__Ios_Openmode,
    ) -> std_fpos___mbstate_t_ {
        let __f = this.as_pointer().with(|__s| __s.__vptr).get().seekpos;
        __f(this, __a0, __a1)
    }
    pub fn sync_virtual(
        this: LvalueRef<std_basic_streambuf_wchar_t__std_char_traits_wchar_t__>,
    ) -> i32 {
        let __f = this.as_pointer().with(|__s| __s.__vptr).get().sync;
        __f(this)
    }
    pub fn showmanyc_virtual(
        this: LvalueRef<std_basic_streambuf_wchar_t__std_char_traits_wchar_t__>,
    ) -> isize {
        let __f = this.as_pointer().with(|__s| __s.__vptr).get().showmanyc;
        __f(this)
    }
    pub fn xsgetn_virtual(
        this: LvalueRef<std_basic_streambuf_wchar_t__std_char_traits_wchar_t__>,
        __a0: Ptr<i32>,
        __a1: isize,
    ) -> isize {
        let __f = this.as_pointer().with(|__s| __s.__vptr).get().xsgetn;
        __f(this, __a0, __a1)
    }
    pub fn underflow_virtual(
        this: LvalueRef<std_basic_streambuf_wchar_t__std_char_traits_wchar_t__>,
    ) -> u32 {
        let __f = this.as_pointer().with(|__s| __s.__vptr).get().underflow;
        __f(this)
    }
    pub fn uflow_virtual(
        this: LvalueRef<std_basic_streambuf_wchar_t__std_char_traits_wchar_t__>,
    ) -> u32 {
        let __f = this.as_pointer().with(|__s| __s.__vptr).get().uflow;
        __f(this)
    }
    pub fn pbackfail_virtual(
        this: LvalueRef<std_basic_streambuf_wchar_t__std_char_traits_wchar_t__>,
        __a0: u32,
    ) -> u32 {
        let __f = this.as_pointer().with(|__s| __s.__vptr).get().pbackfail;
        __f(this, __a0)
    }
    pub fn xsputn_virtual(
        this: LvalueRef<std_basic_streambuf_wchar_t__std_char_traits_wchar_t__>,
        __a0: Ptr<i32>,
        __a1: isize,
    ) -> isize {
        let __f = this.as_pointer().with(|__s| __s.__vptr).get().xsputn;
        __f(this, __a0, __a1)
    }
    pub fn overflow_virtual(
        this: LvalueRef<std_basic_streambuf_wchar_t__std_char_traits_wchar_t__>,
        __a0: u32,
    ) -> u32 {
        let __f = this.as_pointer().with(|__s| __s.__vptr).get().overflow;
        __f(this, __a0)
    }
}
impl std_basic_streambuf_wchar_t__std_char_traits_wchar_t__ {
    fn delete_virtual(__p: Ptr<std_basic_streambuf_wchar_t__std_char_traits_wchar_t__>) {
        let __p = __p.clone();
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl std_basic_streambuf_wchar_t__std_char_traits_wchar_t__ {
    fn destroy_virtual(this: LvalueRef<std_basic_streambuf_wchar_t__std_char_traits_wchar_t__>) {
        let __p = this.as_pointer();
        let __p = __p.clone();
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl std_basic_streambuf_wchar_t__std_char_traits_wchar_t__ {
    pub fn sbumpc(this: LvalueRef<Self>) -> u32 {
        let this = this.as_pointer();
        if { field!(this, gptr_).cloned() } != { field!(this, egptr_).cloned() } {
            let mut c: u32 =
                ({ char_traits_to_int_type_97(LvalueRef::bind(field!(this, gptr_).cloned())) })
                    as u32;
            field!(this, gptr_).with_mut(|__v| {
                __v.prefix_inc();
            });
            return c;
        }
        return {
            std_basic_streambuf_wchar_t__std_char_traits_wchar_t__::uflow_virtual(LvalueRef::bind(
                this.clone(),
            ))
        };
    }
    pub fn sgetc(this: LvalueRef<Self>) -> u32 {
        let this = this.as_pointer();
        return if { field!(this, gptr_).cloned() } != { field!(this, egptr_).cloned() } {
            ({ char_traits_to_int_type_97(LvalueRef::bind(field!(this, gptr_).cloned())) }) as u32
        } else {
            {
                std_basic_streambuf_wchar_t__std_char_traits_wchar_t__::underflow_virtual(
                    LvalueRef::bind(this.clone()),
                )
            }
        };
    }
    pub fn sputc(this: LvalueRef<Self>, c: i32) -> u32 {
        let this = this.as_pointer();
        let c: Value<i32> = Rc::new(RefCell::new(c));
        if { field!(this, pptr_).cloned() } != { field!(this, epptr_).cloned() } {
            field!(this, pptr_).cloned().write({ *c.borrow() });
            field!(this, pptr_).with_mut(|__v| {
                __v.prefix_inc();
            });
            return ({ char_traits_to_int_type_97(LvalueRef::bind(c.as_pointer())) }) as u32;
        }
        return {
            std_basic_streambuf_wchar_t__std_char_traits_wchar_t__::overflow_virtual(
                LvalueRef::bind(this.clone()),
                ({ char_traits_to_int_type_97(LvalueRef::bind(c.as_pointer())) }) as u32,
            )
        };
    }
    fn constructor_1(this: Ptr<Self>) {
        field!(this, __vptr).write(VPtr::new(
            &std_basic_streambuf_wchar_t__std_char_traits_wchar_t__::__VTABLE_0,
        ));
        field!(this, eback_).write(Ptr::<i32>::null());
        field!(this, gptr_).write(Ptr::<i32>::null());
        field!(this, egptr_).write(Ptr::<i32>::null());
        field!(this, pbase_).write(Ptr::<i32>::null());
        field!(this, pptr_).write(Ptr::<i32>::null());
        field!(this, epptr_).write(Ptr::<i32>::null());
        std_locale::constructor_1(field_ptr!(this, locale_));
    }
    fn constructor_2(
        this: Ptr<Self>,
        other: LvalueRef<Const<std_basic_streambuf_wchar_t__std_char_traits_wchar_t__>>,
    ) {
        let other = other.const_cast();
        field!(this, __vptr).write(VPtr::new(
            &std_basic_streambuf_wchar_t__std_char_traits_wchar_t__::__VTABLE_0,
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
    }
    fn imbue(this: LvalueRef<Self>, _a0: LvalueRef<Const<std_locale>>) {
        let this = this.as_pointer();
        let _a0 = _a0.const_cast();
    }
    fn setbuf(
        this: LvalueRef<Self>,
        mut _a0: Ptr<i32>,
        mut _a1: isize,
    ) -> Ptr<std_basic_streambuf_wchar_t__std_char_traits_wchar_t__> {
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
    fn xsgetn(this: LvalueRef<Self>, mut chars: Ptr<i32>, mut n: isize) -> isize {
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
                    char_traits_copy_98(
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
            let c: Value<u32> = Rc::new(RefCell::new({
                std_basic_streambuf_wchar_t__std_char_traits_wchar_t__::uflow_virtual(
                    LvalueRef::bind(this.clone()),
                )
            }));
            if {
                temporary!(__tmp_52: Value<u32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                {
                    temporary!(__tmp_52 = Rc::new(RefCell::new(({ char_traits_eof_99() }) as u32)));
                    char_traits_eq_int_type_100(
                        LvalueRef::bind(c.as_pointer()),
                        LvalueRef::bind(__tmp_52.as_pointer()),
                    )
                }
            } {
                break;
            }
            let __rhs = ({ char_traits_to_char_type_101(LvalueRef::bind(c.as_pointer())) }) as i32;
            elem!(chars, read).write(__rhs);
            read.prefix_inc();
        }
        return read;
    }
    fn underflow(this: LvalueRef<Self>) -> u32 {
        let this = this.as_pointer();
        return ({ char_traits_eof_99() }) as u32;
    }
    fn uflow(this: LvalueRef<Self>) -> u32 {
        let this = this.as_pointer();
        if {
            temporary!(__tmp_53: Value<u32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_54: Value<u32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                temporary!(
                    __tmp_53 = Rc::new(RefCell::new({
                        std_basic_streambuf_wchar_t__std_char_traits_wchar_t__::underflow_virtual(
                            LvalueRef::bind(this.clone()),
                        )
                    }))
                );
                temporary!(__tmp_54 = Rc::new(RefCell::new(({ char_traits_eof_99() }) as u32)));
                char_traits_eq_int_type_100(
                    LvalueRef::bind(__tmp_53.as_pointer()),
                    LvalueRef::bind(__tmp_54.as_pointer()),
                )
            }
        } {
            return ({ char_traits_eof_99() }) as u32;
        }
        let mut c: u32 =
            ({ char_traits_to_int_type_97(LvalueRef::bind(field!(this, gptr_).cloned())) }) as u32;
        field!(this, gptr_).with_mut(|__v| {
            __v.prefix_inc();
        });
        return c;
    }
    fn pbackfail(this: LvalueRef<Self>, mut _a0: u32) -> u32 {
        let this = this.as_pointer();
        return ({ char_traits_eof_99() }) as u32;
    }
    fn xsputn(this: LvalueRef<Self>, mut chars: Ptr<i32>, mut n: isize) -> isize {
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
                    char_traits_copy_98(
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
                temporary!(__tmp_55: Value<u32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                temporary!(__tmp_56: Value<u32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                {
                    temporary!(
                        __tmp_55 = Rc::new(RefCell::new({
                            std_basic_streambuf_wchar_t__std_char_traits_wchar_t__::overflow_virtual(
                                LvalueRef::bind(this.clone()),
                                ({
                                    char_traits_to_int_type_97(LvalueRef::bind(
                                        chars.offset((written) as isize),
                                    ))
                                }) as u32,
                            )
                        }))
                    );
                    temporary!(__tmp_56 = Rc::new(RefCell::new(({ char_traits_eof_99() }) as u32)));
                    char_traits_eq_int_type_100(
                        LvalueRef::bind(__tmp_55.as_pointer()),
                        LvalueRef::bind(__tmp_56.as_pointer()),
                    )
                }
            } {
                break;
            }
            written.prefix_inc();
        }
        return written;
    }
    fn overflow(this: LvalueRef<Self>, mut _a0: u32) -> u32 {
        let this = this.as_pointer();
        return ({ char_traits_eof_99() }) as u32;
    }
}
impl Destructible for std_basic_streambuf_wchar_t__std_char_traits_wchar_t__ {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        field!(this, __vptr).write(VPtr::new(
            &std_basic_streambuf_wchar_t__std_char_traits_wchar_t__::__VTABLE_0,
        ));
        Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, locale_)));
    }
    fn delete_object(this: Ptr<Self>) {
        Self::delete_virtual(this)
    }
}
impl CopyAssignable for std_basic_streambuf_wchar_t__std_char_traits_wchar_t__ {
    fn copy_assign(
        this: LvalueRef<Self>,
        other: LvalueRef<Const<std_basic_streambuf_wchar_t__std_char_traits_wchar_t__>>,
    ) -> LvalueRef<std_basic_streambuf_wchar_t__std_char_traits_wchar_t__> {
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
pub struct std_istreambuf_iterator_char____proxy {
    #[offset(0)]
    value_: i8,
    #[offset(8)]
    #[byte_size(8)]
    buffer_: Ptr<std_basic_streambuf_char__std_char_traits_char__>,
}
impl std_istreambuf_iterator_char____proxy {
    pub fn constructor_1(
        this: Ptr<Self>,
        mut value: i8,
        mut buffer: Ptr<std_basic_streambuf_char__std_char_traits_char__>,
    ) {
        field!(this, value_).write(value);
        field!(this, buffer_).write((buffer).clone());
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std_istreambuf_iterator_char__std_char_traits_char__ {
    #[offset(0)]
    #[byte_size(8)]
    buffer_: Ptr<std_basic_streambuf_char__std_char_traits_char__>,
}
impl std_istreambuf_iterator_char__std_char_traits_char__ {
    pub fn operator_deref(this: LvalueRef<Const<Self>>) -> i8 {
        let this = this.const_cast();
        return ({
            std_basic_streambuf_char__std_char_traits_char__::sgetc(LvalueRef::bind(
                field!(this, buffer_).cloned(),
            ))
        }) as i8;
    }
    pub fn operator_inc_7(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std_istreambuf_iterator_char__std_char_traits_char__> {
        let this = this.as_pointer();
        {
            std_basic_streambuf_char__std_char_traits_char__::sbumpc(LvalueRef::bind(
                field!(this, buffer_).cloned(),
            ))
        };
        return LvalueRef::bind((this).clone());
    }
    pub fn operator_post_inc_8(
        this: LvalueRef<Self>,
        mut _a0: i32,
    ) -> std_istreambuf_iterator_char____proxy {
        let this = this.as_pointer();
        return {
            let __v: Value<std_istreambuf_iterator_char____proxy> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std_istreambuf_iterator_char____proxy::constructor_1(
                __v.as_pointer(),
                ({
                    std_basic_streambuf_char__std_char_traits_char__::sbumpc(LvalueRef::bind(
                        field!(this, buffer_).cloned(),
                    ))
                }) as i8,
                field!(this, buffer_).cloned(),
            );
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        };
    }
    pub fn equal(
        this: LvalueRef<Const<Self>>,
        other: LvalueRef<Const<std_istreambuf_iterator_char__std_char_traits_char__>>,
    ) -> bool {
        let this = this.const_cast();
        let other = other.const_cast();
        return {
            ({
                std_istreambuf_iterator_char__std_char_traits_char__::__at_end(LvalueRef::bind(
                    this.clone(),
                ))
            }) as i32
        } == {
            ({
                std_istreambuf_iterator_char__std_char_traits_char__::__at_end(LvalueRef::bind(
                    (other).clone(),
                ))
            }) as i32
        };
    }
    pub fn __at_end(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.const_cast();
        return ((field!(this, buffer_).cloned()).is_null())
            || (({
                std_basic_streambuf_char__std_char_traits_char__::sgetc(LvalueRef::bind(
                    field!(this, buffer_).cloned(),
                ))
            }) == (-1_i32 as i32));
    }
}
impl IteratorTraits for std_istreambuf_iterator_char__std_char_traits_char__ {
    type DifferenceType = i64;
    type ValueType = i8;
    type Pointer = ();
    type Reference = i8;
    type IteratorCategory = InputIteratorTag;
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(16)]
pub struct std_istreambuf_iterator_wchar_t____proxy {
    #[offset(0)]
    value_: i32,
    #[offset(8)]
    #[byte_size(8)]
    buffer_: Ptr<std_basic_streambuf_wchar_t__std_char_traits_wchar_t__>,
}
impl std_istreambuf_iterator_wchar_t____proxy {
    pub fn constructor_1(
        this: Ptr<Self>,
        mut value: i32,
        mut buffer: Ptr<std_basic_streambuf_wchar_t__std_char_traits_wchar_t__>,
    ) {
        field!(this, value_).write(value);
        field!(this, buffer_).write((buffer).clone());
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std_istreambuf_iterator_wchar_t__std_char_traits_wchar_t__ {
    #[offset(0)]
    #[byte_size(8)]
    buffer_: Ptr<std_basic_streambuf_wchar_t__std_char_traits_wchar_t__>,
}
impl std_istreambuf_iterator_wchar_t__std_char_traits_wchar_t__ {
    pub fn operator_deref(this: LvalueRef<Const<Self>>) -> i32 {
        let this = this.const_cast();
        return ({
            std_basic_streambuf_wchar_t__std_char_traits_wchar_t__::sgetc(LvalueRef::bind(
                field!(this, buffer_).cloned(),
            ))
        }) as i32;
    }
    pub fn operator_inc_7(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std_istreambuf_iterator_wchar_t__std_char_traits_wchar_t__> {
        let this = this.as_pointer();
        {
            std_basic_streambuf_wchar_t__std_char_traits_wchar_t__::sbumpc(LvalueRef::bind(
                field!(this, buffer_).cloned(),
            ))
        };
        return LvalueRef::bind((this).clone());
    }
    pub fn operator_post_inc_8(
        this: LvalueRef<Self>,
        mut _a0: i32,
    ) -> std_istreambuf_iterator_wchar_t____proxy {
        let this = this.as_pointer();
        return {
            let __v: Value<std_istreambuf_iterator_wchar_t____proxy> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std_istreambuf_iterator_wchar_t____proxy::constructor_1(
                __v.as_pointer(),
                ({
                    std_basic_streambuf_wchar_t__std_char_traits_wchar_t__::sbumpc(LvalueRef::bind(
                        field!(this, buffer_).cloned(),
                    ))
                }) as i32,
                field!(this, buffer_).cloned(),
            );
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        };
    }
    pub fn equal(
        this: LvalueRef<Const<Self>>,
        other: LvalueRef<Const<std_istreambuf_iterator_wchar_t__std_char_traits_wchar_t__>>,
    ) -> bool {
        let this = this.const_cast();
        let other = other.const_cast();
        return {
            ({
                std_istreambuf_iterator_wchar_t__std_char_traits_wchar_t__::__at_end(
                    LvalueRef::bind(this.clone()),
                )
            }) as i32
        } == {
            ({
                std_istreambuf_iterator_wchar_t__std_char_traits_wchar_t__::__at_end(
                    LvalueRef::bind((other).clone()),
                )
            }) as i32
        };
    }
    pub fn __at_end(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.const_cast();
        return ((field!(this, buffer_).cloned()).is_null())
            || (({
                std_basic_streambuf_wchar_t__std_char_traits_wchar_t__::sgetc(LvalueRef::bind(
                    field!(this, buffer_).cloned(),
                ))
            }) == (-1_i32 as u32));
    }
}
impl IteratorTraits for std_istreambuf_iterator_wchar_t__std_char_traits_wchar_t__ {
    type DifferenceType = i64;
    type ValueType = i32;
    type Pointer = ();
    type Reference = i32;
    type IteratorCategory = InputIteratorTag;
}
pub fn operator_eq_102(
    a: LvalueRef<Const<std_istreambuf_iterator_char__std_char_traits_char__>>,
    b: LvalueRef<Const<std_istreambuf_iterator_char__std_char_traits_char__>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return {
        std_istreambuf_iterator_char__std_char_traits_char__::equal(
            LvalueRef::bind((a).clone()),
            LvalueRef::bind((b).clone()),
        )
    };
}
pub fn operator_eq_103(
    a: LvalueRef<Const<std_istreambuf_iterator_wchar_t__std_char_traits_wchar_t__>>,
    b: LvalueRef<Const<std_istreambuf_iterator_wchar_t__std_char_traits_wchar_t__>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return {
        std_istreambuf_iterator_wchar_t__std_char_traits_wchar_t__::equal(
            LvalueRef::bind((a).clone()),
            LvalueRef::bind((b).clone()),
        )
    };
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
    pub static upper_104: Value<u16> = Rc::new(RefCell::new((1 << 8) as u16));
);
thread_local!(
    pub static lower_105: Value<u16> = Rc::new(RefCell::new((1 << 9) as u16));
);
thread_local!(
    pub static alpha_106: Value<u16> = Rc::new(RefCell::new((1 << 10) as u16));
);
thread_local!(
    pub static digit_107: Value<u16> = Rc::new(RefCell::new((1 << 11) as u16));
);
thread_local!(
    pub static xdigit_108: Value<u16> = Rc::new(RefCell::new((1 << 12) as u16));
);
thread_local!(
    pub static space_109: Value<u16> = Rc::new(RefCell::new((1 << 13) as u16));
);
thread_local!(
    pub static print_110: Value<u16> = Rc::new(RefCell::new((1 << 14) as u16));
);
thread_local!(
    pub static graph_111: Value<u16> =
        Rc::new(RefCell::new((((1 << 10) | (1 << 11)) | (1 << 2)) as u16));
);
thread_local!(
    pub static cntrl_112: Value<u16> = Rc::new(RefCell::new((1 << 1) as u16));
);
thread_local!(
    pub static punct_113: Value<u16> = Rc::new(RefCell::new((1 << 2) as u16));
);
thread_local!(
    pub static alnum_114: Value<u16> = Rc::new(RefCell::new(((1 << 10) | (1 << 11)) as u16));
);
thread_local!(
    pub static blank_115: Value<u16> = Rc::new(RefCell::new(1_u16));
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
    pub static table_size_116: Value<usize> = Rc::new(RefCell::new(256_usize));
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
        return (end).clone();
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
        return (begin).clone();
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
        return (begin).clone();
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
        let _ = table_117.with(|_| ());
        return array_field_ptr!(table_117.with(|v| v.as_pointer()), masks);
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
        return (end).clone();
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
        return (end).clone();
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
        return (end).clone();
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
        return (end).clone();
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
    pub static id_32: Value<std_locale_id> = Rc::new(RefCell::new({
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
            temporary!(__tmp_57: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            std_ctype_byname_char_::constructor_2(
                this.clone(),
                LvalueRef::bind(temporary!(
                    __tmp_57 = Rc::new(RefCell::new({
                        let mut __bytes = (name).to_c_bytes();
                        __bytes.push(0);
                        __bytes
                    }))
                )),
                references,
            )
        };
    }
    pub fn constructor_2(this: Ptr<Self>, name: LvalueRef<Const<Vec<i8>>>, mut references: usize) {
        let name = name.const_cast();
        std_ctype_char_::constructor_1(
            field_ptr!(this, __base),
            Ptr::<u16>::null(),
            false,
            references,
        );
        field!(field!(field!(this, __base), __base), __vptr)
            .write(VPtr::new(&std_ctype_byname_char_::__VTABLE_0));
        field!(field!(this, __base), __vptr).write(VPtr::new(&std_ctype_byname_char_::__VTABLE_1));
        field!(this, name_).write((*name.upgrade().deref()).clone());
        field!(this, is_classic_)
            .write({ __cpp2rust_is_classic_25(LvalueRef::bind((name).clone())) });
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
            let mut __tmp_58 = { (c as u8) as i32 };
            if (0..=255).contains(&(__tmp_58)) {
                ((__tmp_58) as u8).to_ascii_uppercase() as i32
            } else {
                __tmp_58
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
pub fn __cpp2rust_widen_118(__return: Ptr<Vec<i8>>, mut text: Ptr<i8>) {
    let result: Value<Vec<i8>> = Rc::new(RefCell::new(vec![0]));
    let _dtor_result = DestroyGuard::new(&result);
    'loop_: while ((text.read()) as i32) != (('\0' as i8) as i32) {
        'for_body: {
            {
                let mut __tmp_59 = { (text.read()) as i8 };
                result.with_mut(|__b0| {
                    (*__b0).pop();
                    (*__b0).push(__tmp_59);
                    (*__b0).push(0)
                })
            };
        }
        text.prefix_inc();
    }
    __return.write((*result.borrow_mut()).take_chars());
    return;
}
pub fn __cpp2rust_from_locale_119(mut text: Ptr<i8>, result: LvalueRef<Vec<i8>>) {
    let result = result.as_pointer();
    {
        let __s = (text).to_c_bytes();
        result.with_mut(|__v: &mut Vec<i8>| __v.replace_chars(0, usize::MAX, &__s));
    };
}
pub fn __cpp2rust_character_120(mut text: Ptr<i8>, mut other: i8) -> i8 {
    let chars: Value<Vec<i8>> = Rc::new(RefCell::new(vec![0]));
    let _dtor_chars = DestroyGuard::new(&chars);
    {
        __cpp2rust_from_locale_119((text).clone(), LvalueRef::bind(chars.as_pointer()))
    };
    return if ((*chars.borrow()).len() - 1) == 1_usize {
        { (*chars.borrow())[0_usize] }
    } else {
        other as i8
    };
}
pub fn __cpp2rust_grouping_121(__return: Ptr<Vec<i8>>, mut grouping: Ptr<i8>) {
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
    pub static id_34: Value<std_locale_id> = Rc::new(RefCell::new({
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
        field!(field!(this, __base), __vptr).write(VPtr::new(&std_numpunct_char_::__VTABLE_0));
        field!(this, __vptr).write(VPtr::new(&std_numpunct_char_::__VTABLE_1));
        field!(this, point_).write('.' as i8);
        field!(this, separator_).write(',' as i8);
        field!(this, grouping_).write(vec![0]);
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
            __cpp2rust_widen_118(__return.clone(), Ptr::<i8>::from_string_literal(b"true"))
        };
        return;
    }
    fn do_falsename(this: LvalueRef<Const<Self>>, __return: Ptr<Vec<i8>>) {
        let this = this.const_cast();
        {
            __cpp2rust_widen_118(__return.clone(), Ptr::<i8>::from_string_literal(b"false"))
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
        field!(field!(field!(this, __base), __base), __vptr)
            .write(VPtr::new(&std_numpunct_byname_char_::__VTABLE_0));
        field!(field!(this, __base), __vptr)
            .write(VPtr::new(&std_numpunct_byname_char_::__VTABLE_1));
        if !({ __cpp2rust_is_classic_25(LvalueRef::bind((name).clone())) }) {
            object!(
                characters,
                std___cpp2rust_c_locale::constructor_1(0, LvalueRef::bind((name).clone()))
            );
            object!(
                guard,
                std___cpp2rust_c_locale::constructor_1(1, LvalueRef::bind((name).clone()))
            );
            let __rhs = {
                __cpp2rust_character_120(libcc2rs::c_nl_langinfo((65536_u32) as i32), '.' as i8)
            };
            field!(field!(this, __base), point_).write(__rhs);
            let mut separator: Ptr<i8> = libcc2rs::c_nl_langinfo((65537_u32) as i32);
            if ((separator.read()) as i32) != (('\0' as i8) as i32) {
                let __rhs = { __cpp2rust_character_120((separator).clone(), ',' as i8) };
                field!(field!(this, __base), separator_).write(__rhs);
                {
                    temporary!(__tmp_60: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                    {
                        field!(field!(this, __base), grouping_).write(
                            (temporary!(__tmp_60, {
                                __cpp2rust_grouping_121(
                                    __tmp_60.as_pointer(),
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
pub fn __cpp2rust_group_122(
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
                    let mut __tmp_61 = { index!(digits, (i).wrapping_sub(1_usize)).read() };
                    reversed.with_mut(|__b0| {
                        (*__b0).pop();
                        (*__b0).push(__tmp_61);
                        (*__b0).push(0)
                    })
                };
                count.prefix_inc();
            }
            i.prefix_dec();
        }
    }
    {
        temporary!(__tmp_62: Value<CxxAllocator<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(__tmp_62 = Rc::new(RefCell::new(CxxAllocator::zero_init())));
            basic_string_construct_123(
                __return.clone(),
                { basic_string_rbegin_124(LvalueRef::bind(reversed.as_pointer())) },
                { basic_string_rend_125(LvalueRef::bind(reversed.as_pointer())) },
                LvalueRef::bind(__tmp_62.as_pointer()),
            )
        }
    };
    return;
}
pub fn __cpp2rust_put_126(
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
        operator_bitand_46(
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
    pub static id_36: Value<std_locale_id> = Rc::new(RefCell::new({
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
        field!(field!(this, __base), __vptr).write(VPtr::new(
            &std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___::__VTABLE_0,
        ));
        field!(this, __vptr).write(VPtr::new(
            &std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___::__VTABLE_1,
        ));
    }
    pub fn put_2(
        this: LvalueRef<Const<Self>>,
        mut out: std_ostreambuf_iterator_char__std_char_traits_char__,
        stream: LvalueRef<std_ios_base>,
        mut fill: i8,
        mut value: bool,
    ) -> std_ostreambuf_iterator_char__std_char_traits_char__ {
        let this = this.const_cast();
        let stream = stream.as_pointer();
        return {
            std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___::do_put_11_virtual ( LvalueRef::bind(this.clone()) , out , LvalueRef ::bind ( (stream ).clone() ) , fill , value , )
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
            operator_bitand_46(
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
            use_facet_38(LvalueRef::bind(
                ({ std_ios_base::_M_getloc(LvalueRef::bind((stream).clone())) }).const_cast(),
            ))
        })
        .const_cast();
        return {
            temporary!(__tmp_63: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                temporary!(
                    __tmp_63,
                    if value {
                        {
                            std_numpunct_char_::truename(
                                LvalueRef::bind((names).clone()),
                                __tmp_63.as_pointer(),
                            )
                        };
                    } else {
                        {
                            std_numpunct_char_::falsename(
                                LvalueRef::bind((names).clone()),
                                __tmp_63.as_pointer(),
                            )
                        };
                    }
                );
                __cpp2rust_put_126(
                    out,
                    LvalueRef::bind((stream).clone()),
                    fill,
                    LvalueRef::bind(__tmp_63.as_pointer()),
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
                operator_bitor_47(
                    {
                        operator_bitor_47(
                            {
                                operator_bitand_46(flags, {
                                    operator_bitnot_48({
                                        operator_bitor_47(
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
            operator_bitand_46(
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
            operator_bitand_46(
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
                    let mut __tmp_64 = {
                        { std_ctype_char_::widen_10(LvalueRef::bind((kinds).clone()), text.read()) }
                    };
                    result.with_mut(|__b0| {
                        (*__b0).pop();
                        (*__b0).push(__tmp_64);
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
            operator_bitand_46(
                { std_ios_base::flags_4(LvalueRef::bind((stream).clone())) },
                74 as std__Ios_Fmtflags,
            )
        };
        let kinds: Ptr<std_ctype_char_> = ({
            use_facet_37(LvalueRef::bind(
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
                temporary!(__tmp_65: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                {
                    (*prefix.borrow_mut()) = (temporary!(__tmp_65,   { std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___::__widen ( __tmp_65.as_pointer() , LvalueRef ::bind ( (kinds ).clone() ) , if upper { Ptr::<i8 >::from_string_literal(b"0X" ) } else { Ptr::<i8 >::from_string_literal(b"0x" ) } , ) }   ) ).with_mut(|__v: &mut Vec<i8>| __v.take_chars()) ;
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
                let mut __tmp_66 = {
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
                    (*__b0).push(__tmp_66);
                    (*__b0).push(0)
                })
            };
            value = { (value).wrapping_div(radix as u64) };
        }
        object!(digits, Vec<i8>, |digits| {
            temporary!(__tmp_67: Value<CxxAllocator<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                temporary!(__tmp_67 = Rc::new(RefCell::new(CxxAllocator::zero_init())));
                basic_string_construct_123(
                    digits.clone(),
                    { basic_string_rbegin_124(LvalueRef::bind(reversed.as_pointer())) },
                    { basic_string_rend_125(LvalueRef::bind(reversed.as_pointer())) },
                    LvalueRef::bind(__tmp_67.as_pointer()),
                )
            }
        });
        let marks: Ptr<std_numpunct_char_> = ({
            use_facet_38(LvalueRef::bind(
                ({ std_ios_base::_M_getloc(LvalueRef::bind((stream).clone())) }).const_cast(),
            ))
        })
        .const_cast();
        {
            temporary!(__tmp_69: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_68: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                (*digits.borrow_mut()) = (temporary!(__tmp_68, {
                    let _separator: i8 =
                        { std_numpunct_char_::thousands_sep(LvalueRef::bind((marks).clone())) };
                    temporary!(__tmp_69, {
                        std_numpunct_char_::grouping(
                            LvalueRef::bind((marks).clone()),
                            __tmp_69.as_pointer(),
                        )
                    });
                    __cpp2rust_group_122(
                        __tmp_68.as_pointer(),
                        LvalueRef::bind(digits.as_pointer()),
                        _separator,
                        LvalueRef::bind(__tmp_69.as_pointer()),
                    )
                }))
                .with_mut(|__v: &mut Vec<i8>| __v.take_chars());
            }
        };
        if (has_base) && (radix == 8_u32) {
            {
                temporary!(__tmp_71: Value<RandomAccessIterator<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                temporary!(__tmp_70: Value<RandomAccessIterator<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                {
                    let __v: Value<RandomAccessIterator<i8>> =
                        Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                    {
                        temporary!(
                            __tmp_70,
                            Constructor::construct(
                                __tmp_70.as_pointer(),
                                ((temporary!(
                                    __tmp_71 = Rc::new(RefCell::new(RandomAccessIterator::Vec(
                                        digits.decay()
                                    )))
                                ))
                                .bind_lvalue_const(),)
                            )
                        );
                        basic_string_insert_127(
                            __v.as_pointer(),
                            LvalueRef::bind(digits.as_pointer()),
                            ParameterObject::bind(__tmp_70.as_pointer()),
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
            temporary!(__tmp_72: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                temporary!(
                    __tmp_72 = Rc::new(RefCell::new({
                        let mut __s = { (*prefix.borrow()).clone() };
                        __s.append_chars((*digits.borrow()).chars());
                        __s
                    }))
                );
                __cpp2rust_put_126(
                    out,
                    LvalueRef::bind((stream).clone()),
                    fill,
                    LvalueRef::bind(__tmp_72.as_pointer()),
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
            operator_bitand_46(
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
            let mut __tmp_73 = {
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
            (*format.borrow_mut()).append_chars(&[__tmp_73]);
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
        object!(mut text, CxxVector<i8>, |text| CxxVector::construct(
            text,
            ((size as usize).wrapping_add(1_usize),)
        ));
        if is_hex {
            {
                let mut __tmp_74 = { (text).data() };
                let mut __tmp_75 = { (text).size() };
                let __b = (format.decay()).with_c_bytes(|__fmt| {
                    libcc2rs::format_c(__fmt, &Box::<[VaArg]>::from([(value).into()]))
                });
                if (__tmp_75) > 0 {
                    let __n = ::std::cmp::min(__b.len(), (__tmp_75) - 1);
                    (__tmp_74).write_c_bytes(&__b[..__n]);
                    elem!(__tmp_74, __n).write(0);
                }
                __b.len() as i32
            };
        } else {
            {
                let mut __tmp_76 = { (text).data() };
                let mut __tmp_77 = { (text).size() };
                let __b = (format.decay()).with_c_bytes(|__fmt| {
                    libcc2rs::format_c(
                        __fmt,
                        &Box::<[VaArg]>::from([(precision).into(), (value).into()]),
                    )
                });
                if (__tmp_77) > 0 {
                    let __n = ::std::cmp::min(__b.len(), (__tmp_77) - 1);
                    (__tmp_76).write_c_bytes(&__b[..__n]);
                    elem!(__tmp_76, __n).write(0);
                }
                __b.len() as i32
            };
        }
        let kinds: Ptr<std_ctype_char_> = ({
            use_facet_37(LvalueRef::bind(
                ({ std_ios_base::_M_getloc(LvalueRef::bind((stream).clone())) }).const_cast(),
            ))
        })
        .const_cast();
        let mut next: usize = 0_usize;
        let mut end: usize = size as usize;
        let result: Value<Vec<i8>> = Rc::new(RefCell::new(vec![0]));
        let _dtor_result = DestroyGuard::new(&result);
        if ((((text).element(0_usize).read()) as i32) == (('-' as i8) as i32))
            || ((((text).element(0_usize).read()) as i32) == (('+' as i8) as i32))
        {
            {
                let mut __tmp_78 = {
                    {
                        std_ctype_char_::widen_10(
                            LvalueRef::bind((kinds).clone()),
                            (text).element(next).read(),
                        )
                    }
                };
                result.with_mut(|__b0| {
                    (*__b0).pop();
                    (*__b0).push(__tmp_78);
                    (*__b0).push(0)
                })
            };
            next.prefix_inc();
        }
        if (is_hex)
            && ((end).wrapping_sub(next) > 2_usize)
            && ((((text).element(next).read()) as i32) == (('0' as i8) as i32))
            && (((((text).element((next).wrapping_add(1_usize)).read()) as i32)
                == (('x' as i8) as i32))
                || ((((text).element((next).wrapping_add(1_usize)).read()) as i32)
                    == (('X' as i8) as i32)))
        {
            {
                let mut __tmp_79 = {
                    {
                        std_ctype_char_::widen_10(
                            LvalueRef::bind((kinds).clone()),
                            (text).element(next).read(),
                        )
                    }
                };
                result.with_mut(|__b0| {
                    (*__b0).pop();
                    (*__b0).push(__tmp_79);
                    (*__b0).push(0)
                })
            };
            {
                let mut __tmp_80 = {
                    {
                        std_ctype_char_::widen_10(
                            LvalueRef::bind((kinds).clone()),
                            (text).element((next).wrapping_add(1_usize)).read(),
                        )
                    }
                };
                result.with_mut(|__b0| {
                    (*__b0).pop();
                    (*__b0).push(__tmp_80);
                    (*__b0).push(0)
                })
            };
            next = { (next).wrapping_add(2_usize) };
        }
        let mut prefix: usize = (*result.borrow()).len() - 1;
        let marks: Ptr<std_numpunct_char_> = ({
            use_facet_38(LvalueRef::bind(
                ({ std_ios_base::_M_getloc(LvalueRef::bind((stream).clone())) }).const_cast(),
            ))
        })
        .const_cast();
        let digits: Value<Vec<i8>> = Rc::new(RefCell::new(vec![0]));
        let _dtor_digits = DestroyGuard::new(&digits);
        'loop_: while (next < end)
            && ((((text).element(next).read()) as i32) >= (('0' as i8) as i32))
            && ((((text).element(next).read()) as i32) <= (('9' as i8) as i32))
        {
            {
                let mut __tmp_81 = {
                    {
                        std_ctype_char_::widen_10(
                            LvalueRef::bind((kinds).clone()),
                            (text).element(next).read(),
                        )
                    }
                };
                digits.with_mut(|__b0| {
                    (*__b0).pop();
                    (*__b0).push(__tmp_81);
                    (*__b0).push(0)
                })
            };
            next.prefix_inc();
        }
        {
            temporary!(__tmp_83: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                let mut __tmp_82 = {
                    if is_hex {
                        (*digits.borrow()).clone()
                    } else {
                        {
                            let __v: Value<Vec<i8>> =
                                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                            {
                                let _separator: i8 = {
                                    std_numpunct_char_::thousands_sep(LvalueRef::bind(
                                        (marks).clone(),
                                    ))
                                };
                                temporary!(__tmp_83, {
                                    std_numpunct_char_::grouping(
                                        LvalueRef::bind((marks).clone()),
                                        __tmp_83.as_pointer(),
                                    )
                                });
                                __cpp2rust_group_122(
                                    __v.as_pointer(),
                                    LvalueRef::bind(digits.as_pointer()),
                                    _separator,
                                    LvalueRef::bind(__tmp_83.as_pointer()),
                                )
                            };
                            Rc::try_unwrap(__v).ok().unwrap().into_inner()
                        }
                    }
                };
                (*result.borrow_mut()).append_chars((__tmp_82).chars());
            }
        };
        if (next < end)
            && (!((*digits.borrow()).len() <= 1))
            && ((((text).element(next).read()) as i32) != (('e' as i8) as i32))
            && ((((text).element(next).read()) as i32) != (('E' as i8) as i32))
            && ((((text).element(next).read()) as i32) != (('p' as i8) as i32))
            && ((((text).element(next).read()) as i32) != (('P' as i8) as i32))
        {
            {
                let mut __tmp_84 =
                    { { std_numpunct_char_::decimal_point(LvalueRef::bind((marks).clone())) } };
                result.with_mut(|__b0| {
                    (*__b0).pop();
                    (*__b0).push(__tmp_84);
                    (*__b0).push(0)
                })
            };
            next.prefix_inc();
        }
        'loop_: while next < end {
            'for_body: {
                {
                    let mut __tmp_85 = {
                        {
                            std_ctype_char_::widen_10(
                                LvalueRef::bind((kinds).clone()),
                                (text).element(next).read(),
                            )
                        }
                    };
                    result.with_mut(|__b0| {
                        (*__b0).pop();
                        (*__b0).push(__tmp_85);
                        (*__b0).push(0)
                    })
                };
            }
            next.prefix_inc();
        }
        return {
            __cpp2rust_put_126(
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
            operator_bitand_46(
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
            let mut __tmp_86 = {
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
            (*format.borrow_mut()).append_chars(&[__tmp_86]);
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
        object!(mut text, CxxVector<i8>, |text| CxxVector::construct(
            text,
            ((size as usize).wrapping_add(1_usize),)
        ));
        if is_hex {
            {
                let mut __tmp_87 = { (text).data() };
                let mut __tmp_88 = { (text).size() };
                let __b = (format.decay()).with_c_bytes(|__fmt| {
                    libcc2rs::format_c(__fmt, &Box::<[VaArg]>::from([(value).into()]))
                });
                if (__tmp_88) > 0 {
                    let __n = ::std::cmp::min(__b.len(), (__tmp_88) - 1);
                    (__tmp_87).write_c_bytes(&__b[..__n]);
                    elem!(__tmp_87, __n).write(0);
                }
                __b.len() as i32
            };
        } else {
            {
                let mut __tmp_89 = { (text).data() };
                let mut __tmp_90 = { (text).size() };
                let __b = (format.decay()).with_c_bytes(|__fmt| {
                    libcc2rs::format_c(
                        __fmt,
                        &Box::<[VaArg]>::from([(precision).into(), (value).into()]),
                    )
                });
                if (__tmp_90) > 0 {
                    let __n = ::std::cmp::min(__b.len(), (__tmp_90) - 1);
                    (__tmp_89).write_c_bytes(&__b[..__n]);
                    elem!(__tmp_89, __n).write(0);
                }
                __b.len() as i32
            };
        }
        let kinds: Ptr<std_ctype_char_> = ({
            use_facet_37(LvalueRef::bind(
                ({ std_ios_base::_M_getloc(LvalueRef::bind((stream).clone())) }).const_cast(),
            ))
        })
        .const_cast();
        let mut next: usize = 0_usize;
        let mut end: usize = size as usize;
        let result: Value<Vec<i8>> = Rc::new(RefCell::new(vec![0]));
        let _dtor_result = DestroyGuard::new(&result);
        if ((((text).element(0_usize).read()) as i32) == (('-' as i8) as i32))
            || ((((text).element(0_usize).read()) as i32) == (('+' as i8) as i32))
        {
            {
                let mut __tmp_91 = {
                    {
                        std_ctype_char_::widen_10(
                            LvalueRef::bind((kinds).clone()),
                            (text).element(next).read(),
                        )
                    }
                };
                result.with_mut(|__b0| {
                    (*__b0).pop();
                    (*__b0).push(__tmp_91);
                    (*__b0).push(0)
                })
            };
            next.prefix_inc();
        }
        if (is_hex)
            && ((end).wrapping_sub(next) > 2_usize)
            && ((((text).element(next).read()) as i32) == (('0' as i8) as i32))
            && (((((text).element((next).wrapping_add(1_usize)).read()) as i32)
                == (('x' as i8) as i32))
                || ((((text).element((next).wrapping_add(1_usize)).read()) as i32)
                    == (('X' as i8) as i32)))
        {
            {
                let mut __tmp_92 = {
                    {
                        std_ctype_char_::widen_10(
                            LvalueRef::bind((kinds).clone()),
                            (text).element(next).read(),
                        )
                    }
                };
                result.with_mut(|__b0| {
                    (*__b0).pop();
                    (*__b0).push(__tmp_92);
                    (*__b0).push(0)
                })
            };
            {
                let mut __tmp_93 = {
                    {
                        std_ctype_char_::widen_10(
                            LvalueRef::bind((kinds).clone()),
                            (text).element((next).wrapping_add(1_usize)).read(),
                        )
                    }
                };
                result.with_mut(|__b0| {
                    (*__b0).pop();
                    (*__b0).push(__tmp_93);
                    (*__b0).push(0)
                })
            };
            next = { (next).wrapping_add(2_usize) };
        }
        let mut prefix: usize = (*result.borrow()).len() - 1;
        let marks: Ptr<std_numpunct_char_> = ({
            use_facet_38(LvalueRef::bind(
                ({ std_ios_base::_M_getloc(LvalueRef::bind((stream).clone())) }).const_cast(),
            ))
        })
        .const_cast();
        let digits: Value<Vec<i8>> = Rc::new(RefCell::new(vec![0]));
        let _dtor_digits = DestroyGuard::new(&digits);
        'loop_: while (next < end)
            && ((((text).element(next).read()) as i32) >= (('0' as i8) as i32))
            && ((((text).element(next).read()) as i32) <= (('9' as i8) as i32))
        {
            {
                let mut __tmp_94 = {
                    {
                        std_ctype_char_::widen_10(
                            LvalueRef::bind((kinds).clone()),
                            (text).element(next).read(),
                        )
                    }
                };
                digits.with_mut(|__b0| {
                    (*__b0).pop();
                    (*__b0).push(__tmp_94);
                    (*__b0).push(0)
                })
            };
            next.prefix_inc();
        }
        {
            temporary!(__tmp_96: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                let mut __tmp_95 = {
                    if is_hex {
                        (*digits.borrow()).clone()
                    } else {
                        {
                            let __v: Value<Vec<i8>> =
                                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                            {
                                let _separator: i8 = {
                                    std_numpunct_char_::thousands_sep(LvalueRef::bind(
                                        (marks).clone(),
                                    ))
                                };
                                temporary!(__tmp_96, {
                                    std_numpunct_char_::grouping(
                                        LvalueRef::bind((marks).clone()),
                                        __tmp_96.as_pointer(),
                                    )
                                });
                                __cpp2rust_group_122(
                                    __v.as_pointer(),
                                    LvalueRef::bind(digits.as_pointer()),
                                    _separator,
                                    LvalueRef::bind(__tmp_96.as_pointer()),
                                )
                            };
                            Rc::try_unwrap(__v).ok().unwrap().into_inner()
                        }
                    }
                };
                (*result.borrow_mut()).append_chars((__tmp_95).chars());
            }
        };
        if (next < end)
            && (!((*digits.borrow()).len() <= 1))
            && ((((text).element(next).read()) as i32) != (('e' as i8) as i32))
            && ((((text).element(next).read()) as i32) != (('E' as i8) as i32))
            && ((((text).element(next).read()) as i32) != (('p' as i8) as i32))
            && ((((text).element(next).read()) as i32) != (('P' as i8) as i32))
        {
            {
                let mut __tmp_97 =
                    { { std_numpunct_char_::decimal_point(LvalueRef::bind((marks).clone())) } };
                result.with_mut(|__b0| {
                    (*__b0).pop();
                    (*__b0).push(__tmp_97);
                    (*__b0).push(0)
                })
            };
            next.prefix_inc();
        }
        'loop_: while next < end {
            'for_body: {
                {
                    let mut __tmp_98 = {
                        {
                            std_ctype_char_::widen_10(
                                LvalueRef::bind((kinds).clone()),
                                (text).element(next).read(),
                            )
                        }
                    };
                    result.with_mut(|__b0| {
                        (*__b0).pop();
                        (*__b0).push(__tmp_98);
                        (*__b0).push(0)
                    })
                };
            }
            next.prefix_inc();
        }
        return {
            __cpp2rust_put_126(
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
    static table_117: Value<std___cpp2rust_ctype_table> = Rc::new(RefCell::new({
        let __v: Value<std___cpp2rust_ctype_table> =
            Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        std___cpp2rust_ctype_table::constructor_1(__v.as_pointer());
        Rc::try_unwrap(__v).ok().unwrap().into_inner()
    }));
);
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
    pub fn clear(this: LvalueRef<Self>, mut state: std__Ios_Iostate) {
        let this = this.as_pointer();
        let __rhs = if !((field!(this, buffer_).cloned()).is_null()) {
            state
        } else {
            { operator_bitor_54(state, 1 as std__Ios_Iostate) }
        };
        field!(field!(this, __base), state_).write(__rhs);
        if (({
            operator_bitand_53(
                field!(field!(this, __base), exceptions_).read(),
                field!(field!(this, __base), state_).read(),
            )
        }) as i32)
            != ((0 as std__Ios_Iostate) as i32)
        {
            {
                temporary!(__tmp_99: Value<std_error_code > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                ::libcc2rs::throw(
                    {
                        let __p =
                            Ptr::alloc(<std_ios_base_failure as ZeroInitialization>::zero_init());
                        std_ios_base_failure::constructor_2(
                            __p.clone(),
                            Ptr::<i8>::from_string_literal(b"basic_ios::clear"),
                            LvalueRef::bind(temporary!(
                                __tmp_99 = Rc::new(RefCell::new({
                                    make_error_code_41(std_io_errc_stream)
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
                operator_bitor_54(field!(field!(this, __base), state_).read(), state)
            })
        };
    }
    pub fn good(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.const_cast();
        return (field!(field!(this, __base), state_).read() as i32)
            == ((0 as std__Ios_Iostate) as i32);
    }
    pub fn bad(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.const_cast();
        return (({
            operator_bitand_53(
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
        return (old).clone();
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
    pub fn widen(this: LvalueRef<Const<Self>>, mut c: i8) -> i8 {
        let this = this.const_cast();
        return {
            std_ctype_char_::widen_10(
                LvalueRef::bind(
                    ({
                        use_facet_37(LvalueRef::bind(field_ptr!(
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
        operator_bitor_assign_55(
            LvalueRef::bind(field_ptr!(field_ptr!(this, __base), state_)),
            1 as std__Ios_Iostate,
        );
        if (({
            operator_bitand_53(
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
        operator_bitor_assign_55(
            LvalueRef::bind(field_ptr!(field_ptr!(this, __base), state_)),
            state,
        );
    }
    fn constructor_2(this: Ptr<Self>) {
        std_ios_base::constructor_2(field_ptr!(this, __base));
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
        let __rhs = { operator_bitor_47(4096 as std__Ios_Fmtflags, 2 as std__Ios_Fmtflags) };
        field!(field!(this, __base), flags_).write(__rhs);
        field!(field!(this, __base), precision_).write(6_isize);
        field!(field!(this, __base), width_).write(0_isize);
        field!(field!(this, __base), exceptions_).write(0 as std__Ios_Iostate);
        field!(this, tie_).write(Ptr::<std_basic_ostream_char__std_char_traits_char__>::null());
        field!(this, has_fill_).write(false);
        field!(this, buffer_).write((buffer).clone());
        field!(field!(this, __base), state_).write(if !((buffer).is_null()) {
            goodbit_79.with(|rc| *rc.borrow())
        } else {
            badbit_76.with(|rc| *rc.borrow())
        });
    }
    fn swap(this: LvalueRef<Self>, other: LvalueRef<std_basic_ios_char__std_char_traits_char__>) {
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
#[byte_size(88)]
pub struct std_basic_ios_wchar_t__std_char_traits_wchar_t__ {
    #[offset(0)]
    #[byte_size(64)]
    pub __base: std_ios_base,
    #[offset(64)]
    #[byte_size(8)]
    buffer_: Ptr<std_basic_streambuf_wchar_t__std_char_traits_wchar_t__>,
    #[offset(72)]
    #[byte_size(8)]
    tie_: Ptr<std_basic_ostream_wchar_t__std_char_traits_wchar_t__>,
    #[offset(80)]
    fill_: i32,
    #[offset(84)]
    has_fill_: bool,
}
impl std_basic_ios_wchar_t__std_char_traits_wchar_t__ {
    const __VTABLE_0: std_ios_base_VTable = std_ios_base_VTable {
        __type: TypeInfo::of::<std_basic_ios_wchar_t__std_char_traits_wchar_t__>(
            c"St9basic_iosIwSt11char_traitsIwEE",
        ),
        __cast: |__this, __type| {
            let __p = (__this).derived_ptr::<std_basic_ios_wchar_t__std_char_traits_wchar_t__>(
                offset_of_field!(std_basic_ios_wchar_t__std_char_traits_wchar_t__, __base),
            );
            if __type == ::std::any::TypeId::of::<()>() {
                return Some(Box::new(__p.to_any().clone()));
            }
            if __type
                == ::std::any::TypeId::of::<std_basic_ios_wchar_t__std_char_traits_wchar_t__>()
            {
                return Some(Box::new(__p.clone()));
            }
            None
        },
        __delete: |__this| {
            let __p = (__this).derived_ptr::<std_basic_ios_wchar_t__std_char_traits_wchar_t__>(
                offset_of_field!(std_basic_ios_wchar_t__std_char_traits_wchar_t__, __base),
            );
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
            __p.delete();
        },
        __destroy: |__this| {
            let __p = (__this).derived_ptr::<std_basic_ios_wchar_t__std_char_traits_wchar_t__>(
                offset_of_field!(std_basic_ios_wchar_t__std_char_traits_wchar_t__, __base),
            );
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
    };
}
impl std_basic_ios_wchar_t__std_char_traits_wchar_t__ {
    fn delete_virtual(__p: Ptr<std_basic_ios_wchar_t__std_char_traits_wchar_t__>) {
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl std_basic_ios_wchar_t__std_char_traits_wchar_t__ {
    fn destroy_virtual(this: LvalueRef<std_basic_ios_wchar_t__std_char_traits_wchar_t__>) {
        let __p = this.as_pointer();
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl std_basic_ios_wchar_t__std_char_traits_wchar_t__ {
    pub fn tie_15(
        this: LvalueRef<Self>,
        mut stream: Ptr<std_basic_ostream_wchar_t__std_char_traits_wchar_t__>,
    ) -> Ptr<std_basic_ostream_wchar_t__std_char_traits_wchar_t__> {
        let this = this.as_pointer();
        let mut old: Ptr<std_basic_ostream_wchar_t__std_char_traits_wchar_t__> =
            field!(this, tie_).cloned();
        field!(this, tie_).write((stream).clone());
        return (old).clone();
    }
    fn constructor_2(this: Ptr<Self>) {
        std_ios_base::constructor_2(field_ptr!(this, __base));
        field!(field!(this, __base), __vptr).write(VPtr::new(
            &std_basic_ios_wchar_t__std_char_traits_wchar_t__::__VTABLE_0,
        ));
        field!(this, buffer_)
            .write(Ptr::<std_basic_streambuf_wchar_t__std_char_traits_wchar_t__>::null());
        field!(this, tie_)
            .write(Ptr::<std_basic_ostream_wchar_t__std_char_traits_wchar_t__>::null());
        field!(this, fill_).write(0_i32);
        field!(this, has_fill_).write(false);
    }
    fn init(
        this: LvalueRef<Self>,
        mut buffer: Ptr<std_basic_streambuf_wchar_t__std_char_traits_wchar_t__>,
    ) {
        let this = this.as_pointer();
        let __rhs = { operator_bitor_47(4096 as std__Ios_Fmtflags, 2 as std__Ios_Fmtflags) };
        field!(field!(this, __base), flags_).write(__rhs);
        field!(field!(this, __base), precision_).write(6_isize);
        field!(field!(this, __base), width_).write(0_isize);
        field!(field!(this, __base), exceptions_).write(0 as std__Ios_Iostate);
        field!(this, tie_)
            .write(Ptr::<std_basic_ostream_wchar_t__std_char_traits_wchar_t__>::null());
        field!(this, has_fill_).write(false);
        field!(this, buffer_).write((buffer).clone());
        field!(field!(this, __base), state_).write(if !((buffer).is_null()) {
            goodbit_79.with(|rc| *rc.borrow())
        } else {
            badbit_76.with(|rc| *rc.borrow())
        });
    }
    fn swap(
        this: LvalueRef<Self>,
        other: LvalueRef<std_basic_ios_wchar_t__std_char_traits_wchar_t__>,
    ) {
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
impl Destructible for std_basic_ios_wchar_t__std_char_traits_wchar_t__ {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        field!(field!(this, __base), __vptr).write(VPtr::new(
            &std_basic_ios_wchar_t__std_char_traits_wchar_t__::__VTABLE_0,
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
        let this = this.as_pointer();
        if ((({
            operator_bitand_46(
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
#[byte_size(128)]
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
    pub fn operator_shl_6(
        this: LvalueRef<Self>,
        mut value: bool,
    ) -> LvalueRef<std_basic_ostream_char__std_char_traits_char__> {
        let this = this.as_pointer();
        return LvalueRef::bind(
            ({
                std_basic_ostream_char__std_char_traits_char__::__insert_38__Bool(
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
                std_basic_ostream_char__std_char_traits_char__::__insert_38_unsigned_long(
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
                    operator_bitand_46(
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
                    temporary!(__tmp_100: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                    temporary!(__tmp_101: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                    {
                        temporary!(
                            __tmp_100 = Rc::new(RefCell::new({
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
                            __tmp_101 = Rc::new(RefCell::new(({ char_traits_eof_94() }) as i32))
                        );
                        char_traits_eq_int_type_95(
                            LvalueRef::bind(__tmp_100.as_pointer()),
                            LvalueRef::bind(__tmp_101.as_pointer()),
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
    fn __insert_38_unsigned_long(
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
                    temporary!(__tmp_102: Value<std_ostreambuf_iterator_char__std_char_traits_char__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                    {
                        std_ostreambuf_iterator_char__std_char_traits_char__::failed(
                            LvalueRef::bind(temporary!(
                                __tmp_102 = Rc::new(RefCell::new({
                                    std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___::put_5 ( LvalueRef::bind((  { use_facet_39 ( LvalueRef ::bind ( (  { std_ios_base::_M_getloc ( LvalueRef::bind(field_ptr!(field!(this , __vbase_ptr).cloned() , __base) ) , ) }   ).const_cast() ) , ) }   ).const_cast() ) , { ( *out.borrow()  ).clone()  } , LvalueRef ::bind ( field_ptr!(field!(this , __vbase_ptr).cloned() , __base) ) ,   { std_basic_ios_char__std_char_traits_char__::fill_19 ( LvalueRef::bind(field!(this , __vbase_ptr).cloned() ) , ) }   , value , )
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
    fn __insert_38__Bool(
        this: LvalueRef<Self>,
        mut value: bool,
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
                    temporary!(__tmp_103: Value<std_ostreambuf_iterator_char__std_char_traits_char__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                    {
                        std_ostreambuf_iterator_char__std_char_traits_char__::failed(
                            LvalueRef::bind(temporary!(
                                __tmp_103 = Rc::new(RefCell::new({
                                    std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___::put_2 ( LvalueRef::bind((  { use_facet_39 ( LvalueRef ::bind ( (  { std_ios_base::_M_getloc ( LvalueRef::bind(field_ptr!(field!(this , __vbase_ptr).cloned() , __base) ) , ) }   ).const_cast() ) , ) }   ).const_cast() ) , { ( *out.borrow()  ).clone()  } , LvalueRef ::bind ( field_ptr!(field!(this , __vbase_ptr).cloned() , __base) ) ,   { std_basic_ios_char__std_char_traits_char__::fill_19 ( LvalueRef::bind(field!(this , __vbase_ptr).cloned() ) , ) }   , value , )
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
#[derive(TypeTraits, CppRecord)]
#[byte_size(128)]
pub struct std_basic_ostream_wchar_t__std_char_traits_wchar_t__ {
    #[offset(0)]
    #[byte_size(8)]
    pub __vbase_ptr: Ptr<std_basic_ios_wchar_t__std_char_traits_wchar_t__>,
    #[offset(8)]
    #[byte_size(88)]
    pub __vbase: VirtualBase<std_basic_ios_wchar_t__std_char_traits_wchar_t__>,
}
impl std_basic_ostream_wchar_t__std_char_traits_wchar_t__ {
    const __VTABLE_0: std_ios_base_VTable = std_ios_base_VTable {
        __type: TypeInfo::of::<std_basic_ostream_wchar_t__std_char_traits_wchar_t__>(
            c"St13basic_ostreamIwSt11char_traitsIwEE",
        ),
        __cast: |__this, __type| {
            let __p = VirtualBase::<std_basic_ios_wchar_t__std_char_traits_wchar_t__>::owner::<
                std_basic_ostream_wchar_t__std_char_traits_wchar_t__,
            >(
                &(__this).derived_ptr::<std_basic_ios_wchar_t__std_char_traits_wchar_t__>(
                    offset_of_field!(std_basic_ios_wchar_t__std_char_traits_wchar_t__, __base),
                ),
            );
            if __type == ::std::any::TypeId::of::<()>() {
                return Some(Box::new(__p.to_any().clone()));
            }
            if __type
                == ::std::any::TypeId::of::<std_basic_ostream_wchar_t__std_char_traits_wchar_t__>()
            {
                return Some(Box::new(__p.clone()));
            }
            if __type
                == ::std::any::TypeId::of::<std_basic_ios_wchar_t__std_char_traits_wchar_t__>()
            {
                return Some(Box::new(
                    (__p)
                        .map_non_null(|__p| __p.with(|__s| __s.__vbase_ptr.clone()))
                        .clone(),
                ));
            }
            None
        },
        __delete: |__this| {
            let __p = VirtualBase::<std_basic_ios_wchar_t__std_char_traits_wchar_t__>::owner::<
                std_basic_ostream_wchar_t__std_char_traits_wchar_t__,
            >(
                &(__this).derived_ptr::<std_basic_ios_wchar_t__std_char_traits_wchar_t__>(
                    offset_of_field!(std_basic_ios_wchar_t__std_char_traits_wchar_t__, __base),
                ),
            );
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
            __p.delete();
        },
        __destroy: |__this| {
            let __p = VirtualBase::<std_basic_ios_wchar_t__std_char_traits_wchar_t__>::owner::<
                std_basic_ostream_wchar_t__std_char_traits_wchar_t__,
            >(
                &(__this).derived_ptr::<std_basic_ios_wchar_t__std_char_traits_wchar_t__>(
                    offset_of_field!(std_basic_ios_wchar_t__std_char_traits_wchar_t__, __base),
                ),
            );
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
    };
}
impl std_basic_ostream_wchar_t__std_char_traits_wchar_t__ {
    fn delete_virtual(__p: Ptr<std_basic_ostream_wchar_t__std_char_traits_wchar_t__>) {
        let __p =
            (__p).map_non_null(|__p| field_ptr!(__p.with(|__s| __s.__vbase_ptr.clone()), __base));
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl std_basic_ostream_wchar_t__std_char_traits_wchar_t__ {
    fn destroy_virtual(this: LvalueRef<std_basic_ostream_wchar_t__std_char_traits_wchar_t__>) {
        let __p = this.as_pointer();
        let __p =
            (__p).map_non_null(|__p| field_ptr!(__p.with(|__s| __s.__vbase_ptr.clone()), __base));
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl std_basic_ostream_wchar_t__std_char_traits_wchar_t__ {
    pub fn constructor_1(
        this: Ptr<Self>,
        mut buffer: Ptr<std_basic_streambuf_wchar_t__std_char_traits_wchar_t__>,
    ) {
        Self::constructor_1_base(this, true, buffer)
    }
    pub fn constructor_1_base(
        this: Ptr<Self>,
        __complete: bool,
        mut buffer: Ptr<std_basic_streambuf_wchar_t__std_char_traits_wchar_t__>,
    ) {
        field!(this, __vbase_ptr).write(VirtualBase::init(
            field_ptr!(this, __vbase),
            __complete,
            this.clone().with(|__s| __s.__vbase_ptr.clone()),
        ));
        if __complete {
            std_basic_ios_wchar_t__std_char_traits_wchar_t__::constructor_2(
                this.clone().with(|__s| __s.__vbase_ptr.clone()),
            );
        }
        VirtualBase::set_owner(
            this.clone().with(|__s| __s.__vbase_ptr.clone()),
            this.clone(),
        );
        field!(
            field!(this.with(|__s| __s.__vbase_ptr.clone()), __base),
            __vptr
        )
        .write(VPtr::new(
            &std_basic_ostream_wchar_t__std_char_traits_wchar_t__::__VTABLE_0,
        ));
        {
            std_basic_ios_wchar_t__std_char_traits_wchar_t__::init(
                LvalueRef::bind(field!(this, __vbase_ptr).cloned()),
                (buffer).clone(),
            )
        };
    }
    fn swap(
        this: LvalueRef<Self>,
        other: LvalueRef<std_basic_ostream_wchar_t__std_char_traits_wchar_t__>,
    ) {
        let this = this.as_pointer();
        let other = other.as_pointer();
        {
            std_basic_ios_wchar_t__std_char_traits_wchar_t__::swap(
                LvalueRef::bind(field!(this, __vbase_ptr).cloned()),
                LvalueRef::bind(field!(other, __vbase_ptr).cloned()),
            )
        };
    }
}
impl Destructible for std_basic_ostream_wchar_t__std_char_traits_wchar_t__ {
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
            &std_basic_ostream_wchar_t__std_char_traits_wchar_t__::__VTABLE_0,
        ));
        Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __vbase)));
    }
    fn delete_object(this: Ptr<Self>) {
        Self::delete_virtual(this)
    }
}
impl MoveAssignable for std_basic_ostream_wchar_t__std_char_traits_wchar_t__ {
    fn move_assign(
        this: LvalueRef<Self>,
        other: RvalueRef<std_basic_ostream_wchar_t__std_char_traits_wchar_t__>,
    ) -> LvalueRef<std_basic_ostream_wchar_t__std_char_traits_wchar_t__> {
        let this = this.as_pointer();
        let other = other.as_pointer();
        {
            std_basic_ostream_wchar_t__std_char_traits_wchar_t__::swap(
                LvalueRef::bind(this.clone()),
                LvalueRef::bind((other).clone()),
            )
        };
        return LvalueRef::bind((this).clone());
    }
}
pub fn operator_shl_128(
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
pub fn operator_shl_11(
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
pub fn operator_eq_129(
    _a0: LvalueRef<Const<std_to_chars_result>>,
    _a1: LvalueRef<Const<std_to_chars_result>>,
) -> bool {
    let _a0 = _a0.const_cast();
    let _a1 = _a1.const_cast();
    return ({ field!(_a0, ptr).cloned() } == { field!(_a1, ptr).cloned() })
        && ({ field!(_a0, ec).read() } == { field!(_a1, ec).read() });
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Trivial)]
#[byte_size(16)]
pub struct std_to_chars_result {
    #[offset(0)]
    #[byte_size(8)]
    pub ptr: Ptr<i8>,
    #[offset(8)]
    #[byte_size(4)]
    pub ec: std_errc,
}
pub type std_chars_format = i32;
pub const std_chars_format_scientific: std_chars_format = 1;
pub const std_chars_format_fixed: std_chars_format = 2;
pub const std_chars_format_hex: std_chars_format = 4;
pub const std_chars_format_general: std_chars_format = 3;
pub fn to_chars_130(
    mut first: Ptr<i8>,
    mut last: Ptr<i8>,
    mut value: i32,
    mut base: i32,
) -> std_to_chars_result {
    let mut digits: [i8; 33] = [0_i8; 33];
    let mut size: i32 = 0;
    let mut negative: bool = value < 0;
    let mut __do_while = true;
    'loop_: while __do_while || (value != 0) {
        __do_while = false;
        let mut digit: i32 = value % base;
        if digit < 0 {
            digit = -digit;
        }
        digits[(size.postfix_inc()) as usize] = if digit < 10 {
            (('0' as i8) as i32) + digit
        } else {
            ((('a' as i8) as i32) + digit) - 10
        } as i8;
        value = (value / base) as i32;
    }
    if negative {
        digits[(size.postfix_inc()) as usize] = '-' as i8;
    }
    if { ((last).clone() - (first).clone()) as i64 } < { size as i64 } {
        return std_to_chars_result {
            ptr: (last).clone(),
            ec: std_errc_value_too_large,
        };
    }
    'loop_: while size > 0 {
        let __rhs = digits[(*size.prefix_dec()) as usize];
        first.postfix_inc().write(__rhs);
    }
    return std_to_chars_result {
        ptr: (first).clone(),
        ec: <std_errc>::default(),
    };
}
pub fn to_chars_131(
    mut first: Ptr<i8>,
    mut last: Ptr<i8>,
    mut value: u32,
    mut base: i32,
) -> std_to_chars_result {
    let mut digits: [i8; 33] = [0_i8; 33];
    let mut size: i32 = 0;
    let mut negative: bool = value < 0_u32;
    let mut __do_while = true;
    'loop_: while __do_while || (value != 0_u32) {
        __do_while = false;
        let mut digit: i32 = ((value).wrapping_rem(base as u32)) as i32;
        if digit < 0 {
            digit = -digit;
        }
        digits[(size.postfix_inc()) as usize] = if digit < 10 {
            (('0' as i8) as i32) + digit
        } else {
            ((('a' as i8) as i32) + digit) - 10
        } as i8;
        value = (value).wrapping_div(base as u32) as u32;
    }
    if negative {
        digits[(size.postfix_inc()) as usize] = '-' as i8;
    }
    if { ((last).clone() - (first).clone()) as i64 } < { size as i64 } {
        return std_to_chars_result {
            ptr: (last).clone(),
            ec: std_errc_value_too_large,
        };
    }
    'loop_: while size > 0 {
        let __rhs = digits[(*size.prefix_dec()) as usize];
        first.postfix_inc().write(__rhs);
    }
    return std_to_chars_result {
        ptr: (first).clone(),
        ec: <std_errc>::default(),
    };
}
pub fn __charconv_parse_132(mut s: Ptr<i8>, mut end: Ptr<Ptr<i8>>, mut _a2: f32) -> f32 {
    return libcc2rs::c_strtof((s).clone(), (end).clone());
}
pub fn __charconv_parse_133(mut s: Ptr<i8>, mut end: Ptr<Ptr<i8>>, mut _a2: f64) -> f64 {
    return libcc2rs::c_strtod((s).clone(), (end).clone());
}
pub fn __charconv_parse_134(mut s: Ptr<i8>, mut end: Ptr<Ptr<i8>>, mut _a2: f64) -> f64 {
    return libcc2rs::c_strtod((s).clone(), (end).clone());
}
pub fn __charconv_print_135(
    mut s: Ptr<i8>,
    mut n: usize,
    mut format: i8,
    mut precision: i32,
    mut value: f64,
) -> i32 {
    let spec: Value<Box<[i8]>> = Rc::new(RefCell::new(Box::<[_]>::from([
        '%' as i8, '.' as i8, '*' as i8, format, '\0' as i8,
    ])));
    return {
        let __b = (spec.decay()).with_c_bytes(|__fmt| {
            libcc2rs::format_c(
                __fmt,
                &Box::<[VaArg]>::from([(precision).into(), (value).into()]),
            )
        });
        if (n) > 0 {
            let __n = ::std::cmp::min(__b.len(), (n) - 1);
            (s).write_c_bytes(&__b[..__n]);
            elem!(s, __n).write(0);
        }
        __b.len() as i32
    };
}
pub fn __charconv_print_136(
    mut s: Ptr<i8>,
    mut n: usize,
    mut format: i8,
    mut precision: i32,
    mut value: f64,
) -> i32 {
    let spec: Value<Box<[i8]>> = Rc::new(RefCell::new(Box::<[_]>::from([
        '%' as i8, '.' as i8, '*' as i8, 'L' as i8, format, '\0' as i8,
    ])));
    return {
        let __b = (spec.decay()).with_c_bytes(|__fmt| {
            libcc2rs::format_c(
                __fmt,
                &Box::<[VaArg]>::from([(precision).into(), (value).into()]),
            )
        });
        if (n) > 0 {
            let __n = ::std::cmp::min(__b.len(), (n) - 1);
            (s).write_c_bytes(&__b[..__n]);
            elem!(s, __n).write(0);
        }
        __b.len() as i32
    };
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Trivial)]
#[byte_size(48)]
pub struct std___charconv_decimal {
    #[offset(0)]
    #[byte_size(40)]
    #[array_len(40)]
    pub digits: Box<[i8]>,
    #[offset(40)]
    pub size: i32,
    #[offset(44)]
    pub exponent: i32,
}
pub fn __charconv_next_137(mut text: Ptr<i8>) -> bool {
    let mut p: Ptr<i8> = (text).clone();
    'loop_: while ((p.read()) as i32) != (('e' as i8) as i32) {
        p.prefix_inc();
    }
    'loop_: while { (p).clone() } != { (text).clone() } {
        p.prefix_dec();
        if ((p.read()) as i32) == (('.' as i8) as i32) {
            continue 'loop_;
        }
        if ((p.read()) as i32) != (('9' as i8) as i32) {
            p.with_mut(|__v| {
                __v.prefix_inc();
            });
            return true;
        }
        p.write('0' as i8);
    }
    return false;
}
pub fn __charconv_shortest_138(mut value: f32) -> std___charconv_decimal {
    let mut result: std___charconv_decimal = <std___charconv_decimal>::default();
    let text: Value<Box<[i8]>> =
        Rc::new(RefCell::new((0..64).map(|_| 0_i8).collect::<Box<[i8]>>()));
    let exponent: Value<i32> = Rc::new(RefCell::new(0));
    let mut power: bool = {
        let (__result, __out) = libcc2rs::math::frexpf(value);
        (exponent.as_pointer()).write(__out);
        __result
    } == (0.5_f64 as f32);
    {
        let mut precision: i32 = 0;
        'loop_: while true {
            'for_body: {
                {
                    __charconv_print_135(
                        text.decay(),
                        ::std::mem::size_of::<[i8; 64]>(),
                        'e' as i8,
                        precision,
                        value as f64,
                    )
                };
                if (precision >= 36)
                    || (({ __charconv_parse_132(text.decay(), Ptr::<Ptr<i8>>::null(), 0_f32) })
                        == value)
                {
                    break 'loop_;
                }
                if (power)
                    && ({ __charconv_next_137(text.decay()) })
                    && (({ __charconv_parse_132(text.decay(), Ptr::<Ptr<i8>>::null(), 0_f32) })
                        == value)
                {
                    break 'loop_;
                }
            }
            precision.prefix_inc();
        }
    }
    let mut p: Ptr<i8> = text.decay();
    'loop_: while ((p.read()) as i32) != (('e' as i8) as i32) {
        'for_body: {
            if (((p.read()) as i32) >= (('0' as i8) as i32))
                && (((p.read()) as i32) <= (('9' as i8) as i32))
            {
                result.digits[(result.size.postfix_inc()) as usize] = p.read();
            }
        }
        p.prefix_inc();
    }
    result.exponent = libcc2rs::c_strtol(p.offset((1) as isize), Ptr::null(), 10) as i32 + 1;
    'loop_: while (result.size > 1)
        && ((result.digits[(result.size - 1) as usize] as i32) == (('0' as i8) as i32))
    {
        result.size.prefix_dec();
    }
    return result;
}
pub fn __charconv_shortest_139(mut value: f64) -> std___charconv_decimal {
    let mut result: std___charconv_decimal = <std___charconv_decimal>::default();
    let text: Value<Box<[i8]>> =
        Rc::new(RefCell::new((0..64).map(|_| 0_i8).collect::<Box<[i8]>>()));
    let exponent: Value<i32> = Rc::new(RefCell::new(0));
    let mut power: bool = {
        let (__result, __out) = libcc2rs::math::frexp(value);
        (exponent.as_pointer()).write(__out);
        __result
    } == 0.5_f64;
    {
        let mut precision: i32 = 0;
        'loop_: while true {
            'for_body: {
                {
                    __charconv_print_135(
                        text.decay(),
                        ::std::mem::size_of::<[i8; 64]>(),
                        'e' as i8,
                        precision,
                        value as f64,
                    )
                };
                if (precision >= 36)
                    || (({ __charconv_parse_133(text.decay(), Ptr::<Ptr<i8>>::null(), 0_f64) })
                        == value)
                {
                    break 'loop_;
                }
                if (power)
                    && ({ __charconv_next_137(text.decay()) })
                    && (({ __charconv_parse_133(text.decay(), Ptr::<Ptr<i8>>::null(), 0_f64) })
                        == value)
                {
                    break 'loop_;
                }
            }
            precision.prefix_inc();
        }
    }
    let mut p: Ptr<i8> = text.decay();
    'loop_: while ((p.read()) as i32) != (('e' as i8) as i32) {
        'for_body: {
            if (((p.read()) as i32) >= (('0' as i8) as i32))
                && (((p.read()) as i32) <= (('9' as i8) as i32))
            {
                result.digits[(result.size.postfix_inc()) as usize] = p.read();
            }
        }
        p.prefix_inc();
    }
    result.exponent = libcc2rs::c_strtol(p.offset((1) as isize), Ptr::null(), 10) as i32 + 1;
    'loop_: while (result.size > 1)
        && ((result.digits[(result.size - 1) as usize] as i32) == (('0' as i8) as i32))
    {
        result.size.prefix_dec();
    }
    return result;
}
pub fn __charconv_shortest_140(mut value: f64) -> std___charconv_decimal {
    let mut result: std___charconv_decimal = <std___charconv_decimal>::default();
    let text: Value<Box<[i8]>> =
        Rc::new(RefCell::new((0..64).map(|_| 0_i8).collect::<Box<[i8]>>()));
    let exponent: Value<i32> = Rc::new(RefCell::new(0));
    let mut power: bool = {
        let (__result, __out) = libcc2rs::math::frexp(value);
        (exponent.as_pointer()).write(__out);
        __result
    } == 0.5_f64;
    {
        let mut precision: i32 = 0;
        'loop_: while true {
            'for_body: {
                {
                    __charconv_print_136(
                        text.decay(),
                        ::std::mem::size_of::<[i8; 64]>(),
                        'e' as i8,
                        precision,
                        value as f64,
                    )
                };
                if (precision >= 36)
                    || (({ __charconv_parse_134(text.decay(), Ptr::<Ptr<i8>>::null(), 0_f64) })
                        == value)
                {
                    break 'loop_;
                }
                if (power)
                    && ({ __charconv_next_137(text.decay()) })
                    && (({ __charconv_parse_134(text.decay(), Ptr::<Ptr<i8>>::null(), 0_f64) })
                        == value)
                {
                    break 'loop_;
                }
            }
            precision.prefix_inc();
        }
    }
    let mut p: Ptr<i8> = text.decay();
    'loop_: while ((p.read()) as i32) != (('e' as i8) as i32) {
        'for_body: {
            if (((p.read()) as i32) >= (('0' as i8) as i32))
                && (((p.read()) as i32) <= (('9' as i8) as i32))
            {
                result.digits[(result.size.postfix_inc()) as usize] = p.read();
            }
        }
        p.prefix_inc();
    }
    result.exponent = libcc2rs::c_strtol(p.offset((1) as isize), Ptr::null(), 10) as i32 + 1;
    'loop_: while (result.size > 1)
        && ((result.digits[(result.size - 1) as usize] as i32) == (('0' as i8) as i32))
    {
        result.size.prefix_dec();
    }
    return result;
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Trivial)]
#[byte_size(24)]
pub struct std___charconv_output {
    #[offset(0)]
    #[byte_size(8)]
    pub first: Ptr<i8>,
    #[offset(8)]
    #[byte_size(8)]
    pub last: Ptr<i8>,
    #[offset(16)]
    pub failed: bool,
}
impl std___charconv_output {
    pub fn put_1(this: LvalueRef<Self>, mut c: i8) {
        let this = this.as_pointer();
        if { field!(this, first).cloned() } == { field!(this, last).cloned() } {
            field!(this, failed).write(true);
        } else {
            let __rhs = c;
            field!(this, first)
                .with_mut(|__v| __v.postfix_inc())
                .write(__rhs);
        }
    }
    pub fn put_2(this: LvalueRef<Self>, mut s: Ptr<i8>) {
        let this = this.as_pointer();
        'loop_: while ((s.read()) as i32) != (('\0' as i8) as i32) {
            'for_body: {
                {
                    std___charconv_output::put_1(LvalueRef::bind(this.clone()), s.read())
                };
            }
            s.prefix_inc();
        }
    }
    pub fn result(this: LvalueRef<Const<Self>>) -> std_to_chars_result {
        let this = this.const_cast();
        return std_to_chars_result {
            ptr: if field!(this, failed).read() {
                field!(this, last).cloned()
            } else {
                field!(this, first).cloned()
            },
            ec: if field!(this, failed).read() {
                std_errc_value_too_large
            } else {
                <std_errc>::default()
            },
        };
    }
}
pub fn __charconv_put_special_141(
    out: LvalueRef<std___charconv_output>,
    value: LvalueRef<f32>,
) -> bool {
    let out = out.as_pointer();
    let value = value.as_pointer();
    if (value.read()).is_sign_negative() {
        {
            std___charconv_output::put_1(LvalueRef::bind((out).clone()), '-' as i8)
        };
        value.write(-(value.read()));
    }
    if (value.read()).is_nan() {
        {
            std___charconv_output::put_2(
                LvalueRef::bind((out).clone()),
                Ptr::<i8>::from_string_literal(b"nan"),
            )
        };
        return true;
    }
    if (value.read()).is_infinite() {
        {
            std___charconv_output::put_2(
                LvalueRef::bind((out).clone()),
                Ptr::<i8>::from_string_literal(b"inf"),
            )
        };
        return true;
    }
    return false;
}
pub fn __charconv_put_special_142(
    out: LvalueRef<std___charconv_output>,
    value: LvalueRef<f64>,
) -> bool {
    let out = out.as_pointer();
    let value = value.as_pointer();
    if (value.read()).is_sign_negative() {
        {
            std___charconv_output::put_1(LvalueRef::bind((out).clone()), '-' as i8)
        };
        value.write(-(value.read()));
    }
    if (value.read()).is_nan() {
        {
            std___charconv_output::put_2(
                LvalueRef::bind((out).clone()),
                Ptr::<i8>::from_string_literal(b"nan"),
            )
        };
        return true;
    }
    if (value.read()).is_infinite() {
        {
            std___charconv_output::put_2(
                LvalueRef::bind((out).clone()),
                Ptr::<i8>::from_string_literal(b"inf"),
            )
        };
        return true;
    }
    return false;
}
pub fn __charconv_put_special_143(
    out: LvalueRef<std___charconv_output>,
    value: LvalueRef<f64>,
) -> bool {
    let out = out.as_pointer();
    let value = value.as_pointer();
    if (value.read()).is_sign_negative() {
        {
            std___charconv_output::put_1(LvalueRef::bind((out).clone()), '-' as i8)
        };
        value.write(-(value.read()));
    }
    if (value.read()).is_nan() {
        {
            std___charconv_output::put_2(
                LvalueRef::bind((out).clone()),
                Ptr::<i8>::from_string_literal(b"nan"),
            )
        };
        return true;
    }
    if (value.read()).is_infinite() {
        {
            std___charconv_output::put_2(
                LvalueRef::bind((out).clone()),
                Ptr::<i8>::from_string_literal(b"inf"),
            )
        };
        return true;
    }
    return false;
}
pub fn __charconv_put_exponent_144(
    out: LvalueRef<std___charconv_output>,
    mut letter: i8,
    mut exponent: i32,
    mut min_digits: i32,
) {
    let out = out.as_pointer();
    {
        std___charconv_output::put_1(LvalueRef::bind((out).clone()), letter)
    };
    {
        std___charconv_output::put_1(
            LvalueRef::bind((out).clone()),
            if exponent < 0 { '-' as i8 } else { '+' as i8 },
        )
    };
    let digits: Value<Box<[i8]>> =
        Rc::new(RefCell::new((0..8).map(|_| 0_i8).collect::<Box<[i8]>>()));
    let mut end: Ptr<i8> = {
        ({
            to_chars_130(
                digits.decay(),
                digits
                    .decay()
                    .offset((::std::mem::size_of::<[i8; 8]>()) as isize),
                if exponent < 0 { -exponent } else { exponent },
                10,
            )
        })
        .ptr
        .clone()
    };
    if { ((end).clone() - digits.decay()) as i64 } < { min_digits as i64 } {
        {
            std___charconv_output::put_1(LvalueRef::bind((out).clone()), '0' as i8)
        };
    }
    {
        let mut p: Ptr<i8> = digits.decay();
        'loop_: while { (p).clone() } != { (end).clone() } {
            'for_body: {
                {
                    std___charconv_output::put_1(LvalueRef::bind((out).clone()), p.read())
                };
            }
            p.prefix_inc();
        }
    }
}
pub fn __charconv_put_hex_145(
    out: LvalueRef<std___charconv_output>,
    mut value: f32,
    mut precision: i32,
) {
    let out = out.as_pointer();
    let mut scale: i32 = 0;
    if (precision < 0) && (value != 0_f32) && (value < f32::MIN_POSITIVE) {
        scale = 200;
        value = libcc2rs::math::scalbnf(value, scale);
    }
    let text: Value<Box<[i8]>> =
        Rc::new(RefCell::new((0..64).map(|_| 0_i8).collect::<Box<[i8]>>()));
    let mut format: Ptr<i8> = if false {
        Ptr::<i8>::from_string_literal(b"%La")
    } else {
        Ptr::<i8>::from_string_literal(b"%a")
    };
    let mut p: Ptr<i8> = text.decay();
    let mut exponent: i32 = 0;
    if precision > 40 {
        precision = 40;
    }
    if precision < 0 {
        {
            let mut __tmp_104 = { text.decay() };
            let __b = (format).with_c_bytes(|__fmt| {
                libcc2rs::format_c(__fmt, &Box::<[VaArg]>::from([(value as f64).into()]))
            });
            if (::std::mem::size_of::<[i8; 64]>()) > 0 {
                let __n = ::std::cmp::min(__b.len(), (::std::mem::size_of::<[i8; 64]>()) - 1);
                (__tmp_104).write_c_bytes(&__b[..__n]);
                elem!(__tmp_104, __n).write(0);
            }
            __b.len() as i32
        };
    } else {
        {
            __charconv_print_135(
                text.decay(),
                ::std::mem::size_of::<[i8; 64]>(),
                'a' as i8,
                precision,
                value as f64,
            )
        };
    }
    if (true) && (precision >= 0) && (value != 0_f32) && (value < f32::MIN_POSITIVE) {
        let mut bits: u32 = (libcc2rs::math::scalbnf(value, 126 + 24)) as u32;
        if precision < 6 {
            let mut unit: u32 = 1_u32 << (4 * (6 - precision));
            let mut rest: u32 = (bits).wrapping_rem(unit);
            bits = { (bits).wrapping_sub(rest) };
            if (rest > (unit).wrapping_div(2_u32))
                || ((rest == (unit).wrapping_div(2_u32))
                    && (((bits).wrapping_div(unit)).wrapping_rem(2_u32) == 1_u32))
            {
                bits = { (bits).wrapping_add(unit) };
            }
        }
        ({
            std___charconv_output::put_1(
                LvalueRef::bind((out).clone()),
                ((('0' as i8) as u32).wrapping_add(bits >> 24)) as i8,
            )
        });
        if precision > 0 {
            {
                std___charconv_output::put_1(LvalueRef::bind((out).clone()), '.' as i8)
            };
        }
        {
            let mut i: i32 = 0;
            'loop_: while i < precision {
                'for_body: {
                    bits = (bits & 16777215_u32) << 4;
                    {
                        std___charconv_output::put_1(
                            LvalueRef::bind((out).clone()),
                            b"0123456789abcdef"[(bits >> 24) as usize] as i8,
                        )
                    };
                }
                i.prefix_inc();
            }
        }
        ({ __charconv_put_exponent_144(LvalueRef::bind((out).clone()), 'p' as i8, -126_i32, 1) });
        return;
    }
    p += 2;
    'loop_: while ((p.read()) as i32) != (('p' as i8) as i32) {
        'for_body: {
            {
                std___charconv_output::put_1(LvalueRef::bind((out).clone()), p.read())
            };
        }
        p.prefix_inc();
    }
    exponent = { libcc2rs::c_strtol(p.offset((1) as isize), Ptr::null(), 10) as i32 } - { scale };
    {
        __charconv_put_exponent_144(LvalueRef::bind((out).clone()), 'p' as i8, exponent, 1)
    };
}
pub fn __charconv_put_hex_146(
    out: LvalueRef<std___charconv_output>,
    mut value: f64,
    mut precision: i32,
) {
    let out = out.as_pointer();
    let mut scale: i32 = 0;
    if (precision < 0) && (value != 0_f64) && (value < f64::MIN_POSITIVE) {
        scale = 200;
        value = libcc2rs::math::scalbn(value, scale);
    }
    let text: Value<Box<[i8]>> =
        Rc::new(RefCell::new((0..64).map(|_| 0_i8).collect::<Box<[i8]>>()));
    let mut format: Ptr<i8> = if false {
        Ptr::<i8>::from_string_literal(b"%La")
    } else {
        Ptr::<i8>::from_string_literal(b"%a")
    };
    let mut p: Ptr<i8> = text.decay();
    let mut exponent: i32 = 0;
    if precision > 40 {
        precision = 40;
    }
    if precision < 0 {
        {
            let mut __tmp_105 = { text.decay() };
            let __b = (format).with_c_bytes(|__fmt| {
                libcc2rs::format_c(__fmt, &Box::<[VaArg]>::from([(value as f64).into()]))
            });
            if (::std::mem::size_of::<[i8; 64]>()) > 0 {
                let __n = ::std::cmp::min(__b.len(), (::std::mem::size_of::<[i8; 64]>()) - 1);
                (__tmp_105).write_c_bytes(&__b[..__n]);
                elem!(__tmp_105, __n).write(0);
            }
            __b.len() as i32
        };
    } else {
        {
            __charconv_print_135(
                text.decay(),
                ::std::mem::size_of::<[i8; 64]>(),
                'a' as i8,
                precision,
                value as f64,
            )
        };
    }
    {}
    p += 2;
    'loop_: while ((p.read()) as i32) != (('p' as i8) as i32) {
        'for_body: {
            {
                std___charconv_output::put_1(LvalueRef::bind((out).clone()), p.read())
            };
        }
        p.prefix_inc();
    }
    exponent = { libcc2rs::c_strtol(p.offset((1) as isize), Ptr::null(), 10) as i32 } - { scale };
    {
        __charconv_put_exponent_144(LvalueRef::bind((out).clone()), 'p' as i8, exponent, 1)
    };
}
pub fn __charconv_put_hex_147(
    out: LvalueRef<std___charconv_output>,
    mut value: f64,
    mut precision: i32,
) {
    let out = out.as_pointer();
    let mut scale: i32 = 0;
    if (precision < 0) && (value != 0_f64) && (value < f64::MIN_POSITIVE) {
        scale = 200;
        value = libcc2rs::math::scalbn(value, scale);
    }
    let text: Value<Box<[i8]>> =
        Rc::new(RefCell::new((0..64).map(|_| 0_i8).collect::<Box<[i8]>>()));
    let mut format: Ptr<i8> = if true {
        Ptr::<i8>::from_string_literal(b"%La")
    } else {
        Ptr::<i8>::from_string_literal(b"%a")
    };
    let mut p: Ptr<i8> = text.decay();
    let mut exponent: i32 = 0;
    if precision > 40 {
        precision = 40;
    }
    if precision < 0 {
        {
            let mut __tmp_106 = { text.decay() };
            let __b = (format).with_c_bytes(|__fmt| {
                libcc2rs::format_c(__fmt, &Box::<[VaArg]>::from([(value as f64).into()]))
            });
            if (::std::mem::size_of::<[i8; 64]>()) > 0 {
                let __n = ::std::cmp::min(__b.len(), (::std::mem::size_of::<[i8; 64]>()) - 1);
                (__tmp_106).write_c_bytes(&__b[..__n]);
                elem!(__tmp_106, __n).write(0);
            }
            __b.len() as i32
        };
    } else {
        {
            __charconv_print_136(
                text.decay(),
                ::std::mem::size_of::<[i8; 64]>(),
                'a' as i8,
                precision,
                value as f64,
            )
        };
    }
    {}
    p += 2;
    'loop_: while ((p.read()) as i32) != (('p' as i8) as i32) {
        'for_body: {
            {
                std___charconv_output::put_1(LvalueRef::bind((out).clone()), p.read())
            };
        }
        p.prefix_inc();
    }
    exponent = { libcc2rs::c_strtol(p.offset((1) as isize), Ptr::null(), 10) as i32 } - { scale };
    {
        __charconv_put_exponent_144(LvalueRef::bind((out).clone()), 'p' as i8, exponent, 1)
    };
}
pub fn __charconv_to_chars_148(
    mut first: Ptr<i8>,
    mut last: Ptr<i8>,
    value: f32,
    mut format: std_chars_format,
    mut plain: bool,
) -> std_to_chars_result {
    let value: Value<f32> = Rc::new(RefCell::new(value));
    let out: Value<std___charconv_output> = Rc::new(RefCell::new(std___charconv_output {
        first: (first).clone(),
        last: (last).clone(),
        failed: false,
    }));
    if {
        __charconv_put_special_141(
            LvalueRef::bind(out.as_pointer()),
            LvalueRef::bind(value.as_pointer()),
        )
    } {
        return { std___charconv_output::result(LvalueRef::bind(out.as_pointer())) };
    }
    if format == std_chars_format_hex {
        {
            __charconv_put_hex_145(
                LvalueRef::bind(out.as_pointer()),
                { *value.borrow() },
                -1_i32,
            )
        };
        return { std___charconv_output::result(LvalueRef::bind(out.as_pointer())) };
    }
    let mut decimal: std___charconv_decimal = { __charconv_shortest_138({ *value.borrow() }) };
    let mut exponent: i32 = if (*value.borrow()) == 0_f32 {
        0
    } else {
        decimal.exponent - 1
    };
    let mut scientific: bool = format == std_chars_format_scientific;
    if (plain) || (format == <std_chars_format>::default()) {
        let mut point: i32 = (decimal.size > 1) as i32;
        let mut with_exponent: i32 = (decimal.size + point)
            + (if (exponent >= 100) || (exponent <= -100_i32) {
                5
            } else {
                4
            });
        let mut without: i32 = if exponent < 0 {
            (decimal.size + 1) - exponent
        } else {
            if (exponent + 1) >= decimal.size {
                exponent + 1
            } else {
                decimal.size + 1
            }
        };
        scientific = with_exponent < without;
    } else if format == std_chars_format_general {
        scientific = (exponent < -4_i32) || (exponent >= 6);
    }
    if scientific {
        {
            std___charconv_output::put_1(
                LvalueRef::bind(out.as_pointer()),
                decimal.digits[(0) as usize],
            )
        };
        if decimal.size > 1 {
            {
                std___charconv_output::put_1(LvalueRef::bind(out.as_pointer()), '.' as i8)
            };
            {
                let mut i: i32 = 1;
                'loop_: while i < decimal.size {
                    'for_body: {
                        {
                            std___charconv_output::put_1(
                                LvalueRef::bind(out.as_pointer()),
                                decimal.digits[(i) as usize],
                            )
                        };
                    }
                    i.prefix_inc();
                }
            }
        }
        ({
            __charconv_put_exponent_144(LvalueRef::bind(out.as_pointer()), 'e' as i8, exponent, 2)
        });
    } else if exponent < 0 {
        {
            std___charconv_output::put_2(
                LvalueRef::bind(out.as_pointer()),
                Ptr::<i8>::from_string_literal(b"0."),
            )
        };
        {
            let mut i: i32 = -1_i32;
            'loop_: while i > exponent {
                'for_body: {
                    {
                        std___charconv_output::put_1(LvalueRef::bind(out.as_pointer()), '0' as i8)
                    };
                }
                i.prefix_dec();
            }
        }
        {
            let mut i: i32 = 0;
            'loop_: while i < decimal.size {
                'for_body: {
                    {
                        std___charconv_output::put_1(
                            LvalueRef::bind(out.as_pointer()),
                            decimal.digits[(i) as usize],
                        )
                    };
                }
                i.prefix_inc();
            }
        }
    } else if (exponent + 1) > decimal.size {
        let mut size: i32 = {
            __charconv_print_135(Ptr::<i8>::null(), 0_usize, 'f' as i8, 0, {
                (*value.borrow()) as f64
            })
        };
        let mut text: Ptr<i8> = Ptr::alloc_array(
            (0..((size + 1) as usize))
                .map(|_| 0_i8)
                .collect::<Box<[i8]>>(),
        );
        {
            __charconv_print_135((text).clone(), (size + 1) as usize, 'f' as i8, 0, {
                (*value.borrow()) as f64
            })
        };
        {
            std___charconv_output::put_2(LvalueRef::bind(out.as_pointer()), (text).clone())
        };
        text.delete();
    } else {
        {
            let mut i: i32 = 0;
            'loop_: while i < decimal.size {
                'for_body: {
                    if i == (exponent + 1) {
                        {
                            std___charconv_output::put_1(
                                LvalueRef::bind(out.as_pointer()),
                                '.' as i8,
                            )
                        };
                    }
                    ({
                        std___charconv_output::put_1(
                            LvalueRef::bind(out.as_pointer()),
                            decimal.digits[(i) as usize],
                        )
                    });
                }
                i.prefix_inc();
            }
        }
    }
    return { std___charconv_output::result(LvalueRef::bind(out.as_pointer())) };
}
pub fn __charconv_to_chars_149(
    mut first: Ptr<i8>,
    mut last: Ptr<i8>,
    value: f64,
    mut format: std_chars_format,
    mut plain: bool,
) -> std_to_chars_result {
    let value: Value<f64> = Rc::new(RefCell::new(value));
    let out: Value<std___charconv_output> = Rc::new(RefCell::new(std___charconv_output {
        first: (first).clone(),
        last: (last).clone(),
        failed: false,
    }));
    if {
        __charconv_put_special_142(
            LvalueRef::bind(out.as_pointer()),
            LvalueRef::bind(value.as_pointer()),
        )
    } {
        return { std___charconv_output::result(LvalueRef::bind(out.as_pointer())) };
    }
    if format == std_chars_format_hex {
        {
            __charconv_put_hex_146(
                LvalueRef::bind(out.as_pointer()),
                { *value.borrow() },
                -1_i32,
            )
        };
        return { std___charconv_output::result(LvalueRef::bind(out.as_pointer())) };
    }
    let mut decimal: std___charconv_decimal = { __charconv_shortest_139({ *value.borrow() }) };
    let mut exponent: i32 = if (*value.borrow()) == 0_f64 {
        0
    } else {
        decimal.exponent - 1
    };
    let mut scientific: bool = format == std_chars_format_scientific;
    if (plain) || (format == <std_chars_format>::default()) {
        let mut point: i32 = (decimal.size > 1) as i32;
        let mut with_exponent: i32 = (decimal.size + point)
            + (if (exponent >= 100) || (exponent <= -100_i32) {
                5
            } else {
                4
            });
        let mut without: i32 = if exponent < 0 {
            (decimal.size + 1) - exponent
        } else {
            if (exponent + 1) >= decimal.size {
                exponent + 1
            } else {
                decimal.size + 1
            }
        };
        scientific = with_exponent < without;
    } else if format == std_chars_format_general {
        scientific = (exponent < -4_i32) || (exponent >= 6);
    }
    if scientific {
        {
            std___charconv_output::put_1(
                LvalueRef::bind(out.as_pointer()),
                decimal.digits[(0) as usize],
            )
        };
        if decimal.size > 1 {
            {
                std___charconv_output::put_1(LvalueRef::bind(out.as_pointer()), '.' as i8)
            };
            {
                let mut i: i32 = 1;
                'loop_: while i < decimal.size {
                    'for_body: {
                        {
                            std___charconv_output::put_1(
                                LvalueRef::bind(out.as_pointer()),
                                decimal.digits[(i) as usize],
                            )
                        };
                    }
                    i.prefix_inc();
                }
            }
        }
        ({
            __charconv_put_exponent_144(LvalueRef::bind(out.as_pointer()), 'e' as i8, exponent, 2)
        });
    } else if exponent < 0 {
        {
            std___charconv_output::put_2(
                LvalueRef::bind(out.as_pointer()),
                Ptr::<i8>::from_string_literal(b"0."),
            )
        };
        {
            let mut i: i32 = -1_i32;
            'loop_: while i > exponent {
                'for_body: {
                    {
                        std___charconv_output::put_1(LvalueRef::bind(out.as_pointer()), '0' as i8)
                    };
                }
                i.prefix_dec();
            }
        }
        {
            let mut i: i32 = 0;
            'loop_: while i < decimal.size {
                'for_body: {
                    {
                        std___charconv_output::put_1(
                            LvalueRef::bind(out.as_pointer()),
                            decimal.digits[(i) as usize],
                        )
                    };
                }
                i.prefix_inc();
            }
        }
    } else if (exponent + 1) > decimal.size {
        let mut size: i32 = {
            __charconv_print_135(Ptr::<i8>::null(), 0_usize, 'f' as i8, 0, {
                (*value.borrow()) as f64
            })
        };
        let mut text: Ptr<i8> = Ptr::alloc_array(
            (0..((size + 1) as usize))
                .map(|_| 0_i8)
                .collect::<Box<[i8]>>(),
        );
        {
            __charconv_print_135((text).clone(), (size + 1) as usize, 'f' as i8, 0, {
                (*value.borrow()) as f64
            })
        };
        {
            std___charconv_output::put_2(LvalueRef::bind(out.as_pointer()), (text).clone())
        };
        text.delete();
    } else {
        {
            let mut i: i32 = 0;
            'loop_: while i < decimal.size {
                'for_body: {
                    if i == (exponent + 1) {
                        {
                            std___charconv_output::put_1(
                                LvalueRef::bind(out.as_pointer()),
                                '.' as i8,
                            )
                        };
                    }
                    ({
                        std___charconv_output::put_1(
                            LvalueRef::bind(out.as_pointer()),
                            decimal.digits[(i) as usize],
                        )
                    });
                }
                i.prefix_inc();
            }
        }
    }
    return { std___charconv_output::result(LvalueRef::bind(out.as_pointer())) };
}
pub fn __charconv_to_chars_150(
    mut first: Ptr<i8>,
    mut last: Ptr<i8>,
    value: f64,
    mut format: std_chars_format,
    mut plain: bool,
) -> std_to_chars_result {
    let value: Value<f64> = Rc::new(RefCell::new(value));
    let out: Value<std___charconv_output> = Rc::new(RefCell::new(std___charconv_output {
        first: (first).clone(),
        last: (last).clone(),
        failed: false,
    }));
    if {
        __charconv_put_special_143(
            LvalueRef::bind(out.as_pointer()),
            LvalueRef::bind(value.as_pointer()),
        )
    } {
        return { std___charconv_output::result(LvalueRef::bind(out.as_pointer())) };
    }
    if format == std_chars_format_hex {
        {
            __charconv_put_hex_147(
                LvalueRef::bind(out.as_pointer()),
                { *value.borrow() },
                -1_i32,
            )
        };
        return { std___charconv_output::result(LvalueRef::bind(out.as_pointer())) };
    }
    let mut decimal: std___charconv_decimal = { __charconv_shortest_140({ *value.borrow() }) };
    let mut exponent: i32 = if (*value.borrow()) == 0_f64 {
        0
    } else {
        decimal.exponent - 1
    };
    let mut scientific: bool = format == std_chars_format_scientific;
    if (plain) || (format == <std_chars_format>::default()) {
        let mut point: i32 = (decimal.size > 1) as i32;
        let mut with_exponent: i32 = (decimal.size + point)
            + (if (exponent >= 100) || (exponent <= -100_i32) {
                5
            } else {
                4
            });
        let mut without: i32 = if exponent < 0 {
            (decimal.size + 1) - exponent
        } else {
            if (exponent + 1) >= decimal.size {
                exponent + 1
            } else {
                decimal.size + 1
            }
        };
        scientific = with_exponent < without;
    } else if format == std_chars_format_general {
        scientific = (exponent < -4_i32) || (exponent >= 6);
    }
    if scientific {
        {
            std___charconv_output::put_1(
                LvalueRef::bind(out.as_pointer()),
                decimal.digits[(0) as usize],
            )
        };
        if decimal.size > 1 {
            {
                std___charconv_output::put_1(LvalueRef::bind(out.as_pointer()), '.' as i8)
            };
            {
                let mut i: i32 = 1;
                'loop_: while i < decimal.size {
                    'for_body: {
                        {
                            std___charconv_output::put_1(
                                LvalueRef::bind(out.as_pointer()),
                                decimal.digits[(i) as usize],
                            )
                        };
                    }
                    i.prefix_inc();
                }
            }
        }
        ({
            __charconv_put_exponent_144(LvalueRef::bind(out.as_pointer()), 'e' as i8, exponent, 2)
        });
    } else if exponent < 0 {
        {
            std___charconv_output::put_2(
                LvalueRef::bind(out.as_pointer()),
                Ptr::<i8>::from_string_literal(b"0."),
            )
        };
        {
            let mut i: i32 = -1_i32;
            'loop_: while i > exponent {
                'for_body: {
                    {
                        std___charconv_output::put_1(LvalueRef::bind(out.as_pointer()), '0' as i8)
                    };
                }
                i.prefix_dec();
            }
        }
        {
            let mut i: i32 = 0;
            'loop_: while i < decimal.size {
                'for_body: {
                    {
                        std___charconv_output::put_1(
                            LvalueRef::bind(out.as_pointer()),
                            decimal.digits[(i) as usize],
                        )
                    };
                }
                i.prefix_inc();
            }
        }
    } else if (exponent + 1) > decimal.size {
        let mut size: i32 = {
            __charconv_print_136(Ptr::<i8>::null(), 0_usize, 'f' as i8, 0, {
                (*value.borrow()) as f64
            })
        };
        let mut text: Ptr<i8> = Ptr::alloc_array(
            (0..((size + 1) as usize))
                .map(|_| 0_i8)
                .collect::<Box<[i8]>>(),
        );
        {
            __charconv_print_136((text).clone(), (size + 1) as usize, 'f' as i8, 0, {
                (*value.borrow()) as f64
            })
        };
        {
            std___charconv_output::put_2(LvalueRef::bind(out.as_pointer()), (text).clone())
        };
        text.delete();
    } else {
        {
            let mut i: i32 = 0;
            'loop_: while i < decimal.size {
                'for_body: {
                    if i == (exponent + 1) {
                        {
                            std___charconv_output::put_1(
                                LvalueRef::bind(out.as_pointer()),
                                '.' as i8,
                            )
                        };
                    }
                    ({
                        std___charconv_output::put_1(
                            LvalueRef::bind(out.as_pointer()),
                            decimal.digits[(i) as usize],
                        )
                    });
                }
                i.prefix_inc();
            }
        }
    }
    return { std___charconv_output::result(LvalueRef::bind(out.as_pointer())) };
}
pub fn __charconv_to_chars_151(
    mut first: Ptr<i8>,
    mut last: Ptr<i8>,
    value: f32,
    mut format: std_chars_format,
    mut precision: i32,
) -> std_to_chars_result {
    let value: Value<f32> = Rc::new(RefCell::new(value));
    let out: Value<std___charconv_output> = Rc::new(RefCell::new(std___charconv_output {
        first: (first).clone(),
        last: (last).clone(),
        failed: false,
    }));
    if {
        __charconv_put_special_141(
            LvalueRef::bind(out.as_pointer()),
            LvalueRef::bind(value.as_pointer()),
        )
    } {
        return { std___charconv_output::result(LvalueRef::bind(out.as_pointer())) };
    }
    if format == std_chars_format_hex {
        {
            __charconv_put_hex_145(
                LvalueRef::bind(out.as_pointer()),
                { *value.borrow() },
                precision,
            )
        };
        return { std___charconv_output::result(LvalueRef::bind(out.as_pointer())) };
    }
    if precision < 0 {
        precision = 6;
    };
    let mut letter: i8 = if format == std_chars_format_scientific {
        'e' as i8
    } else {
        if format == std_chars_format_fixed {
            'f' as i8
        } else {
            'g' as i8
        }
    };
    let mut zeros: i32 = 0;
    if precision > 1100 {
        zeros = if (letter as i32) == (('g' as i8) as i32) {
            0
        } else {
            precision - 1100
        };
        precision = 1100;
    }
    let mut size: i32 = {
        __charconv_print_135(Ptr::<i8>::null(), 0_usize, letter, precision, {
            (*value.borrow()) as f64
        })
    };
    let mut text: Ptr<i8> = Ptr::alloc_array(
        (0..((size + 1) as usize))
            .map(|_| 0_i8)
            .collect::<Box<[i8]>>(),
    );
    {
        __charconv_print_135((text).clone(), (size + 1) as usize, letter, precision, {
            (*value.borrow()) as f64
        })
    };
    let mut p: Ptr<i8> = (text).clone();
    'loop_: while (((p.read()) as i32) != (('\0' as i8) as i32))
        && ((zeros == 0) || (((p.read()) as i32) != (('e' as i8) as i32)))
    {
        'for_body: {
            {
                std___charconv_output::put_1(LvalueRef::bind(out.as_pointer()), p.read())
            };
        }
        p.prefix_inc();
    }
    'loop_: while (zeros > 0) && (!({ (*out.borrow()).failed })) {
        'for_body: {
            {
                std___charconv_output::put_1(LvalueRef::bind(out.as_pointer()), '0' as i8)
            };
        }
        zeros.prefix_dec();
    }
    ({ std___charconv_output::put_2(LvalueRef::bind(out.as_pointer()), (p).clone()) });
    text.delete();
    return { std___charconv_output::result(LvalueRef::bind(out.as_pointer())) };
}
pub fn __charconv_to_chars_152(
    mut first: Ptr<i8>,
    mut last: Ptr<i8>,
    value: f64,
    mut format: std_chars_format,
    mut precision: i32,
) -> std_to_chars_result {
    let value: Value<f64> = Rc::new(RefCell::new(value));
    let out: Value<std___charconv_output> = Rc::new(RefCell::new(std___charconv_output {
        first: (first).clone(),
        last: (last).clone(),
        failed: false,
    }));
    if {
        __charconv_put_special_142(
            LvalueRef::bind(out.as_pointer()),
            LvalueRef::bind(value.as_pointer()),
        )
    } {
        return { std___charconv_output::result(LvalueRef::bind(out.as_pointer())) };
    }
    if format == std_chars_format_hex {
        {
            __charconv_put_hex_146(
                LvalueRef::bind(out.as_pointer()),
                { *value.borrow() },
                precision,
            )
        };
        return { std___charconv_output::result(LvalueRef::bind(out.as_pointer())) };
    }
    if precision < 0 {
        precision = 6;
    };
    let mut letter: i8 = if format == std_chars_format_scientific {
        'e' as i8
    } else {
        if format == std_chars_format_fixed {
            'f' as i8
        } else {
            'g' as i8
        }
    };
    let mut zeros: i32 = 0;
    if precision > 1100 {
        zeros = if (letter as i32) == (('g' as i8) as i32) {
            0
        } else {
            precision - 1100
        };
        precision = 1100;
    }
    let mut size: i32 = {
        __charconv_print_135(Ptr::<i8>::null(), 0_usize, letter, precision, {
            (*value.borrow()) as f64
        })
    };
    let mut text: Ptr<i8> = Ptr::alloc_array(
        (0..((size + 1) as usize))
            .map(|_| 0_i8)
            .collect::<Box<[i8]>>(),
    );
    {
        __charconv_print_135((text).clone(), (size + 1) as usize, letter, precision, {
            (*value.borrow()) as f64
        })
    };
    let mut p: Ptr<i8> = (text).clone();
    'loop_: while (((p.read()) as i32) != (('\0' as i8) as i32))
        && ((zeros == 0) || (((p.read()) as i32) != (('e' as i8) as i32)))
    {
        'for_body: {
            {
                std___charconv_output::put_1(LvalueRef::bind(out.as_pointer()), p.read())
            };
        }
        p.prefix_inc();
    }
    'loop_: while (zeros > 0) && (!({ (*out.borrow()).failed })) {
        'for_body: {
            {
                std___charconv_output::put_1(LvalueRef::bind(out.as_pointer()), '0' as i8)
            };
        }
        zeros.prefix_dec();
    }
    ({ std___charconv_output::put_2(LvalueRef::bind(out.as_pointer()), (p).clone()) });
    text.delete();
    return { std___charconv_output::result(LvalueRef::bind(out.as_pointer())) };
}
pub fn __charconv_to_chars_153(
    mut first: Ptr<i8>,
    mut last: Ptr<i8>,
    value: f64,
    mut format: std_chars_format,
    mut precision: i32,
) -> std_to_chars_result {
    let value: Value<f64> = Rc::new(RefCell::new(value));
    let out: Value<std___charconv_output> = Rc::new(RefCell::new(std___charconv_output {
        first: (first).clone(),
        last: (last).clone(),
        failed: false,
    }));
    if {
        __charconv_put_special_143(
            LvalueRef::bind(out.as_pointer()),
            LvalueRef::bind(value.as_pointer()),
        )
    } {
        return { std___charconv_output::result(LvalueRef::bind(out.as_pointer())) };
    }
    if format == std_chars_format_hex {
        {
            __charconv_put_hex_147(
                LvalueRef::bind(out.as_pointer()),
                { *value.borrow() },
                precision,
            )
        };
        return { std___charconv_output::result(LvalueRef::bind(out.as_pointer())) };
    }
    if precision < 0 {
        precision = 6;
    };
    let mut letter: i8 = if format == std_chars_format_scientific {
        'e' as i8
    } else {
        if format == std_chars_format_fixed {
            'f' as i8
        } else {
            'g' as i8
        }
    };
    let mut zeros: i32 = 0;
    if precision > 1100 {
        zeros = if (letter as i32) == (('g' as i8) as i32) {
            0
        } else {
            precision - 1100
        };
        precision = 1100;
    }
    let mut size: i32 = {
        __charconv_print_136(Ptr::<i8>::null(), 0_usize, letter, precision, {
            (*value.borrow()) as f64
        })
    };
    let mut text: Ptr<i8> = Ptr::alloc_array(
        (0..((size + 1) as usize))
            .map(|_| 0_i8)
            .collect::<Box<[i8]>>(),
    );
    {
        __charconv_print_136((text).clone(), (size + 1) as usize, letter, precision, {
            (*value.borrow()) as f64
        })
    };
    let mut p: Ptr<i8> = (text).clone();
    'loop_: while (((p.read()) as i32) != (('\0' as i8) as i32))
        && ((zeros == 0) || (((p.read()) as i32) != (('e' as i8) as i32)))
    {
        'for_body: {
            {
                std___charconv_output::put_1(LvalueRef::bind(out.as_pointer()), p.read())
            };
        }
        p.prefix_inc();
    }
    'loop_: while (zeros > 0) && (!({ (*out.borrow()).failed })) {
        'for_body: {
            {
                std___charconv_output::put_1(LvalueRef::bind(out.as_pointer()), '0' as i8)
            };
        }
        zeros.prefix_dec();
    }
    ({ std___charconv_output::put_2(LvalueRef::bind(out.as_pointer()), (p).clone()) });
    text.delete();
    return { std___charconv_output::result(LvalueRef::bind(out.as_pointer())) };
}
pub fn to_chars_154(mut first: Ptr<i8>, mut last: Ptr<i8>, mut value: f32) -> std_to_chars_result {
    return { __charconv_to_chars_148(first, last, value, <std_chars_format>::default(), true) };
}
pub fn to_chars_155(
    mut first: Ptr<i8>,
    mut last: Ptr<i8>,
    mut value: f32,
    mut format: std_chars_format,
) -> std_to_chars_result {
    return { __charconv_to_chars_148(first, last, value, format, false) };
}
pub fn to_chars_156(
    mut first: Ptr<i8>,
    mut last: Ptr<i8>,
    mut value: f32,
    mut format: std_chars_format,
    mut precision: i32,
) -> std_to_chars_result {
    return { __charconv_to_chars_151(first, last, value, format, precision) };
}
pub fn to_chars_157(mut first: Ptr<i8>, mut last: Ptr<i8>, mut value: f64) -> std_to_chars_result {
    return { __charconv_to_chars_149(first, last, value, <std_chars_format>::default(), true) };
}
pub fn to_chars_158(
    mut first: Ptr<i8>,
    mut last: Ptr<i8>,
    mut value: f64,
    mut format: std_chars_format,
) -> std_to_chars_result {
    return { __charconv_to_chars_149(first, last, value, format, false) };
}
pub fn to_chars_159(
    mut first: Ptr<i8>,
    mut last: Ptr<i8>,
    mut value: f64,
    mut format: std_chars_format,
    mut precision: i32,
) -> std_to_chars_result {
    return { __charconv_to_chars_152(first, last, value, format, precision) };
}
pub fn to_chars_160(mut first: Ptr<i8>, mut last: Ptr<i8>, mut value: f64) -> std_to_chars_result {
    return { __charconv_to_chars_150(first, last, value, <std_chars_format>::default(), true) };
}
pub fn to_chars_161(
    mut first: Ptr<i8>,
    mut last: Ptr<i8>,
    mut value: f64,
    mut format: std_chars_format,
) -> std_to_chars_result {
    return { __charconv_to_chars_150(first, last, value, format, false) };
}
pub fn to_chars_162(
    mut first: Ptr<i8>,
    mut last: Ptr<i8>,
    mut value: f64,
    mut format: std_chars_format,
    mut precision: i32,
) -> std_to_chars_result {
    return { __charconv_to_chars_153(first, last, value, format, precision) };
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_monostate {}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[virtual_delete]
#[memberwise(copy_assign, move_assign)]
#[byte_size(40)]
pub struct std_format_error {
    #[offset(0)]
    #[byte_size(40)]
    pub __base: std_runtime_error,
}
impl std_format_error {
    const __VTABLE_0: std_exception_VTable = std_exception_VTable {
        __type: TypeInfo::of::<std_format_error>(c"St12format_error"),
        __cast: |__this, __type| {
            let __p = (__this)
                .derived_ptr::<std_runtime_error>(offset_of_field!(std_runtime_error, __base))
                .derived_ptr::<std_format_error>(offset_of_field!(std_format_error, __base));
            if __type == ::std::any::TypeId::of::<()>() {
                return Some(Box::new(__p.to_any().clone()));
            }
            if __type == ::std::any::TypeId::of::<std_format_error>() {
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
                .derived_ptr::<std_format_error>(offset_of_field!(std_format_error, __base));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
            __p.delete();
        },
        __destroy: |__this| {
            let __p = (__this)
                .derived_ptr::<std_runtime_error>(offset_of_field!(std_runtime_error, __base))
                .derived_ptr::<std_format_error>(offset_of_field!(std_format_error, __base));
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
impl std_format_error {
    fn delete_virtual(__p: Ptr<std_format_error>) {
        let __p = (__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base));
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl std_format_error {
    fn destroy_virtual(this: LvalueRef<std_format_error>) {
        let __p = this.as_pointer();
        let __p = (__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base));
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl std_format_error {
    pub fn constructor_1(this: Ptr<Self>, what: LvalueRef<Const<Vec<i8>>>) {
        let what = what.const_cast();
        std_runtime_error::constructor_1(field_ptr!(this, __base), LvalueRef::bind((what).clone()));
        field!(field!(field!(this, __base), __base), __vptr)
            .write(VPtr::new(&std_format_error::__VTABLE_0));
    }
    pub fn constructor_2(this: Ptr<Self>, mut what: Ptr<i8>) {
        std_runtime_error::constructor_2(field_ptr!(this, __base), (what).clone());
        field!(field!(field!(this, __base), __base), __vptr)
            .write(VPtr::new(&std_format_error::__VTABLE_0));
    }
    pub fn constructor_4(this: Ptr<Self>, _a0: LvalueRef<Const<std_format_error>>) {
        let _a0 = _a0.const_cast();
        std_runtime_error::constructor_3(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        field!(field!(field!(this, __base), __base), __vptr)
            .write(VPtr::new(&std_format_error::__VTABLE_0));
    }
    pub fn constructor_5(this: Ptr<Self>, _a0: RvalueRef<std_format_error>) {
        let _a0 = _a0.as_pointer();
        std_runtime_error::constructor_4(
            field_ptr!(this, __base),
            RvalueRef::bind(field_ptr!(_a0, __base)),
        );
        field!(field!(field!(this, __base), __base), __vptr)
            .write(VPtr::new(&std_format_error::__VTABLE_0));
    }
}
pub fn __throw_format_error_163(mut what: Ptr<i8>) {
    ::libcc2rs::throw(
        {
            let __p = Ptr::alloc(<std_format_error as ZeroInitialization>::zero_init());
            std_format_error::constructor_2(__p.clone(), (what).clone());
            __p
        },
        "format_error",
        [
            ("St12format_error", |__p| Box::new(__p)),
            ("St13runtime_error", |__p| {
                Box::new((__p).map_non_null(|__p| field_ptr!(__p, __base)))
            }),
            ("St9exception", |__p| {
                Box::new((__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base)))
            }),
        ],
    );
}
#[derive(TypeTraits, CppRecord, Destructible, TriviallyDestructible)]
#[byte_size(32)]
pub struct std_basic_format_parse_context_char_ {
    #[offset(0)]
    #[byte_size(8)]
    _M_begin: Ptr<i8>,
    #[offset(8)]
    #[byte_size(8)]
    _M_end: Ptr<i8>,
    #[offset(16)]
    _M_next: usize,
    #[offset(24)]
    _M_indexing: i32,
}
impl std_basic_format_parse_context_char_ {
    pub fn constructor_1(
        this: Ptr<Self>,
        format: std_basic_string_view_char__std_char_traits_char__,
        mut _a1: usize,
    ) {
        let format: Value<std_basic_string_view_char__std_char_traits_char__> =
            Rc::new(RefCell::new(format));
        field!(this, _M_begin).write({
            std_basic_string_view_char__std_char_traits_char__::begin(LvalueRef::bind(
                format.as_pointer(),
            ))
        });
        field!(this, _M_end).write({
            std_basic_string_view_char__std_char_traits_char__::end(LvalueRef::bind(
                format.as_pointer(),
            ))
        });
        field!(this, _M_next).write(0_usize);
        field!(this, _M_indexing).write(0);
    }
    pub fn begin(this: LvalueRef<Const<Self>>) -> Ptr<i8> {
        let this = this.const_cast();
        return field!(this, _M_begin).cloned();
    }
    pub fn end(this: LvalueRef<Const<Self>>) -> Ptr<i8> {
        let this = this.const_cast();
        return field!(this, _M_end).cloned();
    }
    pub fn advance_to(this: LvalueRef<Self>, mut it: Ptr<i8>) {
        let this = this.as_pointer();
        field!(this, _M_begin).write((it).clone());
    }
    pub fn next_arg_id(this: LvalueRef<Self>) -> usize {
        let this = this.as_pointer();
        {
            std_basic_format_parse_context_char_::_M_set_indexing(LvalueRef::bind(this.clone()), 1)
        };
        return field!(this, _M_next).with_mut(|__v| __v.postfix_inc());
    }
    pub fn check_arg_id(this: LvalueRef<Self>, mut _a0: usize) {
        let this = this.as_pointer();
        {
            std_basic_format_parse_context_char_::_M_set_indexing(LvalueRef::bind(this.clone()), 2)
        };
    }
    fn _M_set_indexing(this: LvalueRef<Self>, mut indexing: i32) {
        let this = this.as_pointer();
        if (field!(this, _M_indexing).read() != 0) && (field!(this, _M_indexing).read() != indexing)
        {
            {
                __throw_format_error_163(Ptr::<i8>::from_string_literal(
                    b"format error: conflicting indexing style in format string",
                ))
            };
        }
        field!(this, _M_indexing).write(indexing);
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(40)]
pub struct std_formatter_bool__char_ {
    #[offset(0)]
    #[byte_size(40)]
    pub __base: std___format___integer_formatter_char___s__,
}
impl std_formatter_bool__char_ {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn format_1_class_std_back_insert_iterator_class_std_basic_string_char___(
        this: LvalueRef<Const<Self>>,
        mut value: bool,
        context: LvalueRef<std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_ >,
    ) -> std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___
    {
        let this = this.const_cast();
        let context = context.as_pointer();
        if ((field!(field!(field!(this, __base), _M_spec), type_).read() as i32)
            != (('s' as i8) as i32))
            && ((field!(field!(field!(this, __base), _M_spec), type_).read() as i32) != 0)
        {
            return {
                std___format___integer_formatter_char___s__::_M_format_value_6_unsigned_int_class_std_back_insert_iterator_class_std_basic_string_char___ ( LvalueRef::bind(field_ptr!(this , __base) ) ,   value as u32   , LvalueRef ::bind ( (context ).clone() ) , )
            };
        }
        if field!(field!(field!(this, __base), _M_spec), localized).read() {
            object!(loc, std_locale, |loc| ({
                std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_::locale ( LvalueRef::bind((context ).clone()) , loc.clone() , )
            }));
            let punct: Ptr<std_numpunct_char_> =
                ({ use_facet_38(LvalueRef::bind(loc.as_pointer())) }).const_cast();
            object!(text, Vec<i8>, |text| if value {
                {
                    std_numpunct_char_::truename(LvalueRef::bind((punct).clone()), text.clone())
                };
            } else {
                {
                    std_numpunct_char_::falsename(LvalueRef::bind((punct).clone()), text.clone())
                };
            });
            return {
                std___format___integer_formatter_char___s__::_M_format_text_3_class_std_back_insert_iterator_class_std_basic_string_char___ ( LvalueRef::bind(field_ptr!(this , __base) ) ,   { basic_string_convert_164 ( LvalueRef ::bind ( text .as_pointer() ) , ) }   , LvalueRef ::bind ( (context ).clone() ) , )
            };
        }
        object!(
            name,
            std_basic_string_view_char__std_char_traits_char__::constructor_4(if value {
                Ptr::<i8>::from_string_literal(b"true")
            } else {
                Ptr::<i8>::from_string_literal(b"false")
            })
        );
        object!(text, Vec<i8>, |text| {
            temporary!(__tmp_107: Value<CxxAllocator<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                temporary!(__tmp_107 = Rc::new(RefCell::new(CxxAllocator::zero_init())));
                basic_string_construct_165(
                    text.clone(),
                    {
                        std_basic_string_view_char__std_char_traits_char__::begin(LvalueRef::bind(
                            name.as_pointer(),
                        ))
                    },
                    {
                        std_basic_string_view_char__std_char_traits_char__::end(LvalueRef::bind(
                            name.as_pointer(),
                        ))
                    },
                    LvalueRef::bind(__tmp_107.as_pointer()),
                )
            }
        });
        return {
            std___format___integer_formatter_char___s__::_M_format_text_3_class_std_back_insert_iterator_class_std_basic_string_char___ ( LvalueRef::bind(field_ptr!(this , __base) ) ,   { basic_string_convert_164 ( LvalueRef ::bind ( text .as_pointer() ) , ) }   , LvalueRef ::bind ( (context ).clone() ) , )
        };
    }
}
impl Default for std_formatter_bool__char_ {
    fn default() -> Self {
        {
            std_formatter_bool__char_ {
                __base: <std___format___integer_formatter_char___s__>::default(),
            }
        }
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(40)]
pub struct std_formatter_char__char_ {
    #[offset(0)]
    #[byte_size(40)]
    pub __base: std___format___integer_formatter_char___c__,
}
impl std_formatter_char__char_ {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn format_1_class_std_back_insert_iterator_class_std_basic_string_char___(
        this: LvalueRef<Const<Self>>,
        mut c: i8,
        context: LvalueRef<std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_ >,
    ) -> std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___
    {
        let this = this.const_cast();
        let context = context.as_pointer();
        if ((field!(field!(field!(this, __base), _M_spec), type_).read() as i32)
            == (('c' as i8) as i32))
            || ((field!(field!(field!(this, __base), _M_spec), type_).read() as i32)
                == (('?' as i8) as i32))
            || ((field!(field!(field!(this, __base), _M_spec), type_).read() as i32) == 0)
        {
            return {
                std___format___integer_formatter_char___c__::_M_format_char_4_class_std_back_insert_iterator_class_std_basic_string_char___ ( LvalueRef::bind(field_ptr!(this , __base) ) , c , LvalueRef ::bind ( (context ).clone() ) , )
            };
        }
        return {
            std___format___integer_formatter_char___c__::_M_format_value_6_unsigned_char_class_std_back_insert_iterator_class_std_basic_string_char___ ( LvalueRef::bind(field_ptr!(this , __base) ) ,   c as u8   , LvalueRef ::bind ( (context ).clone() ) , )
        };
    }
}
impl Default for std_formatter_char__char_ {
    fn default() -> Self {
        {
            std_formatter_char__char_ {
                __base: <std___format___integer_formatter_char___c__>::default(),
            }
        }
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(40)]
pub struct std_formatter___int128__char_ {
    #[offset(0)]
    #[byte_size(40)]
    pub __base: std___format___integer_formatter_char___d__,
}
impl std_formatter___int128__char_ {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn format_1_class_std_back_insert_iterator_class_std_basic_string_char___(
        this: LvalueRef<Const<Self>>,
        mut value: i128,
        context: LvalueRef<std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_ >,
    ) -> std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___
    {
        let this = this.const_cast();
        let context = context.as_pointer();
        return {
            std___format___integer_formatter_char___d__::_M_format_value_6___int128_class_std_back_insert_iterator_class_std_basic_string_char___ ( LvalueRef::bind(field_ptr!(this , __base) ) , value , LvalueRef ::bind ( (context ).clone() ) , )
        };
    }
}
impl Default for std_formatter___int128__char_ {
    fn default() -> Self {
        {
            std_formatter___int128__char_ {
                __base: <std___format___integer_formatter_char___d__>::default(),
            }
        }
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(40)]
pub struct std_formatter_unsigned___int128__char_ {
    #[offset(0)]
    #[byte_size(40)]
    pub __base: std___format___integer_formatter_char___d__,
}
impl std_formatter_unsigned___int128__char_ {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn format_1_class_std_back_insert_iterator_class_std_basic_string_char___(
        this: LvalueRef<Const<Self>>,
        mut value: u128,
        context: LvalueRef<std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_ >,
    ) -> std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___
    {
        let this = this.const_cast();
        let context = context.as_pointer();
        return {
            std___format___integer_formatter_char___d__::_M_format_value_6_unsigned___int128_class_std_back_insert_iterator_class_std_basic_string_char___ ( LvalueRef::bind(field_ptr!(this , __base) ) , value , LvalueRef ::bind ( (context ).clone() ) , )
        };
    }
}
impl Default for std_formatter_unsigned___int128__char_ {
    fn default() -> Self {
        {
            std_formatter_unsigned___int128__char_ {
                __base: <std___format___integer_formatter_char___d__>::default(),
            }
        }
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(40)]
pub struct std_formatter_float__char_ {
    #[offset(0)]
    #[byte_size(40)]
    pub __base: std___format___float_formatter_char_,
}
impl std_formatter_float__char_ {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn format_1_class_std_back_insert_iterator_class_std_basic_string_char___(
        this: LvalueRef<Const<Self>>,
        mut value: f32,
        context: LvalueRef<std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_ >,
    ) -> std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___
    {
        let this = this.const_cast();
        let context = context.as_pointer();
        return {
            std___format___float_formatter_char_::_M_format_value_2_float_class_std_back_insert_iterator_class_std_basic_string_char___ ( LvalueRef::bind(field_ptr!(this , __base) ) , value , LvalueRef ::bind ( (context ).clone() ) , )
        };
    }
}
impl Default for std_formatter_float__char_ {
    fn default() -> Self {
        {
            std_formatter_float__char_ {
                __base: <std___format___float_formatter_char_>::default(),
            }
        }
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(40)]
pub struct std_formatter_double__char_ {
    #[offset(0)]
    #[byte_size(40)]
    pub __base: std___format___float_formatter_char_,
}
impl std_formatter_double__char_ {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn format_1_class_std_back_insert_iterator_class_std_basic_string_char___(
        this: LvalueRef<Const<Self>>,
        mut value: f64,
        context: LvalueRef<std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_ >,
    ) -> std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___
    {
        let this = this.const_cast();
        let context = context.as_pointer();
        return {
            std___format___float_formatter_char_::_M_format_value_2_double_class_std_back_insert_iterator_class_std_basic_string_char___ ( LvalueRef::bind(field_ptr!(this , __base) ) , value , LvalueRef ::bind ( (context ).clone() ) , )
        };
    }
}
impl Default for std_formatter_double__char_ {
    fn default() -> Self {
        {
            std_formatter_double__char_ {
                __base: <std___format___float_formatter_char_>::default(),
            }
        }
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(40)]
pub struct std_formatter_long_double__char_ {
    #[offset(0)]
    #[byte_size(40)]
    pub __base: std___format___float_formatter_char_,
}
impl std_formatter_long_double__char_ {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn format_1_class_std_back_insert_iterator_class_std_basic_string_char___(
        this: LvalueRef<Const<Self>>,
        mut value: f64,
        context: LvalueRef<std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_ >,
    ) -> std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___
    {
        let this = this.const_cast();
        let context = context.as_pointer();
        return {
            std___format___float_formatter_char_::_M_format_value_2_long_double_class_std_back_insert_iterator_class_std_basic_string_char___ ( LvalueRef::bind(field_ptr!(this , __base) ) , value , LvalueRef ::bind ( (context ).clone() ) , )
        };
    }
}
impl Default for std_formatter_long_double__char_ {
    fn default() -> Self {
        {
            std_formatter_long_double__char_ {
                __base: <std___format___float_formatter_char_>::default(),
            }
        }
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(40)]
pub struct std_formatter_std_basic_string_view_char__std_char_traits_char____char_ {
    #[offset(0)]
    #[byte_size(40)]
    pub __base: std___format___string_formatter_char_,
}
impl std_formatter_std_basic_string_view_char__std_char_traits_char____char_ {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn format_1_class_std_back_insert_iterator_class_std_basic_string_char___(
        this: LvalueRef<Const<Self>>,
        text: std_basic_string_view_char__std_char_traits_char__,
        context: LvalueRef<std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_ >,
    ) -> std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___
    {
        let this = this.const_cast();
        let context = context.as_pointer();
        let text: Value<std_basic_string_view_char__std_char_traits_char__> =
            Rc::new(RefCell::new(text));
        return {
            std___format___string_formatter_char_::format_3_class_std_back_insert_iterator_class_std_basic_string_char___ ( LvalueRef::bind(field_ptr!(this , __base) ) , { let __v: Value<std_basic_string_view_char__std_char_traits_char__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std_basic_string_view_char__std_char_traits_char__::constructor_3(__v.as_pointer(),   { std_basic_string_view_char__std_char_traits_char__::data ( LvalueRef::bind(text .as_pointer() ) , ) }   ,   { std_basic_string_view_char__std_char_traits_char__::size ( LvalueRef::bind(text .as_pointer() ) , ) }   ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } , LvalueRef ::bind ( (context ).clone() ) , )
        };
    }
}
impl Default for std_formatter_std_basic_string_view_char__std_char_traits_char____char_ {
    fn default() -> Self {
        {
            std_formatter_std_basic_string_view_char__std_char_traits_char____char_ {
                __base: <std___format___string_formatter_char_>::default(),
            }
        }
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(40)]
pub struct std_formatter_const_void_ptr__char_ {
    #[offset(0)]
    #[byte_size(40)]
    _M_spec: std___format___spec,
}
impl std_formatter_const_void_ptr__char_ {
    pub fn parse(
        this: LvalueRef<Self>,
        context: LvalueRef<std_basic_format_parse_context_char_>,
    ) -> Ptr<i8> {
        let this = this.as_pointer();
        let context = context.as_pointer();
        object!(
            parser,
            std___format___spec_parser_char_::constructor_1(LvalueRef::bind((context).clone()))
        );
        {
            std___format___spec_parser_char_::fill_and_align(LvalueRef::bind(parser.as_pointer()))
        };
        let __rhs = {
            std___format___spec_parser_char_::flag(LvalueRef::bind(parser.as_pointer()), '0' as i8)
        };
        (*parser.borrow_mut()).spec.zero = __rhs;
        {
            std___format___spec_parser_char_::width(LvalueRef::bind(parser.as_pointer()))
        };
        {
            std___format___spec_parser_char_::type_(
                LvalueRef::bind(parser.as_pointer()),
                Ptr::<i8>::from_string_literal(b"pP"),
            )
        };
        field!(this, _M_spec).write({ (*parser.borrow()).spec });
        return { (*parser.borrow()).first.clone() };
    }
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn format_2_class_std_back_insert_iterator_class_std_basic_string_char___(
        this: LvalueRef<Const<Self>>,
        mut pointer: AnyPtr,
        context: LvalueRef<std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_ >,
    ) -> std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___
    {
        let this = this.const_cast();
        let context = context.as_pointer();
        let buffer: Value<Box<[i8]>> =
            Rc::new(RefCell::new((0..18).map(|_| 0_i8).collect::<Box<[i8]>>()));
        let mut end: Ptr<i8> = buffer
            .decay()
            .offset((::std::mem::size_of::<[i8; 18]>()) as isize);
        let mut begin: Ptr<i8> = {
            __write_digits_166(
                (end).clone(),
                (pointer.to_int() as u64) as u128,
                16_u32,
                (field!(field!(this, _M_spec), type_).read() as i32) == (('P' as i8) as i32),
            )
        };
        (*begin.prefix_dec()).write(
            if (field!(field!(this, _M_spec), type_).read() as i32) == (('P' as i8) as i32) {
                'X' as i8
            } else {
                'x' as i8
            },
        );
        (*begin.prefix_dec()).write('0' as i8);
        return {
            __write_number_167(
                {
                    let __v: Value<std_basic_string_view_char__std_char_traits_char__> =
                        Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                    std_basic_string_view_char__std_char_traits_char__::constructor_3(
                        __v.as_pointer(),
                        (begin).clone(),
                        (((end).clone() - (begin).clone()) as i64) as usize,
                    );
                    Rc::try_unwrap(__v).ok().unwrap().into_inner()
                },
                2_usize,
                true,
                LvalueRef::bind((context).clone()),
                LvalueRef::bind(field_ptr!(this, _M_spec)),
            )
        };
    }
}
impl Default for std_formatter_const_void_ptr__char_ {
    fn default() -> Self {
        {
            std_formatter_const_void_ptr__char_ {
                _M_spec: <std___format___spec>::default(),
            }
        }
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(16)]
pub struct std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char____char___handle { #[offset(0)] #[byte_size(8)] _M_object : AnyPtr , #[offset(8)] #[byte_size(8)] _M_format : FnPtr<fn(LvalueRef<std_basic_format_parse_context_char_ >,LvalueRef<std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_ >,AnyPtr ,)> , }
impl std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char____char___handle { pub fn format ( this: LvalueRef<Const<Self>> , parse: LvalueRef<std_basic_format_parse_context_char_ >, context: LvalueRef<std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_ >, ) { let this = this.const_cast(); let parse = parse.as_pointer(); let context = context.as_pointer();   { field!(this , _M_format).cloned() .call ( LvalueRef ::bind ( (parse ).clone() ) , LvalueRef ::bind ( (context ).clone() ) , field!(this , _M_object).cloned() , ) }   ;
} pub  fn constructor_1(this: Ptr<Self>, ) { this.write(<Self as Default>::default()); } }
impl Default for std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char____char___handle { fn default() -> Self { { std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char____char___handle { _M_object : AnyPtr::default() , _M_format : FnPtr::<fn(LvalueRef<std_basic_format_parse_context_char_ >,LvalueRef<std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_ >,AnyPtr ,)>::null() , } } } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(112)]
pub struct std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ { #[offset(0)] #[byte_size(4)] _M_kind : std___format___kind , #[offset(4)] _M_char : i8 , #[offset(16)] _M_signed : i128 , #[offset(32)] _M_unsigned : u128 , #[offset(48)] #[byte_size(16)] _M_real : f64 , #[offset(64)] #[byte_size(16)] _M_text : std_basic_string_view_char__std_char_traits_char__ , #[offset(80)] #[byte_size(8)] _M_pointer : AnyPtr , #[offset(88)] #[byte_size(16)] _M_handle : std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char____char___handle , }
impl std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ { pub  fn constructor_1(this: Ptr<Self>, ) { this.write(<Self as Default>::default()); } pub fn _M_format ( this: LvalueRef<Const<Self>> , parse: LvalueRef<std_basic_format_parse_context_char_ >, context: LvalueRef<std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_ >, ) { let this = this.const_cast(); let parse = parse.as_pointer(); let context = context.as_pointer(); ;
;
switch! ( match field!(this , _M_kind).read() { __v if __v == std___format___kind_none  => {   { __invalid_arg_id_168 ( ) }   ;
}, __v if __v == std___format___kind_boolean  => {   { std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__::_S_format_6__Bool (   field!(this , _M_unsigned).read() != 0_u128   , LvalueRef ::bind ( (parse ).clone() ) , LvalueRef ::bind ( (context ).clone() ) , ) }   ;
return ;
;
}, __v if __v == std___format___kind_character  => {   { std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__::_S_format_6_char ( field!(this , _M_char).read() , LvalueRef ::bind ( (parse ).clone() ) , LvalueRef ::bind ( (context ).clone() ) , ) }   ;
return ;
;
}, __v if __v == std___format___kind_integer || __v == std___format___kind_long_integer || __v == std___format___kind_widest_integer  => {   { std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__::_S_format_6___int128 ( field!(this , _M_signed).read() , LvalueRef ::bind ( (parse ).clone() ) , LvalueRef ::bind ( (context ).clone() ) , ) }   ;
return ;
;
}, __v if __v == std___format___kind_unsigned_integer || __v == std___format___kind_unsigned_long_integer || __v == std___format___kind_unsigned_widest_integer  => {   { std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__::_S_format_6_unsigned___int128 ( field!(this , _M_unsigned).read() , LvalueRef ::bind ( (parse ).clone() ) , LvalueRef ::bind ( (context ).clone() ) , ) }   ;
return ;
;
}, __v if __v == std___format___kind_single  => {   { std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__::_S_format_6_float (   field!(this , _M_real).read() as f32   , LvalueRef ::bind ( (parse ).clone() ) , LvalueRef ::bind ( (context ).clone() ) , ) }   ;
return ;
;
}, __v if __v == std___format___kind_real  => {   { std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__::_S_format_6_double ( field!(this , _M_real).read() , LvalueRef ::bind ( (parse ).clone() ) , LvalueRef ::bind ( (context ).clone() ) , ) }   ;
return ;
;
}, __v if __v == std___format___kind_long_real  => {   { std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__::_S_format_6_long_double ( field!(this , _M_real).read() , LvalueRef ::bind ( (parse ).clone() ) , LvalueRef ::bind ( (context ).clone() ) , ) }   ;
return ;
;
}, __v if __v == std___format___kind_c_string || __v == std___format___kind_string  => {   { std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__::_S_format_6_class_std_basic_string_view_char_ ( field!(this , _M_text).cloned() , LvalueRef ::bind ( (parse ).clone() ) , LvalueRef ::bind ( (context ).clone() ) , ) }   ;
return ;
;
}, __v if __v == std___format___kind_pointer  => {   { std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__::_S_format_6_const_void_ptr ( field!(this , _M_pointer).cloned() , LvalueRef ::bind ( (parse ).clone() ) , LvalueRef ::bind ( (context ).clone() ) , ) }   ;
return ;
;
}, __v if __v == std___format___kind_handle  => {   { std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char____char___handle::format ( LvalueRef::bind(field_ptr!(this , _M_handle) ) , LvalueRef ::bind ( (parse ).clone() ) , LvalueRef ::bind ( (context ).clone() ) , ) }   ;
},  _ => {} } ) ;
} pub fn _S_make_3_int ( value: LvalueRef<i32 >, ) -> std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ { let value = value.as_pointer(); ;
;
;
;
let mut arg : std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ = <std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ >::default() ;
;
;
{ { { { { arg . _M_kind = if   ::std::mem::size_of::<i32>() <= ::std::mem::size_of::<i32>()   { std___format___kind_integer } else { if   ::std::mem::size_of::<i32>() <= ::std::mem::size_of::<i64>()   { std___format___kind_long_integer } else { std___format___kind_widest_integer } } ;
arg . _M_signed =   (value.read()) as i128   ;
} } } } } return arg ;
} pub fn _S_make_3_const_chararr2arr ( value : Ptr< i8 > , ) -> std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ { ;
;
;
;
let mut arg : std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ = <std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ >::default() ;
;
;
{ { { { { { { { arg . _M_kind = std___format___kind_c_string ;
arg . _M_text = { let __v: Value<std_basic_string_view_char__std_char_traits_char__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std_basic_string_view_char__std_char_traits_char__::constructor_4(__v.as_pointer(), (value ).clone() ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} } } } } } } } return arg ;
} pub fn _M_visit_4_class__lambda_at_format_1314_23_ ( this: LvalueRef<Const<Self>> , visitor: RvalueRef<FnPtr<Generic> >, ) -> usize { let this = this.const_cast(); let visitor = visitor.as_pointer(); ;
;
'switch: { match { field!(this , _M_kind).read()  } { __v if __v == std___format___kind_none  => { break 'switch ;
}, __v if __v == std___format___kind_boolean  => { return   { ({ ( *visitor.upgrade().deref()  ).clone() }) .spec::<fn(bool ,) -> usize >(0) .call (   field!(this , _M_unsigned).read() != 0_u128   , ) }   ;
}, __v if __v == std___format___kind_character  => { return   { ({ ( *visitor.upgrade().deref()  ).clone() }) .spec::<fn(i8 ,) -> usize >(1) .call ( field!(this , _M_char).read() , ) }   ;
}, __v if __v == std___format___kind_integer  => { return   { ({ ( *visitor.upgrade().deref()  ).clone() }) .spec::<fn(i32 ,) -> usize >(2) .call (   field!(this , _M_signed).read() as i32   , ) }   ;
}, __v if __v == std___format___kind_unsigned_integer  => { return   { ({ ( *visitor.upgrade().deref()  ).clone() }) .spec::<fn(u32 ,) -> usize >(3) .call (   field!(this , _M_unsigned).read() as u32   , ) }   ;
}, __v if __v == std___format___kind_long_integer  => { return   { ({ ( *visitor.upgrade().deref()  ).clone() }) .spec::<fn(i64 ,) -> usize >(4) .call (   field!(this , _M_signed).read() as i64   , ) }   ;
}, __v if __v == std___format___kind_unsigned_long_integer  => { return   { ({ ( *visitor.upgrade().deref()  ).clone() }) .spec::<fn(u64 ,) -> usize >(5) .call (   field!(this , _M_unsigned).read() as u64   , ) }   ;
}, __v if __v == std___format___kind_widest_integer  => { return   { ({ ( *visitor.upgrade().deref()  ).clone() }) .spec::<fn(i128 ,) -> usize >(6) .call ( field!(this , _M_signed).read() , ) }   ;
}, __v if __v == std___format___kind_unsigned_widest_integer  => { return   { ({ ( *visitor.upgrade().deref()  ).clone() }) .spec::<fn(u128 ,) -> usize >(7) .call ( field!(this , _M_unsigned).read() , ) }   ;
}, __v if __v == std___format___kind_single  => { return   { ({ ( *visitor.upgrade().deref()  ).clone() }) .spec::<fn(f32 ,) -> usize >(8) .call (   field!(this , _M_real).read() as f32   , ) }   ;
}, __v if __v == std___format___kind_real  => { return   { ({ ( *visitor.upgrade().deref()  ).clone() }) .spec::<fn(f64 ,) -> usize >(9) .call ( field!(this , _M_real).read() , ) }   ;
}, __v if __v == std___format___kind_long_real  => { return   { ({ ( *visitor.upgrade().deref()  ).clone() }) .spec::<fn(f64 ,) -> usize >(10) .call ( field!(this , _M_real).read() , ) }   ;
}, __v if __v == std___format___kind_c_string  => { return   { ({ ( *visitor.upgrade().deref()  ).clone() }) .spec::<fn(Ptr< i8 > ,) -> usize >(11) .call (   { std_basic_string_view_char__std_char_traits_char__::data ( LvalueRef::bind(field_ptr!(this , _M_text) ) , ) }   , ) }   ;
}, __v if __v == std___format___kind_string  => { return   { ({ ( *visitor.upgrade().deref()  ).clone() }) .spec::<fn(std_basic_string_view_char__std_char_traits_char__ ,) -> usize >(12) .call ( field!(this , _M_text).cloned() , ) }   ;
}, __v if __v == std___format___kind_pointer  => { return   { ({ ( *visitor.upgrade().deref()  ).clone() }) .spec::<fn(AnyPtr ,) -> usize >(13) .call ( field!(this , _M_pointer).cloned() , ) }   ;
}, __v if __v == std___format___kind_handle  => { return   { ({ ( *visitor.upgrade().deref()  ).clone() }) .spec::<fn(std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char____char___handle ,) -> usize >(14) .call ( field!(this , _M_handle).cloned() , ) }   ;
},  _ => {} } } ;
return   { ({ ( *visitor.upgrade().deref()  ).clone() }) .spec::<fn(std_monostate ,) -> usize >(15) .call ( <std_monostate >::default() , ) }   ;
} fn _S_format_6__Bool ( mut value : bool , parse: LvalueRef<std_basic_format_parse_context_char_ >, context: LvalueRef<std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_ >, ) { let parse = parse.as_pointer(); let context = context.as_pointer(); let formatter : Value<std_formatter_bool__char_ > = Rc::new(RefCell::new(<std_formatter_bool__char_ >::default() )) ;
;
;
  { std_basic_format_parse_context_char_::advance_to ( LvalueRef::bind((parse ).clone()) ,   { std___format___integer_formatter_char___s__::parse ( LvalueRef::bind(field_ptr!(formatter .as_pointer() , __base) ) , LvalueRef ::bind ( (parse ).clone() ) , ) }   , ) }   ;
  { std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_::advance_to ( LvalueRef::bind((context ).clone()) ,   { std_formatter_bool__char_::format_1_class_std_back_insert_iterator_class_std_basic_string_char___ ( LvalueRef::bind(formatter .as_pointer() ) , value , LvalueRef ::bind ( (context ).clone() ) , ) }   , ) }   ;
} fn _S_format_6_char ( mut value : i8 , parse: LvalueRef<std_basic_format_parse_context_char_ >, context: LvalueRef<std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_ >, ) { let parse = parse.as_pointer(); let context = context.as_pointer(); let formatter : Value<std_formatter_char__char_ > = Rc::new(RefCell::new(<std_formatter_char__char_ >::default() )) ;
;
;
  { std_basic_format_parse_context_char_::advance_to ( LvalueRef::bind((parse ).clone()) ,   { std___format___integer_formatter_char___c__::parse ( LvalueRef::bind(field_ptr!(formatter .as_pointer() , __base) ) , LvalueRef ::bind ( (parse ).clone() ) , ) }   , ) }   ;
  { std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_::advance_to ( LvalueRef::bind((context ).clone()) ,   { std_formatter_char__char_::format_1_class_std_back_insert_iterator_class_std_basic_string_char___ ( LvalueRef::bind(formatter .as_pointer() ) , value , LvalueRef ::bind ( (context ).clone() ) , ) }   , ) }   ;
} fn _S_format_6___int128 ( mut value : i128 , parse: LvalueRef<std_basic_format_parse_context_char_ >, context: LvalueRef<std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_ >, ) { let parse = parse.as_pointer(); let context = context.as_pointer(); let formatter : Value<std_formatter___int128__char_ > = Rc::new(RefCell::new(<std_formatter___int128__char_ >::default() )) ;
;
;
  { std_basic_format_parse_context_char_::advance_to ( LvalueRef::bind((parse ).clone()) ,   { std___format___integer_formatter_char___d__::parse ( LvalueRef::bind(field_ptr!(formatter .as_pointer() , __base) ) , LvalueRef ::bind ( (parse ).clone() ) , ) }   , ) }   ;
  { std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_::advance_to ( LvalueRef::bind((context ).clone()) ,   { std_formatter___int128__char_::format_1_class_std_back_insert_iterator_class_std_basic_string_char___ ( LvalueRef::bind(formatter .as_pointer() ) , value , LvalueRef ::bind ( (context ).clone() ) , ) }   , ) }   ;
} fn _S_format_6_unsigned___int128 ( mut value : u128 , parse: LvalueRef<std_basic_format_parse_context_char_ >, context: LvalueRef<std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_ >, ) { let parse = parse.as_pointer(); let context = context.as_pointer(); let formatter : Value<std_formatter_unsigned___int128__char_ > = Rc::new(RefCell::new(<std_formatter_unsigned___int128__char_ >::default() )) ;
;
;
  { std_basic_format_parse_context_char_::advance_to ( LvalueRef::bind((parse ).clone()) ,   { std___format___integer_formatter_char___d__::parse ( LvalueRef::bind(field_ptr!(formatter .as_pointer() , __base) ) , LvalueRef ::bind ( (parse ).clone() ) , ) }   , ) }   ;
  { std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_::advance_to ( LvalueRef::bind((context ).clone()) ,   { std_formatter_unsigned___int128__char_::format_1_class_std_back_insert_iterator_class_std_basic_string_char___ ( LvalueRef::bind(formatter .as_pointer() ) , value , LvalueRef ::bind ( (context ).clone() ) , ) }   , ) }   ;
} fn _S_format_6_float ( mut value : f32 , parse: LvalueRef<std_basic_format_parse_context_char_ >, context: LvalueRef<std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_ >, ) { let parse = parse.as_pointer(); let context = context.as_pointer(); let formatter : Value<std_formatter_float__char_ > = Rc::new(RefCell::new(<std_formatter_float__char_ >::default() )) ;
;
;
  { std_basic_format_parse_context_char_::advance_to ( LvalueRef::bind((parse ).clone()) ,   { std___format___float_formatter_char_::parse ( LvalueRef::bind(field_ptr!(formatter .as_pointer() , __base) ) , LvalueRef ::bind ( (parse ).clone() ) , ) }   , ) }   ;
  { std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_::advance_to ( LvalueRef::bind((context ).clone()) ,   { std_formatter_float__char_::format_1_class_std_back_insert_iterator_class_std_basic_string_char___ ( LvalueRef::bind(formatter .as_pointer() ) , value , LvalueRef ::bind ( (context ).clone() ) , ) }   , ) }   ;
} fn _S_format_6_double ( mut value : f64 , parse: LvalueRef<std_basic_format_parse_context_char_ >, context: LvalueRef<std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_ >, ) { let parse = parse.as_pointer(); let context = context.as_pointer(); let formatter : Value<std_formatter_double__char_ > = Rc::new(RefCell::new(<std_formatter_double__char_ >::default() )) ;
;
;
  { std_basic_format_parse_context_char_::advance_to ( LvalueRef::bind((parse ).clone()) ,   { std___format___float_formatter_char_::parse ( LvalueRef::bind(field_ptr!(formatter .as_pointer() , __base) ) , LvalueRef ::bind ( (parse ).clone() ) , ) }   , ) }   ;
  { std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_::advance_to ( LvalueRef::bind((context ).clone()) ,   { std_formatter_double__char_::format_1_class_std_back_insert_iterator_class_std_basic_string_char___ ( LvalueRef::bind(formatter .as_pointer() ) , value , LvalueRef ::bind ( (context ).clone() ) , ) }   , ) }   ;
} fn _S_format_6_long_double ( mut value : f64 , parse: LvalueRef<std_basic_format_parse_context_char_ >, context: LvalueRef<std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_ >, ) { let parse = parse.as_pointer(); let context = context.as_pointer(); let formatter : Value<std_formatter_long_double__char_ > = Rc::new(RefCell::new(<std_formatter_long_double__char_ >::default() )) ;
;
;
  { std_basic_format_parse_context_char_::advance_to ( LvalueRef::bind((parse ).clone()) ,   { std___format___float_formatter_char_::parse ( LvalueRef::bind(field_ptr!(formatter .as_pointer() , __base) ) , LvalueRef ::bind ( (parse ).clone() ) , ) }   , ) }   ;
  { std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_::advance_to ( LvalueRef::bind((context ).clone()) ,   { std_formatter_long_double__char_::format_1_class_std_back_insert_iterator_class_std_basic_string_char___ ( LvalueRef::bind(formatter .as_pointer() ) , value , LvalueRef ::bind ( (context ).clone() ) , ) }   , ) }   ;
} fn _S_format_6_class_std_basic_string_view_char_ ( mut value : std_basic_string_view_char__std_char_traits_char__ , parse: LvalueRef<std_basic_format_parse_context_char_ >, context: LvalueRef<std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_ >, ) { let parse = parse.as_pointer(); let context = context.as_pointer(); let formatter : Value<std_formatter_std_basic_string_view_char__std_char_traits_char____char_ > = Rc::new(RefCell::new(<std_formatter_std_basic_string_view_char__std_char_traits_char____char_ >::default() )) ;
;
;
  { std_basic_format_parse_context_char_::advance_to ( LvalueRef::bind((parse ).clone()) ,   { std___format___string_formatter_char_::parse ( LvalueRef::bind(field_ptr!(formatter .as_pointer() , __base) ) , LvalueRef ::bind ( (parse ).clone() ) , ) }   , ) }   ;
  { std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_::advance_to ( LvalueRef::bind((context ).clone()) ,   { std_formatter_std_basic_string_view_char__std_char_traits_char____char_::format_1_class_std_back_insert_iterator_class_std_basic_string_char___ ( LvalueRef::bind(formatter .as_pointer() ) , (value ).clone() , LvalueRef ::bind ( (context ).clone() ) , ) }   , ) }   ;
} fn _S_format_6_const_void_ptr ( mut value : AnyPtr , parse: LvalueRef<std_basic_format_parse_context_char_ >, context: LvalueRef<std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_ >, ) { let parse = parse.as_pointer(); let context = context.as_pointer(); let formatter : Value<std_formatter_const_void_ptr__char_ > = Rc::new(RefCell::new(<std_formatter_const_void_ptr__char_ >::default() )) ;
;
;
  { std_basic_format_parse_context_char_::advance_to ( LvalueRef::bind((parse ).clone()) ,   { std_formatter_const_void_ptr__char_::parse ( LvalueRef::bind(formatter .as_pointer() ) , LvalueRef ::bind ( (parse ).clone() ) , ) }   , ) }   ;
  { std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_::advance_to ( LvalueRef::bind((context ).clone()) ,   { std_formatter_const_void_ptr__char_::format_2_class_std_back_insert_iterator_class_std_basic_string_char___ ( LvalueRef::bind(formatter .as_pointer() ) , (value ).clone() , LvalueRef ::bind ( (context ).clone() ) , ) }   , ) }   ;
} }
impl Default for std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ { fn default() -> Self { { std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ { _M_kind : std___format___kind_none , _M_char : 0_i8 , _M_signed : 0_i128 , _M_unsigned : 0_u128 , _M_real : 0_f64 , _M_text : <std_basic_string_view_char__std_char_traits_char__ >::default() , _M_pointer : AnyPtr::default() , _M_handle : <std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char____char___handle >::default() , } } } }
impl std_basic_format_args_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ { pub  fn constructor_2_1(this: Ptr<Self>, store: LvalueRef<Const<std___format___arg_store_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char___0_ >>, ) { let store = store.const_cast(); field!(this, _M_args).write(array_field_ptr!(store , _M_args) ); field!(this, _M_size).write(  0_u64 as usize   ); } }
impl std_basic_format_args_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ { pub  fn constructor_2_2(this: Ptr<Self>, store: LvalueRef<Const<std___format___arg_store_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char___2_ >>, ) { let store = store.const_cast(); field!(this, _M_args).write(array_field_ptr!(store , _M_args) ); field!(this, _M_size).write(  2_u64 as usize   ); } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(16)]
pub struct std_basic_format_args_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ { #[offset(0)] #[byte_size(8)] _M_args : Ptr< std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ > , #[offset(8)] _M_size : usize , }
impl std_basic_format_args_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ { pub  fn constructor_1(this: Ptr<Self>, ) { this.write(<Self as Default>::default()); } pub fn get ( this: LvalueRef<Const<Self>> , mut i : usize , ) -> std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ { let this = this.const_cast(); return if   i < field!(this , _M_size).read()   { ( *elem!(field!(this , _M_args).cloned() , i ) .upgrade().deref()  ).clone() } else { <std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ >::default() } ;
} }
impl Default for std_basic_format_args_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ { fn default() -> Self { { std_basic_format_args_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ { _M_args : Ptr::<std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__>::null() , _M_size : 0_usize , } } } }
#[derive(TypeTraits, CppRecord, Destructible, TriviallyDestructible)]
#[byte_size(32)]
pub struct std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_ { #[offset(0)] #[byte_size(16)] _M_args : std_basic_format_args_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ , #[offset(16)] #[byte_size(8)] _M_out : std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___ , #[offset(24)] #[byte_size(8)] _M_locale : Ptr< std_locale > , }
impl std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_ { pub  fn constructor_1(this: Ptr<Self>, mut args: std_basic_format_args_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ , mut out: std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___ , mut loc: Ptr< std_locale > , ) { field!(this, _M_args).write((args ).clone() ); field!(this, _M_out).write((out ).clone() ); field!(this, _M_locale).write((loc ).clone() ); } pub fn arg ( this: LvalueRef<Const<Self>> , mut id : usize , ) -> std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ { let this = this.const_cast(); return   { std_basic_format_args_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__::get ( LvalueRef::bind(field_ptr!(this , _M_args) ) , id , ) }   ;
} pub fn locale ( this: LvalueRef<Self> , __return: Ptr< std_locale > , ) { let this = this.as_pointer(); if ! ( ( field!(this , _M_locale).cloned() ).is_null() ) { std_locale::constructor_2(__return.clone(), LvalueRef::bind(field!(this , _M_locale).cloned() )) ;
return ;
;
} std_locale::constructor_1(__return.clone()) ;
return ;
;
} pub fn out ( this: LvalueRef<Self> , ) -> std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___ { let this = this.as_pointer(); return ((*this .upgrade().deref()) . _M_out ).clone() ;
} pub fn advance_to ( this: LvalueRef<Self> , mut it : std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___ , ) { let this = this.as_pointer(); field!(this , _M_out) .write( (it ).clone() ) ;
} }
pub fn __unmatched_left_brace_169() {
    {
        __throw_format_error_163(Ptr::<i8>::from_string_literal(
            b"format error: unmatched \'{\' in format string",
        ))
    };
}
pub fn __invalid_arg_id_168() {
    {
        __throw_format_error_163(Ptr::<i8>::from_string_literal(
            b"format error: invalid arg-id in format string",
        ))
    };
}
pub fn __invalid_spec_170() {
    {
        __throw_format_error_163(Ptr::<i8>::from_string_literal(
            b"format error: failed to parse format-spec",
        ))
    };
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(8)]
pub struct std___format___code_point {
    #[offset(0)]
    pub value: u32,
    #[offset(4)]
    pub size: i32,
}
pub fn __decode_171(
    text: std_basic_string_view_char__std_char_traits_char__,
    mut i: usize,
) -> std___format___code_point {
    let text: Value<std_basic_string_view_char__std_char_traits_char__> =
        Rc::new(RefCell::new(text));
    let unit: Value<FnPtr<fn(usize) -> u32>> = Rc::new(RefCell::new(lambda!(
        {
            let text: Ptr<std_basic_string_view_char__std_char_traits_char__> = text.as_pointer();
        },
        |mut j: usize| -> u32 {
            return if j
                < ({
                    std_basic_string_view_char__std_char_traits_char__::size(LvalueRef::bind(
                        (text).clone(),
                    ))
                }) {
                ((({
                    std_basic_string_view_char__std_char_traits_char__::operator_index(
                        LvalueRef::bind((text).clone()),
                        j,
                    )
                })
                .const_cast()
                .read()) as u8) as u32
            } else {
                0_u32
            };
        }
    )));
    let mut first: u32 = { (*unit.borrow()).call(i) };
    {
        let mut size: i32 = if first < 194_u32 {
            1
        } else {
            if first < 224_u32 {
                2
            } else {
                if first < 240_u32 {
                    3
                } else {
                    if first < 245_u32 { 4 } else { 1 }
                }
            }
        };
        if size == 1 {
            return std___format___code_point {
                value: if first < 128_u32 { first } else { 65533_u32 },
                size: 1,
            };
        }
        let mut value: u32 = first & ((127 >> size) as u32);
        {
            let mut j: i32 = 1;
            'loop_: while j < size {
                'for_body: {
                    let mut next: u32 = { (*unit.borrow()).call((i).wrapping_add(j as usize)) };
                    if (next & 192_u32) != 128_u32 {
                        return std___format___code_point {
                            value: 65533_u32,
                            size: j,
                        };
                    }
                    value = (value << 6) | (next & 63_u32);
                }
                j.prefix_inc();
            }
        }
        let mut valid: bool = (size == 2)
            || ((size == 3) && (value >= 2048_u32) && ((value < 55296_u32) || (value > 57343_u32)))
            || ((size == 4) && (value >= 65536_u32) && (value <= 1114111_u32));
        return std___format___code_point {
            value: if valid { value } else { 65533_u32 },
            size: size,
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __append_172(out: LvalueRef<Vec<i8>>, mut c: u32) {
    let out = out.as_pointer();
    if (c < 128_u32) || (::std::mem::size_of::<i8>() != 1_usize) {
        {
            let mut __tmp_108 = { c as i8 };
            out.with_mut(|__b0| {
                (*__b0).pop();
                (*__b0).push(__tmp_108);
                (*__b0).push(0)
            })
        };
    } else if c < 2048_u32 {
        {
            let mut __tmp_109 = { (192_u32 | (c >> 6)) as i8 };
            out.with_mut(|__b0| {
                (*__b0).pop();
                (*__b0).push(__tmp_109);
                (*__b0).push(0)
            })
        };
        {
            let mut __tmp_110 = { (128_u32 | (c & 63_u32)) as i8 };
            out.with_mut(|__b0| {
                (*__b0).pop();
                (*__b0).push(__tmp_110);
                (*__b0).push(0)
            })
        };
    } else if c < 65536_u32 {
        {
            let mut __tmp_111 = { (224_u32 | (c >> 12)) as i8 };
            out.with_mut(|__b0| {
                (*__b0).pop();
                (*__b0).push(__tmp_111);
                (*__b0).push(0)
            })
        };
        {
            let mut __tmp_112 = { (128_u32 | ((c >> 6) & 63_u32)) as i8 };
            out.with_mut(|__b0| {
                (*__b0).pop();
                (*__b0).push(__tmp_112);
                (*__b0).push(0)
            })
        };
        {
            let mut __tmp_113 = { (128_u32 | (c & 63_u32)) as i8 };
            out.with_mut(|__b0| {
                (*__b0).pop();
                (*__b0).push(__tmp_113);
                (*__b0).push(0)
            })
        };
    } else {
        {
            let mut __tmp_114 = { (240_u32 | (c >> 18)) as i8 };
            out.with_mut(|__b0| {
                (*__b0).pop();
                (*__b0).push(__tmp_114);
                (*__b0).push(0)
            })
        };
        {
            let mut __tmp_115 = { (128_u32 | ((c >> 12) & 63_u32)) as i8 };
            out.with_mut(|__b0| {
                (*__b0).pop();
                (*__b0).push(__tmp_115);
                (*__b0).push(0)
            })
        };
        {
            let mut __tmp_116 = { (128_u32 | ((c >> 6) & 63_u32)) as i8 };
            out.with_mut(|__b0| {
                (*__b0).pop();
                (*__b0).push(__tmp_116);
                (*__b0).push(0)
            })
        };
        {
            let mut __tmp_117 = { (128_u32 | (c & 63_u32)) as i8 };
            out.with_mut(|__b0| {
                (*__b0).pop();
                (*__b0).push(__tmp_117);
                (*__b0).push(0)
            })
        };
    }
}
pub fn __is_wide_173(mut c: u32) -> bool {
    return (c >= 4352_u32)
        && ((c <= 4447_u32)
            || ((c >= 8986_u32) && (c <= 8987_u32))
            || (c == 9001_u32)
            || (c == 9002_u32)
            || ((c >= 9193_u32) && (c <= 9196_u32))
            || (c == 9200_u32)
            || (c == 9203_u32)
            || ((c >= 9725_u32) && (c <= 9726_u32))
            || ((c >= 9748_u32) && (c <= 9749_u32))
            || ((c >= 9800_u32) && (c <= 9811_u32))
            || (c == 9855_u32)
            || (c == 9875_u32)
            || (c == 9889_u32)
            || ((c >= 9898_u32) && (c <= 9899_u32))
            || ((c >= 9917_u32) && (c <= 9918_u32))
            || ((c >= 9924_u32) && (c <= 9925_u32))
            || (c == 9934_u32)
            || (c == 9940_u32)
            || (c == 9962_u32)
            || ((c >= 9970_u32) && (c <= 9971_u32))
            || (c == 9973_u32)
            || (c == 9978_u32)
            || (c == 9981_u32)
            || (c == 9989_u32)
            || ((c >= 9994_u32) && (c <= 9995_u32))
            || (c == 10024_u32)
            || (c == 10060_u32)
            || (c == 10062_u32)
            || ((c >= 10067_u32) && (c <= 10069_u32))
            || (c == 10071_u32)
            || ((c >= 10133_u32) && (c <= 10135_u32))
            || (c == 10160_u32)
            || (c == 10175_u32)
            || ((c >= 11035_u32) && (c <= 11036_u32))
            || (c == 11088_u32)
            || (c == 11093_u32)
            || ((c >= 11904_u32) && (c <= 12350_u32))
            || ((c >= 12353_u32) && (c <= 19903_u32))
            || ((c >= 19968_u32) && (c <= 42191_u32))
            || ((c >= 43360_u32) && (c <= 43391_u32))
            || ((c >= 44032_u32) && (c <= 55203_u32))
            || ((c >= 63744_u32) && (c <= 64255_u32))
            || ((c >= 65040_u32) && (c <= 65049_u32))
            || ((c >= 65072_u32) && (c <= 65135_u32))
            || ((c >= 65280_u32) && (c <= 65376_u32))
            || ((c >= 65504_u32) && (c <= 65510_u32))
            || ((c >= 94176_u32) && (c <= 101631_u32))
            || ((c >= 110576_u32) && (c <= 111359_u32))
            || (c == 126980_u32)
            || (c == 127183_u32)
            || (c == 127374_u32)
            || ((c >= 127377_u32) && (c <= 127386_u32))
            || ((c >= 127488_u32) && (c <= 127776_u32))
            || ((c >= 127789_u32) && (c <= 127797_u32))
            || ((c >= 127799_u32) && (c <= 127868_u32))
            || ((c >= 127870_u32) && (c <= 127891_u32))
            || ((c >= 127904_u32) && (c <= 127946_u32))
            || ((c >= 127951_u32) && (c <= 127955_u32))
            || ((c >= 127968_u32) && (c <= 127984_u32))
            || (c == 127988_u32)
            || ((c >= 127992_u32) && (c <= 128062_u32))
            || (c == 128064_u32)
            || ((c >= 128066_u32) && (c <= 128252_u32))
            || ((c >= 128255_u32) && (c <= 128317_u32))
            || ((c >= 128331_u32) && (c <= 128334_u32))
            || ((c >= 128336_u32) && (c <= 128359_u32))
            || (c == 128378_u32)
            || ((c >= 128405_u32) && (c <= 128406_u32))
            || (c == 128420_u32)
            || ((c >= 128507_u32) && (c <= 128591_u32))
            || ((c >= 128640_u32) && (c <= 128709_u32))
            || (c == 128716_u32)
            || ((c >= 128720_u32) && (c <= 128722_u32))
            || ((c >= 128725_u32) && (c <= 128727_u32))
            || ((c >= 128732_u32) && (c <= 128735_u32))
            || ((c >= 128747_u32) && (c <= 128748_u32))
            || ((c >= 128756_u32) && (c <= 128764_u32))
            || ((c >= 128992_u32) && (c <= 129003_u32))
            || (c == 129008_u32)
            || ((c >= 129292_u32) && (c <= 129338_u32))
            || ((c >= 129340_u32) && (c <= 129349_u32))
            || ((c >= 129351_u32) && (c <= 129535_u32))
            || ((c >= 129648_u32) && (c <= 129791_u32))
            || ((c >= 131072_u32) && (c <= 196605_u32))
            || ((c >= 196608_u32) && (c <= 262141_u32)));
}
pub fn __extends_grapheme_174(mut c: u32) -> bool {
    return (c >= 768_u32)
        && ((c <= 879_u32)
            || ((c >= 1155_u32) && (c <= 1161_u32))
            || ((c >= 1425_u32) && (c <= 1469_u32))
            || (c == 1471_u32)
            || (c == 1473_u32)
            || (c == 1474_u32)
            || (c == 1476_u32)
            || (c == 1477_u32)
            || (c == 1479_u32)
            || ((c >= 1552_u32) && (c <= 1562_u32))
            || ((c >= 1611_u32) && (c <= 1631_u32))
            || (c == 1648_u32)
            || ((c >= 1750_u32) && (c <= 1756_u32))
            || ((c >= 1759_u32) && (c <= 1764_u32))
            || ((c >= 2304_u32) && (c <= 2307_u32))
            || ((c >= 2362_u32) && (c <= 2364_u32))
            || ((c >= 2366_u32) && (c <= 2383_u32))
            || (c == 3633_u32)
            || ((c >= 3636_u32) && (c <= 3642_u32))
            || ((c >= 3655_u32) && (c <= 3662_u32))
            || ((c >= 4448_u32) && (c <= 4607_u32))
            || ((c >= 6832_u32) && (c <= 6862_u32))
            || ((c >= 7616_u32) && (c <= 7679_u32))
            || (c == 8204_u32)
            || (c == 8205_u32)
            || ((c >= 8400_u32) && (c <= 8432_u32))
            || ((c >= 12330_u32) && (c <= 12335_u32))
            || (c == 12441_u32)
            || (c == 12442_u32)
            || ((c >= 65024_u32) && (c <= 65039_u32))
            || ((c >= 65056_u32) && (c <= 65071_u32))
            || ((c >= 127995_u32) && (c <= 127999_u32))
            || ((c >= 917536_u32) && (c <= 917631_u32))
            || ((c >= 917760_u32) && (c <= 917999_u32)));
}
pub fn __truncate_175(
    text: LvalueRef<std_basic_string_view_char__std_char_traits_char__>,
    mut limit: usize,
) -> usize {
    let text = text.as_pointer();
    let mut width: usize = 0_usize;
    let mut i: usize = 0_usize;
    let mut joined: bool = false;
    let mut flag: bool = false;
    'loop_: while { i } < {
        {
            std_basic_string_view_char__std_char_traits_char__::size(LvalueRef::bind(
                (text).clone(),
            ))
        }
    } {
        let mut c: std___format___code_point = { __decode_171(text.read(), i) };
        let mut region: bool = (c.value >= 127462_u32) && (c.value <= 127487_u32);
        if (i == 0_usize)
            || (!(({ __extends_grapheme_174(c.value) }) || (joined) || ((region) && (flag))))
        {
            let mut added: usize = if { __is_wide_173(c.value) } { 2 } else { 1 } as usize;
            if added > (limit).wrapping_sub(width) {
                let __rhs = {
                    std_basic_string_view_char__std_char_traits_char__::substr(
                        LvalueRef::bind((text).clone()),
                        0_usize,
                        i,
                    )
                };
                text.write(__rhs);
                break;
            }
            width = { (width).wrapping_add(added) };
            flag = region;
        } else {
            flag = false;
        }
        joined = c.value == 8205_u32;
        i = { (i).wrapping_add(c.size as usize) };
    }
    return width;
}
pub fn __pad_176(out: LvalueRef<Vec<i8>>, mut n: usize, mut fill: u32) {
    let out = out.as_pointer();
    'loop_: while n != 0_usize {
        'for_body: {
            {
                __append_172(LvalueRef::bind((out).clone()), fill)
            };
        }
        n.prefix_dec();
    }
}
pub fn __int_from_arg_177(
    arg: LvalueRef<Const<std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ >>,
) -> usize {
    let arg = arg.const_cast();
    return {
        temporary!(__tmp_118: Value<FnPtr<Generic> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __object = (arg).clone();
            temporary!(__tmp_118 = Rc::new(RefCell::new(lambda! ( Generic , { } , | mut value : bool , | -> usize { ;
;
{ { } } ( { __throw_format_error_163 ( Ptr::<i8 >::from_string_literal(b"format error: argument used for width or precision must be a non-negative integer" ) , ) } ) ;
panic!("ub: non-void function does not return a value") } , | mut value : i8 , | -> usize { ;
;
{ { } } ( { __throw_format_error_163 ( Ptr::<i8 >::from_string_literal(b"format error: argument used for width or precision must be a non-negative integer" ) , ) } ) ;
panic!("ub: non-void function does not return a value") } , | mut value : i32 , | -> usize { ;
;
{ { if   value >= 0   { return   value as usize   ;
} } } ( { __throw_format_error_163 ( Ptr::<i8 >::from_string_literal(b"format error: argument used for width or precision must be a non-negative integer" ) , ) } ) ;
panic!("ub: non-void function does not return a value") } , | mut value : u32 , | -> usize { ;
;
{ { if   value >= 0_u32   { return   value as usize   ;
} } } ( { __throw_format_error_163 ( Ptr::<i8 >::from_string_literal(b"format error: argument used for width or precision must be a non-negative integer" ) , ) } ) ;
panic!("ub: non-void function does not return a value") } , | mut value : i64 , | -> usize { ;
;
{ { if   value >= 0_i64   { return   value as usize   ;
} } } ( { __throw_format_error_163 ( Ptr::<i8 >::from_string_literal(b"format error: argument used for width or precision must be a non-negative integer" ) , ) } ) ;
panic!("ub: non-void function does not return a value") } , | mut value : u64 , | -> usize { ;
;
{ { if   value >= 0_u64   { return   value as usize   ;
} } } ( { __throw_format_error_163 ( Ptr::<i8 >::from_string_literal(b"format error: argument used for width or precision must be a non-negative integer" ) , ) } ) ;
panic!("ub: non-void function does not return a value") } , | mut value : i128 , | -> usize { ;
;
{ { } } ( { __throw_format_error_163 ( Ptr::<i8 >::from_string_literal(b"format error: argument used for width or precision must be a non-negative integer" ) , ) } ) ;
panic!("ub: non-void function does not return a value") } , | mut value : u128 , | -> usize { ;
;
{ { } } ( { __throw_format_error_163 ( Ptr::<i8 >::from_string_literal(b"format error: argument used for width or precision must be a non-negative integer" ) , ) } ) ;
panic!("ub: non-void function does not return a value") } , | mut value : f32 , | -> usize { ;
;
{ { } } ( { __throw_format_error_163 ( Ptr::<i8 >::from_string_literal(b"format error: argument used for width or precision must be a non-negative integer" ) , ) } ) ;
panic!("ub: non-void function does not return a value") } , | mut value : f64 , | -> usize { ;
;
{ { } } ( { __throw_format_error_163 ( Ptr::<i8 >::from_string_literal(b"format error: argument used for width or precision must be a non-negative integer" ) , ) } ) ;
panic!("ub: non-void function does not return a value") } , | mut value : f64 , | -> usize { ;
;
{ { } } ( { __throw_format_error_163 ( Ptr::<i8 >::from_string_literal(b"format error: argument used for width or precision must be a non-negative integer" ) , ) } ) ;
panic!("ub: non-void function does not return a value") } , | mut value : Ptr< i8 > , | -> usize { ;
;
{ { } } ( { __throw_format_error_163 ( Ptr::<i8 >::from_string_literal(b"format error: argument used for width or precision must be a non-negative integer" ) , ) } ) ;
panic!("ub: non-void function does not return a value") } , | mut value : std_basic_string_view_char__std_char_traits_char__ , | -> usize { ;
;
{ { } } ( { __throw_format_error_163 ( Ptr::<i8 >::from_string_literal(b"format error: argument used for width or precision must be a non-negative integer" ) , ) } ) ;
panic!("ub: non-void function does not return a value") } , | mut value : AnyPtr , | -> usize { ;
;
{ { } } ( { __throw_format_error_163 ( Ptr::<i8 >::from_string_literal(b"format error: argument used for width or precision must be a non-negative integer" ) , ) } ) ;
panic!("ub: non-void function does not return a value") } , | mut value : std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char____char___handle , | -> usize { ;
;
{ { } } ( { __throw_format_error_163 ( Ptr::<i8 >::from_string_literal(b"format error: argument used for width or precision must be a non-negative integer" ) , ) } ) ;
panic!("ub: non-void function does not return a value") } , | mut value : std_monostate , | -> usize { ;
;
{   { __invalid_arg_id_168 ( ) }   ;
} ( { __throw_format_error_163 ( Ptr::<i8 >::from_string_literal(b"format error: argument used for width or precision must be a non-negative integer" ) , ) } ) ;
panic!("ub: non-void function does not return a value") } ) )));
            std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__::_M_visit_4_class__lambda_at_format_1314_23_ ( LvalueRef::bind(__object) , RvalueRef ::bind ( __tmp_118.as_pointer() ) , )
        }
    };
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(40)]
pub struct std___format___spec {
    #[offset(0)]
    pub fill: u32,
    #[offset(4)]
    pub align: i8,
    #[offset(5)]
    pub sign: i8,
    #[offset(6)]
    pub alternate: bool,
    #[offset(7)]
    pub zero: bool,
    #[offset(8)]
    pub localized: bool,
    #[offset(9)]
    pub width_is_arg: bool,
    #[offset(10)]
    pub has_width: bool,
    #[offset(11)]
    pub precision_is_arg: bool,
    #[offset(12)]
    pub has_precision: bool,
    #[offset(16)]
    pub width: usize,
    #[offset(24)]
    pub precision: usize,
    #[offset(32)]
    pub type_: i8,
}
impl std___format___spec {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn _M_get_width_1_class_std_basic_format_context_class_std_back_insert_iterator_class_std_basic_string_char_____char_(
        this: LvalueRef<Const<Self>>,
        context: LvalueRef<std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_ >,
    ) -> usize {
        let this = this.const_cast();
        let context = context.as_pointer();
        return {
            temporary!(__tmp_119: Value<std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            if field!(this, width_is_arg).read() {
                {
                    temporary!(
                        __tmp_119 = Rc::new(RefCell::new({
                            std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_::arg ( LvalueRef::bind((context ).clone()) , field!(this , width).read() , )
                        }))
                    );
                    __int_from_arg_177(LvalueRef::bind(__tmp_119.as_pointer()))
                }
            } else {
                field!(this, width).read()
            }
        };
    }
    pub fn _M_get_precision_2_class_std_basic_format_context_class_std_back_insert_iterator_class_std_basic_string_char_____char_(
        this: LvalueRef<Const<Self>>,
        context: LvalueRef<std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_ >,
    ) -> usize {
        let this = this.const_cast();
        let context = context.as_pointer();
        return {
            temporary!(__tmp_120: Value<std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            if field!(this, precision_is_arg).read() {
                {
                    temporary!(
                        __tmp_120 = Rc::new(RefCell::new({
                            std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_::arg ( LvalueRef::bind((context ).clone()) , field!(this , precision).read() , )
                        }))
                    );
                    __int_from_arg_177(LvalueRef::bind(__tmp_120.as_pointer()))
                }
            } else {
                field!(this, precision).read()
            }
        };
    }
}
impl Default for std___format___spec {
    fn default() -> Self {
        {
            std___format___spec {
                fill: ((' ' as i8) as u32),
                align: 0_i8,
                sign: 0_i8,
                alternate: false,
                zero: false,
                localized: false,
                width_is_arg: false,
                has_width: false,
                precision_is_arg: false,
                has_precision: false,
                width: 0_usize,
                precision: 0_usize,
                type_: 0_i8,
            }
        }
    }
}
pub fn __is_digit_178(mut c: i8) -> bool {
    return ((c as i32) >= (('0' as i8) as i32)) && ((c as i32) <= (('9' as i8) as i32));
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(64)]
pub struct std___format___spec_parser_char_ {
    #[offset(0)]
    #[byte_size(8)]
    pub context: Ptr<std_basic_format_parse_context_char_>,
    #[offset(8)]
    #[byte_size(8)]
    pub first: Ptr<i8>,
    #[offset(16)]
    #[byte_size(8)]
    pub last: Ptr<i8>,
    #[offset(24)]
    #[byte_size(40)]
    pub spec: std___format___spec,
}
impl std___format___spec_parser_char_ {
    pub fn constructor_1(
        this: Ptr<Self>,
        context: LvalueRef<std_basic_format_parse_context_char_>,
    ) {
        let context = context.as_pointer();
        field!(this, context).write((context).clone());
        field!(this, first).write({
            std_basic_format_parse_context_char_::begin(LvalueRef::bind((context).clone()))
        });
        field!(this, last).write({
            std_basic_format_parse_context_char_::end(LvalueRef::bind((context).clone()))
        });
        field!(this, spec).write(<std___format___spec>::default());
    }
    pub fn done(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.const_cast();
        return ({ field!(this, first).cloned() } == { field!(this, last).cloned() })
            || (((field!(this, first).cloned().read()) as i32) == (('}' as i8) as i32));
    }
    pub fn to_align(mut c: i8) -> i8 {
        return if ((c as i32) == (('<' as i8) as i32))
            || ((c as i32) == (('>' as i8) as i32))
            || ((c as i32) == (('^' as i8) as i32))
        {
            c as i8
        } else {
            '\0' as i8
        };
    }
    pub fn fill_and_align(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        if ({ std___format___spec_parser_char_::done(LvalueRef::bind(this.clone())) })
            || (((field!(this, first).cloned().read()) as i32) == (('{' as i8) as i32))
        {
            return;
        }
        object!(
            text,
            std_basic_string_view_char__std_char_traits_char__::constructor_5_1(
                field!(this, first).cloned(),
                field!(this, last).cloned()
            )
        );
        let mut c: std___format___code_point =
            { __decode_171({ (*text.borrow()).clone() }, 0_usize) };
        let mut size: usize = c.size as usize;
        if (size
            < ({
                std_basic_string_view_char__std_char_traits_char__::size(LvalueRef::bind(
                    text.as_pointer(),
                ))
            }))
            && (({
                std___format___spec_parser_char_::to_align(
                    ({
                        std_basic_string_view_char__std_char_traits_char__::operator_index(
                            LvalueRef::bind(text.as_pointer()),
                            size,
                        )
                    })
                    .const_cast()
                    .read(),
                )
            }) != 0)
        {
            field!(field!(this, spec), fill).write(c.value);
            let __rhs = {
                std___format___spec_parser_char_::to_align(
                    ({
                        std_basic_string_view_char__std_char_traits_char__::operator_index(
                            LvalueRef::bind(text.as_pointer()),
                            size,
                        )
                    })
                    .const_cast()
                    .read(),
                )
            };
            field!(field!(this, spec), align).write(__rhs);
            {
                let _ptr = field!(this, first);
                _ptr.write(_ptr.read() + (size).wrapping_add(1_usize))
            };
        } else if ({
            std___format___spec_parser_char_::to_align(field!(this, first).cloned().read())
        }) != 0
        {
            let __rhs =
                { std___format___spec_parser_char_::to_align(field!(this, first).cloned().read()) };
            field!(field!(this, spec), align).write(__rhs);
            field!(this, first).with_mut(|__v| {
                __v.prefix_inc();
            });
        }
    }
    pub fn sign(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        if (!({ std___format___spec_parser_char_::done(LvalueRef::bind(this.clone())) }))
            && ((((field!(this, first).cloned().read()) as i32) == (('+' as i8) as i32))
                || (((field!(this, first).cloned().read()) as i32) == (('-' as i8) as i32))
                || (((field!(this, first).cloned().read()) as i32) == ((' ' as i8) as i32)))
        {
            field!(field!(this, spec), sign).write((field!(this, first).cloned().read()) as i8);
            field!(this, first).with_mut(|__v| {
                __v.prefix_inc();
            });
        }
    }
    pub fn flag(this: LvalueRef<Self>, mut c: i8) -> bool {
        let this = this.as_pointer();
        if ({ std___format___spec_parser_char_::done(LvalueRef::bind(this.clone())) })
            || ({ (field!(this, first).cloned().read()) as i32 } != { c as i32 })
        {
            return false;
        }
        field!(this, first).with_mut(|__v| {
            __v.prefix_inc();
        });
        return true;
    }
    pub fn integer(this: LvalueRef<Self>) -> usize {
        let this = this.as_pointer();
        let mut value: usize = 0_usize;
        'loop_: while ({ field!(this, first).cloned() } != { field!(this, last).cloned() })
            && ({ __is_digit_178(field!(this, first).cloned().read()) })
        {
            'for_body: {
                value = ((value).wrapping_mul(10_usize)).wrapping_add(
                    (((field!(this, first).cloned().read()) as i32) - (('0' as i8) as i32))
                        as usize,
                );
                if value > 65535_usize {
                    {
                        __throw_format_error_163(Ptr::<i8>::from_string_literal(
                            b"format error: invalid width or precision in format-spec",
                        ))
                    };
                }
            }
            field!(this, first).with_mut(|__v| {
                __v.prefix_inc();
            });
        }
        return value;
    }
    pub fn width_or_precision(
        this: LvalueRef<Self>,
        value: LvalueRef<usize>,
        is_arg: LvalueRef<bool>,
    ) -> bool {
        let this = this.as_pointer();
        let value = value.as_pointer();
        let is_arg = is_arg.as_pointer();
        if { field!(this, first).cloned() } == { field!(this, last).cloned() } {
            return false;
        }
        if { __is_digit_178(field!(this, first).cloned().read()) } {
            let __rhs =
                { std___format___spec_parser_char_::integer(LvalueRef::bind(this.clone())) };
            value.write(__rhs);
            return true;
        }
        if ((field!(this, first).cloned().read()) as i32) != (('{' as i8) as i32) {
            return false;
        }
        is_arg.write(true);
        field!(this, first).with_mut(|__v| {
            __v.prefix_inc();
        });
        if { field!(this, first).cloned() } == { field!(this, last).cloned() } {
            {
                __unmatched_left_brace_169()
            };
        }
        if ((field!(this, first).cloned().read()) as i32) == (('}' as i8) as i32) {
            let __rhs = {
                std_basic_format_parse_context_char_::next_arg_id(LvalueRef::bind(
                    (field!(this, context).cloned()).clone(),
                ))
            };
            value.write(__rhs);
        } else {
            let __rhs = { std___format___spec_parser_char_::arg_id(LvalueRef::bind(this.clone())) };
            value.write(__rhs);
            if ({ field!(this, first).cloned() } == { field!(this, last).cloned() })
                || (((field!(this, first).cloned().read()) as i32) != (('}' as i8) as i32))
            {
                {
                    __invalid_arg_id_168()
                };
            }
        }
        field!(this, first).with_mut(|__v| {
            __v.prefix_inc();
        });
        return true;
    }
    pub fn arg_id(this: LvalueRef<Self>) -> usize {
        let this = this.as_pointer();
        let mut id: usize = 0_usize;
        if ({ field!(this, first).cloned() } == { field!(this, last).cloned() })
            || (!({ __is_digit_178(field!(this, first).cloned().read()) }))
        {
            {
                __invalid_arg_id_168()
            };
        }
        if ((field!(this, first).cloned().read()) as i32) == (('0' as i8) as i32) {
            field!(this, first).with_mut(|__v| {
                __v.prefix_inc();
            });
        } else {
            'loop_: while ({ field!(this, first).cloned() } != { field!(this, last).cloned() })
                && ({ __is_digit_178(field!(this, first).cloned().read()) })
            {
                'for_body: {
                    id = ((id).wrapping_mul(10_usize)).wrapping_add(
                        (((field!(this, first).cloned().read()) as i32) - (('0' as i8) as i32))
                            as usize,
                    );
                    if id > 65535_usize {
                        {
                            __invalid_arg_id_168()
                        };
                    }
                }
                field!(this, first).with_mut(|__v| {
                    __v.prefix_inc();
                });
            }
        }
        ({
            std_basic_format_parse_context_char_::check_arg_id(
                LvalueRef::bind((field!(this, context).cloned()).clone()),
                id,
            )
        });
        return id;
    }
    pub fn width(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        if { std___format___spec_parser_char_::done(LvalueRef::bind(this.clone())) } {
            return;
        }
        if ((field!(this, first).cloned().read()) as i32) == (('0' as i8) as i32) {
            {
                __throw_format_error_163(Ptr::<i8>::from_string_literal(
                    b"format error: width must be non-zero in format string",
                ))
            };
        }
        let __rhs = {
            std___format___spec_parser_char_::width_or_precision(
                LvalueRef::bind(this.clone()),
                LvalueRef::bind(field_ptr!(field_ptr!(this, spec), width)),
                LvalueRef::bind(field_ptr!(field_ptr!(this, spec), width_is_arg)),
            )
        };
        field!(field!(this, spec), has_width).write(__rhs);
    }
    pub fn precision(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        if !({ std___format___spec_parser_char_::flag(LvalueRef::bind(this.clone()), '.' as i8) }) {
            return;
        }
        if !({
            std___format___spec_parser_char_::width_or_precision(
                LvalueRef::bind(this.clone()),
                LvalueRef::bind(field_ptr!(field_ptr!(this, spec), precision)),
                LvalueRef::bind(field_ptr!(field_ptr!(this, spec), precision_is_arg)),
            )
        }) {
            {
                __throw_format_error_163(Ptr::<i8>::from_string_literal(
                    b"format error: missing precision after \'.\' in format string",
                ))
            };
        }
        field!(field!(this, spec), has_precision).write(true);
    }
    pub fn type_(this: LvalueRef<Self>, mut types: Ptr<i8>) {
        let this = this.as_pointer();
        if { std___format___spec_parser_char_::done(LvalueRef::bind(this.clone())) } {
            return;
        }
        'loop_: while ((types.read()) as i32) != (('\0' as i8) as i32) {
            'for_body: {
                if { (field!(this, first).cloned().read()) as i32 } == { (types.read()) as i32 } {
                    field!(field!(this, spec), type_).write(types.read());
                    field!(this, first).with_mut(|__v| {
                        __v.prefix_inc();
                    });
                    break 'loop_;
                }
            }
            types.prefix_inc();
        }
        if !({ std___format___spec_parser_char_::done(LvalueRef::bind(this.clone())) }) {
            {
                __invalid_spec_170()
            };
        }
    }
}
pub fn __write_padded_179(
    text: std_basic_string_view_char__std_char_traits_char__,
    mut text_width: usize,
    context: LvalueRef<std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_ >,
    spec: LvalueRef<Const<std___format___spec>>,
    mut align: i8,
    mut fill: u32,
) -> std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___ {
    let context = context.as_pointer();
    let spec = spec.const_cast();
    let text: Value<std_basic_string_view_char__std_char_traits_char__> =
        Rc::new(RefCell::new(text));
    let mut width: usize = {
        std___format___spec::_M_get_width_1_class_std_basic_format_context_class_std_back_insert_iterator_class_std_basic_string_char_____char_ ( LvalueRef::bind((spec ).clone()) , LvalueRef ::bind ( (context ).clone() ) , )
    };
    let out : Value<std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___ > = Rc::new(RefCell::new(  { std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_::out ( LvalueRef::bind((context ).clone()) , ) }   )) ;
    if width <= text_width {
        {
            let __begin0: Value<Ptr<i8>> = Rc::new(RefCell::new({
                std_basic_string_view_char__std_char_traits_char__::begin(LvalueRef::bind(
                    text.as_pointer(),
                ))
            }));
            let __end0: Value<Ptr<i8>> = Rc::new(RefCell::new({
                std_basic_string_view_char__std_char_traits_char__::end(LvalueRef::bind(
                    text.as_pointer(),
                ))
            }));
            'loop_: for _ in Iterator::new(
                (__begin0.as_pointer()).bind_lvalue(),
                (__end0.as_pointer()).bind_lvalue_const(),
            ) {
                let c: Value<i8> = Rc::new(RefCell::new((*__begin0.borrow()).read()));
                {
                    temporary!(__tmp_121: Value<std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                    std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___ :: operator_assign_2 ( LvalueRef::bind((  { std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___ :: operator_deref ( LvalueRef::bind(temporary!(__tmp_121 = Rc::new(RefCell::new(  { std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___ :: operator_post_inc_6 ( LvalueRef::bind(out .as_pointer() ) , 0 , ) }   )))) , ) }   ).as_pointer() ) , LvalueRef ::bind ( c .as_pointer() ) , )
                };
            }
        }
        return (*out.borrow()).clone();
    }
    let mut padding: usize = (width).wrapping_sub(text_width);
    let mut before: usize = if (align as i32) == (('>' as i8) as i32) {
        padding
    } else {
        if (align as i32) == (('^' as i8) as i32) {
            (padding).wrapping_div(2_usize)
        } else {
            0_usize
        }
    };
    let padded: Value<Vec<i8>> = Rc::new(RefCell::new(vec![0]));
    let _dtor_padded = DestroyGuard::new(&padded);
    {
        __pad_176(LvalueRef::bind(padded.as_pointer()), before, fill)
    };
    {
        basic_string_append_180(
            LvalueRef::bind(padded.as_pointer()),
            LvalueRef::bind(text.as_pointer()),
        )
    };
    {
        __pad_176(
            LvalueRef::bind(padded.as_pointer()),
            (padding).wrapping_sub(before),
            fill,
        )
    };
    {
        let __begin0: Value<RandomAccessIterator<i8>> =
            Rc::new(RefCell::new(RandomAccessIterator::Vec(padded.decay())));
        let __end0: Value<RandomAccessIterator<i8>> = Rc::new(RefCell::new(
            RandomAccessIterator::Vec((padded.decay()).to_last()),
        ));
        'loop_: for _ in Iterator::new(
            (__begin0.as_pointer()).bind_lvalue(),
            (__end0.as_pointer()).bind_lvalue_const(),
        ) {
            let c: Value<i8> = Rc::new(RefCell::new(
                (Indirection::indirection((__begin0.as_pointer()).bind_lvalue_const()))
                    .as_pointer()
                    .read(),
            ));
            {
                temporary!(__tmp_122: Value<std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___ :: operator_assign_2 ( LvalueRef::bind((  { std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___ :: operator_deref ( LvalueRef::bind(temporary!(__tmp_122 = Rc::new(RefCell::new(  { std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___ :: operator_post_inc_6 ( LvalueRef::bind(out .as_pointer() ) , 0 , ) }   )))) , ) }   ).as_pointer() ) , LvalueRef ::bind ( c .as_pointer() ) , )
            };
        }
    }
    return (*out.borrow()).clone();
}
pub fn __localize_181(
    __return: Ptr<Vec<i8>>,
    number: LvalueRef<Const<Vec<i8>>>,
    mut prefix: usize,
    loc: LvalueRef<Const<std_locale>>,
) {
    let number = number.const_cast();
    let loc = loc.const_cast();
    let punct: Ptr<std_numpunct_char_> =
        ({ use_facet_38(LvalueRef::bind((loc).clone())) }).const_cast();
    let mut end: usize = prefix;
    'loop_: while ({ end } < { (*number.upgrade().deref()).len() - 1 })
        && (((index!(number, end).read()) as i32) != ((('.' as i8) as i8) as i32))
        && (((index!(number, end).read()) as i32) != ((('+' as i8) as i8) as i32))
        && (((index!(number, end).read()) as i32) != ((('-' as i8) as i8) as i32))
    {
        end.prefix_inc();
    }
    let mut has_sign: bool = ({ end } < { (*number.upgrade().deref()).len() - 1 })
        && (((index!(number, end).read()) as i32) != ((('.' as i8) as i8) as i32));
    if has_sign {
        end.prefix_dec();
    }
    let text: Value<Vec<i8>> = Rc::new(RefCell::new({
        let mut __tmp1 = (*number.upgrade().deref())[(0_usize)
            ..::std::cmp::min(
                (0_usize).saturating_add(prefix),
                (*number.upgrade().deref()).len().saturating_sub(1),
            )]
            .to_vec();
        __tmp1.push(0);
        __tmp1
    }));
    let _dtor_text = DestroyGuard::new(&text);
    {
        temporary!(__tmp_124: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_126: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_125: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let mut __tmp_123 = {
                {
                    let __v: Value<Vec<i8>> =
                        Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                    {
                        temporary!(
                            __tmp_124 = Rc::new(RefCell::new({
                                let mut __tmp1 = (*number.upgrade().deref())[(prefix)
                                    ..::std::cmp::min(
                                        (prefix).saturating_add((end).wrapping_sub(prefix)),
                                        (*number.upgrade().deref()).len().saturating_sub(1),
                                    )]
                                    .to_vec();
                                __tmp1.push(0);
                                __tmp1
                            }))
                        );
                        let _separator: i8 =
                            { std_numpunct_char_::thousands_sep(LvalueRef::bind((punct).clone())) };
                        temporary!(__tmp_125, {
                            __cpp2rust_grouping_121(
                                __tmp_125.as_pointer(),
                                temporary!(__tmp_126, {
                                    std_numpunct_char_::grouping(
                                        LvalueRef::bind((punct).clone()),
                                        __tmp_126.as_pointer(),
                                    )
                                })
                                .decay(),
                            )
                        });
                        __cpp2rust_group_122(
                            __v.as_pointer(),
                            LvalueRef::bind(__tmp_124.as_pointer()),
                            _separator,
                            LvalueRef::bind(__tmp_125.as_pointer()),
                        )
                    };
                    Rc::try_unwrap(__v).ok().unwrap().into_inner()
                }
            };
            (*text.borrow_mut()).append_chars((__tmp_123).chars());
        }
    };
    if ({ end } < { (*number.upgrade().deref()).len() - 1 }) && (!(has_sign)) {
        {
            let mut __tmp_127 =
                { { std_numpunct_char_::decimal_point(LvalueRef::bind((punct).clone())) } };
            text.with_mut(|__b0| {
                (*__b0).pop();
                (*__b0).push(__tmp_127);
                (*__b0).push(0)
            })
        };
        end.prefix_inc();
    }
    ({
        basic_string_append_182(
            LvalueRef::bind(text.as_pointer()),
            LvalueRef::bind((number).clone()),
            end,
            usize::MAX,
        )
    });
    __return.write((*text.borrow_mut()).take_chars());
    return;
}
pub fn __write_number_167(
    number: std_basic_string_view_char__std_char_traits_char__,
    mut prefix: usize,
    mut pads_with_zeros: bool,
    context: LvalueRef<std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_ >,
    spec: LvalueRef<Const<std___format___spec>>,
) -> std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___ {
    let context = context.as_pointer();
    let spec = spec.const_cast();
    let number: Value<std_basic_string_view_char__std_char_traits_char__> =
        Rc::new(RefCell::new(number));
    object!(text, Vec<i8>, |text| {
        temporary!(__tmp_128: Value<CxxAllocator<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(__tmp_128 = Rc::new(RefCell::new(CxxAllocator::zero_init())));
            basic_string_construct_165(
                text.clone(),
                {
                    std_basic_string_view_char__std_char_traits_char__::begin(LvalueRef::bind(
                        number.as_pointer(),
                    ))
                },
                {
                    std_basic_string_view_char__std_char_traits_char__::end(LvalueRef::bind(
                        number.as_pointer(),
                    ))
                },
                LvalueRef::bind(__tmp_128.as_pointer()),
            )
        }
    });
    if (field!(spec, localized).read()) && (pads_with_zeros) {
        {
            temporary!(__tmp_130: Value<std_locale > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_129: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                (*text.borrow_mut()) = (temporary!(__tmp_129,   { temporary!(__tmp_130,   { std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_::locale ( LvalueRef::bind((context ).clone()) , __tmp_130.as_pointer() , ) }   ); __localize_181 ( __tmp_129.as_pointer() , LvalueRef ::bind ( text .as_pointer() ) , prefix , LvalueRef ::bind ( __tmp_130.as_pointer() ) , ) }   ) ).with_mut(|__v: &mut Vec<i8>| __v.take_chars()) ;
            }
        };
    }
    if (!(field!(spec, align).read() != 0)) && (field!(spec, zero).read()) && (pads_with_zeros) {
        let mut width: usize = {
            std___format___spec::_M_get_width_1_class_std_basic_format_context_class_std_back_insert_iterator_class_std_basic_string_char_____char_ ( LvalueRef::bind((spec ).clone()) , LvalueRef ::bind ( (context ).clone() ) , )
        };
        if width > ((*text.borrow()).len() - 1) {
            {
                basic_string_insert_183(
                    LvalueRef::bind(text.as_pointer()),
                    prefix,
                    { (width).wrapping_sub((*text.borrow()).len() - 1) },
                    ('0' as i8) as i8,
                )
            };
        }
    }
    return {
        __write_padded_179(
            { basic_string_convert_164(LvalueRef::bind(text.as_pointer())) },
            { (*text.borrow()).len() - 1 },
            LvalueRef::bind((context).clone()),
            LvalueRef::bind((spec).clone()),
            if field!(spec, align).read() != 0 {
                field!(spec, align).read()
            } else {
                '>' as i8
            },
            if field!(spec, align).read() != 0 {
                field!(spec, fill).read()
            } else {
                32 as u32
            },
        )
    };
}
pub fn __append_escaped_184(
    out: LvalueRef<Vec<i8>>,
    text: std_basic_string_view_char__std_char_traits_char__,
    mut i: usize,
    mut c: std___format___code_point,
    mut quote: i8,
) {
    let out = out.as_pointer();
    let text: Value<std_basic_string_view_char__std_char_traits_char__> =
        Rc::new(RefCell::new(text));
    let escape: Value<FnPtr<fn(i8)>> = Rc::new(RefCell::new(lambda!(
        {
            let out: Ptr<Vec<i8>> = (out).clone();
        },
        |mut letter: i8| {
            out.with_mut(|__b0| {
                (*__b0).pop();
                (*__b0).push(('\\' as i8) as i8);
                (*__b0).push(0)
            });
            {
                let mut __tmp_131 = { letter as i8 };
                out.with_mut(|__b0| {
                    (*__b0).pop();
                    (*__b0).push(__tmp_131);
                    (*__b0).push(0)
                })
            };
        }
    )));
    let number: Value<FnPtr<fn(i8, u32)>> = Rc::new(RefCell::new(lambda!(
        {
            let escape: Ptr<FnPtr<fn(i8)>> = escape.as_pointer();
            let out: Ptr<Vec<i8>> = (out).clone();
        },
        |mut letter: i8, mut value: u32| {
            {
                (*escape.upgrade().deref()).call(letter)
            };
            out.with_mut(|__b0| {
                (*__b0).pop();
                (*__b0).push(('{' as i8) as i8);
                (*__b0).push(0)
            });
            let digits: Value<Box<[i8]>> =
                Rc::new(RefCell::new((0..8).map(|_| 0_i8).collect::<Box<[i8]>>()));
            let mut end: Ptr<i8> = {
                ({
                    to_chars_131(
                        digits.decay(),
                        digits.decay().offset((8) as isize),
                        value,
                        16,
                    )
                })
                .ptr
                .clone()
            };
            {
                let mut p: Ptr<i8> = digits.decay();
                'loop_: while { (p).clone() } != { (end).clone() } {
                    'for_body: {
                        {
                            let mut __tmp_132 = { (p.read()) as i8 };
                            out.with_mut(|__b0| {
                                (*__b0).pop();
                                (*__b0).push(__tmp_132);
                                (*__b0).push(0)
                            })
                        };
                    }
                    p.prefix_inc();
                }
            }
            out.with_mut(|__b0| {
                (*__b0).pop();
                (*__b0).push(('}' as i8) as i8);
                (*__b0).push(0)
            });
        }
    )));
    if c.value == (('\t' as i8) as u32) {
        {
            (*escape.borrow()).call('t' as i8)
        };
    } else if c.value == (('\n' as i8) as u32) {
        {
            (*escape.borrow()).call('n' as i8)
        };
    } else if c.value == (('\r' as i8) as u32) {
        {
            (*escape.borrow()).call('r' as i8)
        };
    } else if (c.value == (('\\' as i8) as u32)) || (c.value == (quote as u32)) {
        {
            (*escape.borrow()).call(c.value as i8)
        };
    } else if (c.value == 65533_u32)
        && (((({
            std_basic_string_view_char__std_char_traits_char__::operator_index(
                LvalueRef::bind(text.as_pointer()),
                i,
            )
        })
        .const_cast()
        .read()) as i32)
            != (-17_i8 as i32))
        && (((({
            std_basic_string_view_char__std_char_traits_char__::operator_index(
                LvalueRef::bind(text.as_pointer()),
                i,
            )
        })
        .const_cast()
        .read()) as i32)
            != (-3_i8 as i32))
    {
        {
            let mut j: i32 = 0;
            'loop_: while j < c.size {
                'for_body: {
                    {
                        (*number.borrow()).call(
                            'x' as i8,
                            ((({
                                std_basic_string_view_char__std_char_traits_char__::operator_index(
                                    LvalueRef::bind(text.as_pointer()),
                                    (i).wrapping_add(j as usize),
                                )
                            })
                            .const_cast()
                            .read()) as u8) as u32,
                        )
                    };
                }
                j.prefix_inc();
            }
        }
    } else if (c.value < 32_u32)
        || ((c.value >= 127_u32) && (c.value <= 160_u32))
        || (c.value == 173_u32)
        || ((c.value >= 8192_u32) && (c.value <= 8207_u32))
        || ((c.value >= 8232_u32) && (c.value <= 8239_u32))
        || ((c.value >= 8287_u32) && (c.value <= 8303_u32))
        || (c.value == 12288_u32)
        || (c.value == 65279_u32)
        || ((c.value >= 55296_u32) && (c.value <= 63743_u32))
        || ((i == 0_usize) && ({ __extends_grapheme_174(c.value) }))
    {
        {
            (*number.borrow()).call('u' as i8, c.value)
        };
    } else {
        {
            __append_172(LvalueRef::bind((out).clone()), c.value)
        };
    }
}
pub fn __escape_185(
    __return: Ptr<Vec<i8>>,
    text: std_basic_string_view_char__std_char_traits_char__,
    mut quote: i8,
) {
    let text: Value<std_basic_string_view_char__std_char_traits_char__> =
        Rc::new(RefCell::new(text));
    let out: Value<Vec<i8>> = Rc::new(RefCell::new(vec![0]));
    let _dtor_out = DestroyGuard::new(&out);
    out.with_mut(|__b0| {
        (*__b0).pop();
        (*__b0).push(quote as i8);
        (*__b0).push(0)
    });
    {
        let mut i: usize = 0_usize;
        'loop_: while i
            < ({
                std_basic_string_view_char__std_char_traits_char__::size(LvalueRef::bind(
                    text.as_pointer(),
                ))
            })
        {
            let mut c: std___format___code_point =
                { __decode_171({ (*text.borrow()).clone() }, i) };
            {
                __append_escaped_184(
                    LvalueRef::bind(out.as_pointer()),
                    { (*text.borrow()).clone() },
                    i,
                    c,
                    quote,
                )
            };
            i = { (i).wrapping_add(c.size as usize) };
        }
    }
    out.with_mut(|__b0| {
        (*__b0).pop();
        (*__b0).push(quote as i8);
        (*__b0).push(0)
    });
    __return.write((*out.borrow_mut()).take_chars());
    return;
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(40)]
pub struct std___format___string_formatter_char_ {
    #[offset(0)]
    #[byte_size(40)]
    _M_spec: std___format___spec,
}
impl std___format___string_formatter_char_ {
    pub fn parse(
        this: LvalueRef<Self>,
        context: LvalueRef<std_basic_format_parse_context_char_>,
    ) -> Ptr<i8> {
        let this = this.as_pointer();
        let context = context.as_pointer();
        object!(
            parser,
            std___format___spec_parser_char_::constructor_1(LvalueRef::bind((context).clone()))
        );
        {
            std___format___spec_parser_char_::fill_and_align(LvalueRef::bind(parser.as_pointer()))
        };
        {
            std___format___spec_parser_char_::width(LvalueRef::bind(parser.as_pointer()))
        };
        {
            std___format___spec_parser_char_::precision(LvalueRef::bind(parser.as_pointer()))
        };
        {
            std___format___spec_parser_char_::type_(
                LvalueRef::bind(parser.as_pointer()),
                Ptr::<i8>::from_string_literal(b"s?"),
            )
        };
        field!(this, _M_spec).write({ (*parser.borrow()).spec });
        return { (*parser.borrow()).first.clone() };
    }
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn format_3_class_std_back_insert_iterator_class_std_basic_string_char___(
        this: LvalueRef<Const<Self>>,
        mut text: std_basic_string_view_char__std_char_traits_char__,
        context: LvalueRef<std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_ >,
    ) -> std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___
    {
        let this = this.const_cast();
        let context = context.as_pointer();
        if (field!(field!(this, _M_spec), type_).read() as i32) == (('?' as i8) as i32) {
            object!(escaped, Vec<i8>, |escaped| ({
                __escape_185(escaped.clone(), (text).clone(), '\"' as i8)
            }));
            return {
                std___format___string_formatter_char_::_M_format_4_class_std_back_insert_iterator_class_std_basic_string_char___ ( LvalueRef::bind(this.clone()) ,   { basic_string_convert_164 ( LvalueRef ::bind ( escaped .as_pointer() ) , ) }   , LvalueRef ::bind ( (context ).clone() ) , )
            };
        }
        return {
            std___format___string_formatter_char_::_M_format_4_class_std_back_insert_iterator_class_std_basic_string_char___ ( LvalueRef::bind(this.clone()) , text , LvalueRef ::bind ( (context ).clone() ) , )
        };
    }
    fn _M_format_4_class_std_back_insert_iterator_class_std_basic_string_char___(
        this: LvalueRef<Const<Self>>,
        text: std_basic_string_view_char__std_char_traits_char__,
        context: LvalueRef<std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_ >,
    ) -> std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___
    {
        let this = this.const_cast();
        let context = context.as_pointer();
        let text: Value<std_basic_string_view_char__std_char_traits_char__> =
            Rc::new(RefCell::new(text));
        let mut width: usize = 0_usize;
        if (field!(field!(this, _M_spec), has_width).read())
            || (field!(field!(this, _M_spec), has_precision).read())
        {
            width = {
                __truncate_175(
                    LvalueRef::bind(text.as_pointer()),
                    if field!(field!(this, _M_spec), has_precision).read() {
                        {
                            std___format___spec::_M_get_precision_2_class_std_basic_format_context_class_std_back_insert_iterator_class_std_basic_string_char_____char_ ( LvalueRef::bind(field_ptr!(this , _M_spec) ) , LvalueRef ::bind ( (context ).clone() ) , )
                        }
                    } else {
                        -1_i32 as usize
                    },
                )
            };
        }
        return {
            __write_padded_179(
                { (*text.borrow()).clone() },
                width,
                LvalueRef::bind((context).clone()),
                LvalueRef::bind(field_ptr!(this, _M_spec)),
                if field!(field!(this, _M_spec), align).read() != 0 {
                    field!(field!(this, _M_spec), align).read()
                } else {
                    '<' as i8
                },
                field!(field!(this, _M_spec), fill).read(),
            )
        };
    }
}
impl Default for std___format___string_formatter_char_ {
    fn default() -> Self {
        {
            std___format___string_formatter_char_ {
                _M_spec: <std___format___spec>::default(),
            }
        }
    }
}
pub fn __write_digits_166(
    mut end: Ptr<i8>,
    mut value: u128,
    mut base: u32,
    upper: bool,
) -> Ptr<i8> {
    let upper: Value<bool> = Rc::new(RefCell::new(upper));
    let digit: Value<FnPtr<fn(u32) -> i8>> = Rc::new(RefCell::new(lambda!(
        {
            let upper: Ptr<bool> = upper.as_pointer();
        },
        |mut n: u32| -> i8 {
            return if n < 10_u32 {
                (('0' as i8) as u32).wrapping_add(n)
            } else {
                (((if upper.read() { 'A' as i8 } else { 'a' as i8 }) as u32).wrapping_add(n))
                    .wrapping_sub(10_u32)
            } as i8;
        }
    )));
    'loop_: while value > ((<u64>::MAX) as u128) {
        let __rhs = { (*digit.borrow()).call(((value).wrapping_rem(base as u128)) as u32) };
        (*end.prefix_dec()).write(__rhs);
        value = { (value).wrapping_div(base as u128) };
    }
    let mut rest: u64 = value as u64;
    let mut __do_while = true;
    'loop_: while __do_while || (rest != 0_u64) {
        __do_while = false;
        let __rhs = { (*digit.borrow()).call(((rest).wrapping_rem(base as u64)) as u32) };
        (*end.prefix_dec()).write(__rhs);
        rest = { (rest).wrapping_div(base as u64) };
    }
    return (end).clone();
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(40)]
pub struct std___format___integer_formatter_char___s__ {
    #[offset(0)]
    #[byte_size(40)]
    pub _M_spec: std___format___spec,
}
impl std___format___integer_formatter_char___s__ {
    pub fn parse(
        this: LvalueRef<Self>,
        context: LvalueRef<std_basic_format_parse_context_char_>,
    ) -> Ptr<i8> {
        let this = this.as_pointer();
        let context = context.as_pointer();
        object!(
            parser,
            std___format___spec_parser_char_::constructor_1(LvalueRef::bind((context).clone()))
        );
        {
            std___format___spec_parser_char_::fill_and_align(LvalueRef::bind(parser.as_pointer()))
        };
        {
            std___format___spec_parser_char_::sign(LvalueRef::bind(parser.as_pointer()))
        };
        let __rhs = {
            std___format___spec_parser_char_::flag(LvalueRef::bind(parser.as_pointer()), '#' as i8)
        };
        (*parser.borrow_mut()).spec.alternate = __rhs;
        let __rhs = {
            std___format___spec_parser_char_::flag(LvalueRef::bind(parser.as_pointer()), '0' as i8)
        };
        (*parser.borrow_mut()).spec.zero = __rhs;
        {
            std___format___spec_parser_char_::width(LvalueRef::bind(parser.as_pointer()))
        };
        let __rhs = {
            std___format___spec_parser_char_::flag(LvalueRef::bind(parser.as_pointer()), 'L' as i8)
        };
        (*parser.borrow_mut()).spec.localized = __rhs;
        {
            std___format___spec_parser_char_::type_(
                LvalueRef::bind(parser.as_pointer()),
                if (('s' as i8) as i32) == (('s' as i8) as i32) {
                    Ptr::<i8>::from_string_literal(b"bBdoxXs")
                } else {
                    if (('s' as i8) as i32) == (('c' as i8) as i32) {
                        Ptr::<i8>::from_string_literal(b"bBcdoxX?")
                    } else {
                        Ptr::<i8>::from_string_literal(b"bBcdoxX")
                    }
                },
            )
        };
        field!(this, _M_spec).write({ (*parser.borrow()).spec });
        if (field!(field!(this, _M_spec), type_).read() as i32) == 0 {
            field!(field!(this, _M_spec), type_).write('s' as i8);
        }
        if ((('s' as i8) as i32) != (('d' as i8) as i32))
            && (((field!(field!(this, _M_spec), type_).read() as i32) == (('s' as i8) as i32))
                || ((field!(field!(this, _M_spec), type_).read() as i32) == (('?' as i8) as i32)))
            && ((field!(field!(this, _M_spec), sign).read() != 0)
                || (field!(field!(this, _M_spec), alternate).read())
                || (field!(field!(this, _M_spec), zero).read()))
        {
            {
                __throw_format_error_163(if (('s' as i8) as i32) == (('s' as i8) as i32) {
                    Ptr::<i8 >::from_string_literal(b"format error: format-spec contains invalid formatting options for \'bool\'" )
                } else {
                    Ptr::<i8 >::from_string_literal(b"format error: format-spec contains invalid formatting options for \'charT\'" )
                })
            };
        }
        return { (*parser.borrow()).first.clone() };
    }
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn _M_format_text_3_class_std_back_insert_iterator_class_std_basic_string_char___(
        this: LvalueRef<Const<Self>>,
        text: std_basic_string_view_char__std_char_traits_char__,
        context: LvalueRef<std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_ >,
    ) -> std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___
    {
        let this = this.const_cast();
        let context = context.as_pointer();
        let text: Value<std_basic_string_view_char__std_char_traits_char__> =
            Rc::new(RefCell::new(text));
        return {
            __write_padded_179(
                { (*text.borrow()).clone() },
                {
                    std_basic_string_view_char__std_char_traits_char__::size(LvalueRef::bind(
                        text.as_pointer(),
                    ))
                },
                LvalueRef::bind((context).clone()),
                LvalueRef::bind(field_ptr!(this, _M_spec)),
                if field!(field!(this, _M_spec), align).read() != 0 {
                    field!(field!(this, _M_spec), align).read()
                } else {
                    '<' as i8
                },
                field!(field!(this, _M_spec), fill).read(),
            )
        };
    }
    pub fn _M_format_char_4_class_std_back_insert_iterator_class_std_basic_string_char___(
        this: LvalueRef<Const<Self>>,
        c: i8,
        context: LvalueRef<std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_ >,
    ) -> std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___
    {
        let this = this.const_cast();
        let context = context.as_pointer();
        let c: Value<i8> = Rc::new(RefCell::new(c));
        if (field!(field!(this, _M_spec), type_).read() as i32) == (('?' as i8) as i32) {
            object!(escaped, Vec<i8>, |escaped| ({
                __escape_185(
                    escaped.clone(),
                    {
                        let __v: Value<std_basic_string_view_char__std_char_traits_char__> =
                            Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                        std_basic_string_view_char__std_char_traits_char__::constructor_3(
                            __v.as_pointer(),
                            c.as_pointer(),
                            1_usize,
                        );
                        Rc::try_unwrap(__v).ok().unwrap().into_inner()
                    },
                    '\'' as i8,
                )
            }));
            return {
                std___format___integer_formatter_char___s__::_M_format_text_3_class_std_back_insert_iterator_class_std_basic_string_char___ ( LvalueRef::bind(this.clone()) ,   { basic_string_convert_164 ( LvalueRef ::bind ( escaped .as_pointer() ) , ) }   , LvalueRef ::bind ( (context ).clone() ) , )
            };
        }
        return {
            std___format___integer_formatter_char___s__::_M_format_text_3_class_std_back_insert_iterator_class_std_basic_string_char___ ( LvalueRef::bind(this.clone()) , { let __v: Value<std_basic_string_view_char__std_char_traits_char__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std_basic_string_view_char__std_char_traits_char__::constructor_3(__v.as_pointer(),   c .as_pointer()   , 1_usize ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } , LvalueRef ::bind ( (context ).clone() ) , )
        };
    }
    pub fn _M_format_integer_5_class_std_back_insert_iterator_class_std_basic_string_char___(
        this: LvalueRef<Const<Self>>,
        mut negative: bool,
        mut value: u128,
        context: LvalueRef<std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_ >,
    ) -> std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___
    {
        let this = this.const_cast();
        let context = context.as_pointer();
        let mut type_: i8 = field!(field!(this, _M_spec), type_).read();
        if (type_ as i32) == (('c' as i8) as i32) {
            let mut limit: u128 = (<i8>::MAX) as u128;
            if if negative {
                (!(true)) || (value > (limit).wrapping_add(1_u128))
            } else {
                value > limit
            } {
                {
                    __throw_format_error_163(Ptr::<i8>::from_string_literal(
                        b"format error: integer not representable as character",
                    ))
                };
            }
            let mut c: i8 = value as i8;
            return {
                std___format___integer_formatter_char___s__::_M_format_char_4_class_std_back_insert_iterator_class_std_basic_string_char___ ( LvalueRef::bind(this.clone()) , if negative {   - ( c as i32 ) as i8   } else { c } , LvalueRef ::bind ( (context ).clone() ) , )
            };
        }
        let buffer: Value<Box<[i8]>> =
            Rc::new(RefCell::new((0..131).map(|_| 0_i8).collect::<Box<[i8]>>()));
        let mut end: Ptr<i8> = buffer
            .decay()
            .offset((::std::mem::size_of::<[i8; 131]>()) as isize);
        let mut base: u32 = if ((type_ as i32) == (('b' as i8) as i32))
            || ((type_ as i32) == (('B' as i8) as i32))
        {
            2
        } else {
            if (type_ as i32) == (('o' as i8) as i32) {
                8
            } else {
                if ((type_ as i32) == (('x' as i8) as i32))
                    || ((type_ as i32) == (('X' as i8) as i32))
                {
                    16
                } else {
                    10
                }
            }
        } as u32;
        let mut digits: Ptr<i8> = {
            __write_digits_166(
                (end).clone(),
                value,
                base,
                (type_ as i32) == (('X' as i8) as i32),
            )
        };
        let mut begin: Ptr<i8> = (digits).clone();
        if (field!(field!(this, _M_spec), alternate).read())
            && (base != 10_u32)
            && (!((base == 8_u32) && (value == 0_u128)))
        {
            if base != 8_u32 {
                (*begin.prefix_dec()).write(type_);
            }
            (*begin.prefix_dec()).write('0' as i8);
        }
        if negative {
            (*begin.prefix_dec()).write('-' as i8);
        } else if ((field!(field!(this, _M_spec), sign).read() as i32) == (('+' as i8) as i32))
            || ((field!(field!(this, _M_spec), sign).read() as i32) == ((' ' as i8) as i32))
        {
            (*begin.prefix_dec()).write(field!(field!(this, _M_spec), sign).read());
        }
        return {
            __write_number_167(
                {
                    let __v: Value<std_basic_string_view_char__std_char_traits_char__> =
                        Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                    std_basic_string_view_char__std_char_traits_char__::constructor_3(
                        __v.as_pointer(),
                        (begin).clone(),
                        (((end).clone() - (begin).clone()) as i64) as usize,
                    );
                    Rc::try_unwrap(__v).ok().unwrap().into_inner()
                },
                ((digits - (begin).clone()) as i64) as usize,
                true,
                LvalueRef::bind((context).clone()),
                LvalueRef::bind(field_ptr!(this, _M_spec)),
            )
        };
    }
    pub fn _M_format_value_6_unsigned_int_class_std_back_insert_iterator_class_std_basic_string_char___(
        this: LvalueRef<Const<Self>>,
        mut value: u32,
        context: LvalueRef<std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_ >,
    ) -> std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___
    {
        let this = this.const_cast();
        let context = context.as_pointer();
        let mut magnitude: u128 = value as u128;
        let mut negative: bool = value < 0_u32;
        return {
            std___format___integer_formatter_char___s__::_M_format_integer_5_class_std_back_insert_iterator_class_std_basic_string_char___ ( LvalueRef::bind(this.clone()) , negative , if negative { ( 0_u128 ) . wrapping_sub ( magnitude ) } else { magnitude } , LvalueRef ::bind ( (context ).clone() ) , )
        };
    }
}
impl Default for std___format___integer_formatter_char___s__ {
    fn default() -> Self {
        {
            std___format___integer_formatter_char___s__ {
                _M_spec: <std___format___spec>::default(),
            }
        }
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(40)]
pub struct std___format___integer_formatter_char___c__ {
    #[offset(0)]
    #[byte_size(40)]
    pub _M_spec: std___format___spec,
}
impl std___format___integer_formatter_char___c__ {
    pub fn parse(
        this: LvalueRef<Self>,
        context: LvalueRef<std_basic_format_parse_context_char_>,
    ) -> Ptr<i8> {
        let this = this.as_pointer();
        let context = context.as_pointer();
        object!(
            parser,
            std___format___spec_parser_char_::constructor_1(LvalueRef::bind((context).clone()))
        );
        {
            std___format___spec_parser_char_::fill_and_align(LvalueRef::bind(parser.as_pointer()))
        };
        {
            std___format___spec_parser_char_::sign(LvalueRef::bind(parser.as_pointer()))
        };
        let __rhs = {
            std___format___spec_parser_char_::flag(LvalueRef::bind(parser.as_pointer()), '#' as i8)
        };
        (*parser.borrow_mut()).spec.alternate = __rhs;
        let __rhs = {
            std___format___spec_parser_char_::flag(LvalueRef::bind(parser.as_pointer()), '0' as i8)
        };
        (*parser.borrow_mut()).spec.zero = __rhs;
        {
            std___format___spec_parser_char_::width(LvalueRef::bind(parser.as_pointer()))
        };
        let __rhs = {
            std___format___spec_parser_char_::flag(LvalueRef::bind(parser.as_pointer()), 'L' as i8)
        };
        (*parser.borrow_mut()).spec.localized = __rhs;
        {
            std___format___spec_parser_char_::type_(
                LvalueRef::bind(parser.as_pointer()),
                if (('c' as i8) as i32) == (('s' as i8) as i32) {
                    Ptr::<i8>::from_string_literal(b"bBdoxXs")
                } else {
                    if (('c' as i8) as i32) == (('c' as i8) as i32) {
                        Ptr::<i8>::from_string_literal(b"bBcdoxX?")
                    } else {
                        Ptr::<i8>::from_string_literal(b"bBcdoxX")
                    }
                },
            )
        };
        field!(this, _M_spec).write({ (*parser.borrow()).spec });
        if (field!(field!(this, _M_spec), type_).read() as i32) == 0 {
            field!(field!(this, _M_spec), type_).write('c' as i8);
        }
        if ((('c' as i8) as i32) != (('d' as i8) as i32))
            && (((field!(field!(this, _M_spec), type_).read() as i32) == (('c' as i8) as i32))
                || ((field!(field!(this, _M_spec), type_).read() as i32) == (('?' as i8) as i32)))
            && ((field!(field!(this, _M_spec), sign).read() != 0)
                || (field!(field!(this, _M_spec), alternate).read())
                || (field!(field!(this, _M_spec), zero).read()))
        {
            {
                __throw_format_error_163(if (('c' as i8) as i32) == (('s' as i8) as i32) {
                    Ptr::<i8 >::from_string_literal(b"format error: format-spec contains invalid formatting options for \'bool\'" )
                } else {
                    Ptr::<i8 >::from_string_literal(b"format error: format-spec contains invalid formatting options for \'charT\'" )
                })
            };
        }
        return { (*parser.borrow()).first.clone() };
    }
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn _M_format_text_3_class_std_back_insert_iterator_class_std_basic_string_char___(
        this: LvalueRef<Const<Self>>,
        text: std_basic_string_view_char__std_char_traits_char__,
        context: LvalueRef<std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_ >,
    ) -> std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___
    {
        let this = this.const_cast();
        let context = context.as_pointer();
        let text: Value<std_basic_string_view_char__std_char_traits_char__> =
            Rc::new(RefCell::new(text));
        return {
            __write_padded_179(
                { (*text.borrow()).clone() },
                {
                    std_basic_string_view_char__std_char_traits_char__::size(LvalueRef::bind(
                        text.as_pointer(),
                    ))
                },
                LvalueRef::bind((context).clone()),
                LvalueRef::bind(field_ptr!(this, _M_spec)),
                if field!(field!(this, _M_spec), align).read() != 0 {
                    field!(field!(this, _M_spec), align).read()
                } else {
                    '<' as i8
                },
                field!(field!(this, _M_spec), fill).read(),
            )
        };
    }
    pub fn _M_format_char_4_class_std_back_insert_iterator_class_std_basic_string_char___(
        this: LvalueRef<Const<Self>>,
        c: i8,
        context: LvalueRef<std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_ >,
    ) -> std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___
    {
        let this = this.const_cast();
        let context = context.as_pointer();
        let c: Value<i8> = Rc::new(RefCell::new(c));
        if (field!(field!(this, _M_spec), type_).read() as i32) == (('?' as i8) as i32) {
            object!(escaped, Vec<i8>, |escaped| ({
                __escape_185(
                    escaped.clone(),
                    {
                        let __v: Value<std_basic_string_view_char__std_char_traits_char__> =
                            Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                        std_basic_string_view_char__std_char_traits_char__::constructor_3(
                            __v.as_pointer(),
                            c.as_pointer(),
                            1_usize,
                        );
                        Rc::try_unwrap(__v).ok().unwrap().into_inner()
                    },
                    '\'' as i8,
                )
            }));
            return {
                std___format___integer_formatter_char___c__::_M_format_text_3_class_std_back_insert_iterator_class_std_basic_string_char___ ( LvalueRef::bind(this.clone()) ,   { basic_string_convert_164 ( LvalueRef ::bind ( escaped .as_pointer() ) , ) }   , LvalueRef ::bind ( (context ).clone() ) , )
            };
        }
        return {
            std___format___integer_formatter_char___c__::_M_format_text_3_class_std_back_insert_iterator_class_std_basic_string_char___ ( LvalueRef::bind(this.clone()) , { let __v: Value<std_basic_string_view_char__std_char_traits_char__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std_basic_string_view_char__std_char_traits_char__::constructor_3(__v.as_pointer(),   c .as_pointer()   , 1_usize ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } , LvalueRef ::bind ( (context ).clone() ) , )
        };
    }
    pub fn _M_format_integer_5_class_std_back_insert_iterator_class_std_basic_string_char___(
        this: LvalueRef<Const<Self>>,
        mut negative: bool,
        mut value: u128,
        context: LvalueRef<std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_ >,
    ) -> std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___
    {
        let this = this.const_cast();
        let context = context.as_pointer();
        let mut type_: i8 = field!(field!(this, _M_spec), type_).read();
        if (type_ as i32) == (('c' as i8) as i32) {
            let mut limit: u128 = (<i8>::MAX) as u128;
            if if negative {
                (!(true)) || (value > (limit).wrapping_add(1_u128))
            } else {
                value > limit
            } {
                {
                    __throw_format_error_163(Ptr::<i8>::from_string_literal(
                        b"format error: integer not representable as character",
                    ))
                };
            }
            let mut c: i8 = value as i8;
            return {
                std___format___integer_formatter_char___c__::_M_format_char_4_class_std_back_insert_iterator_class_std_basic_string_char___ ( LvalueRef::bind(this.clone()) , if negative {   - ( c as i32 ) as i8   } else { c } , LvalueRef ::bind ( (context ).clone() ) , )
            };
        }
        let buffer: Value<Box<[i8]>> =
            Rc::new(RefCell::new((0..131).map(|_| 0_i8).collect::<Box<[i8]>>()));
        let mut end: Ptr<i8> = buffer
            .decay()
            .offset((::std::mem::size_of::<[i8; 131]>()) as isize);
        let mut base: u32 = if ((type_ as i32) == (('b' as i8) as i32))
            || ((type_ as i32) == (('B' as i8) as i32))
        {
            2
        } else {
            if (type_ as i32) == (('o' as i8) as i32) {
                8
            } else {
                if ((type_ as i32) == (('x' as i8) as i32))
                    || ((type_ as i32) == (('X' as i8) as i32))
                {
                    16
                } else {
                    10
                }
            }
        } as u32;
        let mut digits: Ptr<i8> = {
            __write_digits_166(
                (end).clone(),
                value,
                base,
                (type_ as i32) == (('X' as i8) as i32),
            )
        };
        let mut begin: Ptr<i8> = (digits).clone();
        if (field!(field!(this, _M_spec), alternate).read())
            && (base != 10_u32)
            && (!((base == 8_u32) && (value == 0_u128)))
        {
            if base != 8_u32 {
                (*begin.prefix_dec()).write(type_);
            }
            (*begin.prefix_dec()).write('0' as i8);
        }
        if negative {
            (*begin.prefix_dec()).write('-' as i8);
        } else if ((field!(field!(this, _M_spec), sign).read() as i32) == (('+' as i8) as i32))
            || ((field!(field!(this, _M_spec), sign).read() as i32) == ((' ' as i8) as i32))
        {
            (*begin.prefix_dec()).write(field!(field!(this, _M_spec), sign).read());
        }
        return {
            __write_number_167(
                {
                    let __v: Value<std_basic_string_view_char__std_char_traits_char__> =
                        Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                    std_basic_string_view_char__std_char_traits_char__::constructor_3(
                        __v.as_pointer(),
                        (begin).clone(),
                        (((end).clone() - (begin).clone()) as i64) as usize,
                    );
                    Rc::try_unwrap(__v).ok().unwrap().into_inner()
                },
                ((digits - (begin).clone()) as i64) as usize,
                true,
                LvalueRef::bind((context).clone()),
                LvalueRef::bind(field_ptr!(this, _M_spec)),
            )
        };
    }
    pub fn _M_format_value_6_unsigned_char_class_std_back_insert_iterator_class_std_basic_string_char___(
        this: LvalueRef<Const<Self>>,
        mut value: u8,
        context: LvalueRef<std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_ >,
    ) -> std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___
    {
        let this = this.const_cast();
        let context = context.as_pointer();
        let mut magnitude: u128 = value as u128;
        let mut negative: bool = (value as i32) < 0;
        return {
            std___format___integer_formatter_char___c__::_M_format_integer_5_class_std_back_insert_iterator_class_std_basic_string_char___ ( LvalueRef::bind(this.clone()) , negative , if negative { ( 0_u128 ) . wrapping_sub ( magnitude ) } else { magnitude } , LvalueRef ::bind ( (context ).clone() ) , )
        };
    }
}
impl Default for std___format___integer_formatter_char___c__ {
    fn default() -> Self {
        {
            std___format___integer_formatter_char___c__ {
                _M_spec: <std___format___spec>::default(),
            }
        }
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(40)]
pub struct std___format___integer_formatter_char___d__ {
    #[offset(0)]
    #[byte_size(40)]
    pub _M_spec: std___format___spec,
}
impl std___format___integer_formatter_char___d__ {
    pub fn parse(
        this: LvalueRef<Self>,
        context: LvalueRef<std_basic_format_parse_context_char_>,
    ) -> Ptr<i8> {
        let this = this.as_pointer();
        let context = context.as_pointer();
        object!(
            parser,
            std___format___spec_parser_char_::constructor_1(LvalueRef::bind((context).clone()))
        );
        {
            std___format___spec_parser_char_::fill_and_align(LvalueRef::bind(parser.as_pointer()))
        };
        {
            std___format___spec_parser_char_::sign(LvalueRef::bind(parser.as_pointer()))
        };
        let __rhs = {
            std___format___spec_parser_char_::flag(LvalueRef::bind(parser.as_pointer()), '#' as i8)
        };
        (*parser.borrow_mut()).spec.alternate = __rhs;
        let __rhs = {
            std___format___spec_parser_char_::flag(LvalueRef::bind(parser.as_pointer()), '0' as i8)
        };
        (*parser.borrow_mut()).spec.zero = __rhs;
        {
            std___format___spec_parser_char_::width(LvalueRef::bind(parser.as_pointer()))
        };
        let __rhs = {
            std___format___spec_parser_char_::flag(LvalueRef::bind(parser.as_pointer()), 'L' as i8)
        };
        (*parser.borrow_mut()).spec.localized = __rhs;
        {
            std___format___spec_parser_char_::type_(
                LvalueRef::bind(parser.as_pointer()),
                if (('d' as i8) as i32) == (('s' as i8) as i32) {
                    Ptr::<i8>::from_string_literal(b"bBdoxXs")
                } else {
                    if (('d' as i8) as i32) == (('c' as i8) as i32) {
                        Ptr::<i8>::from_string_literal(b"bBcdoxX?")
                    } else {
                        Ptr::<i8>::from_string_literal(b"bBcdoxX")
                    }
                },
            )
        };
        field!(this, _M_spec).write({ (*parser.borrow()).spec });
        if (field!(field!(this, _M_spec), type_).read() as i32) == 0 {
            field!(field!(this, _M_spec), type_).write('d' as i8);
        }
        {}
        return { (*parser.borrow()).first.clone() };
    }
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn _M_format_text_3_class_std_back_insert_iterator_class_std_basic_string_char___(
        this: LvalueRef<Const<Self>>,
        text: std_basic_string_view_char__std_char_traits_char__,
        context: LvalueRef<std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_ >,
    ) -> std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___
    {
        let this = this.const_cast();
        let context = context.as_pointer();
        let text: Value<std_basic_string_view_char__std_char_traits_char__> =
            Rc::new(RefCell::new(text));
        return {
            __write_padded_179(
                { (*text.borrow()).clone() },
                {
                    std_basic_string_view_char__std_char_traits_char__::size(LvalueRef::bind(
                        text.as_pointer(),
                    ))
                },
                LvalueRef::bind((context).clone()),
                LvalueRef::bind(field_ptr!(this, _M_spec)),
                if field!(field!(this, _M_spec), align).read() != 0 {
                    field!(field!(this, _M_spec), align).read()
                } else {
                    '<' as i8
                },
                field!(field!(this, _M_spec), fill).read(),
            )
        };
    }
    pub fn _M_format_char_4_class_std_back_insert_iterator_class_std_basic_string_char___(
        this: LvalueRef<Const<Self>>,
        c: i8,
        context: LvalueRef<std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_ >,
    ) -> std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___
    {
        let this = this.const_cast();
        let context = context.as_pointer();
        let c: Value<i8> = Rc::new(RefCell::new(c));
        if (field!(field!(this, _M_spec), type_).read() as i32) == (('?' as i8) as i32) {
            object!(escaped, Vec<i8>, |escaped| ({
                __escape_185(
                    escaped.clone(),
                    {
                        let __v: Value<std_basic_string_view_char__std_char_traits_char__> =
                            Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                        std_basic_string_view_char__std_char_traits_char__::constructor_3(
                            __v.as_pointer(),
                            c.as_pointer(),
                            1_usize,
                        );
                        Rc::try_unwrap(__v).ok().unwrap().into_inner()
                    },
                    '\'' as i8,
                )
            }));
            return {
                std___format___integer_formatter_char___d__::_M_format_text_3_class_std_back_insert_iterator_class_std_basic_string_char___ ( LvalueRef::bind(this.clone()) ,   { basic_string_convert_164 ( LvalueRef ::bind ( escaped .as_pointer() ) , ) }   , LvalueRef ::bind ( (context ).clone() ) , )
            };
        }
        return {
            std___format___integer_formatter_char___d__::_M_format_text_3_class_std_back_insert_iterator_class_std_basic_string_char___ ( LvalueRef::bind(this.clone()) , { let __v: Value<std_basic_string_view_char__std_char_traits_char__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std_basic_string_view_char__std_char_traits_char__::constructor_3(__v.as_pointer(),   c .as_pointer()   , 1_usize ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } , LvalueRef ::bind ( (context ).clone() ) , )
        };
    }
    pub fn _M_format_integer_5_class_std_back_insert_iterator_class_std_basic_string_char___(
        this: LvalueRef<Const<Self>>,
        mut negative: bool,
        mut value: u128,
        context: LvalueRef<std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_ >,
    ) -> std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___
    {
        let this = this.const_cast();
        let context = context.as_pointer();
        let mut type_: i8 = field!(field!(this, _M_spec), type_).read();
        if (type_ as i32) == (('c' as i8) as i32) {
            let mut limit: u128 = (<i8>::MAX) as u128;
            if if negative {
                (!(true)) || (value > (limit).wrapping_add(1_u128))
            } else {
                value > limit
            } {
                {
                    __throw_format_error_163(Ptr::<i8>::from_string_literal(
                        b"format error: integer not representable as character",
                    ))
                };
            }
            let mut c: i8 = value as i8;
            return {
                std___format___integer_formatter_char___d__::_M_format_char_4_class_std_back_insert_iterator_class_std_basic_string_char___ ( LvalueRef::bind(this.clone()) , if negative {   - ( c as i32 ) as i8   } else { c } , LvalueRef ::bind ( (context ).clone() ) , )
            };
        }
        let buffer: Value<Box<[i8]>> =
            Rc::new(RefCell::new((0..131).map(|_| 0_i8).collect::<Box<[i8]>>()));
        let mut end: Ptr<i8> = buffer
            .decay()
            .offset((::std::mem::size_of::<[i8; 131]>()) as isize);
        let mut base: u32 = if ((type_ as i32) == (('b' as i8) as i32))
            || ((type_ as i32) == (('B' as i8) as i32))
        {
            2
        } else {
            if (type_ as i32) == (('o' as i8) as i32) {
                8
            } else {
                if ((type_ as i32) == (('x' as i8) as i32))
                    || ((type_ as i32) == (('X' as i8) as i32))
                {
                    16
                } else {
                    10
                }
            }
        } as u32;
        let mut digits: Ptr<i8> = {
            __write_digits_166(
                (end).clone(),
                value,
                base,
                (type_ as i32) == (('X' as i8) as i32),
            )
        };
        let mut begin: Ptr<i8> = (digits).clone();
        if (field!(field!(this, _M_spec), alternate).read())
            && (base != 10_u32)
            && (!((base == 8_u32) && (value == 0_u128)))
        {
            if base != 8_u32 {
                (*begin.prefix_dec()).write(type_);
            }
            (*begin.prefix_dec()).write('0' as i8);
        }
        if negative {
            (*begin.prefix_dec()).write('-' as i8);
        } else if ((field!(field!(this, _M_spec), sign).read() as i32) == (('+' as i8) as i32))
            || ((field!(field!(this, _M_spec), sign).read() as i32) == ((' ' as i8) as i32))
        {
            (*begin.prefix_dec()).write(field!(field!(this, _M_spec), sign).read());
        }
        return {
            __write_number_167(
                {
                    let __v: Value<std_basic_string_view_char__std_char_traits_char__> =
                        Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                    std_basic_string_view_char__std_char_traits_char__::constructor_3(
                        __v.as_pointer(),
                        (begin).clone(),
                        (((end).clone() - (begin).clone()) as i64) as usize,
                    );
                    Rc::try_unwrap(__v).ok().unwrap().into_inner()
                },
                ((digits - (begin).clone()) as i64) as usize,
                true,
                LvalueRef::bind((context).clone()),
                LvalueRef::bind(field_ptr!(this, _M_spec)),
            )
        };
    }
    pub fn _M_format_value_6___int128_class_std_back_insert_iterator_class_std_basic_string_char___(
        this: LvalueRef<Const<Self>>,
        mut value: i128,
        context: LvalueRef<std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_ >,
    ) -> std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___
    {
        let this = this.const_cast();
        let context = context.as_pointer();
        let mut magnitude: u128 = value as u128;
        let mut negative: bool = value < 0_i128;
        return {
            std___format___integer_formatter_char___d__::_M_format_integer_5_class_std_back_insert_iterator_class_std_basic_string_char___ ( LvalueRef::bind(this.clone()) , negative , if negative { ( 0_u128 ) . wrapping_sub ( magnitude ) } else { magnitude } , LvalueRef ::bind ( (context ).clone() ) , )
        };
    }
    pub fn _M_format_value_6_unsigned___int128_class_std_back_insert_iterator_class_std_basic_string_char___(
        this: LvalueRef<Const<Self>>,
        mut value: u128,
        context: LvalueRef<std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_ >,
    ) -> std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___
    {
        let this = this.const_cast();
        let context = context.as_pointer();
        let mut magnitude: u128 = value as u128;
        let mut negative: bool = value < 0_u128;
        return {
            std___format___integer_formatter_char___d__::_M_format_integer_5_class_std_back_insert_iterator_class_std_basic_string_char___ ( LvalueRef::bind(this.clone()) , negative , if negative { ( 0_u128 ) . wrapping_sub ( magnitude ) } else { magnitude } , LvalueRef ::bind ( (context ).clone() ) , )
        };
    }
}
impl Default for std___format___integer_formatter_char___d__ {
    fn default() -> Self {
        {
            std___format___integer_formatter_char___d__ {
                _M_spec: <std___format___spec>::default(),
            }
        }
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(40)]
pub struct std___format___float_formatter_char_ {
    #[offset(0)]
    #[byte_size(40)]
    _M_spec: std___format___spec,
}
impl std___format___float_formatter_char_ {
    pub fn parse(
        this: LvalueRef<Self>,
        context: LvalueRef<std_basic_format_parse_context_char_>,
    ) -> Ptr<i8> {
        let this = this.as_pointer();
        let context = context.as_pointer();
        object!(
            parser,
            std___format___spec_parser_char_::constructor_1(LvalueRef::bind((context).clone()))
        );
        {
            std___format___spec_parser_char_::fill_and_align(LvalueRef::bind(parser.as_pointer()))
        };
        {
            std___format___spec_parser_char_::sign(LvalueRef::bind(parser.as_pointer()))
        };
        let __rhs = {
            std___format___spec_parser_char_::flag(LvalueRef::bind(parser.as_pointer()), '#' as i8)
        };
        (*parser.borrow_mut()).spec.alternate = __rhs;
        let __rhs = {
            std___format___spec_parser_char_::flag(LvalueRef::bind(parser.as_pointer()), '0' as i8)
        };
        (*parser.borrow_mut()).spec.zero = __rhs;
        {
            std___format___spec_parser_char_::width(LvalueRef::bind(parser.as_pointer()))
        };
        {
            std___format___spec_parser_char_::precision(LvalueRef::bind(parser.as_pointer()))
        };
        let __rhs = {
            std___format___spec_parser_char_::flag(LvalueRef::bind(parser.as_pointer()), 'L' as i8)
        };
        (*parser.borrow_mut()).spec.localized = __rhs;
        {
            std___format___spec_parser_char_::type_(
                LvalueRef::bind(parser.as_pointer()),
                Ptr::<i8>::from_string_literal(b"aAeEfFgG"),
            )
        };
        field!(this, _M_spec).write({ (*parser.borrow()).spec });
        return { (*parser.borrow()).first.clone() };
    }
    fn _M_type(this: LvalueRef<Const<Self>>) -> i8 {
        let this = this.const_cast();
        return if ((field!(field!(this, _M_spec), type_).read() as i32) >= (('A' as i8) as i32))
            && ((field!(field!(this, _M_spec), type_).read() as i32) <= (('G' as i8) as i32))
        {
            (((field!(field!(this, _M_spec), type_).read() as i32) - (('A' as i8) as i32))
                + (('a' as i8) as i32)) as i8
        } else {
            field!(field!(this, _M_spec), type_).read()
        };
    }
    fn _M_complete(
        this: LvalueRef<Const<Self>>,
        text: LvalueRef<Vec<i8>>,
        mut prefix: usize,
        mut precision: usize,
    ) {
        let this = this.const_cast();
        let text = text.as_pointer();
        let mut exponent: usize = {
            let mut __tmp_133 = {
                if (({
                    std___format___float_formatter_char_::_M_type(LvalueRef::bind(this.clone()))
                }) as i32)
                    == (('a' as i8) as i32)
                {
                    'p' as i8
                } else {
                    'e' as i8
                }
            };
            (*text.upgrade().deref()).find_chars(&[__tmp_133], 0_usize)
        };
        if exponent == usize::MAX {
            exponent = {
                let mut __tmp_134 = {
                    if (({
                        std___format___float_formatter_char_::_M_type(LvalueRef::bind(this.clone()))
                    }) as i32)
                        == (('a' as i8) as i32)
                    {
                        'P' as i8
                    } else {
                        'E' as i8
                    }
                };
                (*text.upgrade().deref()).find_chars(&[__tmp_134], 0_usize)
            };
        }
        if exponent == usize::MAX {
            exponent = (*text.upgrade().deref()).len() - 1;
        }
        let mut digits: usize = 0_usize;
        let mut significant: bool = false;
        let mut point: bool = false;
        {
            let mut i: usize = prefix;
            'loop_: while i < exponent {
                'for_body: {
                    if ((index!(text, i).read()) as i32) == (('.' as i8) as i32) {
                        point = true;
                    } else {
                        significant = (significant)
                            || (((index!(text, i).read()) as i32) != (('0' as i8) as i32));
                        digits = { (digits).wrapping_add(significant as usize) };
                    }
                }
                i.prefix_inc();
            }
        }
        if !(significant) {
            digits = 1_usize;
        }
        let added: Value<Vec<i8>> = Rc::new(RefCell::new(vec![0]));
        let _dtor_added = DestroyGuard::new(&added);
        if !(point) {
            added.with_mut(|__b0| {
                (*__b0).pop();
                (*__b0).push('.' as i8);
                (*__b0).push(0)
            });
        }
        if (({ std___format___float_formatter_char_::_M_type(LvalueRef::bind(this.clone())) })
            as i32)
            == (('g' as i8) as i32)
        {
            'loop_: while digits < precision {
                'for_body: {
                    added.with_mut(|__b0| {
                        (*__b0).pop();
                        (*__b0).push('0' as i8);
                        (*__b0).push(0)
                    });
                }
                digits.prefix_inc();
            }
        }
        {
            let mut __tmp_135 = { (*added.borrow()).clone() };
            text.with_mut(|__v: &mut Vec<i8>| __v.insert_chars(exponent, (__tmp_135).chars()));
        };
    }
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn _M_format_value_2_float_class_std_back_insert_iterator_class_std_basic_string_char___(
        this: LvalueRef<Const<Self>>,
        mut value: f32,
        context: LvalueRef<std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_ >,
    ) -> std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___
    {
        let this = this.const_cast();
        let context = context.as_pointer();
        let mut precision: usize = if field!(field!(this, _M_spec), has_precision).read() {
            {
                std___format___spec::_M_get_precision_2_class_std_basic_format_context_class_std_back_insert_iterator_class_std_basic_string_char_____char_ ( LvalueRef::bind(field_ptr!(this , _M_spec) ) , LvalueRef ::bind ( (context ).clone() ) , )
            }
        } else {
            6_usize
        };
        object!(text, Vec<i8>, |text| ({
            std___format___float_formatter_char_::_M_convert_4_float(
                LvalueRef::bind(this.clone()),
                text.clone(),
                value,
                precision as i32,
            )
        }));
        if ((field!(field!(this, _M_spec), type_).read() as i32) >= (('A' as i8) as i32))
            && ((field!(field!(this, _M_spec), type_).read() as i32) <= (('G' as i8) as i32))
        {
            {
                let __begin4: Value<RandomAccessIterator<i8>> =
                    Rc::new(RefCell::new(RandomAccessIterator::Vec(text.decay())));
                let __end4: Value<RandomAccessIterator<i8>> = Rc::new(RefCell::new(
                    RandomAccessIterator::Vec((text.decay()).to_last()),
                ));
                'loop_: for _ in Iterator::new(
                    (__begin4.as_pointer()).bind_lvalue(),
                    (__end4.as_pointer()).bind_lvalue_const(),
                ) {
                    let c: Ptr<i8> =
                        (Indirection::indirection((__begin4.as_pointer()).bind_lvalue_const()))
                            .as_pointer();
                    if (((c.read()) as i32) >= (('a' as i8) as i32))
                        && (((c.read()) as i32) <= (('z' as i8) as i32))
                    {
                        c.write(
                            ((((c.read()) as i32) - (('a' as i8) as i32)) + (('A' as i8) as i32))
                                as i8,
                        );
                    }
                }
            }
        }
        if (!((value).is_sign_negative()))
            && (((field!(field!(this, _M_spec), sign).read() as i32) == (('+' as i8) as i32))
                || ((field!(field!(this, _M_spec), sign).read() as i32) == ((' ' as i8) as i32)))
        {
            {
                temporary!(__tmp_137: Value<RandomAccessIterator<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                temporary!(__tmp_136: Value<RandomAccessIterator<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                {
                    let __v: Value<RandomAccessIterator<i8>> =
                        Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                    {
                        temporary!(
                            __tmp_136,
                            Constructor::construct(
                                __tmp_136.as_pointer(),
                                ((temporary!(
                                    __tmp_137 = Rc::new(RefCell::new(RandomAccessIterator::Vec(
                                        text.decay()
                                    )))
                                ))
                                .bind_lvalue_const(),)
                            )
                        );
                        basic_string_insert_127(
                            __v.as_pointer(),
                            LvalueRef::bind(text.as_pointer()),
                            ParameterObject::bind(__tmp_136.as_pointer()),
                            field!(field!(this, _M_spec), sign).read(),
                        )
                    };
                }
            };
        }
        let mut prefix: usize = ((!((*text.borrow()).len() <= 1))
            && ((({ (*text.borrow())[0_usize] } as i32) == (('-' as i8) as i32))
                || (({ (*text.borrow())[0_usize] } as i32) == (('+' as i8) as i32))
                || (({ (*text.borrow())[0_usize] } as i32) == ((' ' as i8) as i32))))
            as usize;
        if (field!(field!(this, _M_spec), alternate).read()) && ((value).is_finite()) {
            {
                std___format___float_formatter_char_::_M_complete(
                    LvalueRef::bind(this.clone()),
                    LvalueRef::bind(text.as_pointer()),
                    prefix,
                    precision,
                )
            };
        }
        return {
            __write_number_167(
                { basic_string_convert_164(LvalueRef::bind(text.as_pointer())) },
                prefix,
                (value).is_finite(),
                LvalueRef::bind((context).clone()),
                LvalueRef::bind(field_ptr!(this, _M_spec)),
            )
        };
    }
    pub fn _M_format_value_2_double_class_std_back_insert_iterator_class_std_basic_string_char___(
        this: LvalueRef<Const<Self>>,
        mut value: f64,
        context: LvalueRef<std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_ >,
    ) -> std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___
    {
        let this = this.const_cast();
        let context = context.as_pointer();
        let mut precision: usize = if field!(field!(this, _M_spec), has_precision).read() {
            {
                std___format___spec::_M_get_precision_2_class_std_basic_format_context_class_std_back_insert_iterator_class_std_basic_string_char_____char_ ( LvalueRef::bind(field_ptr!(this , _M_spec) ) , LvalueRef ::bind ( (context ).clone() ) , )
            }
        } else {
            6_usize
        };
        object!(text, Vec<i8>, |text| ({
            std___format___float_formatter_char_::_M_convert_4_double(
                LvalueRef::bind(this.clone()),
                text.clone(),
                value,
                precision as i32,
            )
        }));
        if ((field!(field!(this, _M_spec), type_).read() as i32) >= (('A' as i8) as i32))
            && ((field!(field!(this, _M_spec), type_).read() as i32) <= (('G' as i8) as i32))
        {
            {
                let __begin4: Value<RandomAccessIterator<i8>> =
                    Rc::new(RefCell::new(RandomAccessIterator::Vec(text.decay())));
                let __end4: Value<RandomAccessIterator<i8>> = Rc::new(RefCell::new(
                    RandomAccessIterator::Vec((text.decay()).to_last()),
                ));
                'loop_: for _ in Iterator::new(
                    (__begin4.as_pointer()).bind_lvalue(),
                    (__end4.as_pointer()).bind_lvalue_const(),
                ) {
                    let c: Ptr<i8> =
                        (Indirection::indirection((__begin4.as_pointer()).bind_lvalue_const()))
                            .as_pointer();
                    if (((c.read()) as i32) >= (('a' as i8) as i32))
                        && (((c.read()) as i32) <= (('z' as i8) as i32))
                    {
                        c.write(
                            ((((c.read()) as i32) - (('a' as i8) as i32)) + (('A' as i8) as i32))
                                as i8,
                        );
                    }
                }
            }
        }
        if (!((value).is_sign_negative()))
            && (((field!(field!(this, _M_spec), sign).read() as i32) == (('+' as i8) as i32))
                || ((field!(field!(this, _M_spec), sign).read() as i32) == ((' ' as i8) as i32)))
        {
            {
                temporary!(__tmp_139: Value<RandomAccessIterator<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                temporary!(__tmp_138: Value<RandomAccessIterator<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                {
                    let __v: Value<RandomAccessIterator<i8>> =
                        Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                    {
                        temporary!(
                            __tmp_138,
                            Constructor::construct(
                                __tmp_138.as_pointer(),
                                ((temporary!(
                                    __tmp_139 = Rc::new(RefCell::new(RandomAccessIterator::Vec(
                                        text.decay()
                                    )))
                                ))
                                .bind_lvalue_const(),)
                            )
                        );
                        basic_string_insert_127(
                            __v.as_pointer(),
                            LvalueRef::bind(text.as_pointer()),
                            ParameterObject::bind(__tmp_138.as_pointer()),
                            field!(field!(this, _M_spec), sign).read(),
                        )
                    };
                }
            };
        }
        let mut prefix: usize = ((!((*text.borrow()).len() <= 1))
            && ((({ (*text.borrow())[0_usize] } as i32) == (('-' as i8) as i32))
                || (({ (*text.borrow())[0_usize] } as i32) == (('+' as i8) as i32))
                || (({ (*text.borrow())[0_usize] } as i32) == ((' ' as i8) as i32))))
            as usize;
        if (field!(field!(this, _M_spec), alternate).read()) && ((value).is_finite()) {
            {
                std___format___float_formatter_char_::_M_complete(
                    LvalueRef::bind(this.clone()),
                    LvalueRef::bind(text.as_pointer()),
                    prefix,
                    precision,
                )
            };
        }
        return {
            __write_number_167(
                { basic_string_convert_164(LvalueRef::bind(text.as_pointer())) },
                prefix,
                (value).is_finite(),
                LvalueRef::bind((context).clone()),
                LvalueRef::bind(field_ptr!(this, _M_spec)),
            )
        };
    }
    pub fn _M_format_value_2_long_double_class_std_back_insert_iterator_class_std_basic_string_char___(
        this: LvalueRef<Const<Self>>,
        mut value: f64,
        context: LvalueRef<std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_ >,
    ) -> std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___
    {
        let this = this.const_cast();
        let context = context.as_pointer();
        let mut precision: usize = if field!(field!(this, _M_spec), has_precision).read() {
            {
                std___format___spec::_M_get_precision_2_class_std_basic_format_context_class_std_back_insert_iterator_class_std_basic_string_char_____char_ ( LvalueRef::bind(field_ptr!(this , _M_spec) ) , LvalueRef ::bind ( (context ).clone() ) , )
            }
        } else {
            6_usize
        };
        object!(text, Vec<i8>, |text| ({
            std___format___float_formatter_char_::_M_convert_4_long_double(
                LvalueRef::bind(this.clone()),
                text.clone(),
                value,
                precision as i32,
            )
        }));
        if ((field!(field!(this, _M_spec), type_).read() as i32) >= (('A' as i8) as i32))
            && ((field!(field!(this, _M_spec), type_).read() as i32) <= (('G' as i8) as i32))
        {
            {
                let __begin4: Value<RandomAccessIterator<i8>> =
                    Rc::new(RefCell::new(RandomAccessIterator::Vec(text.decay())));
                let __end4: Value<RandomAccessIterator<i8>> = Rc::new(RefCell::new(
                    RandomAccessIterator::Vec((text.decay()).to_last()),
                ));
                'loop_: for _ in Iterator::new(
                    (__begin4.as_pointer()).bind_lvalue(),
                    (__end4.as_pointer()).bind_lvalue_const(),
                ) {
                    let c: Ptr<i8> =
                        (Indirection::indirection((__begin4.as_pointer()).bind_lvalue_const()))
                            .as_pointer();
                    if (((c.read()) as i32) >= (('a' as i8) as i32))
                        && (((c.read()) as i32) <= (('z' as i8) as i32))
                    {
                        c.write(
                            ((((c.read()) as i32) - (('a' as i8) as i32)) + (('A' as i8) as i32))
                                as i8,
                        );
                    }
                }
            }
        }
        if (!((value).is_sign_negative()))
            && (((field!(field!(this, _M_spec), sign).read() as i32) == (('+' as i8) as i32))
                || ((field!(field!(this, _M_spec), sign).read() as i32) == ((' ' as i8) as i32)))
        {
            {
                temporary!(__tmp_141: Value<RandomAccessIterator<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                temporary!(__tmp_140: Value<RandomAccessIterator<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                {
                    let __v: Value<RandomAccessIterator<i8>> =
                        Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                    {
                        temporary!(
                            __tmp_140,
                            Constructor::construct(
                                __tmp_140.as_pointer(),
                                ((temporary!(
                                    __tmp_141 = Rc::new(RefCell::new(RandomAccessIterator::Vec(
                                        text.decay()
                                    )))
                                ))
                                .bind_lvalue_const(),)
                            )
                        );
                        basic_string_insert_127(
                            __v.as_pointer(),
                            LvalueRef::bind(text.as_pointer()),
                            ParameterObject::bind(__tmp_140.as_pointer()),
                            field!(field!(this, _M_spec), sign).read(),
                        )
                    };
                }
            };
        }
        let mut prefix: usize = ((!((*text.borrow()).len() <= 1))
            && ((({ (*text.borrow())[0_usize] } as i32) == (('-' as i8) as i32))
                || (({ (*text.borrow())[0_usize] } as i32) == (('+' as i8) as i32))
                || (({ (*text.borrow())[0_usize] } as i32) == ((' ' as i8) as i32))))
            as usize;
        if (field!(field!(this, _M_spec), alternate).read()) && ((value).is_finite()) {
            {
                std___format___float_formatter_char_::_M_complete(
                    LvalueRef::bind(this.clone()),
                    LvalueRef::bind(text.as_pointer()),
                    prefix,
                    precision,
                )
            };
        }
        return {
            __write_number_167(
                { basic_string_convert_164(LvalueRef::bind(text.as_pointer())) },
                prefix,
                (value).is_finite(),
                LvalueRef::bind((context).clone()),
                LvalueRef::bind(field_ptr!(this, _M_spec)),
            )
        };
    }
    fn _M_convert_4_float(
        this: LvalueRef<Const<Self>>,
        __return: Ptr<Vec<i8>>,
        mut value: f32,
        mut precision: i32,
    ) {
        let this = this.const_cast();
        let mut type_: i8 =
            { std___format___float_formatter_char_::_M_type(LvalueRef::bind(this.clone())) };
        let mut format: std_chars_format = if (type_ as i32) == (('a' as i8) as i32) {
            std_chars_format_hex
        } else {
            if (type_ as i32) == (('e' as i8) as i32) {
                std_chars_format_scientific
            } else {
                if (type_ as i32) == (('f' as i8) as i32) {
                    std_chars_format_fixed
                } else {
                    std_chars_format_general
                }
            }
        };
        let text: Value<Vec<i8>> = Rc::new(RefCell::new(vec![0]));
        let _dtor_text = DestroyGuard::new(&text);
        {
            let mut size: usize = 64_usize;
            'loop_: while true {
                'for_body: {
                    text.with_mut(|__b0| {
                        (*__b0).pop();
                        (*__b0).resize((size) as usize, 0);
                        (*__b0).push(0)
                    });
                    let mut begin: Ptr<i8> = text.decay();
                    let mut end: Ptr<i8> = begin.offset((size) as isize);
                    let mut result: std_to_chars_result =
                        if (field!(field!(this, _M_spec), has_precision).read())
                            || (((type_ as i32) != 0) && ((type_ as i32) != (('a' as i8) as i32)))
                        {
                            {
                                to_chars_156(
                                    (begin).clone(),
                                    (end).clone(),
                                    value,
                                    format,
                                    precision,
                                )
                            }
                        } else {
                            if (type_ as i32) == (('a' as i8) as i32) {
                                { to_chars_155((begin).clone(), (end).clone(), value, format) }
                            } else {
                                { to_chars_154((begin).clone(), (end).clone(), value) }
                            }
                        };
                    if result.ec == <std_errc>::default() {
                        {
                            let mut __tmp_142 =
                                { (((result.ptr).clone() - (begin).clone()) as i64) as usize };
                            text.with_mut(|__b0| {
                                (*__b0).pop();
                                (*__b0).resize((__tmp_142) as usize, 0);
                                (*__b0).push(0)
                            })
                        };
                        __return.write((*text.borrow_mut()).take_chars());
                        return;
                    }
                }
                size = { (size).wrapping_mul(4_usize) };
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    fn _M_convert_4_double(
        this: LvalueRef<Const<Self>>,
        __return: Ptr<Vec<i8>>,
        mut value: f64,
        mut precision: i32,
    ) {
        let this = this.const_cast();
        let mut type_: i8 =
            { std___format___float_formatter_char_::_M_type(LvalueRef::bind(this.clone())) };
        let mut format: std_chars_format = if (type_ as i32) == (('a' as i8) as i32) {
            std_chars_format_hex
        } else {
            if (type_ as i32) == (('e' as i8) as i32) {
                std_chars_format_scientific
            } else {
                if (type_ as i32) == (('f' as i8) as i32) {
                    std_chars_format_fixed
                } else {
                    std_chars_format_general
                }
            }
        };
        let text: Value<Vec<i8>> = Rc::new(RefCell::new(vec![0]));
        let _dtor_text = DestroyGuard::new(&text);
        {
            let mut size: usize = 64_usize;
            'loop_: while true {
                'for_body: {
                    text.with_mut(|__b0| {
                        (*__b0).pop();
                        (*__b0).resize((size) as usize, 0);
                        (*__b0).push(0)
                    });
                    let mut begin: Ptr<i8> = text.decay();
                    let mut end: Ptr<i8> = begin.offset((size) as isize);
                    let mut result: std_to_chars_result =
                        if (field!(field!(this, _M_spec), has_precision).read())
                            || (((type_ as i32) != 0) && ((type_ as i32) != (('a' as i8) as i32)))
                        {
                            {
                                to_chars_159(
                                    (begin).clone(),
                                    (end).clone(),
                                    value,
                                    format,
                                    precision,
                                )
                            }
                        } else {
                            if (type_ as i32) == (('a' as i8) as i32) {
                                { to_chars_158((begin).clone(), (end).clone(), value, format) }
                            } else {
                                { to_chars_157((begin).clone(), (end).clone(), value) }
                            }
                        };
                    if result.ec == <std_errc>::default() {
                        {
                            let mut __tmp_143 =
                                { (((result.ptr).clone() - (begin).clone()) as i64) as usize };
                            text.with_mut(|__b0| {
                                (*__b0).pop();
                                (*__b0).resize((__tmp_143) as usize, 0);
                                (*__b0).push(0)
                            })
                        };
                        __return.write((*text.borrow_mut()).take_chars());
                        return;
                    }
                }
                size = { (size).wrapping_mul(4_usize) };
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    fn _M_convert_4_long_double(
        this: LvalueRef<Const<Self>>,
        __return: Ptr<Vec<i8>>,
        mut value: f64,
        mut precision: i32,
    ) {
        let this = this.const_cast();
        let mut type_: i8 =
            { std___format___float_formatter_char_::_M_type(LvalueRef::bind(this.clone())) };
        let mut format: std_chars_format = if (type_ as i32) == (('a' as i8) as i32) {
            std_chars_format_hex
        } else {
            if (type_ as i32) == (('e' as i8) as i32) {
                std_chars_format_scientific
            } else {
                if (type_ as i32) == (('f' as i8) as i32) {
                    std_chars_format_fixed
                } else {
                    std_chars_format_general
                }
            }
        };
        let text: Value<Vec<i8>> = Rc::new(RefCell::new(vec![0]));
        let _dtor_text = DestroyGuard::new(&text);
        {
            let mut size: usize = 64_usize;
            'loop_: while true {
                'for_body: {
                    text.with_mut(|__b0| {
                        (*__b0).pop();
                        (*__b0).resize((size) as usize, 0);
                        (*__b0).push(0)
                    });
                    let mut begin: Ptr<i8> = text.decay();
                    let mut end: Ptr<i8> = begin.offset((size) as isize);
                    let mut result: std_to_chars_result =
                        if (field!(field!(this, _M_spec), has_precision).read())
                            || (((type_ as i32) != 0) && ((type_ as i32) != (('a' as i8) as i32)))
                        {
                            {
                                to_chars_162(
                                    (begin).clone(),
                                    (end).clone(),
                                    value,
                                    format,
                                    precision,
                                )
                            }
                        } else {
                            if (type_ as i32) == (('a' as i8) as i32) {
                                { to_chars_161((begin).clone(), (end).clone(), value, format) }
                            } else {
                                { to_chars_160((begin).clone(), (end).clone(), value) }
                            }
                        };
                    if result.ec == <std_errc>::default() {
                        {
                            let mut __tmp_144 =
                                { (((result.ptr).clone() - (begin).clone()) as i64) as usize };
                            text.with_mut(|__b0| {
                                (*__b0).pop();
                                (*__b0).resize((__tmp_144) as usize, 0);
                                (*__b0).push(0)
                            })
                        };
                        __return.write((*text.borrow_mut()).take_chars());
                        return;
                    }
                }
                size = { (size).wrapping_mul(4_usize) };
            }
        }
        panic!("ub: non-void function does not return a value")
    }
}
impl Default for std___format___float_formatter_char_ {
    fn default() -> Self {
        {
            std___format___float_formatter_char_ {
                _M_spec: <std___format___spec>::default(),
            }
        }
    }
}
pub type std___format___kind = i32;
pub const std___format___kind_none: std___format___kind = 0;
pub const std___format___kind_boolean: std___format___kind = 1;
pub const std___format___kind_character: std___format___kind = 2;
pub const std___format___kind_integer: std___format___kind = 3;
pub const std___format___kind_unsigned_integer: std___format___kind = 4;
pub const std___format___kind_long_integer: std___format___kind = 5;
pub const std___format___kind_unsigned_long_integer: std___format___kind = 6;
pub const std___format___kind_widest_integer: std___format___kind = 7;
pub const std___format___kind_unsigned_widest_integer: std___format___kind = 8;
pub const std___format___kind_single: std___format___kind = 9;
pub const std___format___kind_real: std___format___kind = 10;
pub const std___format___kind_long_real: std___format___kind = 11;
pub const std___format___kind_c_string: std___format___kind = 12;
pub const std___format___kind_string: std___format___kind = 13;
pub const std___format___kind_pointer: std___format___kind = 14;
pub const std___format___kind_handle: std___format___kind = 15;
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(112)]
pub struct std___format___arg_store_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char___0_ { #[offset(0)] #[byte_size(112)] #[array_len(1)] pub _M_args : Box<[ std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ ]> , }
impl std___format___arg_store_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char___0_ { pub  fn constructor_1(this: Ptr<Self>, ) { this.write(<Self as Default>::default()); } }
impl Default for std___format___arg_store_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char___0_ { fn default() -> Self { { std___format___arg_store_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char___0_ { _M_args : (0..1).map(|_| <std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ >::default()).collect::<Box<[std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ ]>>() , } } } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(224)]
pub struct std___format___arg_store_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char___2_ { #[offset(0)] #[byte_size(224)] #[array_len(2)] pub _M_args : Box<[ std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ ]> , }
impl std___format___arg_store_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char___2_ { pub  fn constructor_1(this: Ptr<Self>, ) { this.write(<Self as Default>::default()); } }
impl Default for std___format___arg_store_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char___2_ { fn default() -> Self { { std___format___arg_store_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char___2_ { _M_args : (0..2).map(|_| <std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ >::default()).collect::<Box<[std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ ]>>() , } } } }
impl std_basic_format_args_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ { }
impl std_basic_format_args_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ { }
pub fn __get_locale_pointer_186(loc: LvalueRef<Const<std_locale>>) -> Ptr<std_locale> {
    let loc = loc.const_cast();
    return (loc).clone();
}pub fn make_format_args_187 ( ) -> std___format___arg_store_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char___0_{
    return std___format___arg_store_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char___0_ { _M_args : Box::<[_]>::from( [ <std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ >::default() , ] ) , } ;
}pub fn make_format_args_188 ( args_0: LvalueRef<i32 >, args_1 : Ptr< i8 > , ) -> std___format___arg_store_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char___2_{
    let args_0 = args_0.as_pointer();
    return std___format___arg_store_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char___2_ { _M_args : Box::<[_]>::from( [   { std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__::_S_make_3_int ( LvalueRef ::bind ( (args_0 ).clone() ) , ) }   ,   { std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__::_S_make_3_const_chararr2arr ( (args_1 ).clone() , ) }   , ] ) , } ;
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(16)]
pub struct std___format___runtime_string_char_ {
    #[offset(0)]
    #[byte_size(16)]
    pub _M_text: std_basic_string_view_char__std_char_traits_char__,
}
impl std___format___runtime_string_char_ {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
}
impl Default for std___format___runtime_string_char_ {
    fn default() -> Self {
        {
            std___format___runtime_string_char_ {
                _M_text: <std_basic_string_view_char__std_char_traits_char__>::default(),
            }
        }
    }
}
pub fn __format_to_189(
    out: LvalueRef<Vec<i8>>,
    mut format: std_basic_string_view_char__std_char_traits_char__,
    mut args : std_basic_format_args_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__,
    mut loc: Ptr<std_locale>,
) {
    let out = out.as_pointer();
    object!(
        parse,
        std_basic_format_parse_context_char_::constructor_1((format).clone(), 0_usize)
    );
    object!(context, std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_::constructor_1((args ).clone() ,   { back_inserter_0 ( LvalueRef ::bind ( (out ).clone() ) , ) }   , (loc ).clone() ));
    'loop_: while ({
        std_basic_format_parse_context_char_::begin(LvalueRef::bind(parse.as_pointer()))
    }) != ({
        std_basic_format_parse_context_char_::end(LvalueRef::bind(parse.as_pointer()))
    }) {
        let mut it: Ptr<i8> =
            { std_basic_format_parse_context_char_::begin(LvalueRef::bind(parse.as_pointer())) };
        let mut c: i8 = it.read();
        if ((c as i32) != (('{' as i8) as i32)) && ((c as i32) != (('}' as i8) as i32)) {
            {
                let mut __tmp_145 = { c };
                out.with_mut(|__b0| {
                    (*__b0).pop();
                    (*__b0).push(__tmp_145);
                    (*__b0).push(0)
                })
            };
            {
                std_basic_format_parse_context_char_::advance_to(
                    LvalueRef::bind(parse.as_pointer()),
                    it.offset((1) as isize),
                )
            };
            continue 'loop_;
        }
        it.prefix_inc();
        if ({ (it).clone() } != {
            { std_basic_format_parse_context_char_::end(LvalueRef::bind(parse.as_pointer())) }
        }) && ({ (it.read()) as i32 } == { c as i32 })
        {
            {
                let mut __tmp_146 = { c };
                out.with_mut(|__b0| {
                    (*__b0).pop();
                    (*__b0).push(__tmp_146);
                    (*__b0).push(0)
                })
            };
            {
                std_basic_format_parse_context_char_::advance_to(
                    LvalueRef::bind(parse.as_pointer()),
                    it.offset((1) as isize),
                )
            };
            continue 'loop_;
        }
        if (c as i32) == (('}' as i8) as i32) {
            {
                __throw_format_error_163(Ptr::<i8>::from_string_literal(
                    b"format error: unmatched \'}\' in format string",
                ))
            };
        }
        if {
            temporary!(__tmp_147: Value<std_basic_string_view_char__std_char_traits_char__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            ({
                {
                    std_basic_string_view_char__std_char_traits_char__::find_47(
                        LvalueRef::bind(temporary!(
                            __tmp_147,
                            std_basic_string_view_char__std_char_traits_char__::constructor_5_1(
                                __tmp_147.as_pointer(),
                                (it).clone(),
                                {
                                    std_basic_format_parse_context_char_::end(LvalueRef::bind(
                                        parse.as_pointer(),
                                    ))
                                }
                            )
                        )),
                        '}' as i8,
                        0_usize,
                    )
                }
            } == { 18446744073709551615 as usize })
        } {
            {
                __unmatched_left_brace_169()
            };
        }
        let mut id: usize = 0_usize;
        if (((it.read()) as i32) == (('}' as i8) as i32))
            || (((it.read()) as i32) == ((':' as i8) as i32))
        {
            id = {
                std_basic_format_parse_context_char_::next_arg_id(LvalueRef::bind(
                    parse.as_pointer(),
                ))
            };
        } else {
            {
                std_basic_format_parse_context_char_::advance_to(
                    LvalueRef::bind(parse.as_pointer()),
                    (it).clone(),
                )
            };
            object!(
                parser,
                std___format___spec_parser_char_::constructor_1(LvalueRef::bind(
                    parse.as_pointer()
                ))
            );
            id = { std___format___spec_parser_char_::arg_id(LvalueRef::bind(parser.as_pointer())) };
            it = { (*parser.borrow()).first.clone() };
            if ({ (it).clone() } == {
                { std_basic_format_parse_context_char_::end(LvalueRef::bind(parse.as_pointer())) }
            }) || ((((it.read()) as i32) != (('}' as i8) as i32))
                && (((it.read()) as i32) != ((':' as i8) as i32)))
            {
                {
                    __invalid_arg_id_168()
                };
            }
        }
        if ((it.read()) as i32) == ((':' as i8) as i32) {
            it.prefix_inc();
        }
        ({
            std_basic_format_parse_context_char_::advance_to(
                LvalueRef::bind(parse.as_pointer()),
                (it).clone(),
            )
        });
        {
            temporary!(__tmp_148: Value<std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__::_M_format ( LvalueRef::bind(temporary!(__tmp_148 = Rc::new(RefCell::new(  { std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_::arg ( LvalueRef::bind(context .as_pointer() ) , id , ) }   )))) , LvalueRef ::bind ( parse .as_pointer() ) , LvalueRef ::bind ( context .as_pointer() ) , )
            }
        };
        if (({ std_basic_format_parse_context_char_::begin(LvalueRef::bind(parse.as_pointer())) })
            == ({ std_basic_format_parse_context_char_::end(LvalueRef::bind(parse.as_pointer())) }))
            || (((({
                std_basic_format_parse_context_char_::begin(LvalueRef::bind(parse.as_pointer()))
            })
            .read()) as i32)
                != (('}' as i8) as i32))
        {
            {
                __unmatched_left_brace_169()
            };
        }
        ({
            std_basic_format_parse_context_char_::advance_to(
                LvalueRef::bind(parse.as_pointer()),
                ({
                    std_basic_format_parse_context_char_::begin(LvalueRef::bind(parse.as_pointer()))
                })
                .offset((1) as isize),
            )
        });
    }
}
impl std_basic_format_string_char__int__const_char__ref_arr2arr_ {
    pub fn constructor_1_1(this: Ptr<Self>, text: Ptr<i8>) {
        std_basic_string_view_char__std_char_traits_char__::constructor_4(
            field_ptr!(this, _M_text),
            (text).clone(),
        );
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(16)]
pub struct std_basic_format_string_char__int__const_char__ref_arr2arr_ {
    #[offset(0)]
    #[byte_size(16)]
    _M_text: std_basic_string_view_char__std_char_traits_char__,
}
impl std_basic_format_string_char__int__const_char__ref_arr2arr_ {
    pub fn get(this: LvalueRef<Const<Self>>) -> std_basic_string_view_char__std_char_traits_char__ {
        let this = this.const_cast();
        return field!(this, _M_text).cloned();
    }
}
pub fn vformat_190(
    __return: Ptr<Vec<i8>>,
    loc: LvalueRef<Const<std_locale>>,
    mut format: std_basic_string_view_char__std_char_traits_char__,
    mut args : std_basic_format_args_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__,
) {
    let loc = loc.const_cast();
    let out: Value<Vec<i8>> = Rc::new(RefCell::new(vec![0]));
    let _dtor_out = DestroyGuard::new(&out);
    {
        __format_to_189(
            LvalueRef::bind(out.as_pointer()),
            (format).clone(),
            (args).clone(),
            { __get_locale_pointer_186(LvalueRef::bind((loc).clone())) },
        )
    };
    __return.write((*out.borrow_mut()).take_chars());
    return;
}
pub fn vprint_nonunicode_191(
    stream: LvalueRef<std_basic_ostream_char__std_char_traits_char__>,
    mut format: std_basic_string_view_char__std_char_traits_char__,
    mut args : std_basic_format_args_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__,
) {
    let stream = stream.as_pointer();
    object!(
        ok,
        std_basic_ostream_char__sentry::constructor_1(LvalueRef::bind((stream).clone()))
    );
    if { std_basic_ostream_char__sentry::to_bool(LvalueRef::bind(ok.as_pointer())) } {
        object!(text, Vec<i8>, |text| {
            temporary!(__tmp_149: Value<std_locale > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                temporary!(__tmp_149, {
                    std_ios_base::getloc(
                        LvalueRef::bind(field_ptr!(field!(stream, __vbase_ptr).cloned(), __base)),
                        __tmp_149.as_pointer(),
                    )
                });
                vformat_190(
                    text.clone(),
                    LvalueRef::bind(__tmp_149.as_pointer()),
                    (format).clone(),
                    (args).clone(),
                )
            }
        });
        let mut size: isize = ((*text.borrow()).len() - 1) as isize;
        if {
            {
                std_basic_streambuf_char__std_char_traits_char__::sputn(
                    LvalueRef::bind({
                        std_basic_ios_char__std_char_traits_char__::rdbuf_16(LvalueRef::bind(
                            field!(stream, __vbase_ptr).cloned(),
                        ))
                    }),
                    text.decay(),
                    size,
                )
            }
        } != { size }
        {
            {
                std_basic_ios_char__std_char_traits_char__::setstate(
                    LvalueRef::bind(field!(stream, __vbase_ptr).cloned()),
                    1 as std__Ios_Iostate,
                )
            };
        }
    }
}
pub fn println_192(
    stream: LvalueRef<std_basic_ostream_char__std_char_traits_char__>,
    format: std_basic_format_string_char__int__const_char__ref_arr2arr_,
    args_2: RvalueRef<i32>,
    args_3: Ptr<i8>,
) {
    let stream = stream.as_pointer();
    let args_2 = args_2.as_pointer();
    let format: Value<std_basic_format_string_char__int__const_char__ref_arr2arr_> =
        Rc::new(RefCell::new(format));
    object!(line, Vec<i8>, |line| {
        temporary!(__tmp_150: Value<std_basic_string_view_char__std_char_traits_char__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_151: Value<CxxAllocator<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(
                __tmp_150 = Rc::new(RefCell::new({
                    std_basic_format_string_char__int__const_char__ref_arr2arr_::get(
                        LvalueRef::bind(format.as_pointer()),
                    )
                }))
            );
            temporary!(__tmp_151 = Rc::new(RefCell::new(CxxAllocator::zero_init())));
            basic_string_construct_193(
                line.clone(),
                LvalueRef::bind(__tmp_150.as_pointer()),
                LvalueRef::bind(__tmp_151.as_pointer()),
            )
        }
    });
    line.with_mut(|__b0| {
        (*__b0).pop();
        (*__b0).push('\n' as i8);
        (*__b0).push(0)
    });
    {
        temporary!(__tmp_152: Value<std___format___arg_store_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char___2_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            vprint_nonunicode_191(
                LvalueRef::bind((stream).clone()),
                { basic_string_convert_164(LvalueRef::bind(line.as_pointer())) },
                {
                    let __v: Value<std_basic_format_args_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                    std_basic_format_args_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__::constructor_2_2(__v.as_pointer(), LvalueRef::bind(temporary!(__tmp_152 = Rc::new(RefCell::new(  { make_format_args_188 ( LvalueRef ::bind ( (args_2 ).clone() ) , (args_3 ).clone() , ) }   ))) )) ;
                    Rc::try_unwrap(__v).ok().unwrap().into_inner()
                },
            )
        }
    };
}
pub fn println_194(stream: LvalueRef<std_basic_ostream_char__std_char_traits_char__>) {
    let stream = stream.as_pointer();
    {
        temporary!(__tmp_153: Value<std___format___arg_store_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char___0_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            vprint_nonunicode_191(
                LvalueRef::bind((stream).clone()),
                {
                    let __v: Value<std_basic_string_view_char__std_char_traits_char__> =
                        Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                    std_basic_string_view_char__std_char_traits_char__::constructor_4(
                        __v.as_pointer(),
                        Ptr::<i8>::from_string_literal(b"\n"),
                    );
                    Rc::try_unwrap(__v).ok().unwrap().into_inner()
                },
                {
                    let __v: Value<std_basic_format_args_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                    std_basic_format_args_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__::constructor_2_1(__v.as_pointer(), LvalueRef::bind(temporary!(__tmp_153 = Rc::new(RefCell::new(  { make_format_args_187 ( ) }   ))) )) ;
                    Rc::try_unwrap(__v).ok().unwrap().into_inner()
                },
            )
        }
    };
}
#[derive(TypeTraits, CppRecord)]
#[byte_size(136)]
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
#[derive(TypeTraits, CppRecord)]
#[byte_size(136)]
pub struct std_basic_istream_wchar_t__std_char_traits_wchar_t__ {
    #[offset(0)]
    #[byte_size(8)]
    pub __vbase_ptr: Ptr<std_basic_ios_wchar_t__std_char_traits_wchar_t__>,
    #[offset(8)]
    #[byte_size(88)]
    pub __vbase: VirtualBase<std_basic_ios_wchar_t__std_char_traits_wchar_t__>,
    #[offset(96)]
    count_: isize,
}
impl std_basic_istream_wchar_t__std_char_traits_wchar_t__ {
    const __VTABLE_0: std_ios_base_VTable = std_ios_base_VTable {
        __type: TypeInfo::of::<std_basic_istream_wchar_t__std_char_traits_wchar_t__>(
            c"St13basic_istreamIwSt11char_traitsIwEE",
        ),
        __cast: |__this, __type| {
            let __p = VirtualBase::<std_basic_ios_wchar_t__std_char_traits_wchar_t__>::owner::<
                std_basic_istream_wchar_t__std_char_traits_wchar_t__,
            >(
                &(__this).derived_ptr::<std_basic_ios_wchar_t__std_char_traits_wchar_t__>(
                    offset_of_field!(std_basic_ios_wchar_t__std_char_traits_wchar_t__, __base),
                ),
            );
            if __type == ::std::any::TypeId::of::<()>() {
                return Some(Box::new(__p.to_any().clone()));
            }
            if __type
                == ::std::any::TypeId::of::<std_basic_istream_wchar_t__std_char_traits_wchar_t__>()
            {
                return Some(Box::new(__p.clone()));
            }
            if __type
                == ::std::any::TypeId::of::<std_basic_ios_wchar_t__std_char_traits_wchar_t__>()
            {
                return Some(Box::new(
                    (__p)
                        .map_non_null(|__p| __p.with(|__s| __s.__vbase_ptr.clone()))
                        .clone(),
                ));
            }
            None
        },
        __delete: |__this| {
            let __p = VirtualBase::<std_basic_ios_wchar_t__std_char_traits_wchar_t__>::owner::<
                std_basic_istream_wchar_t__std_char_traits_wchar_t__,
            >(
                &(__this).derived_ptr::<std_basic_ios_wchar_t__std_char_traits_wchar_t__>(
                    offset_of_field!(std_basic_ios_wchar_t__std_char_traits_wchar_t__, __base),
                ),
            );
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
            __p.delete();
        },
        __destroy: |__this| {
            let __p = VirtualBase::<std_basic_ios_wchar_t__std_char_traits_wchar_t__>::owner::<
                std_basic_istream_wchar_t__std_char_traits_wchar_t__,
            >(
                &(__this).derived_ptr::<std_basic_ios_wchar_t__std_char_traits_wchar_t__>(
                    offset_of_field!(std_basic_ios_wchar_t__std_char_traits_wchar_t__, __base),
                ),
            );
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
    };
}
impl std_basic_istream_wchar_t__std_char_traits_wchar_t__ {
    fn delete_virtual(__p: Ptr<std_basic_istream_wchar_t__std_char_traits_wchar_t__>) {
        let __p =
            (__p).map_non_null(|__p| field_ptr!(__p.with(|__s| __s.__vbase_ptr.clone()), __base));
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl std_basic_istream_wchar_t__std_char_traits_wchar_t__ {
    fn destroy_virtual(this: LvalueRef<std_basic_istream_wchar_t__std_char_traits_wchar_t__>) {
        let __p = this.as_pointer();
        let __p =
            (__p).map_non_null(|__p| field_ptr!(__p.with(|__s| __s.__vbase_ptr.clone()), __base));
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl std_basic_istream_wchar_t__std_char_traits_wchar_t__ {
    pub fn constructor_1(
        this: Ptr<Self>,
        mut buffer: Ptr<std_basic_streambuf_wchar_t__std_char_traits_wchar_t__>,
    ) {
        Self::constructor_1_base(this, true, buffer)
    }
    pub fn constructor_1_base(
        this: Ptr<Self>,
        __complete: bool,
        mut buffer: Ptr<std_basic_streambuf_wchar_t__std_char_traits_wchar_t__>,
    ) {
        field!(this, __vbase_ptr).write(VirtualBase::init(
            field_ptr!(this, __vbase),
            __complete,
            this.clone().with(|__s| __s.__vbase_ptr.clone()),
        ));
        if __complete {
            std_basic_ios_wchar_t__std_char_traits_wchar_t__::constructor_2(
                this.clone().with(|__s| __s.__vbase_ptr.clone()),
            );
        }
        VirtualBase::set_owner(
            this.clone().with(|__s| __s.__vbase_ptr.clone()),
            this.clone(),
        );
        field!(
            field!(this.with(|__s| __s.__vbase_ptr.clone()), __base),
            __vptr
        )
        .write(VPtr::new(
            &std_basic_istream_wchar_t__std_char_traits_wchar_t__::__VTABLE_0,
        ));
        field!(this, count_).write(0_isize);
        {
            std_basic_ios_wchar_t__std_char_traits_wchar_t__::init(
                LvalueRef::bind(field!(this, __vbase_ptr).cloned()),
                (buffer).clone(),
            )
        };
    }
    fn swap(
        this: LvalueRef<Self>,
        other: LvalueRef<std_basic_istream_wchar_t__std_char_traits_wchar_t__>,
    ) {
        let this = this.as_pointer();
        let other = other.as_pointer();
        {
            std_basic_ios_wchar_t__std_char_traits_wchar_t__::swap(
                LvalueRef::bind(field!(this, __vbase_ptr).cloned()),
                LvalueRef::bind(field!(other, __vbase_ptr).cloned()),
            )
        };
        swap(
            ((field_ptr!(this, count_)).reinterpret_cast::<i64>()).bind_lvalue(),
            ((field_ptr!(other, count_)).reinterpret_cast::<i64>()).bind_lvalue(),
        );
    }
}
impl Destructible for std_basic_istream_wchar_t__std_char_traits_wchar_t__ {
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
            &std_basic_istream_wchar_t__std_char_traits_wchar_t__::__VTABLE_0,
        ));
        field!(this, count_).write(0_isize);
        Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __vbase)));
    }
    fn delete_object(this: Ptr<Self>) {
        Self::delete_virtual(this)
    }
}
impl MoveAssignable for std_basic_istream_wchar_t__std_char_traits_wchar_t__ {
    fn move_assign(
        this: LvalueRef<Self>,
        other: RvalueRef<std_basic_istream_wchar_t__std_char_traits_wchar_t__>,
    ) -> LvalueRef<std_basic_istream_wchar_t__std_char_traits_wchar_t__> {
        let this = this.as_pointer();
        let other = other.as_pointer();
        {
            std_basic_istream_wchar_t__std_char_traits_wchar_t__::swap(
                LvalueRef::bind(this.clone()),
                LvalueRef::bind((other).clone()),
            )
        };
        return LvalueRef::bind((this).clone());
    }
}
#[derive(TypeTraits, CppRecord)]
#[byte_size(392)]
pub struct std_basic_iostream_char__std_char_traits_char__ {
    #[offset(0)]
    #[byte_size(8)]
    pub __vbase_ptr: Ptr<std_basic_ios_char__std_char_traits_char__>,
    #[offset(8)]
    #[byte_size(88)]
    pub __vbase: VirtualBase<std_basic_ios_char__std_char_traits_char__>,
    #[offset(96)]
    #[byte_size(136)]
    pub __base: std_basic_istream_char__std_char_traits_char__,
    #[offset(232)]
    #[byte_size(128)]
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
impl std_basic_iostream_char__std_char_traits_char__ {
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
        (field_ptr!(field_ptr!(this, __base), __vbase_ptr))
            .write(this.clone().with(|__s| __s.__vbase_ptr.clone()));
        std_basic_istream_char__std_char_traits_char__::constructor_1_base(
            field_ptr!(this, __base),
            false,
            (buffer).clone(),
        );
        (field_ptr!(field_ptr!(this, __base_1), __vbase_ptr))
            .write(this.clone().with(|__s| __s.__vbase_ptr.clone()));
        std_basic_ostream_char__std_char_traits_char__::constructor_1_base(
            field_ptr!(this, __base_1),
            false,
            (buffer).clone(),
        );
        VirtualBase::set_owner(
            this.clone().with(|__s| __s.__vbase_ptr.clone()),
            this.clone(),
        );
        field!(
            field!(this.with(|__s| __s.__vbase_ptr.clone()), __base),
            __vptr
        )
        .write(VPtr::new(
            &std_basic_iostream_char__std_char_traits_char__::__VTABLE_0,
        ));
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
        (field_ptr!(field_ptr!(this, __base), __vbase_ptr))
            .write(this.clone().with(|__s| __s.__vbase_ptr.clone()));
        std_basic_istream_char__std_char_traits_char__::constructor_2_base(
            field_ptr!(this, __base),
            false,
        );
        (field_ptr!(field_ptr!(this, __base_1), __vbase_ptr))
            .write(this.clone().with(|__s| __s.__vbase_ptr.clone()));
        std_basic_ostream_char__std_char_traits_char__::constructor_2_base(
            field_ptr!(this, __base_1),
            false,
        );
        VirtualBase::set_owner(
            this.clone().with(|__s| __s.__vbase_ptr.clone()),
            this.clone(),
        );
        field!(
            field!(this.with(|__s| __s.__vbase_ptr.clone()), __base),
            __vptr
        )
        .write(VPtr::new(
            &std_basic_iostream_char__std_char_traits_char__::__VTABLE_0,
        ));
    }
}
impl Destructible for std_basic_iostream_char__std_char_traits_char__ {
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
            &std_basic_iostream_char__std_char_traits_char__::__VTABLE_0,
        ));
        Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base_1)));
        Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
        Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __vbase)));
    }
    fn delete_object(this: Ptr<Self>) {
        Self::delete_virtual(this)
    }
}
#[derive(TypeTraits, CppRecord)]
#[byte_size(392)]
pub struct std_basic_iostream_wchar_t__std_char_traits_wchar_t__ {
    #[offset(0)]
    #[byte_size(8)]
    pub __vbase_ptr: Ptr<std_basic_ios_wchar_t__std_char_traits_wchar_t__>,
    #[offset(8)]
    #[byte_size(88)]
    pub __vbase: VirtualBase<std_basic_ios_wchar_t__std_char_traits_wchar_t__>,
    #[offset(96)]
    #[byte_size(136)]
    pub __base: std_basic_istream_wchar_t__std_char_traits_wchar_t__,
    #[offset(232)]
    #[byte_size(128)]
    pub __base_1: std_basic_ostream_wchar_t__std_char_traits_wchar_t__,
}
impl std_basic_iostream_wchar_t__std_char_traits_wchar_t__ {
    const __VTABLE_0: std_ios_base_VTable = std_ios_base_VTable {
        __type: TypeInfo::of::<std_basic_iostream_wchar_t__std_char_traits_wchar_t__>(
            c"St14basic_iostreamIwSt11char_traitsIwEE",
        ),
        __cast: |__this, __type| {
            let __p = VirtualBase::<std_basic_ios_wchar_t__std_char_traits_wchar_t__>::owner::<
                std_basic_iostream_wchar_t__std_char_traits_wchar_t__,
            >(
                &(__this).derived_ptr::<std_basic_ios_wchar_t__std_char_traits_wchar_t__>(
                    offset_of_field!(std_basic_ios_wchar_t__std_char_traits_wchar_t__, __base),
                ),
            );
            if __type == ::std::any::TypeId::of::<()>() {
                return Some(Box::new(__p.to_any().clone()));
            }
            if __type
                == ::std::any::TypeId::of::<std_basic_iostream_wchar_t__std_char_traits_wchar_t__>()
            {
                return Some(Box::new(__p.clone()));
            }
            if __type
                == ::std::any::TypeId::of::<std_basic_istream_wchar_t__std_char_traits_wchar_t__>()
            {
                return Some(Box::new(
                    (__p).map_non_null(|__p| field_ptr!(__p, __base)).clone(),
                ));
            }
            if __type
                == ::std::any::TypeId::of::<std_basic_ios_wchar_t__std_char_traits_wchar_t__>()
            {
                return Some(Box::new(
                    (__p)
                        .map_non_null(|__p| __p.with(|__s| __s.__vbase_ptr.clone()))
                        .clone(),
                ));
            }
            if __type
                == ::std::any::TypeId::of::<std_basic_ostream_wchar_t__std_char_traits_wchar_t__>()
            {
                return Some(Box::new(
                    (__p).map_non_null(|__p| field_ptr!(__p, __base_1)).clone(),
                ));
            }
            if __type
                == ::std::any::TypeId::of::<(
                    std_basic_istream_wchar_t__std_char_traits_wchar_t__,
                    std_basic_iostream_wchar_t__std_char_traits_wchar_t__,
                )>()
            {
                return Some(Box::new(__p.clone()));
            }
            if __type
                == ::std::any::TypeId::of::<(
                    std_basic_istream_wchar_t__std_char_traits_wchar_t__,
                    std_basic_ostream_wchar_t__std_char_traits_wchar_t__,
                )>()
            {
                return Some(Box::new(
                    (__p).map_non_null(|__p| field_ptr!(__p, __base_1)).clone(),
                ));
            }
            if __type
                == ::std::any::TypeId::of::<(
                    std_basic_ostream_wchar_t__std_char_traits_wchar_t__,
                    std_basic_iostream_wchar_t__std_char_traits_wchar_t__,
                )>()
            {
                return Some(Box::new(__p.clone()));
            }
            if __type
                == ::std::any::TypeId::of::<(
                    std_basic_ostream_wchar_t__std_char_traits_wchar_t__,
                    std_basic_istream_wchar_t__std_char_traits_wchar_t__,
                )>()
            {
                return Some(Box::new(
                    (__p).map_non_null(|__p| field_ptr!(__p, __base)).clone(),
                ));
            }
            None
        },
        __delete: |__this| {
            let __p = VirtualBase::<std_basic_ios_wchar_t__std_char_traits_wchar_t__>::owner::<
                std_basic_iostream_wchar_t__std_char_traits_wchar_t__,
            >(
                &(__this).derived_ptr::<std_basic_ios_wchar_t__std_char_traits_wchar_t__>(
                    offset_of_field!(std_basic_ios_wchar_t__std_char_traits_wchar_t__, __base),
                ),
            );
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
            __p.delete();
        },
        __destroy: |__this| {
            let __p = VirtualBase::<std_basic_ios_wchar_t__std_char_traits_wchar_t__>::owner::<
                std_basic_iostream_wchar_t__std_char_traits_wchar_t__,
            >(
                &(__this).derived_ptr::<std_basic_ios_wchar_t__std_char_traits_wchar_t__>(
                    offset_of_field!(std_basic_ios_wchar_t__std_char_traits_wchar_t__, __base),
                ),
            );
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
    };
}
impl std_basic_iostream_wchar_t__std_char_traits_wchar_t__ {
    fn delete_virtual(__p: Ptr<std_basic_iostream_wchar_t__std_char_traits_wchar_t__>) {
        let __p =
            (__p).map_non_null(|__p| field_ptr!(__p.with(|__s| __s.__vbase_ptr.clone()), __base));
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl std_basic_iostream_wchar_t__std_char_traits_wchar_t__ {
    fn destroy_virtual(this: LvalueRef<std_basic_iostream_wchar_t__std_char_traits_wchar_t__>) {
        let __p = this.as_pointer();
        let __p =
            (__p).map_non_null(|__p| field_ptr!(__p.with(|__s| __s.__vbase_ptr.clone()), __base));
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl std_basic_iostream_wchar_t__std_char_traits_wchar_t__ {}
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
        field!(field!(this, __base), __vptr)
            .write(VPtr::new(&std___cpp2rust_stdio_buffer_char_::__VTABLE_0));
        field!(this, file_).write({ (*_a0.upgrade().deref()).file_.clone() });
        field!(this, last_).write({ (*_a0.upgrade().deref()).last_ });
    }
}
thread_local!(
    pub static __cpp2rust_cout_buffer_195: Value<std___cpp2rust_stdio_buffer_char_> = {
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
                __cpp2rust_cout_buffer_195.with(Value::clone).as_pointer(),
            ))
        });
        __static
    };
);
thread_local!(
    pub static cout_197: Value<std_basic_ostream_char__std_char_traits_char__> = {
        let __static: Value<std_basic_ostream_char__std_char_traits_char__> = {
            let __v: Value<std_basic_ostream_char__std_char_traits_char__> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std_basic_ostream_char__std_char_traits_char__::constructor_1(
                __v.as_pointer(),
                field_ptr!(__cpp2rust_cout_buffer_195.with(|v| v.as_pointer()), __base),
            );
            __v
        };
        libcc2rs::register_static_destructor(|| {
            Destructible::destroy(ReferenceBinding::bind_lvalue(
                cout_197.with(Value::clone).as_pointer(),
            ))
        });
        __static
    };
);
thread_local!(
    pub static dynamic_extent_198: Value<usize> = Rc::new(RefCell::new(-1_i32 as usize));
);
impl std_span_char__18446744073709551615_ {
    pub fn constructor_2_1(this: Ptr<Self>, mut first: Ptr<i8>, mut count: usize) {
        field!(this, data_).write(if count == 0_usize {
            Ptr::<i8>::null()
        } else {
            { to_address_3((first).clone()) }
        });
        field!(this, size_).write(count);
        {
            std_span_char__18446744073709551615_::__check(count)
        };
    }
}
impl std_span_char__18446744073709551615_ {
    pub fn constructor_3_2(this: Ptr<Self>, mut first: Ptr<i8>, mut last: Ptr<i8>) {
        field!(this, data_).write(if { (first).clone() } == { (last).clone() } {
            Ptr::<i8>::null()
        } else {
            { to_address_3((first).clone()) }
        });
        field!(this, size_).write((((last).clone() - (first).clone()) as i64) as usize);
        {
            std_span_char__18446744073709551615_::__check(field!(this, size_).read())
        };
    }
}
impl std_span_char__18446744073709551615_ {
    pub fn constructor_4_3(this: Ptr<Self>, array: Ptr<i8>) {
        field!(this, data_).write((array).clone());
        field!(this, size_).write(16_u64 as usize);
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(16)]
pub struct std_span_char__18446744073709551615_ {
    #[offset(0)]
    #[byte_size(8)]
    data_: Ptr<i8>,
    #[offset(8)]
    size_: usize,
}
impl std_span_char__18446744073709551615_ {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn size(this: LvalueRef<Const<Self>>) -> usize {
        let this = this.const_cast();
        return field!(this, size_).read();
    }
    pub fn data(this: LvalueRef<Const<Self>>) -> Ptr<i8> {
        let this = this.const_cast();
        return field!(this, data_).cloned();
    }
    pub fn begin(this: LvalueRef<Const<Self>>) -> Ptr<i8> {
        let this = this.const_cast();
        return field!(this, data_).cloned();
    }
    pub fn end(this: LvalueRef<Const<Self>>) -> Ptr<i8> {
        let this = this.const_cast();
        return field!(this, data_)
            .cloned()
            .offset((field!(this, size_).read()) as isize);
    }
    fn __check(mut count: usize) {
        {}
    }
}
impl Default for std_span_char__18446744073709551615_ {
    fn default() -> Self {
        {
            std_span_char__18446744073709551615_ {
                data_: Ptr::<i8>::null(),
                size_: 0_usize,
            }
        }
    }
}
impl std_span_char__18446744073709551615_ {}
impl std_span_char__18446744073709551615_ {}
impl std_span_char__18446744073709551615_ {}
#[derive(TypeTraits, CppRecord, Destructible)]
#[virtual_delete]
#[byte_size(88)]
pub struct std_basic_spanbuf_char__std_char_traits_char__ {
    #[offset(0)]
    #[byte_size(64)]
    pub __base: std_basic_streambuf_char__std_char_traits_char__,
    #[offset(64)]
    mode_: std__Ios_Openmode,
    #[offset(72)]
    #[byte_size(16)]
    chars_: std_span_char__18446744073709551615_,
}
impl std_basic_spanbuf_char__std_char_traits_char__ {
    const __VTABLE_0: std_basic_streambuf_char__std_char_traits_char___VTable =
        std_basic_streambuf_char__std_char_traits_char___VTable {
            __type: TypeInfo::of::<std_basic_spanbuf_char__std_char_traits_char__>(
                c"St13basic_spanbufIcSt11char_traitsIcEE",
            ),
            __cast: |__this, __type| {
                let __p = (__this).derived_ptr::<std_basic_spanbuf_char__std_char_traits_char__>(
                    offset_of_field!(std_basic_spanbuf_char__std_char_traits_char__, __base),
                );
                if __type == ::std::any::TypeId::of::<()>() {
                    return Some(Box::new(__p.to_any().clone()));
                }
                if __type
                    == ::std::any::TypeId::of::<std_basic_spanbuf_char__std_char_traits_char__>()
                {
                    return Some(Box::new(__p.clone()));
                }
                None
            },
            __delete: |__this| {
                let __p = (__this).derived_ptr::<std_basic_spanbuf_char__std_char_traits_char__>(
                    offset_of_field!(std_basic_spanbuf_char__std_char_traits_char__, __base),
                );
                Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
                __p.delete();
            },
            __destroy: |__this| {
                let __p = (__this).derived_ptr::<std_basic_spanbuf_char__std_char_traits_char__>(
                    offset_of_field!(std_basic_spanbuf_char__std_char_traits_char__, __base),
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
                std_basic_spanbuf_char__std_char_traits_char__::setbuf(
                    LvalueRef::bind(
                        (__this.as_pointer())
                            .derived_ptr::<std_basic_spanbuf_char__std_char_traits_char__>(
                                offset_of_field!(
                                    std_basic_spanbuf_char__std_char_traits_char__,
                                    __base
                                ),
                            ),
                    ),
                    __a0,
                    __a1,
                )
            },
            seekoff: |__this, __a0, __a1, __a2| {
                std_basic_spanbuf_char__std_char_traits_char__::seekoff(
                    LvalueRef::bind(
                        (__this.as_pointer())
                            .derived_ptr::<std_basic_spanbuf_char__std_char_traits_char__>(
                                offset_of_field!(
                                    std_basic_spanbuf_char__std_char_traits_char__,
                                    __base
                                ),
                            ),
                    ),
                    __a0,
                    __a1,
                    __a2,
                )
            },
            seekpos: |__this, __a0, __a1| {
                std_basic_spanbuf_char__std_char_traits_char__::seekpos(
                    LvalueRef::bind(
                        (__this.as_pointer())
                            .derived_ptr::<std_basic_spanbuf_char__std_char_traits_char__>(
                                offset_of_field!(
                                    std_basic_spanbuf_char__std_char_traits_char__,
                                    __base
                                ),
                            ),
                    ),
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
    pub fn setbuf_virtual(
        this: LvalueRef<std_basic_spanbuf_char__std_char_traits_char__>,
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
        this: LvalueRef<std_basic_spanbuf_char__std_char_traits_char__>,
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
        this: LvalueRef<std_basic_spanbuf_char__std_char_traits_char__>,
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
impl std_basic_spanbuf_char__std_char_traits_char__ {
    fn delete_virtual(__p: Ptr<std_basic_spanbuf_char__std_char_traits_char__>) {
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl std_basic_spanbuf_char__std_char_traits_char__ {
    fn destroy_virtual(this: LvalueRef<std_basic_spanbuf_char__std_char_traits_char__>) {
        let __p = this.as_pointer();
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl std_basic_spanbuf_char__std_char_traits_char__ {
    pub fn constructor_3(
        this: Ptr<Self>,
        mut chars: std_span_char__18446744073709551615_,
        mut mode: std__Ios_Openmode,
    ) {
        std_basic_streambuf_char__std_char_traits_char__::constructor_1(field_ptr!(this, __base));
        field!(field!(this, __base), __vptr).write(VPtr::new(
            &std_basic_spanbuf_char__std_char_traits_char__::__VTABLE_0,
        ));
        field!(this, mode_).write(mode);
        field!(this, chars_).write(<std_span_char__18446744073709551615_>::default());
        {
            std_basic_spanbuf_char__std_char_traits_char__::span_10(
                LvalueRef::bind(this.clone()),
                (chars).clone(),
            )
        };
    }
    pub fn span_9(this: LvalueRef<Const<Self>>) -> std_span_char__18446744073709551615_ {
        let this = this.const_cast();
        if {
            std_basic_spanbuf_char__std_char_traits_char__::__has(
                LvalueRef::bind(this.clone()),
                16 as std__Ios_Openmode,
            )
        } {
            return {
                let __v: Value<std_span_char__18446744073709551615_> =
                    Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                std_span_char__18446744073709551615_::constructor_3_2(
                    __v.as_pointer(),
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
                );
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            };
        }
        return field!(this, chars_).cloned();
    }
    pub fn span_10(this: LvalueRef<Self>, chars: std_span_char__18446744073709551615_) {
        let this = this.as_pointer();
        let chars: Value<std_span_char__18446744073709551615_> = Rc::new(RefCell::new(chars));
        field!(this, chars_).write({ (*chars.borrow()).clone() });
        let mut begin: Ptr<i8> =
            { std_span_char__18446744073709551615_::data(LvalueRef::bind(chars.as_pointer())) };
        let mut end: Ptr<i8> = begin.offset(
            ({ std_span_char__18446744073709551615_::size(LvalueRef::bind(chars.as_pointer())) })
                as isize,
        );
        if {
            std_basic_spanbuf_char__std_char_traits_char__::__has(
                LvalueRef::bind(this.clone()),
                16 as std__Ios_Openmode,
            )
        } {
            {
                std_basic_streambuf_char__std_char_traits_char__::setp(
                    LvalueRef::bind(field_ptr!(this, __base)),
                    (begin).clone(),
                    (end).clone(),
                )
            };
            if {
                std_basic_spanbuf_char__std_char_traits_char__::__has(
                    LvalueRef::bind(this.clone()),
                    2 as std__Ios_Openmode,
                )
            } {
                {
                    std_basic_streambuf_char__std_char_traits_char__::pbump(
                        LvalueRef::bind(field_ptr!(this, __base)),
                        ({
                            std_span_char__18446744073709551615_::size(LvalueRef::bind(
                                chars.as_pointer(),
                            ))
                        }) as i32,
                    )
                };
            }
        }
        if {
            std_basic_spanbuf_char__std_char_traits_char__::__has(
                LvalueRef::bind(this.clone()),
                8 as std__Ios_Openmode,
            )
        } {
            {
                std_basic_streambuf_char__std_char_traits_char__::setg(
                    LvalueRef::bind(field_ptr!(this, __base)),
                    (begin).clone(),
                    (begin).clone(),
                    (end).clone(),
                )
            };
        }
    }
    fn setbuf(
        this: LvalueRef<Self>,
        mut chars: Ptr<i8>,
        mut n: isize,
    ) -> Ptr<std_basic_streambuf_char__std_char_traits_char__> {
        let this = this.as_pointer();
        {
            std_basic_spanbuf_char__std_char_traits_char__::span_10(
                LvalueRef::bind(this.clone()),
                {
                    let __v: Value<std_span_char__18446744073709551615_> =
                        Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                    std_span_char__18446744073709551615_::constructor_2_1(
                        __v.as_pointer(),
                        (chars).clone(),
                        n as usize,
                    );
                    Rc::try_unwrap(__v).ok().unwrap().into_inner()
                },
            )
        };
        return field_ptr!(this, __base);
    }
    fn seekoff(
        this: LvalueRef<Self>,
        mut offset: i64,
        mut from: std__Ios_Seekdir,
        mut which: std__Ios_Openmode,
    ) -> std_fpos___mbstate_t_ {
        let this = this.as_pointer();
        let mut reads: bool = (({ operator_bitand_51(which, 8 as std__Ios_Openmode) }) as i32)
            != (((0) as std__Ios_Openmode) as i32);
        let mut writes: bool = (({ operator_bitand_51(which, 16 as std__Ios_Openmode) }) as i32)
            != (((0) as std__Ios_Openmode) as i32);
        let mut size: i64 = ({
            std_span_char__18446744073709551615_::size(LvalueRef::bind(field_ptr!(this, chars_)))
        }) as i64;
        let mut base: i64 = 0_i64;
        if (from as i32) == ((2 as std__Ios_Seekdir) as i32) {
            base = if ({
                std_basic_spanbuf_char__std_char_traits_char__::__has(
                    LvalueRef::bind(this.clone()),
                    16 as std__Ios_Openmode,
                )
            }) && (!({
                std_basic_spanbuf_char__std_char_traits_char__::__has(
                    LvalueRef::bind(this.clone()),
                    8 as std__Ios_Openmode,
                )
            })) {
                (({
                    std_basic_streambuf_char__std_char_traits_char__::pptr(LvalueRef::bind(
                        field_ptr!(this, __base),
                    ))
                }) - ({
                    std_basic_streambuf_char__std_char_traits_char__::pbase(LvalueRef::bind(
                        field_ptr!(this, __base),
                    ))
                })) as i64
            } else {
                size
            };
        } else if (from as i32) == ((1 as std__Ios_Seekdir) as i32) {
            if (reads as i32) == (writes as i32) {
                return {
                    let __v: Value<std_fpos___mbstate_t_> =
                        Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                    std_fpos___mbstate_t_::constructor_2(__v.as_pointer(), -1_i32 as i64);
                    Rc::try_unwrap(__v).ok().unwrap().into_inner()
                };
            }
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
        if (target < 0_i64)
            || (target > size)
            || ((!(reads)) && (!(writes)))
            || ((target != 0_i64)
                && (((reads)
                    && (({
                        std_basic_streambuf_char__std_char_traits_char__::gptr(LvalueRef::bind(
                            field_ptr!(this, __base),
                        ))
                    })
                    .is_null()))
                    || ((writes)
                        && (({
                            std_basic_streambuf_char__std_char_traits_char__::pptr(LvalueRef::bind(
                                field_ptr!(this, __base),
                            ))
                        })
                        .is_null()))))
        {
            return {
                let __v: Value<std_fpos___mbstate_t_> =
                    Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                std_fpos___mbstate_t_::constructor_2(__v.as_pointer(), -1_i32 as i64);
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            };
        }
        if reads {
            {
                std_basic_streambuf_char__std_char_traits_char__::setg(
                    LvalueRef::bind(field_ptr!(this, __base)),
                    {
                        std_basic_streambuf_char__std_char_traits_char__::eback(LvalueRef::bind(
                            field_ptr!(this, __base),
                        ))
                    },
                    ({
                        std_basic_streambuf_char__std_char_traits_char__::eback(LvalueRef::bind(
                            field_ptr!(this, __base),
                        ))
                    })
                    .offset((target) as isize),
                    {
                        std_basic_streambuf_char__std_char_traits_char__::egptr(LvalueRef::bind(
                            field_ptr!(this, __base),
                        ))
                    },
                )
            };
        }
        if writes {
            {
                std_basic_streambuf_char__std_char_traits_char__::setp(
                    LvalueRef::bind(field_ptr!(this, __base)),
                    {
                        std_basic_streambuf_char__std_char_traits_char__::pbase(LvalueRef::bind(
                            field_ptr!(this, __base),
                        ))
                    },
                    {
                        std_basic_streambuf_char__std_char_traits_char__::epptr(LvalueRef::bind(
                            field_ptr!(this, __base),
                        ))
                    },
                )
            };
            {
                std_basic_streambuf_char__std_char_traits_char__::pbump(
                    LvalueRef::bind(field_ptr!(this, __base)),
                    target as i32,
                )
            };
        }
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
            std_basic_spanbuf_char__std_char_traits_char__::seekoff_virtual(
                LvalueRef::bind(this.clone()),
                { std_fpos___mbstate_t_::to_i64(LvalueRef::bind(position.as_pointer())) },
                0 as std__Ios_Seekdir,
                which,
            )
        };
    }
    fn __has(this: LvalueRef<Const<Self>>, mut mode: std__Ios_Openmode) -> bool {
        let this = this.const_cast();
        return (({ operator_bitand_51(field!(this, mode_).read(), mode) }) as i32)
            != (((0) as std__Ios_Openmode) as i32);
    }
}
#[derive(TypeTraits, CppRecord)]
#[byte_size(608)]
pub struct std_basic_spanstream_char__std_char_traits_char__ {
    #[offset(0)]
    #[byte_size(8)]
    pub __vbase_ptr: Ptr<std_basic_ios_char__std_char_traits_char__>,
    #[offset(8)]
    #[byte_size(88)]
    pub __vbase: VirtualBase<std_basic_ios_char__std_char_traits_char__>,
    #[offset(96)]
    #[byte_size(392)]
    pub __base: std_basic_iostream_char__std_char_traits_char__,
    #[offset(488)]
    #[byte_size(88)]
    buffer_: std_basic_spanbuf_char__std_char_traits_char__,
}
impl std_basic_spanstream_char__std_char_traits_char__ {
    const __VTABLE_0: std_ios_base_VTable = std_ios_base_VTable {
        __type: TypeInfo::of::<std_basic_spanstream_char__std_char_traits_char__>(
            c"St16basic_spanstreamIcSt11char_traitsIcEE",
        ),
        __cast: |__this, __type| {
            let __p = VirtualBase::<std_basic_ios_char__std_char_traits_char__>::owner::<
                std_basic_spanstream_char__std_char_traits_char__,
            >(
                &(__this).derived_ptr::<std_basic_ios_char__std_char_traits_char__>(
                    offset_of_field!(std_basic_ios_char__std_char_traits_char__, __base),
                ),
            );
            if __type == ::std::any::TypeId::of::<()>() {
                return Some(Box::new(__p.to_any().clone()));
            }
            if __type
                == ::std::any::TypeId::of::<std_basic_spanstream_char__std_char_traits_char__>()
            {
                return Some(Box::new(__p.clone()));
            }
            if __type == ::std::any::TypeId::of::<std_basic_iostream_char__std_char_traits_char__>()
            {
                return Some(Box::new(
                    (__p).map_non_null(|__p| field_ptr!(__p, __base)).clone(),
                ));
            }
            if __type == ::std::any::TypeId::of::<std_basic_istream_char__std_char_traits_char__>()
            {
                return Some(Box::new(
                    (__p)
                        .map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base))
                        .clone(),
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
                    (__p)
                        .map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base_1))
                        .clone(),
                ));
            }
            if __type
                == ::std::any::TypeId::of::<(
                    std_basic_iostream_char__std_char_traits_char__,
                    std_basic_spanstream_char__std_char_traits_char__,
                )>()
            {
                return Some(Box::new(__p.clone()));
            }
            if __type
                == ::std::any::TypeId::of::<(
                    std_basic_istream_char__std_char_traits_char__,
                    std_basic_spanstream_char__std_char_traits_char__,
                )>()
            {
                return Some(Box::new(__p.clone()));
            }
            if __type
                == ::std::any::TypeId::of::<(
                    std_basic_istream_char__std_char_traits_char__,
                    std_basic_iostream_char__std_char_traits_char__,
                )>()
            {
                return Some(Box::new(
                    (__p).map_non_null(|__p| field_ptr!(__p, __base)).clone(),
                ));
            }
            if __type
                == ::std::any::TypeId::of::<(
                    std_basic_istream_char__std_char_traits_char__,
                    std_basic_ostream_char__std_char_traits_char__,
                )>()
            {
                return Some(Box::new(
                    (__p)
                        .map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base_1))
                        .clone(),
                ));
            }
            if __type
                == ::std::any::TypeId::of::<(
                    std_basic_ostream_char__std_char_traits_char__,
                    std_basic_spanstream_char__std_char_traits_char__,
                )>()
            {
                return Some(Box::new(__p.clone()));
            }
            if __type
                == ::std::any::TypeId::of::<(
                    std_basic_ostream_char__std_char_traits_char__,
                    std_basic_iostream_char__std_char_traits_char__,
                )>()
            {
                return Some(Box::new(
                    (__p).map_non_null(|__p| field_ptr!(__p, __base)).clone(),
                ));
            }
            if __type
                == ::std::any::TypeId::of::<(
                    std_basic_ostream_char__std_char_traits_char__,
                    std_basic_istream_char__std_char_traits_char__,
                )>()
            {
                return Some(Box::new(
                    (__p)
                        .map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base))
                        .clone(),
                ));
            }
            None
        },
        __delete: |__this| {
            let __p = VirtualBase::<std_basic_ios_char__std_char_traits_char__>::owner::<
                std_basic_spanstream_char__std_char_traits_char__,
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
                std_basic_spanstream_char__std_char_traits_char__,
            >(
                &(__this).derived_ptr::<std_basic_ios_char__std_char_traits_char__>(
                    offset_of_field!(std_basic_ios_char__std_char_traits_char__, __base),
                ),
            );
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
    };
}
impl std_basic_spanstream_char__std_char_traits_char__ {
    fn delete_virtual(__p: Ptr<std_basic_spanstream_char__std_char_traits_char__>) {
        let __p =
            (__p).map_non_null(|__p| field_ptr!(__p.with(|__s| __s.__vbase_ptr.clone()), __base));
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl std_basic_spanstream_char__std_char_traits_char__ {
    fn destroy_virtual(this: LvalueRef<std_basic_spanstream_char__std_char_traits_char__>) {
        let __p = this.as_pointer();
        let __p =
            (__p).map_non_null(|__p| field_ptr!(__p.with(|__s| __s.__vbase_ptr.clone()), __base));
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl std_basic_spanstream_char__std_char_traits_char__ {
    pub fn constructor_1(
        this: Ptr<Self>,
        mut chars: std_span_char__18446744073709551615_,
        mut mode: std__Ios_Openmode,
    ) {
        Self::constructor_1_base(this, true, chars, mode)
    }
    pub fn constructor_1_base(
        this: Ptr<Self>,
        __complete: bool,
        mut chars: std_span_char__18446744073709551615_,
        mut mode: std__Ios_Openmode,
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
        (field_ptr!(field_ptr!(this, __base), __vbase_ptr))
            .write(this.clone().with(|__s| __s.__vbase_ptr.clone()));
        std_basic_iostream_char__std_char_traits_char__::constructor_1_base(
            field_ptr!(this, __base),
            false,
            Ptr::<std_basic_streambuf_char__std_char_traits_char__>::null(),
        );
        VirtualBase::set_owner(
            this.clone().with(|__s| __s.__vbase_ptr.clone()),
            this.clone(),
        );
        field!(
            field!(this.with(|__s| __s.__vbase_ptr.clone()), __base),
            __vptr
        )
        .write(VPtr::new(
            &std_basic_spanstream_char__std_char_traits_char__::__VTABLE_0,
        ));
        std_basic_spanbuf_char__std_char_traits_char__::constructor_3(
            field_ptr!(this, buffer_),
            (chars).clone(),
            {
                operator_bitor_52(mode, {
                    operator_bitor_52(8 as std__Ios_Openmode, 16 as std__Ios_Openmode)
                })
            },
        );
        {
            std_basic_ios_char__std_char_traits_char__::init(
                LvalueRef::bind(field!(this, __vbase_ptr).cloned()),
                field_ptr!(field_ptr!(this, buffer_), __base),
            )
        };
    }
    pub fn span_9(this: LvalueRef<Const<Self>>) -> std_span_char__18446744073709551615_ {
        let this = this.const_cast();
        return {
            std_basic_spanbuf_char__std_char_traits_char__::span_9(LvalueRef::bind(field_ptr!(
                this, buffer_
            )))
        };
    }
}
impl Destructible for std_basic_spanstream_char__std_char_traits_char__ {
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
            &std_basic_spanstream_char__std_char_traits_char__::__VTABLE_0,
        ));
        Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, buffer_)));
        Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
        Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __vbase)));
    }
    fn delete_object(this: Ptr<Self>) {
        Self::delete_virtual(this)
    }
}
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
        field!(field!(this, __base), __vptr).write(VPtr::new(
            &std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__::__VTABLE_0,
        ));
        field!(this, mode_).write(mode);
        field!(this, buffer_).write(Ptr::<i8>::null());
        field!(this, size_).write(0_usize);
        CxxVector::construct(field_ptr!(this, data_), ());
        field!(this, allocator_).write(CxxAllocator::zero_init());
    }
    fn underflow(this: LvalueRef<Self>) -> i32 {
        let this = this.as_pointer();
        if !({
            std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__::__has(
                LvalueRef::bind(this.clone()),
                8 as std__Ios_Openmode,
            )
        }) {
            return ({ char_traits_eof_94() }) as i32;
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
            return ({ char_traits_eof_94() }) as i32;
        }
        return ({
            char_traits_to_int_type_92(LvalueRef::bind({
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
            return ({ char_traits_eof_94() }) as i32;
        }
        if {
            temporary!(__tmp_154: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                temporary!(__tmp_154 = Rc::new(RefCell::new(({ char_traits_eof_94() }) as i32)));
                char_traits_eq_int_type_95(
                    LvalueRef::bind(c.as_pointer()),
                    LvalueRef::bind(__tmp_154.as_pointer()),
                )
            }
        } {
            {
                std_basic_streambuf_char__std_char_traits_char__::gbump(
                    LvalueRef::bind(field_ptr!(this, __base)),
                    -1_i32,
                )
            };
            return ({ char_traits_not_eof_200(LvalueRef::bind(c.as_pointer())) }) as i32;
        }
        let mut same: bool = {
            temporary!(__tmp_155: Value<i8 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                temporary!(
                    __tmp_155 = Rc::new(RefCell::new(
                        ({ char_traits_to_char_type_96(LvalueRef::bind(c.as_pointer()),) }) as i8
                    ))
                );
                char_traits_eq_8(
                    LvalueRef::bind(__tmp_155.as_pointer()),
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
            return ({ char_traits_eof_94() }) as i32;
        }
        ({
            std_basic_streambuf_char__std_char_traits_char__::gbump(
                LvalueRef::bind(field_ptr!(this, __base)),
                -1_i32,
            )
        });
        if !(same) {
            let __rhs = ({ char_traits_to_char_type_96(LvalueRef::bind(c.as_pointer())) }) as i8;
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
            return ({ char_traits_eof_94() }) as i32;
        }
        if {
            temporary!(__tmp_156: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                temporary!(__tmp_156 = Rc::new(RefCell::new(({ char_traits_eof_94() }) as i32)));
                char_traits_eq_int_type_95(
                    LvalueRef::bind(c.as_pointer()),
                    LvalueRef::bind(__tmp_156.as_pointer()),
                )
            }
        } {
            return ({ char_traits_not_eof_200(LvalueRef::bind(c.as_pointer())) }) as i32;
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
            CxxVector::resize((field_ptr!(this, data_)).bind_lvalue(), {
                if ((*this.upgrade().deref()).data_).size() < 256_usize {
                    512_usize
                } else {
                    (2_usize).wrapping_mul(((*this.upgrade().deref()).data_).size())
                }
            });
            {
                std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__::__set_pointers ( LvalueRef::bind(this.clone()) , read , written , )
            };
        }
        let __rhs = ({ char_traits_to_char_type_96(LvalueRef::bind(c.as_pointer())) }) as i8;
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
        return (({ operator_bitand_51(mode, bit) }) as i32) != (((0) as std__Ios_Openmode) as i32);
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
}
#[derive(TypeTraits, CppRecord)]
#[byte_size(640)]
pub struct std_basic_stringstream_char__std_char_traits_char___std_allocator_char__ {
    #[offset(0)]
    #[byte_size(8)]
    pub __vbase_ptr: Ptr<std_basic_ios_char__std_char_traits_char__>,
    #[offset(8)]
    #[byte_size(88)]
    pub __vbase: VirtualBase<std_basic_ios_char__std_char_traits_char__>,
    #[offset(96)]
    #[byte_size(392)]
    pub __base: std_basic_iostream_char__std_char_traits_char__,
    #[offset(488)]
    #[byte_size(120)]
    buffer_: std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__,
}
impl std_basic_stringstream_char__std_char_traits_char___std_allocator_char__ {
    const __VTABLE_0: std_ios_base_VTable = std_ios_base_VTable {
        __type: TypeInfo::of::<
            std_basic_stringstream_char__std_char_traits_char___std_allocator_char__,
        >(c"NSt7__cxx1118basic_stringstreamIcSt11char_traitsIcESaIcEEE"),
        __cast: |__this, __type| {
            let __p = VirtualBase::<std_basic_ios_char__std_char_traits_char__>::owner::<
                std_basic_stringstream_char__std_char_traits_char___std_allocator_char__,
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
                    std_basic_stringstream_char__std_char_traits_char___std_allocator_char__,
                >()
            {
                return Some(Box::new(__p.clone()));
            }
            if __type == ::std::any::TypeId::of::<std_basic_iostream_char__std_char_traits_char__>()
            {
                return Some(Box::new(
                    (__p).map_non_null(|__p| field_ptr!(__p, __base)).clone(),
                ));
            }
            if __type == ::std::any::TypeId::of::<std_basic_istream_char__std_char_traits_char__>()
            {
                return Some(Box::new(
                    (__p)
                        .map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base))
                        .clone(),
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
                    (__p)
                        .map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base_1))
                        .clone(),
                ));
            }
            if __type
                == ::std::any::TypeId::of::<(
                    std_basic_iostream_char__std_char_traits_char__,
                    std_basic_stringstream_char__std_char_traits_char___std_allocator_char__,
                )>()
            {
                return Some(Box::new(__p.clone()));
            }
            if __type
                == ::std::any::TypeId::of::<(
                    std_basic_istream_char__std_char_traits_char__,
                    std_basic_stringstream_char__std_char_traits_char___std_allocator_char__,
                )>()
            {
                return Some(Box::new(__p.clone()));
            }
            if __type
                == ::std::any::TypeId::of::<(
                    std_basic_istream_char__std_char_traits_char__,
                    std_basic_iostream_char__std_char_traits_char__,
                )>()
            {
                return Some(Box::new(
                    (__p).map_non_null(|__p| field_ptr!(__p, __base)).clone(),
                ));
            }
            if __type
                == ::std::any::TypeId::of::<(
                    std_basic_istream_char__std_char_traits_char__,
                    std_basic_ostream_char__std_char_traits_char__,
                )>()
            {
                return Some(Box::new(
                    (__p)
                        .map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base_1))
                        .clone(),
                ));
            }
            if __type
                == ::std::any::TypeId::of::<(
                    std_basic_ostream_char__std_char_traits_char__,
                    std_basic_stringstream_char__std_char_traits_char___std_allocator_char__,
                )>()
            {
                return Some(Box::new(__p.clone()));
            }
            if __type
                == ::std::any::TypeId::of::<(
                    std_basic_ostream_char__std_char_traits_char__,
                    std_basic_iostream_char__std_char_traits_char__,
                )>()
            {
                return Some(Box::new(
                    (__p).map_non_null(|__p| field_ptr!(__p, __base)).clone(),
                ));
            }
            if __type
                == ::std::any::TypeId::of::<(
                    std_basic_ostream_char__std_char_traits_char__,
                    std_basic_istream_char__std_char_traits_char__,
                )>()
            {
                return Some(Box::new(
                    (__p)
                        .map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base))
                        .clone(),
                ));
            }
            None
        },
        __delete: |__this| {
            let __p = VirtualBase::<std_basic_ios_char__std_char_traits_char__>::owner::<
                std_basic_stringstream_char__std_char_traits_char___std_allocator_char__,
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
                std_basic_stringstream_char__std_char_traits_char___std_allocator_char__,
            >(
                &(__this).derived_ptr::<std_basic_ios_char__std_char_traits_char__>(
                    offset_of_field!(std_basic_ios_char__std_char_traits_char__, __base),
                ),
            );
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
    };
}
impl std_basic_stringstream_char__std_char_traits_char___std_allocator_char__ {
    fn delete_virtual(
        __p: Ptr<std_basic_stringstream_char__std_char_traits_char___std_allocator_char__>,
    ) {
        let __p =
            (__p).map_non_null(|__p| field_ptr!(__p.with(|__s| __s.__vbase_ptr.clone()), __base));
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl std_basic_stringstream_char__std_char_traits_char___std_allocator_char__ {
    fn destroy_virtual(
        this: LvalueRef<std_basic_stringstream_char__std_char_traits_char___std_allocator_char__>,
    ) {
        let __p = this.as_pointer();
        let __p =
            (__p).map_non_null(|__p| field_ptr!(__p.with(|__s| __s.__vbase_ptr.clone()), __base));
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl std_basic_stringstream_char__std_char_traits_char___std_allocator_char__ {
    pub fn constructor_2(this: Ptr<Self>, mut mode: std__Ios_Openmode) {
        Self::constructor_2_base(this, true, mode)
    }
    pub fn constructor_2_base(this: Ptr<Self>, __complete: bool, mut mode: std__Ios_Openmode) {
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
        (field_ptr!(field_ptr!(this, __base), __vbase_ptr))
            .write(this.clone().with(|__s| __s.__vbase_ptr.clone()));
        std_basic_iostream_char__std_char_traits_char__::constructor_2_base(
            field_ptr!(this, __base),
            false,
        );
        VirtualBase::set_owner(
            this.clone().with(|__s| __s.__vbase_ptr.clone()),
            this.clone(),
        );
        field!(
            field!(this.with(|__s| __s.__vbase_ptr.clone()), __base),
            __vptr
        )
        .write(VPtr::new(
            &std_basic_stringstream_char__std_char_traits_char___std_allocator_char__::__VTABLE_0,
        ));
        std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__::constructor_2(
            field_ptr!(this, buffer_),
            { operator_bitor_52(mode, (0) as std__Ios_Openmode) },
        );
        {
            std_basic_ios_char__std_char_traits_char__::init(
                LvalueRef::bind(field!(this, __vbase_ptr).cloned()),
                field_ptr!(field_ptr!(this, buffer_), __base),
            )
        };
    }
}
impl Destructible for std_basic_stringstream_char__std_char_traits_char___std_allocator_char__ {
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
            &std_basic_stringstream_char__std_char_traits_char___std_allocator_char__::__VTABLE_0,
        ));
        Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, buffer_)));
        Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
        Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __vbase)));
    }
    fn delete_object(this: Ptr<Self>) {
        Self::delete_virtual(this)
    }
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    let buf: Value<Box<[i8]>> = Rc::new(RefCell::new((0..16).map(|_| 0_i8).collect::<Box<[i8]>>()));
    object!(
        os,
        std_basic_spanstream_char__std_char_traits_char__::constructor_1(
            {
                let __v: Value<std_span_char__18446744073709551615_> =
                    Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                std_span_char__18446744073709551615_::constructor_4_3(
                    __v.as_pointer(),
                    buf.decay(),
                );
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            },
            { operator_bitor_52(8 as std__Ios_Openmode, 16 as std__Ios_Openmode,) }
        )
    );
    {
        println_194(LvalueRef::bind(field_ptr!(
            field_ptr!(os.as_pointer(), __base),
            __base_1
        )))
    };
    {
        temporary!(__tmp_157: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(__tmp_157 = Rc::new(RefCell::new(1)));
            println_192(
                LvalueRef::bind(field_ptr!(field_ptr!(os.as_pointer(), __base), __base_1)),
                {
                    let __v: Value<std_basic_format_string_char__int__const_char__ref_arr2arr_> =
                        Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                    std_basic_format_string_char__int__const_char__ref_arr2arr_::constructor_1_1(
                        __v.as_pointer(),
                        Ptr::<i8>::from_string_literal(b"{}-{}"),
                    );
                    Rc::try_unwrap(__v).ok().unwrap().into_inner()
                },
                RvalueRef::bind(__tmp_157.as_pointer()),
                Ptr::<i8>::from_string_literal(b"x"),
            )
        }
    };
    object!(
        txt,
        std_basic_string_view_char__std_char_traits_char__,
        |txt| {
            temporary!(__tmp_158: Value<std_span_char__18446744073709551615_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            std_basic_string_view_char__std_char_traits_char__::constructor_6_2(
                txt.clone(),
                RvalueRef::bind(temporary!(
                    __tmp_158 = Rc::new(RefCell::new({
                        std_basic_spanstream_char__std_char_traits_char__::span_9(LvalueRef::bind(
                            os.as_pointer(),
                        ))
                    }))
                )),
            )
        }
    );
    operator_shl_10(
        LvalueRef::bind(
            ({
                std_basic_ostream_char__std_char_traits_char__::operator_shl_12(
                    LvalueRef::bind(cout_197.with(|v| v.as_pointer())),
                    ({
                        std_basic_string_view_char__std_char_traits_char__::size(LvalueRef::bind(
                            txt.as_pointer(),
                        ))
                    }) as u64,
                )
            })
            .as_pointer(),
        ),
        { (*txt.borrow()).clone() },
    );
    object!(v, CxxVector<i8>, |v| CxxVector::construct(
        v.clone(),
        (((Rc::new(RefCell::new(CxxInitializerList::new(
            (Rc::new(RefCell::new(Box::<[_]>::from(['a' as i8, 'b' as i8,])))).decay(),
            2
        ))))
        .as_pointer())
        .bind_parameter_object(),)
    ));
    operator_shl_128(
        LvalueRef::bind(
            ({
                operator_shl_10(LvalueRef::bind(cout_197.with(|v| v.as_pointer())), {
                    let __v: Value<std_basic_string_view_char__std_char_traits_char__> =
                        Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                    std_basic_string_view_char__std_char_traits_char__::constructor_6_3(
                        __v.as_pointer(),
                        LvalueRef::bind(v.as_pointer()),
                    );
                    Rc::try_unwrap(__v).ok().unwrap().into_inner()
                })
            })
            .as_pointer(),
        ),
        '\n' as i8,
    );
    object!(
        in_,
        std_basic_stringstream_char__std_char_traits_char___std_allocator_char__::constructor_2(
            8 as std__Ios_Openmode
        )
    );
    {
        println_194(LvalueRef::bind(field_ptr!(
            field_ptr!(in_.as_pointer(), __base),
            __base_1
        )))
    };
    operator_shl_128(
        LvalueRef::bind(
            ({
                std_basic_ostream_char__std_char_traits_char__::operator_shl_6(
                    LvalueRef::bind(cout_197.with(|v| v.as_pointer())),
                    {
                        std_basic_ios_char__std_char_traits_char__::bad(LvalueRef::bind({
                            (*in_.borrow()).__vbase_ptr.clone()
                        }))
                    },
                )
            })
            .as_pointer(),
        ),
        '\n' as i8,
    );
    0
}
pub fn to_address_3(mut p: Ptr<i8>) -> Ptr<i8> {
    return (p).clone();
}
pub fn allocator_operator_EqualEqual_201(
    _a0: LvalueRef<Const<CxxAllocator<std___cpp2rust_locale_facet>>>,
    _a1: LvalueRef<Const<CxxAllocator<std___cpp2rust_locale_facet>>>,
) -> bool {
    let _a0 = _a0.const_cast();
    let _a1 = _a1.const_cast();
    return true;
}
pub fn allocator_operator_EqualEqual_202(
    _a0: LvalueRef<Const<CxxAllocator<Vec<i8>>>>,
    _a1: LvalueRef<Const<CxxAllocator<Vec<i8>>>>,
) -> bool {
    let _a0 = _a0.const_cast();
    let _a1 = _a1.const_cast();
    return true;
}
pub fn basic_string_construct_203(
    __return: Ptr<Vec<i8>>,
    other: LvalueRef<Const<Vec<i8>>>,
    mut pos: usize,
    mut n: usize,
) {
    let other = other.const_cast();
    if ({ pos } > { (*other.upgrade().deref()).len() - 1 }) {
        std::process::abort();
    }
    __return.write({
        let mut __tmp_159 = { (other.decay()).offset((pos) as isize) };
        let mut __tmp_160 = {
            (libcc2rs::min(n as u64, {
                (((*other.upgrade().deref()).len() - 1) as u64).wrapping_sub(pos as u64)
            })) as usize
        };
        let mut __v = Vec::with_capacity((__tmp_160) + 1);
        (__tmp_159).with_slice(__tmp_160, |__s| __v.extend_from_slice(__s));
        __v.push(0);
        __v
    });
    return;
}
pub fn basic_string_construct_165(
    __return: Ptr<Vec<i8>>,
    mut first: Ptr<i8>,
    mut last: Ptr<i8>,
    _a2: LvalueRef<Const<CxxAllocator<i8>>>,
) {
    let _a2 = _a2.const_cast();
    let string: Value<Vec<i8>> = Rc::new(RefCell::new(vec![0]));
    let _dtor_string = DestroyGuard::new(&string);
    'loop_: while { (first).clone() } != { (last).clone() } {
        'for_body: {
            {
                let mut __tmp_161 = { first.read() };
                string.with_mut(|__b0| {
                    (*__b0).pop();
                    (*__b0).push(__tmp_161);
                    (*__b0).push(0)
                })
            };
        }
        first.prefix_inc();
    }
    __return.write((*string.borrow_mut()).take_chars());
    return;
}
pub fn basic_string_construct_123(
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
                let mut __tmp_162 = {
                    (  { std_reverse_iterator___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char____ :: operator_deref ( LvalueRef::bind(first .as_pointer() ) , ) }   ).as_pointer().read()
                };
                string.with_mut(|__b0| {
                    (*__b0).pop();
                    (*__b0).push(__tmp_162);
                    (*__b0).push(0)
                })
            };
        }
        std_reverse_iterator___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char____ :: operator_inc_8 ( LvalueRef::bind(first .as_pointer() ) , ) ;
    }
    __return.write((*string.borrow_mut()).take_chars());
    return;
}pub fn basic_string_rbegin_124 ( self_: LvalueRef<Vec<i8> >, ) -> std_reverse_iterator___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char____{
    let self_ = self_.as_pointer();
    {
        temporary!(__tmp_163: Value<RandomAccessIterator<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        return {
            let __v: Value<std_reverse_iterator___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char____ > = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std_reverse_iterator___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char____::constructor_2(__v.as_pointer(), ParameterObject::bind(temporary!(__tmp_163 = Rc::new(RefCell::new(RandomAccessIterator::Vec((self_ .decay()).to_last()) )))) ) ;
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        };
    };
}pub fn basic_string_rend_125 ( self_: LvalueRef<Vec<i8> >, ) -> std_reverse_iterator___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char____{
    let self_ = self_.as_pointer();
    {
        temporary!(__tmp_164: Value<RandomAccessIterator<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        return {
            let __v: Value<std_reverse_iterator___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char____ > = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std_reverse_iterator___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char____::constructor_2(__v.as_pointer(), ParameterObject::bind(temporary!(__tmp_164 = Rc::new(RefCell::new(RandomAccessIterator::Vec( self_ .decay() ) )))) ) ;
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        };
    };
}
pub fn basic_string_append_182(
    self_: LvalueRef<Vec<i8>>,
    other: LvalueRef<Const<Vec<i8>>>,
    mut pos: usize,
    mut n: usize,
) -> LvalueRef<Vec<i8>> {
    let self_ = self_.as_pointer();
    let other = other.const_cast();
    return LvalueRef::bind({
        let mut __tmp_165 = {
            {
                let __v: Value<Vec<i8>> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                {
                    basic_string_construct_203(
                        __v.as_pointer(),
                        LvalueRef::bind((other).clone()),
                        pos,
                        n,
                    )
                };
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            }
        };
        self_.with_mut(|__v: &mut Vec<i8>| __v.append_chars((__tmp_165).chars()));
        (self_).clone()
    });
}
pub fn basic_string_insert_183(
    self_: LvalueRef<Vec<i8>>,
    mut pos: usize,
    mut n: usize,
    mut c: i8,
) -> LvalueRef<Vec<i8>> {
    let self_ = self_.as_pointer();
    return LvalueRef::bind({
        let mut __tmp_166 = {
            vec![c; (n) as usize]
                .iter()
                .cloned()
                .chain(std::iter::once(0))
                .collect::<Vec<_>>()
        };
        self_.with_mut(|__v: &mut Vec<i8>| __v.insert_chars(pos, (__tmp_166).chars()));
        (self_).clone()
    });
}
pub fn basic_string_insert_127(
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
        let mut __tmp_169 = {
            vec![c; (1_usize) as usize]
                .iter()
                .cloned()
                .chain(std::iter::once(0))
                .collect::<Vec<_>>()
        };
        self_.with_mut(|__v: &mut Vec<i8>| __v.insert_chars(pos, (__tmp_169).chars()));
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
pub fn basic_string_convert_164(
    self_: LvalueRef<Const<Vec<i8>>>,
) -> std_basic_string_view_char__std_char_traits_char__ {
    let self_ = self_.const_cast();
    return {
        let __v: Value<std_basic_string_view_char__std_char_traits_char__> =
            Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        std_basic_string_view_char__std_char_traits_char__::constructor_3(
            __v.as_pointer(),
            self_.decay(),
            { (*self_.upgrade().deref()).len() - 1 },
        );
        Rc::try_unwrap(__v).ok().unwrap().into_inner()
    };
}
pub fn basic_string_construct_193(
    __return: Ptr<Vec<i8>>,
    view: LvalueRef<Const<std_basic_string_view_char__std_char_traits_char__>>,
    _a1: LvalueRef<Const<CxxAllocator<i8>>>,
) {
    let view = view.const_cast();
    let _a1 = _a1.const_cast();
    __return.write({
        let mut __tmp_171 = {
            {
                std_basic_string_view_char__std_char_traits_char__::data(LvalueRef::bind(
                    (view).clone(),
                ))
            }
        };
        let mut __tmp_172 = {
            {
                std_basic_string_view_char__std_char_traits_char__::size(LvalueRef::bind(
                    (view).clone(),
                ))
            }
        };
        let mut __v = Vec::with_capacity((__tmp_172) + 1);
        (__tmp_171).with_slice(__tmp_172, |__s| __v.extend_from_slice(__s));
        __v.push(0);
        __v
    });
    return;
}
pub fn basic_string_append_180(
    self_: LvalueRef<Vec<i8>>,
    view: LvalueRef<Const<std_basic_string_view_char__std_char_traits_char__>>,
) -> LvalueRef<Vec<i8>> {
    let self_ = self_.as_pointer();
    let view = view.const_cast();
    return LvalueRef::bind({
        let mut __tmp_173 = {
            {
                std_basic_string_view_char__std_char_traits_char__::data(LvalueRef::bind(
                    (view).clone(),
                ))
            }
        };
        let mut __tmp_174 = {
            {
                std_basic_string_view_char__std_char_traits_char__::size(LvalueRef::bind(
                    (view).clone(),
                ))
            }
        };
        let __s = (__tmp_173).with_slice(__tmp_174, |__s| __s.to_vec());
        self_.with_mut(|__v: &mut Vec<i8>| __v.append_chars(&__s));
        (self_).clone()
    });
}
pub fn char_traits_eq_8(a: LvalueRef<Const<i8>>, b: LvalueRef<Const<i8>>) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return { (a.read()) as i32 } == { (b.read()) as i32 };
}
pub fn char_traits_lt_7(a: LvalueRef<Const<i8>>, b: LvalueRef<Const<i8>>) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    {
        return { ((a.read()) as u8) as i32 } < { ((b.read()) as u8) as i32 };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn char_traits_copy_93(mut to: Ptr<i8>, mut from: Ptr<i8>, mut n: usize) -> Ptr<i8> {
    {
        let mut i: usize = 0_usize;
        'loop_: while i < n {
            'for_body: {
                elem!(to, i).write(elem!(from, i).read());
            }
            i.prefix_inc();
        }
    }
    return (to).clone();
}
pub fn char_traits_copy_98(mut to: Ptr<i32>, mut from: Ptr<i32>, mut n: usize) -> Ptr<i32> {
    {
        let mut i: usize = 0_usize;
        'loop_: while i < n {
            'for_body: {
                elem!(to, i).write(elem!(from, i).read());
            }
            i.prefix_inc();
        }
    }
    return (to).clone();
}
pub fn char_traits_eof_94() -> i32 {
    return -1_i32 as i32;
}
pub fn char_traits_eof_99() -> u32 {
    return -1_i32 as u32;
}
pub fn char_traits_to_int_type_92(c: LvalueRef<Const<i8>>) -> i32 {
    let c = c.const_cast();
    {
        return ((c.read()) as u8) as i32;
    }
    panic!("ub: non-void function does not return a value")
}
pub fn char_traits_to_int_type_97(c: LvalueRef<Const<i32>>) -> u32 {
    let c = c.const_cast();
    {
        {
            return (c.read()) as u32;
        }
    }
    panic!("ub: non-void function does not return a value")
}
pub fn char_traits_to_char_type_96(c: LvalueRef<Const<i32>>) -> i8 {
    let c = c.const_cast();
    return (c.read()) as i8;
}
pub fn char_traits_to_char_type_101(c: LvalueRef<Const<u32>>) -> i32 {
    let c = c.const_cast();
    return (c.read()) as i32;
}
pub fn char_traits_eq_int_type_95(a: LvalueRef<Const<i32>>, b: LvalueRef<Const<i32>>) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return { a.read() } == { b.read() };
}
pub fn char_traits_eq_int_type_100(a: LvalueRef<Const<u32>>, b: LvalueRef<Const<u32>>) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return { a.read() } == { b.read() };
}
pub fn char_traits_not_eof_200(c: LvalueRef<Const<i32>>) -> i32 {
    let c = c.const_cast();
    return if (c.read()) == (-1_i32 as i32) {
        0
    } else {
        c.read()
    };
}
impl Constructor<(RvalueRef<Self>,)> for std_locale {
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        std_locale::constructor_2(__return.clone(), LvalueRef::bind((args).clone()));
    }
}
impl Swappable for std_istreambuf_iterator_char__std_char_traits_char__ {
    fn swap(t: LvalueRef<Self>, u: LvalueRef<Self>) {
        let t = t.as_pointer();
        let u = u.as_pointer();
        swap(((t).clone()).bind_lvalue(), ((u).clone()).bind_lvalue());
    }
}
impl Indirection<LvalueRef<Const<Self>>> for std_istreambuf_iterator_char__std_char_traits_char__ {
    type IndirectionResult = i8;
    fn indirection(a: LvalueRef<Const<Self>>) -> i8 {
        let a = a.const_cast();
        { Self::operator_deref(LvalueRef::bind((a).clone())) }
    }
}
impl PrefixIncrement<LvalueRef<Self>> for std_istreambuf_iterator_char__std_char_traits_char__ {
    type PrefixIncrementResult = LvalueRef<Self>;
    fn prefix_increment(a: LvalueRef<Self>) -> LvalueRef<Self> {
        let a = a.as_pointer();
        LvalueRef::bind(({ Self::operator_inc_7(LvalueRef::bind((a).clone())) }).as_pointer())
    }
}
impl PostfixIncrement<LvalueRef<Self>> for std_istreambuf_iterator_char__std_char_traits_char__ {
    type PostfixIncrementResult = std_istreambuf_iterator_char____proxy;
    fn postfix_increment(__return: Ptr<std_istreambuf_iterator_char____proxy>, a: LvalueRef<Self>) {
        let a = a.as_pointer();
        __return.write({ Self::operator_post_inc_8(LvalueRef::bind((a).clone()), 0) });
    }
}
impl Swappable for std_istreambuf_iterator_wchar_t__std_char_traits_wchar_t__ {
    fn swap(t: LvalueRef<Self>, u: LvalueRef<Self>) {
        let t = t.as_pointer();
        let u = u.as_pointer();
        swap(((t).clone()).bind_lvalue(), ((u).clone()).bind_lvalue());
    }
}
impl Indirection<LvalueRef<Const<Self>>>
    for std_istreambuf_iterator_wchar_t__std_char_traits_wchar_t__
{
    type IndirectionResult = i32;
    fn indirection(a: LvalueRef<Const<Self>>) -> i32 {
        let a = a.const_cast();
        { Self::operator_deref(LvalueRef::bind((a).clone())) }
    }
}
impl PrefixIncrement<LvalueRef<Self>>
    for std_istreambuf_iterator_wchar_t__std_char_traits_wchar_t__
{
    type PrefixIncrementResult = LvalueRef<Self>;
    fn prefix_increment(a: LvalueRef<Self>) -> LvalueRef<Self> {
        let a = a.as_pointer();
        LvalueRef::bind(({ Self::operator_inc_7(LvalueRef::bind((a).clone())) }).as_pointer())
    }
}
impl PostfixIncrement<LvalueRef<Self>>
    for std_istreambuf_iterator_wchar_t__std_char_traits_wchar_t__
{
    type PostfixIncrementResult = std_istreambuf_iterator_wchar_t____proxy;
    fn postfix_increment(
        __return: Ptr<std_istreambuf_iterator_wchar_t____proxy>,
        a: LvalueRef<Self>,
    ) {
        let a = a.as_pointer();
        __return.write({ Self::operator_post_inc_8(LvalueRef::bind((a).clone()), 0) });
    }
}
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
impl Constructor<(LvalueRef<Const<Self>>,)>
    for std_istreambuf_iterator_char__std_char_traits_char__
{
    fn construct(__return: Ptr<Self>, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.const_cast();
        __return.write(args.read());
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)>
    for std_istreambuf_iterator_wchar_t__std_char_traits_wchar_t__
{
    fn construct(__return: Ptr<Self>, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.const_cast();
        __return.write(args.read());
    }
}
impl Constructor<(RvalueRef<Self>,)> for std_istreambuf_iterator_char__std_char_traits_char__ {
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        __return.write(args.read());
    }
}
impl Constructor<(RvalueRef<Self>,)>
    for std_istreambuf_iterator_wchar_t__std_char_traits_wchar_t__
{
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        __return.write(args.read());
    }
}
impl MoveAssignable for std_basic_iostream_char__std_char_traits_char__ {
    fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!(
            "std_basic_iostream_char__std_char_traits_char__::move_assign is never defined"
        )
    }
}
impl Destructible for std_basic_iostream_wchar_t__std_char_traits_wchar_t__ {
    fn destroy(this: LvalueRef<Self>) {
        unreachable!(
            "std_basic_iostream_wchar_t__std_char_traits_wchar_t__::destroy is never defined"
        )
    }
}
impl MoveAssignable for std_basic_iostream_wchar_t__std_char_traits_wchar_t__ {
    fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!(
            "std_basic_iostream_wchar_t__std_char_traits_wchar_t__::move_assign is never defined"
        )
    }
}
impl MoveAssignable for std_basic_spanbuf_char__std_char_traits_char__ {
    fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!("std_basic_spanbuf_char__std_char_traits_char__::move_assign is never defined")
    }
}
impl MoveAssignable for std_basic_spanstream_char__std_char_traits_char__ {
    fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!(
            "std_basic_spanstream_char__std_char_traits_char__::move_assign is never defined"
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
impl MoveAssignable for std_basic_stringstream_char__std_char_traits_char___std_allocator_char__ {
    fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!(
            "std_basic_stringstream_char__std_char_traits_char___std_allocator_char__::move_assign is never defined"
        )
    }
}
pub fn __cpp2rust_init_globals() {
    let _ = size_4.with(|_| ());
    let _ = data_5.with(|_| ());
    let _ = npos_6.with(|_| ());
    let _ = none_15.with(|_| ());
    let _ = ctype_16.with(|_| ());
    let _ = numeric_17.with(|_| ());
    let _ = collate_18.with(|_| ());
    let _ = time_19.with(|_| ());
    let _ = monetary_20.with(|_| ());
    let _ = messages_21.with(|_| ());
    let _ = all_22.with(|_| ());
    let _ = boolalpha_58.with(|_| ());
    let _ = dec_59.with(|_| ());
    let _ = fixed_60.with(|_| ());
    let _ = hex_61.with(|_| ());
    let _ = internal_62.with(|_| ());
    let _ = left_63.with(|_| ());
    let _ = oct_64.with(|_| ());
    let _ = right_65.with(|_| ());
    let _ = scientific_66.with(|_| ());
    let _ = showbase_67.with(|_| ());
    let _ = showpoint_68.with(|_| ());
    let _ = showpos_69.with(|_| ());
    let _ = skipws_70.with(|_| ());
    let _ = unitbuf_71.with(|_| ());
    let _ = uppercase_72.with(|_| ());
    let _ = adjustfield_73.with(|_| ());
    let _ = basefield_74.with(|_| ());
    let _ = floatfield_75.with(|_| ());
    let _ = badbit_76.with(|_| ());
    let _ = eofbit_77.with(|_| ());
    let _ = failbit_78.with(|_| ());
    let _ = goodbit_79.with(|_| ());
    let _ = app_80.with(|_| ());
    let _ = ate_81.with(|_| ());
    let _ = binary_82.with(|_| ());
    let _ = in_83.with(|_| ());
    let _ = out_84.with(|_| ());
    let _ = trunc_85.with(|_| ());
    let _ = noreplace_86.with(|_| ());
    let _ = beg_87.with(|_| ());
    let _ = cur_88.with(|_| ());
    let _ = end_89.with(|_| ());
    let _ = upper_104.with(|_| ());
    let _ = lower_105.with(|_| ());
    let _ = alpha_106.with(|_| ());
    let _ = digit_107.with(|_| ());
    let _ = xdigit_108.with(|_| ());
    let _ = space_109.with(|_| ());
    let _ = print_110.with(|_| ());
    let _ = graph_111.with(|_| ());
    let _ = cntrl_112.with(|_| ());
    let _ = punct_113.with(|_| ());
    let _ = alnum_114.with(|_| ());
    let _ = blank_115.with(|_| ());
    let _ = table_size_116.with(|_| ());
    let _ = id_32.with(|_| ());
    let _ = id_34.with(|_| ());
    let _ = id_36.with(|_| ());
    let _ = __cpp2rust_cout_buffer_195.with(|_| ());
    let _ = cout_197.with(|_| ());
    let _ = dynamic_extent_198.with(|_| ());
}
