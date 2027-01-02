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
#[derive(Clone, CppRecord, VaArg, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
#[byte_size(4)]
pub struct Noisy {
    #[offset(0)]
    pub v: i32,
}
impl Noisy {
    pub fn constructor_1(this: Ptr<Self>) {
        field!(this, v).write(3);
        {
            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put('+' as i8));
        };
    }
}
impl Destructible for Noisy {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        {
            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put('-' as i8));
        };
    }
}
pub fn total_0(mut p: Ptr<i32>, mut n: i32) -> i32 {
    let mut s: i32 = 0_i32;
    {
        let mut i: i32 = 0;
        'loop_: while i < n {
            'for_body: {
                s += elem!(p, i).read();
            }
            i.prefix_inc();
        }
    }
    return s;
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    let n: Value<i32> = Rc::new(RefCell::new(0_i32));
    (*n.borrow_mut()) = 5;
    let __length0: Value<i64> = Rc::new(RefCell::new((*n.borrow()) as i64));
    let __array1: Value<Box<[i32]>> = Rc::new(RefCell::new(
        (0..(*__length0.borrow()))
            .map(|_| 0_i32)
            .collect::<Box<[i32]>>(),
    ));
    let a: Value<Ptr<i32>> = Rc::new(RefCell::new(__array1.decay()));
    {
        let mut i: i32 = 0;
        'loop_: while i < (*n.borrow()) {
            'for_body: {
                elem!(*a.borrow(), i).write((i * 7) % 5);
            }
            i.prefix_inc();
        }
    }
    {
        temporary!(__tmp_0: Value<Ptr< i32 > > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_1: Value<Ptr< i32 > > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __first = (temporary!(__tmp_0 = Rc::new(RefCell::new((*a.borrow()).clone()))))
                .bind_parameter_object();
            let __last = (temporary!(
                __tmp_1 = Rc::new(RefCell::new((*a.borrow()).offset((*n.borrow()) as isize)))
            ))
            .bind_parameter_object();
            let __distance: Value<isize> = Rc::new(RefCell::new(0));
            Subtraction::subtraction(
                __distance.as_pointer(),
                __last.as_pointer().bind_lvalue_const(),
                __first.as_pointer().bind_lvalue_const(),
            );
            let __n: isize = __distance.as_pointer().read();
            let __at = |__i: isize| -> Ptr<i32> {
                let __index: Value<isize> = Rc::new(RefCell::new(__i));
                Subscripting::subscripting(
                    __first.as_pointer().bind_lvalue_const(),
                    __index.as_pointer().bind_lvalue_const(),
                )
                .as_pointer()
            };
            let mut __order: Vec<isize> = (0..__n).collect();
            __order.sort_by(|&__x, &__y| cpp_cmp(&__at(__x).into(), &__at(__y).into()));
            reorder(__order, __at);
        }
    };
    {
        let mut __range1: Ptr<i32> = (*a.borrow()).clone();
        let __begin1: Value<Ptr<i32>> = Rc::new(RefCell::new((__range1).clone()));
        let __end1: Value<Ptr<i32>> = Rc::new(RefCell::new(
            __range1.offset(
                ((((*__length0.borrow()) as usize)
                    .wrapping_mul(::std::mem::size_of::<i32>() as usize))
                .wrapping_div(::std::mem::size_of::<i32>() as usize)) as isize,
            ),
        ));
        'loop_: for _ in Iterator::new(
            (__begin1.as_pointer()).bind_lvalue(),
            (__end1.as_pointer()).bind_lvalue_const(),
        ) {
            let mut x: i32 = (*__begin1.borrow()).read();
            {
                {
                    libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(x));
                };
                {
                    libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(' ' as i8));
                }
            };
        }
    }
    {
        {
            let mut __tmp_2 = { { total_0({ (*a.borrow()).clone() }, { *n.borrow() }) } };
            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(__tmp_2));
        };
        {
            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put('\n' as i8));
        }
    };
    let mut __length2: i64 = (*n.borrow()) as i64;
    let mut __array3: Ptr<Vec<i8>> = Ptr::alloc_array(
        (0..(__length2 as usize))
            .map(|_| vec![0])
            .collect::<Box<[Vec<i8>]>>(),
    );
    let _dtor___array3 = {
        let __array3 = __array3.clone();
        ScopeGuard::new(move || {
            {
                let __p = (__array3).clone();
                if !__p.is_null() {
                    for __i in (0..__p.len()).rev() {
                        Destructible::destroy(ReferenceBinding::bind_lvalue(
                            __p.offset(__i as isize),
                        ));
                    }
                    __p.delete();
                }
            };
        })
    };
    let mut s: Ptr<Vec<i8>> = (__array3).clone();
    {
        let __s = (Ptr::<i8>::from_string_literal(b"one")).to_c_bytes();
        elem!(s, 1).with_mut(|__v: &mut Vec<i8>| __v.replace_chars(0, usize::MAX, &__s));
    };
    {
        let __s = (Ptr::<i8>::from_string_literal(b"four")).to_c_bytes();
        elem!(s, 4).with_mut(|__v: &mut Vec<i8>| __v.append_chars(&__s));
    };
    {
        let mut __range1: Ptr<Vec<i8>> = (s).clone();
        let __begin1: Value<Ptr<Vec<i8>>> = Rc::new(RefCell::new((__range1).clone()));
        let __end1: Value<Ptr<Vec<i8>>> = Rc::new(RefCell::new(__range1.offset(
            (((__length2 as usize).wrapping_mul(32usize as usize)).wrapping_div(32usize as usize))
                as isize,
        )));
        'loop_: for _ in Iterator::new(
            (__begin1.as_pointer()).bind_lvalue(),
            (__end1.as_pointer()).bind_lvalue_const(),
        ) {
            let t: Ptr<Vec<i8>> = (*__begin1.borrow()).clone();
            {
                {
                    {
                        libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put('[' as i8));
                    };
                    {
                        libcc2rs::cout().with_mut(|__v: &mut Stream| {
                            __v.put_str(&string_bytes(&(*t.upgrade().deref())))
                        });
                    }
                };
                {
                    libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(']' as i8));
                }
            };
        }
    }
    {
        libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put('\n' as i8));
    };
    {
        let mut __length4: i64 = (3 + (((*n.borrow()) > 4) as i32)) as i64;
        let mut __array5: Ptr<Noisy> = {
            let __n = (__length4 as usize) as usize;
            let __p = Ptr::alloc_array(
                (0..__n)
                    .map(|_| <Noisy as ZeroInitialization>::zero_init())
                    .collect::<Box<[Noisy]>>(),
            );
            for __i in 0..__n {
                Noisy::constructor_1(__p.offset(__i));
            }
            __p
        };
        let _dtor___array5 = {
            let __array5 = __array5.clone();
            ScopeGuard::new(move || {
                {
                    let __p = (__array5).clone();
                    if !__p.is_null() {
                        for __i in (0..__p.len()).rev() {
                            Destructible::destroy(ReferenceBinding::bind_lvalue(
                                __p.offset(__i as isize),
                            ));
                        }
                        __p.delete();
                    }
                };
            })
        };
        let mut many: Ptr<Noisy> = (__array5).clone();
        {
            let mut __tmp_3 = { field!(elem!(many, 2), v).read() };
            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(__tmp_3));
        };
    }
    {
        libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put('\n' as i8));
    };
    let mut m: i32 = 3;
    let mut __length6: i64 = (*n.borrow()) as i64;
    let mut __length7: i64 = m as i64;
    let dp: Value<Box<[i64]>> = Rc::new(RefCell::new(
        (0..(__length6 * __length7))
            .map(|_| 0_i64)
            .collect::<Box<[i64]>>(),
    ));
    {
        let mut i: i32 = 0;
        'loop_: while i < (*n.borrow()) {
            'for_body: {
                {
                    let mut j: i32 = 0;
                    'loop_: while j < m {
                        'for_body: {
                            elem!(dp.decay().offset(((i as i64) * __length7) as isize), j).write(
                                if (i != 0) || (j != 0) {
                                    (if i != 0 {
                                        elem!(
                                            dp.decay()
                                                .offset((((i - 1) as i64) * __length7) as isize),
                                            j
                                        )
                                        .read()
                                    } else {
                                        0_i64
                                    }) + (if j != 0 {
                                        elem!(
                                            dp.decay().offset(((i as i64) * __length7) as isize),
                                            j - 1
                                        )
                                        .read()
                                    } else {
                                        0_i64
                                    })
                                } else {
                                    1_i64
                                },
                            );
                        }
                        j.prefix_inc();
                    }
                }
            }
            i.prefix_inc();
        }
    }
    {
        {
            {
                {
                    let mut __tmp_4 = {
                        elem!(
                            dp.decay()
                                .offset(((((*n.borrow()) - 1) as i64) * __length7) as isize),
                            m - 1
                        )
                        .read()
                    };
                    libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(__tmp_4));
                };
                {
                    libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(' ' as i8));
                }
            };
            {
                libcc2rs::cout().with_mut(|__v: &mut Stream| {
                    __v.put(
                        (((__length6 * __length7) as usize)
                            .wrapping_mul(::std::mem::size_of::<i64>() as usize))
                            as u64,
                    )
                });
            }
        };
        {
            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put('\n' as i8));
        }
    };
    {
        let mut __range1: Ptr<i64> = dp.decay();
        let __begin1: Value<Ptr<i64>> = Rc::new(RefCell::new((__range1).clone()));
        let __end1: Value<Ptr<i64>> = Rc::new(RefCell::new(
            __range1.offset(
                ((((((__length6 * __length7) as usize)
                    .wrapping_mul(::std::mem::size_of::<i64>() as usize))
                .wrapping_div(
                    (__length7 as usize).wrapping_mul(::std::mem::size_of::<i64>() as usize),
                )) as i64)
                    * __length7) as isize,
            ),
        ));
        'loop_: while { (*__begin1.borrow()).clone() } != { (*__end1.borrow()).clone() } {
            'for_body: {
                let mut row: Ptr<i64> = (*__begin1.borrow()).clone();
                {
                    {
                        let mut __tmp_5 = { elem!(row, 1).read() };
                        libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(__tmp_5));
                    };
                    {
                        libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(' ' as i8));
                    }
                };
            }
            (*__begin1.borrow_mut()) += __length7;
        }
    }
    {
        libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put('\n' as i8));
    };
    let mut __length8: i64 = (*n.borrow()) as i64;
    let mut __array9: Ptr<CxxVector<i32>> = Ptr::alloc_array(
        (0..(__length8 as usize))
            .map(|_| CxxVector::zero_init())
            .collect::<Box<[CxxVector<i32>]>>(),
    );
    let _dtor___array9 = {
        let __array9 = __array9.clone();
        ScopeGuard::new(move || {
            {
                let __p = (__array9).clone();
                if !__p.is_null() {
                    for __i in (0..__p.len()).rev() {
                        Destructible::destroy(ReferenceBinding::bind_lvalue(
                            __p.offset(__i as isize),
                        ));
                    }
                    __p.delete();
                }
            };
        })
    };
    let mut g: Ptr<CxxVector<i32>> = (__array9).clone();
    CxxVector::push_back((g.offset((2) as isize)).bind_lvalue(), 4);
    CxxVector::push_back((g.offset((2) as isize)).bind_lvalue(), 5);
    {
        match (
            {
                let mut __tmp_7 = { ((*elem!(g, 2).upgrade().deref()).size()) as u64 };
                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(__tmp_7));
                libcc2rs::cout()
            },
            { ((*elem!(g, 0).upgrade().deref()).size()) as u64 },
        ) {
            (__tmp_6, mut __tmp_8) => {
                __tmp_6.with_mut(|__v: &mut Stream| __v.put(__tmp_8));
            }
        };
        {
            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put('\n' as i8));
        }
    };
    let f: Value<FnPtr<fn(i32) -> i32>> = Rc::new(RefCell::new(lambda!(
        {
            let a: Ptr<Ptr<i32>> = a.as_pointer();
            let n: Ptr<i32> = n.as_pointer();
            let __length0: Value<i64> = Rc::new(RefCell::new(*__length0.borrow()));
        },
        |mut i: i32| -> i32 {
            return { elem!(a.read(), i).read() } + { n.read() };
        }
    )));
    {
        {
            let mut __tmp_9 = { { (*f.borrow()).call(2) } };
            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(__tmp_9));
        };
        {
            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put('\n' as i8));
        }
    };
    object!(mut v, CxxVector<i32>, |v| CxxVector::construct_range(
        v,
        ((Rc::new(RefCell::new((*a.borrow()).clone()))).as_pointer()).bind_parameter_object(),
        ((Rc::new(RefCell::new(
            (*a.borrow()).offset(
                ((((*__length0.borrow()) as usize)
                    .wrapping_mul(::std::mem::size_of::<i32>() as usize))
                .wrapping_div(::std::mem::size_of::<i32>() as usize)) as isize
            )
        )))
        .as_pointer())
        .bind_parameter_object(),
        ()
    ));
    {
        temporary!(__tmp_13: Value<Ptr< i32 > > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_14: Value<Ptr< i32 > > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            match (
                {
                    let mut __tmp_11 = { ((v).size()) as u64 };
                    libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(__tmp_11));
                    libcc2rs::cout()
                },
                {
                    ({
                        let __v: Value<Ptr<i32>> =
                            Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                        {
                            let __it = (temporary!(
                                __tmp_13 = Rc::new(RefCell::new((*a.borrow()).clone()))
                            ))
                            .bind_parameter_object();
                            let __last = (temporary!(
                                __tmp_14 = Rc::new(RefCell::new(
                                    (*a.borrow()).offset((*n.borrow()) as isize)
                                ))
                            ))
                            .bind_parameter_object();
                            object!(__best, Ptr<i32>, |__this| Constructor::construct(
                                __this,
                                (__it.as_pointer().bind_lvalue_const(),)
                            ));
                            if NotEqualComparable::is_not_equal(
                                __it.as_pointer().bind_lvalue_const(),
                                __last.as_pointer().bind_lvalue_const(),
                            ) {
                                PrefixIncrement::prefix_increment(__it.as_pointer().bind_lvalue());
                                while NotEqualComparable::is_not_equal(
                                    __it.as_pointer().bind_lvalue_const(),
                                    __last.as_pointer().bind_lvalue_const(),
                                ) {
                                    if LessThanComparable::is_less(
                                        Indirection::indirection(
                                            __best.as_pointer().bind_lvalue_const(),
                                        ),
                                        Indirection::indirection(
                                            __it.as_pointer().bind_lvalue_const(),
                                        ),
                                    ) {
                                        CopyAssignable::copy_assign(
                                            __best.as_pointer().bind_lvalue(),
                                            __it.as_pointer().bind_lvalue_const(),
                                        );
                                    }
                                    PrefixIncrement::prefix_increment(
                                        __it.as_pointer().bind_lvalue(),
                                    );
                                }
                            }
                            Constructor::construct(
                                __v.as_pointer(),
                                (__best.as_pointer().bind_rvalue(),),
                            );
                        };
                        Rc::try_unwrap(__v).ok().unwrap().into_inner()
                    }
                    .read())
                },
            ) {
                (__tmp_10, mut __tmp_12) => {
                    __tmp_10.with_mut(|__v: &mut Stream| __v.put(__tmp_12));
                }
            };
            {
                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put('\n' as i8));
            }
        }
    };
    let mut __length10: i64 = ((*n.borrow()) + 1) as i64;
    let seen: Value<Box<[bool]>> = Rc::new(RefCell::new(
        (0..__length10).map(|_| false).collect::<Box<[bool]>>(),
    ));
    {
        temporary!(__tmp_15: Value<Ptr< bool > > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_16: Value<Ptr< bool > > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __it = (temporary!(__tmp_15 = Rc::new(RefCell::new(seen.decay()))))
                .bind_parameter_object();
            let __last = (temporary!(
                __tmp_16 = Rc::new(RefCell::new(
                    seen.decay()
                        .offset((*n.borrow()) as isize)
                        .offset((1) as isize)
                ))
            ))
            .bind_parameter_object();
            let __value = <bool>::reference_from(false);
            while NotEqualComparable::is_not_equal(
                __it.as_pointer().bind_lvalue_const(),
                __last.as_pointer().bind_lvalue_const(),
            ) {
                <bool as AssignableFrom<_>>::assign_from(
                    Indirection::indirection(__it.as_pointer().bind_lvalue_const()),
                    __value.clone(),
                );
                PrefixIncrement::prefix_increment(__it.as_pointer().bind_lvalue());
            }
        }
    };
    (*seen.borrow_mut())[(*n.borrow()) as usize] = true;
    {
        temporary!(__tmp_18: Value<bool > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            {
                let mut __tmp_17 = {
                    ({
                        temporary!(__tmp_18 = Rc::new(RefCell::new(true)));
                        count_1(
                            seen.decay(),
                            {
                                seen.decay()
                                    .offset((*n.borrow()) as isize)
                                    .offset((1) as isize)
                            },
                            LvalueRef::bind(__tmp_18.as_pointer()),
                        )
                    }) as i64
                };
                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(__tmp_17));
            };
            {
                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put('\n' as i8));
            }
        }
    };
    0
}
pub fn count_1(mut first: Ptr<bool>, mut last: Ptr<bool>, value: LvalueRef<Const<bool>>) -> isize {
    let value = value.const_cast();
    let mut n: isize = 0_isize;
    'loop_: while { (first).clone() } != { (last).clone() } {
        'for_body: {
            if { (first.read()) as i32 } == { (value.read()) as i32 } {
                n.prefix_inc();
            }
        }
        first.prefix_inc();
    }
    return n;
}
pub fn allocator_allocate_2(
    self_: LvalueRef<CxxAllocator<i32>>,
    mut n: usize,
    mut _a2: AnyPtr,
) -> Ptr<i32> {
    let self_ = self_.as_pointer();
    return <CxxAllocator<i32> as Cpp17Allocator>::allocate(((self_).clone()).bind_lvalue(), n);
}
pub fn allocator_max_size_3(_a0: LvalueRef<Const<CxxAllocator<i32>>>) -> usize {
    let _a0 = _a0.const_cast();
    return (((-1_i32 as usize) as usize).wrapping_div(2_usize) as u64)
        .wrapping_div(::std::mem::size_of::<i32>() as u64) as usize;
}
pub fn allocator_construct_4(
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
pub fn allocator_construct_5(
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
pub fn allocator_destroy_6(_a0: LvalueRef<CxxAllocator<i32>>, mut object: Ptr<i32>) {
    let _a0 = _a0.as_pointer();
}
pub fn __cpp2rust_init_globals() {}
