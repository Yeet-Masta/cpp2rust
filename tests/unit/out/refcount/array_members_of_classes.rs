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
#[byte_size(64)]
pub struct A {
    #[offset(0)]
    #[byte_size(64)]
    #[array_len(2)]
    pub t: Box<[Vec<i8>]>,
}
impl A {
    pub fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<A>) {
        let _a0 = _a0.as_pointer();
        field!(this, t).write(Box::<[_]>::from(std::array::from_fn::<_, 2, _>(
            |__i: usize| index!(field!(_a0, t), __i).with_mut(|__v: &mut Vec<i8>| __v.take_chars()),
        )));
    }
    pub fn constructor_1(this: Ptr<Self>) {
        field!(this, t).write((0..2).map(|_| vec![0]).collect::<Box<[Vec<i8>]>>());
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(216)]
pub struct B {
    #[offset(0)]
    #[byte_size(64)]
    #[array_len(2)]
    pub t: Box<[Vec<i8>]>,
    #[offset(64)]
    pub x: i32,
    #[offset(72)]
    #[byte_size(144)]
    #[array_len(2, 3)]
    pub v: Box<[Box<[CxxVector<i32>]>]>,
}
impl B {
    pub fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<B>) {
        let _a0 = _a0.as_pointer();
        field!(this, t).write(Box::<[_]>::from(std::array::from_fn::<_, 2, _>(
            |__i: usize| index!(field!(_a0, t), __i).with_mut(|__v: &mut Vec<i8>| __v.take_chars()),
        )));
        field!(this, x).write({ (*_a0.upgrade().deref()).x });
        for __tmp_0 in 0..2 {
            for __tmp_1 in 0..3 {
                CxxVector::construct(
                    field_ptr!(this, v)
                        .decay()
                        .offset(__tmp_0)
                        .decay()
                        .offset(__tmp_1),
                    ((array_field_ptr!(_a0, v)
                        .offset(__tmp_0)
                        .decay()
                        .offset(__tmp_1))
                    .bind_rvalue(),),
                );
            }
        }
    }
    pub fn constructor_1(this: Ptr<Self>) {
        field!(this, t).write((0..2).map(|_| vec![0]).collect::<Box<[Vec<i8>]>>());
        field!(this, x).write(1);
        field!(this, v).write(
            (0..2)
                .map(|_| {
                    (0..3)
                        .map(|_| CxxVector::zero_init())
                        .collect::<Box<[CxxVector<i32>]>>()
                })
                .collect::<Box<[Box<[CxxVector<i32>]>]>>(),
        );
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(64)]
pub struct C {
    #[offset(0)]
    #[byte_size(64)]
    #[array_len(2)]
    pub t: Box<[Vec<i8>]>,
}
impl C {
    pub fn constructor_1(this: Ptr<Self>) {
        field!(this, t).write((0..2).map(|_| vec![0]).collect::<Box<[Vec<i8>]>>());
    }
    pub fn constructor_4(this: Ptr<Self>, _a0: RvalueRef<C>) {
        let _a0 = _a0.as_pointer();
        field!(this, t).write(Box::<[_]>::from(std::array::from_fn::<_, 2, _>(
            |__i: usize| index!(field!(_a0, t), __i).with_mut(|__v: &mut Vec<i8>| __v.take_chars()),
        )));
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(128)]
pub struct D {
    #[offset(0)]
    #[byte_size(64)]
    #[array_len(2)]
    pub t: Box<[Vec<i8>]>,
    #[offset(64)]
    #[byte_size(64)]
    #[array_len(2)]
    pub u: Box<[Vec<i8>]>,
}
impl D {
    pub fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<D>) {
        let _a0 = _a0.as_pointer();
        field!(this, t).write(Box::<[_]>::from(std::array::from_fn::<_, 2, _>(
            |__i: usize| index!(field!(_a0, t), __i).with_mut(|__v: &mut Vec<i8>| __v.take_chars()),
        )));
        field!(this, u).write(Box::<[_]>::from(std::array::from_fn::<_, 2, _>(
            |__i: usize| index!(field!(_a0, u), __i).with_mut(|__v: &mut Vec<i8>| __v.take_chars()),
        )));
    }
    pub fn constructor_1(this: Ptr<Self>) {
        field!(this, t).write(Box::<[_]>::from([
            {
                let mut __bytes = (Ptr::<i8>::from_string_literal(b"a")).to_c_bytes();
                __bytes.push(0);
                __bytes
            },
            {
                let mut __bytes = (Ptr::<i8>::from_string_literal(b"b")).to_c_bytes();
                __bytes.push(0);
                __bytes
            },
        ]));
        field!(this, u).write(Box::<[_]>::from([
            {
                let mut __bytes = (Ptr::<i8>::from_string_literal(b"c")).to_c_bytes();
                __bytes.push(0);
                __bytes
            },
            vec![0],
        ]));
    }
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    object!(a, A::constructor_1());
    {
        let __s = (Ptr::<i8>::from_string_literal(b"q")).to_c_bytes();
        array_elem!(a.as_pointer(), t, 0)
            .with_mut(|__v: &mut Vec<i8>| __v.replace_chars(0, usize::MAX, &__s));
    };
    object!(b, B::constructor_1());
    CxxVector::push_back(
        (array_field_ptr!(b.as_pointer(), v)
            .offset(1)
            .decay()
            .offset(2))
        .bind_lvalue(),
        3,
    );
    object!(c, C::constructor_1());
    object!(d, D::constructor_1());
    {
        let __s = (Ptr::<i8>::from_string_literal(b"w")).to_c_bytes();
        array_elem!(c.as_pointer(), t, 1)
            .with_mut(|__v: &mut Vec<i8>| __v.replace_chars(0, usize::MAX, &__s));
    };
    let loc: Value<Box<[Vec<i8>]>> = Rc::new(RefCell::new(
        (0..2).map(|_| vec![0]).collect::<Box<[Vec<i8>]>>(),
    ));
    let _dtor_loc = DestroyGuard::new(&loc);
    {
        let __s = (Ptr::<i8>::from_string_literal(b"e")).to_c_bytes();
        ((*loc.borrow_mut())[(1) as usize]).replace_chars(0, usize::MAX, &__s);
    };
    let _ = st_1.with(|_| ());
    let mut p: Ptr<B> = {
        let __n = (2_usize) as usize;
        let __p = Ptr::alloc_array(
            (0..__n)
                .map(|_| <B as ZeroInitialization>::zero_init())
                .collect::<Box<[B]>>(),
        );
        for __i in 0..__n {
            B::constructor_1(__p.offset(__i));
        }
        __p
    };
    {
        let __s = (Ptr::<i8>::from_string_literal(b"z")).to_c_bytes();
        array_elem!(p.offset((1) as isize), t, 1)
            .with_mut(|__v: &mut Vec<i8>| __v.replace_chars(0, usize::MAX, &__s));
    };
    let e: Value<B> = Rc::new(RefCell::new((*b.borrow()).clone()));
    let _dtor_e = DestroyGuard::new(&e);
    CxxVector::push_back(
        (array_field_ptr!(e.as_pointer(), v)
            .offset(1)
            .decay()
            .offset(2))
        .bind_lvalue(),
        5,
    );
    {
        match (
            {
                {
                    {
                        {
                            {
                                {
                                    {
                                        match (
                                            {
                                                {
                                                    libcc2rs::cout().with_mut(
                                                        |__v: &mut Stream| {
                                                            __v.put_str(&string_bytes(
                                                                &(*array_elem!(
                                                                    a.as_pointer(),
                                                                    t,
                                                                    0
                                                                )
                                                                .upgrade()
                                                                .deref()),
                                                            ))
                                                        },
                                                    );
                                                };
                                                {
                                                    libcc2rs::cout().with_mut(
                                                        |__v: &mut Stream| {
                                                            __v.put_str(&string_bytes(
                                                                &(*array_elem!(
                                                                    b.as_pointer(),
                                                                    t,
                                                                    1
                                                                )
                                                                .upgrade()
                                                                .deref()),
                                                            ))
                                                        },
                                                    );
                                                    libcc2rs::cout()
                                                }
                                            },
                                            {
                                                (((*b.borrow()).v[(1) as usize][(2) as usize])
                                                    .size())
                                                    as u64
                                            },
                                        ) {
                                            (__tmp_3, mut __tmp_4) => {
                                                __tmp_3
                                                    .with_mut(|__v: &mut Stream| __v.put(__tmp_4));
                                            }
                                        };
                                        {
                                            libcc2rs::cout().with_mut(|__v: &mut Stream| {
                                                __v.put_str(&string_bytes(
                                                    &(*array_elem!(c.as_pointer(), t, 1)
                                                        .upgrade()
                                                        .deref()),
                                                ))
                                            });
                                        }
                                    };
                                    {
                                        libcc2rs::cout().with_mut(|__v: &mut Stream| {
                                            __v.put_str(&string_bytes(
                                                &(*array_elem!(d.as_pointer(), t, 1)
                                                    .upgrade()
                                                    .deref()),
                                            ))
                                        });
                                    }
                                };
                                {
                                    libcc2rs::cout().with_mut(|__v: &mut Stream| {
                                        __v.put_str(&string_bytes(
                                            &(*array_elem!(d.as_pointer(), u, 0).upgrade().deref()),
                                        ))
                                    });
                                }
                            };
                            {
                                libcc2rs::cout().with_mut(|__v: &mut Stream| {
                                    __v.put_str(&string_bytes(
                                        &(*array_elem!(d.as_pointer(), u, 1).upgrade().deref()),
                                    ))
                                });
                            }
                        };
                        {
                            libcc2rs::cout().with_mut(|__v: &mut Stream| {
                                __v.put_str(&string_bytes(&(*loc.borrow())[(1) as usize]))
                            });
                        }
                    };
                    {
                        libcc2rs::cout().with_mut(|__v: &mut Stream| {
                            __v.put_str(&string_bytes(
                                &(*st_1.with(Value::clone).borrow())[(0) as usize],
                            ))
                        });
                    }
                };
                {
                    libcc2rs::cout().with_mut(|__v: &mut Stream| {
                        __v.put_str(&string_bytes(
                            &(*array_elem!(p.offset((1) as isize), t, 1).upgrade().deref()),
                        ))
                    });
                    libcc2rs::cout()
                }
            },
            { ({ ((*e.borrow()).v[(1) as usize][(2) as usize]).element(1_usize) }).read() },
        ) {
            (__tmp_2, mut __tmp_5) => {
                __tmp_2.with_mut(|__v: &mut Stream| __v.put(__tmp_5));
            }
        };
        {
            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put('\n' as i8));
        }
    };
    {
        let __p = (p).clone();
        if !__p.is_null() {
            for __i in (0..__p.len()).rev() {
                Destructible::destroy(ReferenceBinding::bind_lvalue(__p.offset(__i as isize)));
            }
            __p.delete();
        }
    };
    0
}
thread_local!(
    static st_1: Value<Box<[Vec<i8>]>> = {
        let __static: Value<Box<[Vec<i8>]>> = Rc::new(RefCell::new(
            (0..2).map(|_| vec![0]).collect::<Box<[Vec<i8>]>>(),
        ));
        libcc2rs::register_static_destructor(|| {
            Destructible::destroy(ReferenceBinding::bind_lvalue(
                st_1.with(Value::clone).as_pointer(),
            ))
        });
        __static
    };
);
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
pub fn allocator_operator_EqualEqual_7(
    _a0: LvalueRef<Const<CxxAllocator<i32>>>,
    _a1: LvalueRef<Const<CxxAllocator<i32>>>,
) -> bool {
    let _a0 = _a0.const_cast();
    let _a1 = _a1.const_cast();
    return true;
}
pub fn __cpp2rust_init_globals() {}
