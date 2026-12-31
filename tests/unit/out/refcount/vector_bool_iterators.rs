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
pub fn __cpp2rust_new_node_0(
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
pub fn __cpp2rust_new_element_1(
    allocator: LvalueRef<Const<CxxAllocator<i32>>>,
    args: LvalueRef<Const<i32>>,
) -> Ptr<i32> {
    let allocator = allocator.const_cast();
    let args = args.const_cast();
    {
        return ({
            __cpp2rust_new_node_0(
                LvalueRef::bind((allocator).clone()),
                LvalueRef::bind((args).clone()),
            )
        });
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_delete_2(allocator: LvalueRef<Const<CxxAllocator<i32>>>, mut object: Ptr<i32>) {
    let allocator = allocator.const_cast();
    {
        object.delete();
    }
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
    pub fn operator_index(this: LvalueRef<Const<Self>>, mut n: isize) -> LvalueRef<i32> {
        let this = this.const_cast();
        return LvalueRef::bind(
            (elem!(
                this.with(|__s| __s.__slots_.clone()),
                (((this.with(|__s| __s.__position_)).wrapping_add((n as usize)))
                    & this.with(|__s| __s.__mask_))
            )
            .read()),
        );
    }
    pub fn operator_add(
        this: LvalueRef<Const<Self>>,
        mut n: isize,
    ) -> std___cpp2rust_deque_iterator_int__false_ {
        let this = this.const_cast();
        return {
            let __v: Value<std___cpp2rust_deque_iterator_int__false_> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std___cpp2rust_deque_iterator_int__false_::constructor_2(
                __v.as_pointer(),
                this.with(|__s| __s.__slots_.clone()),
                this.with(|__s| __s.__mask_),
                (this.with(|__s| __s.__position_)).wrapping_add((n as usize)),
            );
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        };
    }
}
impl IteratorTraits for std___cpp2rust_deque_iterator_int__false_ {
    type DifferenceType = isize;
    type ValueType = i32;
    type Pointer = Ptr<i32>;
    type Reference = LvalueRef<i32>;
    type IteratorCategory = RandomAccessIteratorTag;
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
impl std___cpp2rust_deque_iterator_int__true_ {}
impl IteratorTraits for std___cpp2rust_deque_iterator_int__true_ {
    type DifferenceType = isize;
    type ValueType = i32;
    type Pointer = Ptr<i32>;
    type Reference = LvalueRef<Const<i32>>;
    type IteratorCategory = RandomAccessIteratorTag;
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
        ({
            std_deque_int__std_allocator_int__::__append_70_const_int_ptr(
                LvalueRef::bind(this.clone()),
                ({ (*values.upgrade().deref()).begin() }),
                ({ (*values.upgrade().deref()).end() }),
            )
        });
    }
    pub fn begin_19(this: LvalueRef<Self>) -> std___cpp2rust_deque_iterator_int__false_ {
        let this = this.as_pointer();
        return ({
            std_deque_int__std_allocator_int__::__iterator(LvalueRef::bind(this.clone()), 0_usize)
        });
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
    pub fn clear(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        'loop_: while (this.with(|__s| __s.size_) > 0_usize) {
            ({ std_deque_int__std_allocator_int__::pop_front(LvalueRef::bind(this.clone())) });
        }
    }
    fn __delete(this: LvalueRef<Self>, mut value: Ptr<i32>) {
        let this = this.as_pointer();
        ({
            __cpp2rust_delete_2(
                LvalueRef::bind(field_ptr!(this, allocator_)),
                (value).clone(),
            )
        });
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
    fn __new_63_const_int_ref(this: LvalueRef<Self>, args: LvalueRef<Const<i32>>) -> Ptr<i32> {
        let this = this.as_pointer();
        let args = args.const_cast();
        return ({
            __cpp2rust_new_element_1(
                LvalueRef::bind(field_ptr!(this, allocator_)),
                LvalueRef::bind((args).clone()),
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
}
impl Destructible for std_deque_int__std_allocator_int__ {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        ({ std_deque_int__std_allocator_int__::clear(LvalueRef::bind(this.clone())) });
        this.with(|__s| __s.slots_.clone()).delete();
        Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, allocator_)));
    }
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    let mut l: i64 = 1_i64;
    let mut p: isize = 2_isize;
    object!(mut v, (CxxVector<i32>), |v| CxxVector::construct(
        (v),
        (((Rc::new(RefCell::new(CxxInitializerList::new(
            ((Rc::new(RefCell::new(Box::<[_]>::from([1, 2, 3, 4,])))).decay()),
            4
        ))))
        .as_pointer())
        .bind_parameter_object(),)
    ));
    {
        temporary!(__tmp_1: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_0: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_3: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_2: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_4: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        printf!(
            b"%d %d %d\n",
            ((Indirection::indirection(
                (temporary!(__tmp_0, {
                    let __n: Value<isize> = Rc::new(RefCell::new((l as isize)));
                    Addition::addition(
                        (__tmp_0.as_pointer()),
                        (temporary!(__tmp_1 = Rc::new(RefCell::new((v).begin()))))
                            .bind_lvalue_const(),
                        __n.as_pointer().bind_lvalue_const(),
                    )
                }))
                .bind_lvalue_const()
            ))
            .as_pointer()
            .read()),
            ((Indirection::indirection(
                (temporary!(__tmp_2, {
                    let __n: Value<isize> = Rc::new(RefCell::new((p)));
                    Addition::addition(
                        (__tmp_2.as_pointer()),
                        (temporary!(__tmp_3 = Rc::new(RefCell::new((v).begin()))))
                            .bind_lvalue_const(),
                        __n.as_pointer().bind_lvalue_const(),
                    )
                }))
                .bind_lvalue_const()
            ))
            .as_pointer()
            .read()),
            ({
                let __n: Value<isize> = Rc::new(RefCell::new((l as isize)));
                Subscripting::subscripting(
                    (temporary!(__tmp_4 = Rc::new(RefCell::new((v).begin())))).bind_lvalue_const(),
                    __n.as_pointer().bind_lvalue_const(),
                )
                .as_pointer()
            }
            .read())
        )
    };
    object!(d, (std_deque_int__std_allocator_int__), |d| {
        temporary!(__tmp_6: Value<Box<[ i32 ]> > = Rc::new(RefCell::new((0..4).map(|_| ZeroInitialization::zero_init()).collect())));
        temporary!(__tmp_5: Value<CxxInitializerList<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_7: Value<CxxAllocator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        std_deque_int__std_allocator_int__::constructor_6(
            d.clone(),
            ParameterObject::bind(temporary!(
                __tmp_5 = Rc::new(RefCell::new(CxxInitializerList::new(
                    (temporary!(__tmp_6 = Rc::new(RefCell::new(Box::<[_]>::from([1, 2, 3, 4,]))))
                        .decay()),
                    4
                )))
            )),
            LvalueRef::bind(temporary!(
                __tmp_7 = Rc::new(RefCell::new(CxxAllocator::zero_init()))
            )),
        )
    });
    {
        temporary!(__tmp_9: Value<std___cpp2rust_deque_iterator_int__false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_8: Value<std___cpp2rust_deque_iterator_int__false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_11: Value<std___cpp2rust_deque_iterator_int__false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_10: Value<std___cpp2rust_deque_iterator_int__false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_12: Value<std___cpp2rust_deque_iterator_int__false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        printf!(
            b"%d %d %d\n",
            (({
                std___cpp2rust_deque_iterator_int__false_::operator_deref(LvalueRef::bind(
                    temporary!(
                        __tmp_8 = Rc::new(RefCell::new(
                            ({
                                std___cpp2rust_deque_iterator_int__false_::operator_add(
                                    LvalueRef::bind(temporary!(
                                        __tmp_9 = Rc::new(RefCell::new(
                                            ({
                                                std_deque_int__std_allocator_int__::begin_19(
                                                    LvalueRef::bind(d.as_pointer()),
                                                )
                                            })
                                        ))
                                    )),
                                    (l as isize),
                                )
                            })
                        ))
                    ),
                ))
            })
            .as_pointer()
            .read()),
            (({
                std___cpp2rust_deque_iterator_int__false_::operator_deref(LvalueRef::bind(
                    temporary!(
                        __tmp_10 = Rc::new(RefCell::new(
                            ({
                                std___cpp2rust_deque_iterator_int__false_::operator_add(
                                    LvalueRef::bind(temporary!(
                                        __tmp_11 = Rc::new(RefCell::new(
                                            ({
                                                std_deque_int__std_allocator_int__::begin_19(
                                                    LvalueRef::bind(d.as_pointer()),
                                                )
                                            })
                                        ))
                                    )),
                                    p,
                                )
                            })
                        ))
                    ),
                ))
            })
            .as_pointer()
            .read()),
            (({
                std___cpp2rust_deque_iterator_int__false_::operator_index(
                    LvalueRef::bind(temporary!(
                        __tmp_12 = Rc::new(RefCell::new(
                            ({
                                std_deque_int__std_allocator_int__::begin_19(LvalueRef::bind(
                                    d.as_pointer(),
                                ))
                            })
                        ))
                    )),
                    1_isize,
                )
            })
            .as_pointer()
            .read())
        )
    };
    object!(b, (CxxVector<bool>), |b| CxxVector::construct(
        (b.clone()),
        (((Rc::new(RefCell::new(CxxInitializerList::new(
            ((Rc::new(RefCell::new(Box::<[_]>::from([true, false, true,])))).decay()),
            3
        ))))
        .as_pointer())
        .bind_parameter_object(),)
    ));
    let i: Value<RandomAccessIterator<bool>> = Rc::new(RefCell::new((*b.borrow()).begin()));
    {
        temporary!(__tmp_13: Value<RandomAccessIterator<bool> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_14: Value<RandomAccessIterator<bool> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        printf!(
            b"%d %d\n",
            (((Indirection::indirection(
                (temporary!(__tmp_13, {
                    let __n: Value<isize> = Rc::new(RefCell::new((l as isize)));
                    Addition::addition(
                        (__tmp_13.as_pointer()),
                        (i.as_pointer()).bind_lvalue_const(),
                        __n.as_pointer().bind_lvalue_const(),
                    )
                }))
                .bind_lvalue_const()
            )
            .as_pointer())
            .read()) as i32),
            (((Indirection::indirection(
                (temporary!(__tmp_14, {
                    let __n: Value<isize> = Rc::new(RefCell::new((p)));
                    Addition::addition(
                        (__tmp_14.as_pointer()),
                        (i.as_pointer()).bind_lvalue_const(),
                        __n.as_pointer().bind_lvalue_const(),
                    )
                }))
                .bind_lvalue_const()
            )
            .as_pointer())
            .read()) as i32)
        )
    };
    {
        let __n: Value<isize> = Rc::new(RefCell::new((l as isize)));
        AdditionAssignment::addition_assignment(
            (i.as_pointer()).bind_lvalue(),
            __n.as_pointer().bind_lvalue_const(),
        )
        .as_pointer()
    };
    {
        let __n: Value<isize> = Rc::new(RefCell::new((1_isize)));
        SubtractionAssignment::subtraction_assignment(
            (i.as_pointer()).bind_lvalue(),
            __n.as_pointer().bind_lvalue_const(),
        )
        .as_pointer()
    };
    {
        temporary!(__tmp_15: Value<RandomAccessIterator<bool> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        printf!(
            b"%d %ld\n",
            ((({
                let __n: Value<isize> = Rc::new(RefCell::new((2_isize)));
                Subscripting::subscripting(
                    (i.as_pointer()).bind_lvalue_const(),
                    __n.as_pointer().bind_lvalue_const(),
                )
                .as_pointer()
            })
            .read()) as i32),
            (({
                let __r: Value<isize> = Rc::new(RefCell::new(0));
                Subtraction::subtraction(
                    __r.as_pointer(),
                    (temporary!(__tmp_15 = Rc::new(RefCell::new((*b.borrow()).end()))))
                        .bind_lvalue_const(),
                    (i.as_pointer()).bind_lvalue_const(),
                );
                __r.as_pointer().read()
            }) as i64)
        )
    };
    let c: Ptr<CxxVector<bool>> = b.as_pointer();
    let j: Value<RandomAccessIterator<bool>> =
        Rc::new(RefCell::new((*c.upgrade().deref()).begin()));
    {
        temporary!(__tmp_16: Value<RandomAccessIterator<bool> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        printf!(
            b"%d %d\n",
            ((Indirection::indirection(
                (temporary!(__tmp_16, {
                    let __n: Value<isize> = Rc::new(RefCell::new((1_isize)));
                    Addition::addition(
                        (__tmp_16.as_pointer()),
                        (j.as_pointer()).bind_lvalue_const(),
                        __n.as_pointer().bind_lvalue_const(),
                    )
                }))
                .bind_lvalue_const()
            )
            .as_pointer()
            .read()) as i32),
            (({
                let __n: Value<isize> = Rc::new(RefCell::new(((l + 1_i64) as isize)));
                Subscripting::subscripting(
                    (j.as_pointer()).bind_lvalue_const(),
                    __n.as_pointer().bind_lvalue_const(),
                )
                .as_pointer()
                .read()
            }) as i32)
        )
    };
    return 0;
}
impl CopyAssignable for std_deque_int__std_allocator_int__ {
    fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        unreachable!("std_deque_int__std_allocator_int__::copy_assign is never defined")
    }
}
impl MoveAssignable for std_deque_int__std_allocator_int__ {
    fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!("std_deque_int__std_allocator_int__::move_assign is never defined")
    }
}
pub fn __cpp2rust_init_globals() {}
