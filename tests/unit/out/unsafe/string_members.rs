#![allow(unsafe_op_in_unsafe_fn)]
extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::unsafe_model::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct itimerspec {
    pub it_interval: ::libc::timespec,
    pub it_value: ::libc::timespec,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub union sigval {
    pub sival_int: i32,
    pub sival_ptr: *mut ::libc::c_void,
}
pub unsafe fn construct_0() {
    let mut text: Vec<libc::c_char> = std::slice::from_raw_parts(
        (c"hello".as_ptr()),
        (0..)
            .take_while(|&i| *(c"hello".as_ptr()).add(i) != 0)
            .count()
            + 1,
    )
    .to_vec();
    let _dtor_text = DestroyGuard::new(&raw mut text);
    {
        temporary!(__tmp_1: CxxAllocator<libc::c_char> = ZeroInitialization::zero_init());
        temporary!(__tmp_0: Vec<libc::c_char> = ZeroInitialization::zero_init());
        temporary!(__tmp_2: Vec<libc::c_char> = ZeroInitialization::zero_init());
        assert!(
            (((*temporary!(
                __tmp_0,
                ({
                    temporary!(__tmp_1 = CxxAllocator::zero_init());
                    basic_string_construct_1(
                        &raw mut __tmp_0,
                        LvalueRef::bind(&text),
                        2_usize,
                        LvalueRef::bind(&mut __tmp_1),
                    )
                })
            )) == {
                std::slice::from_raw_parts(
                    (c"llo".as_ptr()),
                    (0..)
                        .take_while(|&i| *(c"llo".as_ptr()).add(i) != 0)
                        .count()
                        + 1,
                )
                .to_vec()
            }) && ((*temporary!(
                __tmp_2,
                basic_string_construct_2(
                    &raw mut __tmp_2,
                    LvalueRef::bind(&text),
                    1_usize,
                    3_usize,
                )
            )) == {
                std::slice::from_raw_parts(
                    (c"ell".as_ptr()),
                    (0..)
                        .take_while(|&i| *(c"ell".as_ptr()).add(i) != 0)
                        .count()
                        + 1,
                )
                .to_vec()
            }))
        )
    };
    {
        temporary!(__tmp_5: [ libc::c_char ; 2] = ZeroInitialization::zero_init());
        temporary!(__tmp_4: CxxInitializerList<libc::c_char> = ZeroInitialization::zero_init());
        temporary!(__tmp_6: CxxAllocator<libc::c_char> = ZeroInitialization::zero_init());
        temporary!(__tmp_3: Vec<libc::c_char> = ZeroInitialization::zero_init());
        assert!(
            ((*temporary!(
                __tmp_3,
                ({
                    temporary!(
                        __tmp_4 = CxxInitializerList::new(
                            (temporary!(__tmp_5 = [('a' as libc::c_char), ('b' as libc::c_char),])
                                as *const libc::c_char),
                            2
                        )
                    );
                    temporary!(__tmp_6 = CxxAllocator::zero_init());
                    basic_string_construct_3(
                        &raw mut __tmp_3,
                        ParameterObject::bind(&mut __tmp_4),
                        LvalueRef::bind(&mut __tmp_6),
                    )
                })
            )) == {
                std::slice::from_raw_parts(
                    (c"ab".as_ptr()),
                    (0..).take_while(|&i| *(c"ab".as_ptr()).add(i) != 0).count() + 1,
                )
                .to_vec()
            })
        )
    };
}
pub unsafe fn modify_4() {
    let mut s: Vec<libc::c_char> = std::slice::from_raw_parts(
        (c"abc".as_ptr()),
        (0..)
            .take_while(|&i| *(c"abc".as_ptr()).add(i) != 0)
            .count()
            + 1,
    )
    .to_vec();
    let _dtor_s = DestroyGuard::new(&raw mut s);
    {
        temporary!(__tmp_8: [ libc::c_char ; 2] = ZeroInitialization::zero_init());
        temporary!(__tmp_7: CxxInitializerList<libc::c_char> = ZeroInitialization::zero_init());
        ({
            temporary!(
                __tmp_7 = CxxInitializerList::new(
                    (temporary!(__tmp_8 = [('y' as libc::c_char), ('z' as libc::c_char),])
                        as *const libc::c_char),
                    2
                )
            );
            basic_string_append_5(
                LvalueRef::bind({
                    {
                        (s).splice((s).len().saturating_sub(1)..(s).len(), {
                            let mut v = ::std::slice::from_raw_parts((c"defg".as_ptr()), (2_usize))
                                .to_vec();
                            v.push(0);
                            v
                        });
                    };
                    {
                        (s).splice(
                            (s).len() - 1..(s).len() - 1,
                            ::std::vec::from_elem(('x' as libc::c_char), (2_usize) as usize),
                        );
                        &raw mut (s)
                    }
                }),
                ParameterObject::bind(&mut __tmp_7),
            )
        })
    };
    assert!(
        ((s) == {
            std::slice::from_raw_parts(
                (c"abcdexxyz".as_ptr()),
                (0..)
                    .take_while(|&i| *(c"abcdexxyz".as_ptr()).add(i) != 0)
                    .count()
                    + 1,
            )
            .to_vec()
        })
    );
    basic_string_insert_6(
        LvalueRef::bind(
            ((basic_string_insert_7(
                LvalueRef::bind(&mut s),
                1_usize,
                2_usize,
                ('-' as libc::c_char),
            ))
            .as_ptr() as *mut Vec<libc::c_char>),
        ),
        0_usize,
        c"0123".as_ptr(),
        2_usize,
    );
    assert!(
        ((s) == {
            std::slice::from_raw_parts(
                (c"01a--bcdexxyz".as_ptr()),
                (0..)
                    .take_while(|&i| *(c"01a--bcdexxyz".as_ptr()).add(i) != 0)
                    .count()
                    + 1,
            )
            .to_vec()
        })
    );
    {
        temporary!(__tmp_9: RandomAccessIterator<libc::c_char> = ZeroInitialization::zero_init());
        temporary!(__tmp_11: RandomAccessIterator<libc::c_char> = ZeroInitialization::zero_init());
        temporary!(__tmp_10: RandomAccessIterator<libc::c_char> = ZeroInitialization::zero_init());
        {
            let mut __v: RandomAccessIterator<libc::c_char> = ZeroInitialization::zero_init();
            ({
                let _self_: *mut Vec<libc::c_char> = &mut s;
                temporary!(
                    __tmp_9,
                    Constructor::construct(
                        (&raw mut __tmp_9),
                        (
                            (&mut (RandomAccessIterator::Vec((s).as_mut_ptr())))
                                .bind_lvalue_const(),
                        )
                    )
                );
                temporary!(
                    __tmp_10,
                    Constructor::construct(
                        (&raw mut __tmp_10),
                        ((temporary!(
                            __tmp_11,
                            Addition::addition(
                                (&raw mut __tmp_11),
                                (&mut (RandomAccessIterator::Vec((s).as_mut_ptr())))
                                    .bind_lvalue_const(),
                                (&(2_isize)).bind_lvalue_const()
                            )
                        ))
                        .bind_lvalue_const(),)
                    )
                );
                basic_string_erase_8(
                    &raw mut __v,
                    LvalueRef::bind(_self_),
                    ParameterObject::bind(&mut __tmp_9),
                    ParameterObject::bind(&mut __tmp_10),
                )
            });
        }
    };
    {
        (s).replace_chars((1_usize), (2_usize), &[]);
    };
    {
        temporary!(__tmp_13: RandomAccessIterator<libc::c_char> = ZeroInitialization::zero_init());
        temporary!(__tmp_12: RandomAccessIterator<libc::c_char> = ZeroInitialization::zero_init());
        assert!(
            (((s) == {
                std::slice::from_raw_parts(
                    (c"abcdexxyz".as_ptr()),
                    (0..)
                        .take_while(|&i| *(c"abcdexxyz".as_ptr()).add(i) != 0)
                        .count()
                        + 1,
                )
                .to_vec()
            }) && (((*((Indirection::indirection(
                (temporary!(
                    __tmp_12,
                    ({
                        let _self_: *mut Vec<libc::c_char> = &mut s;
                        temporary!(
                            __tmp_13,
                            Constructor::construct(
                                (&raw mut __tmp_13),
                                ((&mut (RandomAccessIterator::Vec((s).as_mut_ptr())))
                                    .bind_lvalue_const(),)
                            )
                        );
                        basic_string_erase_9(
                            &raw mut __tmp_12,
                            LvalueRef::bind(_self_),
                            ParameterObject::bind(&mut __tmp_13),
                        )
                    })
                ))
                .bind_lvalue_const()
            ))
            .as_ptr() as *mut libc::c_char)) as i32)
                == (('b' as libc::c_char) as i32)))
        )
    };
    ({
        let _self_: *mut Vec<libc::c_char> =
            ((basic_string_replace_10(LvalueRef::bind(&mut s), 0_usize, 2_usize, c"BC".as_ptr()))
                .as_ptr() as *mut Vec<libc::c_char>);
        let _pos: usize = ((s).len() - 1).wrapping_sub(1_usize);
        basic_string_replace_11(
            LvalueRef::bind(_self_),
            _pos,
            1_usize,
            3_usize,
            ('Z' as libc::c_char),
        )
    });
    assert!(
        ((s) == {
            std::slice::from_raw_parts(
                (c"BCdexxyZZZ".as_ptr()),
                (0..)
                    .take_while(|&i| *(c"BCdexxyZZZ".as_ptr()).add(i) != 0)
                    .count()
                    + 1,
            )
            .to_vec()
        })
    );
    basic_string_assign_12(LvalueRef::bind(&mut s), c"hello".as_ptr(), 4_usize);
    basic_string_resize_13(LvalueRef::bind(&mut s), 6_usize, ('!' as libc::c_char));
    assert!((( (s ) == { std::slice::from_raw_parts((c"hell!!" .as_ptr() ), (0..).take_while(|&i| *(c"hell!!" .as_ptr() ).add(i) != 0).count() + 1).to_vec() } ) && ( (( * ((basic_string_assign_14 ( LvalueRef ::bind ( & mut s ) , 3_usize , ( 'k' as libc::c_char ) , ) ).as_ptr() as *mut Vec<libc::c_char> ) ) ) == { std::slice::from_raw_parts((c"kkk" .as_ptr() ), (0..).take_while(|&i| *(c"kkk" .as_ptr() ).add(i) != 0).count() + 1).to_vec() } ) ));
    {
        temporary!(__tmp_15: [ libc::c_char ; 2] = ZeroInitialization::zero_init());
        temporary!(__tmp_14: CxxInitializerList<libc::c_char> = ZeroInitialization::zero_init());
        ({
            temporary!(
                __tmp_14 = CxxInitializerList::new(
                    (temporary!(__tmp_15 = [('a' as libc::c_char), ('b' as libc::c_char),])
                        as *const libc::c_char),
                    2
                )
            );
            basic_string_operator_PlusEqual_15(
                LvalueRef::bind(&mut s),
                ParameterObject::bind(&mut __tmp_14),
            )
        })
    };
    let mut other: Vec<libc::c_char> = std::slice::from_raw_parts(
        (c"other".as_ptr()),
        (0..)
            .take_while(|&i| *(c"other".as_ptr()).add(i) != 0)
            .count()
            + 1,
    )
    .to_vec();
    let _dtor_other = DestroyGuard::new(&raw mut other);
    basic_string_swap_16(LvalueRef::bind(&mut s), LvalueRef::bind(&mut other));
    assert!(
        (((s) == {
            std::slice::from_raw_parts(
                (c"other".as_ptr()),
                (0..)
                    .take_while(|&i| *(c"other".as_ptr()).add(i) != 0)
                    .count()
                    + 1,
            )
            .to_vec()
        }) && ((other) == {
            std::slice::from_raw_parts(
                (c"kkkab".as_ptr()),
                (0..)
                    .take_while(|&i| *(c"kkkab".as_ptr()).add(i) != 0)
                    .count()
                    + 1,
            )
            .to_vec()
        }))
    );
    let mut buffer: [libc::c_char; 4] = [(0 as libc::c_char); 4];
    {
        temporary!(__tmp_16: Vec<libc::c_char> = ZeroInitialization::zero_init());
        assert!(
            (((basic_string_copy_17(LvalueRef::bind(&s), buffer.as_mut_ptr(), 3_usize, 1_usize,))
                == (3_usize))
                && ((*temporary!(
                    __tmp_16 = {
                        let mut __tmp_17 = { (buffer.as_mut_ptr()).cast_const() };
                        std::slice::from_raw_parts(
                            (__tmp_17),
                            (0..).take_while(|&i| *(__tmp_17).add(i) != 0).count() + 1,
                        )
                        .to_vec()
                    }
                )) == {
                    std::slice::from_raw_parts(
                        (c"the".as_ptr()),
                        (0..)
                            .take_while(|&i| *(c"the".as_ptr()).add(i) != 0)
                            .count()
                            + 1,
                    )
                    .to_vec()
                }))
        )
    };
}
pub unsafe fn search_18() {
    let mut s: Vec<libc::c_char> = std::slice::from_raw_parts(
        (c"abcabc".as_ptr()),
        (0..)
            .take_while(|&i| *(c"abcabc".as_ptr()).add(i) != 0)
            .count()
            + 1,
    )
    .to_vec();
    let _dtor_s = DestroyGuard::new(&raw mut s);
    assert!(
        (((basic_string_find_19(LvalueRef::bind(&s), c"bcx".as_ptr(), 0_usize, 2_usize,))
            == (1_usize))
            && (((s).rfind_chars(
                &::std::slice::from_raw_parts((c"ab".as_ptr()), libc::strlen((c"ab".as_ptr())))
                    .to_vec(),
                (usize::MAX),
            )) == (3_usize)))
    );
    assert!(
        (((basic_string_find_first_of_20(LvalueRef::bind(&s), c"cb".as_ptr(), 0_usize,))
            == (1_usize))
            && ((basic_string_find_last_of_21(
                LvalueRef::bind(&s),
                ('a' as libc::c_char),
                usize::MAX,
            )) == (3_usize)))
    );
    assert!(
        (((basic_string_find_first_not_of_22(LvalueRef::bind(&s), c"ab".as_ptr(), 0_usize,))
            == (2_usize))
            && ((basic_string_find_last_not_of_23(
                LvalueRef::bind(&s),
                c"c".as_ptr(),
                usize::MAX,
            )) == (4_usize)))
    );
    assert!(
        (({
            let __hay = &(s)[..(s).len() - 1];
            let __needle = ::std::slice::from_raw_parts(
                (c"abcabcabc".as_ptr()),
                libc::strlen((c"abcabcabc".as_ptr())),
            );
            ((0_usize)..=__hay.len().saturating_sub(__needle.len()))
                .find(|&__i| __hay[__i..].starts_with(__needle))
                .unwrap_or(usize::MAX)
        }) == (usize::MAX))
    );
    assert!(
        ((((s).compare_chars(
            &::std::slice::from_raw_parts((c"abd".as_ptr()), libc::strlen((c"abd".as_ptr())))
                .to_vec()
        ) as i32)
            < (0))
            && ((basic_string_compare_24(LvalueRef::bind(&s), 3_usize, 3_usize, c"abc".as_ptr(),))
                == (0)))
    );
    assert!(
        ((((*((basic_string_at_25(LvalueRef::bind(&s), 2_usize,)).as_ptr() as *const libc::c_char))
            as i32)
            == (('c' as libc::c_char) as i32))
            && ((basic_string_capacity_26(LvalueRef::bind(&s),)) >= ((s).len() - 1)))
    );
}
pub unsafe fn numbers_27() {
    let mut end: usize = 0_usize;
    {
        temporary!(__tmp_18: Vec<libc::c_char> = ZeroInitialization::zero_init());
        assert!(
            ((({
                temporary!(
                    __tmp_18 = std::slice::from_raw_parts(
                        (c"12x".as_ptr()),
                        (0..)
                            .take_while(|&i| *(c"12x".as_ptr()).add(i) != 0)
                            .count()
                            + 1
                    )
                    .to_vec()
                );
                stoi_28(LvalueRef::bind(&mut __tmp_18), (&mut end as *mut usize), 10)
            }) == (12))
                && ((end) == (2_usize)))
        )
    };
    {
        temporary!(__tmp_19: Vec<libc::c_char> = ZeroInitialization::zero_init());
        temporary!(__tmp_20: Vec<libc::c_char> = ZeroInitialization::zero_init());
        assert!(
            ((({
                temporary!(
                    __tmp_19 = std::slice::from_raw_parts(
                        (c"ff".as_ptr()),
                        (0..).take_while(|&i| *(c"ff".as_ptr()).add(i) != 0).count() + 1
                    )
                    .to_vec()
                );
                stol_29(LvalueRef::bind(&mut __tmp_19), std::ptr::null_mut(), 16)
            }) == (255_i64))
                && (({
                    temporary!(
                        __tmp_20 = std::slice::from_raw_parts(
                            (c"7".as_ptr()),
                            (0..).take_while(|&i| *(c"7".as_ptr()).add(i) != 0).count() + 1
                        )
                        .to_vec()
                    );
                    stoull_30(LvalueRef::bind(&mut __tmp_20), std::ptr::null_mut(), 10)
                }) == (7_u64)))
        )
    };
    {
        temporary!(__tmp_21: Vec<libc::c_char> = ZeroInitialization::zero_init());
        assert!(
            ((({
                temporary!(
                    __tmp_21 = std::slice::from_raw_parts(
                        (c"2.5e1".as_ptr()),
                        (0..)
                            .take_while(|&i| *(c"2.5e1".as_ptr()).add(i) != 0)
                            .count()
                            + 1
                    )
                    .to_vec()
                );
                stod_31(LvalueRef::bind(&mut __tmp_21), (&mut end as *mut usize))
            }) == (25_f64))
                && ((end) == (5_usize)))
        )
    };
    {
        temporary!(__tmp_22: Vec<libc::c_char> = ZeroInitialization::zero_init());
        assert!(
            (({
                temporary!(
                    __tmp_22 = std::slice::from_raw_parts(
                        (c"-0.5".as_ptr()),
                        (0..)
                            .take_while(|&i| *(c"-0.5".as_ptr()).add(i) != 0)
                            .count()
                            + 1
                    )
                    .to_vec()
                );
                stof_32(LvalueRef::bind(&mut __tmp_22), std::ptr::null_mut())
            }) == (-0.5_f32))
        )
    };
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    construct_0();
    modify_4();
    search_18();
    numbers_27();
    return 0;
}
pub unsafe fn basic_string_construct_1(
    __return: *mut Vec<libc::c_char>,
    other: LvalueRef<Const<Vec<libc::c_char>>>,
    mut pos: usize,
    _a2: LvalueRef<Const<CxxAllocator<libc::c_char>>>,
) {
    let other = (other.as_ptr() as *const Vec<libc::c_char>);
    let _a2 = (_a2.as_ptr() as *const CxxAllocator<libc::c_char>);
    if ((pos) > ((*other).len() - 1)) {
        std::process::abort();
    }
    __return.write(
        std::slice::from_raw_parts(
            ((*other).as_ptr().offset((pos) as isize)),
            ((((*other).len() - 1) as u64).wrapping_sub((pos as u64)) as usize),
        )
        .to_vec()
        .iter()
        .copied()
        .chain(std::iter::once(0))
        .collect::<Vec<_>>(),
    );
    return;
}
pub unsafe fn basic_string_construct_2(
    __return: *mut Vec<libc::c_char>,
    other: LvalueRef<Const<Vec<libc::c_char>>>,
    mut pos: usize,
    mut n: usize,
) {
    let other = (other.as_ptr() as *const Vec<libc::c_char>);
    if ((pos) > ((*other).len() - 1)) {
        std::process::abort();
    }
    __return.write({
        temporary!(__tmp_24: u64 = ZeroInitialization::zero_init());
        std::slice::from_raw_parts(
            ((*other).as_ptr().offset((pos) as isize)),
            (({
                temporary!(__tmp_24 = (n as u64));
                (*match (
                    (&mut ((((*other).len() - 1) as u64).wrapping_sub((pos as u64))) as *const u64),
                ) {
                    (__tmp_23,) => {
                        let __a: *const _ = (&mut __tmp_24);
                        let __b: *const _ = (__tmp_23);
                        if LessThanComparable::is_less(
                            __b.bind_lvalue_const(),
                            __a.bind_lvalue_const(),
                        ) {
                            __b
                        } else {
                            __a
                        }
                    }
                })
            }) as usize),
        )
        .to_vec()
        .iter()
        .copied()
        .chain(std::iter::once(0))
        .collect::<Vec<_>>()
    });
    return;
}
pub unsafe fn basic_string_construct_3(
    __return: *mut Vec<libc::c_char>,
    list: ParameterObject<CxxInitializerList<libc::c_char>>,
    _a1: LvalueRef<Const<CxxAllocator<libc::c_char>>>,
) {
    let list = (list.as_ptr() as *mut CxxInitializerList<libc::c_char>);
    let _a1 = (_a1.as_ptr() as *const CxxAllocator<libc::c_char>);
    __return.write(
        std::slice::from_raw_parts(((*list).begin()), ((*list).size()))
            .to_vec()
            .iter()
            .copied()
            .chain(std::iter::once(0))
            .collect::<Vec<_>>(),
    );
    return;
}
pub unsafe fn basic_string_capacity_26(self_: LvalueRef<Const<Vec<libc::c_char>>>) -> usize {
    let self_ = (self_.as_ptr() as *const Vec<libc::c_char>);
    return (({
        temporary!(__tmp_26: u64 = ZeroInitialization::zero_init());
        temporary!(__tmp_27: u64 = ZeroInitialization::zero_init());
        {
            temporary!(__tmp_27 = 15_u64);
            (*match ((temporary!(__tmp_26 = (((*self_).len() - 1) as u64)) as *const u64),) {
                (__tmp_25,) => {
                    let __a: *const _ = (__tmp_25);
                    let __b: *const _ = (&mut __tmp_27);
                    if LessThanComparable::is_less(__a.bind_lvalue_const(), __b.bind_lvalue_const())
                    {
                        __b
                    } else {
                        __a
                    }
                }
            })
        }
    }) as usize);
}
pub unsafe fn basic_string_resize_13(
    self_: LvalueRef<Vec<libc::c_char>>,
    mut n: usize,
    mut c: libc::c_char,
) {
    let self_ = (self_.as_ptr() as *mut Vec<libc::c_char>);
    if ((n) > ((*self_).len() - 1)) {
        {
            (*self_).splice(
                (*self_).len() - 1..(*self_).len() - 1,
                ::std::vec::from_elem(
                    (c),
                    ((n as u64).wrapping_sub((((*self_).len() - 1) as u64)) as usize) as usize,
                ),
            );
        };
    } else {
        {
            let mut __tmp_28 = { n };
            (*self_).pop();
            (*self_).resize((__tmp_28) as usize, 0);
            (*self_).push(0)
        };
    }
}
pub unsafe fn basic_string_at_25(
    self_: LvalueRef<Const<Vec<libc::c_char>>>,
    mut pos: usize,
) -> LvalueRef<Const<libc::c_char>> {
    let self_ = (self_.as_ptr() as *const Vec<libc::c_char>);
    if ((pos) >= ((*self_).len() - 1)) {
        std::process::abort();
    }
    return LvalueRef::bind(&(&(*self_))[(pos)]);
}
pub unsafe fn basic_string_append_5(
    self_: LvalueRef<Vec<libc::c_char>>,
    list: ParameterObject<CxxInitializerList<libc::c_char>>,
) -> LvalueRef<Vec<libc::c_char>> {
    let list = (list.as_ptr() as *mut CxxInitializerList<libc::c_char>);
    let self_ = (self_.as_ptr() as *mut Vec<libc::c_char>);
    return LvalueRef::bind({
        (*self_).splice((*self_).len().saturating_sub(1)..(*self_).len(), {
            let mut v = ::std::slice::from_raw_parts(((*list).begin()), ((*list).size())).to_vec();
            v.push(0);
            v
        });
        &raw mut (*self_)
    });
}
pub unsafe fn basic_string_operator_PlusEqual_15(
    self_: LvalueRef<Vec<libc::c_char>>,
    list: ParameterObject<CxxInitializerList<libc::c_char>>,
) -> LvalueRef<Vec<libc::c_char>> {
    let list = (list.as_ptr() as *mut CxxInitializerList<libc::c_char>);
    let self_ = (self_.as_ptr() as *mut Vec<libc::c_char>);
    return LvalueRef::bind({
        (*self_).splice((*self_).len().saturating_sub(1)..(*self_).len(), {
            let mut v = ::std::slice::from_raw_parts(((*list).begin()), ((*list).size())).to_vec();
            v.push(0);
            v
        });
        &raw mut (*self_)
    });
}
pub unsafe fn basic_string_assign_12(
    self_: LvalueRef<Vec<libc::c_char>>,
    mut chars: *const libc::c_char,
    mut n: usize,
) -> LvalueRef<Vec<libc::c_char>> {
    let self_ = (self_.as_ptr() as *mut Vec<libc::c_char>);
    return LvalueRef::bind({
        temporary!(__tmp_29: Vec<libc::c_char> = ZeroInitialization::zero_init());
        {
            (*self_) = std::mem::replace(
                (&mut (*(temporary!(
                    __tmp_29 = std::slice::from_raw_parts((chars), (n))
                        .to_vec()
                        .iter()
                        .copied()
                        .chain(std::iter::once(0))
                        .collect::<Vec<_>>()
                )))),
                vec![0],
            );
            &raw mut (*self_)
        }
    });
}
pub unsafe fn basic_string_assign_14(
    self_: LvalueRef<Vec<libc::c_char>>,
    mut n: usize,
    mut c: libc::c_char,
) -> LvalueRef<Vec<libc::c_char>> {
    let self_ = (self_.as_ptr() as *mut Vec<libc::c_char>);
    {
        (*self_).clear();
        (*self_).push(0)
    };
    return LvalueRef::bind({
        (*self_).splice(
            (*self_).len() - 1..(*self_).len() - 1,
            ::std::vec::from_elem((c), (n) as usize),
        );
        &raw mut (*self_)
    });
}
pub unsafe fn basic_string_insert_6(
    self_: LvalueRef<Vec<libc::c_char>>,
    mut pos: usize,
    mut chars: *const libc::c_char,
    mut n: usize,
) -> LvalueRef<Vec<libc::c_char>> {
    let self_ = (self_.as_ptr() as *mut Vec<libc::c_char>);
    return LvalueRef::bind({
        temporary!(__tmp_30: Vec<libc::c_char> = ZeroInitialization::zero_init());
        {
            (*self_).insert_chars(
                (pos),
                (*temporary!(
                    __tmp_30 = std::slice::from_raw_parts((chars), (n))
                        .to_vec()
                        .iter()
                        .copied()
                        .chain(std::iter::once(0))
                        .collect::<Vec<_>>()
                ))
                .chars(),
            );
            &raw mut (*self_)
        }
    });
}
pub unsafe fn basic_string_insert_7(
    self_: LvalueRef<Vec<libc::c_char>>,
    mut pos: usize,
    mut n: usize,
    mut c: libc::c_char,
) -> LvalueRef<Vec<libc::c_char>> {
    let self_ = (self_.as_ptr() as *mut Vec<libc::c_char>);
    return LvalueRef::bind({
        temporary!(__tmp_31: Vec<libc::c_char> = ZeroInitialization::zero_init());
        {
            (*self_).insert_chars(
                (pos),
                (*temporary!(
                    __tmp_31 = vec![(c); (n) as usize]
                        .iter()
                        .cloned()
                        .chain(std::iter::once(0))
                        .collect::<Vec<_>>()
                ))
                .chars(),
            );
            &raw mut (*self_)
        }
    });
}
pub unsafe fn basic_string_erase_9(
    __return: *mut RandomAccessIterator<libc::c_char>,
    self_: LvalueRef<Vec<libc::c_char>>,
    position: ParameterObject<RandomAccessIterator<libc::c_char>>,
) {
    let position = (position.as_ptr() as *mut RandomAccessIterator<libc::c_char>);
    let self_ = (self_.as_ptr() as *mut Vec<libc::c_char>);
    let mut pos: usize = {
        temporary!(__tmp_33: RandomAccessIterator<libc::c_char> = ZeroInitialization::zero_init());
        ((match (
            (temporary!(__tmp_33 = RandomAccessIterator::Vec((*self_).as_ptr().cast_mut()))
                as *const RandomAccessIterator<libc::c_char>),
        ) {
            (__tmp_32,) => {
                let mut __r: isize = 0;
                Subtraction::subtraction(
                    &raw mut __r,
                    (position).bind_lvalue_const(),
                    (__tmp_32).bind_lvalue_const(),
                );
                __r
            }
        }) as usize)
    };
    {
        (*self_).replace_chars((pos), (1_usize), &[]);
    };
    Addition::addition(
        (__return),
        (&mut (RandomAccessIterator::Vec((*self_).as_mut_ptr()))).bind_lvalue_const(),
        (&(pos as isize)).bind_lvalue_const(),
    );
    return;
}
pub unsafe fn basic_string_erase_8(
    __return: *mut RandomAccessIterator<libc::c_char>,
    self_: LvalueRef<Vec<libc::c_char>>,
    first: ParameterObject<RandomAccessIterator<libc::c_char>>,
    last: ParameterObject<RandomAccessIterator<libc::c_char>>,
) {
    let first = (first.as_ptr() as *mut RandomAccessIterator<libc::c_char>);
    let last = (last.as_ptr() as *mut RandomAccessIterator<libc::c_char>);
    let self_ = (self_.as_ptr() as *mut Vec<libc::c_char>);
    let mut pos: usize = {
        temporary!(__tmp_35: RandomAccessIterator<libc::c_char> = ZeroInitialization::zero_init());
        ((match (
            (temporary!(__tmp_35 = RandomAccessIterator::Vec((*self_).as_ptr().cast_mut()))
                as *const RandomAccessIterator<libc::c_char>),
        ) {
            (__tmp_34,) => {
                let mut __r: isize = 0;
                Subtraction::subtraction(
                    &raw mut __r,
                    (first).bind_lvalue_const(),
                    (__tmp_34).bind_lvalue_const(),
                );
                __r
            }
        }) as usize)
    };
    {
        let mut __tmp_36 = {
            (({
                let mut __r: isize = 0;
                Subtraction::subtraction(
                    &raw mut __r,
                    (last).bind_lvalue_const(),
                    (first).bind_lvalue_const(),
                );
                __r
            }) as usize)
        };
        (*self_).replace_chars((pos), (__tmp_36), &[]);
    };
    Addition::addition(
        (__return),
        (&mut (RandomAccessIterator::Vec((*self_).as_mut_ptr()))).bind_lvalue_const(),
        (&(pos as isize)).bind_lvalue_const(),
    );
    return;
}
pub unsafe fn basic_string_replace_10(
    self_: LvalueRef<Vec<libc::c_char>>,
    mut pos: usize,
    mut count: usize,
    mut chars: *const libc::c_char,
) -> LvalueRef<Vec<libc::c_char>> {
    let self_ = (self_.as_ptr() as *mut Vec<libc::c_char>);
    let mut copy: Vec<libc::c_char> = std::slice::from_raw_parts(
        (chars),
        (0..).take_while(|&i| *(chars).add(i) != 0).count() + 1,
    )
    .to_vec();
    let _dtor_copy = DestroyGuard::new(&raw mut copy);
    return LvalueRef::bind({
        let mut __tmp_37 = { ((copy).as_mut_ptr()).cast_const() };
        {
            let __s = ::std::slice::from_raw_parts((__tmp_37), ((copy).len() - 1)).to_vec();
            (*self_).replace_chars((pos), (count), &__s);
            &raw mut (*self_)
        }
    });
}
pub unsafe fn basic_string_replace_11(
    self_: LvalueRef<Vec<libc::c_char>>,
    mut pos: usize,
    mut count: usize,
    mut n: usize,
    mut c: libc::c_char,
) -> LvalueRef<Vec<libc::c_char>> {
    let self_ = (self_.as_ptr() as *mut Vec<libc::c_char>);
    let mut chars: Vec<libc::c_char> = vec![(c); (n) as usize]
        .iter()
        .cloned()
        .chain(std::iter::once(0))
        .collect::<Vec<_>>();
    let _dtor_chars = DestroyGuard::new(&raw mut chars);
    return LvalueRef::bind({
        let mut __tmp_38 = { ((chars).as_mut_ptr()).cast_const() };
        {
            let __s = ::std::slice::from_raw_parts((__tmp_38), ((chars).len() - 1)).to_vec();
            (*self_).replace_chars((pos), (count), &__s);
            &raw mut (*self_)
        }
    });
}
pub unsafe fn basic_string_copy_17(
    self_: LvalueRef<Const<Vec<libc::c_char>>>,
    mut to: *mut libc::c_char,
    mut n: usize,
    mut pos: usize,
) -> usize {
    let self_ = (self_.as_ptr() as *const Vec<libc::c_char>);
    if ((pos) > ((*self_).len() - 1)) {
        std::process::abort();
    }
    {
        temporary!(__tmp_40: u64 = ZeroInitialization::zero_init());
        temporary!(__tmp_41: u64 = ZeroInitialization::zero_init());
        n = (({
            temporary!(__tmp_41 = (n as u64));
            (*match ((temporary!(
                __tmp_40 = (((*self_).len() - 1) as u64).wrapping_sub((pos as u64))
            ) as *const u64),)
            {
                (__tmp_39,) => {
                    let __a: *const _ = (&mut __tmp_41);
                    let __b: *const _ = (__tmp_39);
                    if LessThanComparable::is_less(__b.bind_lvalue_const(), __a.bind_lvalue_const())
                    {
                        __b
                    } else {
                        __a
                    }
                }
            })
        }) as usize)
    };
    {
        let mut i: usize = 0_usize;
        'loop_: while ((i) < (n)) {
            'for_body: {
                (*to.offset((i) as isize)) = (&(*self_))[((pos).wrapping_add(i))];
            }
            i.prefix_inc();
        }
    }
    return n;
}
pub unsafe fn basic_string_swap_16(
    self_: LvalueRef<Vec<libc::c_char>>,
    other: LvalueRef<Vec<libc::c_char>>,
) {
    let self_ = (self_.as_ptr() as *mut Vec<libc::c_char>);
    let other = (other.as_ptr() as *mut Vec<libc::c_char>);
    swap((self_).bind_lvalue(), (other).bind_lvalue());
}
pub unsafe fn basic_string_compare_24(
    self_: LvalueRef<Const<Vec<libc::c_char>>>,
    mut pos: usize,
    mut count: usize,
    mut chars: *const libc::c_char,
) -> i32 {
    let self_ = (self_.as_ptr() as *const Vec<libc::c_char>);
    return {
        temporary!(__tmp_42: Vec<libc::c_char> = ZeroInitialization::zero_init());
        (*temporary!(
            __tmp_42 = {
                let __range =
                    (pos)..::std::cmp::min((pos).saturating_add((count)), (*self_).len() - 1);
                let mut __tmp1 = (&(*self_))[__range].to_vec();
                __tmp1.push(0);
                __tmp1
            }
        ))
        .compare_chars(&::std::slice::from_raw_parts((chars), libc::strlen((chars))).to_vec())
            as i32
    };
}
pub unsafe fn has_char_33(
    mut chars: *const libc::c_char,
    mut n: usize,
    mut c: libc::c_char,
) -> bool {
    {
        let mut i: usize = 0_usize;
        'loop_: while ((i) < (n)) {
            'for_body: {
                if (((*chars.offset((i) as isize)) as i32) == (c as i32)) {
                    return true;
                }
            }
            i.prefix_inc();
        }
    }
    return false;
}
pub unsafe fn count_chars_34(mut chars: *const libc::c_char) -> usize {
    let mut n: usize = 0_usize;
    'loop_: while (((*chars.offset((n) as isize)) as i32) != ((0 as libc::c_char) as i32)) {
        n.prefix_inc();
    }
    return n;
}
pub unsafe fn basic_string_find_19(
    self_: LvalueRef<Const<Vec<libc::c_char>>>,
    mut chars: *const libc::c_char,
    mut pos: usize,
    mut n: usize,
) -> usize {
    let self_ = (self_.as_ptr() as *const Vec<libc::c_char>);
    return {
        temporary!(__tmp_43: Vec<libc::c_char> = ZeroInitialization::zero_init());
        (*self_).find_chars(
            (*temporary!(
                __tmp_43 = std::slice::from_raw_parts((chars), (n))
                    .to_vec()
                    .iter()
                    .copied()
                    .chain(std::iter::once(0))
                    .collect::<Vec<_>>()
            ))
            .chars(),
            (pos),
        )
    };
}
pub unsafe fn basic_string_find_first_of_35(
    self_: LvalueRef<Const<Vec<libc::c_char>>>,
    mut chars: *const libc::c_char,
    mut pos: usize,
    mut n: usize,
) -> usize {
    let self_ = (self_.as_ptr() as *const Vec<libc::c_char>);
    {
        let mut i: usize = pos;
        'loop_: while ((i) < ((*self_).len() - 1)) {
            'for_body: {
                if has_char_33(chars, n, (&(*self_))[(i)]) {
                    return i;
                }
            }
            i.prefix_inc();
        }
    }
    return usize::MAX;
}
pub unsafe fn basic_string_find_first_of_20(
    self_: LvalueRef<Const<Vec<libc::c_char>>>,
    mut chars: *const libc::c_char,
    mut pos: usize,
) -> usize {
    let self_ = (self_.as_ptr() as *const Vec<libc::c_char>);
    return ({
        let _chars: *const libc::c_char = chars;
        let _n: usize = count_chars_34(chars);
        basic_string_find_first_of_35(LvalueRef::bind(self_), _chars, pos, _n)
    });
}
pub unsafe fn basic_string_find_first_not_of_36(
    self_: LvalueRef<Const<Vec<libc::c_char>>>,
    mut chars: *const libc::c_char,
    mut pos: usize,
    mut n: usize,
) -> usize {
    let self_ = (self_.as_ptr() as *const Vec<libc::c_char>);
    {
        let mut i: usize = pos;
        'loop_: while ((i) < ((*self_).len() - 1)) {
            'for_body: {
                if !(has_char_33(chars, n, (&(*self_))[(i)])) {
                    return i;
                }
            }
            i.prefix_inc();
        }
    }
    return usize::MAX;
}
pub unsafe fn basic_string_find_first_not_of_22(
    self_: LvalueRef<Const<Vec<libc::c_char>>>,
    mut chars: *const libc::c_char,
    mut pos: usize,
) -> usize {
    let self_ = (self_.as_ptr() as *const Vec<libc::c_char>);
    return ({
        let _chars: *const libc::c_char = chars;
        let _n: usize = count_chars_34(chars);
        basic_string_find_first_not_of_36(LvalueRef::bind(self_), _chars, pos, _n)
    });
}
pub unsafe fn basic_string_find_last_of_37(
    self_: LvalueRef<Const<Vec<libc::c_char>>>,
    mut chars: *const libc::c_char,
    mut pos: usize,
    mut n: usize,
) -> usize {
    let self_ = (self_.as_ptr() as *const Vec<libc::c_char>);
    if (*self_).len() <= 1 {
        return usize::MAX;
    }
    {
        let mut i: usize = ({
            temporary!(__tmp_45: u64 = ZeroInitialization::zero_init());
            temporary!(__tmp_46: u64 = ZeroInitialization::zero_init());
            ({
                temporary!(__tmp_46 = (pos as u64));
                (*match (
                    (temporary!(__tmp_45 = (((*self_).len() - 1).wrapping_sub(1_usize) as u64))
                        as *const u64),
                ) {
                    (__tmp_44,) => {
                        let __a: *const _ = (&mut __tmp_46);
                        let __b: *const _ = (__tmp_44);
                        if LessThanComparable::is_less(
                            __b.bind_lvalue_const(),
                            __a.bind_lvalue_const(),
                        ) {
                            __b
                        } else {
                            __a
                        }
                    }
                })
            })
            .wrapping_add(1_u64)
        } as usize);
        'loop_: while ((i) > (0_usize)) {
            'for_body: {
                if has_char_33(chars, n, (&(*self_))[((i).wrapping_sub(1_usize))]) {
                    return (i).wrapping_sub(1_usize);
                }
            }
            i.prefix_dec();
        }
    }
    return usize::MAX;
}
pub unsafe fn basic_string_find_last_of_21(
    self_: LvalueRef<Const<Vec<libc::c_char>>>,
    mut c: libc::c_char,
    mut pos: usize,
) -> usize {
    let self_ = (self_.as_ptr() as *const Vec<libc::c_char>);
    return basic_string_find_last_of_37(
        LvalueRef::bind(self_),
        (&mut c as *mut libc::c_char).cast_const(),
        pos,
        1_usize,
    );
}
pub unsafe fn basic_string_find_last_not_of_38(
    self_: LvalueRef<Const<Vec<libc::c_char>>>,
    mut chars: *const libc::c_char,
    mut pos: usize,
    mut n: usize,
) -> usize {
    let self_ = (self_.as_ptr() as *const Vec<libc::c_char>);
    if (*self_).len() <= 1 {
        return usize::MAX;
    }
    {
        let mut i: usize = ({
            temporary!(__tmp_48: u64 = ZeroInitialization::zero_init());
            temporary!(__tmp_49: u64 = ZeroInitialization::zero_init());
            ({
                temporary!(__tmp_49 = (pos as u64));
                (*match (
                    (temporary!(__tmp_48 = (((*self_).len() - 1).wrapping_sub(1_usize) as u64))
                        as *const u64),
                ) {
                    (__tmp_47,) => {
                        let __a: *const _ = (&mut __tmp_49);
                        let __b: *const _ = (__tmp_47);
                        if LessThanComparable::is_less(
                            __b.bind_lvalue_const(),
                            __a.bind_lvalue_const(),
                        ) {
                            __b
                        } else {
                            __a
                        }
                    }
                })
            })
            .wrapping_add(1_u64)
        } as usize);
        'loop_: while ((i) > (0_usize)) {
            'for_body: {
                if !(has_char_33(chars, n, (&(*self_))[((i).wrapping_sub(1_usize))])) {
                    return (i).wrapping_sub(1_usize);
                }
            }
            i.prefix_dec();
        }
    }
    return usize::MAX;
}
pub unsafe fn basic_string_find_last_not_of_23(
    self_: LvalueRef<Const<Vec<libc::c_char>>>,
    mut chars: *const libc::c_char,
    mut pos: usize,
) -> usize {
    let self_ = (self_.as_ptr() as *const Vec<libc::c_char>);
    return ({
        let _chars: *const libc::c_char = chars;
        let _n: usize = count_chars_34(chars);
        basic_string_find_last_not_of_38(LvalueRef::bind(self_), _chars, pos, _n)
    });
}
pub unsafe fn stod_31(string: LvalueRef<Const<Vec<libc::c_char>>>, mut end: *mut usize) -> f64 {
    let string = (string.as_ptr() as *const Vec<libc::c_char>);
    let mut begin: *const libc::c_char = (*string).as_ptr();
    let mut after: *mut libc::c_char = std::ptr::null_mut();
    let mut saved: i32 = (*libcc2rs::cpp2rust_errno_unsafe());
    (*libcc2rs::cpp2rust_errno_unsafe()) = 0;
    let mut value: f64 = libc::strtod((begin), (&mut after as *mut *mut libc::c_char));
    if (((after).cast_const()) == (begin)) {
        std::process::abort();
    }
    if ((*libcc2rs::cpp2rust_errno_unsafe()) == (libc::ERANGE)) {
        std::process::abort();
    }
    (*libcc2rs::cpp2rust_errno_unsafe()) = saved;
    if !((end).is_null()) {
        (*end) = ((((after as usize).wrapping_sub(begin as usize).cast_signed()
            / ::std::mem::size_of::<libc::c_char>().cast_signed()) as i64)
            as usize);
    }
    return value;
}
pub unsafe fn stof_32(string: LvalueRef<Const<Vec<libc::c_char>>>, mut end: *mut usize) -> f32 {
    let string = (string.as_ptr() as *const Vec<libc::c_char>);
    let mut begin: *const libc::c_char = (*string).as_ptr();
    let mut after: *mut libc::c_char = std::ptr::null_mut();
    let mut saved: i32 = (*libcc2rs::cpp2rust_errno_unsafe());
    (*libcc2rs::cpp2rust_errno_unsafe()) = 0;
    let mut value: f32 = libc::strtof((begin), (&mut after as *mut *mut libc::c_char));
    if (((after).cast_const()) == (begin)) {
        std::process::abort();
    }
    if ((*libcc2rs::cpp2rust_errno_unsafe()) == (libc::ERANGE)) {
        std::process::abort();
    }
    (*libcc2rs::cpp2rust_errno_unsafe()) = saved;
    if !((end).is_null()) {
        (*end) = ((((after as usize).wrapping_sub(begin as usize).cast_signed()
            / ::std::mem::size_of::<libc::c_char>().cast_signed()) as i64)
            as usize);
    }
    return value;
}
pub unsafe fn stol_29(
    string: LvalueRef<Const<Vec<libc::c_char>>>,
    mut end: *mut usize,
    mut base: i32,
) -> i64 {
    let string = (string.as_ptr() as *const Vec<libc::c_char>);
    let mut begin: *const libc::c_char = (*string).as_ptr();
    let mut after: *mut libc::c_char = std::ptr::null_mut();
    let mut saved: i32 = (*libcc2rs::cpp2rust_errno_unsafe());
    (*libcc2rs::cpp2rust_errno_unsafe()) = 0;
    let mut value: i64 = libc::strtol((begin), (&mut after as *mut *mut libc::c_char), (base));
    if (((after).cast_const()) == (begin)) {
        std::process::abort();
    }
    if ((*libcc2rs::cpp2rust_errno_unsafe()) == (libc::ERANGE)) {
        std::process::abort();
    }
    (*libcc2rs::cpp2rust_errno_unsafe()) = saved;
    if !((end).is_null()) {
        (*end) = ((((after as usize).wrapping_sub(begin as usize).cast_signed()
            / ::std::mem::size_of::<libc::c_char>().cast_signed()) as i64)
            as usize);
    }
    return value;
}
pub unsafe fn stoull_30(
    string: LvalueRef<Const<Vec<libc::c_char>>>,
    mut end: *mut usize,
    mut base: i32,
) -> u64 {
    let string = (string.as_ptr() as *const Vec<libc::c_char>);
    let mut begin: *const libc::c_char = (*string).as_ptr();
    let mut after: *mut libc::c_char = std::ptr::null_mut();
    let mut saved: i32 = (*libcc2rs::cpp2rust_errno_unsafe());
    (*libcc2rs::cpp2rust_errno_unsafe()) = 0;
    let mut value: u64 = libc::strtoull((begin), (&mut after as *mut *mut libc::c_char), (base));
    if (((after).cast_const()) == (begin)) {
        std::process::abort();
    }
    if ((*libcc2rs::cpp2rust_errno_unsafe()) == (libc::ERANGE)) {
        std::process::abort();
    }
    (*libcc2rs::cpp2rust_errno_unsafe()) = saved;
    if !((end).is_null()) {
        (*end) = ((((after as usize).wrapping_sub(begin as usize).cast_signed()
            / ::std::mem::size_of::<libc::c_char>().cast_signed()) as i64)
            as usize);
    }
    return value;
}
pub unsafe fn stoi_28(
    string: LvalueRef<Const<Vec<libc::c_char>>>,
    mut end: *mut usize,
    mut base: i32,
) -> i32 {
    let string = (string.as_ptr() as *const Vec<libc::c_char>);
    let mut begin: *const libc::c_char = (*string).as_ptr();
    let mut after: *mut libc::c_char = std::ptr::null_mut();
    let mut saved: i32 = (*libcc2rs::cpp2rust_errno_unsafe());
    (*libcc2rs::cpp2rust_errno_unsafe()) = 0;
    let mut value: i64 = libc::strtol((begin), (&mut after as *mut *mut libc::c_char), (base));
    if (((after).cast_const()) == (begin)) {
        std::process::abort();
    }
    if ((*libcc2rs::cpp2rust_errno_unsafe()) == (libc::ERANGE))
        || ((value) != ((value as i32) as i64))
    {
        std::process::abort();
    }
    (*libcc2rs::cpp2rust_errno_unsafe()) = saved;
    if !((end).is_null()) {
        (*end) = ((((after as usize).wrapping_sub(begin as usize).cast_signed()
            / ::std::mem::size_of::<libc::c_char>().cast_signed()) as i64)
            as usize);
    }
    return (value as i32);
}
pub unsafe fn __cpp2rust_init_globals() {}
