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
#[derive(Clone, CppRecord, VaArg, Trivial)]
#[byte_size(32)]
pub struct itimerspec {
    #[offset(0)]
    #[byte_size(16)]
    pub it_interval: libcc2rs::Timespec,
    #[offset(16)]
    #[byte_size(16)]
    pub it_value: libcc2rs::Timespec,
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(VaArg, FnPtrArg, Trivial, ByteRepr, Clone, ZeroInitialization)]
#[byte_size(8)]
pub struct sigval {
    #[offset(0)]
    #[byte_size(8)]
    #[array_len(8)]
    __bytes: Box<[u8]>,
}
impl sigval {
    pub fn sival_int(this: Ptr<Self>) -> Ptr<i32> {
        this.reinterpret_cast()
    }
    pub fn sival_ptr(this: Ptr<Self>) -> Ptr<AnyPtr> {
        this.reinterpret_cast()
    }
}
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
                    (field_ptr!(this, v)
                        .decay()
                        .offset(__tmp_0)
                        .decay()
                        .offset(__tmp_1)),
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
        (3),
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
    let _ = st_0.with(|_| ());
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
        (5),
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
                                                                (&(*array_elem!(
                                                                    a.as_pointer(),
                                                                    t,
                                                                    0
                                                                )
                                                                .upgrade()
                                                                .deref())),
                                                            ))
                                                        },
                                                    );
                                                };
                                                {
                                                    libcc2rs::cout().with_mut(
                                                        |__v: &mut Stream| {
                                                            __v.put_str(&string_bytes(
                                                                (&(*array_elem!(
                                                                    b.as_pointer(),
                                                                    t,
                                                                    1
                                                                )
                                                                .upgrade()
                                                                .deref())),
                                                            ))
                                                        },
                                                    );
                                                    libcc2rs::cout()
                                                }
                                            },
                                            {
                                                ((((*b.borrow()).v[(1) as usize][(2) as usize])
                                                    .size())
                                                    as u64)
                                            },
                                        ) {
                                            (__tmp_3, mut __tmp_4) => {
                                                __tmp_3.with_mut(|__v: &mut Stream| {
                                                    __v.put((__tmp_4))
                                                });
                                            }
                                        };
                                        {
                                            libcc2rs::cout().with_mut(|__v: &mut Stream| {
                                                __v.put_str(&string_bytes(
                                                    (&(*array_elem!(c.as_pointer(), t, 1)
                                                        .upgrade()
                                                        .deref())),
                                                ))
                                            });
                                        }
                                    };
                                    {
                                        libcc2rs::cout().with_mut(|__v: &mut Stream| {
                                            __v.put_str(&string_bytes(
                                                (&(*array_elem!(d.as_pointer(), t, 1)
                                                    .upgrade()
                                                    .deref())),
                                            ))
                                        });
                                    }
                                };
                                {
                                    libcc2rs::cout().with_mut(|__v: &mut Stream| {
                                        __v.put_str(&string_bytes(
                                            (&(*array_elem!(d.as_pointer(), u, 0)
                                                .upgrade()
                                                .deref())),
                                        ))
                                    });
                                }
                            };
                            {
                                libcc2rs::cout().with_mut(|__v: &mut Stream| {
                                    __v.put_str(&string_bytes(
                                        (&(*array_elem!(d.as_pointer(), u, 1).upgrade().deref())),
                                    ))
                                });
                            }
                        };
                        {
                            libcc2rs::cout().with_mut(|__v: &mut Stream| {
                                __v.put_str(&string_bytes((&(*loc.borrow())[(1) as usize])))
                            });
                        }
                    };
                    {
                        libcc2rs::cout().with_mut(|__v: &mut Stream| {
                            __v.put_str(&string_bytes(
                                (&(*st_0.with(Value::clone).borrow())[(0) as usize]),
                            ))
                        });
                    }
                };
                {
                    libcc2rs::cout().with_mut(|__v: &mut Stream| {
                        __v.put_str(&string_bytes(
                            (&(*array_elem!(p.offset((1) as isize), t, 1).upgrade().deref())),
                        ))
                    });
                    libcc2rs::cout()
                }
            },
            { (({ ((*e.borrow()).v[(1) as usize][(2) as usize]).element((1_usize)) }).read()) },
        ) {
            (__tmp_2, mut __tmp_5) => {
                __tmp_2.with_mut(|__v: &mut Stream| __v.put((__tmp_5)));
            }
        };
        {
            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(('\n' as i8)));
        }
    };
    {
        let __p = p;
        if !__p.is_null() {
            for __i in (0..__p.len()).rev() {
                Destructible::destroy(ReferenceBinding::bind_lvalue(__p.offset(__i as isize)));
            }
            __p.delete();
        }
    };
    0
}
libcc2rs::shared_static!(
    static st_0: Value<Box<[Vec<i8>]>> = {
        let __static: Value<Box<[Vec<i8>]>> = Rc::new(RefCell::new(
            (0..2).map(|_| vec![0]).collect::<Box<[Vec<i8>]>>(),
        ));
        libcc2rs::register_static_destructor(|| {
            Destructible::destroy(ReferenceBinding::bind_lvalue(
                st_0.with(Value::clone).as_pointer(),
            ))
        });
        __static
    };
);
libcc2rs::foreign_struct!(sigval);
libcc2rs::foreign_struct!(itimerspec);
pub fn __cpp2rust_init_globals() {}
