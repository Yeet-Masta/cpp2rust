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
static mut kWords_0: libcc2rs::LazyStatic<usize> = libcc2rs::LazyStatic::new(|| unsafe {
    (if ((10_u64) == (0_u64)) {
        1_u64
    } else {
        (((10_u64 as u64).wrapping_add(63_u64)) as u64).wrapping_div(64_u64)
    } as usize)
});
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Destructible, TriviallyDestructible, MoveAssignable)]
pub struct std_bitset_10__reference {
    set_: *mut std_bitset_10_,
    pos_: usize,
}
impl std_bitset_10__reference {
    pub unsafe fn operator_assign_1(
        this: LvalueRef<Self>,
        mut value: bool,
    ) -> LvalueRef<std_bitset_10__reference> {
        let this = (this.as_ptr() as *mut std_bitset_10__reference);
        ({
            let _pos: usize = (*this).pos_;
            std_bitset_10_::__assign(LvalueRef::bind(&raw mut (*(*this).set_)), _pos, value)
        });
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn to_bool(this: LvalueRef<Const<Self>>) -> bool {
        let this = (this.as_ptr() as *const std_bitset_10__reference);
        return ({
            let _pos: usize = (*this).pos_;
            std_bitset_10_::__get(
                LvalueRef::bind(&raw const (*((*this).set_).cast_const())),
                _pos,
            )
        });
    }
    pub unsafe fn flip(this: LvalueRef<Self>) -> LvalueRef<std_bitset_10__reference> {
        let this = (this.as_ptr() as *mut std_bitset_10__reference);
        ({
            let _pos: usize = (*this).pos_;
            let _value: bool = !({
                let _pos: usize = (*this).pos_;
                std_bitset_10_::__get(
                    LvalueRef::bind(&raw const (*((*this).set_).cast_const())),
                    _pos,
                )
            });
            std_bitset_10_::__assign(LvalueRef::bind(&raw mut (*(*this).set_)), _pos, _value)
        });
        return LvalueRef::bind(&mut (*this));
    }
    unsafe fn constructor_2(this: *mut Self, mut set: *mut std_bitset_10_, mut pos: usize) {
        (&raw mut (*this).set_).write(set);
        (&raw mut (*this).pos_).write(pos);
    }
}
impl CopyAssignable for std_bitset_10__reference {
    unsafe fn copy_assign(
        this: LvalueRef<Self>,
        other: LvalueRef<Const<std_bitset_10__reference>>,
    ) -> LvalueRef<std_bitset_10__reference> {
        let this = (this.as_ptr() as *mut std_bitset_10__reference);
        let other = (other.as_ptr() as *const std_bitset_10__reference);
        ({
            let _pos: usize = (*this).pos_;
            std_bitset_10_::__assign(
                LvalueRef::bind(&raw mut (*(*this).set_)),
                _pos,
                std_bitset_10__reference::to_bool(LvalueRef::bind(&raw const (*other))),
            )
        });
        return LvalueRef::bind(&mut (*this));
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_bitset_10_ {
    words_: [u64; 1],
}
impl std_bitset_10_ {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn constructor_2(this: *mut Self, mut value: u64) {
        (&raw mut (*this).words_).write([if ((10_u64) < (64_u64)) {
            ((value)
                & ((((1_u64) << ((10_u64 as u64).wrapping_rem(64_u64))) as u64)
                    .wrapping_sub(1_u64)))
        } else {
            value
        }]);
    }
    pub unsafe fn constructor_3(
        this: *mut Self,
        str: LvalueRef<Const<Vec<libc::c_char>>>,
        mut pos: usize,
        mut n: usize,
        mut zero: libc::c_char,
        mut one: libc::c_char,
    ) {
        let str = (str.as_ptr() as *const Vec<libc::c_char>);
        (&raw mut (*this).words_).write([0_u64]);
        if ((pos) > ((*str).len() - 1)) {
            std::process::abort();
        }
        let mut rest: usize = ((*str).len() - 1).wrapping_sub(pos);
        std_bitset_10_::__set(
            LvalueRef::bind(this),
            (*str).as_ptr().offset((pos) as isize),
            if ((n) < (rest)) { n } else { rest },
            zero,
            one,
        );
    }
    pub unsafe fn constructor_4(
        this: *mut Self,
        mut str: *const libc::c_char,
        mut n: usize,
        mut zero: libc::c_char,
        mut one: libc::c_char,
    ) {
        (&raw mut (*this).words_).write([0_u64]);
        let mut size: usize = 0_usize;
        'loop_: while ((size) < (n))
            && (((n) != (usize::MAX)) || (((*str.offset((size) as isize)) as i32) != (0)))
        {
            size.prefix_inc();
        }
        std_bitset_10_::__set(LvalueRef::bind(this), str, size, zero, one);
    }
    pub unsafe fn operator_bitor_assign(
        this: LvalueRef<Self>,
        other: LvalueRef<Const<std_bitset_10_>>,
    ) -> LvalueRef<std_bitset_10_> {
        let this = (this.as_ptr() as *mut std_bitset_10_);
        let other = (other.as_ptr() as *const std_bitset_10_);
        {
            let mut i: usize = 0_usize;
            'loop_: while ((i) < (1 as usize)) {
                'for_body: {
                    (*this).words_[(i)] |= (*other).words_[(i)];
                }
                i.prefix_inc();
            }
        }
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn operator_bitxor_assign(
        this: LvalueRef<Self>,
        other: LvalueRef<Const<std_bitset_10_>>,
    ) -> LvalueRef<std_bitset_10_> {
        let this = (this.as_ptr() as *mut std_bitset_10_);
        let other = (other.as_ptr() as *const std_bitset_10_);
        {
            let mut i: usize = 0_usize;
            'loop_: while ((i) < (1 as usize)) {
                'for_body: {
                    (*this).words_[(i)] ^= (*other).words_[(i)];
                }
                i.prefix_inc();
            }
        }
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn operator_shl_assign(
        this: LvalueRef<Self>,
        mut n: usize,
    ) -> LvalueRef<std_bitset_10_> {
        let this = (this.as_ptr() as *mut std_bitset_10_);
        if ((n) >= (10_u64 as usize)) {
            return LvalueRef::bind(
                ((std_bitset_10_::reset_15(LvalueRef::bind(this))).as_ptr() as *mut std_bitset_10_),
            );
        }
        let mut words: usize = (n).wrapping_div(64_usize);
        let mut bits: usize = (n).wrapping_rem(64_usize);
        {
            let mut i: usize = (1 as usize);
            'loop_: while ((i.postfix_dec()) > (0_usize)) {
                let mut word: u64 = if ((i) >= (words)) {
                    (((*this).words_[((i).wrapping_sub(words))]) << (bits))
                } else {
                    0_u64
                };
                if ((bits) != (0_usize)) && ((i) > (words)) {
                    word |= (((*this).words_[(((i).wrapping_sub(words)).wrapping_sub(1_usize))])
                        >> ((64_usize).wrapping_sub(bits)));
                }
                (*this).words_[(i)] = word;
            }
        }
        std_bitset_10_::__trim(LvalueRef::bind(this));
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn operator_shr_assign(
        this: LvalueRef<Self>,
        mut n: usize,
    ) -> LvalueRef<std_bitset_10_> {
        let this = (this.as_ptr() as *mut std_bitset_10_);
        if ((n) >= (10_u64 as usize)) {
            return LvalueRef::bind(
                ((std_bitset_10_::reset_15(LvalueRef::bind(this))).as_ptr() as *mut std_bitset_10_),
            );
        }
        let mut words: usize = (n).wrapping_div(64_usize);
        let mut bits: usize = (n).wrapping_rem(64_usize);
        {
            let mut i: usize = 0_usize;
            'loop_: while ((i) < (1 as usize)) {
                'for_body: {
                    let mut word: u64 = if (((i).wrapping_add(words)) < (1 as usize)) {
                        (((*this).words_[((i).wrapping_add(words))]) >> (bits))
                    } else {
                        0_u64
                    };
                    if ((bits) != (0_usize))
                        && ((((i).wrapping_add(words)).wrapping_add(1_usize)) < (1 as usize))
                    {
                        word |= (((*this).words_
                            [(((i).wrapping_add(words)).wrapping_add(1_usize))])
                            << ((64_usize).wrapping_sub(bits)));
                    }
                    (*this).words_[(i)] = word;
                }
                i.prefix_inc();
            }
        }
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn operator_shl(this: LvalueRef<Const<Self>>, mut n: usize) -> std_bitset_10_ {
        let this = (this.as_ptr() as *const std_bitset_10_);
        let mut result: std_bitset_10_ = (*this);
        std_bitset_10_::operator_shl_assign(LvalueRef::bind(&raw mut result), n);
        return result;
    }
    pub unsafe fn operator_shr(this: LvalueRef<Const<Self>>, mut n: usize) -> std_bitset_10_ {
        let this = (this.as_ptr() as *const std_bitset_10_);
        let mut result: std_bitset_10_ = (*this);
        std_bitset_10_::operator_shr_assign(LvalueRef::bind(&raw mut result), n);
        return result;
    }
    pub unsafe fn operator_bitnot(this: LvalueRef<Const<Self>>) -> std_bitset_10_ {
        let this = (this.as_ptr() as *const std_bitset_10_);
        let mut result: std_bitset_10_ = (*this);
        std_bitset_10_::flip_17(LvalueRef::bind(&raw mut result));
        return result;
    }
    pub unsafe fn set_13(this: LvalueRef<Self>) -> LvalueRef<std_bitset_10_> {
        let this = (this.as_ptr() as *mut std_bitset_10_);
        {
            let mut i: usize = 0_usize;
            'loop_: while ((i) < (1 as usize)) {
                'for_body: {
                    (*this).words_[(i)] = !0_u64;
                }
                i.prefix_inc();
            }
        }
        std_bitset_10_::__trim(LvalueRef::bind(this));
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn reset_15(this: LvalueRef<Self>) -> LvalueRef<std_bitset_10_> {
        let this = (this.as_ptr() as *mut std_bitset_10_);
        {
            let mut i: usize = 0_usize;
            'loop_: while ((i) < (1 as usize)) {
                'for_body: {
                    (*this).words_[(i)] = 0_u64;
                }
                i.prefix_inc();
            }
        }
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn reset_16(this: LvalueRef<Self>, mut pos: usize) -> LvalueRef<std_bitset_10_> {
        let this = (this.as_ptr() as *mut std_bitset_10_);
        std_bitset_10_::__check(
            LvalueRef::bind((this).cast_const()),
            pos,
            c"bitset::reset: __position (which is ".as_ptr(),
        );
        std_bitset_10_::__assign(LvalueRef::bind(this), pos, false);
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn flip_17(this: LvalueRef<Self>) -> LvalueRef<std_bitset_10_> {
        let this = (this.as_ptr() as *mut std_bitset_10_);
        {
            let mut i: usize = 0_usize;
            'loop_: while ((i) < (1 as usize)) {
                'for_body: {
                    (*this).words_[(i)] = !(*this).words_[(i)];
                }
                i.prefix_inc();
            }
        }
        std_bitset_10_::__trim(LvalueRef::bind(this));
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn flip_18(this: LvalueRef<Self>, mut pos: usize) -> LvalueRef<std_bitset_10_> {
        let this = (this.as_ptr() as *mut std_bitset_10_);
        std_bitset_10_::__check(
            LvalueRef::bind((this).cast_const()),
            pos,
            c"bitset::flip: __position (which is ".as_ptr(),
        );
        ({
            let _pos: usize = pos;
            let _value: bool = !(std_bitset_10_::__get(LvalueRef::bind((this).cast_const()), pos));
            std_bitset_10_::__assign(LvalueRef::bind(this), _pos, _value)
        });
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn operator_index_19(this: LvalueRef<Const<Self>>, mut pos: usize) -> bool {
        let this = (this.as_ptr() as *const std_bitset_10_);
        return std_bitset_10_::__get(LvalueRef::bind(this), pos);
    }
    pub unsafe fn operator_index_20(
        this: LvalueRef<Self>,
        mut pos: usize,
    ) -> std_bitset_10__reference {
        let this = (this.as_ptr() as *mut std_bitset_10_);
        return {
            let mut __v: std_bitset_10__reference = ZeroInitialization::zero_init();
            std_bitset_10__reference::constructor_2(&raw mut __v, this, pos);
            __v
        };
    }
    pub unsafe fn count(this: LvalueRef<Const<Self>>) -> usize {
        let this = (this.as_ptr() as *const std_bitset_10_);
        let mut count: usize = 0_usize;
        {
            let mut i: usize = 0_usize;
            'loop_: while ((i) < (1 as usize)) {
                'for_body: {
                    count = (count)
                        .wrapping_add(((((*this).words_[(i)]).count_ones() as i32) as usize));
                }
                i.prefix_inc();
            }
        }
        return count;
    }
    pub unsafe fn size(this: LvalueRef<Const<Self>>) -> usize {
        let this = (this.as_ptr() as *const std_bitset_10_);
        return (10_u64 as usize);
    }
    pub unsafe fn any(this: LvalueRef<Const<Self>>) -> bool {
        let this = (this.as_ptr() as *const std_bitset_10_);
        {
            let mut i: usize = 0_usize;
            'loop_: while ((i) < (1 as usize)) {
                'for_body: {
                    if (((*this).words_[(i)]) != (0_u64)) {
                        return true;
                    }
                }
                i.prefix_inc();
            }
        }
        return false;
    }
    pub unsafe fn none(this: LvalueRef<Const<Self>>) -> bool {
        let this = (this.as_ptr() as *const std_bitset_10_);
        return !(std_bitset_10_::any(LvalueRef::bind(this)));
    }
    pub unsafe fn all(this: LvalueRef<Const<Self>>) -> bool {
        let this = (this.as_ptr() as *const std_bitset_10_);
        return ((std_bitset_10_::count(LvalueRef::bind(this))) == (10_u64 as usize));
    }
    pub unsafe fn operator_eq(
        this: LvalueRef<Const<Self>>,
        other: LvalueRef<Const<std_bitset_10_>>,
    ) -> bool {
        let this = (this.as_ptr() as *const std_bitset_10_);
        let other = (other.as_ptr() as *const std_bitset_10_);
        {
            let mut i: usize = 0_usize;
            'loop_: while ((i) < (1 as usize)) {
                'for_body: {
                    if (((*this).words_[(i)]) != ((*other).words_[(i)])) {
                        return false;
                    }
                }
                i.prefix_inc();
            }
        }
        return true;
    }
    pub unsafe fn operator_ne(
        this: LvalueRef<Const<Self>>,
        other: LvalueRef<Const<std_bitset_10_>>,
    ) -> bool {
        let this = (this.as_ptr() as *const std_bitset_10_);
        let other = (other.as_ptr() as *const std_bitset_10_);
        return !(std_bitset_10_::operator_eq(
            LvalueRef::bind(&raw const (*this)),
            LvalueRef::bind(other),
        ));
    }
    pub unsafe fn to_ullong(this: LvalueRef<Const<Self>>) -> u64 {
        let this = (this.as_ptr() as *const std_bitset_10_);
        {
            let mut i: usize = 1_usize;
            'loop_: while ((i) < (1 as usize)) {
                'for_body: {
                    if (((*this).words_[(i)]) != (0_u64)) {
                        std::process::abort();
                    }
                }
                i.prefix_inc();
            }
        }
        return (*this).words_[(0) as usize];
    }
    pub unsafe fn to_ulong(this: LvalueRef<Const<Self>>) -> u64 {
        let this = (this.as_ptr() as *const std_bitset_10_);
        {
            let mut i: usize = 1_usize;
            'loop_: while ((i) < (1 as usize)) {
                'for_body: {
                    if (((*this).words_[(i)]) != (0_u64)) {
                        std::process::abort();
                    }
                }
                i.prefix_inc();
            }
        }
        return (*this).words_[(0) as usize];
    }
    pub unsafe fn to_string(
        this: LvalueRef<Const<Self>>,
        __return: *mut Vec<libc::c_char>,
        mut zero: libc::c_char,
        mut one: libc::c_char,
    ) {
        let this = (this.as_ptr() as *const std_bitset_10_);
        let mut str: Vec<libc::c_char> = vec![(zero); (10_u64 as usize) as usize]
            .iter()
            .cloned()
            .chain(std::iter::once(0))
            .collect::<Vec<_>>();
        let _dtor_str = DestroyGuard::new(&raw mut str);
        {
            let mut i: usize = 0_usize;
            'loop_: while ((i) < (10_u64 as usize)) {
                'for_body: {
                    if std_bitset_10_::__get(LvalueRef::bind(this), i) {
                        str[(((10_u64 as u64).wrapping_sub(1_u64) as u64).wrapping_sub((i as u64)))
                            as usize] = one;
                    }
                }
                i.prefix_inc();
            }
        }
        __return.write(std::mem::replace((&mut str), vec![0]));
        return;
    }
    pub unsafe fn __get(this: LvalueRef<Const<Self>>, mut pos: usize) -> bool {
        let this = (this.as_ptr() as *const std_bitset_10_);
        return (((((*this).words_[((pos).wrapping_div(64_usize))])
            >> ((pos).wrapping_rem(64_usize)))
            & (1_u64))
            != (0_u64));
    }
    pub unsafe fn __assign(this: LvalueRef<Self>, mut pos: usize, mut value: bool) {
        let this = (this.as_ptr() as *mut std_bitset_10_);
        let mut mask: u64 = ((1_u64) << ((pos).wrapping_rem(64_usize)));
        if value {
            (*this).words_[((pos).wrapping_div(64_usize))] |= mask;
        } else {
            (*this).words_[((pos).wrapping_div(64_usize))] &= !mask;
        }
    }
    unsafe fn __trim(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut std_bitset_10_);
        {
            (*this).words_[((1 as usize).wrapping_sub(1_usize))] &=
                (((1_u64) << ((10_u64 as u64).wrapping_rem(64_u64))) as u64).wrapping_sub(1_u64);
        }
    }
    unsafe fn __check(this: LvalueRef<Const<Self>>, mut pos: usize, mut what: *const libc::c_char) {
        let this = (this.as_ptr() as *const std_bitset_10_);
        if ((pos) >= (10_u64 as usize)) {
            let mut message: Vec<libc::c_char> = std::slice::from_raw_parts(
                (what),
                (0..).take_while(|&i| *(what).add(i) != 0).count() + 1,
            )
            .to_vec();
            let _dtor_message = DestroyGuard::new(&raw mut message);
            {
                temporary!(__tmp_0: Vec<libc::c_char> = ZeroInitialization::zero_init());
                {
                    (message).append_chars(
                        (*temporary!(
                            __tmp_0 = (pos as u64)
                                .format_into(&mut std::fmt::NumBuffer::new())
                                .bytes()
                                .map(|__b| __b as libc::c_char)
                                .chain([0])
                                .collect::<Vec<_>>()
                        ))
                        .chars(),
                    );
                }
            };
            {
                let __s = ::std::slice::from_raw_parts(
                    (c") >= _Nb (which is ".as_ptr()),
                    libc::strlen((c") >= _Nb (which is ".as_ptr())),
                )
                .to_vec();
                (message).append_chars(&__s);
            };
            {
                temporary!(__tmp_1: Vec<libc::c_char> = ZeroInitialization::zero_init());
                {
                    (message).append_chars(
                        (*temporary!(
                            __tmp_1 = (10_u64)
                                .format_into(&mut std::fmt::NumBuffer::new())
                                .bytes()
                                .map(|__b| __b as libc::c_char)
                                .chain([0])
                                .collect::<Vec<_>>()
                        ))
                        .chars(),
                    );
                }
            };
            {
                let __s =
                    ::std::slice::from_raw_parts((c")".as_ptr()), libc::strlen((c")".as_ptr())))
                        .to_vec();
                (message).append_chars(&__s);
            };
            {
                let mut __tmp_2 = { (message).as_ptr() };
                std::process::abort()
            };
        }
    }
    unsafe fn __set(
        this: LvalueRef<Self>,
        mut str: *const libc::c_char,
        mut size: usize,
        mut zero: libc::c_char,
        mut one: libc::c_char,
    ) {
        let this = (this.as_ptr() as *mut std_bitset_10_);
        let mut used: usize = (if ((size) < (10_u64 as usize)) {
            (size as u64)
        } else {
            10_u64
        } as usize);
        {
            let mut i: usize = 0_usize;
            'loop_: while ((i) < (size)) {
                'for_body: {
                    if (((*str.offset((i) as isize)) as i32) == (one as i32)) {
                        if ((i) < (used)) {
                            std_bitset_10_::__assign(
                                LvalueRef::bind(this),
                                ((used).wrapping_sub(1_usize)).wrapping_sub(i),
                                true,
                            );
                        }
                    } else if (((*str.offset((i) as isize)) as i32) != (zero as i32)) {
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
        unsafe { std_bitset_10_ { words_: [0_u64] } }
    }
}
static mut kWords_1: libcc2rs::LazyStatic<usize> = libcc2rs::LazyStatic::new(|| unsafe {
    (if ((70_u64) == (0_u64)) {
        1_u64
    } else {
        (((70_u64 as u64).wrapping_add(63_u64)) as u64).wrapping_div(64_u64)
    } as usize)
});
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Destructible, TriviallyDestructible, MoveAssignable)]
pub struct std_bitset_70__reference {
    set_: *mut std_bitset_70_,
    pos_: usize,
}
impl std_bitset_70__reference {
    pub unsafe fn to_bool(this: LvalueRef<Const<Self>>) -> bool {
        let this = (this.as_ptr() as *const std_bitset_70__reference);
        return ({
            let _pos: usize = (*this).pos_;
            std_bitset_70_::__get(
                LvalueRef::bind(&raw const (*((*this).set_).cast_const())),
                _pos,
            )
        });
    }
    unsafe fn constructor_2(this: *mut Self, mut set: *mut std_bitset_70_, mut pos: usize) {
        (&raw mut (*this).set_).write(set);
        (&raw mut (*this).pos_).write(pos);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_bitset_70_ {
    words_: [u64; 2],
}
impl std_bitset_70_ {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn constructor_2(this: *mut Self, mut value: u64) {
        (&raw mut (*this).words_).write([
            if ((70_u64) < (64_u64)) {
                ((value)
                    & ((((1_u64) << ((70_u64 as u64).wrapping_rem(64_u64))) as u64)
                        .wrapping_sub(1_u64)))
            } else {
                value
            },
            0_u64,
        ]);
    }
    pub unsafe fn operator_bitand_assign(
        this: LvalueRef<Self>,
        other: LvalueRef<Const<std_bitset_70_>>,
    ) -> LvalueRef<std_bitset_70_> {
        let this = (this.as_ptr() as *mut std_bitset_70_);
        let other = (other.as_ptr() as *const std_bitset_70_);
        {
            let mut i: usize = 0_usize;
            'loop_: while ((i) < (2 as usize)) {
                'for_body: {
                    (*this).words_[(i)] &= (*other).words_[(i)];
                }
                i.prefix_inc();
            }
        }
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn operator_shl_assign(
        this: LvalueRef<Self>,
        mut n: usize,
    ) -> LvalueRef<std_bitset_70_> {
        let this = (this.as_ptr() as *mut std_bitset_70_);
        if ((n) >= (70_u64 as usize)) {
            return LvalueRef::bind(
                ((std_bitset_70_::reset_15(LvalueRef::bind(this))).as_ptr() as *mut std_bitset_70_),
            );
        }
        let mut words: usize = (n).wrapping_div(64_usize);
        let mut bits: usize = (n).wrapping_rem(64_usize);
        {
            let mut i: usize = (2 as usize);
            'loop_: while ((i.postfix_dec()) > (0_usize)) {
                let mut word: u64 = if ((i) >= (words)) {
                    (((*this).words_[((i).wrapping_sub(words))]) << (bits))
                } else {
                    0_u64
                };
                if ((bits) != (0_usize)) && ((i) > (words)) {
                    word |= (((*this).words_[(((i).wrapping_sub(words)).wrapping_sub(1_usize))])
                        >> ((64_usize).wrapping_sub(bits)));
                }
                (*this).words_[(i)] = word;
            }
        }
        std_bitset_70_::__trim(LvalueRef::bind(this));
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn operator_shr_assign(
        this: LvalueRef<Self>,
        mut n: usize,
    ) -> LvalueRef<std_bitset_70_> {
        let this = (this.as_ptr() as *mut std_bitset_70_);
        if ((n) >= (70_u64 as usize)) {
            return LvalueRef::bind(
                ((std_bitset_70_::reset_15(LvalueRef::bind(this))).as_ptr() as *mut std_bitset_70_),
            );
        }
        let mut words: usize = (n).wrapping_div(64_usize);
        let mut bits: usize = (n).wrapping_rem(64_usize);
        {
            let mut i: usize = 0_usize;
            'loop_: while ((i) < (2 as usize)) {
                'for_body: {
                    let mut word: u64 = if (((i).wrapping_add(words)) < (2 as usize)) {
                        (((*this).words_[((i).wrapping_add(words))]) >> (bits))
                    } else {
                        0_u64
                    };
                    if ((bits) != (0_usize))
                        && ((((i).wrapping_add(words)).wrapping_add(1_usize)) < (2 as usize))
                    {
                        word |= (((*this).words_
                            [(((i).wrapping_add(words)).wrapping_add(1_usize))])
                            << ((64_usize).wrapping_sub(bits)));
                    }
                    (*this).words_[(i)] = word;
                }
                i.prefix_inc();
            }
        }
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn operator_shr(this: LvalueRef<Const<Self>>, mut n: usize) -> std_bitset_70_ {
        let this = (this.as_ptr() as *const std_bitset_70_);
        let mut result: std_bitset_70_ = (*this);
        std_bitset_70_::operator_shr_assign(LvalueRef::bind(&raw mut result), n);
        return result;
    }
    pub unsafe fn operator_bitnot(this: LvalueRef<Const<Self>>) -> std_bitset_70_ {
        let this = (this.as_ptr() as *const std_bitset_70_);
        let mut result: std_bitset_70_ = (*this);
        std_bitset_70_::flip_17(LvalueRef::bind(&raw mut result));
        return result;
    }
    pub unsafe fn set_14(
        this: LvalueRef<Self>,
        mut pos: usize,
        mut value: bool,
    ) -> LvalueRef<std_bitset_70_> {
        let this = (this.as_ptr() as *mut std_bitset_70_);
        std_bitset_70_::__check(
            LvalueRef::bind((this).cast_const()),
            pos,
            c"bitset::set: __position (which is ".as_ptr(),
        );
        std_bitset_70_::__assign(LvalueRef::bind(this), pos, value);
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn reset_15(this: LvalueRef<Self>) -> LvalueRef<std_bitset_70_> {
        let this = (this.as_ptr() as *mut std_bitset_70_);
        {
            let mut i: usize = 0_usize;
            'loop_: while ((i) < (2 as usize)) {
                'for_body: {
                    (*this).words_[(i)] = 0_u64;
                }
                i.prefix_inc();
            }
        }
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn flip_17(this: LvalueRef<Self>) -> LvalueRef<std_bitset_70_> {
        let this = (this.as_ptr() as *mut std_bitset_70_);
        {
            let mut i: usize = 0_usize;
            'loop_: while ((i) < (2 as usize)) {
                'for_body: {
                    (*this).words_[(i)] = !(*this).words_[(i)];
                }
                i.prefix_inc();
            }
        }
        std_bitset_70_::__trim(LvalueRef::bind(this));
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn operator_index_20(
        this: LvalueRef<Self>,
        mut pos: usize,
    ) -> std_bitset_70__reference {
        let this = (this.as_ptr() as *mut std_bitset_70_);
        return {
            let mut __v: std_bitset_70__reference = ZeroInitialization::zero_init();
            std_bitset_70__reference::constructor_2(&raw mut __v, this, pos);
            __v
        };
    }
    pub unsafe fn test(this: LvalueRef<Const<Self>>, mut pos: usize) -> bool {
        let this = (this.as_ptr() as *const std_bitset_70_);
        std_bitset_70_::__check(
            LvalueRef::bind(this),
            pos,
            c"bitset::test: __position (which is ".as_ptr(),
        );
        return std_bitset_70_::__get(LvalueRef::bind(this), pos);
    }
    pub unsafe fn count(this: LvalueRef<Const<Self>>) -> usize {
        let this = (this.as_ptr() as *const std_bitset_70_);
        let mut count: usize = 0_usize;
        {
            let mut i: usize = 0_usize;
            'loop_: while ((i) < (2 as usize)) {
                'for_body: {
                    count = (count)
                        .wrapping_add(((((*this).words_[(i)]).count_ones() as i32) as usize));
                }
                i.prefix_inc();
            }
        }
        return count;
    }
    pub unsafe fn operator_eq(
        this: LvalueRef<Const<Self>>,
        other: LvalueRef<Const<std_bitset_70_>>,
    ) -> bool {
        let this = (this.as_ptr() as *const std_bitset_70_);
        let other = (other.as_ptr() as *const std_bitset_70_);
        {
            let mut i: usize = 0_usize;
            'loop_: while ((i) < (2 as usize)) {
                'for_body: {
                    if (((*this).words_[(i)]) != ((*other).words_[(i)])) {
                        return false;
                    }
                }
                i.prefix_inc();
            }
        }
        return true;
    }
    pub unsafe fn to_string(
        this: LvalueRef<Const<Self>>,
        __return: *mut Vec<libc::c_char>,
        mut zero: libc::c_char,
        mut one: libc::c_char,
    ) {
        let this = (this.as_ptr() as *const std_bitset_70_);
        let mut str: Vec<libc::c_char> = vec![(zero); (70_u64 as usize) as usize]
            .iter()
            .cloned()
            .chain(std::iter::once(0))
            .collect::<Vec<_>>();
        let _dtor_str = DestroyGuard::new(&raw mut str);
        {
            let mut i: usize = 0_usize;
            'loop_: while ((i) < (70_u64 as usize)) {
                'for_body: {
                    if std_bitset_70_::__get(LvalueRef::bind(this), i) {
                        str[(((70_u64 as u64).wrapping_sub(1_u64) as u64).wrapping_sub((i as u64)))
                            as usize] = one;
                    }
                }
                i.prefix_inc();
            }
        }
        __return.write(std::mem::replace((&mut str), vec![0]));
        return;
    }
    pub unsafe fn __get(this: LvalueRef<Const<Self>>, mut pos: usize) -> bool {
        let this = (this.as_ptr() as *const std_bitset_70_);
        return (((((*this).words_[((pos).wrapping_div(64_usize))])
            >> ((pos).wrapping_rem(64_usize)))
            & (1_u64))
            != (0_u64));
    }
    pub unsafe fn __assign(this: LvalueRef<Self>, mut pos: usize, mut value: bool) {
        let this = (this.as_ptr() as *mut std_bitset_70_);
        let mut mask: u64 = ((1_u64) << ((pos).wrapping_rem(64_usize)));
        if value {
            (*this).words_[((pos).wrapping_div(64_usize))] |= mask;
        } else {
            (*this).words_[((pos).wrapping_div(64_usize))] &= !mask;
        }
    }
    unsafe fn __trim(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut std_bitset_70_);
        {
            (*this).words_[((2 as usize).wrapping_sub(1_usize))] &=
                (((1_u64) << ((70_u64 as u64).wrapping_rem(64_u64))) as u64).wrapping_sub(1_u64);
        }
    }
    unsafe fn __check(this: LvalueRef<Const<Self>>, mut pos: usize, mut what: *const libc::c_char) {
        let this = (this.as_ptr() as *const std_bitset_70_);
        if ((pos) >= (70_u64 as usize)) {
            let mut message: Vec<libc::c_char> = std::slice::from_raw_parts(
                (what),
                (0..).take_while(|&i| *(what).add(i) != 0).count() + 1,
            )
            .to_vec();
            let _dtor_message = DestroyGuard::new(&raw mut message);
            {
                temporary!(__tmp_3: Vec<libc::c_char> = ZeroInitialization::zero_init());
                {
                    (message).append_chars(
                        (*temporary!(
                            __tmp_3 = (pos as u64)
                                .format_into(&mut std::fmt::NumBuffer::new())
                                .bytes()
                                .map(|__b| __b as libc::c_char)
                                .chain([0])
                                .collect::<Vec<_>>()
                        ))
                        .chars(),
                    );
                }
            };
            {
                let __s = ::std::slice::from_raw_parts(
                    (c") >= _Nb (which is ".as_ptr()),
                    libc::strlen((c") >= _Nb (which is ".as_ptr())),
                )
                .to_vec();
                (message).append_chars(&__s);
            };
            {
                temporary!(__tmp_4: Vec<libc::c_char> = ZeroInitialization::zero_init());
                {
                    (message).append_chars(
                        (*temporary!(
                            __tmp_4 = (70_u64)
                                .format_into(&mut std::fmt::NumBuffer::new())
                                .bytes()
                                .map(|__b| __b as libc::c_char)
                                .chain([0])
                                .collect::<Vec<_>>()
                        ))
                        .chars(),
                    );
                }
            };
            {
                let __s =
                    ::std::slice::from_raw_parts((c")".as_ptr()), libc::strlen((c")".as_ptr())))
                        .to_vec();
                (message).append_chars(&__s);
            };
            {
                let mut __tmp_5 = { (message).as_ptr() };
                std::process::abort()
            };
        }
    }
}
impl Default for std_bitset_70_ {
    fn default() -> Self {
        unsafe { std_bitset_70_ { words_: [0_u64; 2] } }
    }
}
static mut kWords_2: libcc2rs::LazyStatic<usize> = libcc2rs::LazyStatic::new(|| unsafe {
    (if ((8_u64) == (0_u64)) {
        1_u64
    } else {
        (((8_u64 as u64).wrapping_add(63_u64)) as u64).wrapping_div(64_u64)
    } as usize)
});
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Destructible, TriviallyDestructible, MoveAssignable)]
pub struct std_bitset_8__reference {
    set_: *mut std_bitset_8_,
    pos_: usize,
}
impl std_bitset_8__reference {}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_bitset_8_ {
    words_: [u64; 1],
}
impl std_bitset_8_ {
    pub unsafe fn constructor_2(this: *mut Self, mut value: u64) {
        (&raw mut (*this).words_).write([if ((8_u64) < (64_u64)) {
            ((value)
                & ((((1_u64) << ((8_u64 as u64).wrapping_rem(64_u64))) as u64).wrapping_sub(1_u64)))
        } else {
            value
        }]);
    }
    pub unsafe fn operator_index_19(this: LvalueRef<Const<Self>>, mut pos: usize) -> bool {
        let this = (this.as_ptr() as *const std_bitset_8_);
        return std_bitset_8_::__get(LvalueRef::bind(this), pos);
    }
    pub unsafe fn to_ulong(this: LvalueRef<Const<Self>>) -> u64 {
        let this = (this.as_ptr() as *const std_bitset_8_);
        {
            let mut i: usize = 1_usize;
            'loop_: while ((i) < (1 as usize)) {
                'for_body: {
                    if (((*this).words_[(i)]) != (0_u64)) {
                        std::process::abort();
                    }
                }
                i.prefix_inc();
            }
        }
        return (*this).words_[(0) as usize];
    }
    pub unsafe fn __get(this: LvalueRef<Const<Self>>, mut pos: usize) -> bool {
        let this = (this.as_ptr() as *const std_bitset_8_);
        return (((((*this).words_[((pos).wrapping_div(64_usize))])
            >> ((pos).wrapping_rem(64_usize)))
            & (1_u64))
            != (0_u64));
    }
}
pub unsafe fn operator_bitor_3(
    a: LvalueRef<Const<std_bitset_10_>>,
    b: LvalueRef<Const<std_bitset_10_>>,
) -> std_bitset_10_ {
    let a = (a.as_ptr() as *const std_bitset_10_);
    let b = (b.as_ptr() as *const std_bitset_10_);
    let mut result: std_bitset_10_ = (*a);
    std_bitset_10_::operator_bitor_assign(LvalueRef::bind(&raw mut result), LvalueRef::bind(b));
    return result;
}
pub unsafe fn operator_bitxor_4(
    a: LvalueRef<Const<std_bitset_10_>>,
    b: LvalueRef<Const<std_bitset_10_>>,
) -> std_bitset_10_ {
    let a = (a.as_ptr() as *const std_bitset_10_);
    let b = (b.as_ptr() as *const std_bitset_10_);
    let mut result: std_bitset_10_ = (*a);
    std_bitset_10_::operator_bitxor_assign(LvalueRef::bind(&raw mut result), LvalueRef::bind(b));
    return result;
}
pub unsafe fn operator_shl_5(
    os: LvalueRef<Stream>,
    set: LvalueRef<Const<std_bitset_10_>>,
) -> LvalueRef<Stream> {
    let os = (os.as_ptr() as *mut Stream);
    let set = (set.as_ptr() as *const std_bitset_10_);
    return LvalueRef::bind({
        temporary!(__tmp_6: Vec<libc::c_char> = ZeroInitialization::zero_init());
        &mut (*{
            (*os).put_str(&string_bytes(
                (&(*temporary!(
                    __tmp_6,
                    std_bitset_10_::to_string(
                        LvalueRef::bind(&raw const (*set)),
                        &raw mut __tmp_6,
                        ('0' as libc::c_char),
                        ('1' as libc::c_char),
                    )
                ))),
            ));
            &mut (*os)
        })
    });
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    let mut a: std_bitset_10_ = <std_bitset_10_>::default();
    object!(b, std_bitset_10_::constructor_2(5_u64));
    object!(
        c,
        std_bitset_10_::constructor_4(
            c"1100101".as_ptr(),
            usize::MAX,
            ('0' as libc::c_char),
            ('1' as libc::c_char)
        )
    );
    object!(d, (std_bitset_10_), |d| {
        temporary!(__tmp_7: Vec<libc::c_char> = ZeroInitialization::zero_init());
        std_bitset_10_::constructor_3(
            d,
            LvalueRef::bind(temporary!(
                __tmp_7 = std::slice::from_raw_parts(
                    (c"0011".as_ptr()),
                    (0..)
                        .take_while(|&i| *(c"0011".as_ptr()).add(i) != 0)
                        .count()
                        + 1
                )
                .to_vec()
            )),
            0_usize,
            usize::MAX,
            ('0' as libc::c_char),
            ('1' as libc::c_char),
        )
    });
    let mut big: std_bitset_70_ = <std_bitset_70_>::default();
    std_bitset_70_::set_14(
        LvalueRef::bind(
            &raw mut (*((std_bitset_70_::set_14(LvalueRef::bind(&raw mut big), 69_usize, true))
                .as_ptr() as *mut std_bitset_70_)),
        ),
        3_usize,
        true,
    );
    std_bitset_10_::set_13(LvalueRef::bind(&raw mut a));
    std_bitset_10_::reset_16(LvalueRef::bind(&raw mut a), 2_usize);
    std_bitset_10_::flip_18(LvalueRef::bind(&raw mut a), 0_usize);
    {
        temporary!(__tmp_8: std_bitset_10__reference = ZeroInitialization::zero_init());
        std_bitset_10__reference::operator_assign_1(
            LvalueRef::bind(
                &mut (*(temporary!(
                    __tmp_8 =
                        std_bitset_10_::operator_index_20(LvalueRef::bind(&raw mut a), 5_usize,)
                ))),
            ),
            false,
        )
    };
    {
        temporary!(__tmp_9: std_bitset_10__reference = ZeroInitialization::zero_init());
        temporary!(__tmp_10: std_bitset_10__reference = ZeroInitialization::zero_init());
        ({
            temporary!(
                __tmp_9 = std_bitset_10_::operator_index_20(LvalueRef::bind(&raw mut a), 2_usize,)
            );
            assign!(
                (*(temporary!(
                    __tmp_10 =
                        std_bitset_10_::operator_index_20(LvalueRef::bind(&raw mut a), 4_usize,)
                ))) = __tmp_9
            )
        })
    };
    {
        temporary!(__tmp_11: std_bitset_10__reference = ZeroInitialization::zero_init());
        std_bitset_10__reference::flip(LvalueRef::bind(
            &mut (*(temporary!(
                __tmp_11 = std_bitset_10_::operator_index_20(LvalueRef::bind(&raw mut a), 1_usize,)
            ))),
        ))
    };
    {
        temporary!(__tmp_12: Vec<libc::c_char> = ZeroInitialization::zero_init());
        temporary!(__tmp_13: Vec<libc::c_char> = ZeroInitialization::zero_init());
        temporary!(__tmp_15: std_bitset_10_ = ZeroInitialization::zero_init());
        temporary!(__tmp_14: Vec<libc::c_char> = ZeroInitialization::zero_init());
        libc::printf(
            c"%s %s %s\n".as_ptr() as *const libc::c_char,
            ((*temporary!(
                __tmp_12,
                std_bitset_10_::to_string(
                    LvalueRef::bind(&raw const a),
                    &raw mut __tmp_12,
                    ('0' as libc::c_char),
                    ('1' as libc::c_char),
                )
            ))
            .as_ptr()),
            ((*temporary!(
                __tmp_13,
                std_bitset_10_::to_string(
                    LvalueRef::bind(&raw const b),
                    &raw mut __tmp_13,
                    ('0' as libc::c_char),
                    ('1' as libc::c_char),
                )
            ))
            .as_ptr()),
            ((*temporary!(
                __tmp_14,
                std_bitset_10_::to_string(
                    LvalueRef::bind(
                        &(*(temporary!(
                            __tmp_15 = ({
                                let _a: *const std_bitset_10_ = &b;
                                operator_bitor_3(LvalueRef::bind(_a), LvalueRef::bind(&c))
                            })
                        )))
                    ),
                    &raw mut __tmp_14,
                    ('0' as libc::c_char),
                    ('1' as libc::c_char),
                )
            ))
            .as_ptr()),
        )
    };
    libc::printf(
        c"%zu %zu %d %d %d\n".as_ptr() as *const libc::c_char,
        (std_bitset_10_::count(LvalueRef::bind(&raw const a))),
        (std_bitset_10_::size(LvalueRef::bind(&raw const a))),
        (std_bitset_10_::any(LvalueRef::bind(&raw const a)) as i32),
        (std_bitset_10_::none(LvalueRef::bind(&raw const a)) as i32),
        (std_bitset_10_::all(LvalueRef::bind(&raw const a)) as i32),
    );
    {
        temporary!(__tmp_16: std_bitset_10_ = ZeroInitialization::zero_init());
        libc::printf(
            c"%lu %llu\n".as_ptr() as *const libc::c_char,
            (std_bitset_10_::to_ulong(LvalueRef::bind(&raw const c))),
            (std_bitset_10_::to_ullong(LvalueRef::bind(
                &(*(temporary!(
                    __tmp_16 = ({
                        let _a: *const std_bitset_10_ = &c;
                        operator_bitxor_4(LvalueRef::bind(_a), LvalueRef::bind(&b))
                    })
                ))),
            ))),
        )
    };
    {
        temporary!(__tmp_18: std_bitset_10_ = ZeroInitialization::zero_init());
        temporary!(__tmp_17: Vec<libc::c_char> = ZeroInitialization::zero_init());
        temporary!(__tmp_20: std_bitset_10_ = ZeroInitialization::zero_init());
        temporary!(__tmp_19: Vec<libc::c_char> = ZeroInitialization::zero_init());
        temporary!(__tmp_22: std_bitset_10_ = ZeroInitialization::zero_init());
        temporary!(__tmp_21: Vec<libc::c_char> = ZeroInitialization::zero_init());
        libc::printf(
            c"%s %s %s\n".as_ptr() as *const libc::c_char,
            ((*temporary!(
                __tmp_17,
                std_bitset_10_::to_string(
                    LvalueRef::bind(
                        &(*(temporary!(
                            __tmp_18 = (std_bitset_10_::operator_shl(
                                LvalueRef::bind(&raw const c),
                                2_usize,
                            ))
                        )))
                    ),
                    &raw mut __tmp_17,
                    ('0' as libc::c_char),
                    ('1' as libc::c_char),
                )
            ))
            .as_ptr()),
            ((*temporary!(
                __tmp_19,
                std_bitset_10_::to_string(
                    LvalueRef::bind(
                        &(*(temporary!(
                            __tmp_20 = (std_bitset_10_::operator_shr(
                                LvalueRef::bind(&raw const c),
                                2_usize,
                            ))
                        )))
                    ),
                    &raw mut __tmp_19,
                    ('0' as libc::c_char),
                    ('1' as libc::c_char),
                )
            ))
            .as_ptr()),
            ((*temporary!(
                __tmp_21,
                std_bitset_10_::to_string(
                    LvalueRef::bind(
                        &(*(temporary!(
                            __tmp_22 =
                                (std_bitset_10_::operator_bitnot(LvalueRef::bind(&raw const c),))
                        )))
                    ),
                    &raw mut __tmp_21,
                    ('0' as libc::c_char),
                    ('1' as libc::c_char),
                )
            ))
            .as_ptr()),
        )
    };
    {
        temporary!(__tmp_24: std_bitset_70_ = ZeroInitialization::zero_init());
        temporary!(__tmp_23: Vec<libc::c_char> = ZeroInitialization::zero_init());
        temporary!(__tmp_25: std_bitset_70__reference = ZeroInitialization::zero_init());
        libc::printf(
            c"%s %zu %d %d\n".as_ptr() as *const libc::c_char,
            ((*temporary!(
                __tmp_23,
                std_bitset_70_::to_string(
                    LvalueRef::bind(
                        &(*(temporary!(
                            __tmp_24 = (std_bitset_70_::operator_shr(
                                LvalueRef::bind(&raw const big),
                                65_usize,
                            ))
                        )))
                    ),
                    &raw mut __tmp_23,
                    ('0' as libc::c_char),
                    ('1' as libc::c_char),
                )
            ))
            .as_ptr()),
            (std_bitset_70_::count(LvalueRef::bind(&raw const big))),
            (std_bitset_70__reference::to_bool(LvalueRef::bind(
                &(*(temporary!(
                    __tmp_25 =
                        std_bitset_70_::operator_index_20(LvalueRef::bind(&raw mut big), 69_usize,)
                ))),
            )) as i32),
            (std_bitset_70_::test(LvalueRef::bind(&raw const big), 4_usize) as i32),
        )
    };
    std_bitset_70_::operator_shl_assign(LvalueRef::bind(&raw mut big), 1_usize);
    {
        temporary!(__tmp_27: std_bitset_70_ = ZeroInitialization::zero_init());
        temporary!(__tmp_26: std_bitset_70_ = ZeroInitialization::zero_init());
        ({
            temporary!(
                __tmp_26 = std_bitset_70_::operator_bitnot(LvalueRef::bind(
                    &(*(temporary!(
                        __tmp_27,
                        std_bitset_70_::constructor_2(&raw mut __tmp_27, 16_u64)
                    )))
                ),)
            );
            std_bitset_70_::operator_bitand_assign(
                LvalueRef::bind(&raw mut big),
                LvalueRef::bind(&mut __tmp_26),
            )
        })
    };
    {
        temporary!(__tmp_28: std_bitset_70_ = ZeroInitialization::zero_init());
        libc::printf(
            c"%zu %d\n".as_ptr() as *const libc::c_char,
            (std_bitset_70_::count(LvalueRef::bind(&raw const big))),
            (({
                temporary!(__tmp_28 = <std_bitset_70_>::default());
                std_bitset_70_::operator_eq(
                    LvalueRef::bind(&raw const big),
                    LvalueRef::bind(&mut __tmp_28),
                )
            }) as i32),
        )
    };
    match (((({
        let _os: *mut Stream = &mut (*match (((({
            let _os: *mut Stream = &mut (*libcc2rs::cout_unsafe());
            operator_shl_5(LvalueRef::bind(_os), LvalueRef::bind(&b))
        })
        .as_ptr() as *mut Stream) as *mut Stream),)
        {
            (__tmp_30,) => {
                (*__tmp_30).put((' ' as libc::c_char));
                &mut (*__tmp_30)
            }
        });
        operator_shl_5(LvalueRef::bind(_os), LvalueRef::bind(&d))
    })
    .as_ptr() as *mut Stream) as *mut Stream),)
    {
        (__tmp_29,) => {
            (*__tmp_29).put(('\n' as libc::c_char));
        }
    };
    let k: std_bitset_10_ = c;
    libc::printf(
        c"%d %d\n".as_ptr() as *const libc::c_char,
        (std_bitset_10_::operator_index_19(LvalueRef::bind(&raw const k), 0_usize) as i32),
        (std_bitset_10_::operator_ne(LvalueRef::bind(&raw const k), LvalueRef::bind(&c)) as i32),
    );
    object!(ce, std_bitset_8_::constructor_2(3_u64));
    const _: () = assert!(true, "ce[0]");;
    libc::printf(
        c"%lu\n".as_ptr() as *const libc::c_char,
        (std_bitset_8_::to_ulong(LvalueRef::bind(&raw const ce))),
    );
    0
}
impl CopyAssignable for std_bitset_70__reference {
    unsafe fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        unreachable!("std_bitset_70__reference::copy_assign is never defined")
    }
}
impl CopyAssignable for std_bitset_8__reference {
    unsafe fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        unreachable!("std_bitset_8__reference::copy_assign is never defined")
    }
}
pub unsafe fn __cpp2rust_init_globals() {
    libcc2rs::LazyStatic::get(&raw mut kWords_0);
    libcc2rs::LazyStatic::get(&raw mut kWords_1);
    libcc2rs::LazyStatic::get(&raw mut kWords_2);
}
