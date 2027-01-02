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
#[is_three_way_comparable]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std_reverse_iterator___gnu_cxx___normal_iterator_const_int_ptr__std_vector_int__std_allocator_int____
{
    #[offset(0)]
    #[byte_size(8)]
    base_: RandomAccessIterator<i32>,
}
impl std_reverse_iterator___gnu_cxx___normal_iterator_const_int_ptr__std_vector_int__std_allocator_int____ { pub  fn constructor_2(this: Ptr<Self>, base: ParameterObject<RandomAccessIterator<i32> >, ) { let base = base.as_pointer(); Constructor::construct( field_ptr!(this, base_) , (((base ).clone()).bind_lvalue_const(),)) ;
} pub fn base ( this: LvalueRef<Const<Self>> , __return: Ptr< RandomAccessIterator<i32> > , ) { let this = this.const_cast(); Constructor::construct( __return.clone() , ((field_ptr!(this , base_) ).bind_lvalue_const(),)) ;
return ;
;
} }
impl IteratorTraits for std_reverse_iterator___gnu_cxx___normal_iterator_const_int_ptr__std_vector_int__std_allocator_int____ { type DifferenceType = i64 ; type ValueType = i32 ; type Pointer = Ptr< i32 > ; type Reference = LvalueRef<Const<i32 >>; type IteratorCategory = RandomAccessIteratorTag ; }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std_reverse_iterator___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____
{
    #[offset(0)]
    #[byte_size(8)]
    base_: RandomAccessIterator<i32>,
}
impl
    std_reverse_iterator___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____
{
    pub fn constructor_2(this: Ptr<Self>, base: ParameterObject<RandomAccessIterator<i32>>) {
        let base = base.as_pointer();
        Constructor::construct(
            field_ptr!(this, base_),
            (((base).clone()).bind_lvalue_const(),),
        );
    }
    pub fn base(this: LvalueRef<Const<Self>>, __return: Ptr<RandomAccessIterator<i32>>) {
        let this = this.const_cast();
        Constructor::construct(
            __return.clone(),
            ((field_ptr!(this, base_)).bind_lvalue_const(),),
        );
        return;
    }
}
impl IteratorTraits for std_reverse_iterator___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____ { type DifferenceType = i64 ; type ValueType = i32 ; type Pointer = Ptr< i32 > ; type Reference = LvalueRef<i32 >; type IteratorCategory = RandomAccessIteratorTag ; }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std_reverse_iterator_int_ptr_ {
    #[offset(0)]
    #[byte_size(8)]
    base_: Ptr<i32>,
}
impl std_reverse_iterator_int_ptr_ {
    pub fn constructor_2(this: Ptr<Self>, mut base: Ptr<i32>) {
        field!(this, base_).write((base).clone());
    }
    pub fn base(this: LvalueRef<Const<Self>>) -> Ptr<i32> {
        let this = this.const_cast();
        return field!(this, base_).cloned();
    }
}
impl IteratorTraits for std_reverse_iterator_int_ptr_ {
    type DifferenceType = isize;
    type ValueType = i32;
    type Pointer = Ptr<i32>;
    type Reference = LvalueRef<i32>;
    type IteratorCategory = RandomAccessIteratorTag;
}
pub fn operator_eq_1(
    a: LvalueRef<Const<std_reverse_iterator___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____ >>,
    b: LvalueRef<Const<std_reverse_iterator___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____ >>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return {
        temporary!(__tmp_0: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_1: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        Cpp17EqualityComparable::is_equal((temporary!(__tmp_0,   { std_reverse_iterator___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____::base ( LvalueRef::bind((a ).clone()) , __tmp_0.as_pointer() , ) }   )).bind_lvalue_const(), (temporary!(__tmp_1,   { std_reverse_iterator___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____::base ( LvalueRef::bind((b ).clone()) , __tmp_1.as_pointer() , ) }   )).bind_lvalue_const())
    };
}
pub fn operator_cmp_2(
    a: LvalueRef<Const<std_reverse_iterator___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____ >>,
    b: LvalueRef<Const<std_reverse_iterator___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____ >>,
) -> libcc2rs::StrongOrdering {
    let a = a.const_cast();
    let b = b.const_cast();
    return {
        temporary!(__tmp_2: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_3: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(__tmp_2, {
                std_reverse_iterator___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____::base ( LvalueRef::bind((b ).clone()) , __tmp_2.as_pointer() , )
            });
            temporary!(__tmp_3, {
                std_reverse_iterator___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____::base ( LvalueRef::bind((a ).clone()) , __tmp_3.as_pointer() , )
            });
            __normal_iterator_operator_Spaceship_3(
                LvalueRef::bind(__tmp_2.as_pointer()),
                LvalueRef::bind(__tmp_3.as_pointer()),
            )
        }
    };
}
pub fn operator_cmp_4(
    a: LvalueRef<Const<std_reverse_iterator___gnu_cxx___normal_iterator_const_int_ptr__std_vector_int__std_allocator_int____ >>,
    b: LvalueRef<Const<std_reverse_iterator___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____ >>,
) -> libcc2rs::StrongOrdering {
    let a = a.const_cast();
    let b = b.const_cast();
    return {
        temporary!(__tmp_4: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_5: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(__tmp_4, {
                std_reverse_iterator___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____::base ( LvalueRef::bind((b ).clone()) , __tmp_4.as_pointer() , )
            });
            temporary!(__tmp_5, {
                std_reverse_iterator___gnu_cxx___normal_iterator_const_int_ptr__std_vector_int__std_allocator_int____::base ( LvalueRef::bind((a ).clone()) , __tmp_5.as_pointer() , )
            });
            __normal_iterator_operator_Spaceship_5(
                LvalueRef::bind(__tmp_4.as_pointer()),
                LvalueRef::bind(__tmp_5.as_pointer()),
            )
        }
    };
}
pub fn operator_cmp_6(
    a: LvalueRef<Const<std_reverse_iterator_int_ptr_>>,
    b: LvalueRef<Const<std_reverse_iterator_int_ptr_>>,
) -> libcc2rs::StrongOrdering {
    let a = a.const_cast();
    let b = b.const_cast();
    return libcc2rs::StrongOrdering::from(std::cmp::Ord::cmp(
        &({ std_reverse_iterator_int_ptr_::base(LvalueRef::bind((b).clone())) }),
        &({ std_reverse_iterator_int_ptr_::base(LvalueRef::bind((a).clone())) }),
    ));
}
pub fn Root_7(mut x: f64) -> f64 {
    return (x).sqrt();
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    printf!(b"%g\n", { Root_7(4_f64,) });
    object!(v, CxxVector<i32>, |v| CxxVector::construct(
        v.clone(),
        (((Rc::new(RefCell::new(CxxInitializerList::new(
            (Rc::new(RefCell::new(Box::<[_]>::from([1, 2, 3,])))).decay(),
            3
        ))))
        .as_pointer())
        .bind_parameter_object(),)
    ));
    let a: Value<RandomAccessIterator<i32>> = Rc::new(RefCell::new((*v.borrow()).begin()));
    let b: Value<RandomAccessIterator<i32>> = Rc::new(RefCell::new((*v.borrow()).end()));
    printf!(
        b"%d\n",
        (libcc2rs::is_lt({
            __normal_iterator_operator_Spaceship_3(
                LvalueRef::bind(a.as_pointer()),
                LvalueRef::bind(b.as_pointer()),
            )
        })) as i32
    );
    {
        temporary!(__tmp_6: Value<std_reverse_iterator___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_7: Value<std_reverse_iterator___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        printf!(
            b"%d\n",
            (libcc2rs::is_lt({
                temporary!(
                    __tmp_6 = Rc::new(RefCell::new({
                        vector_rbegin_8(LvalueRef::bind(v.as_pointer()))
                    }))
                );
                temporary!(
                    __tmp_7 = Rc::new(RefCell::new({
                        vector_rend_9(LvalueRef::bind(v.as_pointer()))
                    }))
                );
                operator_cmp_2(
                    LvalueRef::bind(__tmp_6.as_pointer()),
                    LvalueRef::bind(__tmp_7.as_pointer()),
                )
            })) as i32
        )
    };
    object!(c, RandomAccessIterator<i32>, |c| Constructor::construct(
        c.clone(),
        ((a.as_pointer()).bind_lvalue_const(),)
    ));
    printf!(
        b"%d\n",
        (libcc2rs::is_lt({
            __normal_iterator_operator_Spaceship_10(
                LvalueRef::bind(c.as_pointer()),
                LvalueRef::bind(b.as_pointer()),
            )
        })) as i32
    );
    {
        temporary!(__tmp_8: Value<std_reverse_iterator___gnu_cxx___normal_iterator_const_int_ptr__std_vector_int__std_allocator_int____ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_9: Value<std_reverse_iterator___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        printf!(
            b"%d\n",
            (libcc2rs::is_lt({
                temporary!(
                    __tmp_8 = Rc::new(RefCell::new({
                        vector_crbegin_11(LvalueRef::bind(v.as_pointer()))
                    }))
                );
                temporary!(
                    __tmp_9 = Rc::new(RefCell::new({
                        vector_rend_9(LvalueRef::bind(v.as_pointer()))
                    }))
                );
                operator_cmp_4(
                    LvalueRef::bind(__tmp_8.as_pointer()),
                    LvalueRef::bind(__tmp_9.as_pointer()),
                )
            })) as i32
        )
    };
    let s: Value<Vec<i8>> = Rc::new(RefCell::new({
        let mut __bytes = (Ptr::<i8>::from_string_literal(b"ab")).to_c_bytes();
        __bytes.push(0);
        __bytes
    }));
    let _dtor_s = DestroyGuard::new(&s);
    {
        temporary!(__tmp_10: Value<RandomAccessIterator<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_11: Value<RandomAccessIterator<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        printf!(
            b"%d\n",
            (libcc2rs::is_lt({
                temporary!(__tmp_10 = Rc::new(RefCell::new(RandomAccessIterator::Vec(s.decay()))));
                temporary!(
                    __tmp_11 = Rc::new(RefCell::new(RandomAccessIterator::Vec(
                        (s.decay()).to_last()
                    )))
                );
                __normal_iterator_operator_Spaceship_12(
                    LvalueRef::bind(__tmp_10.as_pointer()),
                    LvalueRef::bind(__tmp_11.as_pointer()),
                )
            })) as i32
        )
    };
    {
        temporary!(__tmp_12: Value<std_reverse_iterator___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_13: Value<std_reverse_iterator___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_14: Value<std_reverse_iterator___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        printf!(
            b"%d\n",
            ({
                temporary!(
                    __tmp_12 = Rc::new(RefCell::new({
                        vector_rend_9(LvalueRef::bind(v.as_pointer()))
                    }))
                );
                operator_eq_1(
                    LvalueRef::bind(
                        (libcc2rs::max(
                            (temporary!(
                                __tmp_13 = Rc::new(RefCell::new({
                                    vector_rbegin_8(LvalueRef::bind(v.as_pointer()))
                                }))
                            ))
                            .bind_lvalue_const(),
                            (temporary!(
                                __tmp_14 = Rc::new(RefCell::new({
                                    vector_rend_9(LvalueRef::bind(v.as_pointer()))
                                }))
                            ))
                            .bind_lvalue_const(),
                        ))
                        .const_cast(),
                    ),
                    LvalueRef::bind(__tmp_12.as_pointer()),
                )
            }) as i32
        )
    };
    let mut p: Ptr<i32> = { (*v.borrow()).data() };
    {
        temporary!(__tmp_15: Value<std_reverse_iterator_int_ptr_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_16: Value<std_reverse_iterator_int_ptr_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        printf!(
            b"%d\n",
            (libcc2rs::is_lt({
                temporary!(
                    __tmp_15,
                    std_reverse_iterator_int_ptr_::constructor_2(
                        __tmp_15.as_pointer(),
                        p.offset((3) as isize)
                    )
                );
                temporary!(
                    __tmp_16,
                    std_reverse_iterator_int_ptr_::constructor_2(
                        __tmp_16.as_pointer(),
                        (p).clone()
                    )
                );
                operator_cmp_6(
                    LvalueRef::bind(__tmp_15.as_pointer()),
                    LvalueRef::bind(__tmp_16.as_pointer()),
                )
            })) as i32
        )
    };
    0
}
pub fn __normal_iterator_operator_Spaceship_3(
    a: LvalueRef<Const<RandomAccessIterator<i32>>>,
    b: LvalueRef<Const<RandomAccessIterator<i32>>>,
) -> libcc2rs::StrongOrdering {
    let a = a.const_cast();
    let b = b.const_cast();
    return libcc2rs::StrongOrdering::from(std::cmp::Ord::cmp(
        &({
            let __r: Value<isize> = Rc::new(RefCell::new(0));
            Subtraction::subtraction(
                __r.as_pointer(),
                ((a).clone()).bind_lvalue_const(),
                ((b).clone()).bind_lvalue_const(),
            );
            __r.as_pointer().read()
        }),
        &(0_isize),
    ));
}
pub fn __normal_iterator_operator_Spaceship_12(
    a: LvalueRef<Const<RandomAccessIterator<i8>>>,
    b: LvalueRef<Const<RandomAccessIterator<i8>>>,
) -> libcc2rs::StrongOrdering {
    let a = a.const_cast();
    let b = b.const_cast();
    return libcc2rs::StrongOrdering::from(std::cmp::Ord::cmp(
        &({
            let __r: Value<isize> = Rc::new(RefCell::new(0));
            Subtraction::subtraction(
                __r.as_pointer(),
                ((a).clone()).bind_lvalue_const(),
                ((b).clone()).bind_lvalue_const(),
            );
            __r.as_pointer().read()
        }),
        &(0_isize),
    ));
}
pub fn __normal_iterator_operator_Spaceship_5(
    a: LvalueRef<Const<RandomAccessIterator<i32>>>,
    b: LvalueRef<Const<RandomAccessIterator<i32>>>,
) -> libcc2rs::StrongOrdering {
    let a = a.const_cast();
    let b = b.const_cast();
    return libcc2rs::StrongOrdering::from(std::cmp::Ord::cmp(
        &(({
            __normal_iterator_operator_Minus_13(
                LvalueRef::bind((a).clone()),
                LvalueRef::bind((b).clone()),
            )
        }) as i64),
        &(0_i64),
    ));
}
pub fn __normal_iterator_operator_Spaceship_10(
    a: LvalueRef<Const<RandomAccessIterator<i32>>>,
    b: LvalueRef<Const<RandomAccessIterator<i32>>>,
) -> libcc2rs::StrongOrdering {
    let a = a.const_cast();
    let b = b.const_cast();
    return libcc2rs::StrongOrdering::from(std::cmp::Ord::cmp(
        &(({
            __normal_iterator_operator_Minus_14(
                LvalueRef::bind((a).clone()),
                LvalueRef::bind((b).clone()),
            )
        }) as i64),
        &(0_i64),
    ));
}
pub fn __normal_iterator_operator_Minus_13(
    a: LvalueRef<Const<RandomAccessIterator<i32>>>,
    b: LvalueRef<Const<RandomAccessIterator<i32>>>,
) -> isize {
    let a = a.const_cast();
    let b = b.const_cast();
    return {
        temporary!(__tmp_18: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_19: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(
                __tmp_19,
                Constructor::construct(__tmp_19.as_pointer(), (((b).clone()).bind_lvalue_const(),))
            );
            match (temporary!(
                __tmp_18,
                Constructor::construct(__tmp_18.as_pointer(), (((a).clone()).bind_lvalue_const(),))
            ),)
            {
                (__tmp_17,) => {
                    let __r: Value<isize> = Rc::new(RefCell::new(0));
                    Subtraction::subtraction(
                        __r.as_pointer(),
                        ((__tmp_17).clone()).bind_lvalue_const(),
                        (__tmp_19.as_pointer()).bind_lvalue_const(),
                    );
                    __r.as_pointer().read()
                }
            }
        }
    };
}
pub fn __normal_iterator_operator_Minus_14(
    a: LvalueRef<Const<RandomAccessIterator<i32>>>,
    b: LvalueRef<Const<RandomAccessIterator<i32>>>,
) -> isize {
    let a = a.const_cast();
    let b = b.const_cast();
    return {
        temporary!(__tmp_21: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_22: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(
                __tmp_22,
                Constructor::construct(__tmp_22.as_pointer(), (((a).clone()).bind_lvalue_const(),))
            );
            match (temporary!(
                __tmp_21,
                Constructor::construct(__tmp_21.as_pointer(), (((b).clone()).bind_lvalue_const(),))
            ),)
            {
                (__tmp_20,) => {
                    let __r: Value<isize> = Rc::new(RefCell::new(0));
                    Subtraction::subtraction(
                        __r.as_pointer(),
                        (__tmp_22.as_pointer()).bind_lvalue_const(),
                        ((__tmp_20).clone()).bind_lvalue_const(),
                    );
                    __r.as_pointer().read()
                }
            }
        }
    };
}
pub fn vector_rbegin_8(
    self_: LvalueRef<CxxVector<i32>>,
) -> std_reverse_iterator___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____
{
    let self_ = self_.as_pointer();
    {
        temporary!(__tmp_23: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        return {
            let __v: Value<std_reverse_iterator___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____ > = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std_reverse_iterator___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____::constructor_2(__v.as_pointer(), ParameterObject::bind(temporary!(__tmp_23 = Rc::new(RefCell::new(( *self_.upgrade().deref()  ).end() )))) ) ;
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        };
    };
}pub fn vector_crbegin_11 ( self_: LvalueRef<Const<CxxVector<i32> >>, ) -> std_reverse_iterator___gnu_cxx___normal_iterator_const_int_ptr__std_vector_int__std_allocator_int____{
    let self_ = self_.const_cast();
    {
        temporary!(__tmp_24: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        return {
            let __v: Value<std_reverse_iterator___gnu_cxx___normal_iterator_const_int_ptr__std_vector_int__std_allocator_int____ > = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std_reverse_iterator___gnu_cxx___normal_iterator_const_int_ptr__std_vector_int__std_allocator_int____::constructor_2(__v.as_pointer(), ParameterObject::bind(temporary!(__tmp_24 = Rc::new(RefCell::new(( *self_.upgrade().deref()  ).end() )))) ) ;
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        };
    };
}
pub fn vector_rend_9(
    self_: LvalueRef<CxxVector<i32>>,
) -> std_reverse_iterator___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____
{
    let self_ = self_.as_pointer();
    {
        temporary!(__tmp_25: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        return {
            let __v: Value<std_reverse_iterator___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____ > = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std_reverse_iterator___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____::constructor_2(__v.as_pointer(), ParameterObject::bind(temporary!(__tmp_25 = Rc::new(RefCell::new(( *self_.upgrade().deref()  ).begin() )))) ) ;
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        };
    };
}
impl LessThanComparable<Self , LvalueRef<Const<Self >>, LvalueRef<Const<Self >>> for std_reverse_iterator___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____ { type Result = bool ; fn less ( __return: Ptr< bool > , a: LvalueRef<Const<Self >>, b: LvalueRef<Const<Self >>, ) { let a = a.const_cast(); let b = b.const_cast(); __return .write ( libcc2rs::is_lt(   { operator_cmp_2 ( LvalueRef ::bind ( (a ).clone() ) , LvalueRef ::bind ( (b ).clone() ) , ) }    ) ) ;
} }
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
pub fn __cpp2rust_init_globals() {
    let _ = in_place_index_0.with(|_| ());
}
