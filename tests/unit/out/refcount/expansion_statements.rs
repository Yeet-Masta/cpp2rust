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
#[byte_size(1)]
pub struct std_allocator_arg_t {}
impl std___cpp2rust_tuple_elements_0__int__long__unsigned_int_ {
    pub fn constructor_2_1(
        this: Ptr<Self>,
        mut tag: std___cpp2rust_elements_tag,
        first: RvalueRef<i32>,
        rest_2: RvalueRef<i64>,
        rest_3: RvalueRef<u32>,
    ) {
        let first = first.as_pointer();
        let rest_2 = rest_2.as_pointer();
        let rest_3 = rest_3.as_pointer();
        std___cpp2rust_tuple_elements_1__long__unsigned_int_::constructor_2_1(
            field_ptr!(this, __base),
            tag,
            RvalueRef::bind((rest_2).clone()),
            RvalueRef::bind((rest_3).clone()),
        );
        field!(this, element).write(first.read());
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(24)]
pub struct std___cpp2rust_tuple_elements_0__int__long__unsigned_int_ {
    #[offset(0)]
    #[byte_size(16)]
    pub __base: std___cpp2rust_tuple_elements_1__long__unsigned_int_,
    #[offset(16)]
    pub element: i32,
}
impl std___cpp2rust_tuple_elements_0__int__long__unsigned_int_ {}
impl std___cpp2rust_tuple_elements_1__long__unsigned_int_ {
    pub fn constructor_2_1(
        this: Ptr<Self>,
        mut tag: std___cpp2rust_elements_tag,
        first: RvalueRef<i64>,
        rest: RvalueRef<u32>,
    ) {
        let first = first.as_pointer();
        let rest = rest.as_pointer();
        std___cpp2rust_tuple_elements_2__unsigned_int_::constructor_2_1(
            field_ptr!(this, __base),
            tag,
            RvalueRef::bind((rest).clone()),
        );
        field!(this, element).write(first.read());
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(16)]
pub struct std___cpp2rust_tuple_elements_1__long__unsigned_int_ {
    #[offset(0)]
    #[byte_size(4)]
    pub __base: std___cpp2rust_tuple_elements_2__unsigned_int_,
    #[offset(8)]
    pub element: i64,
}
impl std___cpp2rust_tuple_elements_1__long__unsigned_int_ {}
impl std___cpp2rust_tuple_elements_2__unsigned_int_ {
    pub fn constructor_2_1(
        this: Ptr<Self>,
        mut _a0: std___cpp2rust_elements_tag,
        first: RvalueRef<u32>,
    ) {
        let first = first.as_pointer();
        field!(this, __base).write(<std___cpp2rust_tuple_elements_3_>::default());
        field!(this, element).write(first.read());
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(4)]
pub struct std___cpp2rust_tuple_elements_2__unsigned_int_ {
    #[offset(0)]
    #[byte_size(1)]
    pub __base: std___cpp2rust_tuple_elements_3_,
    #[offset(0)]
    pub element: u32,
}
impl std___cpp2rust_tuple_elements_2__unsigned_int_ {}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(1)]
pub struct std___cpp2rust_tuple_elements_3_ {}
impl std___cpp2rust_tuple_elements_3_ {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
}
impl Default for std___cpp2rust_tuple_elements_3_ {
    fn default() -> Self {
        { std___cpp2rust_tuple_elements_3_ {} }
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std___cpp2rust_elements_tag {}
pub fn __cpp2rust_element_1(
    elements: LvalueRef<std___cpp2rust_tuple_elements_0__int__long__unsigned_int_>,
) -> LvalueRef<i32> {
    let elements = elements.as_pointer();
    return LvalueRef::bind(field_ptr!(elements, element));
}
pub fn __cpp2rust_element_2(
    elements: LvalueRef<std___cpp2rust_tuple_elements_1__long__unsigned_int_>,
) -> LvalueRef<i64> {
    let elements = elements.as_pointer();
    return LvalueRef::bind(field_ptr!(elements, element));
}
pub fn __cpp2rust_element_3(
    elements: LvalueRef<std___cpp2rust_tuple_elements_2__unsigned_int_>,
) -> LvalueRef<u32> {
    let elements = elements.as_pointer();
    return LvalueRef::bind(field_ptr!(elements, element));
}
thread_local!(
    pub static __cpp2rust_tuple_dangles_4: Value<bool> =
        Rc::new(RefCell::new((false) || ((false) || (false))));
);
thread_local!(
    pub static __cpp2rust_is_tuple_5: Value<bool> = Rc::new(RefCell::new(true));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std___cpp2rust_convert_tag {}
impl std_tuple_int__long__unsigned_int_ {
    pub fn constructor_3_1(
        this: Ptr<Self>,
        values_0: RvalueRef<i32>,
        values_1: RvalueRef<i64>,
        values_2: RvalueRef<u32>,
    ) {
        let values_0 = values_0.as_pointer();
        let values_1 = values_1.as_pointer();
        let values_2 = values_2.as_pointer();
        std___cpp2rust_tuple_elements_0__int__long__unsigned_int_::constructor_2_1(
            field_ptr!(this, __elements),
            <std___cpp2rust_elements_tag>::default(),
            RvalueRef::bind((values_0).clone()),
            RvalueRef::bind((values_1).clone()),
            RvalueRef::bind((values_2).clone()),
        );
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_tuple_int__long__unsigned_int__unusable {}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Clone, CppRecord, VaArg, Destructible, TriviallyDestructible)]
#[byte_size(24)]
pub struct std_tuple_int__long__unsigned_int_ {
    #[offset(0)]
    #[byte_size(24)]
    pub __elements: std___cpp2rust_tuple_elements_0__int__long__unsigned_int_,
}
pub fn get_6(t: LvalueRef<std_tuple_int__long__unsigned_int_>) -> LvalueRef<i32> {
    let t = t.as_pointer();
    return LvalueRef::bind(
        ({ __cpp2rust_element_1(LvalueRef::bind(field_ptr!(t, __elements))) }).as_pointer(),
    );
}
pub fn get_7(t: LvalueRef<std_tuple_int__long__unsigned_int_>) -> LvalueRef<i64> {
    let t = t.as_pointer();
    return LvalueRef::bind(
        ({
            __cpp2rust_element_2(LvalueRef::bind(field_ptr!(
                field_ptr!(t, __elements),
                __base
            )))
        })
        .as_pointer(),
    );
}
pub fn get_8(t: LvalueRef<std_tuple_int__long__unsigned_int_>) -> LvalueRef<u32> {
    let t = t.as_pointer();
    return LvalueRef::bind(
        ({
            __cpp2rust_element_3(LvalueRef::bind(field_ptr!(
                field_ptr!(field_ptr!(t, __elements), __base),
                __base
            )))
        })
        .as_pointer(),
    );
}
thread_local!(
    pub static disable_sized_range_9: Value<bool> = Rc::new(RefCell::new(false));
);
thread_local!(
    pub static enable_borrowed_range_10: Value<bool> = Rc::new(RefCell::new(true));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(48)]
pub struct P {
    #[offset(0)]
    pub a: i32,
    #[offset(8)]
    #[byte_size(32)]
    pub b: Vec<i8>,
    #[offset(40)]
    pub c: f64,
}
impl P {
    pub fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<P>) {
        let _a0 = _a0.as_pointer();
        field!(this, a).write({ (*_a0.upgrade().deref()).a });
        field!(this, b).write(field!(_a0, b).with_mut(|__v: &mut Vec<i8>| __v.take_chars()));
        field!(this, c).write({ (*_a0.upgrade().deref()).c });
    }
    pub fn constructor_1(this: Ptr<Self>) {
        field!(this, a).write(0_i32);
        field!(this, b).write(vec![0]);
        field!(this, c).write(0_f64);
    }
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    object!(t, std_tuple_int__long__unsigned_int_, |t| {
        temporary!(__tmp_0: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_1: Value<i64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_2: Value<u32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        std_tuple_int__long__unsigned_int_::constructor_3_1(
            t.clone(),
            RvalueRef::bind(temporary!(__tmp_0 = Rc::new(RefCell::new(1)))),
            RvalueRef::bind(temporary!(__tmp_1 = Rc::new(RefCell::new(2_i64)))),
            RvalueRef::bind(temporary!(__tmp_2 = Rc::new(RefCell::new(3_u32)))),
        )
    });
    let mut l: i64 = 0_i64;
    {
        let __decomp_12: Ptr<std_tuple_int__long__unsigned_int_> = t.as_pointer();
        let __u0: Ptr<i32> = ({ get_6(LvalueRef::bind((__decomp_12).clone())) }).as_pointer();
        let __u1: Ptr<i64> = ({ get_7(LvalueRef::bind((__decomp_12).clone())) }).as_pointer();
        let __u2: Ptr<u32> = ({ get_8(LvalueRef::bind((__decomp_12).clone())) }).as_pointer();
        {
            let x: Ptr<i32> = (__u0).clone();
            l += (x.read()) as i64;
        }
        {
            let x: Ptr<i64> = (__u1).clone();
            l += x.read();
        }
        {
            let x: Ptr<u32> = (__u2).clone();
            l += (x.read()) as i64;
        }
    }
    {
        {
            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(l));
        };
        {
            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put('\n' as i8));
        }
    };
    {
        let __decomp_13: Ptr<std_tuple_int__long__unsigned_int_> = t.as_pointer();
        let __u0: Ptr<i32> = ({ get_6(LvalueRef::bind((__decomp_13).clone())) }).as_pointer();
        let __u1: Ptr<i64> = ({ get_7(LvalueRef::bind((__decomp_13).clone())) }).as_pointer();
        let __u2: Ptr<u32> = ({ get_8(LvalueRef::bind((__decomp_13).clone())) }).as_pointer();
        {
            let x: Ptr<i32> = (__u0).clone();
            {
                {
                    x.with_mut(|__v| *__v = *__v * 2)
                };
                {
                    {
                        let mut __tmp_3 = { x.read() };
                        libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(__tmp_3));
                    };
                    {
                        libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(' ' as i8));
                    }
                };
            }
        }
        {
            let x: Ptr<i64> = (__u1).clone();
            {
                {
                    x.with_mut(|__v| *__v = *__v * 2_i64)
                };
                {
                    {
                        let mut __tmp_4 = { x.read() };
                        libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(__tmp_4));
                    };
                    {
                        libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(' ' as i8));
                    }
                };
            }
        }
        {
            let x: Ptr<u32> = (__u2).clone();
            {
                x.write({ (x.read()).wrapping_mul(2_u32) });
                {
                    {
                        let mut __tmp_5 = { x.read() };
                        libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(__tmp_5));
                    };
                    {
                        libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(' ' as i8));
                    }
                };
            }
        }
    }
    {
        {
            let mut __tmp_6 = {
                ({ get_7(LvalueRef::bind(t.as_pointer())) })
                    .as_pointer()
                    .read()
            };
            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(__tmp_6));
        };
        {
            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put('\n' as i8));
        }
    };
    let p: Value<P> = Rc::new(RefCell::new(P {
        a: 4,
        b: {
            let mut __bytes = (Ptr::<i8>::from_string_literal(b"five")).to_c_bytes();
            __bytes.push(0);
            __bytes
        },
        c: 6.5_f64,
    }));
    let _dtor_p = DestroyGuard::new(&p);
    {
        let __decomp_14: Ptr<P> = p.as_pointer();
        {
            let m: Ptr<i32> = field_ptr!(__decomp_14, a);
            {
                {
                    let mut __tmp_7 = { m.read() };
                    libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(__tmp_7));
                };
                {
                    libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(' ' as i8));
                }
            };
        }
        {
            let m: Ptr<Vec<i8>> = field_ref!(__decomp_14, b).as_pointer();
            {
                {
                    libcc2rs::cout().with_mut(|__v: &mut Stream| {
                        __v.put_str(&string_bytes(&(*m.upgrade().deref())))
                    });
                };
                {
                    libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(' ' as i8));
                }
            };
        }
        {
            let m: Ptr<f64> = field_ptr!(__decomp_14, c);
            {
                {
                    let mut __tmp_8 = { m.read() };
                    libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(__tmp_8));
                };
                {
                    libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(' ' as i8));
                }
            };
        }
    }
    {
        {
            temporary!(__tmp_9: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            let m: Ptr<i32> = temporary!(__tmp_9 = Rc::new(RefCell::new(1)));
            {
                {
                    let mut __tmp_10 = { m.read() };
                    libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(__tmp_10));
                };
                {
                    libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(' ' as i8));
                }
            };
        }
        {
            temporary!(__tmp_11: Value<f64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            let m: Ptr<f64> = temporary!(__tmp_11 = Rc::new(RefCell::new(2.5_f64)));
            {
                {
                    let mut __tmp_12 = { m.read() };
                    libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(__tmp_12));
                };
                {
                    libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(' ' as i8));
                }
            };
        }
        {
            let m: Ptr<i8> = Ptr::<i8>::from_string_literal(b"x");
            {
                {
                    libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put_c_string(&(m)));
                };
                {
                    libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(' ' as i8));
                }
            };
        }
    }
    {
        let __decomp_15: Ptr<std_tuple_int__long__unsigned_int_> = t.as_pointer();
        let __u0: Ptr<i32> = ({ get_6(LvalueRef::bind((__decomp_15).clone())) }).as_pointer();
        let __u1: Ptr<i64> = ({ get_7(LvalueRef::bind((__decomp_15).clone())) }).as_pointer();
        let __u2: Ptr<u32> = ({ get_8(LvalueRef::bind((__decomp_15).clone())) }).as_pointer();
        {
            let mut __instance: i32 = 0;
            'loop_: while __instance < 3 {
                'for_body: {
                    if __instance == 0 {
                        let mut x: i32 = __u0.read();
                        {
                            if x == 4 {
                                break 'loop_;
                            }
                            {
                                {
                                    libcc2rs::cout().with_mut(|__v: &mut Stream| {
                                        __v.put(::std::mem::size_of::<i32>() as u64)
                                    });
                                };
                                {
                                    libcc2rs::cout()
                                        .with_mut(|__v: &mut Stream| __v.put(' ' as i8));
                                }
                            };
                        }
                    } else if __instance == 1 {
                        let mut x: i64 = __u1.read();
                        {
                            if x == 4_i64 {
                                break 'loop_;
                            }
                            {
                                {
                                    libcc2rs::cout().with_mut(|__v: &mut Stream| {
                                        __v.put(::std::mem::size_of::<i64>() as u64)
                                    });
                                };
                                {
                                    libcc2rs::cout()
                                        .with_mut(|__v: &mut Stream| __v.put(' ' as i8));
                                }
                            };
                        }
                    } else if __instance == 2 {
                        let mut x: u32 = __u2.read();
                        {
                            if x == 4_u32 {
                                break 'loop_;
                            }
                            {
                                {
                                    libcc2rs::cout().with_mut(|__v: &mut Stream| {
                                        __v.put(::std::mem::size_of::<u32>() as u64)
                                    });
                                };
                                {
                                    libcc2rs::cout()
                                        .with_mut(|__v: &mut Stream| __v.put(' ' as i8));
                                }
                            };
                        }
                    }
                }
                __instance.prefix_inc();
            }
        }
    }
    {
        {
            let mut __instance: i32 = 0;
            'loop_: while __instance < 4 {
                'for_body: {
                    if __instance == 0 {
                        let x: Value<i32> = Rc::new(RefCell::new(1));
                        {
                            if (*x.borrow()) == 2 {
                                break 'for_body;
                            }
                            switch!(match *x.borrow() {
                                __v if __v == 3 => {
                                    break;
                                }
                                _ => {
                                    {
                                        libcc2rs::cout()
                                            .with_mut(|__v: &mut Stream| __v.put('d' as i8));
                                    };
                                }
                            });
                            {
                                {
                                    let mut __instance: i32 = 0;
                                    'loop_: while __instance < 3 {
                                        'for_body: {
                                            if __instance == 0 {
                                                let y: Value<i32> = Rc::new(RefCell::new(10));
                                                {
                                                    if ((*y.borrow()) == 20) && ((*x.borrow()) == 3)
                                                    {
                                                        break 'loop_;
                                                    }
                                                    {
                                                        {
                                                            let mut __tmp_13 = {
                                                                {
                                                                    lambda!(
                                                                        {
                                                                            let x: Ptr<i32> =
                                                                                x.as_pointer();
                                                                            let y: Ptr<i32> =
                                                                                y.as_pointer();
                                                                        },
                                                                        || -> i32 {
                                                                            return (x.read())
                                                                                + (y.read());
                                                                        }
                                                                    )
                                                                    .call()
                                                                }
                                                            };
                                                            libcc2rs::cout().with_mut(
                                                                |__v: &mut Stream| {
                                                                    __v.put(__tmp_13)
                                                                },
                                                            );
                                                        };
                                                        {
                                                            libcc2rs::cout().with_mut(
                                                                |__v: &mut Stream| {
                                                                    __v.put(' ' as i8)
                                                                },
                                                            );
                                                        }
                                                    };
                                                }
                                            } else if __instance == 1 {
                                                let y: Value<i32> = Rc::new(RefCell::new(20));
                                                {
                                                    if ((*y.borrow()) == 20) && ((*x.borrow()) == 3)
                                                    {
                                                        break 'loop_;
                                                    }
                                                    {
                                                        {
                                                            let mut __tmp_14 = {
                                                                {
                                                                    lambda!(
                                                                        {
                                                                            let x: Ptr<i32> =
                                                                                x.as_pointer();
                                                                            let y: Ptr<i32> =
                                                                                y.as_pointer();
                                                                        },
                                                                        || -> i32 {
                                                                            return (x.read())
                                                                                + (y.read());
                                                                        }
                                                                    )
                                                                    .call()
                                                                }
                                                            };
                                                            libcc2rs::cout().with_mut(
                                                                |__v: &mut Stream| {
                                                                    __v.put(__tmp_14)
                                                                },
                                                            );
                                                        };
                                                        {
                                                            libcc2rs::cout().with_mut(
                                                                |__v: &mut Stream| {
                                                                    __v.put(' ' as i8)
                                                                },
                                                            );
                                                        }
                                                    };
                                                }
                                            } else if __instance == 2 {
                                                let y: Value<i32> = Rc::new(RefCell::new(30));
                                                {
                                                    if ((*y.borrow()) == 20) && ((*x.borrow()) == 3)
                                                    {
                                                        break 'loop_;
                                                    }
                                                    {
                                                        {
                                                            let mut __tmp_15 = {
                                                                {
                                                                    lambda!(
                                                                        {
                                                                            let x: Ptr<i32> =
                                                                                x.as_pointer();
                                                                            let y: Ptr<i32> =
                                                                                y.as_pointer();
                                                                        },
                                                                        || -> i32 {
                                                                            return (x.read())
                                                                                + (y.read());
                                                                        }
                                                                    )
                                                                    .call()
                                                                }
                                                            };
                                                            libcc2rs::cout().with_mut(
                                                                |__v: &mut Stream| {
                                                                    __v.put(__tmp_15)
                                                                },
                                                            );
                                                        };
                                                        {
                                                            libcc2rs::cout().with_mut(
                                                                |__v: &mut Stream| {
                                                                    __v.put(' ' as i8)
                                                                },
                                                            );
                                                        }
                                                    };
                                                }
                                            }
                                        }
                                        __instance.prefix_inc();
                                    }
                                }
                            }
                        }
                    } else if __instance == 1 {
                        let x: Value<i32> = Rc::new(RefCell::new(2));
                        {
                            if (*x.borrow()) == 2 {
                                break 'for_body;
                            }
                            switch!(match *x.borrow() {
                                __v if __v == 3 => {
                                    break;
                                }
                                _ => {
                                    {
                                        libcc2rs::cout()
                                            .with_mut(|__v: &mut Stream| __v.put('d' as i8));
                                    };
                                }
                            });
                            {
                                {
                                    let mut __instance: i32 = 0;
                                    'loop_: while __instance < 3 {
                                        'for_body: {
                                            if __instance == 0 {
                                                let y: Value<i32> = Rc::new(RefCell::new(10));
                                                {
                                                    if ((*y.borrow()) == 20) && ((*x.borrow()) == 3)
                                                    {
                                                        break 'loop_;
                                                    }
                                                    {
                                                        {
                                                            let mut __tmp_16 = {
                                                                {
                                                                    lambda!(
                                                                        {
                                                                            let x: Ptr<i32> =
                                                                                x.as_pointer();
                                                                            let y: Ptr<i32> =
                                                                                y.as_pointer();
                                                                        },
                                                                        || -> i32 {
                                                                            return (x.read())
                                                                                + (y.read());
                                                                        }
                                                                    )
                                                                    .call()
                                                                }
                                                            };
                                                            libcc2rs::cout().with_mut(
                                                                |__v: &mut Stream| {
                                                                    __v.put(__tmp_16)
                                                                },
                                                            );
                                                        };
                                                        {
                                                            libcc2rs::cout().with_mut(
                                                                |__v: &mut Stream| {
                                                                    __v.put(' ' as i8)
                                                                },
                                                            );
                                                        }
                                                    };
                                                }
                                            } else if __instance == 1 {
                                                let y: Value<i32> = Rc::new(RefCell::new(20));
                                                {
                                                    if ((*y.borrow()) == 20) && ((*x.borrow()) == 3)
                                                    {
                                                        break 'loop_;
                                                    }
                                                    {
                                                        {
                                                            let mut __tmp_17 = {
                                                                {
                                                                    lambda!(
                                                                        {
                                                                            let x: Ptr<i32> =
                                                                                x.as_pointer();
                                                                            let y: Ptr<i32> =
                                                                                y.as_pointer();
                                                                        },
                                                                        || -> i32 {
                                                                            return (x.read())
                                                                                + (y.read());
                                                                        }
                                                                    )
                                                                    .call()
                                                                }
                                                            };
                                                            libcc2rs::cout().with_mut(
                                                                |__v: &mut Stream| {
                                                                    __v.put(__tmp_17)
                                                                },
                                                            );
                                                        };
                                                        {
                                                            libcc2rs::cout().with_mut(
                                                                |__v: &mut Stream| {
                                                                    __v.put(' ' as i8)
                                                                },
                                                            );
                                                        }
                                                    };
                                                }
                                            } else if __instance == 2 {
                                                let y: Value<i32> = Rc::new(RefCell::new(30));
                                                {
                                                    if ((*y.borrow()) == 20) && ((*x.borrow()) == 3)
                                                    {
                                                        break 'loop_;
                                                    }
                                                    {
                                                        {
                                                            let mut __tmp_18 = {
                                                                {
                                                                    lambda!(
                                                                        {
                                                                            let x: Ptr<i32> =
                                                                                x.as_pointer();
                                                                            let y: Ptr<i32> =
                                                                                y.as_pointer();
                                                                        },
                                                                        || -> i32 {
                                                                            return (x.read())
                                                                                + (y.read());
                                                                        }
                                                                    )
                                                                    .call()
                                                                }
                                                            };
                                                            libcc2rs::cout().with_mut(
                                                                |__v: &mut Stream| {
                                                                    __v.put(__tmp_18)
                                                                },
                                                            );
                                                        };
                                                        {
                                                            libcc2rs::cout().with_mut(
                                                                |__v: &mut Stream| {
                                                                    __v.put(' ' as i8)
                                                                },
                                                            );
                                                        }
                                                    };
                                                }
                                            }
                                        }
                                        __instance.prefix_inc();
                                    }
                                }
                            }
                        }
                    } else if __instance == 2 {
                        let x: Value<i32> = Rc::new(RefCell::new(3));
                        {
                            if (*x.borrow()) == 2 {
                                break 'for_body;
                            }
                            switch!(match *x.borrow() {
                                __v if __v == 3 => {
                                    break;
                                }
                                _ => {
                                    {
                                        libcc2rs::cout()
                                            .with_mut(|__v: &mut Stream| __v.put('d' as i8));
                                    };
                                }
                            });
                            {
                                {
                                    let mut __instance: i32 = 0;
                                    'loop_: while __instance < 3 {
                                        'for_body: {
                                            if __instance == 0 {
                                                let y: Value<i32> = Rc::new(RefCell::new(10));
                                                {
                                                    if ((*y.borrow()) == 20) && ((*x.borrow()) == 3)
                                                    {
                                                        break 'loop_;
                                                    }
                                                    {
                                                        {
                                                            let mut __tmp_19 = {
                                                                {
                                                                    lambda!(
                                                                        {
                                                                            let x: Ptr<i32> =
                                                                                x.as_pointer();
                                                                            let y: Ptr<i32> =
                                                                                y.as_pointer();
                                                                        },
                                                                        || -> i32 {
                                                                            return (x.read())
                                                                                + (y.read());
                                                                        }
                                                                    )
                                                                    .call()
                                                                }
                                                            };
                                                            libcc2rs::cout().with_mut(
                                                                |__v: &mut Stream| {
                                                                    __v.put(__tmp_19)
                                                                },
                                                            );
                                                        };
                                                        {
                                                            libcc2rs::cout().with_mut(
                                                                |__v: &mut Stream| {
                                                                    __v.put(' ' as i8)
                                                                },
                                                            );
                                                        }
                                                    };
                                                }
                                            } else if __instance == 1 {
                                                let y: Value<i32> = Rc::new(RefCell::new(20));
                                                {
                                                    if ((*y.borrow()) == 20) && ((*x.borrow()) == 3)
                                                    {
                                                        break 'loop_;
                                                    }
                                                    {
                                                        {
                                                            let mut __tmp_20 = {
                                                                {
                                                                    lambda!(
                                                                        {
                                                                            let x: Ptr<i32> =
                                                                                x.as_pointer();
                                                                            let y: Ptr<i32> =
                                                                                y.as_pointer();
                                                                        },
                                                                        || -> i32 {
                                                                            return (x.read())
                                                                                + (y.read());
                                                                        }
                                                                    )
                                                                    .call()
                                                                }
                                                            };
                                                            libcc2rs::cout().with_mut(
                                                                |__v: &mut Stream| {
                                                                    __v.put(__tmp_20)
                                                                },
                                                            );
                                                        };
                                                        {
                                                            libcc2rs::cout().with_mut(
                                                                |__v: &mut Stream| {
                                                                    __v.put(' ' as i8)
                                                                },
                                                            );
                                                        }
                                                    };
                                                }
                                            } else if __instance == 2 {
                                                let y: Value<i32> = Rc::new(RefCell::new(30));
                                                {
                                                    if ((*y.borrow()) == 20) && ((*x.borrow()) == 3)
                                                    {
                                                        break 'loop_;
                                                    }
                                                    {
                                                        {
                                                            let mut __tmp_21 = {
                                                                {
                                                                    lambda!(
                                                                        {
                                                                            let x: Ptr<i32> =
                                                                                x.as_pointer();
                                                                            let y: Ptr<i32> =
                                                                                y.as_pointer();
                                                                        },
                                                                        || -> i32 {
                                                                            return (x.read())
                                                                                + (y.read());
                                                                        }
                                                                    )
                                                                    .call()
                                                                }
                                                            };
                                                            libcc2rs::cout().with_mut(
                                                                |__v: &mut Stream| {
                                                                    __v.put(__tmp_21)
                                                                },
                                                            );
                                                        };
                                                        {
                                                            libcc2rs::cout().with_mut(
                                                                |__v: &mut Stream| {
                                                                    __v.put(' ' as i8)
                                                                },
                                                            );
                                                        }
                                                    };
                                                }
                                            }
                                        }
                                        __instance.prefix_inc();
                                    }
                                }
                            }
                        }
                    } else if __instance == 3 {
                        let x: Value<i32> = Rc::new(RefCell::new(4));
                        {
                            if (*x.borrow()) == 2 {
                                break 'for_body;
                            }
                            switch!(match *x.borrow() {
                                __v if __v == 3 => {
                                    break;
                                }
                                _ => {
                                    {
                                        libcc2rs::cout()
                                            .with_mut(|__v: &mut Stream| __v.put('d' as i8));
                                    };
                                }
                            });
                            {
                                {
                                    let mut __instance: i32 = 0;
                                    'loop_: while __instance < 3 {
                                        'for_body: {
                                            if __instance == 0 {
                                                let y: Value<i32> = Rc::new(RefCell::new(10));
                                                {
                                                    if ((*y.borrow()) == 20) && ((*x.borrow()) == 3)
                                                    {
                                                        break 'loop_;
                                                    }
                                                    {
                                                        {
                                                            let mut __tmp_22 = {
                                                                {
                                                                    lambda!(
                                                                        {
                                                                            let x: Ptr<i32> =
                                                                                x.as_pointer();
                                                                            let y: Ptr<i32> =
                                                                                y.as_pointer();
                                                                        },
                                                                        || -> i32 {
                                                                            return (x.read())
                                                                                + (y.read());
                                                                        }
                                                                    )
                                                                    .call()
                                                                }
                                                            };
                                                            libcc2rs::cout().with_mut(
                                                                |__v: &mut Stream| {
                                                                    __v.put(__tmp_22)
                                                                },
                                                            );
                                                        };
                                                        {
                                                            libcc2rs::cout().with_mut(
                                                                |__v: &mut Stream| {
                                                                    __v.put(' ' as i8)
                                                                },
                                                            );
                                                        }
                                                    };
                                                }
                                            } else if __instance == 1 {
                                                let y: Value<i32> = Rc::new(RefCell::new(20));
                                                {
                                                    if ((*y.borrow()) == 20) && ((*x.borrow()) == 3)
                                                    {
                                                        break 'loop_;
                                                    }
                                                    {
                                                        {
                                                            let mut __tmp_23 = {
                                                                {
                                                                    lambda!(
                                                                        {
                                                                            let x: Ptr<i32> =
                                                                                x.as_pointer();
                                                                            let y: Ptr<i32> =
                                                                                y.as_pointer();
                                                                        },
                                                                        || -> i32 {
                                                                            return (x.read())
                                                                                + (y.read());
                                                                        }
                                                                    )
                                                                    .call()
                                                                }
                                                            };
                                                            libcc2rs::cout().with_mut(
                                                                |__v: &mut Stream| {
                                                                    __v.put(__tmp_23)
                                                                },
                                                            );
                                                        };
                                                        {
                                                            libcc2rs::cout().with_mut(
                                                                |__v: &mut Stream| {
                                                                    __v.put(' ' as i8)
                                                                },
                                                            );
                                                        }
                                                    };
                                                }
                                            } else if __instance == 2 {
                                                let y: Value<i32> = Rc::new(RefCell::new(30));
                                                {
                                                    if ((*y.borrow()) == 20) && ((*x.borrow()) == 3)
                                                    {
                                                        break 'loop_;
                                                    }
                                                    {
                                                        {
                                                            let mut __tmp_24 = {
                                                                {
                                                                    lambda!(
                                                                        {
                                                                            let x: Ptr<i32> =
                                                                                x.as_pointer();
                                                                            let y: Ptr<i32> =
                                                                                y.as_pointer();
                                                                        },
                                                                        || -> i32 {
                                                                            return (x.read())
                                                                                + (y.read());
                                                                        }
                                                                    )
                                                                    .call()
                                                                }
                                                            };
                                                            libcc2rs::cout().with_mut(
                                                                |__v: &mut Stream| {
                                                                    __v.put(__tmp_24)
                                                                },
                                                            );
                                                        };
                                                        {
                                                            libcc2rs::cout().with_mut(
                                                                |__v: &mut Stream| {
                                                                    __v.put(' ' as i8)
                                                                },
                                                            );
                                                        }
                                                    };
                                                }
                                            }
                                        }
                                        __instance.prefix_inc();
                                    }
                                }
                            }
                        }
                    }
                }
                __instance.prefix_inc();
            }
        }
    }
    {
        libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put('\n' as i8));
    };
    0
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
impl CopyAssignable for std_tuple_int__long__unsigned_int_ {
    fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        unreachable!("std_tuple_int__long__unsigned_int_::copy_assign is never defined")
    }
}
impl MoveAssignable for std_tuple_int__long__unsigned_int_ {
    fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!("std_tuple_int__long__unsigned_int_::move_assign is never defined")
    }
}
pub fn __cpp2rust_init_globals() {
    let _ = in_place_index_0.with(|_| ());
    let _ = __cpp2rust_tuple_dangles_4.with(|_| ());
    let _ = __cpp2rust_is_tuple_5.with(|_| ());
    let _ = disable_sized_range_9.with(|_| ());
    let _ = enable_borrowed_range_10.with(|_| ());
}
