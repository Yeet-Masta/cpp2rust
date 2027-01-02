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
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std_reverse_iterator_std___cpp2rust_list_iterator_Value__false__ {
    #[offset(0)]
    #[byte_size(8)]
    base_: std___cpp2rust_list_iterator_Value__false_,
}
impl std_reverse_iterator_std___cpp2rust_list_iterator_Value__false__ {}
impl IteratorTraits for std_reverse_iterator_std___cpp2rust_list_iterator_Value__false__ {
    type DifferenceType = isize;
    type ValueType = Value_;
    type Pointer = Ptr<Value_>;
    type Reference = LvalueRef<Value_>;
    type IteratorCategory = BidirectionalIteratorTag;
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std_reverse_iterator_std___cpp2rust_list_iterator_Value__true__ {
    #[offset(0)]
    #[byte_size(8)]
    base_: std___cpp2rust_list_iterator_Value__true_,
}
impl std_reverse_iterator_std___cpp2rust_list_iterator_Value__true__ {}
impl IteratorTraits for std_reverse_iterator_std___cpp2rust_list_iterator_Value__true__ {
    type DifferenceType = isize;
    type ValueType = Value_;
    type Pointer = Ptr<Value_>;
    type Reference = LvalueRef<Const<Value_>>;
    type IteratorCategory = BidirectionalIteratorTag;
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std_move_iterator___gnu_cxx___normal_iterator_Value_ptr__std_vector_Value__std_allocator_Value____
{
    #[offset(0)]
    #[byte_size(8)]
    base_: RandomAccessIterator<Value_>,
}
impl std_move_iterator___gnu_cxx___normal_iterator_Value_ptr__std_vector_Value__std_allocator_Value____ { pub  fn constructor_2(this: Ptr<Self>, base: ParameterObject<RandomAccessIterator<Value_> >, ) { let base = base.as_pointer(); Constructor::construct( field_ptr!(this, base_) , (((base ).clone()).bind_rvalue(),)) ;
} pub fn base ( this: LvalueRef<Const<Self>> , __return: Ptr< RandomAccessIterator<Value_> > , ) { let this = this.const_cast(); Constructor::construct( __return.clone() , ((field_ptr!(this , base_) ).bind_lvalue_const(),)) ;
return ;
;
} pub fn operator_deref ( this: LvalueRef<Const<Self>> , ) -> RvalueRef<Value_ > { let this = this.const_cast(); return RvalueRef ::bind ( (Indirection::indirection((field_ptr!(this , base_) ).bind_lvalue_const())).as_pointer() ) ;
} pub fn operator_inc_9 ( this: LvalueRef<Self> , ) -> LvalueRef<std_move_iterator___gnu_cxx___normal_iterator_Value_ptr__std_vector_Value__std_allocator_Value____ > { let this = this.as_pointer(); PrefixIncrement::prefix_increment((field_ptr!(this , base_) ).bind_lvalue()).as_pointer() ;
return LvalueRef ::bind ( (this ).clone() ) ;
} pub fn operator_post_inc_10 ( this: LvalueRef<Self> , mut _a0 : i32 , ) -> std_move_iterator___gnu_cxx___normal_iterator_Value_ptr__std_vector_Value__std_allocator_Value____ { let this = this.as_pointer(); let mut old : std_move_iterator___gnu_cxx___normal_iterator_Value_ptr__std_vector_Value__std_allocator_Value____ = (  * this .upgrade().deref()   ).clone() ;
;
;
PrefixIncrement::prefix_increment((field_ptr!(this , base_) ).bind_lvalue()).as_pointer() ;
return old ;
} pub fn operator_dec_11 ( this: LvalueRef<Self> , ) -> LvalueRef<std_move_iterator___gnu_cxx___normal_iterator_Value_ptr__std_vector_Value__std_allocator_Value____ > { let this = this.as_pointer(); PrefixDecrement::prefix_decrement((field_ptr!(this , base_) ).bind_lvalue()).as_pointer() ;
return LvalueRef ::bind ( (this ).clone() ) ;
} pub fn operator_add_assign ( this: LvalueRef<Self> , mut n : isize , ) -> LvalueRef<std_move_iterator___gnu_cxx___normal_iterator_Value_ptr__std_vector_Value__std_allocator_Value____ > { let this = this.as_pointer(); {let __n: Value<isize> = Rc::new(RefCell::new( n  )); AdditionAssignment::addition_assignment((field_ptr!(this , base_) ).bind_lvalue(), __n.as_pointer().bind_lvalue_const()).as_pointer()} ;
return LvalueRef ::bind ( (this ).clone() ) ;
} }
impl IteratorTraits for std_move_iterator___gnu_cxx___normal_iterator_Value_ptr__std_vector_Value__std_allocator_Value____ { type DifferenceType = isize ; type ValueType = Value_ ; type Pointer = RandomAccessIterator<Value_> ; type Reference = RvalueRef<Value_ >; type IteratorCategory = RandomAccessIteratorTag ; }
pub fn operator_eq_0(
    a: LvalueRef<Const<std_move_iterator___gnu_cxx___normal_iterator_Value_ptr__std_vector_Value__std_allocator_Value____ >>,
    b: LvalueRef<Const<std_move_iterator___gnu_cxx___normal_iterator_Value_ptr__std_vector_Value__std_allocator_Value____ >>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return {
        temporary!(__tmp_0: Value<RandomAccessIterator<Value_> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_1: Value<RandomAccessIterator<Value_> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        Cpp17EqualityComparable::is_equal((temporary!(__tmp_0,   { std_move_iterator___gnu_cxx___normal_iterator_Value_ptr__std_vector_Value__std_allocator_Value____::base ( LvalueRef::bind((a ).clone()) , __tmp_0.as_pointer() , ) }   )).bind_lvalue_const(), (temporary!(__tmp_1,   { std_move_iterator___gnu_cxx___normal_iterator_Value_ptr__std_vector_Value__std_allocator_Value____::base ( LvalueRef::bind((b ).clone()) , __tmp_1.as_pointer() , ) }   )).bind_lvalue_const())
    };
}
pub fn operator_ne_1(
    a: LvalueRef<Const<std_move_iterator___gnu_cxx___normal_iterator_Value_ptr__std_vector_Value__std_allocator_Value____ >>,
    b: LvalueRef<Const<std_move_iterator___gnu_cxx___normal_iterator_Value_ptr__std_vector_Value__std_allocator_Value____ >>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return {
        temporary!(__tmp_2: Value<RandomAccessIterator<Value_> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_3: Value<RandomAccessIterator<Value_> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ! (   Cpp17EqualityComparable::is_equal((temporary!(__tmp_2,   { std_move_iterator___gnu_cxx___normal_iterator_Value_ptr__std_vector_Value__std_allocator_Value____::base ( LvalueRef::bind((a ).clone()) , __tmp_2.as_pointer() , ) }   )).bind_lvalue_const(), (temporary!(__tmp_3,   { std_move_iterator___gnu_cxx___normal_iterator_Value_ptr__std_vector_Value__std_allocator_Value____::base ( LvalueRef::bind((b ).clone()) , __tmp_3.as_pointer() , ) }   )).bind_lvalue_const())   )
    };
}
pub fn operator_sub_2(
    a: LvalueRef<Const<std_move_iterator___gnu_cxx___normal_iterator_Value_ptr__std_vector_Value__std_allocator_Value____ >>,
    b: LvalueRef<Const<std_move_iterator___gnu_cxx___normal_iterator_Value_ptr__std_vector_Value__std_allocator_Value____ >>,
) -> isize {
    let a = a.const_cast();
    let b = b.const_cast();
    return {
        temporary!(__tmp_5: Value<RandomAccessIterator<Value_> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_7: Value<RandomAccessIterator<Value_> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        match (
            temporary!(__tmp_5, {
                std_move_iterator___gnu_cxx___normal_iterator_Value_ptr__std_vector_Value__std_allocator_Value____::base ( LvalueRef::bind((a ).clone()) , __tmp_5.as_pointer() , )
            }),
            temporary!(__tmp_7, {
                std_move_iterator___gnu_cxx___normal_iterator_Value_ptr__std_vector_Value__std_allocator_Value____::base ( LvalueRef::bind((b ).clone()) , __tmp_7.as_pointer() , )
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
}pub fn make_move_iterator_3 ( it : ParameterObject<RandomAccessIterator<Value_> > , ) -> std_move_iterator___gnu_cxx___normal_iterator_Value_ptr__std_vector_Value__std_allocator_Value____{
    let it = it.as_pointer();
    {
        temporary!(__tmp_8: Value<RandomAccessIterator<Value_> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        return {
            let __v: Value<std_move_iterator___gnu_cxx___normal_iterator_Value_ptr__std_vector_Value__std_allocator_Value____ > = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std_move_iterator___gnu_cxx___normal_iterator_Value_ptr__std_vector_Value__std_allocator_Value____::constructor_2(__v.as_pointer(), ParameterObject::bind(temporary!(__tmp_8, Constructor::construct( __tmp_8.as_pointer() , (((it ).clone()).bind_rvalue(),)) )) ) ;
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        };
    };
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_allocator_arg_t {}
pub fn __cpp2rust_new_node_4(
    allocator: LvalueRef<Const<CxxAllocator<Value_>>>,
    args: LvalueRef<Const<Value_>>,
) -> Ptr<std___cpp2rust_list_node_Value_> {
    let allocator = allocator.const_cast();
    let args = args.const_cast();
    {
        return {
            let __p =
                Ptr::alloc(<std___cpp2rust_list_node_Value_ as ZeroInitialization>::zero_init());
            std___cpp2rust_list_node_Value_::constructor_1_1(
                __p.clone(),
                LvalueRef::bind((args).clone()),
            );
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_delete_5(
    allocator: LvalueRef<Const<CxxAllocator<Value_>>>,
    mut object: Ptr<std___cpp2rust_list_node_Value_>,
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
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(16)]
pub struct std___cpp2rust_list_link {
    #[offset(0)]
    #[byte_size(8)]
    pub next: Ptr<std___cpp2rust_list_link>,
    #[offset(8)]
    #[byte_size(8)]
    pub previous: Ptr<std___cpp2rust_list_link>,
}
impl std___cpp2rust_list_link {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
}
impl Default for std___cpp2rust_list_link {
    fn default() -> Self {
        {
            std___cpp2rust_list_link {
                next: Ptr::<std___cpp2rust_list_link>::null(),
                previous: Ptr::<std___cpp2rust_list_link>::null(),
            }
        }
    }
}
impl std___cpp2rust_list_node_Value_ {
    pub fn constructor_1_1(this: Ptr<Self>, args: LvalueRef<Const<Value_>>) {
        let args = args.const_cast();
        field!(this, __base).write(<std___cpp2rust_list_link>::default());
        Value_::constructor_2(field_ptr!(this, value), LvalueRef::bind((args).clone()));
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(48)]
pub struct std___cpp2rust_list_node_Value_ {
    #[offset(0)]
    #[byte_size(16)]
    pub __base: std___cpp2rust_list_link,
    #[offset(16)]
    #[byte_size(32)]
    pub value: Value_,
}
impl std___cpp2rust_list_node_Value_ {
    pub fn constructor_4(this: Ptr<Self>, _a0: LvalueRef<Const<std___cpp2rust_list_node_Value_>>) {
        let _a0 = _a0.const_cast();
        field!(this, __base).write(field!(_a0, __base).cloned());
        Value_::constructor_2(
            field_ptr!(this, value),
            LvalueRef::bind(field_ptr!(_a0, value)),
        );
    }
    pub fn constructor_5(this: Ptr<Self>, _a0: RvalueRef<std___cpp2rust_list_node_Value_>) {
        let _a0 = _a0.as_pointer();
        field!(this, __base).write({ (*_a0.upgrade().deref()).__base.clone() });
        Value_::constructor_3(
            field_ptr!(this, value),
            RvalueRef::bind(field_ptr!(_a0, value)),
        );
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std___cpp2rust_list_iterator_Value__false_ {
    #[offset(0)]
    #[byte_size(8)]
    pub __link_: Ptr<std___cpp2rust_list_link>,
}
impl std___cpp2rust_list_iterator_Value__false_ {
    pub fn constructor_2(this: Ptr<Self>, mut link: Ptr<std___cpp2rust_list_link>) {
        field!(this, __link_).write((link).clone());
    }
    pub fn operator_deref(this: LvalueRef<Const<Self>>) -> LvalueRef<Value_> {
        let this = this.const_cast();
        return LvalueRef::bind(field_ptr!(
            (field!(this, __link_).cloned()).map_non_null(|__p| __p
                .derived_ptr::<std___cpp2rust_list_node_Value_>(offset_of_field!(
                    std___cpp2rust_list_node_Value_,
                    __base
                ))),
            value
        ));
    }
    pub fn operator_inc_6(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std___cpp2rust_list_iterator_Value__false_> {
        let this = this.as_pointer();
        field!(this, __link_).write(field!(field!(this, __link_).cloned(), next).cloned());
        return LvalueRef::bind((this).clone());
    }
    pub fn operator_post_inc_7(
        this: LvalueRef<Self>,
        mut _a0: i32,
    ) -> std___cpp2rust_list_iterator_Value__false_ {
        let this = this.as_pointer();
        let mut old: std___cpp2rust_list_iterator_Value__false_ = (*this.upgrade().deref()).clone();
        field!(this, __link_).write(field!(field!(this, __link_).cloned(), next).cloned());
        return old;
    }
    pub fn operator_dec_8(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std___cpp2rust_list_iterator_Value__false_> {
        let this = this.as_pointer();
        field!(this, __link_).write(field!(field!(this, __link_).cloned(), previous).cloned());
        return LvalueRef::bind((this).clone());
    }
}
impl IteratorTraits for std___cpp2rust_list_iterator_Value__false_ {
    type DifferenceType = isize;
    type ValueType = Value_;
    type Pointer = Ptr<Value_>;
    type Reference = LvalueRef<Value_>;
    type IteratorCategory = BidirectionalIteratorTag;
}
impl std___cpp2rust_list_iterator_Value__true_ {
    pub fn constructor_3_1(
        this: Ptr<Self>,
        other: LvalueRef<Const<std___cpp2rust_list_iterator_Value__false_>>,
    ) {
        let other = other.const_cast();
        field!(this, __link_).write(field!(other, __link_).cloned());
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std___cpp2rust_list_iterator_Value__true_ {
    #[offset(0)]
    #[byte_size(8)]
    pub __link_: Ptr<std___cpp2rust_list_link>,
}
impl std___cpp2rust_list_iterator_Value__true_ {}
impl IteratorTraits for std___cpp2rust_list_iterator_Value__true_ {
    type DifferenceType = isize;
    type ValueType = Value_;
    type Pointer = Ptr<Value_>;
    type Reference = LvalueRef<Const<Value_>>;
    type IteratorCategory = BidirectionalIteratorTag;
}
pub fn operator_eq_7(
    a: LvalueRef<Const<std___cpp2rust_list_iterator_Value__false_>>,
    b: LvalueRef<Const<std___cpp2rust_list_iterator_Value__false_>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return { field!(a, __link_).cloned() } == { field!(b, __link_).cloned() };
}
pub fn operator_ne_8(
    a: LvalueRef<Const<std___cpp2rust_list_iterator_Value__false_>>,
    b: LvalueRef<Const<std___cpp2rust_list_iterator_Value__false_>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return { field!(a, __link_).cloned() } != { field!(b, __link_).cloned() };
}
impl std_list_Value__std_allocator_Value__ {
    pub fn constructor_5_1(
        this: Ptr<Self>,
        first: ParameterObject<RandomAccessIterator<Value_>>,
        last: ParameterObject<RandomAccessIterator<Value_>>,
        allocator: LvalueRef<Const<CxxAllocator<Value_>>>,
    ) {
        let first = first.as_pointer();
        let last = last.as_pointer();
        let allocator = allocator.const_cast();
        field!(this, end_).write(Ptr::alloc(<std___cpp2rust_list_link>::default()));
        field!(this, size_).write(0_usize);
        field!(this, allocator_).write(Default::default());
        {
            std_list_Value__std_allocator_Value__::__reset(LvalueRef::bind(this.clone()))
        };
        {
            temporary!(__tmp_9: Value<RandomAccessIterator<Value_> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_10: Value<RandomAccessIterator<Value_> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_11: Value<std___cpp2rust_list_iterator_Value__false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                let __object = this.clone();
                temporary!(
                    __tmp_9,
                    Constructor::construct(
                        __tmp_9.as_pointer(),
                        (((first).clone()).bind_lvalue_const(),)
                    )
                );
                temporary!(
                    __tmp_10,
                    Constructor::construct(
                        __tmp_10.as_pointer(),
                        (((last).clone()).bind_lvalue_const(),)
                    )
                );
                std_list_Value__std_allocator_Value__::insert_52_class___gnu_cxx___normal_iterator_const_struct_Value_ptr__class_std_vector_struct_Value____0 ( LvalueRef::bind(__object) , { let __v: Value<std___cpp2rust_list_iterator_Value__true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_list_iterator_Value__true_::constructor_3_1(__v.as_pointer(), LvalueRef::bind(temporary!(__tmp_11 = Rc::new(RefCell::new(  { std_list_Value__std_allocator_Value__::end_22 ( LvalueRef::bind(this.clone()) , ) }   ))) )) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } , ParameterObject::bind(__tmp_9.as_pointer()) , ParameterObject::bind(__tmp_10.as_pointer()) , )
            }
        };
    }
}
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord)]
#[byte_size(24)]
pub struct std_list_Value__std_allocator_Value__ {
    #[offset(0)]
    #[byte_size(8)]
    end_: Ptr<std___cpp2rust_list_link>,
    #[offset(8)]
    size_: usize,
    #[offset(16)]
    #[byte_size(1)]
    allocator_: CxxAllocator<Value_>,
}
impl std_list_Value__std_allocator_Value__ {
    pub fn begin_19(this: LvalueRef<Self>) -> std___cpp2rust_list_iterator_Value__false_ {
        let this = this.as_pointer();
        return {
            let __v: Value<std___cpp2rust_list_iterator_Value__false_> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std___cpp2rust_list_iterator_Value__false_::constructor_2(
                __v.as_pointer(),
                field!(field!(this, end_).cloned(), next).cloned(),
            );
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        };
    }
    pub fn end_22(this: LvalueRef<Self>) -> std___cpp2rust_list_iterator_Value__false_ {
        let this = this.as_pointer();
        return {
            let __v: Value<std___cpp2rust_list_iterator_Value__false_> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std___cpp2rust_list_iterator_Value__false_::constructor_2(
                __v.as_pointer(),
                field!(this, end_).cloned(),
            );
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        };
    }
    pub fn clear(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        let mut link: Ptr<std___cpp2rust_list_link> =
            field!(field!(this, end_).cloned(), next).cloned();
        'loop_: while { (link).clone() } != { field!(this, end_).cloned() } {
            let mut next: Ptr<std___cpp2rust_list_link> = field!(link, next).cloned();
            {
                std_list_Value__std_allocator_Value__::__delete(
                    LvalueRef::bind(this.clone()),
                    (link).map_non_null(|__p| {
                        __p.derived_ptr::<std___cpp2rust_list_node_Value_>(offset_of_field!(
                            std___cpp2rust_list_node_Value_,
                            __base
                        ))
                    }),
                )
            };
            link = (next).clone();
        }
        ({ std_list_Value__std_allocator_Value__::__reset(LvalueRef::bind(this.clone())) });
    }
    fn __delete(this: LvalueRef<Self>, mut node: Ptr<std___cpp2rust_list_node_Value_>) {
        let this = this.as_pointer();
        {
            __cpp2rust_delete_5(
                LvalueRef::bind(field_ptr!(this, allocator_)),
                (node).clone(),
            )
        };
    }
    fn __reset(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        field!(field!(this, end_).cloned(), next).write(field!(this, end_).cloned());
        field!(field!(this, end_).cloned(), previous).write(field!(this, end_).cloned());
        field!(this, size_).write(0_usize);
    }
    fn __link(
        this: LvalueRef<Self>,
        mut next: Ptr<std___cpp2rust_list_link>,
        mut link: Ptr<std___cpp2rust_list_link>,
    ) -> std___cpp2rust_list_iterator_Value__false_ {
        let this = this.as_pointer();
        field!(link, next).write((next).clone());
        field!(link, previous).write(field!(next, previous).cloned());
        field!(field!(next, previous).cloned(), next).write((link).clone());
        field!(next, previous).write((link).clone());
        field!(this, size_).with_mut(|__v| {
            __v.prefix_inc();
        });
        return {
            let __v: Value<std___cpp2rust_list_iterator_Value__false_> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std___cpp2rust_list_iterator_Value__false_::constructor_2(
                __v.as_pointer(),
                (link).clone(),
            );
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        };
    }
    pub fn insert_52_class___gnu_cxx___normal_iterator_const_struct_Value_ptr__class_std_vector_struct_Value____0(
        this: LvalueRef<Self>,
        mut position: std___cpp2rust_list_iterator_Value__true_,
        first: ParameterObject<RandomAccessIterator<Value_>>,
        last: ParameterObject<RandomAccessIterator<Value_>>,
    ) -> std___cpp2rust_list_iterator_Value__false_ {
        let first = first.as_pointer();
        let last = last.as_pointer();
        let this = this.as_pointer();
        let mut before: Ptr<std___cpp2rust_list_link> = field!(position.__link_, previous).cloned();
        'loop_: while NotEqualComparable::is_not_equal(
            ((first).clone()).bind_lvalue_const(),
            ((last).clone()).bind_lvalue_const(),
        ) {
            {
                std_list_Value__std_allocator_Value__::__link(
                    LvalueRef::bind(this.clone()),
                    (position.__link_).clone(),
                    ({
                        std_list_Value__std_allocator_Value__::__new_75_const_struct_Value_ref(
                            LvalueRef::bind(this.clone()),
                            LvalueRef::bind(
                                (Indirection::indirection(((first).clone()).bind_lvalue_const()))
                                    .const_cast(),
                            ),
                        )
                    })
                    .map_non_null(|__p| field_ptr!(__p, __base)),
                )
            };
            PrefixIncrement::prefix_increment(((first).clone()).bind_lvalue()).as_pointer();
        }
        return {
            let __v: Value<std___cpp2rust_list_iterator_Value__false_> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std___cpp2rust_list_iterator_Value__false_::constructor_2(
                __v.as_pointer(),
                field!(before, next).cloned(),
            );
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        };
    }
    fn __new_75_const_struct_Value_ref(
        this: LvalueRef<Self>,
        args: LvalueRef<Const<Value_>>,
    ) -> Ptr<std___cpp2rust_list_node_Value_> {
        let this = this.as_pointer();
        let args = args.const_cast();
        return {
            __cpp2rust_new_node_4(
                LvalueRef::bind(field_ptr!(this, allocator_)),
                LvalueRef::bind((args).clone()),
            )
        };
    }
}
impl Destructible for std_list_Value__std_allocator_Value__ {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        {
            std_list_Value__std_allocator_Value__::clear(LvalueRef::bind(this.clone()))
        };
        field!(this, end_).cloned().delete();
        Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, allocator_)));
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(32)]
pub struct Value_ {
    #[offset(0)]
    #[byte_size(32)]
    pub text: Vec<i8>,
}
impl Value_ {
    pub fn constructor_1(this: Ptr<Self>, mut d: f64) {
        field!(this, text).write(
            libcc2rs::format_c(b"%f", &[VaArg::Double((d) as f64)])
                .into_iter()
                .map(|__b| __b as i8)
                .chain([0])
                .collect::<Vec<_>>(),
        );
    }
    pub fn constructor_2(this: Ptr<Self>, o: LvalueRef<Const<Value_>>) {
        let o = o.const_cast();
        field!(this, text).write({
            let mut r = field!(o, text).cloned();
            r.pop();
            (Ptr::<i8>::from_string_literal(b"c")).with_c_str(|__s| r.extend_from_slice(__s));
            r.push(0);
            r
        });
    }
    pub fn constructor_3(this: Ptr<Self>, o: RvalueRef<Value_>) {
        let o = o.as_pointer();
        field!(this, text).write(field!(o, text).with_mut(|__v: &mut Vec<i8>| __v.take_chars()));
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Trivial)]
#[byte_size(8)]
pub struct Wrap {
    #[offset(0)]
    #[byte_size(8)]
    pub ref_: Ptr<Value_>,
}
impl Wrap {
    pub fn to_Value_(this: LvalueRef<Const<Self>>, __return: Ptr<Value_>) {
        let this = this.const_cast();
        Value_::constructor_2(
            __return.clone(),
            LvalueRef::bind((field!(this, ref_).cloned()).clone()),
        );
        return;
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(24)]
pub struct Path {
    #[offset(0)]
    #[byte_size(24)]
    pub parts: CxxVector<Value_>,
}
impl Path {
    pub fn append(this: LvalueRef<Self>, o: LvalueRef<Const<Path>>) {
        let this = this.as_pointer();
        let o = o.const_cast();
        CxxVector::insert_iterators(
            (field_ptr!(this, parts)).bind_lvalue(),
            (({ Rc::new(RefCell::new(((*this.upgrade().deref()).parts).end())) }).as_pointer())
                .bind_parameter_object(),
            (({ Rc::new(RefCell::new(((*o.upgrade().deref()).parts).begin())) }).as_pointer())
                .bind_parameter_object(),
            (({ Rc::new(RefCell::new(((*o.upgrade().deref()).parts).end())) }).as_pointer())
                .bind_parameter_object(),
        );
    }
    pub fn prepend(this: LvalueRef<Self>, o: RvalueRef<Path>) {
        let this = this.as_pointer();
        let o = o.as_pointer();
        {
            temporary!(__tmp_12: Value<RandomAccessIterator<Value_> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_13: Value<RandomAccessIterator<Value_> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_14: Value<RandomAccessIterator<Value_> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            CxxVector::insert_iterators(
                (field_ptr!(this, parts)).bind_lvalue(),
                (temporary!(
                    __tmp_12,
                    Constructor::construct(
                        __tmp_12.as_pointer(),
                        (
                            (({
                                Rc::new(RefCell::new(((*this.upgrade().deref()).parts).begin()))
                            })
                            .as_pointer())
                            .bind_lvalue_const(),
                        )
                    )
                ))
                .bind_parameter_object(),
                ((Rc::new(RefCell::new({
                    temporary!(
                        __tmp_13 = Rc::new(RefCell::new(((*o.upgrade().deref()).parts).begin()))
                    );
                    make_move_iterator_3(ParameterObject::bind(__tmp_13.as_pointer()))
                })))
                .as_pointer())
                .bind_parameter_object(),
                ((Rc::new(RefCell::new({
                    temporary!(
                        __tmp_14 = Rc::new(RefCell::new(((*o.upgrade().deref()).parts).end()))
                    );
                    make_move_iterator_3(ParameterObject::bind(__tmp_14.as_pointer()))
                })))
                .as_pointer())
                .bind_parameter_object(),
            )
        };
    }
    pub fn constructor_2(this: Ptr<Self>, _a0: LvalueRef<Const<Path>>) {
        let _a0 = _a0.const_cast();
        CxxVector::construct(
            field_ptr!(this, parts),
            ((field_ptr!(_a0, parts)).bind_lvalue_const(),),
        );
    }
    pub fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<Path>) {
        let _a0 = _a0.as_pointer();
        CxxVector::construct(
            field_ptr!(this, parts),
            ((field_ptr!(_a0, parts)).bind_rvalue(),),
        );
    }
    pub fn constructor_1(this: Ptr<Self>) {
        CxxVector::construct(field_ptr!(this, parts), ());
    }
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    object!(mut numbers, CxxVector<f64>, |numbers| CxxVector::construct(
        numbers,
        (((Rc::new(RefCell::new(CxxInitializerList::new(
            (Rc::new(RefCell::new(Box::<[_]>::from([1_f64, 2_f64,])))).decay(),
            2
        ))))
        .as_pointer())
        .bind_parameter_object(),)
    ));
    object!(from, CxxVector<Value_>, |from| CxxVector::construct_range(
        from.clone(),
        ((Rc::new(RefCell::new((numbers).begin()))).as_pointer()).bind_parameter_object(),
        ((Rc::new(RefCell::new((numbers).end()))).as_pointer()).bind_parameter_object(),
        ()
    ));
    object!(mut copy, CxxVector<Value_>, |copy| {
        CxxVector::construct_range(
            copy,
            (({ Rc::new(RefCell::new((*from.borrow()).begin())) }).as_pointer())
                .bind_parameter_object(),
            (({ Rc::new(RefCell::new((*from.borrow()).end())) }).as_pointer())
                .bind_parameter_object(),
            (),
        )
    });
    object!(
        again,
        CxxVector<Value_>,
        |again| CxxVector::construct_range(
            again.clone(),
            ((Rc::new(RefCell::new((copy).begin()))).as_pointer()).bind_parameter_object(),
            ((Rc::new(RefCell::new((copy).end()))).as_pointer()).bind_parameter_object(),
            ()
        )
    );
    object!(c2, CxxVector<Value_>, |c2| CxxVector::construct_range(
        c2.clone(),
        ((Rc::new(RefCell::new((copy).begin()))).as_pointer()).bind_parameter_object(),
        ((Rc::new(RefCell::new((copy).end()))).as_pointer()).bind_parameter_object(),
        ()
    ));
    object!(mut wraps, CxxVector<Wrap>, |wraps| CxxVector::construct(
        wraps,
        (((Rc::new(RefCell::new(CxxInitializerList::new(
            (Rc::new(RefCell::new(Box::<[_]>::from([
                Wrap {
                    ref_: ({ (*from.borrow()).element(0_usize) }),
                },
                Wrap {
                    ref_: ({ (*from.borrow()).element(1_usize) }),
                },
            ]))))
            .decay(),
            2
        ))))
        .as_pointer())
        .bind_parameter_object(),)
    ));
    object!(unwrapped, CxxVector<Value_>, |unwrapped| {
        temporary!(__tmp_15: Value<RandomAccessIterator<Wrap> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_16: Value<RandomAccessIterator<Wrap> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_17: Value<CxxAllocator<Value_> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(__tmp_15 = Rc::new(RefCell::new((wraps).begin())));
            temporary!(__tmp_16 = Rc::new(RefCell::new((wraps).end())));
            temporary!(__tmp_17 = Rc::new(RefCell::new(CxxAllocator::zero_init())));
            vector_construct_values_9(
                unwrapped.clone(),
                ParameterObject::bind(__tmp_15.as_pointer()),
                ParameterObject::bind(__tmp_16.as_pointer()),
                LvalueRef::bind(__tmp_17.as_pointer()),
            )
        }
    });
    object!(p, Path::constructor_1());
    object!(q, Path::constructor_1());
    {
        temporary!(__tmp_18: Value<Value_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        CxxVector::push_back(
            (field_ptr!(p.as_pointer(), parts)).bind_lvalue(),
            (temporary!(
                __tmp_18,
                Value_::constructor_1(__tmp_18.as_pointer(), 3_f64)
            ))
            .bind_rvalue(),
        )
    };
    {
        Path::append(
            LvalueRef::bind(q.as_pointer()),
            LvalueRef::bind(p.as_pointer()),
        )
    };
    {
        Path::append(
            LvalueRef::bind(q.as_pointer()),
            LvalueRef::bind(p.as_pointer()),
        )
    };
    {
        Path::prepend(
            LvalueRef::bind(q.as_pointer()),
            RvalueRef::bind(p.as_pointer()),
        )
    };
    object!(l, std_list_Value__std_allocator_Value__, |l| {
        temporary!(__tmp_19: Value<RandomAccessIterator<Value_> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_20: Value<RandomAccessIterator<Value_> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_21: Value<CxxAllocator<Value_> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        std_list_Value__std_allocator_Value__::constructor_5_1(
            l.clone(),
            ParameterObject::bind(temporary!(__tmp_19 = Rc::new(RefCell::new((copy).begin())))),
            ParameterObject::bind(temporary!(__tmp_20 = Rc::new(RefCell::new((copy).end())))),
            LvalueRef::bind(temporary!(
                __tmp_21 = Rc::new(RefCell::new(CxxAllocator::zero_init()))
            )),
        )
    });
    object!(
        assigned,
        CxxVector<Value_>,
        |assigned| CxxVector::construct(assigned.clone(), ())
    );
    CxxVector::assign_iterators(
        (assigned.as_pointer()).bind_lvalue(),
        ((Rc::new(RefCell::new((copy).begin()))).as_pointer()).bind_parameter_object(),
        ((Rc::new(RefCell::new((copy).end()))).as_pointer()).bind_parameter_object(),
    );
    CxxVector::assign_iterators(
        (assigned.as_pointer()).bind_lvalue(),
        ((Rc::new(RefCell::new({
            std_list_Value__std_allocator_Value__::begin_19(LvalueRef::bind(l.as_pointer()))
        })))
        .as_pointer())
        .bind_parameter_object(),
        ((Rc::new(RefCell::new({
            std_list_Value__std_allocator_Value__::end_22(LvalueRef::bind(l.as_pointer()))
        })))
        .as_pointer())
        .bind_parameter_object(),
    );
    {
        temporary!(__tmp_23: Value<Box<[ Ptr< CxxVector<Value_> > ]> > = Rc::new(RefCell::new((0..6).map(|_| ZeroInitialization::zero_init()).collect())));
        temporary!(__tmp_22: Value<CxxInitializerList<Ptr< CxxVector<Value_> >> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        let __range1: Ptr<CxxInitializerList<Ptr<CxxVector<Value_>>>> = temporary!(
            __tmp_22 = Rc::new(RefCell::new(CxxInitializerList::new(
                temporary!(
                    __tmp_23 = Rc::new(RefCell::new(Box::<[_]>::from([
                        from.as_pointer(),
                        again.as_pointer(),
                        c2.as_pointer(),
                        unwrapped.as_pointer(),
                        field_ptr!(q.as_pointer(), parts),
                        assigned.as_pointer(),
                    ])))
                )
                .decay(),
                6
            )))
        );
        let __begin1: Value<Ptr<Ptr<CxxVector<Value_>>>> =
            Rc::new(RefCell::new({ (*__range1.upgrade().deref()).begin() }));
        let __end1: Value<Ptr<Ptr<CxxVector<Value_>>>> =
            Rc::new(RefCell::new({ (*__range1.upgrade().deref()).end() }));
        'loop_: for _ in Iterator::new(
            (__begin1.as_pointer()).bind_lvalue(),
            (__end1.as_pointer()).bind_lvalue_const(),
        ) {
            let mut v: Ptr<CxxVector<Value_>> = (*__begin1.borrow()).read();
            {
                let __begin2: Value<RandomAccessIterator<Value_>> =
                    Rc::new(RefCell::new((*v.upgrade().deref()).begin()));
                let __end2: Value<RandomAccessIterator<Value_>> =
                    Rc::new(RefCell::new((*v.upgrade().deref()).end()));
                'loop_: for _ in Iterator::new(
                    (__begin2.as_pointer()).bind_lvalue(),
                    (__end2.as_pointer()).bind_lvalue_const(),
                ) {
                    let e: Ptr<Value_> =
                        (Indirection::indirection((__begin2.as_pointer()).bind_lvalue_const()))
                            .as_pointer();
                    printf!(b"%s ", field_ref!(e, text).decay());
                }
            }
            printf!(b"\n");
        }
    }
    0
}
pub fn distance_between_10(
    first: ParameterObject<RandomAccessIterator<Wrap>>,
    last: ParameterObject<RandomAccessIterator<Wrap>>,
    _a2: RandomAccessIteratorTag,
) -> isize {
    let first = first.as_pointer();
    let last = last.as_pointer();
    let _a2: Value<RandomAccessIteratorTag> = Rc::new(RefCell::new(_a2));
    return {
        let __r: Value<isize> = Rc::new(RefCell::new(0));
        Subtraction::subtraction(
            __r.as_pointer(),
            ((last).clone()).bind_lvalue_const(),
            ((first).clone()).bind_lvalue_const(),
        );
        __r.as_pointer().read()
    };
}
pub fn distance_11(
    first: ParameterObject<RandomAccessIterator<Wrap>>,
    last: ParameterObject<RandomAccessIterator<Wrap>>,
) -> isize {
    let first = first.as_pointer();
    let last = last.as_pointer();
    {
        temporary!(__tmp_24: Value<RandomAccessIterator<Wrap> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_25: Value<RandomAccessIterator<Wrap> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        return {
            temporary!(
                __tmp_24,
                Constructor::construct(
                    __tmp_24.as_pointer(),
                    (((first).clone()).bind_lvalue_const(),)
                )
            );
            temporary!(
                __tmp_25,
                Constructor::construct(
                    __tmp_25.as_pointer(),
                    (((last).clone()).bind_lvalue_const(),)
                )
            );
            distance_between_10(
                ParameterObject::bind(__tmp_24.as_pointer()),
                ParameterObject::bind(__tmp_25.as_pointer()),
                RandomAccessIteratorTag,
            )
        };
    };
}
pub fn allocator_allocate_12(
    self_: LvalueRef<CxxAllocator<Value_>>,
    mut n: usize,
    mut _a2: AnyPtr,
) -> Ptr<Value_> {
    let self_ = self_.as_pointer();
    return <CxxAllocator<Value_> as Cpp17Allocator>::allocate(((self_).clone()).bind_lvalue(), n);
}
pub fn allocator_allocate_13(
    self_: LvalueRef<CxxAllocator<f64>>,
    mut n: usize,
    mut _a2: AnyPtr,
) -> Ptr<f64> {
    let self_ = self_.as_pointer();
    return <CxxAllocator<f64> as Cpp17Allocator>::allocate(((self_).clone()).bind_lvalue(), n);
}
pub fn allocator_allocate_14(
    self_: LvalueRef<CxxAllocator<Wrap>>,
    mut n: usize,
    mut _a2: AnyPtr,
) -> Ptr<Wrap> {
    let self_ = self_.as_pointer();
    return <CxxAllocator<Wrap> as Cpp17Allocator>::allocate(((self_).clone()).bind_lvalue(), n);
}
pub fn allocator_max_size_15(_a0: LvalueRef<Const<CxxAllocator<Value_>>>) -> usize {
    let _a0 = _a0.const_cast();
    return (((-1_i32 as usize) as usize).wrapping_div(2_usize) as u64).wrapping_div(32usize as u64)
        as usize;
}
pub fn allocator_max_size_16(_a0: LvalueRef<Const<CxxAllocator<f64>>>) -> usize {
    let _a0 = _a0.const_cast();
    return (((-1_i32 as usize) as usize).wrapping_div(2_usize) as u64)
        .wrapping_div(::std::mem::size_of::<f64>() as u64) as usize;
}
pub fn allocator_max_size_17(_a0: LvalueRef<Const<CxxAllocator<Wrap>>>) -> usize {
    let _a0 = _a0.const_cast();
    return (((-1_i32 as usize) as usize).wrapping_div(2_usize) as u64).wrapping_div(8usize as u64)
        as usize;
}
pub fn allocator_construct_18(
    _a0: LvalueRef<CxxAllocator<Value_>>,
    mut object: Ptr<Value_>,
    args: LvalueRef<Const<Value_>>,
) {
    let _a0 = _a0.as_pointer();
    let args = args.const_cast();
    {
        let __p = ((object).to_any()).reinterpret_cast::<Value_>();
        Value_::constructor_2(__p.clone(), LvalueRef::bind((args).clone()));
        __p
    };
}
pub fn allocator_construct_19(
    _a0: LvalueRef<CxxAllocator<Value_>>,
    mut object: Ptr<Value_>,
    args: RvalueRef<Value_>,
) {
    let _a0 = _a0.as_pointer();
    let args = args.as_pointer();
    {
        let __p = ((object).to_any()).reinterpret_cast::<Value_>();
        Value_::constructor_3(__p.clone(), RvalueRef::bind((args).clone()));
        __p
    };
}
pub fn allocator_construct_20(
    _a0: LvalueRef<CxxAllocator<Value_>>,
    mut object: Ptr<Value_>,
    args: LvalueRef<Const<f64>>,
) {
    let _a0 = _a0.as_pointer();
    let args = args.const_cast();
    {
        let __p = ((object).to_any()).reinterpret_cast::<Value_>();
        Value_::constructor_1(__p.clone(), args.read());
        __p
    };
}
pub fn allocator_construct_21(
    _a0: LvalueRef<CxxAllocator<Value_>>,
    mut object: Ptr<Value_>,
    args: LvalueRef<Value_>,
) {
    let _a0 = _a0.as_pointer();
    let args = args.as_pointer();
    {
        let __p = ((object).to_any()).reinterpret_cast::<Value_>();
        Value_::constructor_2(__p.clone(), LvalueRef::bind((args).clone()));
        __p
    };
}
pub fn allocator_construct_22(
    _a0: LvalueRef<CxxAllocator<Value_>>,
    mut object: Ptr<Value_>,
    args: LvalueRef<Wrap>,
) {
    let _a0 = _a0.as_pointer();
    let args = args.as_pointer();
    {
        let __p = ((object).to_any()).reinterpret_cast::<Value_>();
        {
            Wrap::to_Value_(LvalueRef::bind((args).clone()), __p.clone())
        };
        __p
    };
}
pub fn allocator_construct_23(
    _a0: LvalueRef<CxxAllocator<f64>>,
    mut object: Ptr<f64>,
    args: LvalueRef<Const<f64>>,
) {
    let _a0 = _a0.as_pointer();
    let args = args.const_cast();
    {
        let __p = ((object).to_any()).reinterpret_cast::<f64>();
        (__p.clone()).write(args.read());
        __p
    };
}
pub fn allocator_construct_24(
    _a0: LvalueRef<CxxAllocator<Wrap>>,
    mut object: Ptr<Wrap>,
    args: LvalueRef<Const<Wrap>>,
) {
    let _a0 = _a0.as_pointer();
    let args = args.const_cast();
    {
        let __p = ((object).to_any()).reinterpret_cast::<Wrap>();
        (__p.clone()).write((*args.upgrade().deref()).clone());
        __p
    };
}
pub fn allocator_construct_25(
    _a0: LvalueRef<CxxAllocator<f64>>,
    mut object: Ptr<f64>,
    args: RvalueRef<f64>,
) {
    let _a0 = _a0.as_pointer();
    let args = args.as_pointer();
    {
        let __p = ((object).to_any()).reinterpret_cast::<f64>();
        (__p.clone()).write(args.read());
        __p
    };
}
pub fn allocator_construct_26(
    _a0: LvalueRef<CxxAllocator<Wrap>>,
    mut object: Ptr<Wrap>,
    args: RvalueRef<Wrap>,
) {
    let _a0 = _a0.as_pointer();
    let args = args.as_pointer();
    {
        let __p = ((object).to_any()).reinterpret_cast::<Wrap>();
        (__p.clone()).write((*args.upgrade().deref()).clone());
        __p
    };
}
pub fn allocator_destroy_27(_a0: LvalueRef<CxxAllocator<Value_>>, mut object: Ptr<Value_>) {
    let _a0 = _a0.as_pointer();
    Destructible::destroy(ReferenceBinding::bind_lvalue((object).clone()));
}
pub fn allocator_destroy_28(_a0: LvalueRef<CxxAllocator<f64>>, mut object: Ptr<f64>) {
    let _a0 = _a0.as_pointer();
}
pub fn allocator_destroy_29(_a0: LvalueRef<CxxAllocator<Wrap>>, mut object: Ptr<Wrap>) {
    let _a0 = _a0.as_pointer();
}
pub fn allocator_operator_EqualEqual_30(
    _a0: LvalueRef<Const<CxxAllocator<Value_>>>,
    _a1: LvalueRef<Const<CxxAllocator<Value_>>>,
) -> bool {
    let _a0 = _a0.const_cast();
    let _a1 = _a1.const_cast();
    return true;
}
pub fn vector_reserve_range_31(
    self_: LvalueRef<CxxVector<Value_>>,
    first: LvalueRef<Const<RandomAccessIterator<Wrap>>>,
    last: LvalueRef<Const<RandomAccessIterator<Wrap>>>,
    _a3: ForwardIteratorTag,
) {
    let self_ = self_.as_pointer();
    let first = first.const_cast();
    let last = last.const_cast();
    let _a3: Value<ForwardIteratorTag> = Rc::new(RefCell::new(_a3));
    {
        temporary!(__tmp_26: Value<RandomAccessIterator<Wrap> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_27: Value<RandomAccessIterator<Wrap> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        CxxVector::reserve(
            ((self_).clone()).bind_lvalue(),
            ({
                temporary!(
                    __tmp_26,
                    Constructor::construct(
                        __tmp_26.as_pointer(),
                        (((first).clone()).bind_lvalue_const(),)
                    )
                );
                temporary!(
                    __tmp_27,
                    Constructor::construct(
                        __tmp_27.as_pointer(),
                        (((last).clone()).bind_lvalue_const(),)
                    )
                );
                distance_11(
                    ParameterObject::bind(__tmp_26.as_pointer()),
                    ParameterObject::bind(__tmp_27.as_pointer()),
                )
            }) as usize,
        )
    };
}
pub fn vector_construct_values_9(
    __return: Ptr<CxxVector<Value_>>,
    first: ParameterObject<RandomAccessIterator<Wrap>>,
    last: ParameterObject<RandomAccessIterator<Wrap>>,
    allocator: LvalueRef<Const<CxxAllocator<Value_>>>,
) {
    let first = first.as_pointer();
    let last = last.as_pointer();
    let allocator = allocator.const_cast();
    object!(result, CxxVector<Value_>, |result| CxxVector::construct(
        result.clone(),
        (((allocator).clone()).bind_lvalue_const(),)
    ));
    {
        vector_reserve_range_31(
            LvalueRef::bind(result.as_pointer()),
            LvalueRef::bind((first).clone()),
            LvalueRef::bind((last).clone()),
            ForwardIteratorTag,
        )
    };
    'loop_: while NotEqualComparable::is_not_equal(
        ((first).clone()).bind_lvalue_const(),
        ((last).clone()).bind_lvalue_const(),
    ) {
        'for_body: {
            CxxVector::emplace_back(
                (result.as_pointer()).bind_lvalue(),
                (<LvalueRef<Wrap>>::bind(
                    (Indirection::indirection(((first).clone()).bind_lvalue_const())).as_pointer(),
                ),),
            );
        }
        PrefixIncrement::prefix_increment(((first).clone()).bind_lvalue()).as_pointer();
    }
    CxxVector::construct(__return.clone(), ((result.as_pointer()).bind_rvalue(),));
    return;
}
impl AssignableFrom<LvalueRef<Const<Self>>> for Value_ {
    fn assign_from(lhs: LvalueRef<Self>, rhs: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        let lhs = lhs.as_pointer();
        let rhs = rhs.const_cast();
        LvalueRef::bind((assign!(lhs = rhs)).as_pointer())
    }
}
impl AssignableFrom<LvalueRef<Self>> for Value_ {
    fn assign_from(lhs: LvalueRef<Self>, rhs: LvalueRef<Self>) -> LvalueRef<Self> {
        let lhs = lhs.as_pointer();
        let rhs = rhs.as_pointer();
        LvalueRef::bind((assign!(lhs = rhs)).as_pointer())
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)> for Value_ {
    fn construct(__return: Ptr<Self>, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.const_cast();
        Value_::constructor_2(__return.clone(), LvalueRef::bind((args).clone()));
    }
}
impl Constructor<(RvalueRef<Self>,)> for Value_ {
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        Value_::constructor_3(__return.clone(), RvalueRef::bind((args).clone()));
    }
}
impl Constructor<(LvalueRef<Const<f64>>,)> for Value_ {
    fn construct(__return: Ptr<Self>, __args: (LvalueRef<Const<f64>>,)) {
        let (args,) = __args;
        let args = args.const_cast();
        Value_::constructor_1(__return.clone(), args.read());
    }
}
impl Constructor<(LvalueRef<Self>,)> for Value_ {
    fn construct(__return: Ptr<Self>, __args: (LvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        Value_::constructor_2(__return.clone(), LvalueRef::bind((args).clone()));
    }
}
impl Constructor<(LvalueRef<Wrap>,)> for Value_ {
    fn construct(__return: Ptr<Self>, __args: (LvalueRef<Wrap>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        {
            Wrap::to_Value_(LvalueRef::bind((args).clone()), __return.clone())
        };
    }
}
impl Swappable for std_move_iterator___gnu_cxx___normal_iterator_Value_ptr__std_vector_Value__std_allocator_Value____ { fn swap ( t: LvalueRef<Self >, u: LvalueRef<Self >, ) { let t = t.as_pointer(); let u = u.as_pointer(); swap(((t ).clone()).bind_lvalue(), ((u ).clone()).bind_lvalue()) ;
} }
impl Indirection<LvalueRef<Const<Self >>> for std_move_iterator___gnu_cxx___normal_iterator_Value_ptr__std_vector_Value__std_allocator_Value____ { type IndirectionResult = RvalueRef<Value_ >; fn indirection ( a: LvalueRef<Const<Self >>, ) -> RvalueRef<Value_ > { let a = a.const_cast(); RvalueRef ::bind ( (  { Self :: operator_deref ( LvalueRef::bind((a ).clone()) , ) }   ).as_pointer() ) } }
impl PrefixIncrement<LvalueRef<Self >> for std_move_iterator___gnu_cxx___normal_iterator_Value_ptr__std_vector_Value__std_allocator_Value____ { type PrefixIncrementResult = LvalueRef<Self >; fn prefix_increment ( a: LvalueRef<Self >, ) -> LvalueRef<Self > { let a = a.as_pointer(); LvalueRef ::bind ( (  { Self :: operator_inc_9 ( LvalueRef::bind((a ).clone()) , ) }   ).as_pointer() ) } }
impl PostfixIncrement<LvalueRef<Self >> for std_move_iterator___gnu_cxx___normal_iterator_Value_ptr__std_vector_Value__std_allocator_Value____ { type PostfixIncrementResult = Self ; fn postfix_increment ( __return: Ptr< Self > , a: LvalueRef<Self >, ) { let a = a.as_pointer(); __return .write (   { Self :: operator_post_inc_10 ( LvalueRef::bind((a ).clone()) , 0 , ) }   ) ;
} }
impl Constructor<(LvalueRef<Const<Self>>,)> for Wrap {
    fn construct(__return: Ptr<Self>, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.const_cast();
        __return.write(args.read());
    }
}
impl Swappable for std___cpp2rust_list_iterator_Value__false_ {
    fn swap(t: LvalueRef<Self>, u: LvalueRef<Self>) {
        let t = t.as_pointer();
        let u = u.as_pointer();
        swap(((t).clone()).bind_lvalue(), ((u).clone()).bind_lvalue());
    }
}
impl Indirection<LvalueRef<Const<Self>>> for std___cpp2rust_list_iterator_Value__false_ {
    type IndirectionResult = LvalueRef<Value_>;
    fn indirection(a: LvalueRef<Const<Self>>) -> LvalueRef<Value_> {
        let a = a.const_cast();
        LvalueRef::bind(({ Self::operator_deref(LvalueRef::bind((a).clone())) }).as_pointer())
    }
}
impl PrefixIncrement<LvalueRef<Self>> for std___cpp2rust_list_iterator_Value__false_ {
    type PrefixIncrementResult = LvalueRef<Self>;
    fn prefix_increment(a: LvalueRef<Self>) -> LvalueRef<Self> {
        let a = a.as_pointer();
        LvalueRef::bind(({ Self::operator_inc_6(LvalueRef::bind((a).clone())) }).as_pointer())
    }
}
impl PostfixIncrement<LvalueRef<Self>> for std___cpp2rust_list_iterator_Value__false_ {
    type PostfixIncrementResult = Self;
    fn postfix_increment(__return: Ptr<Self>, a: LvalueRef<Self>) {
        let a = a.as_pointer();
        __return.write({ Self::operator_post_inc_7(LvalueRef::bind((a).clone()), 0) });
    }
}
impl Constructor<(LvalueRef<Const<Self >>,)> for std_move_iterator___gnu_cxx___normal_iterator_Value_ptr__std_vector_Value__std_allocator_Value____ { fn construct ( __return: Ptr< Self > , __args: (LvalueRef<Const<Self >>,) ) { let (args,) = __args; let args = args.const_cast(); __return .write ( args.read() ) ;
} }
impl Cpp17EqualityComparable<Self , LvalueRef<Const<Self >>, LvalueRef<Const<Self >>> for std_move_iterator___gnu_cxx___normal_iterator_Value_ptr__std_vector_Value__std_allocator_Value____ { type EqualResult = bool ; fn equal ( __return: Ptr< bool > , a: LvalueRef<Const<Self >>, b: LvalueRef<Const<Self >>, ) { let a = a.const_cast(); let b = b.const_cast(); __return .write (   { operator_eq_0 ( LvalueRef ::bind ( (a ).clone() ) , LvalueRef ::bind ( (b ).clone() ) , ) }   ) ;
} }
impl NotEqualComparable<Self , LvalueRef<Const<Self >>, LvalueRef<Const<Self >>> for std_move_iterator___gnu_cxx___normal_iterator_Value_ptr__std_vector_Value__std_allocator_Value____ { type NotEqualResult = bool ; fn not_equal ( __return: Ptr< bool > , a: LvalueRef<Const<Self >>, b: LvalueRef<Const<Self >>, ) { let a = a.const_cast(); let b = b.const_cast(); __return .write (   { operator_ne_1 ( LvalueRef ::bind ( (a ).clone() ) , LvalueRef ::bind ( (b ).clone() ) , ) }   ) ;
} }
impl Constructor<(RvalueRef<Self>,)> for Wrap {
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        __return.write(args.read());
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)> for std___cpp2rust_list_iterator_Value__false_ {
    fn construct(__return: Ptr<Self>, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.const_cast();
        __return.write(args.read());
    }
}
impl Cpp17EqualityComparable<Self, LvalueRef<Const<Self>>, LvalueRef<Const<Self>>>
    for std___cpp2rust_list_iterator_Value__false_
{
    type EqualResult = bool;
    fn equal(__return: Ptr<bool>, a: LvalueRef<Const<Self>>, b: LvalueRef<Const<Self>>) {
        let a = a.const_cast();
        let b = b.const_cast();
        __return
            .write({ operator_eq_7(LvalueRef::bind((a).clone()), LvalueRef::bind((b).clone())) });
    }
}
impl NotEqualComparable<Self, LvalueRef<Const<Self>>, LvalueRef<Const<Self>>>
    for std___cpp2rust_list_iterator_Value__false_
{
    type NotEqualResult = bool;
    fn not_equal(__return: Ptr<bool>, a: LvalueRef<Const<Self>>, b: LvalueRef<Const<Self>>) {
        let a = a.const_cast();
        let b = b.const_cast();
        __return
            .write({ operator_ne_8(LvalueRef::bind((a).clone()), LvalueRef::bind((b).clone())) });
    }
}
impl Constructor<(RvalueRef<Self >,)> for std_move_iterator___gnu_cxx___normal_iterator_Value_ptr__std_vector_Value__std_allocator_Value____ { fn construct ( __return: Ptr< Self > , __args: (RvalueRef<Self >,) ) { let (args,) = __args; let args = args.as_pointer(); __return .write ( args.read() ) ;
} }
impl Constructor<(RvalueRef<Self>,)> for std___cpp2rust_list_iterator_Value__false_ {
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        __return.write(args.read());
    }
}
pub struct OrphanRuleMarker;
impl Cpp17EmplaceConstructible<CxxAllocator<Self>, (LvalueRef<Wrap>,), OrphanRuleMarker>
    for Value_
{
    fn emplace_construct(
        a: LvalueRef<CxxAllocator<Self>>,
        p: Ptr<Self>,
        __args: (LvalueRef<Wrap>,),
    ) {
        let (args,) = __args;
        let a = a.as_pointer();
        let args = args.as_pointer();
        &({
            let __p = ((p).to_any()).reinterpret_cast::<Self>();
            {
                Wrap::to_Value_(LvalueRef::bind((args).clone()), __p.clone())
            };
            __p
        });
    }
}
impl Constructor<(LvalueRef<f64>,)> for Value_ {
    fn construct(__return: Ptr<Self>, __args: (LvalueRef<f64>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        Value_::constructor_1(__return.clone(), args.read());
    }
}
impl CopyAssignable for std_list_Value__std_allocator_Value__ {
    fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        unreachable!("std_list_Value__std_allocator_Value__::copy_assign is never defined")
    }
}
impl MoveAssignable for std_list_Value__std_allocator_Value__ {
    fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!("std_list_Value__std_allocator_Value__::move_assign is never defined")
    }
}
pub fn __cpp2rust_init_globals() {}
