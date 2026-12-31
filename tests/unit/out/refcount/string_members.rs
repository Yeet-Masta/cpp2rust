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
pub fn construct_0() {
    let text: Value<Vec<i8>> = Rc::new(RefCell::new({
        let mut __bytes = (Ptr::<i8>::from_string_literal(b"hello")).to_c_bytes();
        __bytes.push(0);
        __bytes
    }));
    let _dtor_text = DestroyGuard::new(&text);
    {
        temporary!(__tmp_2: Value<CxxAllocator<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_1: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_4: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!(
            ((match (temporary!(
                __tmp_1,
                ({
                    temporary!(__tmp_2 = Rc::new(RefCell::new(CxxAllocator::zero_init())));
                    basic_string_construct_1(
                        __tmp_1.as_pointer(),
                        LvalueRef::bind(text.as_pointer()),
                        2_usize,
                        LvalueRef::bind(__tmp_2.as_pointer()),
                    )
                })
            ),)
            {
                (__tmp_0,) => {
                    (Ptr::<i8>::from_string_literal(b"llo")).with_c_str(|__s| {
                        (*__tmp_0.upgrade().deref())
                            [..(*__tmp_0.upgrade().deref()).len().saturating_sub(1)]
                            == *__s
                    })
                }
            }) && (match (temporary!(
                __tmp_4,
                ({
                    basic_string_construct_2(
                        __tmp_4.as_pointer(),
                        LvalueRef::bind(text.as_pointer()),
                        1_usize,
                        3_usize,
                    )
                })
            ),)
            {
                (__tmp_3,) => {
                    (Ptr::<i8>::from_string_literal(b"ell")).with_c_str(|__s| {
                        (*__tmp_3.upgrade().deref())
                            [..(*__tmp_3.upgrade().deref()).len().saturating_sub(1)]
                            == *__s
                    })
                }
            }))
        )
    };
    {
        temporary!(__tmp_7: Value<CxxAllocator<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_6: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!(
            (match (temporary!(
                __tmp_6,
                ({
                    temporary!(__tmp_7 = Rc::new(RefCell::new(CxxAllocator::zero_init())));
                    basic_string_construct_3(
                        __tmp_6.as_pointer(),
                        ParameterObject::bind(
                            (Rc::new(RefCell::new(CxxInitializerList::new(
                                ((Rc::new(RefCell::new(Box::<[_]>::from([
                                    ('a' as i8),
                                    ('b' as i8),
                                ]))))
                                .decay()),
                                2,
                            ))))
                            .as_pointer(),
                        ),
                        LvalueRef::bind(__tmp_7.as_pointer()),
                    )
                })
            ),)
            {
                (__tmp_5,) => {
                    (Ptr::<i8>::from_string_literal(b"ab")).with_c_str(|__s| {
                        (*__tmp_5.upgrade().deref())
                            [..(*__tmp_5.upgrade().deref()).len().saturating_sub(1)]
                            == *__s
                    })
                }
            })
        )
    };
}
pub fn modify_4() {
    let s: Value<Vec<i8>> = Rc::new(RefCell::new({
        let mut __bytes = (Ptr::<i8>::from_string_literal(b"abc")).to_c_bytes();
        __bytes.push(0);
        __bytes
    }));
    let _dtor_s = DestroyGuard::new(&s);
    {
        temporary!(__tmp_9: Value<Box<[ i8 ]> > = Rc::new(RefCell::new((0..2).map(|_| ZeroInitialization::zero_init()).collect())));
        temporary!(__tmp_8: Value<CxxInitializerList<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            temporary!(
                __tmp_8 = Rc::new(RefCell::new(CxxInitializerList::new(
                    (temporary!(
                        __tmp_9 =
                            Rc::new(RefCell::new(Box::<[_]>::from([('y' as i8), ('z' as i8),])))
                    )
                    .decay()),
                    2
                )))
            );
            basic_string_append_5(
                LvalueRef::bind({
                    {
                        {
                            let __s = (Ptr::<i8>::from_string_literal(b"defg"))
                                .with_slice((2_usize), |__s| __s.to_vec());
                            (*s.borrow_mut()).append_chars(&__s);
                        };
                        s.with_mut(|__b0| {
                            (*__b0).pop();
                            (*__b0).resize((*__b0).len() + (2_usize), ('x' as i8));
                            (*__b0).push(0);
                            s.as_pointer()
                        })
                    }
                }),
                ParameterObject::bind(__tmp_8.as_pointer()),
            )
        })
    };
    assert!(
        ({
            (Ptr::<i8>::from_string_literal(b"abcdexxyz"))
                .with_c_str(|__s| (*s.borrow())[..(*s.borrow()).len().saturating_sub(1)] == *__s)
        })
    );
    ({
        basic_string_insert_6(
            LvalueRef::bind(
                ({
                    basic_string_insert_7(
                        LvalueRef::bind(s.as_pointer()),
                        1_usize,
                        2_usize,
                        ('-' as i8),
                    )
                })
                .as_pointer(),
            ),
            0_usize,
            Ptr::<i8>::from_string_literal(b"0123"),
            2_usize,
        )
    });
    assert!(
        ({
            (Ptr::<i8>::from_string_literal(b"01a--bcdexxyz"))
                .with_c_str(|__s| (*s.borrow())[..(*s.borrow()).len().saturating_sub(1)] == *__s)
        })
    );
    {
        temporary!(__tmp_10: Value<RandomAccessIterator<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_13: Value<RandomAccessIterator<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_12: Value<RandomAccessIterator<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_11: Value<RandomAccessIterator<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __v: Value<RandomAccessIterator<i8>> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            ({
                temporary!(
                    __tmp_10,
                    Constructor::construct(
                        (__tmp_10.as_pointer()),
                        (
                            ((Rc::new(RefCell::new(RandomAccessIterator::Vec((s.decay())))))
                                .as_pointer())
                            .bind_lvalue_const(),
                        )
                    )
                );
                temporary!(
                    __tmp_11,
                    Constructor::construct(
                        (__tmp_11.as_pointer()),
                        ((temporary!(__tmp_12, {
                            let __n: Value<isize> = Rc::new(RefCell::new((2_isize)));
                            Addition::addition(
                                (__tmp_12.as_pointer()),
                                (temporary!(
                                    __tmp_13 = Rc::new(RefCell::new(RandomAccessIterator::Vec(
                                        (s.decay())
                                    )))
                                ))
                                .bind_lvalue_const(),
                                __n.as_pointer().bind_lvalue_const(),
                            )
                        }))
                        .bind_lvalue_const(),)
                    )
                );
                basic_string_erase_8(
                    __v.as_pointer(),
                    LvalueRef::bind(s.as_pointer()),
                    ParameterObject::bind(__tmp_10.as_pointer()),
                    ParameterObject::bind(__tmp_11.as_pointer()),
                )
            });
        }
    };
    {
        (*s.borrow_mut()).replace_chars((1_usize), (2_usize), &[]);
    };
    {
        temporary!(__tmp_15: Value<RandomAccessIterator<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_14: Value<RandomAccessIterator<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!(
            (((Ptr::<i8>::from_string_literal(b"abcdexxyz"))
                .with_c_str(|__s| (*s.borrow())[..(*s.borrow()).len().saturating_sub(1)] == *__s))
                && ((((Indirection::indirection(
                    (temporary!(
                        __tmp_14,
                        ({
                            temporary!(
                                __tmp_15,
                                Constructor::construct(
                                    (__tmp_15.as_pointer()),
                                    (((Rc::new(RefCell::new(RandomAccessIterator::Vec(
                                        (s.decay())
                                    ))))
                                    .as_pointer())
                                    .bind_lvalue_const(),)
                                )
                            );
                            basic_string_erase_9(
                                __tmp_14.as_pointer(),
                                LvalueRef::bind(s.as_pointer()),
                                ParameterObject::bind(__tmp_15.as_pointer()),
                            )
                        })
                    ))
                    .bind_lvalue_const()
                ))
                .as_pointer()
                .read()) as i32)
                    == (('b' as i8) as i32)))
        )
    };
    ({
        basic_string_replace_10(
            LvalueRef::bind(
                ({
                    basic_string_replace_11(
                        LvalueRef::bind(s.as_pointer()),
                        0_usize,
                        2_usize,
                        Ptr::<i8>::from_string_literal(b"BC"),
                    )
                })
                .as_pointer(),
            ),
            { ((*s.borrow()).len() - 1).wrapping_sub(1_usize) },
            1_usize,
            3_usize,
            ('Z' as i8),
        )
    });
    assert!(
        ({
            (Ptr::<i8>::from_string_literal(b"BCdexxyZZZ"))
                .with_c_str(|__s| (*s.borrow())[..(*s.borrow()).len().saturating_sub(1)] == *__s)
        })
    );
    ({
        basic_string_assign_12(
            LvalueRef::bind(s.as_pointer()),
            Ptr::<i8>::from_string_literal(b"hello"),
            4_usize,
        )
    });
    ({ basic_string_resize_13(LvalueRef::bind(s.as_pointer()), 6_usize, ('!' as i8)) });
    assert!(
        ({
            ((Ptr::<i8>::from_string_literal(b"hell!!"))
                .with_c_str(|__s| (*s.borrow())[..(*s.borrow()).len().saturating_sub(1)] == *__s))
                && (match (({
                    basic_string_assign_14(LvalueRef::bind(s.as_pointer()), 3_usize, ('k' as i8))
                })
                .as_pointer(),)
                {
                    (__tmp_16,) => (Ptr::<i8>::from_string_literal(b"kkk")).with_c_str(|__s| {
                        (*__tmp_16.upgrade().deref())
                            [..(*__tmp_16.upgrade().deref()).len().saturating_sub(1)]
                            == *__s
                    }),
                })
        })
    );
    {
        temporary!(__tmp_18: Value<Box<[ i8 ]> > = Rc::new(RefCell::new((0..2).map(|_| ZeroInitialization::zero_init()).collect())));
        temporary!(__tmp_17: Value<CxxInitializerList<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            temporary!(
                __tmp_17 = Rc::new(RefCell::new(CxxInitializerList::new(
                    (temporary!(
                        __tmp_18 =
                            Rc::new(RefCell::new(Box::<[_]>::from([('a' as i8), ('b' as i8),])))
                    )
                    .decay()),
                    2
                )))
            );
            basic_string_operator_PlusEqual_15(
                LvalueRef::bind(s.as_pointer()),
                ParameterObject::bind(__tmp_17.as_pointer()),
            )
        })
    };
    let other: Value<Vec<i8>> = Rc::new(RefCell::new({
        let mut __bytes = (Ptr::<i8>::from_string_literal(b"other")).to_c_bytes();
        __bytes.push(0);
        __bytes
    }));
    let _dtor_other = DestroyGuard::new(&other);
    ({
        basic_string_swap_16(
            LvalueRef::bind(s.as_pointer()),
            LvalueRef::bind(other.as_pointer()),
        )
    });
    assert!(
        ({
            ((Ptr::<i8>::from_string_literal(b"other"))
                .with_c_str(|__s| (*s.borrow())[..(*s.borrow()).len().saturating_sub(1)] == *__s))
                && ((Ptr::<i8>::from_string_literal(b"kkkab")).with_c_str(|__s| {
                    (*other.borrow())[..(*other.borrow()).len().saturating_sub(1)] == *__s
                }))
        })
    );
    let buffer: Value<Box<[i8]>> = Rc::new(RefCell::new(Box::<[_]>::from([0_i8; 4])));
    {
        temporary!(__tmp_20: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!(
            ((({
                basic_string_copy_17(
                    LvalueRef::bind(s.as_pointer()),
                    buffer.decay(),
                    3_usize,
                    1_usize,
                )
            }) == 3_usize)
                && (match (temporary!(
                    __tmp_20 = Rc::new(RefCell::new({
                        let mut __bytes = (buffer.decay()).to_c_bytes();
                        __bytes.push(0);
                        __bytes
                    }))
                ),)
                {
                    (__tmp_19,) => {
                        (Ptr::<i8>::from_string_literal(b"the")).with_c_str(|__s| {
                            (*__tmp_19.upgrade().deref())
                                [..(*__tmp_19.upgrade().deref()).len().saturating_sub(1)]
                                == *__s
                        })
                    }
                }))
        )
    };
}
pub fn search_18() {
    let s: Value<Vec<i8>> = Rc::new(RefCell::new({
        let mut __bytes = (Ptr::<i8>::from_string_literal(b"abcabc")).to_c_bytes();
        __bytes.push(0);
        __bytes
    }));
    let _dtor_s = DestroyGuard::new(&s);
    assert!(
        ({
            (({
                basic_string_find_19(
                    LvalueRef::bind(s.as_pointer()),
                    Ptr::<i8>::from_string_literal(b"bcx"),
                    0_usize,
                    2_usize,
                )
            }) == 1_usize)
                && ((*s.borrow()).rfind_chars(
                    &(Ptr::<i8>::from_string_literal(b"ab")).to_c_bytes(),
                    (usize::MAX),
                ) == 3_usize)
        })
    );
    assert!(
        ((({
            basic_string_find_first_of_20(
                LvalueRef::bind(s.as_pointer()),
                Ptr::<i8>::from_string_literal(b"cb"),
                0_usize,
            )
        }) == 1_usize)
            && (({
                basic_string_find_last_of_21(
                    LvalueRef::bind(s.as_pointer()),
                    ('a' as i8),
                    usize::MAX,
                )
            }) == 3_usize))
    );
    assert!(
        ((({
            basic_string_find_first_not_of_22(
                LvalueRef::bind(s.as_pointer()),
                Ptr::<i8>::from_string_literal(b"ab"),
                0_usize,
            )
        }) == 2_usize)
            && (({
                basic_string_find_last_not_of_23(
                    LvalueRef::bind(s.as_pointer()),
                    Ptr::<i8>::from_string_literal(b"c"),
                    usize::MAX,
                )
            }) == 4_usize))
    );
    assert!(
        ({
            ({
                let __hay = &(*s.borrow())[..(*s.borrow()).len().saturating_sub(1)];
                (Ptr::<i8>::from_string_literal(b"abcabcabc")).with_c_str(|__needle| {
                    ((0_usize)..=__hay.len().saturating_sub(__needle.len()))
                        .find(|&__i| __hay[__i..].starts_with(__needle))
                        .unwrap_or(usize::MAX)
                })
            } == usize::MAX)
        })
    );
    assert!(
        ({
            (((*s.borrow()).compare_chars(&(Ptr::<i8>::from_string_literal(b"abd")).to_c_bytes())
                as i32)
                < 0)
                && (({
                    basic_string_compare_24(
                        LvalueRef::bind(s.as_pointer()),
                        3_usize,
                        3_usize,
                        Ptr::<i8>::from_string_literal(b"abc"),
                    )
                }) == 0)
        })
    );
    assert!(
        ({
            (((({ basic_string_at_25(LvalueRef::bind(s.as_pointer()), 2_usize) })
                .const_cast()
                .read()) as i32)
                == (('c' as i8) as i32))
                && (({ basic_string_capacity_26(LvalueRef::bind(s.as_pointer())) })
                    >= ((*s.borrow()).len() - 1))
        })
    );
}
pub fn numbers_27() {
    let end: Value<usize> = Rc::new(RefCell::new(0_usize));
    {
        temporary!(__tmp_21: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!(
            ((({
                temporary!(
                    __tmp_21 = Rc::new(RefCell::new({
                        let mut __bytes = (Ptr::<i8>::from_string_literal(b"12x")).to_c_bytes();
                        __bytes.push(0);
                        __bytes
                    }))
                );
                stoi_28(
                    LvalueRef::bind(__tmp_21.as_pointer()),
                    (end.as_pointer()),
                    10,
                )
            }) == 12)
                && ((*end.borrow()) == 2_usize))
        )
    };
    {
        temporary!(__tmp_22: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_23: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!(
            ((({
                temporary!(
                    __tmp_22 = Rc::new(RefCell::new({
                        let mut __bytes = (Ptr::<i8>::from_string_literal(b"ff")).to_c_bytes();
                        __bytes.push(0);
                        __bytes
                    }))
                );
                stol_29(
                    LvalueRef::bind(__tmp_22.as_pointer()),
                    Ptr::<usize>::null(),
                    16,
                )
            }) == 255_i64)
                && (({
                    temporary!(
                        __tmp_23 = Rc::new(RefCell::new({
                            let mut __bytes = (Ptr::<i8>::from_string_literal(b"7")).to_c_bytes();
                            __bytes.push(0);
                            __bytes
                        }))
                    );
                    stoull_30(
                        LvalueRef::bind(__tmp_23.as_pointer()),
                        Ptr::<usize>::null(),
                        10,
                    )
                }) == 7_u64))
        )
    };
    {
        temporary!(__tmp_24: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!(
            ((({
                temporary!(
                    __tmp_24 = Rc::new(RefCell::new({
                        let mut __bytes = (Ptr::<i8>::from_string_literal(b"2.5e1")).to_c_bytes();
                        __bytes.push(0);
                        __bytes
                    }))
                );
                stod_31(LvalueRef::bind(__tmp_24.as_pointer()), (end.as_pointer()))
            }) == 25_f64)
                && ((*end.borrow()) == 5_usize))
        )
    };
    {
        temporary!(__tmp_25: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!(
            (({
                temporary!(
                    __tmp_25 = Rc::new(RefCell::new({
                        let mut __bytes = (Ptr::<i8>::from_string_literal(b"-0.5")).to_c_bytes();
                        __bytes.push(0);
                        __bytes
                    }))
                );
                stof_32(LvalueRef::bind(__tmp_25.as_pointer()), Ptr::<usize>::null())
            }) == -0.5_f32)
        )
    };
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    ({ construct_0() });
    ({ modify_4() });
    ({ search_18() });
    ({ numbers_27() });
    return 0;
}
pub fn basic_string_construct_1(
    __return: Ptr<Vec<i8>>,
    other: LvalueRef<Const<Vec<i8>>>,
    mut pos: usize,
    _a2: LvalueRef<Const<CxxAllocator<i8>>>,
) {
    let other = other.const_cast();
    let _a2 = _a2.const_cast();
    if ({ pos } > { ((*other.upgrade().deref()).len() - 1) }) {
        std::process::abort();
    }
    __return.write({
        let mut __tmp_26 = { (other.decay()).offset((pos) as isize) };
        let mut __tmp_27 = {
            ((((*other.upgrade().deref()).len() - 1) as u64).wrapping_sub((pos as u64)) as usize)
        };
        let mut __v = Vec::with_capacity((__tmp_27) + 1);
        (__tmp_26).with_slice((__tmp_27), |__s| __v.extend_from_slice(__s));
        __v.push(0);
        __v
    });
    return;
}
pub fn basic_string_construct_2(
    __return: Ptr<Vec<i8>>,
    other: LvalueRef<Const<Vec<i8>>>,
    mut pos: usize,
    mut n: usize,
) {
    let other = other.const_cast();
    if ({ pos } > { ((*other.upgrade().deref()).len() - 1) }) {
        std::process::abort();
    }
    __return.write({
        let mut __tmp_28 = { (other.decay()).offset((pos) as isize) };
        let mut __tmp_29 = {
            ((libcc2rs::min(
                (n as u64),
                ({ (((*other.upgrade().deref()).len() - 1) as u64).wrapping_sub((pos as u64)) }),
            )) as usize)
        };
        let mut __v = Vec::with_capacity((__tmp_29) + 1);
        (__tmp_28).with_slice((__tmp_29), |__s| __v.extend_from_slice(__s));
        __v.push(0);
        __v
    });
    return;
}
pub fn basic_string_construct_3(
    __return: Ptr<Vec<i8>>,
    list: ParameterObject<CxxInitializerList<i8>>,
    _a1: LvalueRef<Const<CxxAllocator<i8>>>,
) {
    let list = list.as_pointer();
    let _a1 = _a1.const_cast();
    __return.write({
        let mut __tmp_30 = { ({ (*list.upgrade().deref()).begin() }) };
        let mut __tmp_31 = { (*list.upgrade().deref()).size() };
        let mut __v = Vec::with_capacity((__tmp_31) + 1);
        (__tmp_30).with_slice((__tmp_31), |__s| __v.extend_from_slice(__s));
        __v.push(0);
        __v
    });
    return;
}
pub fn basic_string_capacity_26(self_: LvalueRef<Const<Vec<i8>>>) -> usize {
    let self_ = self_.const_cast();
    return ((libcc2rs::max(
        ({ (((*self_.upgrade().deref()).len() - 1) as u64) }),
        (15_u64),
    )) as usize);
}
pub fn basic_string_resize_13(self_: LvalueRef<Vec<i8>>, mut n: usize, mut c: i8) {
    let self_ = self_.as_pointer();
    if ({ n } > { ((*self_.upgrade().deref()).len() - 1) }) {
        {
            let mut __tmp_32 = {
                ((n as u64).wrapping_sub((((*self_.upgrade().deref()).len() - 1) as u64)) as usize)
            };
            let mut __tmp_33 = { c };
            self_.with_mut(|__b0| {
                (*__b0).pop();
                (*__b0).resize((*__b0).len() + (__tmp_32), (__tmp_33));
                (*__b0).push(0);
            })
        };
    } else {
        {
            let mut __tmp_34 = { n };
            self_.with_mut(|__b0| {
                (*__b0).pop();
                (*__b0).resize((__tmp_34) as usize, 0);
                (*__b0).push(0)
            })
        };
    }
}
pub fn basic_string_at_25(
    self_: LvalueRef<Const<Vec<i8>>>,
    mut pos: usize,
) -> LvalueRef<Const<i8>> {
    let self_ = self_.const_cast();
    if ({ pos } >= { ((*self_.upgrade().deref()).len() - 1) }) {
        std::process::abort();
    }
    return LvalueRef::bind(self_.decay().offset(pos));
}
pub fn basic_string_append_5(
    self_: LvalueRef<Vec<i8>>,
    list: ParameterObject<CxxInitializerList<i8>>,
) -> LvalueRef<Vec<i8>> {
    let list = list.as_pointer();
    let self_ = self_.as_pointer();
    return LvalueRef::bind({
        let mut __tmp_35 = { ({ (*list.upgrade().deref()).begin() }) };
        let mut __tmp_36 = { (*list.upgrade().deref()).size() };
        let __s = (__tmp_35).with_slice((__tmp_36), |__s| __s.to_vec());
        self_.with_mut(|__v: &mut Vec<i8>| __v.append_chars(&__s));
        (self_).clone()
    });
}
pub fn basic_string_operator_PlusEqual_15(
    self_: LvalueRef<Vec<i8>>,
    list: ParameterObject<CxxInitializerList<i8>>,
) -> LvalueRef<Vec<i8>> {
    let list = list.as_pointer();
    let self_ = self_.as_pointer();
    return LvalueRef::bind({
        let mut __tmp_37 = { ({ (*list.upgrade().deref()).begin() }) };
        let mut __tmp_38 = { (*list.upgrade().deref()).size() };
        let __s = (__tmp_37).with_slice((__tmp_38), |__s| __s.to_vec());
        self_.with_mut(|__v: &mut Vec<i8>| __v.append_chars(&__s));
        (self_).clone()
    });
}
pub fn basic_string_assign_12(
    self_: LvalueRef<Vec<i8>>,
    mut chars: Ptr<i8>,
    mut n: usize,
) -> LvalueRef<Vec<i8>> {
    let self_ = self_.as_pointer();
    return LvalueRef::bind({
        temporary!(__tmp_39: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            self_.write(
                (temporary!(
                    __tmp_39 = Rc::new(RefCell::new({
                        let mut __v = Vec::with_capacity((n) + 1);
                        (chars).with_slice((n), |__s| __v.extend_from_slice(__s));
                        __v.push(0);
                        __v
                    }))
                ))
                .with_mut(|__v: &mut Vec<i8>| __v.take_chars()),
            );
            (self_).clone()
        }
    });
}
pub fn basic_string_assign_14(
    self_: LvalueRef<Vec<i8>>,
    mut n: usize,
    mut c: i8,
) -> LvalueRef<Vec<i8>> {
    let self_ = self_.as_pointer();
    self_.with_mut(|__b0| {
        (*__b0).clear();
        (*__b0).push(0)
    });
    return LvalueRef::bind({
        let mut __tmp_40 = { n };
        let mut __tmp_41 = { c };
        self_.with_mut(|__b0| {
            (*__b0).pop();
            (*__b0).resize((*__b0).len() + (__tmp_40), (__tmp_41));
            (*__b0).push(0);
            (self_).clone()
        })
    });
}
pub fn basic_string_insert_6(
    self_: LvalueRef<Vec<i8>>,
    mut pos: usize,
    mut chars: Ptr<i8>,
    mut n: usize,
) -> LvalueRef<Vec<i8>> {
    let self_ = self_.as_pointer();
    return LvalueRef::bind({
        let mut __tmp_42 = {
            {
                let mut __v = Vec::with_capacity((n) + 1);
                (chars).with_slice((n), |__s| __v.extend_from_slice(__s));
                __v.push(0);
                __v
            }
        };
        self_.with_mut(|__v: &mut Vec<i8>| __v.insert_chars((pos), (__tmp_42).chars()));
        (self_).clone()
    });
}
pub fn basic_string_insert_7(
    self_: LvalueRef<Vec<i8>>,
    mut pos: usize,
    mut n: usize,
    mut c: i8,
) -> LvalueRef<Vec<i8>> {
    let self_ = self_.as_pointer();
    return LvalueRef::bind({
        let mut __tmp_43 = {
            vec![(c); (n) as usize]
                .iter()
                .cloned()
                .chain(std::iter::once(0))
                .collect::<Vec<_>>()
        };
        self_.with_mut(|__v: &mut Vec<i8>| __v.insert_chars((pos), (__tmp_43).chars()));
        (self_).clone()
    });
}
pub fn basic_string_erase_9(
    __return: Ptr<RandomAccessIterator<i8>>,
    self_: LvalueRef<Vec<i8>>,
    position: ParameterObject<RandomAccessIterator<i8>>,
) {
    let position = position.as_pointer();
    let self_ = self_.as_pointer();
    let mut pos: usize = {
        temporary!(__tmp_45: Value<RandomAccessIterator<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ((match (temporary!(
            __tmp_45 = Rc::new(RefCell::new(RandomAccessIterator::Vec((self_.decay()))))
        ),)
        {
            (__tmp_44,) => {
                let __r: Value<isize> = Rc::new(RefCell::new(0));
                Subtraction::subtraction(
                    __r.as_pointer(),
                    ((position).clone()).bind_lvalue_const(),
                    ((__tmp_44).clone()).bind_lvalue_const(),
                );
                __r.as_pointer().read()
            }
        }) as usize)
    };
    {
        self_.with_mut(|__v: &mut Vec<i8>| __v.replace_chars((pos), (1_usize), &[]));
    };
    {
        temporary!(__tmp_46: Value<RandomAccessIterator<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __n: Value<isize> = Rc::new(RefCell::new((pos as isize)));
            Addition::addition(
                (__return.clone()),
                (temporary!(
                    __tmp_46 = Rc::new(RefCell::new(RandomAccessIterator::Vec((self_.decay()))))
                ))
                .bind_lvalue_const(),
                __n.as_pointer().bind_lvalue_const(),
            )
        }
    };
    return;
}
pub fn basic_string_erase_8(
    __return: Ptr<RandomAccessIterator<i8>>,
    self_: LvalueRef<Vec<i8>>,
    first: ParameterObject<RandomAccessIterator<i8>>,
    last: ParameterObject<RandomAccessIterator<i8>>,
) {
    let first = first.as_pointer();
    let last = last.as_pointer();
    let self_ = self_.as_pointer();
    let mut pos: usize = {
        temporary!(__tmp_48: Value<RandomAccessIterator<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ((match (temporary!(
            __tmp_48 = Rc::new(RefCell::new(RandomAccessIterator::Vec((self_.decay()))))
        ),)
        {
            (__tmp_47,) => {
                let __r: Value<isize> = Rc::new(RefCell::new(0));
                Subtraction::subtraction(
                    __r.as_pointer(),
                    ((first).clone()).bind_lvalue_const(),
                    ((__tmp_47).clone()).bind_lvalue_const(),
                );
                __r.as_pointer().read()
            }
        }) as usize)
    };
    {
        let mut __tmp_49 = {
            (({
                let __r: Value<isize> = Rc::new(RefCell::new(0));
                Subtraction::subtraction(
                    __r.as_pointer(),
                    ((last).clone()).bind_lvalue_const(),
                    ((first).clone()).bind_lvalue_const(),
                );
                __r.as_pointer().read()
            }) as usize)
        };
        self_.with_mut(|__v: &mut Vec<i8>| __v.replace_chars((pos), (__tmp_49), &[]));
    };
    {
        temporary!(__tmp_50: Value<RandomAccessIterator<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __n: Value<isize> = Rc::new(RefCell::new((pos as isize)));
            Addition::addition(
                (__return.clone()),
                (temporary!(
                    __tmp_50 = Rc::new(RefCell::new(RandomAccessIterator::Vec((self_.decay()))))
                ))
                .bind_lvalue_const(),
                __n.as_pointer().bind_lvalue_const(),
            )
        }
    };
    return;
}
pub fn basic_string_replace_11(
    self_: LvalueRef<Vec<i8>>,
    mut pos: usize,
    mut count: usize,
    mut chars: Ptr<i8>,
) -> LvalueRef<Vec<i8>> {
    let self_ = self_.as_pointer();
    let copy: Value<Vec<i8>> = Rc::new(RefCell::new({
        let mut __bytes = (chars).to_c_bytes();
        __bytes.push(0);
        __bytes
    }));
    let _dtor_copy = DestroyGuard::new(&copy);
    return LvalueRef::bind({
        let mut __tmp_51 = { (copy.decay()) };
        let mut __tmp_52 = { ((*copy.borrow()).len() - 1) };
        let __s = (__tmp_51).with_slice((__tmp_52), |__s| __s.to_vec());
        self_.with_mut(|__v: &mut Vec<i8>| __v.replace_chars((pos), (count), &__s));
        (self_).clone()
    });
}
pub fn basic_string_replace_10(
    self_: LvalueRef<Vec<i8>>,
    mut pos: usize,
    mut count: usize,
    mut n: usize,
    mut c: i8,
) -> LvalueRef<Vec<i8>> {
    let self_ = self_.as_pointer();
    let chars: Value<Vec<i8>> = Rc::new(RefCell::new(
        vec![(c); (n) as usize]
            .iter()
            .cloned()
            .chain(std::iter::once(0))
            .collect::<Vec<_>>(),
    ));
    let _dtor_chars = DestroyGuard::new(&chars);
    return LvalueRef::bind({
        let mut __tmp_53 = { (chars.decay()) };
        let mut __tmp_54 = { ((*chars.borrow()).len() - 1) };
        let __s = (__tmp_53).with_slice((__tmp_54), |__s| __s.to_vec());
        self_.with_mut(|__v: &mut Vec<i8>| __v.replace_chars((pos), (count), &__s));
        (self_).clone()
    });
}
pub fn basic_string_copy_17(
    self_: LvalueRef<Const<Vec<i8>>>,
    mut to: Ptr<i8>,
    mut n: usize,
    mut pos: usize,
) -> usize {
    let self_ = self_.const_cast();
    if ({ pos } > { ((*self_.upgrade().deref()).len() - 1) }) {
        std::process::abort();
    }
    n = ((libcc2rs::min(
        (n as u64),
        ({ (((*self_.upgrade().deref()).len() - 1) as u64).wrapping_sub((pos as u64)) }),
    )) as usize);
    {
        let mut i: usize = 0_usize;
        'loop_: while (i < n) {
            'for_body: {
                elem!(to, i).write((index!(self_, (pos).wrapping_add(i)).read()));
            }
            i.prefix_inc();
        }
    }
    return n;
}
pub fn basic_string_swap_16(self_: LvalueRef<Vec<i8>>, other: LvalueRef<Vec<i8>>) {
    let self_ = self_.as_pointer();
    let other = other.as_pointer();
    swap(
        ((self_).clone()).bind_lvalue(),
        ((other).clone()).bind_lvalue(),
    );
}
pub fn basic_string_compare_24(
    self_: LvalueRef<Const<Vec<i8>>>,
    mut pos: usize,
    mut count: usize,
    mut chars: Ptr<i8>,
) -> i32 {
    let self_ = self_.const_cast();
    return {
        temporary!(__tmp_55: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        (*temporary!(
            __tmp_55 = Rc::new(RefCell::new({
                let mut __tmp1 = (*self_.upgrade().deref())[(pos)
                    ..::std::cmp::min(
                        (pos).saturating_add((count)),
                        (*self_.upgrade().deref()).len().saturating_sub(1),
                    )]
                    .to_vec();
                __tmp1.push(0);
                __tmp1
            }))
        )
        .upgrade()
        .deref())
        .compare_chars(&(chars).to_c_bytes()) as i32
    };
}
pub fn has_char_33(mut chars: Ptr<i8>, mut n: usize, mut c: i8) -> bool {
    {
        let mut i: usize = 0_usize;
        'loop_: while (i < n) {
            'for_body: {
                if ({ ((elem!(chars, i).read()) as i32) } == { (c as i32) }) {
                    return true;
                }
            }
            i.prefix_inc();
        }
    }
    return false;
}
pub fn count_chars_34(mut chars: Ptr<i8>) -> usize {
    let mut n: usize = 0_usize;
    'loop_: while (((elem!(chars, n).read()) as i32) != (0_i8 as i32)) {
        n.prefix_inc();
    }
    return n;
}
pub fn basic_string_find_19(
    self_: LvalueRef<Const<Vec<i8>>>,
    mut chars: Ptr<i8>,
    mut pos: usize,
    mut n: usize,
) -> usize {
    let self_ = self_.const_cast();
    return {
        temporary!(__tmp_56: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        (*self_.upgrade().deref()).find_chars(
            (*temporary!(
                __tmp_56 = Rc::new(RefCell::new({
                    let mut __v = Vec::with_capacity((n) + 1);
                    (chars).with_slice((n), |__s| __v.extend_from_slice(__s));
                    __v.push(0);
                    __v
                }))
            )
            .upgrade()
            .deref())
            .chars(),
            (pos),
        )
    };
}
pub fn basic_string_find_first_of_35(
    self_: LvalueRef<Const<Vec<i8>>>,
    mut chars: Ptr<i8>,
    mut pos: usize,
    mut n: usize,
) -> usize {
    let self_ = self_.const_cast();
    {
        let mut i: usize = pos;
        'loop_: while ({ i } < { ((*self_.upgrade().deref()).len() - 1) }) {
            'for_body: {
                if ({ has_char_33((chars).clone(), n, (index!(self_, i).read())) }) {
                    return i;
                }
            }
            i.prefix_inc();
        }
    }
    return usize::MAX;
}
pub fn basic_string_find_first_of_20(
    self_: LvalueRef<Const<Vec<i8>>>,
    mut chars: Ptr<i8>,
    mut pos: usize,
) -> usize {
    let self_ = self_.const_cast();
    return ({
        basic_string_find_first_of_35(
            LvalueRef::bind((self_).clone()),
            (chars).clone(),
            pos,
            ({ count_chars_34((chars).clone()) }),
        )
    });
}
pub fn basic_string_find_first_not_of_36(
    self_: LvalueRef<Const<Vec<i8>>>,
    mut chars: Ptr<i8>,
    mut pos: usize,
    mut n: usize,
) -> usize {
    let self_ = self_.const_cast();
    {
        let mut i: usize = pos;
        'loop_: while ({ i } < { ((*self_.upgrade().deref()).len() - 1) }) {
            'for_body: {
                if !({ has_char_33((chars).clone(), n, (index!(self_, i).read())) }) {
                    return i;
                }
            }
            i.prefix_inc();
        }
    }
    return usize::MAX;
}
pub fn basic_string_find_first_not_of_22(
    self_: LvalueRef<Const<Vec<i8>>>,
    mut chars: Ptr<i8>,
    mut pos: usize,
) -> usize {
    let self_ = self_.const_cast();
    return ({
        basic_string_find_first_not_of_36(
            LvalueRef::bind((self_).clone()),
            (chars).clone(),
            pos,
            ({ count_chars_34((chars).clone()) }),
        )
    });
}
pub fn basic_string_find_last_of_37(
    self_: LvalueRef<Const<Vec<i8>>>,
    mut chars: Ptr<i8>,
    mut pos: usize,
    mut n: usize,
) -> usize {
    let self_ = self_.const_cast();
    if (*self_.upgrade().deref()).len() <= 1 {
        return usize::MAX;
    }
    {
        let mut i: usize = ((libcc2rs::min(
            (pos as u64),
            ({ (((*self_.upgrade().deref()).len() - 1).wrapping_sub(1_usize) as u64) }),
        ))
        .wrapping_add(1_u64) as usize);
        'loop_: while (i > 0_usize) {
            'for_body: {
                if ({
                    has_char_33(
                        (chars).clone(),
                        n,
                        (index!(self_, (i).wrapping_sub(1_usize)).read()),
                    )
                }) {
                    return (i).wrapping_sub(1_usize);
                }
            }
            i.prefix_dec();
        }
    }
    return usize::MAX;
}
pub fn basic_string_find_last_of_21(
    self_: LvalueRef<Const<Vec<i8>>>,
    c: i8,
    mut pos: usize,
) -> usize {
    let self_ = self_.const_cast();
    let c: Value<i8> = Rc::new(RefCell::new(c));
    return ({
        basic_string_find_last_of_37(
            LvalueRef::bind((self_).clone()),
            (c.as_pointer()),
            pos,
            1_usize,
        )
    });
}
pub fn basic_string_find_last_not_of_38(
    self_: LvalueRef<Const<Vec<i8>>>,
    mut chars: Ptr<i8>,
    mut pos: usize,
    mut n: usize,
) -> usize {
    let self_ = self_.const_cast();
    if (*self_.upgrade().deref()).len() <= 1 {
        return usize::MAX;
    }
    {
        let mut i: usize = ((libcc2rs::min(
            (pos as u64),
            ({ (((*self_.upgrade().deref()).len() - 1).wrapping_sub(1_usize) as u64) }),
        ))
        .wrapping_add(1_u64) as usize);
        'loop_: while (i > 0_usize) {
            'for_body: {
                if !({
                    has_char_33(
                        (chars).clone(),
                        n,
                        (index!(self_, (i).wrapping_sub(1_usize)).read()),
                    )
                }) {
                    return (i).wrapping_sub(1_usize);
                }
            }
            i.prefix_dec();
        }
    }
    return usize::MAX;
}
pub fn basic_string_find_last_not_of_23(
    self_: LvalueRef<Const<Vec<i8>>>,
    mut chars: Ptr<i8>,
    mut pos: usize,
) -> usize {
    let self_ = self_.const_cast();
    return ({
        basic_string_find_last_not_of_38(
            LvalueRef::bind((self_).clone()),
            (chars).clone(),
            pos,
            ({ count_chars_34((chars).clone()) }),
        )
    });
}
pub fn stod_31(string: LvalueRef<Const<Vec<i8>>>, mut end: Ptr<usize>) -> f64 {
    let string = string.const_cast();
    let mut begin: Ptr<i8> = (string.decay());
    let after: Value<Ptr<i8>> = Rc::new(RefCell::new(Ptr::<i8>::null()));
    let mut saved: i32 = (libcc2rs::cpp2rust_errno().read());
    libcc2rs::cpp2rust_errno().write(0);
    let mut value: f64 = libcc2rs::c_strtod(((begin).clone()), (after.as_pointer()));
    if ({ (*after.borrow()).clone() } == { (begin).clone() }) {
        std::process::abort();
    }
    if ((libcc2rs::cpp2rust_errno().read()) == libc::ERANGE) {
        std::process::abort();
    }
    libcc2rs::cpp2rust_errno().write(saved);
    if !((end).is_null()) {
        end.write({ ((((*after.borrow()).clone() - (begin).clone()) as i64) as usize) });
    }
    return value;
}
pub fn stof_32(string: LvalueRef<Const<Vec<i8>>>, mut end: Ptr<usize>) -> f32 {
    let string = string.const_cast();
    let mut begin: Ptr<i8> = (string.decay());
    let after: Value<Ptr<i8>> = Rc::new(RefCell::new(Ptr::<i8>::null()));
    let mut saved: i32 = (libcc2rs::cpp2rust_errno().read());
    libcc2rs::cpp2rust_errno().write(0);
    let mut value: f32 = libcc2rs::c_strtof(((begin).clone()), (after.as_pointer()));
    if ({ (*after.borrow()).clone() } == { (begin).clone() }) {
        std::process::abort();
    }
    if ((libcc2rs::cpp2rust_errno().read()) == libc::ERANGE) {
        std::process::abort();
    }
    libcc2rs::cpp2rust_errno().write(saved);
    if !((end).is_null()) {
        end.write({ ((((*after.borrow()).clone() - (begin).clone()) as i64) as usize) });
    }
    return value;
}
pub fn stol_29(string: LvalueRef<Const<Vec<i8>>>, mut end: Ptr<usize>, mut base: i32) -> i64 {
    let string = string.const_cast();
    let mut begin: Ptr<i8> = (string.decay());
    let after: Value<Ptr<i8>> = Rc::new(RefCell::new(Ptr::<i8>::null()));
    let mut saved: i32 = (libcc2rs::cpp2rust_errno().read());
    libcc2rs::cpp2rust_errno().write(0);
    let mut value: i64 = libcc2rs::c_strtol(((begin).clone()), (after.as_pointer()), (base));
    if ({ (*after.borrow()).clone() } == { (begin).clone() }) {
        std::process::abort();
    }
    if ((libcc2rs::cpp2rust_errno().read()) == libc::ERANGE) {
        std::process::abort();
    }
    libcc2rs::cpp2rust_errno().write(saved);
    if !((end).is_null()) {
        end.write({ ((((*after.borrow()).clone() - (begin).clone()) as i64) as usize) });
    }
    return value;
}
pub fn stoull_30(string: LvalueRef<Const<Vec<i8>>>, mut end: Ptr<usize>, mut base: i32) -> u64 {
    let string = string.const_cast();
    let mut begin: Ptr<i8> = (string.decay());
    let after: Value<Ptr<i8>> = Rc::new(RefCell::new(Ptr::<i8>::null()));
    let mut saved: i32 = (libcc2rs::cpp2rust_errno().read());
    libcc2rs::cpp2rust_errno().write(0);
    let mut value: u64 = libcc2rs::c_strtoul(((begin).clone()), (after.as_pointer()), (base));
    if ({ (*after.borrow()).clone() } == { (begin).clone() }) {
        std::process::abort();
    }
    if ((libcc2rs::cpp2rust_errno().read()) == libc::ERANGE) {
        std::process::abort();
    }
    libcc2rs::cpp2rust_errno().write(saved);
    if !((end).is_null()) {
        end.write({ ((((*after.borrow()).clone() - (begin).clone()) as i64) as usize) });
    }
    return value;
}
pub fn stoi_28(string: LvalueRef<Const<Vec<i8>>>, mut end: Ptr<usize>, mut base: i32) -> i32 {
    let string = string.const_cast();
    let mut begin: Ptr<i8> = (string.decay());
    let after: Value<Ptr<i8>> = Rc::new(RefCell::new(Ptr::<i8>::null()));
    let mut saved: i32 = (libcc2rs::cpp2rust_errno().read());
    libcc2rs::cpp2rust_errno().write(0);
    let mut value: i64 = libcc2rs::c_strtol(((begin).clone()), (after.as_pointer()), (base));
    if ({ (*after.borrow()).clone() } == { (begin).clone() }) {
        std::process::abort();
    }
    if ((libcc2rs::cpp2rust_errno().read()) == libc::ERANGE) || (value != ((value as i32) as i64)) {
        std::process::abort();
    }
    libcc2rs::cpp2rust_errno().write(saved);
    if !((end).is_null()) {
        end.write({ ((((*after.borrow()).clone() - (begin).clone()) as i64) as usize) });
    }
    return (value as i32);
}
libcc2rs::foreign_struct!(sigval);
libcc2rs::foreign_struct!(itimerspec);
pub fn __cpp2rust_init_globals() {}
