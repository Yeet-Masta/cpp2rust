#![allow(unsafe_op_in_unsafe_fn)]
extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::unsafe_model::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
pub unsafe fn operator_cmp_0(
    _a0: LvalueRef<Const<Box_int_>>,
    _a1: LvalueRef<Const<Box_int_>>,
) -> libcc2rs::StrongOrdering {
    let _a0 = _a0.as_ptr() as *const Box_int_;
    let _a1 = _a1.as_ptr() as *const Box_int_;
    {
        let mut cmp: libcc2rs::StrongOrdering =
            libcc2rs::StrongOrdering::from(std::cmp::Ord::cmp(&((*_a0).v), &((*_a1).v)));
        if !(libcc2rs::is_eq(cmp)) {
            return cmp;
        }
    }
    {
        let mut cmp: libcc2rs::StrongOrdering =
            libcc2rs::StrongOrdering::from(std::cmp::Ord::cmp(&((*_a0).k), &((*_a1).k)));
        if !(libcc2rs::is_eq(cmp)) {
            return cmp;
        }
    }
    return libcc2rs::STRONG_ORDERING_EQUAL;
}
pub unsafe fn operator_eq_1(
    _a0: LvalueRef<Const<Box_int_>>,
    _a1: LvalueRef<Const<Box_int_>>,
) -> bool {
    let _a0 = _a0.as_ptr() as *const Box_int_;
    let _a1 = _a1.as_ptr() as *const Box_int_;
    return (((*_a0).v) == ((*_a1).v)) && (((*_a0).k) == ((*_a1).k));
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct Box_int_ {
    pub v: i32,
    pub k: i32,
}
impl Box_int_ {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
}
impl Default for Box_int_ {
    fn default() -> Self {
        unsafe { Box_int_ { v: 0_i32, k: 0 } }
    }
}
pub unsafe fn operator_cmp_3(
    _a0: LvalueRef<Const<Box_std_basic_string_char__std_char_traits_char___std_allocator_char___>>,
    _a1: LvalueRef<Const<Box_std_basic_string_char__std_char_traits_char___std_allocator_char___>>,
) -> libcc2rs::StrongOrdering {
    let _a0 = _a0.as_ptr()
        as *const Box_std_basic_string_char__std_char_traits_char___std_allocator_char___;
    let _a1 = _a1.as_ptr()
        as *const Box_std_basic_string_char__std_char_traits_char___std_allocator_char___;
    {
        let mut cmp: libcc2rs::StrongOrdering =
            StrongOrdering::from(((*_a0).v).compare_chars(((*_a1).v).chars()));
        if !(libcc2rs::is_eq(cmp)) {
            return cmp;
        }
    }
    {
        let mut cmp: libcc2rs::StrongOrdering =
            libcc2rs::StrongOrdering::from(std::cmp::Ord::cmp(&((*_a0).k), &((*_a1).k)));
        if !(libcc2rs::is_eq(cmp)) {
            return cmp;
        }
    }
    return libcc2rs::STRONG_ORDERING_EQUAL;
}
pub unsafe fn operator_eq_4(
    _a0: LvalueRef<Const<Box_std_basic_string_char__std_char_traits_char___std_allocator_char___>>,
    _a1: LvalueRef<Const<Box_std_basic_string_char__std_char_traits_char___std_allocator_char___>>,
) -> bool {
    let _a0 = _a0.as_ptr()
        as *const Box_std_basic_string_char__std_char_traits_char___std_allocator_char___;
    let _a1 = _a1.as_ptr()
        as *const Box_std_basic_string_char__std_char_traits_char___std_allocator_char___;
    return ((&(*_a0).v) == (&(*_a1).v)) && (((*_a0).k) == ((*_a1).k));
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Clone, VaArg, CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct Box_std_basic_string_char__std_char_traits_char___std_allocator_char___ {
    pub v: Vec<libc::c_char>,
    pub k: i32,
}
impl Box_std_basic_string_char__std_char_traits_char___std_allocator_char___ {
    pub unsafe fn constructor_3(
        this: *mut Self,
        _a0: RvalueRef<Box_std_basic_string_char__std_char_traits_char___std_allocator_char___>,
    ) {
        let _a0 = _a0.as_ptr()
            as *mut Box_std_basic_string_char__std_char_traits_char___std_allocator_char___;
        (&raw mut (*this).v).write(std::mem::replace(&mut (*_a0).v, vec![0]));
        (&raw mut (*this).k).write((*_a0).k);
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).v).write(vec![0]);
        (&raw mut (*this).k).write(0);
    }
}
pub unsafe fn operator_cmp_5(
    _a0: LvalueRef<Const<F>>,
    _a1: LvalueRef<Const<F>>,
) -> libcc2rs::PartialOrdering {
    let _a0 = _a0.as_ptr() as *const F;
    let _a1 = _a1.as_ptr() as *const F;
    {
        let mut cmp: libcc2rs::PartialOrdering = libcc2rs::PartialOrdering::from(
            std::cmp::PartialOrd::partial_cmp(&((*_a0).d), &((*_a1).d)),
        );
        if !(libcc2rs::is_eq(cmp)) {
            return cmp;
        }
    }
    return libcc2rs::PartialOrdering::from(libcc2rs::STRONG_ORDERING_EQUAL);
}
pub unsafe fn operator_eq_6(_a0: LvalueRef<Const<F>>, _a1: LvalueRef<Const<F>>) -> bool {
    let _a0 = _a0.as_ptr() as *const F;
    let _a1 = _a1.as_ptr() as *const F;
    return ((*_a0).d) == ((*_a1).d);
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct F {
    pub d: f64,
}
pub unsafe fn operator_eq_7(_a0: LvalueRef<Const<E>>, _a1: LvalueRef<Const<E>>) -> bool {
    let _a0 = _a0.as_ptr() as *const E;
    let _a1 = _a1.as_ptr() as *const E;
    return (&(*_a0).s) == (&(*_a1).s);
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct E {
    pub s: Vec<libc::c_char>,
}
impl E {
    pub unsafe fn constructor_3(this: *mut Self, _a0: RvalueRef<E>) {
        let _a0 = _a0.as_ptr() as *mut E;
        (&raw mut (*this).s).write(std::mem::replace(&mut (*_a0).s, vec![0]));
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).s).write(vec![0]);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct M {
    pub i: i32,
    pub b: Box_int_,
}
impl M {
    pub unsafe fn operator_cmp(
        this: LvalueRef<Const<Self>>,
        _a0: LvalueRef<Const<M>>,
    ) -> libcc2rs::StrongOrdering {
        let this = this.as_ptr() as *const M;
        let _a0 = _a0.as_ptr() as *const M;
        {
            let mut cmp: libcc2rs::StrongOrdering =
                libcc2rs::StrongOrdering::from(std::cmp::Ord::cmp(&((*this).i), &((*_a0).i)));
            if !(libcc2rs::is_eq(cmp)) {
                return cmp;
            }
        }
        {
            let mut cmp: libcc2rs::StrongOrdering = {
                let _arg0: *const Box_int_ = &(*this).b;
                let _arg1: *const Box_int_ = &(*_a0).b;
                operator_cmp_0(LvalueRef::bind(_arg0), LvalueRef::bind(_arg1))
            };
            if !(libcc2rs::is_eq(cmp)) {
                return cmp;
            }
        }
        return libcc2rs::STRONG_ORDERING_EQUAL;
    }
    pub unsafe fn operator_eq(this: LvalueRef<Const<Self>>, _a0: LvalueRef<Const<M>>) -> bool {
        let this = this.as_ptr() as *const M;
        let _a0 = _a0.as_ptr() as *const M;
        return (((*this).i) == ((*_a0).i))
            && ({
                let _arg0: *const Box_int_ = &(*this).b;
                let _arg1: *const Box_int_ = &(*_a0).b;
                operator_eq_1(LvalueRef::bind(_arg0), LvalueRef::bind(_arg1))
            });
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
}
impl Default for M {
    fn default() -> Self {
        unsafe {
            M {
                i: 0_i32,
                b: <Box_int_>::default(),
            }
        }
    }
}
pub unsafe fn operator_cmp_8(mut _a0: V, mut _a1: V) -> libcc2rs::StrongOrdering {
    {
        let mut cmp: libcc2rs::StrongOrdering =
            libcc2rs::StrongOrdering::from(std::cmp::Ord::cmp(&(_a0.x), &(_a1.x)));
        if !(libcc2rs::is_eq(cmp)) {
            return cmp;
        }
    }
    return libcc2rs::STRONG_ORDERING_EQUAL;
}
pub unsafe fn operator_eq_9(mut _a0: V, mut _a1: V) -> bool {
    return (_a0.x) == (_a1.x);
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct V {
    pub x: i32,
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    let mut a: Box_int_ = Box_int_ { v: 1, k: 0 };
    let mut b: Box_int_ = Box_int_ { v: 2, k: 0 };
    let mut s: Box_std_basic_string_char__std_char_traits_char___std_allocator_char___ =
        Box_std_basic_string_char__std_char_traits_char___std_allocator_char___ {
            v: std::slice::from_raw_parts(
                c"x".as_ptr(),
                (0..).take_while(|&i| *(c"x".as_ptr()).add(i) != 0).count() + 1,
            )
            .to_vec(),
            k: 0,
        };
    let _dtor_s = DestroyGuard::new(&raw mut s);
    let mut t: Box_std_basic_string_char__std_char_traits_char___std_allocator_char___ =
        Box_std_basic_string_char__std_char_traits_char___std_allocator_char___ {
            v: std::slice::from_raw_parts(
                c"y".as_ptr(),
                (0..).take_while(|&i| *(c"y".as_ptr()).add(i) != 0).count() + 1,
            )
            .to_vec(),
            k: 0,
        };
    let _dtor_t = DestroyGuard::new(&raw mut t);
    libc::printf(
        c"%d %d %d %d\n".as_ptr() as *const libc::c_char,
        ({
            let _arg0: *const Box_int_ = &a;
            operator_eq_1(LvalueRef::bind(_arg0), LvalueRef::bind(&b))
        }) as i32,
        libcc2rs::is_lt({
            let _arg0: *const Box_int_ = &a;
            operator_cmp_0(LvalueRef::bind(_arg0), LvalueRef::bind(&b))
        }) as i32,
        ({
            let _arg0: *const Box_std_basic_string_char__std_char_traits_char___std_allocator_char___  = & s ;
            operator_eq_4(LvalueRef::bind(_arg0), LvalueRef::bind(&t))
        }) as i32,
        !({
            let _arg0: *const Box_std_basic_string_char__std_char_traits_char___std_allocator_char___  = & s ;
            operator_eq_4(LvalueRef::bind(_arg0), LvalueRef::bind(&t))
        }) as i32,
    );
    {
        temporary!(__tmp_0: F = ZeroInitialization::zero_init());
        temporary!(__tmp_1: F = ZeroInitialization::zero_init());
        temporary!(__tmp_2: F = ZeroInitialization::zero_init());
        temporary!(__tmp_3: F = ZeroInitialization::zero_init());
        libc::printf(
            c"%d %d\n".as_ptr() as *const libc::c_char,
            ({
                temporary!(__tmp_0 = F { d: 1_f64 });
                temporary!(__tmp_1 = F { d: 1_f64 });
                operator_eq_6(LvalueRef::bind(&mut __tmp_0), LvalueRef::bind(&mut __tmp_1))
            }) as i32,
            libcc2rs::is_lt({
                temporary!(__tmp_2 = F { d: 1_f64 });
                temporary!(__tmp_3 = F { d: 2_f64 });
                operator_cmp_5(LvalueRef::bind(&mut __tmp_2), LvalueRef::bind(&mut __tmp_3))
            }) as i32,
        )
    };
    {
        temporary!(__tmp_4: E = ZeroInitialization::zero_init());
        temporary!(__tmp_5: E = ZeroInitialization::zero_init());
        temporary!(__tmp_6: E = ZeroInitialization::zero_init());
        temporary!(__tmp_7: E = ZeroInitialization::zero_init());
        libc::printf(
            c"%d %d\n".as_ptr() as *const libc::c_char,
            ({
                temporary!(
                    __tmp_4 = E {
                        s: std::slice::from_raw_parts(
                            c"a".as_ptr(),
                            (0..).take_while(|&i| *(c"a".as_ptr()).add(i) != 0).count() + 1
                        )
                        .to_vec(),
                    }
                );
                temporary!(
                    __tmp_5 = E {
                        s: std::slice::from_raw_parts(
                            c"a".as_ptr(),
                            (0..).take_while(|&i| *(c"a".as_ptr()).add(i) != 0).count() + 1
                        )
                        .to_vec(),
                    }
                );
                operator_eq_7(LvalueRef::bind(&mut __tmp_4), LvalueRef::bind(&mut __tmp_5))
            }) as i32,
            !({
                temporary!(
                    __tmp_6 = E {
                        s: std::slice::from_raw_parts(
                            c"a".as_ptr(),
                            (0..).take_while(|&i| *(c"a".as_ptr()).add(i) != 0).count() + 1
                        )
                        .to_vec(),
                    }
                );
                temporary!(
                    __tmp_7 = E {
                        s: std::slice::from_raw_parts(
                            c"b".as_ptr(),
                            (0..).take_while(|&i| *(c"b".as_ptr()).add(i) != 0).count() + 1
                        )
                        .to_vec(),
                    }
                );
                operator_eq_7(LvalueRef::bind(&mut __tmp_6), LvalueRef::bind(&mut __tmp_7))
            }) as i32,
        )
    };
    {
        temporary!(__tmp_8: M = ZeroInitialization::zero_init());
        temporary!(__tmp_9: M = ZeroInitialization::zero_init());
        temporary!(__tmp_10: M = ZeroInitialization::zero_init());
        temporary!(__tmp_11: M = ZeroInitialization::zero_init());
        libc::printf(
            c"%d %d %d\n".as_ptr() as *const libc::c_char,
            ({
                temporary!(
                    __tmp_9 = M {
                        i: 1,
                        b: Box_int_ { v: 2, k: 0 },
                    }
                );
                M::operator_eq(
                    LvalueRef::bind(
                        &(*(temporary!(
                            __tmp_8 = M {
                                i: 1,
                                b: Box_int_ { v: 2, k: 0 },
                            }
                        ))),
                    ),
                    LvalueRef::bind(&mut __tmp_9),
                )
            }) as i32,
            libcc2rs::is_lt({
                temporary!(
                    __tmp_11 = M {
                        i: 1,
                        b: Box_int_ { v: 3, k: 0 },
                    }
                );
                M::operator_cmp(
                    LvalueRef::bind(
                        &(*(temporary!(
                            __tmp_10 = M {
                                i: 1,
                                b: Box_int_ { v: 2, k: 0 },
                            }
                        ))),
                    ),
                    LvalueRef::bind(&mut __tmp_11),
                )
            }) as i32,
            operator_eq_9(V { x: 1 }, V { x: 2 }) as i32,
        )
    };
    0
}
pub unsafe fn __cpp2rust_init_globals() {}
