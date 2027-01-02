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
pub struct std_reverse_iterator___gnu_cxx___normal_iterator_Num_ptr__std_vector_Num__std_allocator_Num____
{
    #[offset(0)]
    #[byte_size(8)]
    base_: RandomAccessIterator<Num>,
}
impl
    std_reverse_iterator___gnu_cxx___normal_iterator_Num_ptr__std_vector_Num__std_allocator_Num____
{
    pub fn constructor_2(this: Ptr<Self>, base: ParameterObject<RandomAccessIterator<Num>>) {
        let base = base.as_pointer();
        Constructor::construct(
            field_ptr!(this, base_),
            (((base).clone()).bind_lvalue_const(),),
        );
    }
    pub fn base(this: LvalueRef<Const<Self>>, __return: Ptr<RandomAccessIterator<Num>>) {
        let this = this.const_cast();
        Constructor::construct(
            __return.clone(),
            ((field_ptr!(this, base_)).bind_lvalue_const(),),
        );
        return;
    }
    pub fn operator_deref(this: LvalueRef<Const<Self>>) -> LvalueRef<Num> {
        let this = this.const_cast();
        object!(position, RandomAccessIterator<Num>, |position| {
            Constructor::construct(
                position.clone(),
                ((field_ptr!(this, base_)).bind_lvalue_const(),),
            )
        });
        PrefixDecrement::prefix_decrement((position.as_pointer()).bind_lvalue()).as_pointer();
        return LvalueRef::bind(
            (Indirection::indirection((position.as_pointer()).bind_lvalue_const())).as_pointer(),
        );
    }
    pub fn operator_index(this: LvalueRef<Const<Self>>, mut n: i64) -> LvalueRef<Num> {
        let this = this.const_cast();
        return LvalueRef::bind({
            temporary!(__tmp_0: Value<std_reverse_iterator___gnu_cxx___normal_iterator_Num_ptr__std_vector_Num__std_allocator_Num____ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            (  { std_reverse_iterator___gnu_cxx___normal_iterator_Num_ptr__std_vector_Num__std_allocator_Num____ :: operator_deref ( LvalueRef::bind(temporary!(__tmp_0 = Rc::new(RefCell::new(    { std_reverse_iterator___gnu_cxx___normal_iterator_Num_ptr__std_vector_Num__std_allocator_Num____ :: operator_add ( LvalueRef::bind((this ).clone()) , n , ) }     )))) , ) }   ).as_pointer()
        });
    }    pub fn operator_inc_8 ( this: LvalueRef<Self> , ) -> LvalueRef<std_reverse_iterator___gnu_cxx___normal_iterator_Num_ptr__std_vector_Num__std_allocator_Num____ >{
        let this = this.as_pointer();
        PrefixDecrement::prefix_decrement((field_ptr!(this, base_)).bind_lvalue()).as_pointer();
        return LvalueRef::bind((this).clone());
    }    pub fn operator_post_inc_9 ( this: LvalueRef<Self> , mut _a0 : i32 , ) -> std_reverse_iterator___gnu_cxx___normal_iterator_Num_ptr__std_vector_Num__std_allocator_Num____{
        let this = this.as_pointer();
        let mut old : std_reverse_iterator___gnu_cxx___normal_iterator_Num_ptr__std_vector_Num__std_allocator_Num____ = (  * this .upgrade().deref()   ).clone() ;
        PrefixDecrement::prefix_decrement((field_ptr!(this, base_)).bind_lvalue()).as_pointer();
        return old;
    }    pub fn operator_dec_10 ( this: LvalueRef<Self> , ) -> LvalueRef<std_reverse_iterator___gnu_cxx___normal_iterator_Num_ptr__std_vector_Num__std_allocator_Num____ >{
        let this = this.as_pointer();
        PrefixIncrement::prefix_increment((field_ptr!(this, base_)).bind_lvalue()).as_pointer();
        return LvalueRef::bind((this).clone());
    }    pub fn operator_add ( this: LvalueRef<Const<Self>> , mut n : i64 , ) -> std_reverse_iterator___gnu_cxx___normal_iterator_Num_ptr__std_vector_Num__std_allocator_Num____{
        let this = this.const_cast();
        {
            temporary!(__tmp_1: Value<RandomAccessIterator<Num> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            return {
                let __v: Value<std_reverse_iterator___gnu_cxx___normal_iterator_Num_ptr__std_vector_Num__std_allocator_Num____ > = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                std_reverse_iterator___gnu_cxx___normal_iterator_Num_ptr__std_vector_Num__std_allocator_Num____::constructor_2(__v.as_pointer(), ParameterObject::bind(temporary!(__tmp_1, {let __n: Value<isize> = Rc::new(RefCell::new(   n as isize    )); Subtraction::subtraction( __tmp_1.as_pointer() , (field_ptr!(this , base_) ).bind_lvalue_const(), __n.as_pointer().bind_lvalue_const())} )) ) ;
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            };
        };
    }
}
impl IteratorTraits for std_reverse_iterator___gnu_cxx___normal_iterator_Num_ptr__std_vector_Num__std_allocator_Num____ { type DifferenceType = i64 ; type ValueType = Num ; type Pointer = Ptr< Num > ; type Reference = LvalueRef<Num >; type IteratorCategory = RandomAccessIteratorTag ; }
pub fn operator_eq_1(
    a: LvalueRef<Const<std_reverse_iterator___gnu_cxx___normal_iterator_Num_ptr__std_vector_Num__std_allocator_Num____ >>,
    b: LvalueRef<Const<std_reverse_iterator___gnu_cxx___normal_iterator_Num_ptr__std_vector_Num__std_allocator_Num____ >>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return {
        temporary!(__tmp_2: Value<RandomAccessIterator<Num> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_3: Value<RandomAccessIterator<Num> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        Cpp17EqualityComparable::is_equal((temporary!(__tmp_2,   { std_reverse_iterator___gnu_cxx___normal_iterator_Num_ptr__std_vector_Num__std_allocator_Num____::base ( LvalueRef::bind((a ).clone()) , __tmp_2.as_pointer() , ) }   )).bind_lvalue_const(), (temporary!(__tmp_3,   { std_reverse_iterator___gnu_cxx___normal_iterator_Num_ptr__std_vector_Num__std_allocator_Num____::base ( LvalueRef::bind((b ).clone()) , __tmp_3.as_pointer() , ) }   )).bind_lvalue_const())
    };
}
pub fn operator_cmp_2(
    a: LvalueRef<Const<std_reverse_iterator___gnu_cxx___normal_iterator_Num_ptr__std_vector_Num__std_allocator_Num____ >>,
    b: LvalueRef<Const<std_reverse_iterator___gnu_cxx___normal_iterator_Num_ptr__std_vector_Num__std_allocator_Num____ >>,
) -> libcc2rs::StrongOrdering {
    let a = a.const_cast();
    let b = b.const_cast();
    return {
        temporary!(__tmp_4: Value<RandomAccessIterator<Num> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_5: Value<RandomAccessIterator<Num> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(__tmp_4, {
                std_reverse_iterator___gnu_cxx___normal_iterator_Num_ptr__std_vector_Num__std_allocator_Num____::base ( LvalueRef::bind((b ).clone()) , __tmp_4.as_pointer() , )
            });
            temporary!(__tmp_5, {
                std_reverse_iterator___gnu_cxx___normal_iterator_Num_ptr__std_vector_Num__std_allocator_Num____::base ( LvalueRef::bind((a ).clone()) , __tmp_5.as_pointer() , )
            });
            __normal_iterator_operator_Spaceship_3(
                LvalueRef::bind(__tmp_4.as_pointer()),
                LvalueRef::bind(__tmp_5.as_pointer()),
            )
        }
    };
}
pub fn operator_sub_4(
    a: LvalueRef<Const<std_reverse_iterator___gnu_cxx___normal_iterator_Num_ptr__std_vector_Num__std_allocator_Num____ >>,
    b: LvalueRef<Const<std_reverse_iterator___gnu_cxx___normal_iterator_Num_ptr__std_vector_Num__std_allocator_Num____ >>,
) -> i64 {
    let a = a.const_cast();
    let b = b.const_cast();
    return ({
        temporary!(__tmp_7: Value<RandomAccessIterator<Num> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_9: Value<RandomAccessIterator<Num> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        match (
            temporary!(__tmp_7, {
                std_reverse_iterator___gnu_cxx___normal_iterator_Num_ptr__std_vector_Num__std_allocator_Num____::base ( LvalueRef::bind((b ).clone()) , __tmp_7.as_pointer() , )
            }),
            temporary!(__tmp_9, {
                std_reverse_iterator___gnu_cxx___normal_iterator_Num_ptr__std_vector_Num__std_allocator_Num____::base ( LvalueRef::bind((a ).clone()) , __tmp_9.as_pointer() , )
            }),
        ) {
            (__tmp_6, __tmp_8) => {
                let __r: Value<isize> = Rc::new(RefCell::new(0));
                Subtraction::subtraction(
                    __r.as_pointer(),
                    ((__tmp_6).clone()).bind_lvalue_const(),
                    ((__tmp_8).clone()).bind_lvalue_const(),
                );
                __r.as_pointer().read()
            }
        }
    }) as i64;
}
pub fn Root_5(mut x: f64) -> f64 {
    return (x).sqrt();
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(4)]
pub struct Num {
    #[offset(0)]
    pub v: f32,
}
impl Num {
    pub fn constructor_1(this: Ptr<Self>, mut f: f32) {
        field!(this, v).write(f);
    }
    pub fn operator_lt(this: LvalueRef<Const<Self>>, o: LvalueRef<Const<Num>>) -> bool {
        let this = this.const_cast();
        let o = o.const_cast();
        return { field!(this, v).read() } < { field!(o, v).read() };
    }
    pub fn operator_eq(this: LvalueRef<Const<Self>>, o: LvalueRef<Const<Num>>) -> bool {
        let this = this.const_cast();
        let o = o.const_cast();
        return { field!(this, v).read() } == { field!(o, v).read() };
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct is_rev___gnu_cxx___normal_iterator_Num_ptr__std_vector_Num__std_allocator_Num____ {}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct is_rev_std_reverse_iterator___gnu_cxx___normal_iterator_Num_ptr__std_vector_Num__std_allocator_Num_____
{}
pub fn test_6(
    first: ParameterObject<RandomAccessIterator<Num>>,
    last: ParameterObject<RandomAccessIterator<Num>>,
) {
    let first = first.as_pointer();
    let last = last.as_pointer();
    object!(o, CxxVector<Num>, |o| CxxVector::construct(
        o.clone(),
        (({
            let __r: Value<isize> = Rc::new(RefCell::new(0));
            Subtraction::subtraction(
                __r.as_pointer(),
                ((last).clone()).bind_lvalue_const(),
                ((first).clone()).bind_lvalue_const(),
            );
            __r.as_pointer().read()
        }) as usize,)
    ));
    {
        temporary!(__tmp_10: Value<RandomAccessIterator<Num> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_11: Value<RandomAccessIterator<Num> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_12: Value<std_reverse_iterator___gnu_cxx___normal_iterator_Num_ptr__std_vector_Num__std_allocator_Num____ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __v: Value<std_reverse_iterator___gnu_cxx___normal_iterator_Num_ptr__std_vector_Num__std_allocator_Num____ > = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            {
                let __first = (temporary!(
                    __tmp_10,
                    Constructor::construct(
                        __tmp_10.as_pointer(),
                        (((first).clone()).bind_lvalue_const(),)
                    )
                ))
                .bind_parameter_object();
                let __last = (temporary!(
                    __tmp_11,
                    Constructor::construct(
                        __tmp_11.as_pointer(),
                        (((last).clone()).bind_lvalue_const(),)
                    )
                ))
                .bind_parameter_object();
                let __out = (temporary!(
                    __tmp_12 = Rc::new(RefCell::new({
                        vector_rbegin_7(LvalueRef::bind(o.as_pointer()))
                    }))
                ))
                .bind_parameter_object();
                while NotEqualComparable::is_not_equal(
                    __first.as_pointer().bind_lvalue_const(),
                    __last.as_pointer().bind_lvalue_const(),
                ) {
                    <Num as AssignableFrom<_>>::assign_from(
                        Indirection::indirection(__out.as_pointer().bind_lvalue_const()),
                        Indirection::indirection(__first.as_pointer().bind_lvalue_const()),
                    );
                    PrefixIncrement::prefix_increment(__first.as_pointer().bind_lvalue());
                    PrefixIncrement::prefix_increment(__out.as_pointer().bind_lvalue());
                }
                Constructor::construct(__v.as_pointer(), (__out.as_pointer().bind_rvalue(),));
            };
        }
    };
    {
        temporary!(__tmp_13: Value<RandomAccessIterator<Num> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_14: Value<RandomAccessIterator<Num> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_15: Value<RandomAccessIterator<Num> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(
                __tmp_13,
                Constructor::construct(
                    __tmp_13.as_pointer(),
                    (((first).clone()).bind_lvalue_const(),)
                )
            );
            temporary!(__tmp_14, {
                let __n: Value<isize> = Rc::new(RefCell::new(2_isize));
                Addition::addition(
                    __tmp_14.as_pointer(),
                    ((first).clone()).bind_lvalue_const(),
                    __n.as_pointer().bind_lvalue_const(),
                )
            });
            temporary!(
                __tmp_15,
                Constructor::construct(
                    __tmp_15.as_pointer(),
                    (((last).clone()).bind_lvalue_const(),)
                )
            );
            partial_sort_8(
                ParameterObject::bind(__tmp_13.as_pointer()),
                ParameterObject::bind(__tmp_14.as_pointer()),
                ParameterObject::bind(__tmp_15.as_pointer()),
            )
        }
    };
    printf!(b"%d\n", false as i32);
}
pub fn test_9(
    first : std_reverse_iterator___gnu_cxx___normal_iterator_Num_ptr__std_vector_Num__std_allocator_Num____,
    last : std_reverse_iterator___gnu_cxx___normal_iterator_Num_ptr__std_vector_Num__std_allocator_Num____,
) {
    let first : Value<std_reverse_iterator___gnu_cxx___normal_iterator_Num_ptr__std_vector_Num__std_allocator_Num____ >  = Rc::new(RefCell::new(first)) ;
    let last : Value<std_reverse_iterator___gnu_cxx___normal_iterator_Num_ptr__std_vector_Num__std_allocator_Num____ >  = Rc::new(RefCell::new(last)) ;
    object!(o, CxxVector<Num>, |o| CxxVector::construct(
        o.clone(),
        (({
            operator_sub_4(
                LvalueRef::bind(last.as_pointer()),
                LvalueRef::bind(first.as_pointer()),
            )
        }) as usize,)
    ));
    {
        temporary!(__tmp_16: Value<std_reverse_iterator___gnu_cxx___normal_iterator_Num_ptr__std_vector_Num__std_allocator_Num____ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_17: Value<std_reverse_iterator___gnu_cxx___normal_iterator_Num_ptr__std_vector_Num__std_allocator_Num____ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_18: Value<std_reverse_iterator___gnu_cxx___normal_iterator_Num_ptr__std_vector_Num__std_allocator_Num____ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __v: Value<std_reverse_iterator___gnu_cxx___normal_iterator_Num_ptr__std_vector_Num__std_allocator_Num____ > = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            {
                let __first =
                    (temporary!(__tmp_16 = Rc::new(RefCell::new((*first.borrow()).clone()))))
                        .bind_parameter_object();
                let __last =
                    (temporary!(__tmp_17 = Rc::new(RefCell::new((*last.borrow()).clone()))))
                        .bind_parameter_object();
                let __out = (temporary!(
                    __tmp_18 = Rc::new(RefCell::new({
                        vector_rbegin_7(LvalueRef::bind(o.as_pointer()))
                    }))
                ))
                .bind_parameter_object();
                while NotEqualComparable::is_not_equal(
                    __first.as_pointer().bind_lvalue_const(),
                    __last.as_pointer().bind_lvalue_const(),
                ) {
                    <Num as AssignableFrom<_>>::assign_from(
                        Indirection::indirection(__out.as_pointer().bind_lvalue_const()),
                        Indirection::indirection(__first.as_pointer().bind_lvalue_const()),
                    );
                    PrefixIncrement::prefix_increment(__first.as_pointer().bind_lvalue());
                    PrefixIncrement::prefix_increment(__out.as_pointer().bind_lvalue());
                }
                Constructor::construct(__v.as_pointer(), (__out.as_pointer().bind_rvalue(),));
            };
        }
    };
    {
        partial_sort_10(
            { (*first.borrow()).clone() },
            {
                std_reverse_iterator___gnu_cxx___normal_iterator_Num_ptr__std_vector_Num__std_allocator_Num____ :: operator_add ( LvalueRef::bind(first .as_pointer() ) , 2_i64 , )
            },
            { (*last.borrow()).clone() },
        )
    };
    printf!(b"%d\n", true as i32);
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    printf!(b"%g\n", { Root_5(4_f64,) });
    object!(v, CxxVector<Num>, |v| {
        temporary!(__tmp_19: Value<Box<[ Num ]> > = Rc::new(RefCell::new((0..3).map(|_| ZeroInitialization::zero_init()).collect())));
        CxxVector::construct(
            v.clone(),
            (((Rc::new(RefCell::new(CxxInitializerList::new(
                temporary!(__tmp_19, {
                    Num::constructor_1(__tmp_19.as_pointer().decay().offset(0), 3_f32);
                    Num::constructor_1(__tmp_19.as_pointer().decay().offset(1), 1_f32);
                    Num::constructor_1(__tmp_19.as_pointer().decay().offset(2), 2_f32);
                })
                .decay(),
                3,
            ))))
            .as_pointer())
            .bind_parameter_object(),),
        )
    });
    {
        temporary!(__tmp_20: Value<RandomAccessIterator<Num> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_21: Value<RandomAccessIterator<Num> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(__tmp_20 = Rc::new(RefCell::new((*v.borrow()).begin())));
            temporary!(__tmp_21 = Rc::new(RefCell::new((*v.borrow()).end())));
            test_6(
                ParameterObject::bind(__tmp_20.as_pointer()),
                ParameterObject::bind(__tmp_21.as_pointer()),
            )
        }
    };
    {
        test_9({ vector_rbegin_7(LvalueRef::bind(v.as_pointer())) }, {
            vector_rend_11(LvalueRef::bind(v.as_pointer()))
        })
    };
    printf!(
        b"%g %g %g\n",
        field!({ (*v.borrow()).element(0_usize) }, v).read() as f64,
        field!({ (*v.borrow()).element(1_usize) }, v).read() as f64,
        field!({ (*v.borrow()).element(2_usize) }, v).read() as f64
    );
    0
}
pub fn heap_rise_12(
    first: ParameterObject<RandomAccessIterator<Num>>,
    mut hole: i64,
    mut top: i64,
    value: LvalueRef<Num>,
) {
    let first = first.as_pointer();
    let value = value.as_pointer();
    'loop_: while hole > top {
        let mut parent: i64 = (hole - 1_i64) / 2_i64;
        if !({
            Num::operator_lt(
                LvalueRef::bind({
                    let __n: Value<isize> = Rc::new(RefCell::new(parent as isize));
                    Subscripting::subscripting(
                        ((first).clone()).bind_lvalue_const(),
                        __n.as_pointer().bind_lvalue_const(),
                    )
                    .as_pointer()
                }),
                LvalueRef::bind((value).clone()),
            )
        }) {
            break;
        }
        {
            let __n: Value<isize> = Rc::new(RefCell::new(hole as isize));
            Subscripting::subscripting(
                ((first).clone()).bind_lvalue_const(),
                __n.as_pointer().bind_lvalue_const(),
            )
            .as_pointer()
        }
        .write({
            *{
                let __n: Value<isize> = Rc::new(RefCell::new(parent as isize));
                Subscripting::subscripting(
                    ((first).clone()).bind_lvalue_const(),
                    __n.as_pointer().bind_lvalue_const(),
                )
                .as_pointer()
            }
            .upgrade()
            .deref()
        });
        hole = parent;
    }
    {
        let __n: Value<isize> = Rc::new(RefCell::new(hole as isize));
        Subscripting::subscripting(
            ((first).clone()).bind_lvalue_const(),
            __n.as_pointer().bind_lvalue_const(),
        )
        .as_pointer()
    }
    .write({ *value.upgrade().deref() });
}
pub fn heap_rise_13(
    first : std_reverse_iterator___gnu_cxx___normal_iterator_Num_ptr__std_vector_Num__std_allocator_Num____,
    mut hole: i64,
    mut top: i64,
    value: LvalueRef<Num>,
) {
    let value = value.as_pointer();
    let first : Value<std_reverse_iterator___gnu_cxx___normal_iterator_Num_ptr__std_vector_Num__std_allocator_Num____ >  = Rc::new(RefCell::new(first)) ;
    'loop_: while hole > top {
        let mut parent: i64 = (hole - 1_i64) / 2_i64;
        if !({
            Num :: operator_lt ( LvalueRef::bind((  { std_reverse_iterator___gnu_cxx___normal_iterator_Num_ptr__std_vector_Num__std_allocator_Num____ :: operator_index ( LvalueRef::bind(first .as_pointer() ) , parent , ) }   ).as_pointer() ) , LvalueRef ::bind ( (value ).clone() ) , )
        }) {
            break;
        }
        let __rhs =  *(  { std_reverse_iterator___gnu_cxx___normal_iterator_Num_ptr__std_vector_Num__std_allocator_Num____ :: operator_index ( LvalueRef::bind(first .as_pointer() ) , parent , ) }   ).as_pointer().upgrade().deref()  ;
        (  { std_reverse_iterator___gnu_cxx___normal_iterator_Num_ptr__std_vector_Num__std_allocator_Num____ :: operator_index ( LvalueRef::bind(first .as_pointer() ) , hole , ) }   ).as_pointer() .write( __rhs ) ;
        hole = parent;
    }
    let __rhs = *value.upgrade().deref();
    (  { std_reverse_iterator___gnu_cxx___normal_iterator_Num_ptr__std_vector_Num__std_allocator_Num____ :: operator_index ( LvalueRef::bind(first .as_pointer() ) , hole , ) }   ).as_pointer() .write( __rhs ) ;
}
pub fn heap_adjust_14(
    first: ParameterObject<RandomAccessIterator<Num>>,
    mut hole: i64,
    mut n: i64,
    value: LvalueRef<Num>,
) {
    let first = first.as_pointer();
    let value = value.as_pointer();
    let mut top: i64 = hole;
    let mut child: i64 = (2_i64 * hole) + 2_i64;
    'loop_: while child < n {
        if {
            Num::operator_lt(
                LvalueRef::bind({
                    let __n: Value<isize> = Rc::new(RefCell::new(child as isize));
                    Subscripting::subscripting(
                        ((first).clone()).bind_lvalue_const(),
                        __n.as_pointer().bind_lvalue_const(),
                    )
                    .as_pointer()
                }),
                LvalueRef::bind({
                    let __n: Value<isize> = Rc::new(RefCell::new((child - 1_i64) as isize));
                    Subscripting::subscripting(
                        ((first).clone()).bind_lvalue_const(),
                        __n.as_pointer().bind_lvalue_const(),
                    )
                    .as_pointer()
                }),
            )
        } {
            child.prefix_dec();
        }
        {
            let __n: Value<isize> = Rc::new(RefCell::new(hole as isize));
            Subscripting::subscripting(
                ((first).clone()).bind_lvalue_const(),
                __n.as_pointer().bind_lvalue_const(),
            )
            .as_pointer()
        }
        .write({
            *{
                let __n: Value<isize> = Rc::new(RefCell::new(child as isize));
                Subscripting::subscripting(
                    ((first).clone()).bind_lvalue_const(),
                    __n.as_pointer().bind_lvalue_const(),
                )
                .as_pointer()
            }
            .upgrade()
            .deref()
        });
        hole = child;
        child = (2_i64 * hole) + 2_i64;
    }
    if child == n {
        {
            let __n: Value<isize> = Rc::new(RefCell::new(hole as isize));
            Subscripting::subscripting(
                ((first).clone()).bind_lvalue_const(),
                __n.as_pointer().bind_lvalue_const(),
            )
            .as_pointer()
        }
        .write({
            *{
                let __n: Value<isize> = Rc::new(RefCell::new((child - 1_i64) as isize));
                Subscripting::subscripting(
                    ((first).clone()).bind_lvalue_const(),
                    __n.as_pointer().bind_lvalue_const(),
                )
                .as_pointer()
            }
            .upgrade()
            .deref()
        });
        hole = child - 1_i64;
    }
    {
        temporary!(__tmp_22: Value<RandomAccessIterator<Num> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(
                __tmp_22,
                Constructor::construct(
                    __tmp_22.as_pointer(),
                    (((first).clone()).bind_lvalue_const(),)
                )
            );
            heap_rise_12(
                ParameterObject::bind(__tmp_22.as_pointer()),
                hole,
                top,
                LvalueRef::bind((value).clone()),
            )
        }
    };
}
pub fn heap_adjust_15(
    first : std_reverse_iterator___gnu_cxx___normal_iterator_Num_ptr__std_vector_Num__std_allocator_Num____,
    mut hole: i64,
    mut n: i64,
    value: LvalueRef<Num>,
) {
    let value = value.as_pointer();
    let first : Value<std_reverse_iterator___gnu_cxx___normal_iterator_Num_ptr__std_vector_Num__std_allocator_Num____ >  = Rc::new(RefCell::new(first)) ;
    let mut top: i64 = hole;
    let mut child: i64 = (2_i64 * hole) + 2_i64;
    'loop_: while child < n {
        if {
            Num :: operator_lt ( LvalueRef::bind((  { std_reverse_iterator___gnu_cxx___normal_iterator_Num_ptr__std_vector_Num__std_allocator_Num____ :: operator_index ( LvalueRef::bind(first .as_pointer() ) , child , ) }   ).as_pointer() ) , LvalueRef ::bind ( (  { std_reverse_iterator___gnu_cxx___normal_iterator_Num_ptr__std_vector_Num__std_allocator_Num____ :: operator_index ( LvalueRef::bind(first .as_pointer() ) ,   child - 1_i64   , ) }   ).as_pointer() ) , )
        } {
            child.prefix_dec();
        }
        let __rhs =  *(  { std_reverse_iterator___gnu_cxx___normal_iterator_Num_ptr__std_vector_Num__std_allocator_Num____ :: operator_index ( LvalueRef::bind(first .as_pointer() ) , child , ) }   ).as_pointer().upgrade().deref()  ;
        (  { std_reverse_iterator___gnu_cxx___normal_iterator_Num_ptr__std_vector_Num__std_allocator_Num____ :: operator_index ( LvalueRef::bind(first .as_pointer() ) , hole , ) }   ).as_pointer() .write( __rhs ) ;
        hole = child;
        child = (2_i64 * hole) + 2_i64;
    }
    if child == n {
        let __rhs =  *(  { std_reverse_iterator___gnu_cxx___normal_iterator_Num_ptr__std_vector_Num__std_allocator_Num____ :: operator_index ( LvalueRef::bind(first .as_pointer() ) ,   child - 1_i64   , ) }   ).as_pointer().upgrade().deref()  ;
        (  { std_reverse_iterator___gnu_cxx___normal_iterator_Num_ptr__std_vector_Num__std_allocator_Num____ :: operator_index ( LvalueRef::bind(first .as_pointer() ) , hole , ) }   ).as_pointer() .write( __rhs ) ;
        hole = child - 1_i64;
    }
    ({
        heap_rise_13(
            { (*first.borrow()).clone() },
            hole,
            top,
            LvalueRef::bind((value).clone()),
        )
    });
}
pub fn pop_heap_16(
    first: ParameterObject<RandomAccessIterator<Num>>,
    last: ParameterObject<RandomAccessIterator<Num>>,
) {
    let first = first.as_pointer();
    let last = last.as_pointer();
    let mut n: isize = {
        let __r: Value<isize> = Rc::new(RefCell::new(0));
        Subtraction::subtraction(
            __r.as_pointer(),
            ((last).clone()).bind_lvalue_const(),
            ((first).clone()).bind_lvalue_const(),
        );
        __r.as_pointer().read()
    };
    if n > 1_isize {
        let value: Value<Num> = Rc::new(RefCell::new(
            *{
                let __n: Value<isize> = Rc::new(RefCell::new(n - 1_isize));
                Subscripting::subscripting(
                    ((first).clone()).bind_lvalue_const(),
                    __n.as_pointer().bind_lvalue_const(),
                )
                .as_pointer()
            }
            .upgrade()
            .deref(),
        ));
        {
            let __n: Value<isize> = Rc::new(RefCell::new(n - 1_isize));
            Subscripting::subscripting(
                ((first).clone()).bind_lvalue_const(),
                __n.as_pointer().bind_lvalue_const(),
            )
            .as_pointer()
        }
        .write({
            *{
                let __n: Value<isize> = Rc::new(RefCell::new(0_isize));
                Subscripting::subscripting(
                    ((first).clone()).bind_lvalue_const(),
                    __n.as_pointer().bind_lvalue_const(),
                )
                .as_pointer()
            }
            .upgrade()
            .deref()
        });
        {
            temporary!(__tmp_23: Value<RandomAccessIterator<Num> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                temporary!(
                    __tmp_23,
                    Constructor::construct(
                        __tmp_23.as_pointer(),
                        (((first).clone()).bind_lvalue_const(),)
                    )
                );
                heap_adjust_14(
                    ParameterObject::bind(__tmp_23.as_pointer()),
                    (n - n) as i64,
                    (n - 1_isize) as i64,
                    LvalueRef::bind(value.as_pointer()),
                )
            }
        };
    }
}
pub fn pop_heap_17(
    first : std_reverse_iterator___gnu_cxx___normal_iterator_Num_ptr__std_vector_Num__std_allocator_Num____,
    last : std_reverse_iterator___gnu_cxx___normal_iterator_Num_ptr__std_vector_Num__std_allocator_Num____,
) {
    let first : Value<std_reverse_iterator___gnu_cxx___normal_iterator_Num_ptr__std_vector_Num__std_allocator_Num____ >  = Rc::new(RefCell::new(first)) ;
    let last : Value<std_reverse_iterator___gnu_cxx___normal_iterator_Num_ptr__std_vector_Num__std_allocator_Num____ >  = Rc::new(RefCell::new(last)) ;
    let mut n: i64 = {
        operator_sub_4(
            LvalueRef::bind(last.as_pointer()),
            LvalueRef::bind(first.as_pointer()),
        )
    };
    if n > 1_i64 {
        let value : Value<Num > = Rc::new(RefCell::new( *(  { std_reverse_iterator___gnu_cxx___normal_iterator_Num_ptr__std_vector_Num__std_allocator_Num____ :: operator_index ( LvalueRef::bind(first .as_pointer() ) ,   n - 1_i64   , ) }   ).as_pointer().upgrade().deref()  )) ;
        let __rhs =  *(  { std_reverse_iterator___gnu_cxx___normal_iterator_Num_ptr__std_vector_Num__std_allocator_Num____ :: operator_index ( LvalueRef::bind(first .as_pointer() ) , 0_i64 , ) }   ).as_pointer().upgrade().deref()  ;
        (  { std_reverse_iterator___gnu_cxx___normal_iterator_Num_ptr__std_vector_Num__std_allocator_Num____ :: operator_index ( LvalueRef::bind(first .as_pointer() ) ,   n - 1_i64   , ) }   ).as_pointer() .write( __rhs ) ;
        {
            heap_adjust_15(
                { (*first.borrow()).clone() },
                n - n,
                n - 1_i64,
                LvalueRef::bind(value.as_pointer()),
            )
        };
    }
}
pub fn make_heap_18(
    first: ParameterObject<RandomAccessIterator<Num>>,
    last: ParameterObject<RandomAccessIterator<Num>>,
) {
    let first = first.as_pointer();
    let last = last.as_pointer();
    let mut n: isize = {
        let __r: Value<isize> = Rc::new(RefCell::new(0));
        Subtraction::subtraction(
            __r.as_pointer(),
            ((last).clone()).bind_lvalue_const(),
            ((first).clone()).bind_lvalue_const(),
        );
        __r.as_pointer().read()
    };
    {
        let mut i: isize = n / 2_isize;
        'loop_: while i > 0_isize {
            i.prefix_dec();
            let value: Value<Num> = Rc::new(RefCell::new(
                *{
                    let __n: Value<isize> = Rc::new(RefCell::new(i));
                    Subscripting::subscripting(
                        ((first).clone()).bind_lvalue_const(),
                        __n.as_pointer().bind_lvalue_const(),
                    )
                    .as_pointer()
                }
                .upgrade()
                .deref(),
            ));
            {
                temporary!(__tmp_24: Value<RandomAccessIterator<Num> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                {
                    temporary!(
                        __tmp_24,
                        Constructor::construct(
                            __tmp_24.as_pointer(),
                            (((first).clone()).bind_lvalue_const(),)
                        )
                    );
                    heap_adjust_14(
                        ParameterObject::bind(__tmp_24.as_pointer()),
                        i as i64,
                        n as i64,
                        LvalueRef::bind(value.as_pointer()),
                    )
                }
            };
        }
    }
}
pub fn make_heap_19(
    first : std_reverse_iterator___gnu_cxx___normal_iterator_Num_ptr__std_vector_Num__std_allocator_Num____,
    last : std_reverse_iterator___gnu_cxx___normal_iterator_Num_ptr__std_vector_Num__std_allocator_Num____,
) {
    let first : Value<std_reverse_iterator___gnu_cxx___normal_iterator_Num_ptr__std_vector_Num__std_allocator_Num____ >  = Rc::new(RefCell::new(first)) ;
    let last : Value<std_reverse_iterator___gnu_cxx___normal_iterator_Num_ptr__std_vector_Num__std_allocator_Num____ >  = Rc::new(RefCell::new(last)) ;
    let mut n: i64 = {
        operator_sub_4(
            LvalueRef::bind(last.as_pointer()),
            LvalueRef::bind(first.as_pointer()),
        )
    };
    {
        let mut i: i64 = n / 2_i64;
        'loop_: while i > 0_i64 {
            i.prefix_dec();
            let value : Value<Num > = Rc::new(RefCell::new( *(  { std_reverse_iterator___gnu_cxx___normal_iterator_Num_ptr__std_vector_Num__std_allocator_Num____ :: operator_index ( LvalueRef::bind(first .as_pointer() ) , i , ) }   ).as_pointer().upgrade().deref()  )) ;
            {
                heap_adjust_15(
                    { (*first.borrow()).clone() },
                    i,
                    n,
                    LvalueRef::bind(value.as_pointer()),
                )
            };
        }
    }
}
pub fn sort_heap_20(
    first: ParameterObject<RandomAccessIterator<Num>>,
    last: ParameterObject<RandomAccessIterator<Num>>,
) {
    let first = first.as_pointer();
    let last = last.as_pointer();
    'loop_: while {
        let __r: Value<isize> = Rc::new(RefCell::new(0));
        Subtraction::subtraction(
            __r.as_pointer(),
            ((last).clone()).bind_lvalue_const(),
            ((first).clone()).bind_lvalue_const(),
        );
        __r.as_pointer().read()
    } > 1_isize
    {
        'for_body: {
            {
                temporary!(__tmp_25: Value<RandomAccessIterator<Num> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                temporary!(__tmp_26: Value<RandomAccessIterator<Num> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                {
                    temporary!(
                        __tmp_25,
                        Constructor::construct(
                            __tmp_25.as_pointer(),
                            (((first).clone()).bind_lvalue_const(),)
                        )
                    );
                    temporary!(
                        __tmp_26,
                        Constructor::construct(
                            __tmp_26.as_pointer(),
                            (((last).clone()).bind_lvalue_const(),)
                        )
                    );
                    pop_heap_16(
                        ParameterObject::bind(__tmp_25.as_pointer()),
                        ParameterObject::bind(__tmp_26.as_pointer()),
                    )
                }
            };
        }
        PrefixDecrement::prefix_decrement(((last).clone()).bind_lvalue()).as_pointer();
    }
}
pub fn sort_heap_21(
    first : std_reverse_iterator___gnu_cxx___normal_iterator_Num_ptr__std_vector_Num__std_allocator_Num____,
    last : std_reverse_iterator___gnu_cxx___normal_iterator_Num_ptr__std_vector_Num__std_allocator_Num____,
) {
    let first : Value<std_reverse_iterator___gnu_cxx___normal_iterator_Num_ptr__std_vector_Num__std_allocator_Num____ >  = Rc::new(RefCell::new(first)) ;
    let last : Value<std_reverse_iterator___gnu_cxx___normal_iterator_Num_ptr__std_vector_Num__std_allocator_Num____ >  = Rc::new(RefCell::new(last)) ;
    'loop_: while ({
        operator_sub_4(
            LvalueRef::bind(last.as_pointer()),
            LvalueRef::bind(first.as_pointer()),
        )
    }) > 1_i64
    {
        'for_body: {
            {
                pop_heap_17({ (*first.borrow()).clone() }, { (*last.borrow()).clone() })
            };
        }
        std_reverse_iterator___gnu_cxx___normal_iterator_Num_ptr__std_vector_Num__std_allocator_Num____ :: operator_dec_10 ( LvalueRef::bind(last .as_pointer() ) , ) ;
    }
}
pub fn partial_sort_8(
    first: ParameterObject<RandomAccessIterator<Num>>,
    middle: ParameterObject<RandomAccessIterator<Num>>,
    last: ParameterObject<RandomAccessIterator<Num>>,
) {
    let first = first.as_pointer();
    let middle = middle.as_pointer();
    let last = last.as_pointer();
    {
        temporary!(__tmp_27: Value<RandomAccessIterator<Num> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_28: Value<RandomAccessIterator<Num> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(
                __tmp_27,
                Constructor::construct(
                    __tmp_27.as_pointer(),
                    (((first).clone()).bind_lvalue_const(),)
                )
            );
            temporary!(
                __tmp_28,
                Constructor::construct(
                    __tmp_28.as_pointer(),
                    (((middle).clone()).bind_lvalue_const(),)
                )
            );
            make_heap_18(
                ParameterObject::bind(__tmp_27.as_pointer()),
                ParameterObject::bind(__tmp_28.as_pointer()),
            )
        }
    };
    {
        object!(it, RandomAccessIterator<Num>, |it| Constructor::construct(
            it.clone(),
            (((middle).clone()).bind_lvalue_const(),)
        ));
        'loop_: while NotEqualComparable::is_not_equal(
            (it.as_pointer()).bind_lvalue_const(),
            ((last).clone()).bind_lvalue_const(),
        ) {
            'for_body: {
                if {
                    Num::operator_lt(
                        LvalueRef::bind(
                            (Indirection::indirection((it.as_pointer()).bind_lvalue_const()))
                                .as_pointer(),
                        ),
                        LvalueRef::bind(
                            (Indirection::indirection(((first).clone()).bind_lvalue_const()))
                                .as_pointer(),
                        ),
                    )
                } {
                    let value: Value<Num> = Rc::new(RefCell::new(
                        *(Indirection::indirection((it.as_pointer()).bind_lvalue_const()))
                            .as_pointer()
                            .upgrade()
                            .deref(),
                    ));
                    (Indirection::indirection((it.as_pointer()).bind_lvalue_const()))
                        .as_pointer()
                        .write({
                            *(Indirection::indirection(((first).clone()).bind_lvalue_const()))
                                .as_pointer()
                                .upgrade()
                                .deref()
                        });
                    {
                        temporary!(__tmp_29: Value<RandomAccessIterator<Num> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                        {
                            temporary!(
                                __tmp_29,
                                Constructor::construct(
                                    __tmp_29.as_pointer(),
                                    (((first).clone()).bind_lvalue_const(),)
                                )
                            );
                            heap_adjust_14(
                                ParameterObject::bind(__tmp_29.as_pointer()),
                                ({
                                    let __r: Value<isize> = Rc::new(RefCell::new(0));
                                    Subtraction::subtraction(
                                        __r.as_pointer(),
                                        ((middle).clone()).bind_lvalue_const(),
                                        ((middle).clone()).bind_lvalue_const(),
                                    );
                                    __r.as_pointer().read()
                                }) as i64,
                                ({
                                    let __r: Value<isize> = Rc::new(RefCell::new(0));
                                    Subtraction::subtraction(
                                        __r.as_pointer(),
                                        ((middle).clone()).bind_lvalue_const(),
                                        ((first).clone()).bind_lvalue_const(),
                                    );
                                    __r.as_pointer().read()
                                }) as i64,
                                LvalueRef::bind(value.as_pointer()),
                            )
                        }
                    };
                }
            }
            PrefixIncrement::prefix_increment((it.as_pointer()).bind_lvalue()).as_pointer();
        }
    }
    {
        temporary!(__tmp_30: Value<RandomAccessIterator<Num> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_31: Value<RandomAccessIterator<Num> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(
                __tmp_30,
                Constructor::construct(
                    __tmp_30.as_pointer(),
                    (((first).clone()).bind_lvalue_const(),)
                )
            );
            temporary!(
                __tmp_31,
                Constructor::construct(
                    __tmp_31.as_pointer(),
                    (((middle).clone()).bind_lvalue_const(),)
                )
            );
            sort_heap_20(
                ParameterObject::bind(__tmp_30.as_pointer()),
                ParameterObject::bind(__tmp_31.as_pointer()),
            )
        }
    };
}
pub fn partial_sort_10(
    first : std_reverse_iterator___gnu_cxx___normal_iterator_Num_ptr__std_vector_Num__std_allocator_Num____,
    middle : std_reverse_iterator___gnu_cxx___normal_iterator_Num_ptr__std_vector_Num__std_allocator_Num____,
    last : std_reverse_iterator___gnu_cxx___normal_iterator_Num_ptr__std_vector_Num__std_allocator_Num____,
) {
    let first : Value<std_reverse_iterator___gnu_cxx___normal_iterator_Num_ptr__std_vector_Num__std_allocator_Num____ >  = Rc::new(RefCell::new(first)) ;
    let middle : Value<std_reverse_iterator___gnu_cxx___normal_iterator_Num_ptr__std_vector_Num__std_allocator_Num____ >  = Rc::new(RefCell::new(middle)) ;
    let last : Value<std_reverse_iterator___gnu_cxx___normal_iterator_Num_ptr__std_vector_Num__std_allocator_Num____ >  = Rc::new(RefCell::new(last)) ;
    {
        make_heap_19({ (*first.borrow()).clone() }, {
            (*middle.borrow()).clone()
        })
    };
    {
        let it : Value<std_reverse_iterator___gnu_cxx___normal_iterator_Num_ptr__std_vector_Num__std_allocator_Num____ > = Rc::new(RefCell::new(( *middle.borrow()  ).clone() )) ;
        'loop_: while !({
            operator_eq_1(
                LvalueRef::bind(it.as_pointer()),
                LvalueRef::bind(last.as_pointer()),
            )
        }) {
            'for_body: {
                if {
                    Num :: operator_lt ( LvalueRef::bind((  { std_reverse_iterator___gnu_cxx___normal_iterator_Num_ptr__std_vector_Num__std_allocator_Num____ :: operator_deref ( LvalueRef::bind(it .as_pointer() ) , ) }   ).as_pointer() ) , LvalueRef ::bind ( (  { std_reverse_iterator___gnu_cxx___normal_iterator_Num_ptr__std_vector_Num__std_allocator_Num____ :: operator_deref ( LvalueRef::bind(first .as_pointer() ) , ) }   ).as_pointer() ) , )
                } {
                    let value : Value<Num > = Rc::new(RefCell::new( *(  { std_reverse_iterator___gnu_cxx___normal_iterator_Num_ptr__std_vector_Num__std_allocator_Num____ :: operator_deref ( LvalueRef::bind(it .as_pointer() ) , ) }   ).as_pointer().upgrade().deref()  )) ;
                    let __rhs =  *(  { std_reverse_iterator___gnu_cxx___normal_iterator_Num_ptr__std_vector_Num__std_allocator_Num____ :: operator_deref ( LvalueRef::bind(first .as_pointer() ) , ) }   ).as_pointer().upgrade().deref()  ;
                    (  { std_reverse_iterator___gnu_cxx___normal_iterator_Num_ptr__std_vector_Num__std_allocator_Num____ :: operator_deref ( LvalueRef::bind(it .as_pointer() ) , ) }   ).as_pointer() .write( __rhs ) ;
                    {
                        heap_adjust_15(
                            { (*first.borrow()).clone() },
                            {
                                operator_sub_4(
                                    LvalueRef::bind(middle.as_pointer()),
                                    LvalueRef::bind(middle.as_pointer()),
                                )
                            },
                            {
                                operator_sub_4(
                                    LvalueRef::bind(middle.as_pointer()),
                                    LvalueRef::bind(first.as_pointer()),
                                )
                            },
                            LvalueRef::bind(value.as_pointer()),
                        )
                    };
                }
            }
            std_reverse_iterator___gnu_cxx___normal_iterator_Num_ptr__std_vector_Num__std_allocator_Num____ :: operator_inc_8 ( LvalueRef::bind(it .as_pointer() ) , ) ;
        }
    }
    ({
        sort_heap_21({ (*first.borrow()).clone() }, {
            (*middle.borrow()).clone()
        })
    });
}
pub fn __normal_iterator_operator_Spaceship_3(
    a: LvalueRef<Const<RandomAccessIterator<Num>>>,
    b: LvalueRef<Const<RandomAccessIterator<Num>>>,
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
pub fn vector_rbegin_7(
    self_: LvalueRef<CxxVector<Num>>,
) -> std_reverse_iterator___gnu_cxx___normal_iterator_Num_ptr__std_vector_Num__std_allocator_Num____
{
    let self_ = self_.as_pointer();
    {
        temporary!(__tmp_32: Value<RandomAccessIterator<Num> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        return {
            let __v: Value<std_reverse_iterator___gnu_cxx___normal_iterator_Num_ptr__std_vector_Num__std_allocator_Num____ > = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std_reverse_iterator___gnu_cxx___normal_iterator_Num_ptr__std_vector_Num__std_allocator_Num____::constructor_2(__v.as_pointer(), ParameterObject::bind(temporary!(__tmp_32 = Rc::new(RefCell::new(( *self_.upgrade().deref()  ).end() )))) ) ;
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        };
    };
}
pub fn vector_rend_11(
    self_: LvalueRef<CxxVector<Num>>,
) -> std_reverse_iterator___gnu_cxx___normal_iterator_Num_ptr__std_vector_Num__std_allocator_Num____
{
    let self_ = self_.as_pointer();
    {
        temporary!(__tmp_33: Value<RandomAccessIterator<Num> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        return {
            let __v: Value<std_reverse_iterator___gnu_cxx___normal_iterator_Num_ptr__std_vector_Num__std_allocator_Num____ > = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std_reverse_iterator___gnu_cxx___normal_iterator_Num_ptr__std_vector_Num__std_allocator_Num____::constructor_2(__v.as_pointer(), ParameterObject::bind(temporary!(__tmp_33 = Rc::new(RefCell::new(( *self_.upgrade().deref()  ).begin() )))) ) ;
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        };
    };
}
impl Indirection<LvalueRef<Const<Self >>> for std_reverse_iterator___gnu_cxx___normal_iterator_Num_ptr__std_vector_Num__std_allocator_Num____ { type IndirectionResult = LvalueRef<Num >; fn indirection ( a: LvalueRef<Const<Self >>, ) -> LvalueRef<Num > { let a = a.const_cast(); LvalueRef ::bind ( (  { Self :: operator_deref ( LvalueRef::bind((a ).clone()) , ) }   ).as_pointer() ) } }
impl AssignableFrom<LvalueRef<Self>> for Num {
    fn assign_from(lhs: LvalueRef<Self>, rhs: LvalueRef<Self>) -> LvalueRef<Self> {
        let lhs = lhs.as_pointer();
        let rhs = rhs.as_pointer();
        LvalueRef::bind(
            ({
                lhs.write(rhs.read());
                lhs
            })
            .clone(),
        )
    }
}
impl Swappable for std_reverse_iterator___gnu_cxx___normal_iterator_Num_ptr__std_vector_Num__std_allocator_Num____ { fn swap ( t: LvalueRef<Self >, u: LvalueRef<Self >, ) { let t = t.as_pointer(); let u = u.as_pointer(); swap(((t ).clone()).bind_lvalue(), ((u ).clone()).bind_lvalue()) ;
} }
impl PrefixIncrement<LvalueRef<Self >> for std_reverse_iterator___gnu_cxx___normal_iterator_Num_ptr__std_vector_Num__std_allocator_Num____ { type PrefixIncrementResult = LvalueRef<Self >; fn prefix_increment ( a: LvalueRef<Self >, ) -> LvalueRef<Self > { let a = a.as_pointer(); LvalueRef ::bind ( (  { Self :: operator_inc_8 ( LvalueRef::bind((a ).clone()) , ) }   ).as_pointer() ) } }
impl PostfixIncrement<LvalueRef<Self >> for std_reverse_iterator___gnu_cxx___normal_iterator_Num_ptr__std_vector_Num__std_allocator_Num____ { type PostfixIncrementResult = Self ; fn postfix_increment ( __return: Ptr< Self > , a: LvalueRef<Self >, ) { let a = a.as_pointer(); __return .write (   { Self :: operator_post_inc_9 ( LvalueRef::bind((a ).clone()) , 0 , ) }   ) ;
} }
impl Constructor<()> for Num {
    fn construct(__return: Ptr<Self>, __args: ()) {
        let () = __args;
        Num::constructor_1(__return.clone(), 0_f32);
    }
}
impl Constructor<(LvalueRef<Const<Self >>,)> for std_reverse_iterator___gnu_cxx___normal_iterator_Num_ptr__std_vector_Num__std_allocator_Num____ { fn construct ( __return: Ptr< Self > , __args: (LvalueRef<Const<Self >>,) ) { let (args,) = __args; let args = args.const_cast(); __return .write ( args.read() ) ;
} }
impl Constructor<(LvalueRef<Const<Self>>,)> for Num {
    fn construct(__return: Ptr<Self>, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.const_cast();
        __return.write(args.read());
    }
}
impl Constructor<(RvalueRef<Self >,)> for std_reverse_iterator___gnu_cxx___normal_iterator_Num_ptr__std_vector_Num__std_allocator_Num____ { fn construct ( __return: Ptr< Self > , __args: (RvalueRef<Self >,) ) { let (args,) = __args; let args = args.as_pointer(); __return .write ( args.read() ) ;
} }
impl Cpp17EqualityComparable<Self , LvalueRef<Const<Self >>, LvalueRef<Const<Self >>> for std_reverse_iterator___gnu_cxx___normal_iterator_Num_ptr__std_vector_Num__std_allocator_Num____ { type EqualResult = bool ; fn equal ( __return: Ptr< bool > , a: LvalueRef<Const<Self >>, b: LvalueRef<Const<Self >>, ) { let a = a.const_cast(); let b = b.const_cast(); __return .write (   { operator_eq_1 ( LvalueRef ::bind ( (a ).clone() ) , LvalueRef ::bind ( (b ).clone() ) , ) }   ) ;
} }
impl NotEqualComparable<Self , LvalueRef<Const<Self >>, LvalueRef<Const<Self >>> for std_reverse_iterator___gnu_cxx___normal_iterator_Num_ptr__std_vector_Num__std_allocator_Num____ { type NotEqualResult = bool ; fn not_equal ( __return: Ptr< bool > , a: LvalueRef<Const<Self >>, b: LvalueRef<Const<Self >>, ) { let a = a.const_cast(); let b = b.const_cast(); __return .write ( ! (   { operator_eq_1 ( LvalueRef ::bind ( (a ).clone() ) , LvalueRef ::bind ( (b ).clone() ) , ) }   ) ) ;
} }
impl Constructor<(RvalueRef<Self>,)> for Num {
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
pub fn __cpp2rust_init_globals() {
    let _ = in_place_index_0.with(|_| ());
}
