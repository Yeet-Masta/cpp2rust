extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
thread_local!(
    static kWords_0: Value<usize> = Rc::new(RefCell::new(
        (if (10_u64 == 0_u64) {
            1_u64
        } else {
            (((10_u64 as u64).wrapping_add(63_u64)) as u64).wrapping_div(64_u64)
        } as usize),
    ));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Destructible, TriviallyDestructible, MoveAssignable)]
#[byte_size(16)]
pub struct std_bitset_10__reference {
    #[offset(0)]
    #[byte_size(8)]
    set_: Ptr<std_bitset_10_>,
    #[offset(8)]
    pos_: usize,
}
impl std_bitset_10__reference {
    pub fn operator_assign_1(
        this: LvalueRef<Self>,
        mut value: bool,
    ) -> LvalueRef<std_bitset_10__reference> {
        let this = this.as_pointer();
        ({
            std_bitset_10_::__assign(
                LvalueRef::bind(this.with(|__s| __s.set_.clone())),
                this.with(|__s| __s.pos_),
                value,
            )
        });
        return LvalueRef::bind((this).clone());
    }
    pub fn to_bool(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.const_cast();
        return ({
            std_bitset_10_::__get(
                LvalueRef::bind(this.with(|__s| __s.set_.clone())),
                this.with(|__s| __s.pos_),
            )
        });
    }
    pub fn flip(this: LvalueRef<Self>) -> LvalueRef<std_bitset_10__reference> {
        let this = this.as_pointer();
        ({
            std_bitset_10_::__assign(
                LvalueRef::bind(this.with(|__s| __s.set_.clone())),
                this.with(|__s| __s.pos_),
                !({
                    std_bitset_10_::__get(
                        LvalueRef::bind(this.with(|__s| __s.set_.clone())),
                        this.with(|__s| __s.pos_),
                    )
                }),
            )
        });
        return LvalueRef::bind((this).clone());
    }
    fn constructor_2(this: Ptr<Self>, mut set: Ptr<std_bitset_10_>, mut pos: usize) {
        field!(this, set_).write((set).clone());
        field!(this, pos_).write(pos);
    }
}
impl CopyAssignable for std_bitset_10__reference {
    fn copy_assign(
        this: LvalueRef<Self>,
        other: LvalueRef<Const<std_bitset_10__reference>>,
    ) -> LvalueRef<std_bitset_10__reference> {
        let this = this.as_pointer();
        let other = other.const_cast();
        ({
            std_bitset_10_::__assign(
                LvalueRef::bind(this.with(|__s| __s.set_.clone())),
                this.with(|__s| __s.pos_),
                ({ std_bitset_10__reference::to_bool(LvalueRef::bind((other).clone())) }),
            )
        });
        return LvalueRef::bind((this).clone());
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std_bitset_10_ {
    #[offset(0)]
    #[byte_size(8)]
    #[array_len(1)]
    words_: Box<[u64]>,
}
impl std_bitset_10_ {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn constructor_2(this: Ptr<Self>, mut value: u64) {
        field!(this, words_).write(Box::<[_]>::from([if (10_u64 < 64_u64) {
            (value
                & (((1_u64 << ((10_u64 as u64).wrapping_rem(64_u64))) as u64).wrapping_sub(1_u64)))
        } else {
            value
        }]));
    }
    pub fn constructor_3(
        this: Ptr<Self>,
        str: LvalueRef<Const<Vec<i8>>>,
        mut pos: usize,
        mut n: usize,
        mut zero: i8,
        mut one: i8,
    ) {
        let str = str.const_cast();
        field!(this, words_).write(Box::<[_]>::from([0_u64]));
        if ({ pos } > { ((*str.upgrade().deref()).len() - 1) }) {
            std::process::abort();
        }
        let mut rest: usize = ((*str.upgrade().deref()).len() - 1).wrapping_sub(pos);
        ({
            std_bitset_10_::__set(
                LvalueRef::bind(this.clone()),
                (str.decay()).offset((pos) as isize),
                if (n < rest) { n } else { rest },
                zero,
                one,
            )
        });
    }
    pub fn constructor_4(
        this: Ptr<Self>,
        mut str: Ptr<i8>,
        mut n: usize,
        mut zero: i8,
        mut one: i8,
    ) {
        field!(this, words_).write(Box::<[_]>::from([0_u64]));
        let mut size: usize = 0_usize;
        'loop_: while (size < n) && ((n != usize::MAX) || (((elem!(str, size).read()) as i32) != 0))
        {
            size.prefix_inc();
        }
        ({
            std_bitset_10_::__set(
                LvalueRef::bind(this.clone()),
                (str).clone(),
                size,
                zero,
                one,
            )
        });
    }
    pub fn operator_bitor_assign(
        this: LvalueRef<Self>,
        other: LvalueRef<Const<std_bitset_10_>>,
    ) -> LvalueRef<std_bitset_10_> {
        let this = this.as_pointer();
        let other = other.const_cast();
        {
            let mut i: usize = 0_usize;
            'loop_: while (i < (1 as usize)) {
                'for_body: {
                    {
                        let __rhs = (array_elem!(other, words_, i).read());
                        array_elem!(this, words_, i).with_mut(|__v| *__v = *__v | __rhs)
                    };
                }
                i.prefix_inc();
            }
        }
        return LvalueRef::bind((this).clone());
    }
    pub fn operator_bitxor_assign(
        this: LvalueRef<Self>,
        other: LvalueRef<Const<std_bitset_10_>>,
    ) -> LvalueRef<std_bitset_10_> {
        let this = this.as_pointer();
        let other = other.const_cast();
        {
            let mut i: usize = 0_usize;
            'loop_: while (i < (1 as usize)) {
                'for_body: {
                    {
                        let __rhs = (array_elem!(other, words_, i).read());
                        array_elem!(this, words_, i).with_mut(|__v| *__v = *__v ^ __rhs)
                    };
                }
                i.prefix_inc();
            }
        }
        return LvalueRef::bind((this).clone());
    }
    pub fn operator_shl_assign(this: LvalueRef<Self>, mut n: usize) -> LvalueRef<std_bitset_10_> {
        let this = this.as_pointer();
        if (n >= (10_u64 as usize)) {
            return LvalueRef::bind(
                ({ std_bitset_10_::reset_15(LvalueRef::bind(this.clone())) }).as_pointer(),
            );
        }
        let mut words: usize = (n).wrapping_div(64_usize);
        let mut bits: usize = (n).wrapping_rem(64_usize);
        {
            let mut i: usize = (1 as usize);
            'loop_: while (i.postfix_dec() > 0_usize) {
                let mut word: u64 = if (i >= words) {
                    ((array_elem!(this, words_, (i).wrapping_sub(words)).read()) << bits)
                } else {
                    0_u64
                };
                if (bits != 0_usize) && (i > words) {
                    word |= ((array_elem!(
                        this,
                        words_,
                        ((i).wrapping_sub(words)).wrapping_sub(1_usize)
                    )
                    .read())
                        >> ((64_usize).wrapping_sub(bits)));
                }
                array_elem!(this, words_, i).write(word);
            }
        }
        ({ std_bitset_10_::__trim(LvalueRef::bind(this.clone())) });
        return LvalueRef::bind((this).clone());
    }
    pub fn operator_shr_assign(this: LvalueRef<Self>, mut n: usize) -> LvalueRef<std_bitset_10_> {
        let this = this.as_pointer();
        if (n >= (10_u64 as usize)) {
            return LvalueRef::bind(
                ({ std_bitset_10_::reset_15(LvalueRef::bind(this.clone())) }).as_pointer(),
            );
        }
        let mut words: usize = (n).wrapping_div(64_usize);
        let mut bits: usize = (n).wrapping_rem(64_usize);
        {
            let mut i: usize = 0_usize;
            'loop_: while (i < (1 as usize)) {
                'for_body: {
                    let mut word: u64 = if ((i).wrapping_add(words) < (1 as usize)) {
                        ((array_elem!(this, words_, (i).wrapping_add(words)).read()) >> bits)
                    } else {
                        0_u64
                    };
                    if (bits != 0_usize)
                        && (((i).wrapping_add(words)).wrapping_add(1_usize) < (1 as usize))
                    {
                        word |= ((array_elem!(
                            this,
                            words_,
                            ((i).wrapping_add(words)).wrapping_add(1_usize)
                        )
                        .read())
                            << ((64_usize).wrapping_sub(bits)));
                    }
                    array_elem!(this, words_, i).write(word);
                }
                i.prefix_inc();
            }
        }
        return LvalueRef::bind((this).clone());
    }
    pub fn operator_shl(this: LvalueRef<Const<Self>>, mut n: usize) -> std_bitset_10_ {
        let this = this.const_cast();
        let result: Value<std_bitset_10_> =
            Rc::new(RefCell::new((*this.upgrade().deref()).clone()));
        std_bitset_10_::operator_shl_assign(LvalueRef::bind(result.as_pointer()), n);
        return (*result.borrow()).clone();
    }
    pub fn operator_shr(this: LvalueRef<Const<Self>>, mut n: usize) -> std_bitset_10_ {
        let this = this.const_cast();
        let result: Value<std_bitset_10_> =
            Rc::new(RefCell::new((*this.upgrade().deref()).clone()));
        std_bitset_10_::operator_shr_assign(LvalueRef::bind(result.as_pointer()), n);
        return (*result.borrow()).clone();
    }
    pub fn operator_bitnot(this: LvalueRef<Const<Self>>) -> std_bitset_10_ {
        let this = this.const_cast();
        let result: Value<std_bitset_10_> =
            Rc::new(RefCell::new((*this.upgrade().deref()).clone()));
        ({ std_bitset_10_::flip_17(LvalueRef::bind(result.as_pointer())) });
        return (*result.borrow()).clone();
    }
    pub fn set_13(this: LvalueRef<Self>) -> LvalueRef<std_bitset_10_> {
        let this = this.as_pointer();
        {
            let mut i: usize = 0_usize;
            'loop_: while (i < (1 as usize)) {
                'for_body: {
                    array_elem!(this, words_, i).write(!0_u64);
                }
                i.prefix_inc();
            }
        }
        ({ std_bitset_10_::__trim(LvalueRef::bind(this.clone())) });
        return LvalueRef::bind((this).clone());
    }
    pub fn reset_15(this: LvalueRef<Self>) -> LvalueRef<std_bitset_10_> {
        let this = this.as_pointer();
        {
            let mut i: usize = 0_usize;
            'loop_: while (i < (1 as usize)) {
                'for_body: {
                    array_elem!(this, words_, i).write(0_u64);
                }
                i.prefix_inc();
            }
        }
        return LvalueRef::bind((this).clone());
    }
    pub fn reset_16(this: LvalueRef<Self>, mut pos: usize) -> LvalueRef<std_bitset_10_> {
        let this = this.as_pointer();
        ({
            std_bitset_10_::__check(
                LvalueRef::bind(this.clone()),
                pos,
                Ptr::<i8>::from_string_literal(b"bitset::reset: __position (which is "),
            )
        });
        ({ std_bitset_10_::__assign(LvalueRef::bind(this.clone()), pos, false) });
        return LvalueRef::bind((this).clone());
    }
    pub fn flip_17(this: LvalueRef<Self>) -> LvalueRef<std_bitset_10_> {
        let this = this.as_pointer();
        {
            let mut i: usize = 0_usize;
            'loop_: while (i < (1 as usize)) {
                'for_body: {
                    array_elem!(this, words_, i).write(!(array_elem!(this, words_, i).read()));
                }
                i.prefix_inc();
            }
        }
        ({ std_bitset_10_::__trim(LvalueRef::bind(this.clone())) });
        return LvalueRef::bind((this).clone());
    }
    pub fn flip_18(this: LvalueRef<Self>, mut pos: usize) -> LvalueRef<std_bitset_10_> {
        let this = this.as_pointer();
        ({
            std_bitset_10_::__check(
                LvalueRef::bind(this.clone()),
                pos,
                Ptr::<i8>::from_string_literal(b"bitset::flip: __position (which is "),
            )
        });
        ({
            std_bitset_10_::__assign(
                LvalueRef::bind(this.clone()),
                pos,
                !({ std_bitset_10_::__get(LvalueRef::bind(this.clone()), pos) }),
            )
        });
        return LvalueRef::bind((this).clone());
    }
    pub fn operator_index_19(this: LvalueRef<Const<Self>>, mut pos: usize) -> bool {
        let this = this.const_cast();
        return ({ std_bitset_10_::__get(LvalueRef::bind(this.clone()), pos) });
    }
    pub fn operator_index_20(this: LvalueRef<Self>, mut pos: usize) -> std_bitset_10__reference {
        let this = this.as_pointer();
        return {
            let __v: Value<std_bitset_10__reference> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std_bitset_10__reference::constructor_2(__v.as_pointer(), (this).clone(), pos);
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        };
    }
    pub fn count(this: LvalueRef<Const<Self>>) -> usize {
        let this = this.const_cast();
        let mut count: usize = 0_usize;
        {
            let mut i: usize = 0_usize;
            'loop_: while (i < (1 as usize)) {
                'for_body: {
                    count = {
                        (count).wrapping_add(
                            (((array_elem!(this, words_, i).read()).count_ones() as i32) as usize),
                        )
                    };
                }
                i.prefix_inc();
            }
        }
        return count;
    }
    pub fn size(this: LvalueRef<Const<Self>>) -> usize {
        let this = this.const_cast();
        return (10_u64 as usize);
    }
    pub fn any(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.const_cast();
        {
            let mut i: usize = 0_usize;
            'loop_: while (i < (1 as usize)) {
                'for_body: {
                    if ((array_elem!(this, words_, i).read()) != 0_u64) {
                        return true;
                    }
                }
                i.prefix_inc();
            }
        }
        return false;
    }
    pub fn none(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.const_cast();
        return !({ std_bitset_10_::any(LvalueRef::bind(this.clone())) });
    }
    pub fn all(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.const_cast();
        return (({ std_bitset_10_::count(LvalueRef::bind(this.clone())) }) == (10_u64 as usize));
    }
    pub fn operator_eq(
        this: LvalueRef<Const<Self>>,
        other: LvalueRef<Const<std_bitset_10_>>,
    ) -> bool {
        let this = this.const_cast();
        let other = other.const_cast();
        {
            let mut i: usize = 0_usize;
            'loop_: while (i < (1 as usize)) {
                'for_body: {
                    if ({ (array_elem!(this, words_, i).read()) } != {
                        (array_elem!(other, words_, i).read())
                    }) {
                        return false;
                    }
                }
                i.prefix_inc();
            }
        }
        return true;
    }
    pub fn operator_ne(
        this: LvalueRef<Const<Self>>,
        other: LvalueRef<Const<std_bitset_10_>>,
    ) -> bool {
        let this = this.const_cast();
        let other = other.const_cast();
        return !({
            std_bitset_10_::operator_eq(
                LvalueRef::bind((this).clone()),
                LvalueRef::bind((other).clone()),
            )
        });
    }
    pub fn to_ullong(this: LvalueRef<Const<Self>>) -> u64 {
        let this = this.const_cast();
        {
            let mut i: usize = 1_usize;
            'loop_: while (i < (1 as usize)) {
                'for_body: {
                    if ((array_elem!(this, words_, i).read()) != 0_u64) {
                        std::process::abort();
                    }
                }
                i.prefix_inc();
            }
        }
        return (array_elem!(this, words_, 0).read());
    }
    pub fn to_ulong(this: LvalueRef<Const<Self>>) -> u64 {
        let this = this.const_cast();
        {
            let mut i: usize = 1_usize;
            'loop_: while (i < (1 as usize)) {
                'for_body: {
                    if ((array_elem!(this, words_, i).read()) != 0_u64) {
                        std::process::abort();
                    }
                }
                i.prefix_inc();
            }
        }
        return (array_elem!(this, words_, 0).read());
    }
    pub fn to_string(
        this: LvalueRef<Const<Self>>,
        __return: Ptr<Vec<i8>>,
        mut zero: i8,
        mut one: i8,
    ) {
        let this = this.const_cast();
        let str: Value<Vec<i8>> = Rc::new(RefCell::new(
            vec![(zero); (10_u64 as usize) as usize]
                .iter()
                .cloned()
                .chain(std::iter::once(0))
                .collect(),
        ));
        let _dtor_str = DestroyGuard::new(&str);
        {
            let mut i: usize = 0_usize;
            'loop_: while (i < (10_u64 as usize)) {
                'for_body: {
                    if ({ std_bitset_10_::__get(LvalueRef::bind(this.clone()), i) }) {
                        (*str.borrow_mut())[(((10_u64 as u64).wrapping_sub(1_u64) as u64)
                            .wrapping_sub((i as u64)))
                            as usize] = one;
                    }
                }
                i.prefix_inc();
            }
        }
        __return.write((*str.borrow_mut()).take_chars());
        return;
    }
    pub fn __get(this: LvalueRef<Const<Self>>, mut pos: usize) -> bool {
        let this = this.const_cast();
        return ((((array_elem!(this, words_, (pos).wrapping_div(64_usize)).read())
            >> ((pos).wrapping_rem(64_usize)))
            & 1_u64)
            != 0_u64);
    }
    pub fn __assign(this: LvalueRef<Self>, mut pos: usize, mut value: bool) {
        let this = this.as_pointer();
        let mut mask: u64 = (1_u64 << ((pos).wrapping_rem(64_usize)));
        if value {
            {
                array_elem!(this, words_, (pos).wrapping_div(64_usize))
                    .with_mut(|__v| *__v = *__v | mask)
            };
        } else {
            {
                array_elem!(this, words_, (pos).wrapping_div(64_usize))
                    .with_mut(|__v| *__v = *__v & !mask)
            };
        }
    }
    fn __trim(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        {
            {
                array_elem!(this, words_, (1 as usize).wrapping_sub(1_usize)).with_mut(|__v| {
                    *__v = *__v
                        & ((1_u64 << ((10_u64 as u64).wrapping_rem(64_u64))) as u64)
                            .wrapping_sub(1_u64)
                })
            };
        }
    }
    fn __check(this: LvalueRef<Const<Self>>, mut pos: usize, mut what: Ptr<i8>) {
        let this = this.const_cast();
        if (pos >= (10_u64 as usize)) {
            let message: Value<Vec<i8>> = Rc::new(RefCell::new({
                let mut __bytes = (what).to_c_bytes();
                __bytes.push(0);
                __bytes
            }));
            let _dtor_message = DestroyGuard::new(&message);
            {
                temporary!(__tmp_0: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                {
                    (*message.borrow_mut()).append_chars(
                        (*temporary!(
                            __tmp_0 = Rc::new(RefCell::new(
                                (pos as u64)
                                    .format_into(&mut std::fmt::NumBuffer::new())
                                    .bytes()
                                    .map(|__b| __b as i8)
                                    .chain([0])
                                    .collect::<Vec<_>>()
                            ))
                        )
                        .upgrade()
                        .deref())
                        .chars(),
                    );
                }
            };
            {
                let __s = (Ptr::<i8>::from_string_literal(b") >= _Nb (which is ")).to_c_bytes();
                (*message.borrow_mut()).append_chars(&__s);
            };
            {
                temporary!(__tmp_1: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                {
                    (*message.borrow_mut()).append_chars(
                        (*temporary!(
                            __tmp_1 = Rc::new(RefCell::new(
                                (10_u64)
                                    .format_into(&mut std::fmt::NumBuffer::new())
                                    .bytes()
                                    .map(|__b| __b as i8)
                                    .chain([0])
                                    .collect::<Vec<_>>()
                            ))
                        )
                        .upgrade()
                        .deref())
                        .chars(),
                    );
                }
            };
            {
                let __s = (Ptr::<i8>::from_string_literal(b")")).to_c_bytes();
                (*message.borrow_mut()).append_chars(&__s);
            };
            {
                let mut __tmp_2 = { (message.decay()) };
                std::process::abort()
            };
        }
    }
    fn __set(this: LvalueRef<Self>, mut str: Ptr<i8>, mut size: usize, mut zero: i8, mut one: i8) {
        let this = this.as_pointer();
        let mut used: usize = (if (size < (10_u64 as usize)) {
            (size as u64)
        } else {
            10_u64
        } as usize);
        {
            let mut i: usize = 0_usize;
            'loop_: while (i < size) {
                'for_body: {
                    if ({ ((elem!(str, i).read()) as i32) } == { (one as i32) }) {
                        if (i < used) {
                            ({
                                std_bitset_10_::__assign(
                                    LvalueRef::bind(this.clone()),
                                    ((used).wrapping_sub(1_usize)).wrapping_sub(i),
                                    true,
                                )
                            });
                        }
                    } else if ({ ((elem!(str, i).read()) as i32) } != { (zero as i32) }) {
                        std::process::abort();
                    }
                }
                i.prefix_inc();
            }
        }
    }
}
impl Default for std_bitset_10_ {
    fn default() -> Self {
        {
            std_bitset_10_ {
                words_: Box::<[_]>::from([0_u64]),
            }
        }
    }
}
thread_local!(
    static kWords_1: Value<usize> = Rc::new(RefCell::new(
        (if (70_u64 == 0_u64) {
            1_u64
        } else {
            (((70_u64 as u64).wrapping_add(63_u64)) as u64).wrapping_div(64_u64)
        } as usize),
    ));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Destructible, TriviallyDestructible, MoveAssignable)]
