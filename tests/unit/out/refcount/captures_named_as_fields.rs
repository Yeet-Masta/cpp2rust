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
#[derive(Clone, CppRecord, VaArg, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(56)]
pub struct Pair {
    #[offset(0)]
    pub image_id: i32,
    #[offset(4)]
    pub sampler_id: i32,
    #[offset(8)]
    #[byte_size(32)]
    pub name: Vec<i8>,
    #[offset(40)]
    #[byte_size(12)]
    #[array_len(3)]
    pub counts: Box<[i32]>,
}
impl Pair {
    pub fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<Pair>) {
        let _a0 = _a0.as_pointer();
        field!(this, image_id).write({ (*_a0.upgrade().deref()).image_id });
        field!(this, sampler_id).write({ (*_a0.upgrade().deref()).sampler_id });
        field!(this, name).write(field!(_a0, name).with_mut(|__v: &mut Vec<i8>| __v.take_chars()));
        field!(this, counts).write(Box::<[_]>::from(std::array::from_fn::<_, 3, _>(
            |__i: usize| (*_a0.upgrade().deref()).counts[(__i) as usize],
        )));
    }
    pub fn constructor_1(this: Ptr<Self>) {
        field!(this, image_id).write(0_i32);
        field!(this, sampler_id).write(0_i32);
        field!(this, name).write(vec![0]);
        field!(this, counts).write((0..3).map(|_| 0_i32).collect::<Box<[i32]>>());
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(64)]
pub struct Outer {
    #[offset(0)]
    #[byte_size(56)]
    pub pair: Pair,
    #[offset(56)]
    pub value: i32,
}
impl Outer {
    pub fn constructor_1(this: Ptr<Self>) {
        Pair::constructor_1(field_ptr!(this, pair));
        field!(this, value).write(0_i32);
    }
    pub fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<Outer>) {
        let _a0 = _a0.as_pointer();
        Pair::constructor_3(
            field_ptr!(this, pair),
            RvalueRef::bind(field_ptr!(_a0, pair)),
        );
        field!(this, value).write({ (*_a0.upgrade().deref()).value });
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(8)]
pub struct Plain {
    #[offset(0)]
    pub first: i32,
    #[offset(4)]
    pub value: i32,
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    object!(mut v, CxxVector<Pair>, |v| {
        temporary!(__tmp_0: Value<Box<[ Pair ]> > = Rc::new(RefCell::new((0..3).map(|_| ZeroInitialization::zero_init()).collect())));
        CxxVector::construct(
            v,
            (((Rc::new(RefCell::new(CxxInitializerList::new(
                temporary!(
                    __tmp_0 = Rc::new(RefCell::new(Box::<[_]>::from([
                        Pair {
                            image_id: 1,
                            sampler_id: 2,
                            name: {
                                let mut __bytes =
                                    (Ptr::<i8>::from_string_literal(b"a")).to_c_bytes();
                                __bytes.push(0);
                                __bytes
                            },
                            counts: Box::<[_]>::from([1, 2, 3,]),
                        },
                        Pair {
                            image_id: 3,
                            sampler_id: 4,
                            name: {
                                let mut __bytes =
                                    (Ptr::<i8>::from_string_literal(b"b")).to_c_bytes();
                                __bytes.push(0);
                                __bytes
                            },
                            counts: Box::<[_]>::from([4, 5, 6,]),
                        },
                        Pair {
                            image_id: 3,
                            sampler_id: 5,
                            name: {
                                let mut __bytes =
                                    (Ptr::<i8>::from_string_literal(b"c")).to_c_bytes();
                                __bytes.push(0);
                                __bytes
                            },
                            counts: Box::<[_]>::from([7, 8, 9,]),
                        },
                    ])))
                )
                .decay(),
                3,
            ))))
            .as_pointer())
            .bind_parameter_object(),),
        )
    });
    let image_id: Value<i32> = Rc::new(RefCell::new(3));
    let sampler_id: Value<i32> = Rc::new(RefCell::new(5));
    let name: Value<Vec<i8>> = Rc::new(RefCell::new({
        let mut __bytes = (Ptr::<i8>::from_string_literal(b"d")).to_c_bytes();
        __bytes.push(0);
        __bytes
    }));
    let _dtor_name = DestroyGuard::new(&name);
    let counts: Value<i32> = Rc::new(RefCell::new(1));
    let value: Value<i32> = Rc::new(RefCell::new(7));
    let pair: Value<Outer> = Rc::new(RefCell::new(Outer {
        pair: Pair {
            image_id: 9,
            sampler_id: 8,
            name: {
                let mut __bytes = (Ptr::<i8>::from_string_literal(b"z")).to_c_bytes();
                __bytes.push(0);
                __bytes
            },
            counts: Box::<[_]>::from([1, 1, 1]),
        },
        value: 4,
    }));
    let _dtor_pair = DestroyGuard::new(&pair);
    object!(it, RandomAccessIterator<Pair>, |it| {
        temporary!(__tmp_1: Value<RandomAccessIterator<Pair> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_2: Value<RandomAccessIterator<Pair> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(__tmp_1 = Rc::new(RefCell::new((v).begin())));
            temporary!(__tmp_2 = Rc::new(RefCell::new((v).end())));
            find_if_1(
                it.clone(),
                ParameterObject::bind(__tmp_1.as_pointer()),
                ParameterObject::bind(__tmp_2.as_pointer()),
                {
                    lambda!(
                        {
                            let image_id: Value<i32> = Rc::new(RefCell::new(*image_id.borrow()));
                            let sampler_id: Value<i32> =
                                Rc::new(RefCell::new(*sampler_id.borrow()));
                        },
                        |p: LvalueRef<Const<Pair>>| -> bool {
                            let p = p.const_cast();
                            return ({ field!(p, image_id).read() } == { *image_id.borrow() })
                                && ({ field!(p, sampler_id).read() } == { *sampler_id.borrow() });
                        }
                    )
                },
            )
        }
    });
    printf!(
        b"%s\n",
        field_ref!(
            Indirection::indirection((it.as_pointer()).bind_lvalue_const()).as_pointer(),
            name
        )
        .decay()
    );
    let set: Value<FnPtr<fn(LvalueRef<Pair>, LvalueRef<Outer>) -> usize>> = Rc::new(RefCell::new(
        lambda!(
            {
                let image_id: Ptr<i32> = image_id.as_pointer();
                let name: Ptr<Vec<i8>> = name.as_pointer();
                let counts: Ptr<i32> = counts.as_pointer();
                let value: Ptr<i32> = value.as_pointer();
                let pair: Ptr<Outer> = pair.as_pointer();
                let sampler_id: Ptr<i32> = sampler_id.as_pointer();
            },
            |p: LvalueRef<Pair>, o: LvalueRef<Outer>| -> usize {
                let p = p.as_pointer();
                let o = o.as_pointer();
                field!(p, image_id).write(image_id.with_mut(|__v| __v.postfix_inc()));
                {
                    temporary!(__tmp_3: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                    {
                        field!(p, name).write(
                            (temporary!(
                                __tmp_3 = Rc::new(RefCell::new({
                                    let mut __s = { (*name.upgrade().deref()).clone() };
                                    __s.append_chars(((*p.upgrade().deref()).name).chars());
                                    __s
                                }))
                            ))
                            .with_mut(|__v: &mut Vec<i8>| __v.take_chars()),
                        );
                    }
                };
                array_elem!(p, counts, counts.read()).write(counts.read());
                {
                    let __rhs = value.read();
                    field!(o, value).with_mut(|__v| *__v = *__v + __rhs)
                };
                {
                    let __rhs = field!(field!(pair, pair), image_id).read();
                    field!(field!(o, pair), image_id).with_mut(|__v| *__v = *__v + __rhs)
                };
                let mut q: Ptr<i32> = field_ptr!(p, sampler_id);
                {
                    let __rhs = sampler_id.read();
                    q.with_mut(|__v| *__v = *__v + __rhs)
                };
                {
                    image_id.with_mut(|__v| *__v = *__v + field!(pair, value).read())
                };
                return (4_usize as usize).wrapping_add((value.read()) as usize);
            }
        ),
    ));
    let o: Value<Outer> = Rc::new(RefCell::new(Outer {
        pair: Pair {
            image_id: 0,
            sampler_id: 0,
            name: {
                let mut __bytes = (Ptr::<i8>::from_string_literal(b"")).to_c_bytes();
                __bytes.push(0);
                __bytes
            },
            counts: Box::<[_]>::from([0, 0, 0]),
        },
        value: 0,
    }));
    let _dtor_o = DestroyGuard::new(&o);
    printf!(
        b"%zu %zu\n",
        {
            {
                (*set.borrow()).call(
                    LvalueRef::bind((v).element(0_usize)),
                    LvalueRef::bind(o.as_pointer()),
                )
            }
        },
        {
            (*set.borrow()).call(
                LvalueRef::bind(
                    (Indirection::indirection((it.as_pointer()).bind_lvalue_const())).as_pointer(),
                ),
                LvalueRef::bind(o.as_pointer()),
            )
        }
    );
    let nested: Value<FnPtr<fn() -> i32>> = Rc::new(RefCell::new(lambda!(
        {
            let value: Value<i32> = Rc::new(RefCell::new(*value.borrow()));
            let name: Ptr<Vec<i8>> = name.as_pointer();
            let o: Ptr<Outer> = o.as_pointer();
        },
        || -> i32 {
            return {
                ({
                    (lambda!(
                        {
                            let value: Value<i32> = Rc::new(RefCell::new(*value.borrow()));
                            let name: Ptr<Vec<i8>> = (name).clone();
                        },
                        |o: Ptr<Outer>| -> i32 {
                            let o: Value<Ptr<Outer>> = Rc::new(RefCell::new(o));
                            field!(*o.borrow(), value).write({ *value.borrow() });
                            {
                                let mut __tmp_4 = { (*name.upgrade().deref()).clone() };
                                field!(field!(*o.borrow(), pair), name).with_mut(
                                    |__v: &mut Vec<i8>| __v.append_chars((__tmp_4).chars()),
                                );
                            };
                            return {
                                ({
                                    (lambda!(
                                        {
                                            let o: Value<Ptr<Outer>> =
                                                Rc::new(RefCell::new((*o.borrow()).clone()));
                                            let value: Value<i32> =
                                                Rc::new(RefCell::new(*value.borrow()));
                                        },
                                        || -> i32 {
                                            return { field!(*o.borrow(), value).read() } + {
                                                *value.borrow()
                                            };
                                        }
                                    ))
                                    .clone()
                                })
                                .call()
                            };
                        }
                    ))
                    .clone()
                })
                .call((o).clone())
            };
        }
    )));
    printf!(b"%d\n", { (*nested.borrow()).call() });
    {
        let __begin1: Value<RandomAccessIterator<Pair>> = Rc::new(RefCell::new((v).begin()));
        let __end1: Value<RandomAccessIterator<Pair>> = Rc::new(RefCell::new((v).end()));
        'loop_: for _ in Iterator::new(
            (__begin1.as_pointer()).bind_lvalue(),
            (__end1.as_pointer()).bind_lvalue_const(),
        ) {
            let p: Ptr<Pair> =
                (Indirection::indirection((__begin1.as_pointer()).bind_lvalue_const()))
                    .as_pointer();
            printf!(
                b"%d %d %s %d\n",
                field!(p, image_id).read(),
                field!(p, sampler_id).read(),
                field_ref!(p, name).decay(),
                array_elem!(p, counts, 1).read()
            );
        }
    }
    printf!(
        b"%d %d %s %d %s\n",
        { (*o.borrow()).pair.image_id },
        { (*o.borrow()).value },
        field_ref!(field_ptr!(o.as_pointer(), pair), name).decay(),
        *image_id.borrow(),
        name.decay()
    );
    0
}
pub fn find_if_1(
    __return: Ptr<RandomAccessIterator<Pair>>,
    first: ParameterObject<RandomAccessIterator<Pair>>,
    last: ParameterObject<RandomAccessIterator<Pair>>,
    pred: FnPtr<fn(LvalueRef<Const<Pair>>) -> bool>,
) {
    let first = first.as_pointer();
    let last = last.as_pointer();
    let pred: Value<FnPtr<fn(LvalueRef<Const<Pair>>) -> bool>> = Rc::new(RefCell::new(pred));
    'loop_: while (NotEqualComparable::is_not_equal(
        ((first).clone()).bind_lvalue_const(),
        ((last).clone()).bind_lvalue_const(),
    )) && (!({
        (*pred.borrow()).call(LvalueRef::bind(
            (Indirection::indirection(((first).clone()).bind_lvalue_const())).as_pointer(),
        ))
    })) {
        PrefixIncrement::prefix_increment(((first).clone()).bind_lvalue()).as_pointer();
    }
    Constructor::construct(__return.clone(), (((first).clone()).bind_rvalue(),));
    return;
}
pub fn allocator_allocate_2(
    self_: LvalueRef<CxxAllocator<Pair>>,
    mut n: usize,
    mut _a2: AnyPtr,
) -> Ptr<Pair> {
    let self_ = self_.as_pointer();
    return <CxxAllocator<Pair> as Cpp17Allocator>::allocate(((self_).clone()).bind_lvalue(), n);
}
pub fn allocator_max_size_3(_a0: LvalueRef<Const<CxxAllocator<Pair>>>) -> usize {
    let _a0 = _a0.const_cast();
    return (((-1_i32 as usize) as usize).wrapping_div(2_usize) as u64).wrapping_div(56usize as u64)
        as usize;
}
pub fn allocator_construct_4(
    _a0: LvalueRef<CxxAllocator<Pair>>,
    mut object: Ptr<Pair>,
    args: LvalueRef<Const<Pair>>,
) {
    let _a0 = _a0.as_pointer();
    let args = args.const_cast();
    {
        let __p = ((object).to_any()).reinterpret_cast::<Pair>();
        (__p.clone()).write({ (*args.upgrade().deref()).clone() });
        __p
    };
}
pub fn allocator_construct_5(
    _a0: LvalueRef<CxxAllocator<Pair>>,
    mut object: Ptr<Pair>,
    args: RvalueRef<Pair>,
) {
    let _a0 = _a0.as_pointer();
    let args = args.as_pointer();
    {
        let __p = ((object).to_any()).reinterpret_cast::<Pair>();
        Pair::constructor_3(__p.clone(), RvalueRef::bind((args).clone()));
        __p
    };
}
pub fn allocator_destroy_6(_a0: LvalueRef<CxxAllocator<Pair>>, mut object: Ptr<Pair>) {
    let _a0 = _a0.as_pointer();
    Destructible::destroy(ReferenceBinding::bind_lvalue((object).clone()));
}
impl Constructor<(LvalueRef<Const<Self>>,)> for Pair {
    fn construct(__return: Ptr<Self>, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.const_cast();
        __return.write({ (*args.upgrade().deref()).clone() });
    }
}
impl Constructor<(RvalueRef<Self>,)> for Pair {
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        Pair::constructor_3(__return.clone(), RvalueRef::bind((args).clone()));
    }
}
pub fn __cpp2rust_init_globals() {}
