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
#[byte_size(1)]
pub struct std_default_delete_int_ {}
impl std_default_delete_int_ {
    pub fn operator_call(this: LvalueRef<Const<Self>>, mut p: Ptr<i32>) {
        let this = this.const_cast();
        const _: () = assert!(true, "!is_void<T>::value");;
        const _: () = assert!(::std::mem::size_of::<i32>() > 0_usize, "sizeof(T) > 0");;
        p.delete();
    }
}
impl std___unique_ptr_data_int_ptr__std_default_delete_int___true_ {
    pub fn constructor_4_1(
        this: Ptr<Self>,
        mut p: Ptr<i32>,
        _a1: LvalueRef<std___unique_ptr_data_int_ptr__std_default_delete_int___true_>,
        _a2: TrueType,
    ) {
        let _a1 = _a1.as_pointer();
        let _a2: Value<TrueType> = Rc::new(RefCell::new(_a2));
        field!(this, pointer_).write((p).clone());
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std___unique_ptr_data_int_ptr__std_default_delete_int___true_ {
    #[offset(0)]
    #[byte_size(8)]
    pub pointer_: Ptr<i32>,
}
impl std___unique_ptr_data_int_ptr__std_default_delete_int___true_ {
    pub fn constructor_2(this: Ptr<Self>, mut p: Ptr<i32>) {
        field!(this, pointer_).write((p).clone());
    }
    pub fn __destroy(this: LvalueRef<Self>, mut p: Ptr<i32>) {
        let this = this.as_pointer();
        let deleter: Value<std_default_delete_int_> =
            Rc::new(RefCell::new(<std_default_delete_int_>::default()));
        std_default_delete_int_::operator_call(LvalueRef::bind(deleter.as_pointer()), (p).clone());
    }
    pub fn __reset(this: LvalueRef<Self>, mut p: Ptr<i32>) {
        let this = this.as_pointer();
        let mut old: Ptr<i32> = field!(this, pointer_).cloned();
        field!(this, pointer_).write((p).clone());
        if !((old).is_null()) {
            {
                std___unique_ptr_data_int_ptr__std_default_delete_int___true_::__destroy(
                    LvalueRef::bind(this.clone()),
                    (old).clone(),
                )
            };
        }
    }
    pub fn __assign_8_int_ptr_struct_std_default_delete_int__1(
        this: LvalueRef<Self>,
        mut p: Ptr<i32>,
        _a1: LvalueRef<std___unique_ptr_data_int_ptr__std_default_delete_int___true_>,
    ) {
        let this = this.as_pointer();
        let _a1 = _a1.as_pointer();
        {
            std___unique_ptr_data_int_ptr__std_default_delete_int___true_::__reset(
                LvalueRef::bind(this.clone()),
                (p).clone(),
            )
        };
    }
}
impl std_unique_ptr_int__std_default_delete_int__ {
    pub fn constructor_3_1(this: Ptr<Self>, mut p: Ptr<i32>) {
        std___unique_ptr_data_int_ptr__std_default_delete_int___true_::constructor_2(
            field_ptr!(this, data_),
            (p).clone(),
        );
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
#[byte_size(8)]
pub struct std_unique_ptr_int__std_default_delete_int__ {
    #[offset(0)]
    #[byte_size(8)]
    data_: std___unique_ptr_data_int_ptr__std_default_delete_int___true_,
}
impl std_unique_ptr_int__std_default_delete_int__ {
    pub fn constructor_6(
        this: Ptr<Self>,
        other: RvalueRef<std_unique_ptr_int__std_default_delete_int__>,
    ) {
        let other = other.as_pointer();
        std___unique_ptr_data_int_ptr__std_default_delete_int___true_::constructor_4_1(
            field_ptr!(this, data_),
            {
                std_unique_ptr_int__std_default_delete_int__::release(LvalueRef::bind(
                    (other).clone(),
                ))
            },
            LvalueRef::bind(field_ptr!(other, data_)),
            TrueType,
        );
    }
    pub fn operator_deref(this: LvalueRef<Const<Self>>) -> LvalueRef<i32> {
        let this = this.const_cast();
        return LvalueRef::bind(field!(field!(this, data_), pointer_).cloned());
    }
    pub fn to_bool(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.const_cast();
        return !((field!(field!(this, data_), pointer_).cloned()).is_null());
    }
    pub fn release(this: LvalueRef<Self>) -> Ptr<i32> {
        let this = this.as_pointer();
        let mut p: Ptr<i32> = field!(field!(this, data_), pointer_).cloned();
        field!(field!(this, data_), pointer_).write(Ptr::<i32>::null());
        return p;
    }
}
impl Destructible for std_unique_ptr_int__std_default_delete_int__ {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        if !((field!(field!(this, data_), pointer_).cloned()).is_null()) {
            {
                std___unique_ptr_data_int_ptr__std_default_delete_int___true_::__destroy(
                    LvalueRef::bind(field_ptr!(this, data_)),
                    field!(field!(this, data_), pointer_).cloned(),
                )
            };
        }
        field!(field!(this, data_), pointer_).write(Ptr::<i32>::null());
    }
}
impl MoveAssignable for std_unique_ptr_int__std_default_delete_int__ {
    fn move_assign(
        this: LvalueRef<Self>,
        other: RvalueRef<std_unique_ptr_int__std_default_delete_int__>,
    ) -> LvalueRef<std_unique_ptr_int__std_default_delete_int__> {
        let this = this.as_pointer();
        let other = other.as_pointer();
        {
            std___unique_ptr_data_int_ptr__std_default_delete_int___true_::__assign_8_int_ptr_struct_std_default_delete_int__1 ( LvalueRef::bind(field_ptr!(this , data_) ) ,   { std_unique_ptr_int__std_default_delete_int__::release ( LvalueRef::bind((other ).clone()) , ) }   , LvalueRef ::bind ( field_ptr!(other , data_) ) , )
        };
        return LvalueRef::bind((this).clone());
    }
}
pub fn operator_eq_0(
    p: LvalueRef<Const<std_unique_ptr_int__std_default_delete_int__>>,
    mut _a1: AnyPtr,
) -> bool {
    let p = p.const_cast();
    return !({
        std_unique_ptr_int__std_default_delete_int__::to_bool(LvalueRef::bind((p).clone()))
    });
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(4)]
pub struct p38_insert_range_by_conversion_function_Ratio {
    #[offset(0)]
    pub num: i32,
}
impl p38_insert_range_by_conversion_function_Ratio {
    pub fn to_i32(this: LvalueRef<Const<Self>>) -> i32 {
        let this = this.const_cast();
        return field!(this, num).read();
    }
}
pub fn test_1() {
    let ratios: Value<Box<[p38_insert_range_by_conversion_function_Ratio]>> =
        Rc::new(RefCell::new(Box::<[_]>::from([
            p38_insert_range_by_conversion_function_Ratio { num: 1 },
            p38_insert_range_by_conversion_function_Ratio { num: 2 },
        ])));
    object!(longs, CxxVector<i64>, |longs| CxxVector::construct(
        longs.clone(),
        ()
    ));
    {
        temporary!(__tmp_0: Value<RandomAccessIterator<i64> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        CxxVector::insert_iterators(
            (longs.as_pointer()).bind_lvalue(),
            (temporary!(
                __tmp_0,
                Constructor::construct(
                    __tmp_0.as_pointer(),
                    (
                        (({ Rc::new(RefCell::new((*longs.borrow()).end())) }).as_pointer())
                            .bind_lvalue_const(),
                    )
                )
            ))
            .bind_parameter_object(),
            ((Rc::new(RefCell::new(ratios.decay()))).as_pointer()).bind_parameter_object(),
            ((Rc::new(RefCell::new(ratios.decay().offset((2) as isize)))).as_pointer())
                .bind_parameter_object(),
        )
    };
    assert!(
        ((({ (*longs.borrow()).element(0_usize) }).read()) == 1_i64)
            && ((({ (*longs.borrow()).element(1_usize) }).read()) == 2_i64)
    );
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(4)]
pub struct p38_insert_range_best_conversion_function_Level {
    #[offset(0)]
    pub raw_: i32,
}
impl p38_insert_range_best_conversion_function_Level {
    pub fn to_i16(this: LvalueRef<Const<Self>>) -> i16 {
        let this = this.const_cast();
        return field!(this, raw_).read() as i16;
    }
    pub fn to_i64(this: LvalueRef<Const<Self>>) -> i64 {
        let this = this.const_cast();
        return (field!(this, raw_).read() as i64) * 100_i64;
    }
}
pub fn test_2() {
    let levels: Value<Box<[p38_insert_range_best_conversion_function_Level]>> =
        Rc::new(RefCell::new(Box::<[_]>::from([
            p38_insert_range_best_conversion_function_Level { raw_: 3 },
            p38_insert_range_best_conversion_function_Level { raw_: 4 },
        ])));
    object!(ints, CxxVector<i32>, |ints| CxxVector::construct(
        ints.clone(),
        ()
    ));
    {
        temporary!(__tmp_1: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        CxxVector::insert_iterators(
            (ints.as_pointer()).bind_lvalue(),
            (temporary!(
                __tmp_1,
                Constructor::construct(
                    __tmp_1.as_pointer(),
                    (
                        (({ Rc::new(RefCell::new((*ints.borrow()).end())) }).as_pointer())
                            .bind_lvalue_const(),
                    )
                )
            ))
            .bind_parameter_object(),
            ((Rc::new(RefCell::new(levels.decay()))).as_pointer()).bind_parameter_object(),
            ((Rc::new(RefCell::new(levels.decay().offset((2) as isize)))).as_pointer())
                .bind_parameter_object(),
        )
    };
    assert!(
        ((({ (*ints.borrow()).element(0_usize) }).read()) == 3)
            && ((({ (*ints.borrow()).element(1_usize) }).read()) == 4)
    );
}
pub fn test_3() {
    object!(mut v, CxxVector<i32>, |v| CxxVector::construct(
        v,
        (((Rc::new(RefCell::new(CxxInitializerList::new(
            (Rc::new(RefCell::new(Box::<[_]>::from([1, 2, 3,])))).decay(),
            3
        ))))
        .as_pointer())
        .bind_parameter_object(),)
    ));
    {
        temporary!(__tmp_3: Value<Box<[ i32 ]> > = Rc::new(RefCell::new((0..2).map(|_| ZeroInitialization::zero_init()).collect())));
        temporary!(__tmp_2: Value<CxxInitializerList<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!(
            (*{
                CxxVector::assign_list(
                    &mut v,
                    (temporary!(
                        __tmp_2 = Rc::new(RefCell::new(CxxInitializerList::new(
                            temporary!(__tmp_3 = Rc::new(RefCell::new(Box::<[_]>::from([4, 5,]))))
                                .decay(),
                            2
                        )))
                    ))
                    .bind_parameter_object(),
                );
                &mut (v)
            })
            .size()
                == 2_usize
        )
    };
    assert!((((v).element(0_usize).read()) == 4) && (((v).element(1_usize).read()) == 5));
    {
        temporary!(__tmp_5: Value<Box<[ i32 ]> > = Rc::new(RefCell::new((0..4).map(|_| ZeroInitialization::zero_init()).collect())));
        temporary!(__tmp_4: Value<CxxInitializerList<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            CxxVector::assign_list(
                &mut v,
                (temporary!(
                    __tmp_4 = Rc::new(RefCell::new(CxxInitializerList::new(
                        temporary!(
                            __tmp_5 = Rc::new(RefCell::new(Box::<[_]>::from([6, 7, 8, 9,])))
                        )
                        .decay(),
                        4
                    )))
                ))
                .bind_parameter_object(),
            );
        }
    };
    assert!(
        ((v).size() == 4_usize)
            && (((v).element(0_usize).read()) == 6)
            && (((v).element(3_usize).read()) == 9)
    );
}
pub fn test_4() {
    object!(
        source,
        (
            Value<std_unique_ptr_int__std_default_delete_int__>,
            Value<i32>
        ),
        |source| {
            temporary!(__tmp_6: Value<std_unique_ptr_int__std_default_delete_int__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_7: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                temporary!(
                    __tmp_6,
                    std_unique_ptr_int__std_default_delete_int__::constructor_3_1(
                        __tmp_6.as_pointer(),
                        Ptr::alloc(1)
                    )
                );
                temporary!(__tmp_7 = Rc::new(RefCell::new(2)));
                pair_construct_5(
                    source.clone(),
                    RvalueRef::bind(__tmp_6.as_pointer()),
                    RvalueRef::bind(__tmp_7.as_pointer()),
                )
            }
        }
    );
    object!(
        pairs,
        CxxVector<(
            Value<std_unique_ptr_int__std_default_delete_int__>,
            Value<i32>
        )>,
        |pairs| CxxVector::construct(pairs.clone(), ())
    );
    {
        temporary!(__tmp_8: Value<RandomAccessIterator<(Value<std_unique_ptr_int__std_default_delete_int__>, Value<i32>)> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        CxxVector::insert(
            (pairs.as_pointer()).bind_lvalue(),
            (temporary!(
                __tmp_8,
                Constructor::construct(
                    __tmp_8.as_pointer(),
                    (
                        (({ Rc::new(RefCell::new((*pairs.borrow()).end())) }).as_pointer())
                            .bind_lvalue_const(),
                    )
                )
            ))
            .bind_parameter_object(),
            (source.as_pointer()).bind_rvalue(),
        )
    };
    assert!(
        (({
            std_unique_ptr_int__std_default_delete_int__::operator_deref(LvalueRef::bind({
                (*({ (*pairs.borrow()).element(0_usize) }).upgrade().deref())
                    .0
                    .as_pointer()
            }))
        })
        .as_pointer()
        .read())
            == 1
    );
    assert!({
        operator_eq_0(
            LvalueRef::bind({ (*source.borrow()).0.as_pointer() }),
            Ptr::<()>::null().to_any(),
        )
    });
    assert!({ (*(*source.borrow()).1.borrow()) == 2 });
}
pub fn test_6() {
    object!(v, CxxVector<i32>, |v| CxxVector::construct(
        v.clone(),
        (((Rc::new(RefCell::new(CxxInitializerList::new(
            (Rc::new(RefCell::new(Box::<[_]>::from([1, 2, 3, 4, 5,])))).decay(),
            5
        ))))
        .as_pointer())
        .bind_parameter_object(),)
    ));
    let it: Value<RandomAccessIterator<i32>> = Rc::new(RefCell::new({
        temporary!(__tmp_11: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_10: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_9: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_14: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_13: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_12: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        CxxVector::erase_range(
            (v.as_pointer()).bind_lvalue(),
            (temporary!(
                __tmp_9,
                Constructor::construct(
                    __tmp_9.as_pointer(),
                    ((temporary!(__tmp_10, {
                        let __n: Value<isize> = Rc::new(RefCell::new(1_isize));
                        Addition::addition(
                            __tmp_10.as_pointer(),
                            (temporary!(__tmp_11 = Rc::new(RefCell::new((*v.borrow()).begin()))))
                                .bind_lvalue_const(),
                            __n.as_pointer().bind_lvalue_const(),
                        )
                    }))
                    .bind_lvalue_const(),)
                )
            ))
            .bind_parameter_object(),
            (temporary!(
                __tmp_12,
                Constructor::construct(
                    __tmp_12.as_pointer(),
                    ((temporary!(__tmp_13, {
                        let __n: Value<isize> = Rc::new(RefCell::new(3_isize));
                        Addition::addition(
                            __tmp_13.as_pointer(),
                            (temporary!(__tmp_14 = Rc::new(RefCell::new((*v.borrow()).begin()))))
                                .bind_lvalue_const(),
                            __n.as_pointer().bind_lvalue_const(),
                        )
                    }))
                    .bind_lvalue_const(),)
                )
            ))
            .bind_parameter_object(),
        )
    }));
    {
        temporary!(__tmp_16: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_15: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!(
            (Cpp17EqualityComparable::is_equal(
                (it.as_pointer()).bind_lvalue_const(),
                (temporary!(__tmp_15, {
                    let __n: Value<isize> = Rc::new(RefCell::new(1_isize));
                    Addition::addition(
                        __tmp_15.as_pointer(),
                        (temporary!(__tmp_16 = Rc::new(RefCell::new((*v.borrow()).begin()))))
                            .bind_lvalue_const(),
                        __n.as_pointer().bind_lvalue_const(),
                    )
                }))
                .bind_lvalue_const()
            )) && (((Indirection::indirection((it.as_pointer()).bind_lvalue_const()))
                .as_pointer()
                .read())
                == 4)
        )
    };
    assert!({
        ((*v.borrow()).size() == 3_usize)
            && ((({ (*v.borrow()).element(0_usize) }).read()) == 1)
            && ((({ (*v.borrow()).element(1_usize) }).read()) == 4)
            && ((({ (*v.borrow()).element(2_usize) }).read()) == 5)
    });
    {
        temporary!(__tmp_17: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_18: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!(
            (Cpp17EqualityComparable::is_equal(
                ((Rc::new(RefCell::new(CxxVector::erase_range(
                    (v.as_pointer()).bind_lvalue(),
                    (temporary!(
                        __tmp_17,
                        Constructor::construct(
                            __tmp_17.as_pointer(),
                            (
                                (({ Rc::new(RefCell::new((*v.borrow()).begin())) }).as_pointer())
                                    .bind_lvalue_const(),
                            )
                        )
                    ))
                    .bind_parameter_object(),
                    (temporary!(
                        __tmp_18,
                        Constructor::construct(
                            __tmp_18.as_pointer(),
                            (
                                (({ Rc::new(RefCell::new((*v.borrow()).begin())) }).as_pointer())
                                    .bind_lvalue_const(),
                            )
                        )
                    ))
                    .bind_parameter_object()
                ))))
                .as_pointer())
                .bind_lvalue_const(),
                (({ Rc::new(RefCell::new((*v.borrow()).begin())) }).as_pointer())
                    .bind_lvalue_const()
            )) && ((*v.borrow()).size() == 3_usize)
        )
    };
    {
        temporary!(__tmp_21: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_20: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_19: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_22: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        MoveAssignable::move_assign(
            (it.as_pointer()).bind_lvalue(),
            ((Rc::new(RefCell::new(CxxVector::erase_range(
                (v.as_pointer()).bind_lvalue(),
                (temporary!(
                    __tmp_19,
                    Constructor::construct(
                        __tmp_19.as_pointer(),
                        ((temporary!(__tmp_20, {
                            let __n: Value<isize> = Rc::new(RefCell::new(1_isize));
                            Addition::addition(
                                __tmp_20.as_pointer(),
                                (temporary!(
                                    __tmp_21 = Rc::new(RefCell::new((*v.borrow()).begin()))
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
                    __tmp_22,
                    Constructor::construct(
                        __tmp_22.as_pointer(),
                        (
                            (({ Rc::new(RefCell::new((*v.borrow()).end())) }).as_pointer())
                                .bind_lvalue_const(),
                        )
                    )
                ))
                .bind_parameter_object(),
            ))))
            .as_pointer())
            .bind_rvalue(),
        )
        .as_pointer()
    };
    assert!(
        (Cpp17EqualityComparable::is_equal(
            (it.as_pointer()).bind_lvalue_const(),
            (({ Rc::new(RefCell::new((*v.borrow()).end())) }).as_pointer()).bind_lvalue_const()
        )) && ((*v.borrow()).size() == 1_usize)
    );
}
pub fn test_7() {
    let src: Value<Box<[i32]>> = Rc::new(RefCell::new(Box::<[_]>::from([1, 2, 3, 4, 5])));
    object!(mut v, CxxVector<i32>, |v| CxxVector::construct(
        v,
        (((Rc::new(RefCell::new(CxxInitializerList::new(
            (Rc::new(RefCell::new(Box::<[_]>::from([7, 8,])))).decay(),
            2
        ))))
        .as_pointer())
        .bind_parameter_object(),)
    ));
    CxxVector::assign_iterators(
        &mut v,
        ((Rc::new(RefCell::new(src.decay()))).as_pointer()).bind_parameter_object(),
        ((Rc::new(RefCell::new(src.decay().offset((5) as isize)))).as_pointer())
            .bind_parameter_object(),
    );
    assert!(
        ((v).size() == 5_usize)
            && (((v).element(0_usize).read()) == 1)
            && (((v).element(4_usize).read()) == 5)
    );
    CxxVector::assign_iterators(
        &mut v,
        ((Rc::new(RefCell::new(src.decay().offset((1) as isize)))).as_pointer())
            .bind_parameter_object(),
        ((Rc::new(RefCell::new(src.decay().offset((3) as isize)))).as_pointer())
            .bind_parameter_object(),
    );
    assert!(
        ((v).size() == 2_usize)
            && (((v).element(0_usize).read()) == 2)
            && (((v).element(1_usize).read()) == 3)
    );
    assert!((v).capacity() >= 5_usize);
    CxxVector::assign_iterators(
        &mut v,
        ((Rc::new(RefCell::new(src.decay()))).as_pointer()).bind_parameter_object(),
        ((Rc::new(RefCell::new(src.decay().offset((4) as isize)))).as_pointer())
            .bind_parameter_object(),
    );
    assert!(
        ((v).size() == 4_usize)
            && (((v).element(0_usize).read()) == 1)
            && (((v).element(3_usize).read()) == 4)
    );
    object!(mut other, CxxVector<i32>, |other| CxxVector::construct(
        other,
        (((Rc::new(RefCell::new(CxxInitializerList::new(
            (Rc::new(RefCell::new(Box::<[_]>::from([9, 10, 11,])))).decay(),
            3
        ))))
        .as_pointer())
        .bind_parameter_object(),)
    ));
    CxxVector::assign_iterators(
        &mut v,
        ((Rc::new(RefCell::new((other).begin()))).as_pointer()).bind_parameter_object(),
        ((Rc::new(RefCell::new((other).end()))).as_pointer()).bind_parameter_object(),
    );
    assert!(
        ((v).size() == 3_usize)
            && (((v).element(0_usize).read()) == 9)
            && (((v).element(2_usize).read()) == 11)
    );
    CxxVector::assign_iterators(
        &mut v,
        ((Rc::new(RefCell::new(src.decay()))).as_pointer()).bind_parameter_object(),
        ((Rc::new(RefCell::new(src.decay()))).as_pointer()).bind_parameter_object(),
    );
    assert!((v).empty());
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Trivial)]
#[byte_size(8)]
pub struct p63_assign_input_iterators_Input {
    #[offset(0)]
    #[byte_size(8)]
    pub p: Ptr<i32>,
}
impl p63_assign_input_iterators_Input {
    pub fn operator_deref(this: LvalueRef<Const<Self>>) -> LvalueRef<i32> {
        let this = this.const_cast();
        return LvalueRef::bind(field!(this, p).cloned());
    }
    pub fn operator_inc_2(this: LvalueRef<Self>) -> LvalueRef<p63_assign_input_iterators_Input> {
        let this = this.as_pointer();
        field!(this, p).with_mut(|__v| {
            __v.prefix_inc();
        });
        return LvalueRef::bind((this).clone());
    }
    pub fn operator_post_inc_3(
        this: LvalueRef<Self>,
        mut _a0: i32,
    ) -> p63_assign_input_iterators_Input {
        let this = this.as_pointer();
        let mut old: p63_assign_input_iterators_Input = (*this.upgrade().deref()).clone();
        field!(this, p).with_mut(|__v| {
            __v.prefix_inc();
        });
        return old;
    }
    pub fn operator_eq(
        this: LvalueRef<Const<Self>>,
        other: LvalueRef<Const<p63_assign_input_iterators_Input>>,
    ) -> bool {
        let this = this.const_cast();
        let other = other.const_cast();
        return { field!(this, p).cloned() } == { field!(other, p).cloned() };
    }
    pub fn operator_ne(
        this: LvalueRef<Const<Self>>,
        other: LvalueRef<Const<p63_assign_input_iterators_Input>>,
    ) -> bool {
        let this = this.const_cast();
        let other = other.const_cast();
        return { field!(this, p).cloned() } != { field!(other, p).cloned() };
    }
}
impl IteratorTraits for p63_assign_input_iterators_Input {
    type DifferenceType = isize;
    type ValueType = i32;
    type Pointer = Ptr<i32>;
    type Reference = LvalueRef<i32>;
    type IteratorCategory = InputIteratorTag;
}
pub fn test_8() {
    let src: Value<Box<[i32]>> = Rc::new(RefCell::new(Box::<[_]>::from([1, 2, 3, 4, 5])));
    object!(mut v, CxxVector<i32>, |v| CxxVector::construct(
        v,
        (((Rc::new(RefCell::new(CxxInitializerList::new(
            (Rc::new(RefCell::new(Box::<[_]>::from([7, 8,])))).decay(),
            2
        ))))
        .as_pointer())
        .bind_parameter_object(),)
    ));
    CxxVector::assign_iterators(
        &mut v,
        ((Rc::new(RefCell::new(p63_assign_input_iterators_Input {
            p: src.decay(),
        })))
        .as_pointer())
        .bind_parameter_object(),
        ((Rc::new(RefCell::new(p63_assign_input_iterators_Input {
            p: src.decay().offset((5) as isize),
        })))
        .as_pointer())
        .bind_parameter_object(),
    );
    assert!(
        ((v).size() == 5_usize)
            && (((v).element(0_usize).read()) == 1)
            && (((v).element(4_usize).read()) == 5)
    );
    CxxVector::assign_iterators(
        &mut v,
        ((Rc::new(RefCell::new(p63_assign_input_iterators_Input {
            p: src.decay().offset((1) as isize),
        })))
        .as_pointer())
        .bind_parameter_object(),
        ((Rc::new(RefCell::new(p63_assign_input_iterators_Input {
            p: src.decay().offset((3) as isize),
        })))
        .as_pointer())
        .bind_parameter_object(),
    );
    assert!(
        ((v).size() == 2_usize)
            && (((v).element(0_usize).read()) == 2)
            && (((v).element(1_usize).read()) == 3)
    );
    CxxVector::assign_iterators(
        &mut v,
        ((Rc::new(RefCell::new(p63_assign_input_iterators_Input {
            p: src.decay(),
        })))
        .as_pointer())
        .bind_parameter_object(),
        ((Rc::new(RefCell::new(p63_assign_input_iterators_Input {
            p: src.decay(),
        })))
        .as_pointer())
        .bind_parameter_object(),
    );
    assert!((v).empty());
}
pub fn test_9() {
    object!(mut v, CxxVector<i32>, |v| CxxVector::construct(
        v,
        (((Rc::new(RefCell::new(CxxInitializerList::new(
            (Rc::new(RefCell::new(Box::<[_]>::from([1, 2, 3,])))).decay(),
            3
        ))))
        .as_pointer())
        .bind_parameter_object(),)
    ));
    CxxVector::assign_list(
        &mut v,
        ((Rc::new(RefCell::new(CxxInitializerList::new(
            (Rc::new(RefCell::new(Box::<[_]>::from([4, 5])))).decay(),
            2,
        ))))
        .as_pointer())
        .bind_parameter_object(),
    );
    assert!(
        ((v).size() == 2_usize)
            && (((v).element(0_usize).read()) == 4)
            && (((v).element(1_usize).read()) == 5)
    );
    CxxVector::assign_list(
        &mut v,
        ((Rc::new(RefCell::new(CxxInitializerList::new(
            (Rc::new(RefCell::new(Box::<[_]>::from([6, 7, 8, 9])))).decay(),
            4,
        ))))
        .as_pointer())
        .bind_parameter_object(),
    );
    assert!(
        ((v).size() == 4_usize)
            && (((v).element(0_usize).read()) == 6)
            && (((v).element(3_usize).read()) == 9)
    );
}
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, TriviallyDestructible, MoveAssignable)]
#[byte_size(4)]
pub struct p67_assign_fill_Element {
    #[offset(0)]
    pub value: i32,
}
impl p67_assign_fill_Element {
    pub fn constructor_1(this: Ptr<Self>, mut value: i32) {
        field!(this, value).write(value);
    }
    pub fn constructor_2(this: Ptr<Self>, other: LvalueRef<Const<p67_assign_fill_Element>>) {
        let other = other.const_cast();
        field!(this, value).write(field!(other, value).read());
    }
}
impl CopyAssignable for p67_assign_fill_Element {
    fn copy_assign(
        this: LvalueRef<Self>,
        other: LvalueRef<Const<p67_assign_fill_Element>>,
    ) -> LvalueRef<p67_assign_fill_Element> {
        let this = this.as_pointer();
        let other = other.const_cast();
        field!(this, value).write(field!(other, value).read());
        return LvalueRef::bind((this).clone());
    }
}
pub fn test_10() {
    object!(mut v, CxxVector<p67_assign_fill_Element>, |v| {
        CxxVector::construct(v, ())
    });
    {
        temporary!(__tmp_23: Value<p67_assign_fill_Element > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        CxxVector::push_back(
            &mut v,
            (temporary!(
                __tmp_23,
                p67_assign_fill_Element::constructor_1(__tmp_23.as_pointer(), 1)
            ))
            .bind_rvalue(),
        )
    };
    {
        temporary!(__tmp_24: Value<p67_assign_fill_Element > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        CxxVector::push_back(
            &mut v,
            (temporary!(
                __tmp_24,
                p67_assign_fill_Element::constructor_1(__tmp_24.as_pointer(), 2)
            ))
            .bind_rvalue(),
        )
    };
    {
        temporary!(__tmp_25: Value<p67_assign_fill_Element > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        CxxVector::assign_fill(
            &mut v,
            3_usize,
            (temporary!(
                __tmp_25,
                p67_assign_fill_Element::constructor_1(__tmp_25.as_pointer(), 7)
            ))
            .bind_lvalue_const(),
        )
    };
    assert!(
        ((v).size() == 3_usize)
            && (field!((v).element(0_usize), value).read() == 7)
            && (field!((v).element(2_usize), value).read() == 7)
    );
    {
        temporary!(__tmp_26: Value<p67_assign_fill_Element > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        CxxVector::assign_fill(
            &mut v,
            1_usize,
            (temporary!(
                __tmp_26,
                p67_assign_fill_Element::constructor_1(__tmp_26.as_pointer(), 8)
            ))
            .bind_lvalue_const(),
        )
    };
    assert!(((v).size() == 1_usize) && (field!((v).element(0_usize), value).read() == 8));
    {
        temporary!(__tmp_27: Value<p67_assign_fill_Element > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        CxxVector::assign_fill(
            &mut v,
            5_usize,
            (temporary!(
                __tmp_27,
                p67_assign_fill_Element::constructor_1(__tmp_27.as_pointer(), 9)
            ))
            .bind_lvalue_const(),
        )
    };
    assert!(
        ((v).size() == 5_usize)
            && (field!((v).element(0_usize), value).read() == 9)
            && (field!((v).element(4_usize), value).read() == 9)
    );
}
pub fn test_11() {
    object!(mut v, CxxVector<i32>, |v| CxxVector::construct(
        v,
        (((Rc::new(RefCell::new(CxxInitializerList::new(
            (Rc::new(RefCell::new(Box::<[_]>::from([4, 5,])))).decay(),
            2
        ))))
        .as_pointer())
        .bind_parameter_object(),)
    ));
    let first: Ptr<i32> = (v).front();
    assert!(((first.read()) == 4) && (((v).front().read()) == ((v).element(0_usize).read())));
}
pub fn test_12() {
    object!(
        source,
        (
            Value<std_unique_ptr_int__std_default_delete_int__>,
            Value<i32>
        ),
        |source| {
            temporary!(__tmp_28: Value<std_unique_ptr_int__std_default_delete_int__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_29: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                temporary!(
                    __tmp_28,
                    std_unique_ptr_int__std_default_delete_int__::constructor_3_1(
                        __tmp_28.as_pointer(),
                        Ptr::alloc(1)
                    )
                );
                temporary!(__tmp_29 = Rc::new(RefCell::new(2)));
                pair_construct_5(
                    source.clone(),
                    RvalueRef::bind(__tmp_28.as_pointer()),
                    RvalueRef::bind(__tmp_29.as_pointer()),
                )
            }
        }
    );
    object!(
        mut pairs,
        CxxVector<(
            Value<std_unique_ptr_int__std_default_delete_int__>,
            Value<i32>
        )>,
        |pairs| CxxVector::construct(pairs, ())
    );
    CxxVector::push_back(&mut pairs, (source.as_pointer()).bind_rvalue());
    assert!(
        (({
            std_unique_ptr_int__std_default_delete_int__::operator_deref(LvalueRef::bind({
                (*(pairs).element(0_usize).upgrade().deref()).0.as_pointer()
            }))
        })
        .as_pointer()
        .read())
            == 1
    );
    assert!({
        operator_eq_0(
            LvalueRef::bind({ (*source.borrow()).0.as_pointer() }),
            Ptr::<()>::null().to_any(),
        )
    });
    assert!({ (*(*source.borrow()).1.borrow()) == 2 });
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    {
        test_1()
    };
    {
        test_2()
    };
    {
        test_3()
    };
    {
        test_4()
    };
    {
        test_6()
    };
    {
        test_7()
    };
    {
        test_8()
    };
    {
        test_9()
    };
    {
        test_10()
    };
    {
        test_11()
    };
    {
        test_12()
    };
    return 0;
}
pub fn allocator_allocate_13(
    self_: LvalueRef<CxxAllocator<i32>>,
    mut n: usize,
    mut _a2: AnyPtr,
) -> Ptr<i32> {
    let self_ = self_.as_pointer();
    return <CxxAllocator<i32> as Cpp17Allocator>::allocate(((self_).clone()).bind_lvalue(), n);
}
pub fn allocator_allocate_14(
    self_: LvalueRef<
        CxxAllocator<(
            Value<std_unique_ptr_int__std_default_delete_int__>,
            Value<i32>,
        )>,
    >,
    mut n: usize,
    mut _a2: AnyPtr,
) -> Ptr<(
    Value<std_unique_ptr_int__std_default_delete_int__>,
    Value<i32>,
)> {
    let self_ = self_.as_pointer();
    return <CxxAllocator<(
        Value<std_unique_ptr_int__std_default_delete_int__>,
        Value<i32>,
    )> as Cpp17Allocator>::allocate(((self_).clone()).bind_lvalue(), n);
}
pub fn allocator_allocate_15(
    self_: LvalueRef<CxxAllocator<i64>>,
    mut n: usize,
    mut _a2: AnyPtr,
) -> Ptr<i64> {
    let self_ = self_.as_pointer();
    return <CxxAllocator<i64> as Cpp17Allocator>::allocate(((self_).clone()).bind_lvalue(), n);
}
pub fn allocator_allocate_16(
    self_: LvalueRef<CxxAllocator<p67_assign_fill_Element>>,
    mut n: usize,
    mut _a2: AnyPtr,
) -> Ptr<p67_assign_fill_Element> {
    let self_ = self_.as_pointer();
    return <CxxAllocator<p67_assign_fill_Element> as Cpp17Allocator>::allocate(
        ((self_).clone()).bind_lvalue(),
        n,
    );
}
pub fn allocator_max_size_17(_a0: LvalueRef<Const<CxxAllocator<i32>>>) -> usize {
    let _a0 = _a0.const_cast();
    return (((-1_i32 as usize) as usize).wrapping_div(2_usize) as u64)
        .wrapping_div(::std::mem::size_of::<i32>() as u64) as usize;
}
pub fn allocator_max_size_18(
    _a0: LvalueRef<
        Const<
            CxxAllocator<(
                Value<std_unique_ptr_int__std_default_delete_int__>,
                Value<i32>,
            )>,
        >,
    >,
) -> usize {
    let _a0 = _a0.const_cast();
    return (((-1_i32 as usize) as usize).wrapping_div(2_usize) as u64).wrapping_div(16usize as u64)
        as usize;
}
pub fn allocator_max_size_19(_a0: LvalueRef<Const<CxxAllocator<i64>>>) -> usize {
    let _a0 = _a0.const_cast();
    return (((-1_i32 as usize) as usize).wrapping_div(2_usize) as u64)
        .wrapping_div(::std::mem::size_of::<i64>() as u64) as usize;
}
pub fn allocator_max_size_20(
    _a0: LvalueRef<Const<CxxAllocator<p67_assign_fill_Element>>>,
) -> usize {
    let _a0 = _a0.const_cast();
    return (((-1_i32 as usize) as usize).wrapping_div(2_usize) as u64).wrapping_div(4usize as u64)
        as usize;
}
pub fn allocator_construct_21(
    _a0: LvalueRef<CxxAllocator<i64>>,
    mut object: Ptr<i64>,
    args: LvalueRef<p38_insert_range_by_conversion_function_Ratio>,
) {
    let _a0 = _a0.as_pointer();
    let args = args.as_pointer();
    {
        let __p = ((object).to_any()).reinterpret_cast::<i64>();
        (__p.clone()).write(
            ({
                p38_insert_range_by_conversion_function_Ratio::to_i32(LvalueRef::bind(
                    (args).clone(),
                ))
            }) as i64,
        );
        __p
    };
}
pub fn allocator_construct_22(
    _a0: LvalueRef<CxxAllocator<i32>>,
    mut object: Ptr<i32>,
    args: LvalueRef<p38_insert_range_best_conversion_function_Level>,
) {
    let _a0 = _a0.as_pointer();
    let args = args.as_pointer();
    {
        let __p = ((object).to_any()).reinterpret_cast::<i32>();
        (__p.clone()).write(
            ({
                p38_insert_range_best_conversion_function_Level::to_i16(LvalueRef::bind(
                    (args).clone(),
                ))
            }) as i32,
        );
        __p
    };
}
pub fn allocator_construct_23(
    _a0: LvalueRef<CxxAllocator<i32>>,
    mut object: Ptr<i32>,
    args: LvalueRef<i32>,
) {
    let _a0 = _a0.as_pointer();
    let args = args.as_pointer();
    {
        let __p = ((object).to_any()).reinterpret_cast::<i32>();
        (__p.clone()).write(args.read());
        __p
    };
}
pub fn allocator_construct_24(
    _a0: LvalueRef<CxxAllocator<i64>>,
    mut object: Ptr<i64>,
    args: RvalueRef<i64>,
) {
    let _a0 = _a0.as_pointer();
    let args = args.as_pointer();
    {
        let __p = ((object).to_any()).reinterpret_cast::<i64>();
        (__p.clone()).write(args.read());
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
pub fn allocator_construct_26(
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
pub fn allocator_construct_27(
    _a0: LvalueRef<
        CxxAllocator<(
            Value<std_unique_ptr_int__std_default_delete_int__>,
            Value<i32>,
        )>,
    >,
    mut object: Ptr<(
        Value<std_unique_ptr_int__std_default_delete_int__>,
        Value<i32>,
    )>,
    args: RvalueRef<(
        Value<std_unique_ptr_int__std_default_delete_int__>,
        Value<i32>,
    )>,
) {
    let _a0 = _a0.as_pointer();
    let args = args.as_pointer();
    {
        let __p = ((object).to_any()).reinterpret_cast::<(
            Value<std_unique_ptr_int__std_default_delete_int__>,
            Value<i32>,
        )>();
        Constructor::construct(__p.clone(), (((args).clone()).bind_rvalue(),));
        __p
    };
}
pub fn allocator_construct_28(
    _a0: LvalueRef<CxxAllocator<p67_assign_fill_Element>>,
    mut object: Ptr<p67_assign_fill_Element>,
    args: RvalueRef<p67_assign_fill_Element>,
) {
    let _a0 = _a0.as_pointer();
    let args = args.as_pointer();
    {
        let __p = ((object).to_any()).reinterpret_cast::<p67_assign_fill_Element>();
        p67_assign_fill_Element::constructor_2(__p.clone(), LvalueRef::bind((args).clone()));
        __p
    };
}
pub fn allocator_construct_29(
    _a0: LvalueRef<CxxAllocator<p67_assign_fill_Element>>,
    mut object: Ptr<p67_assign_fill_Element>,
    args: LvalueRef<Const<p67_assign_fill_Element>>,
) {
    let _a0 = _a0.as_pointer();
    let args = args.const_cast();
    {
        let __p = ((object).to_any()).reinterpret_cast::<p67_assign_fill_Element>();
        p67_assign_fill_Element::constructor_2(__p.clone(), LvalueRef::bind((args).clone()));
        __p
    };
}
pub fn allocator_destroy_30(_a0: LvalueRef<CxxAllocator<i32>>, mut object: Ptr<i32>) {
    let _a0 = _a0.as_pointer();
}
pub fn allocator_destroy_31(
    _a0: LvalueRef<
        CxxAllocator<(
            Value<std_unique_ptr_int__std_default_delete_int__>,
            Value<i32>,
        )>,
    >,
    mut object: Ptr<(
        Value<std_unique_ptr_int__std_default_delete_int__>,
        Value<i32>,
    )>,
) {
    let _a0 = _a0.as_pointer();
    Destructible::destroy(ReferenceBinding::bind_lvalue((object).clone()));
}
pub fn allocator_destroy_32(_a0: LvalueRef<CxxAllocator<i64>>, mut object: Ptr<i64>) {
    let _a0 = _a0.as_pointer();
}
pub fn allocator_destroy_33(
    _a0: LvalueRef<CxxAllocator<p67_assign_fill_Element>>,
    mut object: Ptr<p67_assign_fill_Element>,
) {
    let _a0 = _a0.as_pointer();
}
pub fn pair_construct_5(
    __return: Ptr<(
        Value<std_unique_ptr_int__std_default_delete_int__>,
        Value<i32>,
    )>,
    first: RvalueRef<std_unique_ptr_int__std_default_delete_int__>,
    second: RvalueRef<i32>,
) {
    let first = first.as_pointer();
    let second = second.as_pointer();
    {
        std_unique_ptr_int__std_default_delete_int__::constructor_6(
            (__return.clone()).with(|__p| __p.0.as_pointer()),
            RvalueRef::bind((first).clone()),
        );
        ((__return.clone()).with(|__p| __p.1.as_pointer())).write(second.read());
    };
    return;
}
impl ConversionFunction<i64> for p38_insert_range_by_conversion_function_Ratio {
    fn convert(__return: Ptr<i64>, from: RvalueRef<Self>) {
        let from = from.as_pointer();
        __return.write(({ Self::to_i32(LvalueRef::bind((from).clone())) }) as i64);
    }
}
impl ConversionFunction<i32> for p38_insert_range_best_conversion_function_Level {
    fn convert(__return: Ptr<i32>, from: RvalueRef<Self>) {
        let from = from.as_pointer();
        __return.write(({ Self::to_i16(LvalueRef::bind((from).clone())) }) as i32);
    }
}
impl Swappable for p63_assign_input_iterators_Input {
    fn swap(t: LvalueRef<Self>, u: LvalueRef<Self>) {
        let t = t.as_pointer();
        let u = u.as_pointer();
        swap(((t).clone()).bind_lvalue(), ((u).clone()).bind_lvalue());
    }
}
impl Indirection<LvalueRef<Const<Self>>> for p63_assign_input_iterators_Input {
    type IndirectionResult = LvalueRef<i32>;
    fn indirection(a: LvalueRef<Const<Self>>) -> LvalueRef<i32> {
        let a = a.const_cast();
        LvalueRef::bind(({ Self::operator_deref(LvalueRef::bind((a).clone())) }).as_pointer())
    }
}
impl PrefixIncrement<LvalueRef<Self>> for p63_assign_input_iterators_Input {
    type PrefixIncrementResult = LvalueRef<Self>;
    fn prefix_increment(a: LvalueRef<Self>) -> LvalueRef<Self> {
        let a = a.as_pointer();
        LvalueRef::bind(({ Self::operator_inc_2(LvalueRef::bind((a).clone())) }).as_pointer())
    }
}
impl PostfixIncrement<LvalueRef<Self>> for p63_assign_input_iterators_Input {
    type PostfixIncrementResult = Self;
    fn postfix_increment(__return: Ptr<Self>, a: LvalueRef<Self>) {
        let a = a.as_pointer();
        __return.write({ Self::operator_post_inc_3(LvalueRef::bind((a).clone()), 0) });
    }
}
impl Constructor<(RvalueRef<Self>,)> for p67_assign_fill_Element {
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        p67_assign_fill_Element::constructor_2(__return.clone(), LvalueRef::bind((args).clone()));
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)> for p67_assign_fill_Element {
    fn construct(__return: Ptr<Self>, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.const_cast();
        p67_assign_fill_Element::constructor_2(__return.clone(), LvalueRef::bind((args).clone()));
    }
}
impl Constructor<(RvalueRef<Self>,)> for std_unique_ptr_int__std_default_delete_int__ {
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        std_unique_ptr_int__std_default_delete_int__::constructor_6(
            __return.clone(),
            RvalueRef::bind((args).clone()),
        );
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)> for p63_assign_input_iterators_Input {
    fn construct(__return: Ptr<Self>, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.const_cast();
        __return.write(args.read());
    }
}
impl Cpp17EqualityComparable<Self, LvalueRef<Const<Self>>, LvalueRef<Const<Self>>>
    for p63_assign_input_iterators_Input
{
    type EqualResult = bool;
    fn equal(__return: Ptr<bool>, a: LvalueRef<Const<Self>>, b: LvalueRef<Const<Self>>) {
        let a = a.const_cast();
        let b = b.const_cast();
        __return.write({
            Self::operator_eq(LvalueRef::bind((a).clone()), LvalueRef::bind((b).clone()))
        });
    }
}
impl NotEqualComparable<Self, LvalueRef<Const<Self>>, LvalueRef<Const<Self>>>
    for p63_assign_input_iterators_Input
{
    type NotEqualResult = bool;
    fn not_equal(__return: Ptr<bool>, a: LvalueRef<Const<Self>>, b: LvalueRef<Const<Self>>) {
        let a = a.const_cast();
        let b = b.const_cast();
        __return.write({
            Self::operator_ne(LvalueRef::bind((a).clone()), LvalueRef::bind((b).clone()))
        });
    }
}
impl Constructor<(RvalueRef<Self>,)> for p63_assign_input_iterators_Input {
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        __return.write(args.read());
    }
}
pub fn __cpp2rust_init_globals() {}