#[byte_size(16)]
pub struct std_bitset_70__reference {
    #[offset(0)]
    #[byte_size(8)]
    set_: Ptr<std_bitset_70_>,
    #[offset(8)]
    pos_: usize,
}
impl std_bitset_70__reference {
    pub fn to_bool(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.const_cast();
        return ({
            std_bitset_70_::__get(
                LvalueRef::bind(this.with(|__s| __s.set_.clone())),
                this.with(|__s| __s.pos_),
            )
        });
    }
    fn constructor_2(this: Ptr<Self>, mut set: Ptr<std_bitset_70_>, mut pos: usize) {
        field!(this, set_).write((set).clone());
        field!(this, pos_).write(pos);
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(16)]
pub struct std_bitset_70_ {
    #[offset(0)]
    #[byte_size(16)]
    #[array_len(2)]
    words_: Box<[u64]>,
}
impl std_bitset_70_ {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn constructor_2(this: Ptr<Self>, mut value: u64) {
        field!(this, words_).write(Box::<[_]>::from([
            if (70_u64 < 64_u64) {
                (value
                    & (((1_u64 << ((70_u64 as u64).wrapping_rem(64_u64))) as u64)
                        .wrapping_sub(1_u64)))
            } else {
                value
            },
            0_u64,
        ]));
    }
    pub fn operator_bitand_assign(
        this: LvalueRef<Self>,
        other: LvalueRef<Const<std_bitset_70_>>,
    ) -> LvalueRef<std_bitset_70_> {
        let this = this.as_pointer();
        let other = other.const_cast();
        {
            let mut i: usize = 0_usize;
            'loop_: while (i < (2 as usize)) {
                'for_body: {
                    {
                        let __rhs = (array_elem!(other, words_, i).read());
                        array_elem!(this, words_, i).with_mut(|__v| *__v = *__v & __rhs)
                    };
                }
                i.prefix_inc();
            }
        }
        return LvalueRef::bind((this).clone());
    }
    pub fn operator_shl_assign(this: LvalueRef<Self>, mut n: usize) -> LvalueRef<std_bitset_70_> {
        let this = this.as_pointer();
        if (n >= (70_u64 as usize)) {
            return LvalueRef::bind(
                ({ std_bitset_70_::reset_15(LvalueRef::bind(this.clone())) }).as_pointer(),
            );
        }
        let mut words: usize = (n).wrapping_div(64_usize);
        let mut bits: usize = (n).wrapping_rem(64_usize);
        {
            let mut i: usize = (2 as usize);
            'loop_: while (i.postfix_dec() > 0_usize) {
                let mut word: u64 = if (i >= words) {
                    ((array_elem!(this, words_, (i).wrapping_sub(words)).read()) << bits)
                } else {
                    0_u64
                };
                if (bits != 0_usize) && (i > words) {
                    word |= ((array_elem!(
                        this,
                        words_,
                        ((i).wrapping_sub(words)).wrapping_sub(1_usize)
                    )
                    .read())
                        >> ((64_usize).wrapping_sub(bits)));
                }
                array_elem!(this, words_, i).write(word);
            }
        }
        ({ std_bitset_70_::__trim(LvalueRef::bind(this.clone())) });
        return LvalueRef::bind((this).clone());
    }
    pub fn operator_shr_assign(this: LvalueRef<Self>, mut n: usize) -> LvalueRef<std_bitset_70_> {
        let this = this.as_pointer();
        if (n >= (70_u64 as usize)) {
            return LvalueRef::bind(
                ({ std_bitset_70_::reset_15(LvalueRef::bind(this.clone())) }).as_pointer(),
            );
        }
        let mut words: usize = (n).wrapping_div(64_usize);
        let mut bits: usize = (n).wrapping_rem(64_usize);
        {
            let mut i: usize = 0_usize;
            'loop_: while (i < (2 as usize)) {
                'for_body: {
                    let mut word: u64 = if ((i).wrapping_add(words) < (2 as usize)) {
                        ((array_elem!(this, words_, (i).wrapping_add(words)).read()) >> bits)
                    } else {
                        0_u64
                    };
                    if (bits != 0_usize)
                        && (((i).wrapping_add(words)).wrapping_add(1_usize) < (2 as usize))
                    {
                        word |= ((array_elem!(
                            this,
                            words_,
                            ((i).wrapping_add(words)).wrapping_add(1_usize)
                        )
                        .read())
                            << ((64_usize).wrapping_sub(bits)));
                    }
                    array_elem!(this, words_, i).write(word);
                }
                i.prefix_inc();
            }
        }
        return LvalueRef::bind((this).clone());
    }
    pub fn operator_shr(this: LvalueRef<Const<Self>>, mut n: usize) -> std_bitset_70_ {
        let this = this.const_cast();
        let result: Value<std_bitset_70_> =
            Rc::new(RefCell::new((*this.upgrade().deref()).clone()));
        std_bitset_70_::operator_shr_assign(LvalueRef::bind(result.as_pointer()), n);
        return (*result.borrow()).clone();
    }
    pub fn operator_bitnot(this: LvalueRef<Const<Self>>) -> std_bitset_70_ {
        let this = this.const_cast();
        let result: Value<std_bitset_70_> =
            Rc::new(RefCell::new((*this.upgrade().deref()).clone()));
        ({ std_bitset_70_::flip_17(LvalueRef::bind(result.as_pointer())) });
        return (*result.borrow()).clone();
    }
    pub fn set_14(
        this: LvalueRef<Self>,
        mut pos: usize,
        mut value: bool,
    ) -> LvalueRef<std_bitset_70_> {
        let this = this.as_pointer();
        ({
            std_bitset_70_::__check(
                LvalueRef::bind(this.clone()),
                pos,
                Ptr::<i8>::from_string_literal(b"bitset::set: __position (which is "),
            )
        });
        ({ std_bitset_70_::__assign(LvalueRef::bind(this.clone()), pos, value) });
        return LvalueRef::bind((this).clone());
    }
    pub fn reset_15(this: LvalueRef<Self>) -> LvalueRef<std_bitset_70_> {
        let this = this.as_pointer();
        {
            let mut i: usize = 0_usize;
            'loop_: while (i < (2 as usize)) {
                'for_body: {
                    array_elem!(this, words_, i).write(0_u64);
                }
                i.prefix_inc();
            }
        }
        return LvalueRef::bind((this).clone());
    }
    pub fn flip_17(this: LvalueRef<Self>) -> LvalueRef<std_bitset_70_> {
        let this = this.as_pointer();
        {
            let mut i: usize = 0_usize;
            'loop_: while (i < (2 as usize)) {
                'for_body: {
                    array_elem!(this, words_, i).write(!(array_elem!(this, words_, i).read()));
                }
                i.prefix_inc();
            }
        }
        ({ std_bitset_70_::__trim(LvalueRef::bind(this.clone())) });
        return LvalueRef::bind((this).clone());
    }
    pub fn operator_index_20(this: LvalueRef<Self>, mut pos: usize) -> std_bitset_70__reference {
        let this = this.as_pointer();
        return {
            let __v: Value<std_bitset_70__reference> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std_bitset_70__reference::constructor_2(__v.as_pointer(), (this).clone(), pos);
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        };
    }
    pub fn test(this: LvalueRef<Const<Self>>, mut pos: usize) -> bool {
        let this = this.const_cast();
        ({
            std_bitset_70_::__check(
                LvalueRef::bind(this.clone()),
                pos,
                Ptr::<i8>::from_string_literal(b"bitset::test: __position (which is "),
            )
        });
        return ({ std_bitset_70_::__get(LvalueRef::bind(this.clone()), pos) });
    }
    pub fn count(this: LvalueRef<Const<Self>>) -> usize {
        let this = this.const_cast();
        let mut count: usize = 0_usize;
        {
            let mut i: usize = 0_usize;
            'loop_: while (i < (2 as usize)) {
                'for_body: {
                    count = {
                        (count).wrapping_add(
                            (((array_elem!(this, words_, i).read()).count_ones() as i32) as usize),
                        )
                    };
                }
                i.prefix_inc();
            }
        }
        return count;
    }
    pub fn operator_eq(
        this: LvalueRef<Const<Self>>,
        other: LvalueRef<Const<std_bitset_70_>>,
    ) -> bool {
        let this = this.const_cast();
        let other = other.const_cast();
        {
            let mut i: usize = 0_usize;
            'loop_: while (i < (2 as usize)) {
                'for_body: {
                    if ({ (array_elem!(this, words_, i).read()) } != {
                        (array_elem!(other, words_, i).read())
                    }) {
                        return false;
                    }
                }
                i.prefix_inc();
            }
        }
        return true;
    }
    pub fn to_string(
        this: LvalueRef<Const<Self>>,
        __return: Ptr<Vec<i8>>,
        mut zero: i8,
        mut one: i8,
    ) {
        let this = this.const_cast();
        let str: Value<Vec<i8>> = Rc::new(RefCell::new(
            vec![(zero); (70_u64 as usize) as usize]
                .iter()
                .cloned()
                .chain(std::iter::once(0))
                .collect(),
        ));
        let _dtor_str = DestroyGuard::new(&str);
        {
            let mut i: usize = 0_usize;
            'loop_: while (i < (70_u64 as usize)) {
                'for_body: {
                    if ({ std_bitset_70_::__get(LvalueRef::bind(this.clone()), i) }) {
                        (*str.borrow_mut())[(((70_u64 as u64).wrapping_sub(1_u64) as u64)
                            .wrapping_sub((i as u64)))
                            as usize] = one;
                    }
                }
                i.prefix_inc();
            }
        }
        __return.write((*str.borrow_mut()).take_chars());
        return;
    }
    pub fn __get(this: LvalueRef<Const<Self>>, mut pos: usize) -> bool {
        let this = this.const_cast();
        return ((((array_elem!(this, words_, (pos).wrapping_div(64_usize)).read())
            >> ((pos).wrapping_rem(64_usize)))
            & 1_u64)
            != 0_u64);
    }
    pub fn __assign(this: LvalueRef<Self>, mut pos: usize, mut value: bool) {
        let this = this.as_pointer();
        let mut mask: u64 = (1_u64 << ((pos).wrapping_rem(64_usize)));
        if value {
            {
                array_elem!(this, words_, (pos).wrapping_div(64_usize))
                    .with_mut(|__v| *__v = *__v | mask)
            };
        } else {
            {
                array_elem!(this, words_, (pos).wrapping_div(64_usize))
                    .with_mut(|__v| *__v = *__v & !mask)
            };
        }
    }
    fn __trim(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        {
            {
                array_elem!(this, words_, (2 as usize).wrapping_sub(1_usize)).with_mut(|__v| {
                    *__v = *__v
                        & ((1_u64 << ((70_u64 as u64).wrapping_rem(64_u64))) as u64)
                            .wrapping_sub(1_u64)
                })
            };
        }
    }
    fn __check(this: LvalueRef<Const<Self>>, mut pos: usize, mut what: Ptr<i8>) {
        let this = this.const_cast();
        if (pos >= (70_u64 as usize)) {
            let message: Value<Vec<i8>> = Rc::new(RefCell::new({
                let mut __bytes = (what).to_c_bytes();
                __bytes.push(0);
                __bytes
            }));
            let _dtor_message = DestroyGuard::new(&message);
            {
                temporary!(__tmp_3: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                {
                    (*message.borrow_mut()).append_chars(
                        (*temporary!(
                            __tmp_3 = Rc::new(RefCell::new(
                                (pos as u64)
                                    .format_into(&mut std::fmt::NumBuffer::new())
                                    .bytes()
                                    .map(|__b| __b as i8)
                                    .chain([0])
                                    .collect::<Vec<_>>()
                            ))
                        )
                        .upgrade()
                        .deref())
                        .chars(),
                    );
                }
            };
            {
                let __s = (Ptr::<i8>::from_string_literal(b") >= _Nb (which is ")).to_c_bytes();
                (*message.borrow_mut()).append_chars(&__s);
            };
            {
                temporary!(__tmp_4: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                {
                    (*message.borrow_mut()).append_chars(
                        (*temporary!(
                            __tmp_4 = Rc::new(RefCell::new(
                                (70_u64)
                                    .format_into(&mut std::fmt::NumBuffer::new())
                                    .bytes()
                                    .map(|__b| __b as i8)
                                    .chain([0])
                                    .collect::<Vec<_>>()
                            ))
                        )
                        .upgrade()
                        .deref())
                        .chars(),
                    );
                }
            };
            {
                let __s = (Ptr::<i8>::from_string_literal(b")")).to_c_bytes();
                (*message.borrow_mut()).append_chars(&__s);
            };
            {
                let mut __tmp_5 = { (message.decay()) };
                std::process::abort()
            };
        }
    }
}
impl Default for std_bitset_70_ {
    fn default() -> Self {
        {
            std_bitset_70_ {
                words_: Box::<[_]>::from([0_u64; 2]),
            }
        }
    }
}
thread_local!(
    static kWords_2: Value<usize> = Rc::new(RefCell::new(
        (if (8_u64 == 0_u64) {
            1_u64
        } else {
            (((8_u64 as u64).wrapping_add(63_u64)) as u64).wrapping_div(64_u64)
        } as usize),
    ));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Destructible, TriviallyDestructible, MoveAssignable)]
