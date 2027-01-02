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
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(8)]
pub struct Point {
    #[offset(0)]
    pub x: i32,
    #[offset(4)]
    pub y: i32,
}
pub fn operator_shl_1(out: LvalueRef<Stream>, p: LvalueRef<Const<Point>>) -> LvalueRef<Stream> {
    let out = out.as_pointer();
    let p = p.const_cast();
    return LvalueRef::bind({
        {
            {
                {
                    {
                        out.with_mut(|__v: &mut Stream| __v.put('(' as i8));
                    };
                    {
                        let mut __tmp_0 = { field!(p, x).read() };
                        out.with_mut(|__v: &mut Stream| __v.put(__tmp_0));
                    }
                };
                {
                    out.with_mut(|__v: &mut Stream| {
                        __v.put_c_string(&(Ptr::<i8>::from_string_literal(b", ")))
                    });
                }
            };
            {
                let mut __tmp_1 = { field!(p, y).read() };
                out.with_mut(|__v: &mut Stream| __v.put(__tmp_1));
            }
        };
        {
            out.with_mut(|__v: &mut Stream| __v.put(')' as i8));
            (out).clone()
        }
    });
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Trivial)]
#[byte_size(56)]
pub struct Line {
    #[offset(0)]
    #[byte_size(56)]
    #[array_len(7)]
    pub points: Box<[Point]>,
}
pub fn operator_shl_2(out: LvalueRef<Stream>, line: LvalueRef<Const<Line>>) -> LvalueRef<Stream> {
    let out = out.as_pointer();
    let line = line.const_cast();
    {
        let __chain0: Ptr<Stream> = ({
            operator_shl_1(
                LvalueRef::bind(
                    match (({
                        operator_shl_1(
                            LvalueRef::bind(
                                match (({
                                    operator_shl_1(
                                        LvalueRef::bind((out).clone()),
                                        LvalueRef::bind(
                                            array_field_ptr!(line, points).offset((0) as isize),
                                        ),
                                    )
                                })
                                .as_pointer(),)
                                {
                                    (__tmp_3,) => {
                                        __tmp_3.with_mut(|__v: &mut Stream| {
                                            __v.put_c_string(
                                                &(Ptr::<i8>::from_string_literal(b"->")),
                                            )
                                        });
                                        (__tmp_3).clone()
                                    }
                                },
                            ),
                            LvalueRef::bind(array_field_ptr!(line, points).offset((1) as isize)),
                        )
                    })
                    .as_pointer(),)
                    {
                        (__tmp_2,) => {
                            __tmp_2.with_mut(|__v: &mut Stream| {
                                __v.put_c_string(&(Ptr::<i8>::from_string_literal(b"->")))
                            });
                            (__tmp_2).clone()
                        }
                    },
                ),
                LvalueRef::bind(array_field_ptr!(line, points).offset((2) as isize)),
            )
        })
        .as_pointer();
        let __chain1: Ptr<Stream> = ({
            operator_shl_1(
                LvalueRef::bind(
                    match (({
                        operator_shl_1(
                            LvalueRef::bind(
                                match (({
                                    operator_shl_1(
                                        LvalueRef::bind({
                                            __chain0.with_mut(|__v: &mut Stream| {
                                                __v.put_c_string(
                                                    &(Ptr::<i8>::from_string_literal(b"->")),
                                                )
                                            });
                                            (__chain0).clone()
                                        }),
                                        LvalueRef::bind(
                                            array_field_ptr!(line, points).offset((3) as isize),
                                        ),
                                    )
                                })
                                .as_pointer(),)
                                {
                                    (__tmp_5,) => {
                                        __tmp_5.with_mut(|__v: &mut Stream| {
                                            __v.put_c_string(
                                                &(Ptr::<i8>::from_string_literal(b"->")),
                                            )
                                        });
                                        (__tmp_5).clone()
                                    }
                                },
                            ),
                            LvalueRef::bind(array_field_ptr!(line, points).offset((4) as isize)),
                        )
                    })
                    .as_pointer(),)
                    {
                        (__tmp_4,) => {
                            __tmp_4.with_mut(|__v: &mut Stream| {
                                __v.put_c_string(&(Ptr::<i8>::from_string_literal(b"->")))
                            });
                            (__tmp_4).clone()
                        }
                    },
                ),
                LvalueRef::bind(array_field_ptr!(line, points).offset((5) as isize)),
            )
        })
        .as_pointer();
        return LvalueRef::bind(
            ({
                operator_shl_1(
                    LvalueRef::bind({
                        __chain1.with_mut(|__v: &mut Stream| {
                            __v.put_c_string(&(Ptr::<i8>::from_string_literal(b"->")))
                        });
                        (__chain1).clone()
                    }),
                    LvalueRef::bind(array_field_ptr!(line, points).offset((6) as isize)),
                )
            })
            .as_pointer(),
        );
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(40)]
pub struct Builder {
    #[offset(0)]
    total_: i32,
    #[offset(8)]
    #[byte_size(32)]
    names_: Vec<i8>,
}
impl Builder {
    pub fn add(this: LvalueRef<Self>, mut n: i32) -> LvalueRef<Builder> {
        let this = this.as_pointer();
        field!(this, total_).write((field!(this, total_).read() * 2) + n);
        return LvalueRef::bind((this).clone());
    }
    pub fn name(this: LvalueRef<Self>, name: LvalueRef<Const<Vec<i8>>>) -> LvalueRef<Builder> {
        let this = this.as_pointer();
        let name = name.const_cast();
        {
            let mut __tmp_6 = { (*name.upgrade().deref()).clone() };
            field!(this, names_).with_mut(|__v: &mut Vec<i8>| __v.append_chars((__tmp_6).chars()));
        };
        return LvalueRef::bind((this).clone());
    }
    pub fn total(this: LvalueRef<Const<Self>>) -> i32 {
        let this = this.const_cast();
        return field!(this, total_).read();
    }
    pub fn names(this: LvalueRef<Const<Self>>) -> LvalueRef<Const<Vec<i8>>> {
        let this = this.const_cast();
        return LvalueRef::bind(field_ref!(this, names_).as_pointer());
    }
    pub fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<Builder>) {
        let _a0 = _a0.as_pointer();
        field!(this, total_).write({ (*_a0.upgrade().deref()).total_ });
        field!(this, names_)
            .write(field!(_a0, names_).with_mut(|__v: &mut Vec<i8>| __v.take_chars()));
    }
    pub fn constructor_1(this: Ptr<Self>) {
        field!(this, total_).write(0);
        field!(this, names_).write(vec![0]);
    }
}
#[derive(TypeTraits, CppRecord)]
#[byte_size(376)]
pub struct Logger {
    #[offset(0)]
    #[byte_size(376)]
    text_: Stream,
}
impl Logger {
    pub fn constructor_1(this: Ptr<Self>) {
        field!(this, text_).write(Stream::from_bytes(Vec::new(), Stream::OUT));
    }
    pub fn operator_shl_2_int(
        this: LvalueRef<Self>,
        value: LvalueRef<Const<i32>>,
    ) -> LvalueRef<Logger> {
        let this = this.as_pointer();
        let value = value.const_cast();
        {
            let mut __tmp_7 = { value.read() };
            field!(this, text_).with_mut(|__v: &mut Stream| __v.put(__tmp_7));
        };
        return LvalueRef::bind((this).clone());
    }
    pub fn operator_shl_2_char(
        this: LvalueRef<Self>,
        value: LvalueRef<Const<i8>>,
    ) -> LvalueRef<Logger> {
        let this = this.as_pointer();
        let value = value.const_cast();
        {
            let mut __tmp_8 = { value.read() };
            field!(this, text_).with_mut(|__v: &mut Stream| __v.put(__tmp_8));
        };
        return LvalueRef::bind((this).clone());
    }
    pub fn operator_shl_2_chararr4arr(this: LvalueRef<Self>, value: Ptr<i8>) -> LvalueRef<Logger> {
        let this = this.as_pointer();
        {
            let mut __tmp_9 = { (value).clone() };
            field!(this, text_).with_mut(|__v: &mut Stream| __v.put_c_string(&(__tmp_9)));
        };
        return LvalueRef::bind((this).clone());
    }
    pub fn operator_shl_2_double(
        this: LvalueRef<Self>,
        value: LvalueRef<Const<f64>>,
    ) -> LvalueRef<Logger> {
        let this = this.as_pointer();
        let value = value.const_cast();
        {
            let mut __tmp_10 = { value.read() };
            field!(this, text_).with_mut(|__v: &mut Stream| __v.put(__tmp_10));
        };
        return LvalueRef::bind((this).clone());
    }
}
impl Destructible for Logger {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        {
            match (
                {
                    libcc2rs::cout().with_mut(|__v: &mut Stream| {
                        __v.put_c_string(&(Ptr::<i8>::from_string_literal(b"[")))
                    });
                    libcc2rs::cout()
                },
                { bytes_to_string(((*this.upgrade().deref()).text_).contents().to_vec()) },
            ) {
                (__tmp_11, mut __tmp_12) => {
                    __tmp_11.with_mut(|__v: &mut Stream| __v.put_str(&string_bytes(&__tmp_12)));
                }
            };
            {
                libcc2rs::cout().with_mut(|__v: &mut Stream| {
                    __v.put_c_string(&(Ptr::<i8>::from_string_literal(b"]\n")))
                });
            }
        };
        Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, text_)));
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyDefaultConstructible, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
#[byte_size(4)]
pub struct Noisy {
    #[offset(0)]
    pub id: i32,
}
impl Destructible for Noisy {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        {
            {
                {
                    libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put('~' as i8));
                };
                {
                    let mut __tmp_13 = { field!(this, id).read() };
                    libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(__tmp_13));
                }
            };
            {
                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(' ' as i8));
            }
        };
    }
}
pub fn operator_shl_4(out: LvalueRef<Stream>, noisy: LvalueRef<Const<Noisy>>) -> LvalueRef<Stream> {
    let out = out.as_pointer();
    let noisy = noisy.const_cast();
    return LvalueRef::bind({
        {
            let mut __tmp_14 = { field!(noisy, id).read() };
            out.with_mut(|__v: &mut Stream| __v.put(__tmp_14));
        };
        {
            out.with_mut(|__v: &mut Stream| __v.put(' ' as i8));
            (out).clone()
        }
    });
}
pub fn next_5(i: LvalueRef<i32>) -> i32 {
    let i = i.as_pointer();
    return i.with_mut(|__v| __v.prefix_inc().clone());
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    let line: Value<Line> = Rc::new(RefCell::new(Line {
        points: Box::<[_]>::from([
            Point { x: 0, y: 1 },
            Point { x: 2, y: 3 },
            Point { x: 4, y: 5 },
            Point { x: 6, y: 7 },
            Point { x: 8, y: 9 },
            Point { x: 10, y: 11 },
            Point { x: 12, y: 13 },
        ]),
    }));
    match (({
        operator_shl_2(
            LvalueRef::bind(libcc2rs::cout()),
            LvalueRef::bind(line.as_pointer()),
        )
    })
    .as_pointer(),)
    {
        (__tmp_15,) => {
            __tmp_15.with_mut(|__v: &mut Stream| __v.put('\n' as i8));
        }
    };
    let i: Value<i32> = Rc::new(RefCell::new(0));
    {
        let __chain0: Ptr<Stream> = {
            temporary!(__tmp_18: Value<Point > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_19: Value<Point > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_20: Value<Point > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            ({
                let _out: Ptr<Stream> = match (({
                    let _out: Ptr<Stream> = match (({
                        temporary!(
                            __tmp_18 = Rc::new(RefCell::new(Point {
                                x: ({ next_5(LvalueRef::bind(i.as_pointer()),) }),
                                y: 0,
                            }))
                        );
                        operator_shl_1(
                            LvalueRef::bind(libcc2rs::cout()),
                            LvalueRef::bind(__tmp_18.as_pointer()),
                        )
                    })
                    .as_pointer(),)
                    {
                        (__tmp_17,) => {
                            __tmp_17.with_mut(|__v: &mut Stream| __v.put(' ' as i8));
                            (__tmp_17).clone()
                        }
                    };
                    temporary!(
                        __tmp_19 = Rc::new(RefCell::new(Point {
                            x: ({ next_5(LvalueRef::bind(i.as_pointer()),) }),
                            y: 0,
                        }))
                    );
                    operator_shl_1(
                        LvalueRef::bind(_out),
                        LvalueRef::bind(__tmp_19.as_pointer()),
                    )
                })
                .as_pointer(),)
                {
                    (__tmp_16,) => {
                        __tmp_16.with_mut(|__v: &mut Stream| __v.put(' ' as i8));
                        (__tmp_16).clone()
                    }
                };
                temporary!(
                    __tmp_20 = Rc::new(RefCell::new(Point {
                        x: ({ next_5(LvalueRef::bind(i.as_pointer()),) }),
                        y: 0,
                    }))
                );
                operator_shl_1(
                    LvalueRef::bind(_out),
                    LvalueRef::bind(__tmp_20.as_pointer()),
                )
            })
            .as_pointer()
        };
        {
            temporary!(__tmp_24: Value<Point > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_25: Value<Point > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_26: Value<Point > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            match (({
                let _out: Ptr<Stream> = match (({
                    let _out: Ptr<Stream> = match (({
                        let _out: Ptr<Stream> = {
                            __chain0.with_mut(|__v: &mut Stream| __v.put(' ' as i8));
                            (__chain0).clone()
                        };
                        temporary!(
                            __tmp_24 = Rc::new(RefCell::new(Point {
                                x: ({ next_5(LvalueRef::bind(i.as_pointer()),) }),
                                y: 0,
                            }))
                        );
                        operator_shl_1(
                            LvalueRef::bind(_out),
                            LvalueRef::bind(__tmp_24.as_pointer()),
                        )
                    })
                    .as_pointer(),)
                    {
                        (__tmp_23,) => {
                            __tmp_23.with_mut(|__v: &mut Stream| __v.put(' ' as i8));
                            (__tmp_23).clone()
                        }
                    };
                    temporary!(
                        __tmp_25 = Rc::new(RefCell::new(Point {
                            x: ({ next_5(LvalueRef::bind(i.as_pointer()),) }),
                            y: 0,
                        }))
                    );
                    operator_shl_1(
                        LvalueRef::bind(_out),
                        LvalueRef::bind(__tmp_25.as_pointer()),
                    )
                })
                .as_pointer(),)
                {
                    (__tmp_22,) => {
                        __tmp_22.with_mut(|__v: &mut Stream| __v.put(' ' as i8));
                        (__tmp_22).clone()
                    }
                };
                temporary!(
                    __tmp_26 = Rc::new(RefCell::new(Point {
                        x: ({ next_5(LvalueRef::bind(i.as_pointer()),) }),
                        y: 0,
                    }))
                );
                operator_shl_1(
                    LvalueRef::bind(_out),
                    LvalueRef::bind(__tmp_26.as_pointer()),
                )
            })
            .as_pointer(),)
            {
                (__tmp_21,) => {
                    __tmp_21.with_mut(|__v: &mut Stream| __v.put('\n' as i8));
                }
            }
        };
    }
    object!(builder, Builder::constructor_1());
    {
        let __chain0: Ptr<Builder> = {
            temporary!(__tmp_27: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            ({
                Builder::add(
                    LvalueRef::bind(
                        ({
                            let __object =
                                ({ Builder::add(LvalueRef::bind(builder.as_pointer()), 1) })
                                    .as_pointer();
                            temporary!(
                                __tmp_27 = Rc::new(RefCell::new({
                                    let mut __bytes =
                                        (Ptr::<i8>::from_string_literal(b"a")).to_c_bytes();
                                    __bytes.push(0);
                                    __bytes
                                }))
                            );
                            Builder::name(
                                LvalueRef::bind(__object),
                                LvalueRef::bind(__tmp_27.as_pointer()),
                            )
                        })
                        .as_pointer(),
                    ),
                    0,
                )
            })
            .as_pointer()
        };
        let __chain1: Ptr<Builder> = {
            temporary!(__tmp_28: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_29: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            ({
                let __object = ({
                    Builder::add(
                        LvalueRef::bind(
                            ({
                                temporary!(
                                    __tmp_28 = Rc::new(RefCell::new({
                                        let mut __bytes =
                                            (Ptr::<i8>::from_string_literal(b"b")).to_c_bytes();
                                        __bytes.push(0);
                                        __bytes
                                    }))
                                );
                                Builder::name(
                                    LvalueRef::bind((__chain0).clone()),
                                    LvalueRef::bind(__tmp_28.as_pointer()),
                                )
                            })
                            .as_pointer(),
                        ),
                        1,
                    )
                })
                .as_pointer();
                temporary!(
                    __tmp_29 = Rc::new(RefCell::new({
                        let mut __bytes = (Ptr::<i8>::from_string_literal(b"c")).to_c_bytes();
                        __bytes.push(0);
                        __bytes
                    }))
                );
                Builder::name(
                    LvalueRef::bind(__object),
                    LvalueRef::bind(__tmp_29.as_pointer()),
                )
            })
            .as_pointer()
        };
        {
            temporary!(__tmp_30: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                let __object =
                    ({ Builder::add(LvalueRef::bind((__chain1).clone()), 1) }).as_pointer();
                temporary!(
                    __tmp_30 = Rc::new(RefCell::new({
                        let mut __bytes = (Ptr::<i8>::from_string_literal(b"d")).to_c_bytes();
                        __bytes.push(0);
                        __bytes
                    }))
                );
                Builder::name(
                    LvalueRef::bind(__object),
                    LvalueRef::bind(__tmp_30.as_pointer()),
                )
            }
        };
    }
    {
        match ({
            let mut __tmp_32 = { { Builder::total(LvalueRef::bind(builder.as_pointer())) } };
            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(__tmp_32));
            libcc2rs::cout()
        },)
        {
            (__tmp_31,) => {
                __tmp_31.with_mut(|__v: &mut Stream| {
                    __v.put_str(&string_bytes(
                        &(*({ Builder::names(LvalueRef::bind(builder.as_pointer())) })
                            .const_cast()
                            .upgrade()
                            .deref()),
                    ))
                });
            }
        };
        {
            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put('\n' as i8));
        }
    };
    if (*i.borrow()) == 6 {
        {
            let __chain0: Ptr<Builder> = ({
                Builder::add(
                    LvalueRef::bind(
                        ({
                            Builder::add(
                                LvalueRef::bind(
                                    ({ Builder::add(LvalueRef::bind(builder.as_pointer()), 1) })
                                        .as_pointer(),
                                ),
                                1,
                            )
                        })
                        .as_pointer(),
                    ),
                    1,
                )
            })
            .as_pointer();
            let __chain1: Ptr<Builder> = ({
                Builder::add(
                    LvalueRef::bind(
                        ({
                            Builder::add(
                                LvalueRef::bind(
                                    ({ Builder::add(LvalueRef::bind((__chain0).clone()), 1) })
                                        .as_pointer(),
                                ),
                                1,
                            )
                        })
                        .as_pointer(),
                    ),
                    1,
                )
            })
            .as_pointer();
            {
                Builder::add(
                    LvalueRef::bind(
                        ({
                            Builder::add(
                                LvalueRef::bind(
                                    ({ Builder::add(LvalueRef::bind((__chain1).clone()), 1) })
                                        .as_pointer(),
                                ),
                                1,
                            )
                        })
                        .as_pointer(),
                    ),
                    1,
                )
            };
        }
    }
    {
        {
            let mut __tmp_33 = { { Builder::total(LvalueRef::bind(builder.as_pointer())) } };
            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(__tmp_33));
        };
        {
            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put('\n' as i8));
        }
    };
    {
        temporary!(__tmp_34: Value<Logger > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_35: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_36: Value<i8 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_37: Value<i8 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_38: Value<f64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __object = ({
                let __object = ({
                    Logger::operator_shl_2_chararr4arr(
                        LvalueRef::bind(
                            ({
                                let __object = ({
                                    temporary!(__tmp_35 = Rc::new(RefCell::new(1)));
                                    Logger::operator_shl_2_int(
                                        LvalueRef::bind(temporary!(
                                            __tmp_34,
                                            Logger::constructor_1(__tmp_34.as_pointer())
                                        )),
                                        LvalueRef::bind(__tmp_35.as_pointer()),
                                    )
                                })
                                .as_pointer();
                                temporary!(__tmp_36 = Rc::new(RefCell::new(' ' as i8)));
                                Logger::operator_shl_2_char(
                                    LvalueRef::bind(__object),
                                    LvalueRef::bind(__tmp_36.as_pointer()),
                                )
                            })
                            .as_pointer(),
                        ),
                        Ptr::<i8>::from_string_literal(b"two"),
                    )
                })
                .as_pointer();
                temporary!(__tmp_37 = Rc::new(RefCell::new(' ' as i8)));
                Logger::operator_shl_2_char(
                    LvalueRef::bind(__object),
                    LvalueRef::bind(__tmp_37.as_pointer()),
                )
            })
            .as_pointer();
            temporary!(__tmp_38 = Rc::new(RefCell::new(3.5_f64)));
            Logger::operator_shl_2_double(
                LvalueRef::bind(__object),
                LvalueRef::bind(__tmp_38.as_pointer()),
            )
        }
    };
    {
        temporary!(__tmp_40: Value<Noisy > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_41: Value<Noisy > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        match (({
            let _out: Ptr<Stream> = ({
                temporary!(__tmp_40 = Rc::new(RefCell::new(Noisy { id: 1 })));
                operator_shl_4(
                    LvalueRef::bind(libcc2rs::cout()),
                    LvalueRef::bind(__tmp_40.as_pointer()),
                )
            })
            .as_pointer();
            temporary!(__tmp_41 = Rc::new(RefCell::new(Noisy { id: 2 })));
            operator_shl_4(
                LvalueRef::bind(_out),
                LvalueRef::bind(__tmp_41.as_pointer()),
            )
        })
        .as_pointer(),)
        {
            (__tmp_39,) => {
                __tmp_39.with_mut(|__v: &mut Stream| __v.put('\n' as i8));
            }
        }
    };
    return 0;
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
