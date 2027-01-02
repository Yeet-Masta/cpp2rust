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
pub struct std_reverse_iterator_const_int_ptr_ {
    #[offset(0)]
    #[byte_size(8)]
    base_: Ptr<i32>,
}
impl std_reverse_iterator_const_int_ptr_ {
    pub fn constructor_2(this: Ptr<Self>, mut base: Ptr<i32>) {
        field!(this, base_).write((base).clone());
    }
    pub fn operator_deref(this: LvalueRef<Const<Self>>) -> LvalueRef<Const<i32>> {
        let this = this.const_cast();
        let mut position: Ptr<i32> = field!(this, base_).cloned();
        position.prefix_dec();
        return LvalueRef::bind(position);
    }
    pub fn operator_sub(
        this: LvalueRef<Const<Self>>,
        mut n: isize,
    ) -> std_reverse_iterator_const_int_ptr_ {
        let this = this.const_cast();
        return {
            let __v: Value<std_reverse_iterator_const_int_ptr_> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std_reverse_iterator_const_int_ptr_::constructor_2(
                __v.as_pointer(),
                field!(this, base_).cloned().offset((n) as isize),
            );
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        };
    }
}
impl IteratorTraits for std_reverse_iterator_const_int_ptr_ {
    type DifferenceType = isize;
    type ValueType = i32;
    type Pointer = Ptr<i32>;
    type Reference = LvalueRef<Const<i32>>;
    type IteratorCategory = RandomAccessIteratorTag;
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_equal_to_int_ {}
impl std_equal_to_int_ {
    pub fn operator_call(
        this: LvalueRef<Const<Self>>,
        a: LvalueRef<Const<i32>>,
        b: LvalueRef<Const<i32>>,
    ) -> bool {
        let this = this.const_cast();
        let a = a.const_cast();
        let b = b.const_cast();
        return { a.read() } == { b.read() };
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
        return { a.read() } < { b.read() };
    }
}
pub fn cbegin_0(cont_: LvalueRef<Const<CxxInitializerList<i32>>>) -> Ptr<i32> {
    let cont_ = cont_.const_cast();
    {
        temporary!(__tmp_0: Value<CxxInitializerList<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        return {
            temporary!(__tmp_0 = Rc::new(RefCell::new((*cont_.upgrade().deref()).clone())));
            begin_1(ParameterObject::bind(__tmp_0.as_pointer()))
        };
    };
}
pub fn cend_2(cont_: LvalueRef<Const<CxxInitializerList<i32>>>) -> Ptr<i32> {
    let cont_ = cont_.const_cast();
    {
        temporary!(__tmp_1: Value<CxxInitializerList<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        return {
            temporary!(__tmp_1 = Rc::new(RefCell::new((*cont_.upgrade().deref()).clone())));
            end_3(ParameterObject::bind(__tmp_1.as_pointer()))
        };
    };
}
pub fn rbegin_4(
    il_: ParameterObject<CxxInitializerList<i32>>,
) -> std_reverse_iterator_const_int_ptr_ {
    let il_ = il_.as_pointer();
    return {
        let __v: Value<std_reverse_iterator_const_int_ptr_> =
            Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        std_reverse_iterator_const_int_ptr_::constructor_2(__v.as_pointer(), {
            (*il_.upgrade().deref()).end()
        });
        Rc::try_unwrap(__v).ok().unwrap().into_inner()
    };
}
pub fn rend_5(
    il_: ParameterObject<CxxInitializerList<i32>>,
) -> std_reverse_iterator_const_int_ptr_ {
    let il_ = il_.as_pointer();
    return {
        let __v: Value<std_reverse_iterator_const_int_ptr_> =
            Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        std_reverse_iterator_const_int_ptr_::constructor_2(__v.as_pointer(), {
            (*il_.upgrade().deref()).begin()
        });
        Rc::try_unwrap(__v).ok().unwrap().into_inner()
    };
}
pub fn size_6(cont_: LvalueRef<Const<CxxInitializerList<i32>>>) -> usize {
    let cont_ = cont_.const_cast();
    return (*cont_.upgrade().deref()).size();
}
pub fn empty_7(il_: ParameterObject<CxxInitializerList<i32>>) -> bool {
    let il_ = il_.as_pointer();
    return (*il_.upgrade().deref()).size() == 0_usize;
}
pub fn data_8(il_: ParameterObject<CxxInitializerList<i32>>) -> Ptr<i32> {
    let il_ = il_.as_pointer();
    return { (*il_.upgrade().deref()).begin() };
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_execution_sequenced_policy {}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_execution_parallel_policy {}
thread_local!(
    pub static seq_9: Value<std_execution_sequenced_policy> =
        Rc::new(RefCell::new(<std_execution_sequenced_policy>::default()));
);
thread_local!(
    pub static par_10: Value<std_execution_parallel_policy> =
        Rc::new(RefCell::new(<std_execution_parallel_policy>::default()));
);
pub fn minmax_element_11(
    __return: Ptr<(
        Value<RandomAccessIterator<i32>>,
        Value<RandomAccessIterator<i32>>,
    )>,
    _a0: LvalueRef<Const<std_execution_parallel_policy>>,
    args_1: RvalueRef<RandomAccessIterator<i32>>,
    args_2: RvalueRef<RandomAccessIterator<i32>>,
    args_3: RvalueRef<std_less_int_>,
) {
    let _a0 = _a0.const_cast();
    let args_1 = args_1.as_pointer();
    let args_2 = args_2.as_pointer();
    let args_3 = args_3.as_pointer();
    {
        temporary!(__tmp_2: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_3: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(
                __tmp_2,
                Constructor::construct(__tmp_2.as_pointer(), (((args_1).clone()).bind_rvalue(),))
            );
            temporary!(
                __tmp_3,
                Constructor::construct(__tmp_3.as_pointer(), (((args_2).clone()).bind_rvalue(),))
            );
            minmax_element_12(
                __return.clone(),
                ParameterObject::bind(__tmp_2.as_pointer()),
                ParameterObject::bind(__tmp_3.as_pointer()),
                { *args_3.upgrade().deref() },
            )
        }
    };
    return;
}
pub fn mismatch_13(
    __return: Ptr<(
        Value<RandomAccessIterator<i32>>,
        Value<RandomAccessIterator<i32>>,
    )>,
    _a0: LvalueRef<Const<std_execution_sequenced_policy>>,
    args_1: RvalueRef<RandomAccessIterator<i32>>,
    args_2: RvalueRef<RandomAccessIterator<i32>>,
    args_3: RvalueRef<RandomAccessIterator<i32>>,
    args_4: RvalueRef<RandomAccessIterator<i32>>,
    args_5: RvalueRef<std_equal_to_int_>,
) {
    let _a0 = _a0.const_cast();
    let args_1 = args_1.as_pointer();
    let args_2 = args_2.as_pointer();
    let args_3 = args_3.as_pointer();
    let args_4 = args_4.as_pointer();
    let args_5 = args_5.as_pointer();
    {
        temporary!(__tmp_4: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_5: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_6: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_7: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(
                __tmp_4,
                Constructor::construct(__tmp_4.as_pointer(), (((args_1).clone()).bind_rvalue(),))
            );
            temporary!(
                __tmp_5,
                Constructor::construct(__tmp_5.as_pointer(), (((args_2).clone()).bind_rvalue(),))
            );
            temporary!(
                __tmp_6,
                Constructor::construct(__tmp_6.as_pointer(), (((args_3).clone()).bind_rvalue(),))
            );
            temporary!(
                __tmp_7,
                Constructor::construct(__tmp_7.as_pointer(), (((args_4).clone()).bind_rvalue(),))
            );
            mismatch_14(
                __return.clone(),
                ParameterObject::bind(__tmp_4.as_pointer()),
                ParameterObject::bind(__tmp_5.as_pointer()),
                ParameterObject::bind(__tmp_6.as_pointer()),
                ParameterObject::bind(__tmp_7.as_pointer()),
                { *args_5.upgrade().deref() },
            )
        }
    };
    return;
}
pub fn set_intersection_15(
    __return: Ptr<RandomAccessIterator<i32>>,
    _a0: LvalueRef<Const<std_execution_parallel_policy>>,
    args_1: RvalueRef<RandomAccessIterator<i32>>,
    args_2: RvalueRef<RandomAccessIterator<i32>>,
    args_3: RvalueRef<RandomAccessIterator<i32>>,
    args_4: RvalueRef<RandomAccessIterator<i32>>,
    args_5: RvalueRef<RandomAccessIterator<i32>>,
    args_6: RvalueRef<std_less_int_>,
) {
    let _a0 = _a0.const_cast();
    let args_1 = args_1.as_pointer();
    let args_2 = args_2.as_pointer();
    let args_3 = args_3.as_pointer();
    let args_4 = args_4.as_pointer();
    let args_5 = args_5.as_pointer();
    let args_6 = args_6.as_pointer();
    {
        temporary!(__tmp_8: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_9: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_10: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_11: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_12: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(
                __tmp_8,
                Constructor::construct(__tmp_8.as_pointer(), (((args_1).clone()).bind_rvalue(),))
            );
            temporary!(
                __tmp_9,
                Constructor::construct(__tmp_9.as_pointer(), (((args_2).clone()).bind_rvalue(),))
            );
            temporary!(
                __tmp_10,
                Constructor::construct(__tmp_10.as_pointer(), (((args_3).clone()).bind_rvalue(),))
            );
            temporary!(
                __tmp_11,
                Constructor::construct(__tmp_11.as_pointer(), (((args_4).clone()).bind_rvalue(),))
            );
            temporary!(
                __tmp_12,
                Constructor::construct(__tmp_12.as_pointer(), (((args_5).clone()).bind_rvalue(),))
            );
            set_intersection_16(
                __return.clone(),
                ParameterObject::bind(__tmp_8.as_pointer()),
                ParameterObject::bind(__tmp_9.as_pointer()),
                ParameterObject::bind(__tmp_10.as_pointer()),
                ParameterObject::bind(__tmp_11.as_pointer()),
                ParameterObject::bind(__tmp_12.as_pointer()),
                { *args_6.upgrade().deref() },
            )
        }
    };
    return;
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    object!(mut a, CxxVector<i32>, |a| CxxVector::construct(
        a,
        (((Rc::new(RefCell::new(CxxInitializerList::new(
            (Rc::new(RefCell::new(Box::<[_]>::from([1, 2, 3, 4,])))).decay(),
            4
        ))))
        .as_pointer())
        .bind_parameter_object(),)
    ));
    object!(mut b, CxxVector<i32>, |b| CxxVector::construct(
        b,
        (((Rc::new(RefCell::new(CxxInitializerList::new(
            (Rc::new(RefCell::new(Box::<[_]>::from([1, 2, 4, 4, 5,])))).decay(),
            5
        ))))
        .as_pointer())
        .bind_parameter_object(),)
    ));
    object!(mut o, CxxVector<i32>, |o| CxxVector::construct(
        o,
        (8_usize,)
    ));
    object!(
        p,
        (
            Value<RandomAccessIterator<i32>>,
            Value<RandomAccessIterator<i32>>
        ),
        |p| {
            temporary!(__tmp_13: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_14: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_15: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_16: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                temporary!(__tmp_13 = Rc::new(RefCell::new((a).begin())));
                temporary!(__tmp_14 = Rc::new(RefCell::new((a).end())));
                temporary!(__tmp_15 = Rc::new(RefCell::new((b).begin())));
                temporary!(__tmp_16 = Rc::new(RefCell::new((b).end())));
                mismatch_14(
                    p.clone(),
                    ParameterObject::bind(__tmp_13.as_pointer()),
                    ParameterObject::bind(__tmp_14.as_pointer()),
                    ParameterObject::bind(__tmp_15.as_pointer()),
                    ParameterObject::bind(__tmp_16.as_pointer()),
                    <std_equal_to_int_>::default(),
                )
            }
        }
    );
    {
        match (
            {
                let mut __tmp_18 = {
                    (Indirection::indirection(
                        ({ (*p.borrow()).0.as_pointer() }).bind_lvalue_const(),
                    ))
                    .as_pointer()
                    .read()
                };
                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(__tmp_18));
                libcc2rs::cout()
            },
            {
                (Indirection::indirection(({ (*p.borrow()).1.as_pointer() }).bind_lvalue_const()))
                    .as_pointer()
                    .read()
            },
        ) {
            (__tmp_17, mut __tmp_19) => {
                __tmp_17.with_mut(|__v: &mut Stream| __v.put(__tmp_19));
            }
        };
        {
            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put('\n' as i8));
        }
    };
    object!(
        q,
        (
            Value<RandomAccessIterator<i32>>,
            Value<RandomAccessIterator<i32>>
        ),
        |q| {
            temporary!(__tmp_20: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_21: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_22: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_23: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_24: Value<std_equal_to_int_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                temporary!(__tmp_20 = Rc::new(RefCell::new((a).begin())));
                temporary!(__tmp_21 = Rc::new(RefCell::new((a).end())));
                temporary!(__tmp_22 = Rc::new(RefCell::new((b).begin())));
                temporary!(__tmp_23 = Rc::new(RefCell::new((b).end())));
                temporary!(__tmp_24 = Rc::new(RefCell::new(<std_equal_to_int_>::default())));
                mismatch_13(
                    q.clone(),
                    LvalueRef::bind(seq_9.with(|v| v.as_pointer())),
                    RvalueRef::bind(__tmp_20.as_pointer()),
                    RvalueRef::bind(__tmp_21.as_pointer()),
                    RvalueRef::bind(__tmp_22.as_pointer()),
                    RvalueRef::bind(__tmp_23.as_pointer()),
                    RvalueRef::bind(__tmp_24.as_pointer()),
                )
            }
        }
    );
    {
        match (
            {
                let mut __tmp_26 = {
                    (Indirection::indirection(
                        ({ (*q.borrow()).0.as_pointer() }).bind_lvalue_const(),
                    ))
                    .as_pointer()
                    .read()
                };
                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(__tmp_26));
                libcc2rs::cout()
            },
            {
                (Indirection::indirection(({ (*q.borrow()).1.as_pointer() }).bind_lvalue_const()))
                    .as_pointer()
                    .read()
            },
        ) {
            (__tmp_25, mut __tmp_27) => {
                __tmp_25.with_mut(|__v: &mut Stream| __v.put(__tmp_27));
            }
        };
        {
            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put('\n' as i8));
        }
    };
    object!(e, RandomAccessIterator<i32>, |e| {
        temporary!(__tmp_28: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_29: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_30: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_31: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_32: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_33: Value<std_less_int_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(__tmp_28 = Rc::new(RefCell::new((a).begin())));
            temporary!(__tmp_29 = Rc::new(RefCell::new((a).end())));
            temporary!(__tmp_30 = Rc::new(RefCell::new((b).begin())));
            temporary!(__tmp_31 = Rc::new(RefCell::new((b).end())));
            temporary!(__tmp_32 = Rc::new(RefCell::new((o).begin())));
            temporary!(__tmp_33 = Rc::new(RefCell::new(<std_less_int_>::default())));
            set_intersection_15(
                e.clone(),
                LvalueRef::bind(par_10.with(|v| v.as_pointer())),
                RvalueRef::bind(__tmp_28.as_pointer()),
                RvalueRef::bind(__tmp_29.as_pointer()),
                RvalueRef::bind(__tmp_30.as_pointer()),
                RvalueRef::bind(__tmp_31.as_pointer()),
                RvalueRef::bind(__tmp_32.as_pointer()),
                RvalueRef::bind(__tmp_33.as_pointer()),
            )
        }
    });
    {
        match (
            match (
                {
                    let mut __tmp_36 = {
                        (match ((Rc::new(RefCell::new((o).begin()))).as_pointer(),) {
                            (__tmp_37,) => {
                                let __r: Value<isize> = Rc::new(RefCell::new(0));
                                Subtraction::subtraction(
                                    __r.as_pointer(),
                                    (e.as_pointer()).bind_lvalue_const(),
                                    ((__tmp_37).clone()).bind_lvalue_const(),
                                );
                                __r.as_pointer().read()
                            }
                        }) as i64
                    };
                    libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(__tmp_36));
                    libcc2rs::cout()
                },
                { (o).element(0_usize).read() },
            ) {
                (__tmp_35, mut __tmp_38) => {
                    __tmp_35.with_mut(|__v: &mut Stream| __v.put(__tmp_38));
                    (__tmp_35).clone()
                }
            },
            { (o).element(2_usize).read() },
        ) {
            (__tmp_34, mut __tmp_39) => {
                __tmp_34.with_mut(|__v: &mut Stream| __v.put(__tmp_39));
            }
        };
        {
            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put('\n' as i8));
        }
    };
    object!(
        m,
        (
            Value<RandomAccessIterator<i32>>,
            Value<RandomAccessIterator<i32>>
        ),
        |m| {
            temporary!(__tmp_40: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_41: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_42: Value<std_less_int_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                temporary!(__tmp_40 = Rc::new(RefCell::new((a).begin())));
                temporary!(__tmp_41 = Rc::new(RefCell::new((a).end())));
                temporary!(__tmp_42 = Rc::new(RefCell::new(<std_less_int_>::default())));
                minmax_element_11(
                    m.clone(),
                    LvalueRef::bind(par_10.with(|v| v.as_pointer())),
                    RvalueRef::bind(__tmp_40.as_pointer()),
                    RvalueRef::bind(__tmp_41.as_pointer()),
                    RvalueRef::bind(__tmp_42.as_pointer()),
                )
            }
        }
    );
    {
        match (
            {
                let mut __tmp_44 = {
                    (Indirection::indirection(
                        ({ (*m.borrow()).0.as_pointer() }).bind_lvalue_const(),
                    ))
                    .as_pointer()
                    .read()
                };
                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(__tmp_44));
                libcc2rs::cout()
            },
            {
                (Indirection::indirection(({ (*m.borrow()).1.as_pointer() }).bind_lvalue_const()))
                    .as_pointer()
                    .read()
            },
        ) {
            (__tmp_43, mut __tmp_45) => {
                __tmp_43.with_mut(|__v: &mut Stream| __v.put(__tmp_45));
            }
        };
        {
            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put('\n' as i8));
        }
    };
    temporary!(__tmp_46: Value<Box<[ i32 ]> > = Rc::new(RefCell::new((0..3).map(|_| ZeroInitialization::zero_init()).collect())));
    let il: Value<CxxInitializerList<i32>> = Rc::new(RefCell::new(CxxInitializerList::new(
        temporary!(__tmp_46 = Rc::new(RefCell::new(Box::<[_]>::from([5, 6, 7,])))).decay(),
        3,
    )));
    {
        temporary!(__tmp_54: Value<CxxInitializerList<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_57: Value<CxxInitializerList<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_56: Value<std_reverse_iterator_const_int_ptr_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_60: Value<CxxInitializerList<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_62: Value<CxxInitializerList<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            match (
                match (
                    match (
                        match (
                            match (
                                {
                                    let mut __tmp_52 =
                                        { ({ cbegin_0(LvalueRef::bind(il.as_pointer())) }).read() };
                                    libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(__tmp_52));
                                    libcc2rs::cout()
                                },
                                {
                                    (({ cend_2(LvalueRef::bind(il.as_pointer())) })
                                        - ({
                                            temporary!(
                                                __tmp_54 =
                                                    Rc::new(RefCell::new((*il.borrow()).clone()))
                                            );
                                            begin_1(ParameterObject::bind(__tmp_54.as_pointer()))
                                        })) as i64
                                },
                            ) {
                                (__tmp_51, mut __tmp_53) => {
                                    __tmp_51.with_mut(|__v: &mut Stream| __v.put(__tmp_53));
                                    (__tmp_51).clone()
                                }
                            },
                            {
                                ({
                                    std_reverse_iterator_const_int_ptr_::operator_deref(
                                        LvalueRef::bind(temporary!(
                                            __tmp_56 = Rc::new(RefCell::new({
                                                temporary!(
                                                    __tmp_57 = Rc::new(RefCell::new(
                                                        (*il.borrow()).clone()
                                                    ))
                                                );
                                                rbegin_17(ParameterObject::bind(
                                                    __tmp_57.as_pointer(),
                                                ))
                                            }))
                                        )),
                                    )
                                })
                                .const_cast()
                                .read()
                            },
                        ) {
                            (__tmp_50, mut __tmp_55) => {
                                __tmp_50.with_mut(|__v: &mut Stream| __v.put(__tmp_55));
                                (__tmp_50).clone()
                            }
                        },
                        { ({ size_6(LvalueRef::bind(il.as_pointer())) }) as u64 },
                    ) {
                        (__tmp_49, mut __tmp_58) => {
                            __tmp_49.with_mut(|__v: &mut Stream| __v.put(__tmp_58));
                            (__tmp_49).clone()
                        }
                    },
                    {
                        {
                            temporary!(__tmp_60 = Rc::new(RefCell::new((*il.borrow()).clone())));
                            empty_7(ParameterObject::bind(__tmp_60.as_pointer()))
                        }
                    },
                ) {
                    (__tmp_48, mut __tmp_59) => {
                        __tmp_48.with_mut(|__v: &mut Stream| __v.put(__tmp_59));
                        (__tmp_48).clone()
                    }
                },
                {
                    ({
                        temporary!(__tmp_62 = Rc::new(RefCell::new((*il.borrow()).clone())));
                        data_8(ParameterObject::bind(__tmp_62.as_pointer()))
                    })
                    .read()
                },
            ) {
                (__tmp_47, mut __tmp_61) => {
                    __tmp_47.with_mut(|__v: &mut Stream| __v.put(__tmp_61));
                }
            };
            {
                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put('\n' as i8));
            }
        }
    };
    let cil: Ptr<CxxInitializerList<i32>> = il.as_pointer();
    {
        temporary!(__tmp_67: Value<std_reverse_iterator_const_int_ptr_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_70: Value<std_reverse_iterator_const_int_ptr_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_69: Value<std_reverse_iterator_const_int_ptr_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            match (
                match (
                    {
                        let mut __tmp_65 =
                            { ({ cbegin_0(LvalueRef::bind((cil).clone())) }).read() };
                        libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(__tmp_65));
                        libcc2rs::cout()
                    },
                    {
                        ({
                            std_reverse_iterator_const_int_ptr_::operator_deref(LvalueRef::bind(
                                temporary!(
                                    __tmp_67 = Rc::new(RefCell::new({
                                        crbegin_18(LvalueRef::bind((cil).clone()))
                                    }))
                                ),
                            ))
                        })
                        .const_cast()
                        .read()
                    },
                ) {
                    (__tmp_64, mut __tmp_66) => {
                        __tmp_64.with_mut(|__v: &mut Stream| __v.put(__tmp_66));
                        (__tmp_64).clone()
                    }
                },
                {
                    ({
                        std_reverse_iterator_const_int_ptr_::operator_deref(LvalueRef::bind(
                            temporary!(
                                __tmp_69 = Rc::new(RefCell::new({
                                    std_reverse_iterator_const_int_ptr_::operator_sub(
                                        LvalueRef::bind(temporary!(
                                            __tmp_70 = Rc::new(RefCell::new({
                                                crend_19(LvalueRef::bind((cil).clone()))
                                            }))
                                        )),
                                        1_isize,
                                    )
                                }))
                            ),
                        ))
                    })
                    .const_cast()
                    .read()
                },
            ) {
                (__tmp_63, mut __tmp_68) => {
                    __tmp_63.with_mut(|__v: &mut Stream| __v.put(__tmp_68));
                }
            };
            {
                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put('\n' as i8));
            }
        }
    };
    0
}
pub fn mismatch_14(
    __return: Ptr<(
        Value<RandomAccessIterator<i32>>,
        Value<RandomAccessIterator<i32>>,
    )>,
    first1: ParameterObject<RandomAccessIterator<i32>>,
    last1: ParameterObject<RandomAccessIterator<i32>>,
    first2: ParameterObject<RandomAccessIterator<i32>>,
    last2: ParameterObject<RandomAccessIterator<i32>>,
    pred: std_equal_to_int_,
) {
    let first1 = first1.as_pointer();
    let last1 = last1.as_pointer();
    let first2 = first2.as_pointer();
    let last2 = last2.as_pointer();
    let pred: Value<std_equal_to_int_> = Rc::new(RefCell::new(pred));
    'loop_: while (NotEqualComparable::is_not_equal(
        ((first1).clone()).bind_lvalue_const(),
        ((last1).clone()).bind_lvalue_const(),
    )) && (NotEqualComparable::is_not_equal(
        ((first2).clone()).bind_lvalue_const(),
        ((last2).clone()).bind_lvalue_const(),
    )) && ({
        std_equal_to_int_::operator_call(
            LvalueRef::bind(pred.as_pointer()),
            LvalueRef::bind(
                (Indirection::indirection(((first1).clone()).bind_lvalue_const())).as_pointer(),
            ),
            LvalueRef::bind(
                (Indirection::indirection(((first2).clone()).bind_lvalue_const())).as_pointer(),
            ),
        )
    }) {
        PrefixIncrement::prefix_increment(((first1).clone()).bind_lvalue()).as_pointer();
        PrefixIncrement::prefix_increment(((first2).clone()).bind_lvalue()).as_pointer();
    }
    __return.write((
        Rc::new(RefCell::new({ (*first1.upgrade().deref()).clone() })),
        Rc::new(RefCell::new({ (*first2.upgrade().deref()).clone() })),
    ));
    return;
}
pub fn set_intersection_16(
    __return: Ptr<RandomAccessIterator<i32>>,
    first1: ParameterObject<RandomAccessIterator<i32>>,
    last1: ParameterObject<RandomAccessIterator<i32>>,
    first2: ParameterObject<RandomAccessIterator<i32>>,
    last2: ParameterObject<RandomAccessIterator<i32>>,
    out: ParameterObject<RandomAccessIterator<i32>>,
    comp: std_less_int_,
) {
    let first1 = first1.as_pointer();
    let last1 = last1.as_pointer();
    let first2 = first2.as_pointer();
    let last2 = last2.as_pointer();
    let out = out.as_pointer();
    let comp: Value<std_less_int_> = Rc::new(RefCell::new(comp));
    'loop_: while (NotEqualComparable::is_not_equal(
        ((first1).clone()).bind_lvalue_const(),
        ((last1).clone()).bind_lvalue_const(),
    )) && (NotEqualComparable::is_not_equal(
        ((first2).clone()).bind_lvalue_const(),
        ((last2).clone()).bind_lvalue_const(),
    )) {
        if {
            std_less_int_::operator_call(
                LvalueRef::bind(comp.as_pointer()),
                LvalueRef::bind(
                    (Indirection::indirection(((first1).clone()).bind_lvalue_const())).as_pointer(),
                ),
                LvalueRef::bind(
                    (Indirection::indirection(((first2).clone()).bind_lvalue_const())).as_pointer(),
                ),
            )
        } {
            PrefixIncrement::prefix_increment(((first1).clone()).bind_lvalue()).as_pointer();
        } else if {
            std_less_int_::operator_call(
                LvalueRef::bind(comp.as_pointer()),
                LvalueRef::bind(
                    (Indirection::indirection(((first2).clone()).bind_lvalue_const())).as_pointer(),
                ),
                LvalueRef::bind(
                    (Indirection::indirection(((first1).clone()).bind_lvalue_const())).as_pointer(),
                ),
            )
        } {
            PrefixIncrement::prefix_increment(((first2).clone()).bind_lvalue()).as_pointer();
        } else {
            (Indirection::indirection(((out).clone()).bind_lvalue_const()))
                .as_pointer()
                .write(
                    (Indirection::indirection(((first1).clone()).bind_lvalue_const()))
                        .as_pointer()
                        .read(),
                );
            PrefixIncrement::prefix_increment(((out).clone()).bind_lvalue()).as_pointer();
            PrefixIncrement::prefix_increment(((first1).clone()).bind_lvalue()).as_pointer();
            PrefixIncrement::prefix_increment(((first2).clone()).bind_lvalue()).as_pointer();
        }
    }
    Constructor::construct(__return.clone(), (((out).clone()).bind_rvalue(),));
    return;
}
pub fn minmax_element_12(
    __return: Ptr<(
        Value<RandomAccessIterator<i32>>,
        Value<RandomAccessIterator<i32>>,
    )>,
    first: ParameterObject<RandomAccessIterator<i32>>,
    last: ParameterObject<RandomAccessIterator<i32>>,
    comp: std_less_int_,
) {
    let first = first.as_pointer();
    let last = last.as_pointer();
    let comp: Value<std_less_int_> = Rc::new(RefCell::new(comp));
    object!(
        low,
        RandomAccessIterator<i32>,
        |low| Constructor::construct(low.clone(), (((first).clone()).bind_lvalue_const(),))
    );
    object!(high, RandomAccessIterator<i32>, |high| {
        Constructor::construct(high.clone(), (((first).clone()).bind_lvalue_const(),))
    });
    if Cpp17EqualityComparable::is_equal(
        ((first).clone()).bind_lvalue_const(),
        ((last).clone()).bind_lvalue_const(),
    ) {
        __return.write((
            Rc::new(RefCell::new({ (*low.borrow()).clone() })),
            Rc::new(RefCell::new({ (*high.borrow()).clone() })),
        ));
        return;
    }
    PrefixIncrement::prefix_increment(((first).clone()).bind_lvalue()).as_pointer();
    if Cpp17EqualityComparable::is_equal(
        ((first).clone()).bind_lvalue_const(),
        ((last).clone()).bind_lvalue_const(),
    ) {
        __return.write((
            Rc::new(RefCell::new({ (*low.borrow()).clone() })),
            Rc::new(RefCell::new({ (*high.borrow()).clone() })),
        ));
        return;
    }
    if {
        std_less_int_::operator_call(
            LvalueRef::bind(comp.as_pointer()),
            LvalueRef::bind(
                (Indirection::indirection(((first).clone()).bind_lvalue_const())).as_pointer(),
            ),
            LvalueRef::bind(
                (Indirection::indirection((low.as_pointer()).bind_lvalue_const())).as_pointer(),
            ),
        )
    } {
        CopyAssignable::copy_assign(
            (low.as_pointer()).bind_lvalue(),
            ((first).clone()).bind_lvalue_const(),
        )
        .as_pointer();
    } else {
        CopyAssignable::copy_assign(
            (high.as_pointer()).bind_lvalue(),
            ((first).clone()).bind_lvalue_const(),
        )
        .as_pointer();
    }
    PrefixIncrement::prefix_increment(((first).clone()).bind_lvalue()).as_pointer();
    'loop_: while NotEqualComparable::is_not_equal(
        ((first).clone()).bind_lvalue_const(),
        ((last).clone()).bind_lvalue_const(),
    ) {
        'for_body: {
            object!(next, RandomAccessIterator<i32>, |next| {
                Constructor::construct(next.clone(), (((first).clone()).bind_lvalue_const(),))
            });
            PrefixIncrement::prefix_increment((next.as_pointer()).bind_lvalue()).as_pointer();
            if Cpp17EqualityComparable::is_equal(
                (next.as_pointer()).bind_lvalue_const(),
                ((last).clone()).bind_lvalue_const(),
            ) {
                if {
                    std_less_int_::operator_call(
                        LvalueRef::bind(comp.as_pointer()),
                        LvalueRef::bind(
                            (Indirection::indirection(((first).clone()).bind_lvalue_const()))
                                .as_pointer(),
                        ),
                        LvalueRef::bind(
                            (Indirection::indirection((low.as_pointer()).bind_lvalue_const()))
                                .as_pointer(),
                        ),
                    )
                } {
                    CopyAssignable::copy_assign(
                        (low.as_pointer()).bind_lvalue(),
                        ((first).clone()).bind_lvalue_const(),
                    )
                    .as_pointer();
                } else if !({
                    std_less_int_::operator_call(
                        LvalueRef::bind(comp.as_pointer()),
                        LvalueRef::bind(
                            (Indirection::indirection(((first).clone()).bind_lvalue_const()))
                                .as_pointer(),
                        ),
                        LvalueRef::bind(
                            (Indirection::indirection((high.as_pointer()).bind_lvalue_const()))
                                .as_pointer(),
                        ),
                    )
                }) {
                    CopyAssignable::copy_assign(
                        (high.as_pointer()).bind_lvalue(),
                        ((first).clone()).bind_lvalue_const(),
                    )
                    .as_pointer();
                }
                break 'loop_;
            }
            if {
                std_less_int_::operator_call(
                    LvalueRef::bind(comp.as_pointer()),
                    LvalueRef::bind(
                        (Indirection::indirection((next.as_pointer()).bind_lvalue_const()))
                            .as_pointer(),
                    ),
                    LvalueRef::bind(
                        (Indirection::indirection(((first).clone()).bind_lvalue_const()))
                            .as_pointer(),
                    ),
                )
            } {
                if {
                    std_less_int_::operator_call(
                        LvalueRef::bind(comp.as_pointer()),
                        LvalueRef::bind(
                            (Indirection::indirection((next.as_pointer()).bind_lvalue_const()))
                                .as_pointer(),
                        ),
                        LvalueRef::bind(
                            (Indirection::indirection((low.as_pointer()).bind_lvalue_const()))
                                .as_pointer(),
                        ),
                    )
                } {
                    CopyAssignable::copy_assign(
                        (low.as_pointer()).bind_lvalue(),
                        (next.as_pointer()).bind_lvalue_const(),
                    )
                    .as_pointer();
                }
                if !({
                    std_less_int_::operator_call(
                        LvalueRef::bind(comp.as_pointer()),
                        LvalueRef::bind(
                            (Indirection::indirection(((first).clone()).bind_lvalue_const()))
                                .as_pointer(),
                        ),
                        LvalueRef::bind(
                            (Indirection::indirection((high.as_pointer()).bind_lvalue_const()))
                                .as_pointer(),
                        ),
                    )
                }) {
                    CopyAssignable::copy_assign(
                        (high.as_pointer()).bind_lvalue(),
                        ((first).clone()).bind_lvalue_const(),
                    )
                    .as_pointer();
                }
            } else {
                if {
                    std_less_int_::operator_call(
                        LvalueRef::bind(comp.as_pointer()),
                        LvalueRef::bind(
                            (Indirection::indirection(((first).clone()).bind_lvalue_const()))
                                .as_pointer(),
                        ),
                        LvalueRef::bind(
                            (Indirection::indirection((low.as_pointer()).bind_lvalue_const()))
                                .as_pointer(),
                        ),
                    )
                } {
                    CopyAssignable::copy_assign(
                        (low.as_pointer()).bind_lvalue(),
                        ((first).clone()).bind_lvalue_const(),
                    )
                    .as_pointer();
                }
                if !({
                    std_less_int_::operator_call(
                        LvalueRef::bind(comp.as_pointer()),
                        LvalueRef::bind(
                            (Indirection::indirection((next.as_pointer()).bind_lvalue_const()))
                                .as_pointer(),
                        ),
                        LvalueRef::bind(
                            (Indirection::indirection((high.as_pointer()).bind_lvalue_const()))
                                .as_pointer(),
                        ),
                    )
                }) {
                    CopyAssignable::copy_assign(
                        (high.as_pointer()).bind_lvalue(),
                        (next.as_pointer()).bind_lvalue_const(),
                    )
                    .as_pointer();
                }
            }
            CopyAssignable::copy_assign(
                ((first).clone()).bind_lvalue(),
                (next.as_pointer()).bind_lvalue_const(),
            )
            .as_pointer();
        }
        PrefixIncrement::prefix_increment(((first).clone()).bind_lvalue()).as_pointer();
    }
    __return.write((
        Rc::new(RefCell::new({ (*low.borrow()).clone() })),
        Rc::new(RefCell::new({ (*high.borrow()).clone() })),
    ));
    return;
}
pub fn rbegin_17(
    list: ParameterObject<CxxInitializerList<i32>>,
) -> std_reverse_iterator_const_int_ptr_ {
    let list = list.as_pointer();
    return {
        let __v: Value<std_reverse_iterator_const_int_ptr_> =
            Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        std_reverse_iterator_const_int_ptr_::constructor_2(__v.as_pointer(), {
            (*list.upgrade().deref()).end()
        });
        Rc::try_unwrap(__v).ok().unwrap().into_inner()
    };
}
pub fn crbegin_18(
    c: LvalueRef<Const<CxxInitializerList<i32>>>,
) -> std_reverse_iterator_const_int_ptr_ {
    let c = c.const_cast();
    {
        temporary!(__tmp_71: Value<CxxInitializerList<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        return {
            temporary!(__tmp_71 = Rc::new(RefCell::new((*c.upgrade().deref()).clone())));
            rbegin_17(ParameterObject::bind(__tmp_71.as_pointer()))
        };
    };
}
pub fn begin_1(list: ParameterObject<CxxInitializerList<i32>>) -> Ptr<i32> {
    let list = list.as_pointer();
    return { (*list.upgrade().deref()).begin() };
}
pub fn end_3(list: ParameterObject<CxxInitializerList<i32>>) -> Ptr<i32> {
    let list = list.as_pointer();
    return { (*list.upgrade().deref()).end() };
}
pub fn rend_20(
    list: ParameterObject<CxxInitializerList<i32>>,
) -> std_reverse_iterator_const_int_ptr_ {
    let list = list.as_pointer();
    return {
        let __v: Value<std_reverse_iterator_const_int_ptr_> =
            Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        std_reverse_iterator_const_int_ptr_::constructor_2(__v.as_pointer(), {
            (*list.upgrade().deref()).begin()
        });
        Rc::try_unwrap(__v).ok().unwrap().into_inner()
    };
}
pub fn crend_19(
    c: LvalueRef<Const<CxxInitializerList<i32>>>,
) -> std_reverse_iterator_const_int_ptr_ {
    let c = c.const_cast();
    {
        temporary!(__tmp_72: Value<CxxInitializerList<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        return {
            temporary!(__tmp_72 = Rc::new(RefCell::new((*c.upgrade().deref()).clone())));
            rend_20(ParameterObject::bind(__tmp_72.as_pointer()))
        };
    };
}
pub fn allocator_allocate_21(
    self_: LvalueRef<CxxAllocator<i32>>,
    mut n: usize,
    mut _a2: AnyPtr,
) -> Ptr<i32> {
    let self_ = self_.as_pointer();
    return <CxxAllocator<i32> as Cpp17Allocator>::allocate(((self_).clone()).bind_lvalue(), n);
}
pub fn allocator_max_size_22(_a0: LvalueRef<Const<CxxAllocator<i32>>>) -> usize {
    let _a0 = _a0.const_cast();
    return (((-1_i32 as usize) as usize).wrapping_div(2_usize) as u64)
        .wrapping_div(::std::mem::size_of::<i32>() as u64) as usize;
}
pub fn allocator_construct_23(
    _a0: LvalueRef<CxxAllocator<i32>>,
    mut object: Ptr<i32>,
    args: LvalueRef<Const<i32>>,
) {
    let _a0 = _a0.as_pointer();
    let args = args.const_cast();
    {
        let __p = ((object).to_any()).reinterpret_cast::<i32>();
        (__p.clone()).write(args.read());
        __p
    };
}
pub fn allocator_construct_24(_a0: LvalueRef<CxxAllocator<i32>>, mut object: Ptr<i32>) {
    let _a0 = _a0.as_pointer();
    {
        let __p = ((object).to_any()).reinterpret_cast::<i32>();
        (__p.clone()).write(0_i32);
        __p
    };
}
pub fn allocator_construct_25(
    _a0: LvalueRef<CxxAllocator<i32>>,
    mut object: Ptr<i32>,
    args: RvalueRef<i32>,
) {
    let _a0 = _a0.as_pointer();
    let args = args.as_pointer();
    {
        let __p = ((object).to_any()).reinterpret_cast::<i32>();
        (__p.clone()).write(args.read());
        __p
    };
}
pub fn allocator_destroy_26(_a0: LvalueRef<CxxAllocator<i32>>, mut object: Ptr<i32>) {
    let _a0 = _a0.as_pointer();
}
pub fn __cpp2rust_init_globals() {
    let _ = seq_9.with(|_| ());
    let _ = par_10.with(|_| ());
}
