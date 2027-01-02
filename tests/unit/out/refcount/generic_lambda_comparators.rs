extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
pub fn mk_0(c: LvalueRef<FnPtr<fn(i32, i32) -> bool>>) -> FnPtr<Generic> {
    let c = c.as_pointer();
    return lambda!(
        Generic,
        {
            let c: Ptr<FnPtr<fn(i32, i32) -> bool>> = (c).clone();
        },
        |a: LvalueRef<i32>, b: LvalueRef<i32>| -> bool {
            let a = a.as_pointer();
            let b = b.as_pointer();
            return { ({ (*c.upgrade().deref()).clone() }).call(a.read(), b.read()) };
        },
        |a: LvalueRef<i32>, b: LvalueRef<Const<i32>>| -> bool {
            let a = a.as_pointer();
            let b = b.const_cast();
            return { ({ (*c.upgrade().deref()).clone() }).call(a.read(), b.read()) };
        },
        |a: LvalueRef<Const<i32>>, b: LvalueRef<i32>| -> bool {
            let a = a.const_cast();
            let b = b.as_pointer();
            return { ({ (*c.upgrade().deref()).clone() }).call(a.read(), b.read()) };
        },
        |a: LvalueRef<Const<i32>>, b: LvalueRef<Const<i32>>| -> bool {
            let a = a.const_cast();
            let b = b.const_cast();
            return { ({ (*c.upgrade().deref()).clone() }).call(a.read(), b.read()) };
        }
    );
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    object!(mut v, CxxVector<i32>, |v| CxxVector::construct(
        v,
        (((Rc::new(RefCell::new(CxxInitializerList::new(
            (Rc::new(RefCell::new(Box::<[_]>::from([5, 3, 1, 4,])))).decay(),
            4
        ))))
        .as_pointer())
        .bind_parameter_object(),)
    ));
    {
        temporary!(__tmp_0: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_1: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(__tmp_0 = Rc::new(RefCell::new((v).begin())));
            temporary!(__tmp_1 = Rc::new(RefCell::new((v).end())));
            sort_1(
                ParameterObject::bind(__tmp_0.as_pointer()),
                ParameterObject::bind(__tmp_1.as_pointer()),
                lambda!(Generic, {}, |mut a: i32, mut b: i32| -> bool {
                    return a > b;
                }),
            )
        }
    };
    printf!(b"%d\n", (v).element(0_usize).read());
    {
        temporary!(__tmp_2: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_3: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(__tmp_2 = Rc::new(RefCell::new((v).begin())));
            temporary!(__tmp_3 = Rc::new(RefCell::new((v).end())));
            sort_2(
                ParameterObject::bind(__tmp_2.as_pointer()),
                ParameterObject::bind(__tmp_3.as_pointer()),
                lambda!(
                    Generic,
                    {},
                    |a: LvalueRef<i32>, b: LvalueRef<i32>| -> bool {
                        let a = a.as_pointer();
                        let b = b.as_pointer();
                        return { a.read() } < { b.read() };
                    },
                    |a: LvalueRef<i32>, b: LvalueRef<Const<i32>>| -> bool {
                        let a = a.as_pointer();
                        let b = b.const_cast();
                        return { a.read() } < { b.read() };
                    },
                    |a: LvalueRef<Const<i32>>, b: LvalueRef<i32>| -> bool {
                        let a = a.const_cast();
                        let b = b.as_pointer();
                        return { a.read() } < { b.read() };
                    },
                    |a: LvalueRef<Const<i32>>, b: LvalueRef<Const<i32>>| -> bool {
                        let a = a.const_cast();
                        let b = b.const_cast();
                        return { a.read() } < { b.read() };
                    }
                ),
            )
        }
    };
    printf!(b"%d\n", (v).element(0_usize).read());
    let less: Value<FnPtr<fn(i32, i32) -> bool>> =
        Rc::new(RefCell::new(FnPtr::<fn(i32, i32) -> bool>::new(
            |mut a: i32, mut b: i32| -> bool {
                {
                    return a > b;
                }
            },
        )));
    {
        temporary!(__tmp_4: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_5: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(__tmp_4 = Rc::new(RefCell::new((v).begin())));
            temporary!(__tmp_5 = Rc::new(RefCell::new((v).end())));
            sort_3(
                ParameterObject::bind(__tmp_4.as_pointer()),
                ParameterObject::bind(__tmp_5.as_pointer()),
                { mk_0(LvalueRef::bind(less.as_pointer())) },
            )
        }
    };
    printf!(b"%d\n", (v).element(0_usize).read());
    0
}
pub fn sort_1(
    first: ParameterObject<RandomAccessIterator<i32>>,
    last: ParameterObject<RandomAccessIterator<i32>>,
    comp: FnPtr<Generic>,
) {
    let first = first.as_pointer();
    let last = last.as_pointer();
    let comp: Value<FnPtr<Generic>> = Rc::new(RefCell::new(comp));
    {
        temporary!(__tmp_6: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_7: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(
                __tmp_6,
                Constructor::construct(
                    __tmp_6.as_pointer(),
                    (((first).clone()).bind_lvalue_const(),)
                )
            );
            temporary!(
                __tmp_7,
                Constructor::construct(
                    __tmp_7.as_pointer(),
                    (((last).clone()).bind_lvalue_const(),)
                )
            );
            stable_sort_generic_4(
                ParameterObject::bind(__tmp_6.as_pointer()),
                ParameterObject::bind(__tmp_7.as_pointer()),
                { (*comp.borrow()).copy_from() },
            )
        }
    };
}
pub fn sort_2(
    first: ParameterObject<RandomAccessIterator<i32>>,
    last: ParameterObject<RandomAccessIterator<i32>>,
    comp: FnPtr<Generic>,
) {
    let first = first.as_pointer();
    let last = last.as_pointer();
    let comp: Value<FnPtr<Generic>> = Rc::new(RefCell::new(comp));
    {
        temporary!(__tmp_8: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_9: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(
                __tmp_8,
                Constructor::construct(
                    __tmp_8.as_pointer(),
                    (((first).clone()).bind_lvalue_const(),)
                )
            );
            temporary!(
                __tmp_9,
                Constructor::construct(
                    __tmp_9.as_pointer(),
                    (((last).clone()).bind_lvalue_const(),)
                )
            );
            stable_sort_generic_5(
                ParameterObject::bind(__tmp_8.as_pointer()),
                ParameterObject::bind(__tmp_9.as_pointer()),
                { (*comp.borrow()).copy_from() },
            )
        }
    };
}
pub fn sort_3(
    first: ParameterObject<RandomAccessIterator<i32>>,
    last: ParameterObject<RandomAccessIterator<i32>>,
    comp: FnPtr<Generic>,
) {
    let first = first.as_pointer();
    let last = last.as_pointer();
    let comp: Value<FnPtr<Generic>> = Rc::new(RefCell::new(comp));
    {
        temporary!(__tmp_10: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_11: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(
                __tmp_10,
                Constructor::construct(
                    __tmp_10.as_pointer(),
                    (((first).clone()).bind_lvalue_const(),)
                )
            );
            temporary!(
                __tmp_11,
                Constructor::construct(
                    __tmp_11.as_pointer(),
                    (((last).clone()).bind_lvalue_const(),)
                )
            );
            stable_sort_generic_6(
                ParameterObject::bind(__tmp_10.as_pointer()),
                ParameterObject::bind(__tmp_11.as_pointer()),
                { (*comp.borrow()).copy_from() },
            )
        }
    };
}
pub fn stable_sort_generic_4(
    first: ParameterObject<RandomAccessIterator<i32>>,
    last: ParameterObject<RandomAccessIterator<i32>>,
    comp: FnPtr<Generic>,
) {
    let first = first.as_pointer();
    let last = last.as_pointer();
    let comp: Value<FnPtr<Generic>> = Rc::new(RefCell::new(comp));
    {
        temporary!(__tmp_12: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_13: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        stable_sort(
            (temporary!(
                __tmp_12,
                Constructor::construct(
                    __tmp_12.as_pointer(),
                    (((first).clone()).bind_lvalue_const(),)
                )
            ))
            .bind_parameter_object(),
            (temporary!(
                __tmp_13,
                Constructor::construct(
                    __tmp_13.as_pointer(),
                    (((last).clone()).bind_lvalue_const(),)
                )
            ))
            .bind_parameter_object(),
            ((Rc::new(RefCell::new(lambda!(
                {
                    let comp: Ptr<FnPtr<Generic>> = comp.as_pointer();
                },
                |a: LvalueRef<Const<i32>>, b: LvalueRef<Const<i32>>| -> bool {
                    let a = a.const_cast();
                    let b = b.const_cast();
                    return {
                        (*comp.upgrade().deref())
                            .spec::<fn(i32, i32) -> bool>(0)
                            .call(a.read(), b.read())
                    };
                }
            ))))
            .as_pointer())
            .bind_parameter_object(),
        )
    };
}
pub fn stable_sort_generic_5(
    first: ParameterObject<RandomAccessIterator<i32>>,
    last: ParameterObject<RandomAccessIterator<i32>>,
    comp: FnPtr<Generic>,
) {
    let first = first.as_pointer();
    let last = last.as_pointer();
    let comp: Value<FnPtr<Generic>> = Rc::new(RefCell::new(comp));
    {
        temporary!(__tmp_14: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_15: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        stable_sort(
            (temporary!(
                __tmp_14,
                Constructor::construct(
                    __tmp_14.as_pointer(),
                    (((first).clone()).bind_lvalue_const(),)
                )
            ))
            .bind_parameter_object(),
            (temporary!(
                __tmp_15,
                Constructor::construct(
                    __tmp_15.as_pointer(),
                    (((last).clone()).bind_lvalue_const(),)
                )
            ))
            .bind_parameter_object(),
            ((Rc::new(RefCell::new(lambda!(
                {
                    let comp: Ptr<FnPtr<Generic>> = comp.as_pointer();
                },
                |a: LvalueRef<Const<i32>>, b: LvalueRef<Const<i32>>| -> bool {
                    let a = a.const_cast();
                    let b = b.const_cast();
                    return {
                        (*comp.upgrade().deref())
                            .spec::<fn(LvalueRef<Const<i32>>, LvalueRef<Const<i32>>) -> bool>(3)
                            .call(LvalueRef::bind((a).clone()), LvalueRef::bind((b).clone()))
                    };
                }
            ))))
            .as_pointer())
            .bind_parameter_object(),
        )
    };
}
pub fn stable_sort_generic_6(
    first: ParameterObject<RandomAccessIterator<i32>>,
    last: ParameterObject<RandomAccessIterator<i32>>,
    comp: FnPtr<Generic>,
) {
    let first = first.as_pointer();
    let last = last.as_pointer();
    let comp: Value<FnPtr<Generic>> = Rc::new(RefCell::new(comp));
    {
        temporary!(__tmp_16: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_17: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        stable_sort(
            (temporary!(
                __tmp_16,
                Constructor::construct(
                    __tmp_16.as_pointer(),
                    (((first).clone()).bind_lvalue_const(),)
                )
            ))
            .bind_parameter_object(),
            (temporary!(
                __tmp_17,
                Constructor::construct(
                    __tmp_17.as_pointer(),
                    (((last).clone()).bind_lvalue_const(),)
                )
            ))
            .bind_parameter_object(),
            ((Rc::new(RefCell::new(lambda!(
                {
                    let comp: Ptr<FnPtr<Generic>> = comp.as_pointer();
                },
                |a: LvalueRef<Const<i32>>, b: LvalueRef<Const<i32>>| -> bool {
                    let a = a.const_cast();
                    let b = b.const_cast();
                    return {
                        (*comp.upgrade().deref())
                            .spec::<fn(LvalueRef<Const<i32>>, LvalueRef<Const<i32>>) -> bool>(3)
                            .call(LvalueRef::bind((a).clone()), LvalueRef::bind((b).clone()))
                    };
                }
            ))))
            .as_pointer())
            .bind_parameter_object(),
        )
    };
}
pub fn allocator_allocate_7(
    self_: LvalueRef<CxxAllocator<i32>>,
    mut n: usize,
    mut _a2: AnyPtr,
) -> Ptr<i32> {
    let self_ = self_.as_pointer();
    return <CxxAllocator<i32> as Cpp17Allocator>::allocate(((self_).clone()).bind_lvalue(), n);
}
pub fn allocator_max_size_8(_a0: LvalueRef<Const<CxxAllocator<i32>>>) -> usize {
    let _a0 = _a0.const_cast();
    return (((-1_i32 as usize) as usize).wrapping_div(2_usize) as u64)
        .wrapping_div(::std::mem::size_of::<i32>() as u64) as usize;
}
pub fn allocator_construct_9(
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
pub fn allocator_construct_10(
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
pub fn allocator_destroy_11(_a0: LvalueRef<CxxAllocator<i32>>, mut object: Ptr<i32>) {
    let _a0 = _a0.as_pointer();
}
pub fn __cpp2rust_init_globals() {}
