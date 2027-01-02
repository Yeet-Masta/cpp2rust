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
pub struct std_reverse_iterator___gnu_cxx___normal_iterator_Rec_ptr__std_vector_Rec__std_allocator_Rec____
{
    #[offset(0)]
    #[byte_size(8)]
    base_: RandomAccessIterator<Rec>,
}
impl
    std_reverse_iterator___gnu_cxx___normal_iterator_Rec_ptr__std_vector_Rec__std_allocator_Rec____
{
    pub fn constructor_2(this: Ptr<Self>, base: ParameterObject<RandomAccessIterator<Rec>>) {
        let base = base.as_pointer();
        Constructor::construct(
            field_ptr!(this, base_),
            (((base).clone()).bind_lvalue_const(),),
        );
    }
    pub fn base(this: LvalueRef<Const<Self>>, __return: Ptr<RandomAccessIterator<Rec>>) {
        let this = this.const_cast();
        Constructor::construct(
            __return.clone(),
            ((field_ptr!(this, base_)).bind_lvalue_const(),),
        );
        return;
    }
    pub fn operator_deref(this: LvalueRef<Const<Self>>) -> LvalueRef<Rec> {
        let this = this.const_cast();
        object!(position, RandomAccessIterator<Rec>, |position| {
            Constructor::construct(
                position.clone(),
                ((field_ptr!(this, base_)).bind_lvalue_const(),),
            )
        });
        PrefixDecrement::prefix_decrement((position.as_pointer()).bind_lvalue()).as_pointer();
        return LvalueRef::bind(
            (Indirection::indirection((position.as_pointer()).bind_lvalue_const())).as_pointer(),
        );
    }    pub fn operator_inc_8 ( this: LvalueRef<Self> , ) -> LvalueRef<std_reverse_iterator___gnu_cxx___normal_iterator_Rec_ptr__std_vector_Rec__std_allocator_Rec____ >{
        let this = this.as_pointer();
        PrefixDecrement::prefix_decrement((field_ptr!(this, base_)).bind_lvalue()).as_pointer();
        return LvalueRef::bind((this).clone());
    }    pub fn operator_post_inc_9 ( this: LvalueRef<Self> , mut _a0 : i32 , ) -> std_reverse_iterator___gnu_cxx___normal_iterator_Rec_ptr__std_vector_Rec__std_allocator_Rec____{
        let this = this.as_pointer();
        let mut old : std_reverse_iterator___gnu_cxx___normal_iterator_Rec_ptr__std_vector_Rec__std_allocator_Rec____ = (  * this .upgrade().deref()   ).clone() ;
        PrefixDecrement::prefix_decrement((field_ptr!(this, base_)).bind_lvalue()).as_pointer();
        return old;
    }    pub fn operator_dec_10 ( this: LvalueRef<Self> , ) -> LvalueRef<std_reverse_iterator___gnu_cxx___normal_iterator_Rec_ptr__std_vector_Rec__std_allocator_Rec____ >{
        let this = this.as_pointer();
        PrefixIncrement::prefix_increment((field_ptr!(this, base_)).bind_lvalue()).as_pointer();
        return LvalueRef::bind((this).clone());
    }    pub fn operator_add_assign ( this: LvalueRef<Self> , mut n : isize , ) -> LvalueRef<std_reverse_iterator___gnu_cxx___normal_iterator_Rec_ptr__std_vector_Rec__std_allocator_Rec____ >{
        let this = this.as_pointer();
        {
            let __n: Value<isize> = Rc::new(RefCell::new(n));
            SubtractionAssignment::subtraction_assignment(
                (field_ptr!(this, base_)).bind_lvalue(),
                __n.as_pointer().bind_lvalue_const(),
            )
            .as_pointer()
        };
        return LvalueRef::bind((this).clone());
    }
}
impl IteratorTraits for std_reverse_iterator___gnu_cxx___normal_iterator_Rec_ptr__std_vector_Rec__std_allocator_Rec____ { type DifferenceType = isize ; type ValueType = Rec ; type Pointer = Ptr< Rec > ; type Reference = LvalueRef<Rec >; type IteratorCategory = RandomAccessIteratorTag ; }
pub fn operator_eq_0(
    a: LvalueRef<Const<std_reverse_iterator___gnu_cxx___normal_iterator_Rec_ptr__std_vector_Rec__std_allocator_Rec____ >>,
    b: LvalueRef<Const<std_reverse_iterator___gnu_cxx___normal_iterator_Rec_ptr__std_vector_Rec__std_allocator_Rec____ >>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return {
        temporary!(__tmp_0: Value<RandomAccessIterator<Rec> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_1: Value<RandomAccessIterator<Rec> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        Cpp17EqualityComparable::is_equal((temporary!(__tmp_0,   { std_reverse_iterator___gnu_cxx___normal_iterator_Rec_ptr__std_vector_Rec__std_allocator_Rec____::base ( LvalueRef::bind((a ).clone()) , __tmp_0.as_pointer() , ) }   )).bind_lvalue_const(), (temporary!(__tmp_1,   { std_reverse_iterator___gnu_cxx___normal_iterator_Rec_ptr__std_vector_Rec__std_allocator_Rec____::base ( LvalueRef::bind((b ).clone()) , __tmp_1.as_pointer() , ) }   )).bind_lvalue_const())
    };
}
pub fn operator_ne_1(
    a: LvalueRef<Const<std_reverse_iterator___gnu_cxx___normal_iterator_Rec_ptr__std_vector_Rec__std_allocator_Rec____ >>,
    b: LvalueRef<Const<std_reverse_iterator___gnu_cxx___normal_iterator_Rec_ptr__std_vector_Rec__std_allocator_Rec____ >>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return {
        temporary!(__tmp_2: Value<RandomAccessIterator<Rec> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_3: Value<RandomAccessIterator<Rec> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        NotEqualComparable::is_not_equal((temporary!(__tmp_2,   { std_reverse_iterator___gnu_cxx___normal_iterator_Rec_ptr__std_vector_Rec__std_allocator_Rec____::base ( LvalueRef::bind((a ).clone()) , __tmp_2.as_pointer() , ) }   )).bind_lvalue_const(), (temporary!(__tmp_3,   { std_reverse_iterator___gnu_cxx___normal_iterator_Rec_ptr__std_vector_Rec__std_allocator_Rec____::base ( LvalueRef::bind((b ).clone()) , __tmp_3.as_pointer() , ) }   )).bind_lvalue_const())
    };
}
pub fn operator_sub_2(
    a: LvalueRef<Const<std_reverse_iterator___gnu_cxx___normal_iterator_Rec_ptr__std_vector_Rec__std_allocator_Rec____ >>,
    b: LvalueRef<Const<std_reverse_iterator___gnu_cxx___normal_iterator_Rec_ptr__std_vector_Rec__std_allocator_Rec____ >>,
) -> isize {
    let a = a.const_cast();
    let b = b.const_cast();
    return {
        temporary!(__tmp_5: Value<RandomAccessIterator<Rec> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_7: Value<RandomAccessIterator<Rec> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        match (
            temporary!(__tmp_5, {
                std_reverse_iterator___gnu_cxx___normal_iterator_Rec_ptr__std_vector_Rec__std_allocator_Rec____::base ( LvalueRef::bind((b ).clone()) , __tmp_5.as_pointer() , )
            }),
            temporary!(__tmp_7, {
                std_reverse_iterator___gnu_cxx___normal_iterator_Rec_ptr__std_vector_Rec__std_allocator_Rec____::base ( LvalueRef::bind((a ).clone()) , __tmp_7.as_pointer() , )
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
#[byte_size(4)]
pub struct Rec {
    #[offset(0)]
    pub w: i32,
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    object!(v, CxxVector<Rec>, |v| CxxVector::construct(
        v.clone(),
        (((Rc::new(RefCell::new(CxxInitializerList::new(
            (Rc::new(RefCell::new(Box::<[_]>::from(
                [Rec { w: 1 }, Rec { w: 2 },]
            ))))
            .decay(),
            2
        ))))
        .as_pointer())
        .bind_parameter_object(),)
    ));
    object!(by, CxxVector<Ptr<Rec>>, |by| {
        temporary!(__tmp_8: Value<RandomAccessIterator<Rec> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_9: Value<RandomAccessIterator<Rec> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_10: Value<CxxAllocator<Ptr<Rec>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(__tmp_8 = Rc::new(RefCell::new((*v.borrow()).begin())));
            temporary!(__tmp_9 = Rc::new(RefCell::new((*v.borrow()).end())));
            temporary!(__tmp_10 = Rc::new(RefCell::new(CxxAllocator::zero_init())));
            vector_construct_values_3(
                by.clone(),
                ParameterObject::bind(__tmp_8.as_pointer()),
                ParameterObject::bind(__tmp_9.as_pointer()),
                LvalueRef::bind(__tmp_10.as_pointer()),
            )
        }
    });
    object!(more, CxxVector<Ptr<Rec>>, |more| {
        temporary!(__tmp_11: Value<RandomAccessIterator<Rec> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_12: Value<RandomAccessIterator<Rec> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_13: Value<CxxAllocator<Ptr<Rec>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(__tmp_11 = Rc::new(RefCell::new((*v.borrow()).begin())));
            temporary!(__tmp_12 = Rc::new(RefCell::new((*v.borrow()).end())));
            temporary!(__tmp_13 = Rc::new(RefCell::new(CxxAllocator::zero_init())));
            vector_construct_values_4(
                more.clone(),
                ParameterObject::bind(__tmp_11.as_pointer()),
                ParameterObject::bind(__tmp_12.as_pointer()),
                LvalueRef::bind(__tmp_13.as_pointer()),
            )
        }
    });
    field!(
        { (*({ (*by.borrow()).element(0_usize) }).upgrade().deref()).clone() },
        w
    )
    .write(7);
    printf!(
        b"%d %d\n",
        field!(
            { (*({ (*more.borrow()).element(0_usize) }).upgrade().deref()).clone() },
            w
        )
        .read(),
        field!({ (*v.borrow()).element(1_usize) }, w).read()
    );
    {
        vector_assign_values_5(
            LvalueRef::bind(by.as_pointer()),
            { vector_rbegin_6(LvalueRef::bind(v.as_pointer())) },
            { vector_rend_7(LvalueRef::bind(v.as_pointer())) },
        )
    };
    printf!(
        b"%d\n",
        field!(
            { (*({ (*by.borrow()).element(0_usize) }).upgrade().deref()).clone() },
            w
        )
        .read()
    );
    0
}
pub fn allocator_allocate_8(
    self_: LvalueRef<CxxAllocator<Rec>>,
    mut n: usize,
    mut _a2: AnyPtr,
) -> Ptr<Rec> {
    let self_ = self_.as_pointer();
    return <CxxAllocator<Rec> as Cpp17Allocator>::allocate(((self_).clone()).bind_lvalue(), n);
}
pub fn allocator_allocate_9(
    self_: LvalueRef<CxxAllocator<Ptr<Rec>>>,
    mut n: usize,
    mut _a2: AnyPtr,
) -> Ptr<Ptr<Rec>> {
    let self_ = self_.as_pointer();
    return <CxxAllocator<Ptr<Rec>> as Cpp17Allocator>::allocate(
        ((self_).clone()).bind_lvalue(),
        n,
    );
}
pub fn allocator_allocate_10(
    self_: LvalueRef<CxxAllocator<Ptr<Rec>>>,
    mut n: usize,
    mut _a2: AnyPtr,
) -> Ptr<Ptr<Rec>> {
    let self_ = self_.as_pointer();
    return <CxxAllocator<Ptr<Rec>> as Cpp17Allocator>::allocate(
        ((self_).clone()).bind_lvalue(),
        n,
    );
}
pub fn allocator_max_size_11(_a0: LvalueRef<Const<CxxAllocator<Rec>>>) -> usize {
    let _a0 = _a0.const_cast();
    return (((-1_i32 as usize) as usize).wrapping_div(2_usize) as u64).wrapping_div(4usize as u64)
        as usize;
}
pub fn allocator_max_size_12(_a0: LvalueRef<Const<CxxAllocator<Ptr<Rec>>>>) -> usize {
    let _a0 = _a0.const_cast();
    return (((-1_i32 as usize) as usize).wrapping_div(2_usize) as u64).wrapping_div(8usize as u64)
        as usize;
}
pub fn allocator_max_size_13(_a0: LvalueRef<Const<CxxAllocator<Ptr<Rec>>>>) -> usize {
    let _a0 = _a0.const_cast();
    return (((-1_i32 as usize) as usize).wrapping_div(2_usize) as u64).wrapping_div(8usize as u64)
        as usize;
}
pub fn allocator_construct_14(
    _a0: LvalueRef<CxxAllocator<Ptr<Rec>>>,
    mut object: Ptr<Ptr<Rec>>,
    args: LvalueRef<Rec>,
) {
    let _a0 = _a0.as_pointer();
    let args = args.as_pointer();
    {
        let __p = ((object).to_any()).reinterpret_cast::<Ptr<Rec>>();
        (__p.clone()).write(((args).clone()).bind_lvalue().as_pointer());
        __p
    };
}
pub fn allocator_construct_15(
    _a0: LvalueRef<CxxAllocator<Ptr<Rec>>>,
    mut object: Ptr<Ptr<Rec>>,
    args: LvalueRef<Const<Rec>>,
) {
    let _a0 = _a0.as_pointer();
    let args = args.const_cast();
    {
        let __p = ((object).to_any()).reinterpret_cast::<Ptr<Rec>>();
        (__p.clone()).write(((args).clone()).bind_lvalue_const().const_cast());
        __p
    };
}
pub fn allocator_construct_16(
    _a0: LvalueRef<CxxAllocator<Rec>>,
    mut object: Ptr<Rec>,
    args: LvalueRef<Const<Rec>>,
) {
    let _a0 = _a0.as_pointer();
    let args = args.const_cast();
    {
        let __p = ((object).to_any()).reinterpret_cast::<Rec>();
        (__p.clone()).write(*args.upgrade().deref());
        __p
    };
}
pub fn allocator_construct_17(
    _a0: LvalueRef<CxxAllocator<Ptr<Rec>>>,
    mut object: Ptr<Ptr<Rec>>,
    args: RvalueRef<Ptr<Rec>>,
) {
    let _a0 = _a0.as_pointer();
    let args = args.as_pointer();
    {
        let __p = ((object).to_any()).reinterpret_cast::<Ptr<Rec>>();
        (__p.clone()).write((*args.upgrade().deref()).clone());
        __p
    };
}
pub fn allocator_construct_18(
    _a0: LvalueRef<CxxAllocator<Ptr<Rec>>>,
    mut object: Ptr<Ptr<Rec>>,
    args: RvalueRef<Ptr<Rec>>,
) {
    let _a0 = _a0.as_pointer();
    let args = args.as_pointer();
    {
        let __p = ((object).to_any()).reinterpret_cast::<Ptr<Rec>>();
        (__p.clone()).write((*args.upgrade().deref()).clone());
        __p
    };
}
pub fn allocator_construct_19(
    _a0: LvalueRef<CxxAllocator<Rec>>,
    mut object: Ptr<Rec>,
    args: RvalueRef<Rec>,
) {
    let _a0 = _a0.as_pointer();
    let args = args.as_pointer();
    {
        let __p = ((object).to_any()).reinterpret_cast::<Rec>();
        (__p.clone()).write(*args.upgrade().deref());
        __p
    };
}
pub fn allocator_destroy_20(_a0: LvalueRef<CxxAllocator<Rec>>, mut object: Ptr<Rec>) {
    let _a0 = _a0.as_pointer();
}
pub fn allocator_destroy_21(_a0: LvalueRef<CxxAllocator<Ptr<Rec>>>, mut object: Ptr<Ptr<Rec>>) {
    let _a0 = _a0.as_pointer();
}
pub fn allocator_destroy_22(_a0: LvalueRef<CxxAllocator<Ptr<Rec>>>, mut object: Ptr<Ptr<Rec>>) {
    let _a0 = _a0.as_pointer();
}
pub fn vector_rbegin_6(
    self_: LvalueRef<CxxVector<Rec>>,
) -> std_reverse_iterator___gnu_cxx___normal_iterator_Rec_ptr__std_vector_Rec__std_allocator_Rec____
{
    let self_ = self_.as_pointer();
    {
        temporary!(__tmp_14: Value<RandomAccessIterator<Rec> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        return {
            let __v: Value<std_reverse_iterator___gnu_cxx___normal_iterator_Rec_ptr__std_vector_Rec__std_allocator_Rec____ > = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std_reverse_iterator___gnu_cxx___normal_iterator_Rec_ptr__std_vector_Rec__std_allocator_Rec____::constructor_2(__v.as_pointer(), ParameterObject::bind(temporary!(__tmp_14 = Rc::new(RefCell::new(( *self_.upgrade().deref()  ).end() )))) ) ;
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        };
    };
}
pub fn vector_rend_7(
    self_: LvalueRef<CxxVector<Rec>>,
) -> std_reverse_iterator___gnu_cxx___normal_iterator_Rec_ptr__std_vector_Rec__std_allocator_Rec____
{
    let self_ = self_.as_pointer();
    {
        temporary!(__tmp_15: Value<RandomAccessIterator<Rec> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        return {
            let __v: Value<std_reverse_iterator___gnu_cxx___normal_iterator_Rec_ptr__std_vector_Rec__std_allocator_Rec____ > = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std_reverse_iterator___gnu_cxx___normal_iterator_Rec_ptr__std_vector_Rec__std_allocator_Rec____::constructor_2(__v.as_pointer(), ParameterObject::bind(temporary!(__tmp_15 = Rc::new(RefCell::new(( *self_.upgrade().deref()  ).begin() )))) ) ;
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        };
    };
}
pub fn vector_reserve_range_23(
    self_: LvalueRef<CxxVector<Ptr<Rec>>>,
    first: LvalueRef<Const<std_reverse_iterator___gnu_cxx___normal_iterator_Rec_ptr__std_vector_Rec__std_allocator_Rec____ >>,
    last: LvalueRef<Const<std_reverse_iterator___gnu_cxx___normal_iterator_Rec_ptr__std_vector_Rec__std_allocator_Rec____ >>,
    _a3: ForwardIteratorTag,
) {
    let self_ = self_.as_pointer();
    let first = first.const_cast();
    let last = last.const_cast();
    let _a3: Value<ForwardIteratorTag> = Rc::new(RefCell::new(_a3));
    CxxVector::reserve(
        ((self_).clone()).bind_lvalue(),
        ({ distance_24(first.read(), last.read()) }) as usize,
    );
}
pub fn vector_reserve_range_25(
    self_: LvalueRef<CxxVector<Ptr<Rec>>>,
    first: LvalueRef<Const<RandomAccessIterator<Rec>>>,
    last: LvalueRef<Const<RandomAccessIterator<Rec>>>,
    _a3: ForwardIteratorTag,
) {
    let self_ = self_.as_pointer();
    let first = first.const_cast();
    let last = last.const_cast();
    let _a3: Value<ForwardIteratorTag> = Rc::new(RefCell::new(_a3));
    {
        temporary!(__tmp_16: Value<RandomAccessIterator<Rec> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_17: Value<RandomAccessIterator<Rec> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        CxxVector::reserve(
            ((self_).clone()).bind_lvalue(),
            ({
                temporary!(
                    __tmp_16,
                    Constructor::construct(
                        __tmp_16.as_pointer(),
                        (((first).clone()).bind_lvalue_const(),)
                    )
                );
                temporary!(
                    __tmp_17,
                    Constructor::construct(
                        __tmp_17.as_pointer(),
                        (((last).clone()).bind_lvalue_const(),)
                    )
                );
                distance_26(
                    ParameterObject::bind(__tmp_16.as_pointer()),
                    ParameterObject::bind(__tmp_17.as_pointer()),
                )
            }) as usize,
        )
    };
}
pub fn vector_reserve_range_27(
    self_: LvalueRef<CxxVector<Ptr<Rec>>>,
    first: LvalueRef<Const<RandomAccessIterator<Rec>>>,
    last: LvalueRef<Const<RandomAccessIterator<Rec>>>,
    _a3: ForwardIteratorTag,
) {
    let self_ = self_.as_pointer();
    let first = first.const_cast();
    let last = last.const_cast();
    let _a3: Value<ForwardIteratorTag> = Rc::new(RefCell::new(_a3));
    {
        temporary!(__tmp_18: Value<RandomAccessIterator<Rec> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_19: Value<RandomAccessIterator<Rec> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        CxxVector::reserve(
            ((self_).clone()).bind_lvalue(),
            ({
                temporary!(
                    __tmp_18,
                    Constructor::construct(
                        __tmp_18.as_pointer(),
                        (((first).clone()).bind_lvalue_const(),)
                    )
                );
                temporary!(
                    __tmp_19,
                    Constructor::construct(
                        __tmp_19.as_pointer(),
                        (((last).clone()).bind_lvalue_const(),)
                    )
                );
                distance_28(
                    ParameterObject::bind(__tmp_18.as_pointer()),
                    ParameterObject::bind(__tmp_19.as_pointer()),
                )
            }) as usize,
        )
    };
}
pub fn vector_construct_values_3(
    __return: Ptr<CxxVector<Ptr<Rec>>>,
    first: ParameterObject<RandomAccessIterator<Rec>>,
    last: ParameterObject<RandomAccessIterator<Rec>>,
    allocator: LvalueRef<Const<CxxAllocator<Ptr<Rec>>>>,
) {
    let first = first.as_pointer();
    let last = last.as_pointer();
    let allocator = allocator.const_cast();
    object!(result, CxxVector<Ptr<Rec>>, |result| CxxVector::construct(
        result.clone(),
        (((allocator).clone()).bind_lvalue_const(),)
    ));
    {
        vector_reserve_range_25(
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
                (<LvalueRef<Rec>>::bind(
                    (Indirection::indirection(((first).clone()).bind_lvalue_const())).as_pointer(),
                ),),
            );
        }
        PrefixIncrement::prefix_increment(((first).clone()).bind_lvalue()).as_pointer();
    }
    CxxVector::construct(__return.clone(), ((result.as_pointer()).bind_rvalue(),));
    return;
}
pub fn vector_construct_values_4(
    __return: Ptr<CxxVector<Ptr<Rec>>>,
    first: ParameterObject<RandomAccessIterator<Rec>>,
    last: ParameterObject<RandomAccessIterator<Rec>>,
    allocator: LvalueRef<Const<CxxAllocator<Ptr<Rec>>>>,
) {
    let first = first.as_pointer();
    let last = last.as_pointer();
    let allocator = allocator.const_cast();
    object!(result, CxxVector<Ptr<Rec>>, |result| CxxVector::construct(
        result.clone(),
        (((allocator).clone()).bind_lvalue_const(),)
    ));
    {
        vector_reserve_range_27(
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
                (<LvalueRef<Const<Rec>>>::bind(
                    (Indirection::indirection(((first).clone()).bind_lvalue_const())).const_cast(),
                ),),
            );
        }
        PrefixIncrement::prefix_increment(((first).clone()).bind_lvalue()).as_pointer();
    }
    CxxVector::construct(__return.clone(), ((result.as_pointer()).bind_rvalue(),));
    return;
}
pub fn vector_assign_values_5(
    self_: LvalueRef<CxxVector<Ptr<Rec>>>,
    first : std_reverse_iterator___gnu_cxx___normal_iterator_Rec_ptr__std_vector_Rec__std_allocator_Rec____,
    last : std_reverse_iterator___gnu_cxx___normal_iterator_Rec_ptr__std_vector_Rec__std_allocator_Rec____,
) {
    let self_ = self_.as_pointer();
    let first : Value<std_reverse_iterator___gnu_cxx___normal_iterator_Rec_ptr__std_vector_Rec__std_allocator_Rec____ >  = Rc::new(RefCell::new(first)) ;
    let last : Value<std_reverse_iterator___gnu_cxx___normal_iterator_Rec_ptr__std_vector_Rec__std_allocator_Rec____ >  = Rc::new(RefCell::new(last)) ;
    CxxVector::clear(((self_).clone()).bind_lvalue());
    {
        vector_reserve_range_23(
            LvalueRef::bind((self_).clone()),
            LvalueRef::bind(first.as_pointer()),
            LvalueRef::bind(last.as_pointer()),
            ForwardIteratorTag,
        )
    };
    'loop_: while {
        operator_ne_1(
            LvalueRef::bind(first.as_pointer()),
            LvalueRef::bind(last.as_pointer()),
        )
    } {
        'for_body: {
            CxxVector::emplace_back(((self_ ).clone()).bind_lvalue(), (<LvalueRef<Rec >>::bind((  { std_reverse_iterator___gnu_cxx___normal_iterator_Rec_ptr__std_vector_Rec__std_allocator_Rec____ :: operator_deref ( LvalueRef::bind(first .as_pointer() ) , ) }   ).as_pointer() ),)) ;
        }
        std_reverse_iterator___gnu_cxx___normal_iterator_Rec_ptr__std_vector_Rec__std_allocator_Rec____ :: operator_inc_8 ( LvalueRef::bind(first .as_pointer() ) , ) ;
    }
}
pub fn distance_between_29(
    first : std_reverse_iterator___gnu_cxx___normal_iterator_Rec_ptr__std_vector_Rec__std_allocator_Rec____,
    last : std_reverse_iterator___gnu_cxx___normal_iterator_Rec_ptr__std_vector_Rec__std_allocator_Rec____,
    _a2: RandomAccessIteratorTag,
) -> isize {
    let first : Value<std_reverse_iterator___gnu_cxx___normal_iterator_Rec_ptr__std_vector_Rec__std_allocator_Rec____ >  = Rc::new(RefCell::new(first)) ;
    let last : Value<std_reverse_iterator___gnu_cxx___normal_iterator_Rec_ptr__std_vector_Rec__std_allocator_Rec____ >  = Rc::new(RefCell::new(last)) ;
    let _a2: Value<RandomAccessIteratorTag> = Rc::new(RefCell::new(_a2));
    return {
        operator_sub_2(
            LvalueRef::bind(last.as_pointer()),
            LvalueRef::bind(first.as_pointer()),
        )
    };
}
pub fn distance_between_30(
    first: ParameterObject<RandomAccessIterator<Rec>>,
    last: ParameterObject<RandomAccessIterator<Rec>>,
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
pub fn distance_between_31(
    first: ParameterObject<RandomAccessIterator<Rec>>,
    last: ParameterObject<RandomAccessIterator<Rec>>,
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
pub fn distance_24(
    mut first : std_reverse_iterator___gnu_cxx___normal_iterator_Rec_ptr__std_vector_Rec__std_allocator_Rec____,
    mut last : std_reverse_iterator___gnu_cxx___normal_iterator_Rec_ptr__std_vector_Rec__std_allocator_Rec____,
) -> isize {
    return { distance_between_29(first, last, RandomAccessIteratorTag) };
}
pub fn distance_26(
    first: ParameterObject<RandomAccessIterator<Rec>>,
    last: ParameterObject<RandomAccessIterator<Rec>>,
) -> isize {
    let first = first.as_pointer();
    let last = last.as_pointer();
    {
        temporary!(__tmp_20: Value<RandomAccessIterator<Rec> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_21: Value<RandomAccessIterator<Rec> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        return {
            temporary!(
                __tmp_20,
                Constructor::construct(
                    __tmp_20.as_pointer(),
                    (((first).clone()).bind_lvalue_const(),)
                )
            );
            temporary!(
                __tmp_21,
                Constructor::construct(
                    __tmp_21.as_pointer(),
                    (((last).clone()).bind_lvalue_const(),)
                )
            );
            distance_between_30(
                ParameterObject::bind(__tmp_20.as_pointer()),
                ParameterObject::bind(__tmp_21.as_pointer()),
                RandomAccessIteratorTag,
            )
        };
    };
}
pub fn distance_28(
    first: ParameterObject<RandomAccessIterator<Rec>>,
    last: ParameterObject<RandomAccessIterator<Rec>>,
) -> isize {
    let first = first.as_pointer();
    let last = last.as_pointer();
    {
        temporary!(__tmp_22: Value<RandomAccessIterator<Rec> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_23: Value<RandomAccessIterator<Rec> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        return {
            temporary!(
                __tmp_22,
                Constructor::construct(
                    __tmp_22.as_pointer(),
                    (((first).clone()).bind_lvalue_const(),)
                )
            );
            temporary!(
                __tmp_23,
                Constructor::construct(
                    __tmp_23.as_pointer(),
                    (((last).clone()).bind_lvalue_const(),)
                )
            );
            distance_between_31(
                ParameterObject::bind(__tmp_22.as_pointer()),
                ParameterObject::bind(__tmp_23.as_pointer()),
                RandomAccessIteratorTag,
            )
        };
    };
}
impl Constructor<(LvalueRef<Const<Self>>,)> for Rec {
    fn construct(__return: Ptr<Self>, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.const_cast();
        __return.write(args.read());
    }
}
impl ConversionFunction<Ptr<Self>> for Rec {
    fn convert(__return: Ptr<Ptr<Self>>, from: RvalueRef<Self>) {
        let from = from.as_pointer();
        __return.write(((from).clone()).bind_lvalue().as_pointer());
    }
}
impl Swappable for std_reverse_iterator___gnu_cxx___normal_iterator_Rec_ptr__std_vector_Rec__std_allocator_Rec____ { fn swap ( t: LvalueRef<Self >, u: LvalueRef<Self >, ) { let t = t.as_pointer(); let u = u.as_pointer(); swap(((t ).clone()).bind_lvalue(), ((u ).clone()).bind_lvalue()) ;
} }
impl Indirection<LvalueRef<Const<Self >>> for std_reverse_iterator___gnu_cxx___normal_iterator_Rec_ptr__std_vector_Rec__std_allocator_Rec____ { type IndirectionResult = LvalueRef<Rec >; fn indirection ( a: LvalueRef<Const<Self >>, ) -> LvalueRef<Rec > { let a = a.const_cast(); LvalueRef ::bind ( (  { Self :: operator_deref ( LvalueRef::bind((a ).clone()) , ) }   ).as_pointer() ) } }
impl PrefixIncrement<LvalueRef<Self >> for std_reverse_iterator___gnu_cxx___normal_iterator_Rec_ptr__std_vector_Rec__std_allocator_Rec____ { type PrefixIncrementResult = LvalueRef<Self >; fn prefix_increment ( a: LvalueRef<Self >, ) -> LvalueRef<Self > { let a = a.as_pointer(); LvalueRef ::bind ( (  { Self :: operator_inc_8 ( LvalueRef::bind((a ).clone()) , ) }   ).as_pointer() ) } }
impl PostfixIncrement<LvalueRef<Self >> for std_reverse_iterator___gnu_cxx___normal_iterator_Rec_ptr__std_vector_Rec__std_allocator_Rec____ { type PostfixIncrementResult = Self ; fn postfix_increment ( __return: Ptr< Self > , a: LvalueRef<Self >, ) { let a = a.as_pointer(); __return .write (   { Self :: operator_post_inc_9 ( LvalueRef::bind((a ).clone()) , 0 , ) }   ) ;
} }
impl Constructor<(RvalueRef<Self>,)> for Rec {
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        __return.write(args.read());
    }
}
impl Constructor<(LvalueRef<Const<Self >>,)> for std_reverse_iterator___gnu_cxx___normal_iterator_Rec_ptr__std_vector_Rec__std_allocator_Rec____ { fn construct ( __return: Ptr< Self > , __args: (LvalueRef<Const<Self >>,) ) { let (args,) = __args; let args = args.const_cast(); __return .write ( args.read() ) ;
} }
impl Cpp17EqualityComparable<Self , LvalueRef<Const<Self >>, LvalueRef<Const<Self >>> for std_reverse_iterator___gnu_cxx___normal_iterator_Rec_ptr__std_vector_Rec__std_allocator_Rec____ { type EqualResult = bool ; fn equal ( __return: Ptr< bool > , a: LvalueRef<Const<Self >>, b: LvalueRef<Const<Self >>, ) { let a = a.const_cast(); let b = b.const_cast(); __return .write (   { operator_eq_0 ( LvalueRef ::bind ( (a ).clone() ) , LvalueRef ::bind ( (b ).clone() ) , ) }   ) ;
} }
impl NotEqualComparable<Self , LvalueRef<Const<Self >>, LvalueRef<Const<Self >>> for std_reverse_iterator___gnu_cxx___normal_iterator_Rec_ptr__std_vector_Rec__std_allocator_Rec____ { type NotEqualResult = bool ; fn not_equal ( __return: Ptr< bool > , a: LvalueRef<Const<Self >>, b: LvalueRef<Const<Self >>, ) { let a = a.const_cast(); let b = b.const_cast(); __return .write (   { operator_ne_1 ( LvalueRef ::bind ( (a ).clone() ) , LvalueRef ::bind ( (b ).clone() ) , ) }   ) ;
} }
impl Constructor<(RvalueRef<Self >,)> for std_reverse_iterator___gnu_cxx___normal_iterator_Rec_ptr__std_vector_Rec__std_allocator_Rec____ { fn construct ( __return: Ptr< Self > , __args: (RvalueRef<Self >,) ) { let (args,) = __args; let args = args.as_pointer(); __return .write ( args.read() ) ;
} }
pub struct OrphanRuleMarker;
impl Cpp17EmplaceConstructible<CxxAllocator<Ptr<Rec>>, (LvalueRef<Rec>,), OrphanRuleMarker>
    for Ptr<Rec>
{
    fn emplace_construct(
        a: LvalueRef<CxxAllocator<Ptr<Rec>>>,
        p: Ptr<Ptr<Rec>>,
        __args: (LvalueRef<Rec>,),
    ) {
        let (args,) = __args;
        let a = a.as_pointer();
        let args = args.as_pointer();
        &({
            let __p = ((p).to_any()).reinterpret_cast::<Ptr<Rec>>();
            (__p.clone()).write(((args).clone()).bind_lvalue().as_pointer());
            __p
        });
    }
}
impl Cpp17EmplaceConstructible<CxxAllocator<Ptr<Rec>>, (LvalueRef<Const<Rec>>,), OrphanRuleMarker>
    for Ptr<Rec>
{
    fn emplace_construct(
        a: LvalueRef<CxxAllocator<Ptr<Rec>>>,
        p: Ptr<Ptr<Rec>>,
        __args: (LvalueRef<Const<Rec>>,),
    ) {
        let (args,) = __args;
        let a = a.as_pointer();
        let args = args.const_cast();
        &({
            let __p = ((p).to_any()).reinterpret_cast::<Ptr<Rec>>();
            (__p.clone()).write(((args).clone()).bind_lvalue_const().const_cast());
            __p
        });
    }
}
impl Constructor<(LvalueRef<Self>,)> for Rec {
    fn construct(__return: Ptr<Self>, __args: (LvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        __return.write(args.read());
    }
}
pub fn __cpp2rust_init_globals() {}