#[byte_size(16)]
pub struct std_bitset_8__reference {
    #[offset(0)]
    #[byte_size(8)]
    set_: Ptr<std_bitset_8_>,
    #[offset(8)]
    pos_: usize,
}
impl std_bitset_8__reference {}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std_bitset_8_ {
    #[offset(0)]
    #[byte_size(8)]
    #[array_len(1)]
    words_: Box<[u64]>,
}
impl std_bitset_8_ {
    pub fn constructor_2(this: Ptr<Self>, mut value: u64) {
        field!(this, words_).write(Box::<[_]>::from([if (8_u64 < 64_u64) {
            (value
                & (((1_u64 << ((8_u64 as u64).wrapping_rem(64_u64))) as u64).wrapping_sub(1_u64)))
        } else {
            value
        }]));
    }
    pub fn operator_index_19(this: LvalueRef<Const<Self>>, mut pos: usize) -> bool {
        let this = this.const_cast();
        return ({ std_bitset_8_::__get(LvalueRef::bind(this.clone()), pos) });
    }
    pub fn to_ulong(this: LvalueRef<Const<Self>>) -> u64 {
        let this = this.const_cast();
        {
            let mut i: usize = 1_usize;
            'loop_: while (i < (1 as usize)) {
                'for_body: {
                    if ((array_elem!(this, words_, i).read()) != 0_u64) {
                        std::process::abort();
                    }
                }
                i.prefix_inc();
            }
        }
        return (array_elem!(this, words_, 0).read());
    }
    pub fn __get(this: LvalueRef<Const<Self>>, mut pos: usize) -> bool {
        let this = this.const_cast();
        return ((((array_elem!(this, words_, (pos).wrapping_div(64_usize)).read())
            >> ((pos).wrapping_rem(64_usize)))
            & 1_u64)
            != 0_u64);
    }
}
pub fn operator_bitor_3(
    a: LvalueRef<Const<std_bitset_10_>>,
    b: LvalueRef<Const<std_bitset_10_>>,
) -> std_bitset_10_ {
    let a = a.const_cast();
    let b = b.const_cast();
    let result: Value<std_bitset_10_> = Rc::new(RefCell::new(a.read()));
    std_bitset_10_::operator_bitor_assign(
        LvalueRef::bind(result.as_pointer()),
        LvalueRef::bind((b).clone()),
    );
    return (*result.borrow()).clone();
}
pub fn operator_bitxor_4(
    a: LvalueRef<Const<std_bitset_10_>>,
    b: LvalueRef<Const<std_bitset_10_>>,
) -> std_bitset_10_ {
    let a = a.const_cast();
    let b = b.const_cast();
    let result: Value<std_bitset_10_> = Rc::new(RefCell::new(a.read()));
    std_bitset_10_::operator_bitxor_assign(
        LvalueRef::bind(result.as_pointer()),
        LvalueRef::bind((b).clone()),
    );
    return (*result.borrow()).clone();
}
pub fn operator_shl_5(
    os: LvalueRef<Stream>,
    set: LvalueRef<Const<std_bitset_10_>>,
) -> LvalueRef<Stream> {
    let os = os.as_pointer();
    let set = set.const_cast();
    return LvalueRef::bind({
        temporary!(__tmp_6: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            os.with_mut(|__v: &mut Stream| {
                __v.put_str(&string_bytes(
                    (&(*temporary!(
                        __tmp_6,
                        ({
                            std_bitset_10_::to_string(
                                LvalueRef::bind((set).clone()),
                                __tmp_6.as_pointer(),
                                ('0' as i8),
                                ('1' as i8),
                            )
                        })
                    )
                    .upgrade()
                    .deref())),
                ))
            });
            (os).clone()
        }
    });
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    let a: Value<std_bitset_10_> = Rc::new(RefCell::new(<std_bitset_10_>::default()));
    object!(b, std_bitset_10_::constructor_2(5_u64));
    object!(
        c,
        std_bitset_10_::constructor_4(
            Ptr::<i8>::from_string_literal(b"1100101"),
            usize::MAX,
            ('0' as i8),
            ('1' as i8)
        )
    );
    object!(d, (std_bitset_10_), |d| {
        temporary!(__tmp_7: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        std_bitset_10_::constructor_3(
            d.clone(),
            LvalueRef::bind(temporary!(
                __tmp_7 = Rc::new(RefCell::new({
                    let mut __bytes = (Ptr::<i8>::from_string_literal(b"0011")).to_c_bytes();
                    __bytes.push(0);
                    __bytes
                }))
            )),
            0_usize,
            usize::MAX,
            ('0' as i8),
            ('1' as i8),
        )
    });
    let big: Value<std_bitset_70_> = Rc::new(RefCell::new(<std_bitset_70_>::default()));
    ({
        std_bitset_70_::set_14(
            LvalueRef::bind(
                ({ std_bitset_70_::set_14(LvalueRef::bind(big.as_pointer()), 69_usize, true) })
                    .as_pointer(),
            ),
            3_usize,
            true,
        )
    });
    ({ std_bitset_10_::set_13(LvalueRef::bind(a.as_pointer())) });
    ({ std_bitset_10_::reset_16(LvalueRef::bind(a.as_pointer()), 2_usize) });
    ({ std_bitset_10_::flip_18(LvalueRef::bind(a.as_pointer()), 0_usize) });
    {
        temporary!(__tmp_8: Value<std_bitset_10__reference > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        std_bitset_10__reference::operator_assign_1(
            LvalueRef::bind(temporary!(
                __tmp_8 = Rc::new(RefCell::new(
                    ({
                        std_bitset_10_::operator_index_20(LvalueRef::bind(a.as_pointer()), 5_usize)
                    })
                ))
            )),
            false,
        )
    };
    {
        temporary!(__tmp_9: Value<std_bitset_10__reference > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_10: Value<std_bitset_10__reference > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            temporary!(
                __tmp_9 = Rc::new(RefCell::new(
                    ({
                        std_bitset_10_::operator_index_20(LvalueRef::bind(a.as_pointer()), 2_usize)
                    })
                ))
            );
            assign!(
                *temporary!(
                    __tmp_10 = Rc::new(RefCell::new(
                        ({
                            std_bitset_10_::operator_index_20(
                                LvalueRef::bind(a.as_pointer()),
                                4_usize,
                            )
                        })
                    ))
                ) = __tmp_9
            )
        })
    };
    {
        temporary!(__tmp_11: Value<std_bitset_10__reference > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            std_bitset_10__reference::flip(LvalueRef::bind(temporary!(
                __tmp_11 = Rc::new(RefCell::new(
                    ({
                        std_bitset_10_::operator_index_20(LvalueRef::bind(a.as_pointer()), 1_usize)
                    })
                ))
            )))
        })
    };
    {
        temporary!(__tmp_12: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_13: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_15: Value<std_bitset_10_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_14: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        printf!(
            b"%s %s %s\n",
            (temporary!(
                __tmp_12,
                ({
                    std_bitset_10_::to_string(
                        LvalueRef::bind(a.as_pointer()),
                        __tmp_12.as_pointer(),
                        ('0' as i8),
                        ('1' as i8),
                    )
                })
            )
            .decay()),
            (temporary!(
                __tmp_13,
                ({
                    std_bitset_10_::to_string(
                        LvalueRef::bind(b.as_pointer()),
                        __tmp_13.as_pointer(),
                        ('0' as i8),
                        ('1' as i8),
                    )
                })
            )
            .decay()),
            (temporary!(
                __tmp_14,
                ({
                    std_bitset_10_::to_string(
                        LvalueRef::bind(temporary!(
                            __tmp_15 = Rc::new(RefCell::new(
                                ({
                                    operator_bitor_3(
                                        LvalueRef::bind(b.as_pointer()),
                                        LvalueRef::bind(c.as_pointer()),
                                    )
                                })
                            ))
                        )),
                        __tmp_14.as_pointer(),
                        ('0' as i8),
                        ('1' as i8),
                    )
                })
            )
            .decay())
        )
    };
    printf!(
        b"%zu %zu %d %d %d\n",
        ({ std_bitset_10_::count(LvalueRef::bind(a.as_pointer()),) }),
        ({ std_bitset_10_::size(LvalueRef::bind(a.as_pointer()),) }),
        (({ std_bitset_10_::any(LvalueRef::bind(a.as_pointer()),) }) as i32),
        (({ std_bitset_10_::none(LvalueRef::bind(a.as_pointer()),) }) as i32),
        (({ std_bitset_10_::all(LvalueRef::bind(a.as_pointer()),) }) as i32)
    );
    {
        temporary!(__tmp_16: Value<std_bitset_10_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        printf!(
            b"%lu %llu\n",
            ({ std_bitset_10_::to_ulong(LvalueRef::bind(c.as_pointer()),) }),
            ({
                std_bitset_10_::to_ullong(LvalueRef::bind(temporary!(
                    __tmp_16 = Rc::new(RefCell::new(
                        ({
                            operator_bitxor_4(
                                LvalueRef::bind(c.as_pointer()),
                                LvalueRef::bind(b.as_pointer()),
                            )
                        })
                    ))
                )))
            })
        )
    };
    {
        temporary!(__tmp_18: Value<std_bitset_10_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_17: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_20: Value<std_bitset_10_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_19: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_22: Value<std_bitset_10_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_21: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        printf!(
            b"%s %s %s\n",
            (temporary!(
                __tmp_17,
                ({
                    std_bitset_10_::to_string(
                        LvalueRef::bind(temporary!(
                            __tmp_18 = Rc::new(RefCell::new(
                                ({
                                    std_bitset_10_::operator_shl(
                                        LvalueRef::bind(c.as_pointer()),
                                        2_usize,
                                    )
                                })
                            ))
                        )),
                        __tmp_17.as_pointer(),
                        ('0' as i8),
                        ('1' as i8),
                    )
                })
            )
            .decay()),
            (temporary!(
                __tmp_19,
                ({
                    std_bitset_10_::to_string(
                        LvalueRef::bind(temporary!(
                            __tmp_20 = Rc::new(RefCell::new(
                                ({
                                    std_bitset_10_::operator_shr(
                                        LvalueRef::bind(c.as_pointer()),
                                        2_usize,
                                    )
                                })
                            ))
                        )),
                        __tmp_19.as_pointer(),
                        ('0' as i8),
                        ('1' as i8),
                    )
                })
            )
            .decay()),
            (temporary!(
                __tmp_21,
                ({
                    std_bitset_10_::to_string(
                        LvalueRef::bind(temporary!(
                            __tmp_22 = Rc::new(RefCell::new(
                                ({
                                    std_bitset_10_::operator_bitnot(LvalueRef::bind(c.as_pointer()))
                                })
                            ))
                        )),
                        __tmp_21.as_pointer(),
                        ('0' as i8),
                        ('1' as i8),
                    )
                })
            )
            .decay())
        )
    };
    {
        temporary!(__tmp_24: Value<std_bitset_70_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_23: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_25: Value<std_bitset_70__reference > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        printf!(
            b"%s %zu %d %d\n",
            (temporary!(
                __tmp_23,
                ({
                    std_bitset_70_::to_string(
                        LvalueRef::bind(temporary!(
                            __tmp_24 = Rc::new(RefCell::new(
                                ({
                                    std_bitset_70_::operator_shr(
                                        LvalueRef::bind(big.as_pointer()),
                                        65_usize,
                                    )
                                })
                            ))
                        )),
                        __tmp_23.as_pointer(),
                        ('0' as i8),
                        ('1' as i8),
                    )
                })
            )
            .decay()),
            ({ std_bitset_70_::count(LvalueRef::bind(big.as_pointer()),) }),
            (({
                std_bitset_70__reference::to_bool(LvalueRef::bind(temporary!(
                    __tmp_25 = Rc::new(RefCell::new(
                        ({
                            std_bitset_70_::operator_index_20(
                                LvalueRef::bind(big.as_pointer()),
                                69_usize,
                            )
                        })
                    ))
                )))
            }) as i32),
            (({ std_bitset_70_::test(LvalueRef::bind(big.as_pointer()), 4_usize,) }) as i32)
        )
    };
    std_bitset_70_::operator_shl_assign(LvalueRef::bind(big.as_pointer()), 1_usize);
    {
        temporary!(__tmp_27: Value<std_bitset_70_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_26: Value<std_bitset_70_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            temporary!(
                __tmp_26 = Rc::new(RefCell::new(
                    ({
                        std_bitset_70_::operator_bitnot(LvalueRef::bind(temporary!(
                            __tmp_27,
                            std_bitset_70_::constructor_2(__tmp_27.as_pointer(), 16_u64)
                        )))
                    })
                ))
            );
            std_bitset_70_::operator_bitand_assign(
                LvalueRef::bind(big.as_pointer()),
                LvalueRef::bind(__tmp_26.as_pointer()),
            )
        })
    };
    {
        temporary!(__tmp_28: Value<std_bitset_70_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        printf!(
            b"%zu %d\n",
            ({ std_bitset_70_::count(LvalueRef::bind(big.as_pointer()),) }),
            (({
                temporary!(__tmp_28 = Rc::new(RefCell::new(<std_bitset_70_>::default())));
                std_bitset_70_::operator_eq(
                    LvalueRef::bind(big.as_pointer()),
                    LvalueRef::bind(__tmp_28.as_pointer()),
                )
            }) as i32)
        )
    };
    match (({
        operator_shl_5(
            LvalueRef::bind(
                match (({
                    operator_shl_5(
                        LvalueRef::bind(libcc2rs::cout()),
                        LvalueRef::bind(b.as_pointer()),
                    )
                })
                .as_pointer(),)
                {
                    (__tmp_30,) => {
                        __tmp_30.with_mut(|__v: &mut Stream| __v.put((' ' as i8)));
                        (__tmp_30).clone()
                    }
                },
            ),
            LvalueRef::bind(d.as_pointer()),
        )
    })
    .as_pointer(),)
    {
        (__tmp_29,) => {
            __tmp_29.with_mut(|__v: &mut Stream| __v.put(('\n' as i8)));
        }
    };
    let k: Value<std_bitset_10_> = Rc::new(RefCell::new((*c.borrow()).clone()));
    printf!(
        b"%d %d\n",
        (({ std_bitset_10_::operator_index_19(LvalueRef::bind(k.as_pointer()), 0_usize,) }) as i32),
        (({
            std_bitset_10_::operator_ne(
                LvalueRef::bind(k.as_pointer()),
                LvalueRef::bind(c.as_pointer()),
            )
        }) as i32)
    );
    object!(ce, std_bitset_8_::constructor_2(3_u64));
    const _: () = assert!(true, "ce[0]");;
    printf!(
        b"%lu\n",
        ({ std_bitset_8_::to_ulong(LvalueRef::bind(ce.as_pointer()),) })
    );
    0
}
impl CopyAssignable for std_bitset_70__reference {
    fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        unreachable!("std_bitset_70__reference::copy_assign is never defined")
    }
}
impl CopyAssignable for std_bitset_8__reference {
    fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        unreachable!("std_bitset_8__reference::copy_assign is never defined")
    }
}
pub fn __cpp2rust_init_globals() {
    let _ = kWords_0.with(|_| ());
    let _ = kWords_1.with(|_| ());
    let _ = kWords_2.with(|_| ());
}
