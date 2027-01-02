#![allow(unsafe_op_in_unsafe_fn)]
extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::unsafe_model::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
pub static mut in_place_index_0: std::cell::LazyCell<std_in_place_index_t_0_> =
    std::cell::LazyCell::new(|| unsafe { <std_in_place_index_t_0_>::default() });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_allocator_arg_t {
    __empty: EmptyObject,
}
impl std___cpp2rust_tuple_elements_0__int__long__unsigned_int_ {
    pub unsafe fn constructor_2_1(
        this: *mut Self,
        mut tag: std___cpp2rust_elements_tag,
        first: RvalueRef<i32>,
        rest_2: RvalueRef<i64>,
        rest_3: RvalueRef<u32>,
    ) {
        let first = first.as_ptr() as *mut i32;
        let rest_2 = rest_2.as_ptr() as *mut i64;
        let rest_3 = rest_3.as_ptr() as *mut u32;
        std___cpp2rust_tuple_elements_1__long__unsigned_int_::constructor_2_1(
            &raw mut (*this).__base,
            tag,
            RvalueRef::bind(rest_2),
            RvalueRef::bind(rest_3),
        );
        (&raw mut (*this).element).write(*first);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_tuple_elements_0__int__long__unsigned_int_ {
    pub __base: std___cpp2rust_tuple_elements_1__long__unsigned_int_,
    pub element: i32,
}
impl std___cpp2rust_tuple_elements_0__int__long__unsigned_int_ {}
impl std___cpp2rust_tuple_elements_1__long__unsigned_int_ {
    pub unsafe fn constructor_2_1(
        this: *mut Self,
        mut tag: std___cpp2rust_elements_tag,
        first: RvalueRef<i64>,
        rest: RvalueRef<u32>,
    ) {
        let first = first.as_ptr() as *mut i64;
        let rest = rest.as_ptr() as *mut u32;
        std___cpp2rust_tuple_elements_2__unsigned_int_::constructor_2_1(
            &raw mut (*this).__base,
            tag,
            RvalueRef::bind(rest),
        );
        (&raw mut (*this).element).write(*first);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_tuple_elements_1__long__unsigned_int_ {
    pub __base: std___cpp2rust_tuple_elements_2__unsigned_int_,
    pub element: i64,
}
impl std___cpp2rust_tuple_elements_1__long__unsigned_int_ {}
impl std___cpp2rust_tuple_elements_2__unsigned_int_ {
    pub unsafe fn constructor_2_1(
        this: *mut Self,
        mut _a0: std___cpp2rust_elements_tag,
        first: RvalueRef<u32>,
    ) {
        let first = first.as_ptr() as *mut u32;
        _ = <std___cpp2rust_tuple_elements_3_>::default();
        (&raw mut (*this).element).write(*first);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_tuple_elements_2__unsigned_int_ {
    pub __base: EmptyBase<std___cpp2rust_tuple_elements_3_>,
    pub element: u32,
}
impl std___cpp2rust_tuple_elements_2__unsigned_int_ {}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_tuple_elements_3_ {
    __empty: EmptyObject,
}
impl std___cpp2rust_tuple_elements_3_ {
    pub unsafe fn constructor_1(this: *mut Self) {
        _ = <Self as Default>::default();
    }
}
impl Default for std___cpp2rust_tuple_elements_3_ {
    fn default() -> Self {
        unsafe {
            std___cpp2rust_tuple_elements_3_ {
                __empty: EmptyObject::new(),
            }
        }
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___cpp2rust_elements_tag {
    __empty: EmptyObject,
}
pub unsafe fn __cpp2rust_element_1(
    elements: LvalueRef<std___cpp2rust_tuple_elements_0__int__long__unsigned_int_>,
) -> LvalueRef<i32> {
    let elements =
        elements.as_ptr() as *mut std___cpp2rust_tuple_elements_0__int__long__unsigned_int_;
    return LvalueRef::bind(&mut (*elements).element);
}
pub unsafe fn __cpp2rust_element_2(
    elements: LvalueRef<std___cpp2rust_tuple_elements_1__long__unsigned_int_>,
) -> LvalueRef<i64> {
    let elements = elements.as_ptr() as *mut std___cpp2rust_tuple_elements_1__long__unsigned_int_;
    return LvalueRef::bind(&mut (*elements).element);
}
pub unsafe fn __cpp2rust_element_3(
    elements: LvalueRef<std___cpp2rust_tuple_elements_2__unsigned_int_>,
) -> LvalueRef<u32> {
    let elements = elements.as_ptr() as *mut std___cpp2rust_tuple_elements_2__unsigned_int_;
    return LvalueRef::bind(&mut (*elements).element);
}
pub static mut __cpp2rust_tuple_dangles_4: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { (false) || ((false) || (false)) });
pub static mut __cpp2rust_is_tuple_5: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { true });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___cpp2rust_convert_tag {
    __empty: EmptyObject,
}
impl std_tuple_int__long__unsigned_int_ {
    pub unsafe fn constructor_3_1(
        this: *mut Self,
        values_0: RvalueRef<i32>,
        values_1: RvalueRef<i64>,
        values_2: RvalueRef<u32>,
    ) {
        let values_0 = values_0.as_ptr() as *mut i32;
        let values_1 = values_1.as_ptr() as *mut i64;
        let values_2 = values_2.as_ptr() as *mut u32;
        std___cpp2rust_tuple_elements_0__int__long__unsigned_int_::constructor_2_1(
            &raw mut (*this).__elements,
            <std___cpp2rust_elements_tag>::default(),
            RvalueRef::bind(values_0),
            RvalueRef::bind(values_1),
            RvalueRef::bind(values_2),
        );
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_tuple_int__long__unsigned_int__unusable {
    __empty: EmptyObject,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Copy, Clone, VaArg, CppRecord, Destructible, TriviallyDestructible)]
pub struct std_tuple_int__long__unsigned_int_ {
    pub __elements: std___cpp2rust_tuple_elements_0__int__long__unsigned_int_,
}
pub unsafe fn get_6(t: LvalueRef<std_tuple_int__long__unsigned_int_>) -> LvalueRef<i32> {
    let t = t.as_ptr() as *mut std_tuple_int__long__unsigned_int_;
    return LvalueRef::bind(
        (__cpp2rust_element_1(LvalueRef::bind(&mut (*t).__elements))).as_ptr() as *mut i32,
    );
}
pub unsafe fn get_7(t: LvalueRef<std_tuple_int__long__unsigned_int_>) -> LvalueRef<i64> {
    let t = t.as_ptr() as *mut std_tuple_int__long__unsigned_int_;
    return LvalueRef::bind(
        (__cpp2rust_element_2(LvalueRef::bind(&mut (*t).__elements.__base))).as_ptr() as *mut i64,
    );
}
pub unsafe fn get_8(t: LvalueRef<std_tuple_int__long__unsigned_int_>) -> LvalueRef<u32> {
    let t = t.as_ptr() as *mut std_tuple_int__long__unsigned_int_;
    return LvalueRef::bind(
        (__cpp2rust_element_3(LvalueRef::bind(&mut (*t).__elements.__base.__base))).as_ptr()
            as *mut u32,
    );
}
pub static mut disable_sized_range_9: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { false });
pub static mut enable_borrowed_range_10: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { true });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct P {
    pub a: i32,
    pub b: Vec<libc::c_char>,
    pub c: f64,
}
impl P {
    pub unsafe fn constructor_3(this: *mut Self, _a0: RvalueRef<P>) {
        let _a0 = _a0.as_ptr() as *mut P;
        (&raw mut (*this).a).write((*_a0).a);
        (&raw mut (*this).b).write(std::mem::replace(&mut (*_a0).b, vec![0]));
        (&raw mut (*this).c).write((*_a0).c);
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).a).write(0_i32);
        (&raw mut (*this).b).write(vec![0]);
        (&raw mut (*this).c).write(0_f64);
    }
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    object!(t, std_tuple_int__long__unsigned_int_, |t| {
        temporary!(__tmp_0: i32 = ZeroInitialization::zero_init());
        temporary!(__tmp_1: i64 = ZeroInitialization::zero_init());
        temporary!(__tmp_2: u32 = ZeroInitialization::zero_init());
        std_tuple_int__long__unsigned_int_::constructor_3_1(
            t,
            RvalueRef::bind(temporary!(__tmp_0 = 1)),
            RvalueRef::bind(temporary!(__tmp_1 = 2_i64)),
            RvalueRef::bind(temporary!(__tmp_2 = 3_u32)),
        )
    });
    let mut l: i64 = 0_i64;
    {
        let __decomp_12: *mut std_tuple_int__long__unsigned_int_ = &mut t;
        let __u0: *mut i32 = (get_6(LvalueRef::bind(__decomp_12))).as_ptr() as *mut i32;
        let __u1: *mut i64 = (get_7(LvalueRef::bind(__decomp_12))).as_ptr() as *mut i64;
        let __u2: *mut u32 = (get_8(LvalueRef::bind(__decomp_12))).as_ptr() as *mut u32;
        {
            let x: *mut i32 = &mut (*__u0);
            l += (*x) as i64;
        }
        {
            let x: *mut i64 = &mut (*__u1);
            l += *x;
        }
        {
            let x: *mut u32 = &mut (*__u2);
            l += (*x) as i64;
        }
    }
    {
        {
            (*libcc2rs::cout_unsafe()).put(l);
        };
        {
            (*libcc2rs::cout_unsafe()).put('\n' as libc::c_char);
        }
    };
    {
        let __decomp_13: *mut std_tuple_int__long__unsigned_int_ = &mut t;
        let __u0: *mut i32 = (get_6(LvalueRef::bind(__decomp_13))).as_ptr() as *mut i32;
        let __u1: *mut i64 = (get_7(LvalueRef::bind(__decomp_13))).as_ptr() as *mut i64;
        let __u2: *mut u32 = (get_8(LvalueRef::bind(__decomp_13))).as_ptr() as *mut u32;
        {
            let x: *mut i32 = &mut (*__u0);
            {
                (*x) *= 2;
                {
                    {
                        (*libcc2rs::cout_unsafe()).put(*x);
                    };
                    {
                        (*libcc2rs::cout_unsafe()).put(' ' as libc::c_char);
                    }
                };
            }
        }
        {
            let x: *mut i64 = &mut (*__u1);
            {
                (*x) *= 2_i64;
                {
                    {
                        (*libcc2rs::cout_unsafe()).put(*x);
                    };
                    {
                        (*libcc2rs::cout_unsafe()).put(' ' as libc::c_char);
                    }
                };
            }
        }
        {
            let x: *mut u32 = &mut (*__u2);
            {
                (*x) = (*x).wrapping_mul(2_u32);
                {
                    {
                        (*libcc2rs::cout_unsafe()).put(*x);
                    };
                    {
                        (*libcc2rs::cout_unsafe()).put(' ' as libc::c_char);
                    }
                };
            }
        }
    }
    {
        {
            let mut __tmp_3 = { *((get_7(LvalueRef::bind(&mut t))).as_ptr() as *mut i64) };
            (*libcc2rs::cout_unsafe()).put(__tmp_3);
        };
        {
            (*libcc2rs::cout_unsafe()).put('\n' as libc::c_char);
        }
    };
    let mut p: P = P {
        a: 4,
        b: std::slice::from_raw_parts(
            c"five".as_ptr(),
            (0..)
                .take_while(|&i| *(c"five".as_ptr()).add(i) != 0)
                .count()
                + 1,
        )
        .to_vec(),
        c: 6.5_f64,
    };
    let _dtor_p = DestroyGuard::new(&raw mut p);
    {
        let __decomp_14: *mut P = &mut p;
        {
            let m: *mut i32 = &mut (*__decomp_14).a;
            {
                {
                    (*libcc2rs::cout_unsafe()).put(*m);
                };
                {
                    (*libcc2rs::cout_unsafe()).put(' ' as libc::c_char);
                }
            };
        }
        {
            let m: *mut Vec<libc::c_char> = &mut (*__decomp_14).b;
            {
                {
                    (*libcc2rs::cout_unsafe()).put_str(&string_bytes(&(*m)));
                };
                {
                    (*libcc2rs::cout_unsafe()).put(' ' as libc::c_char);
                }
            };
        }
        {
            let m: *mut f64 = &mut (*__decomp_14).c;
            {
                {
                    (*libcc2rs::cout_unsafe()).put(*m);
                };
                {
                    (*libcc2rs::cout_unsafe()).put(' ' as libc::c_char);
                }
            };
        }
    }
    {
        {
            temporary!(__tmp_4: i32 = ZeroInitialization::zero_init());
            let m: *const i32 = temporary!(__tmp_4 = 1);
            {
                {
                    (*libcc2rs::cout_unsafe()).put(*m);
                };
                {
                    (*libcc2rs::cout_unsafe()).put(' ' as libc::c_char);
                }
            };
        }
        {
            temporary!(__tmp_5: f64 = ZeroInitialization::zero_init());
            let m: *const f64 = temporary!(__tmp_5 = 2.5_f64);
            {
                {
                    (*libcc2rs::cout_unsafe()).put(*m);
                };
                {
                    (*libcc2rs::cout_unsafe()).put(' ' as libc::c_char);
                }
            };
        }
        {
            let m: *const [libc::c_char; 2] = &std::mem::transmute(*b"x\0");
            {
                {
                    (*libcc2rs::cout_unsafe()).put_c_str(((*m).as_ptr()) as *const libc::c_char);
                };
                {
                    (*libcc2rs::cout_unsafe()).put(' ' as libc::c_char);
                }
            };
        }
    }
    {
        let __decomp_15: *mut std_tuple_int__long__unsigned_int_ = &mut t;
        let __u0: *mut i32 = (get_6(LvalueRef::bind(__decomp_15))).as_ptr() as *mut i32;
        let __u1: *mut i64 = (get_7(LvalueRef::bind(__decomp_15))).as_ptr() as *mut i64;
        let __u2: *mut u32 = (get_8(LvalueRef::bind(__decomp_15))).as_ptr() as *mut u32;
        {
            let mut __instance: i32 = 0;
            'loop_: while (__instance) < (3) {
                'for_body: {
                    if (__instance) == (0) {
                        let mut x: i32 = *__u0;
                        {
                            if (x) == (4) {
                                break 'loop_;
                            }
                            {
                                {
                                    (*libcc2rs::cout_unsafe())
                                        .put(::std::mem::size_of::<i32>() as u64);
                                };
                                {
                                    (*libcc2rs::cout_unsafe()).put(' ' as libc::c_char);
                                }
                            };
                        }
                    } else if (__instance) == (1) {
                        let mut x: i64 = *__u1;
                        {
                            if (x) == (4_i64) {
                                break 'loop_;
                            }
                            {
                                {
                                    (*libcc2rs::cout_unsafe())
                                        .put(::std::mem::size_of::<i64>() as u64);
                                };
                                {
                                    (*libcc2rs::cout_unsafe()).put(' ' as libc::c_char);
                                }
                            };
                        }
                    } else if (__instance) == (2) {
                        let mut x: u32 = *__u2;
                        {
                            if (x) == (4_u32) {
                                break 'loop_;
                            }
                            {
                                {
                                    (*libcc2rs::cout_unsafe())
                                        .put(::std::mem::size_of::<u32>() as u64);
                                };
                                {
                                    (*libcc2rs::cout_unsafe()).put(' ' as libc::c_char);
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
            'loop_: while (__instance) < (4) {
                'for_body: {
                    if (__instance) == (0) {
                        let mut x: i32 = 1;
                        {
                            if (x) == (2) {
                                break 'for_body;
                            }
                            switch!(match x {
                                __v if __v == 3 => {
                                    break;
                                }
                                _ => {
                                    {
                                        (*libcc2rs::cout_unsafe()).put('d' as libc::c_char);
                                    };
                                }
                            });
                            {
                                {
                                    let mut __instance: i32 = 0;
                                    'loop_: while (__instance) < (3) {
                                        'for_body: {
                                            if (__instance) == (0) {
                                                let mut y: i32 = 10;
                                                {
                                                    if ((y) == (20)) && ((x) == (3)) {
                                                        break 'loop_;
                                                    }
                                                    {
                                                        {
                                                            let mut __tmp_6 = {
                                                                lambda!(
                                                                    {
                                                                        let x: *mut i32 = &mut x;
                                                                        let y: *mut i32 = &mut y;
                                                                    },
                                                                    || -> i32 {
                                                                        return (*x) + (*y);
                                                                    }
                                                                )
                                                                .call()
                                                            };
                                                            (*libcc2rs::cout_unsafe()).put(__tmp_6);
                                                        };
                                                        {
                                                            (*libcc2rs::cout_unsafe())
                                                                .put(' ' as libc::c_char);
                                                        }
                                                    };
                                                }
                                            } else if (__instance) == (1) {
                                                let mut y: i32 = 20;
                                                {
                                                    if ((y) == (20)) && ((x) == (3)) {
                                                        break 'loop_;
                                                    }
                                                    {
                                                        {
                                                            let mut __tmp_7 = {
                                                                lambda!(
                                                                    {
                                                                        let x: *mut i32 = &mut x;
                                                                        let y: *mut i32 = &mut y;
                                                                    },
                                                                    || -> i32 {
                                                                        return (*x) + (*y);
                                                                    }
                                                                )
                                                                .call()
                                                            };
                                                            (*libcc2rs::cout_unsafe()).put(__tmp_7);
                                                        };
                                                        {
                                                            (*libcc2rs::cout_unsafe())
                                                                .put(' ' as libc::c_char);
                                                        }
                                                    };
                                                }
                                            } else if (__instance) == (2) {
                                                let mut y: i32 = 30;
                                                {
                                                    if ((y) == (20)) && ((x) == (3)) {
                                                        break 'loop_;
                                                    }
                                                    {
                                                        {
                                                            let mut __tmp_8 = {
                                                                lambda!(
                                                                    {
                                                                        let x: *mut i32 = &mut x;
                                                                        let y: *mut i32 = &mut y;
                                                                    },
                                                                    || -> i32 {
                                                                        return (*x) + (*y);
                                                                    }
                                                                )
                                                                .call()
                                                            };
                                                            (*libcc2rs::cout_unsafe()).put(__tmp_8);
                                                        };
                                                        {
                                                            (*libcc2rs::cout_unsafe())
                                                                .put(' ' as libc::c_char);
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
                    } else if (__instance) == (1) {
                        let mut x: i32 = 2;
                        {
                            if (x) == (2) {
                                break 'for_body;
                            }
                            switch!(match x {
                                __v if __v == 3 => {
                                    break;
                                }
                                _ => {
                                    {
                                        (*libcc2rs::cout_unsafe()).put('d' as libc::c_char);
                                    };
                                }
                            });
                            {
                                {
                                    let mut __instance: i32 = 0;
                                    'loop_: while (__instance) < (3) {
                                        'for_body: {
                                            if (__instance) == (0) {
                                                let mut y: i32 = 10;
                                                {
                                                    if ((y) == (20)) && ((x) == (3)) {
                                                        break 'loop_;
                                                    }
                                                    {
                                                        {
                                                            let mut __tmp_9 = {
                                                                lambda!(
                                                                    {
                                                                        let x: *mut i32 = &mut x;
                                                                        let y: *mut i32 = &mut y;
                                                                    },
                                                                    || -> i32 {
                                                                        return (*x) + (*y);
                                                                    }
                                                                )
                                                                .call()
                                                            };
                                                            (*libcc2rs::cout_unsafe()).put(__tmp_9);
                                                        };
                                                        {
                                                            (*libcc2rs::cout_unsafe())
                                                                .put(' ' as libc::c_char);
                                                        }
                                                    };
                                                }
                                            } else if (__instance) == (1) {
                                                let mut y: i32 = 20;
                                                {
                                                    if ((y) == (20)) && ((x) == (3)) {
                                                        break 'loop_;
                                                    }
                                                    {
                                                        {
                                                            let mut __tmp_10 = {
                                                                lambda!(
                                                                    {
                                                                        let x: *mut i32 = &mut x;
                                                                        let y: *mut i32 = &mut y;
                                                                    },
                                                                    || -> i32 {
                                                                        return (*x) + (*y);
                                                                    }
                                                                )
                                                                .call()
                                                            };
                                                            (*libcc2rs::cout_unsafe())
                                                                .put(__tmp_10);
                                                        };
                                                        {
                                                            (*libcc2rs::cout_unsafe())
                                                                .put(' ' as libc::c_char);
                                                        }
                                                    };
                                                }
                                            } else if (__instance) == (2) {
                                                let mut y: i32 = 30;
                                                {
                                                    if ((y) == (20)) && ((x) == (3)) {
                                                        break 'loop_;
                                                    }
                                                    {
                                                        {
                                                            let mut __tmp_11 = {
                                                                lambda!(
                                                                    {
                                                                        let x: *mut i32 = &mut x;
                                                                        let y: *mut i32 = &mut y;
                                                                    },
                                                                    || -> i32 {
                                                                        return (*x) + (*y);
                                                                    }
                                                                )
                                                                .call()
                                                            };
                                                            (*libcc2rs::cout_unsafe())
                                                                .put(__tmp_11);
                                                        };
                                                        {
                                                            (*libcc2rs::cout_unsafe())
                                                                .put(' ' as libc::c_char);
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
                    } else if (__instance) == (2) {
                        let mut x: i32 = 3;
                        {
                            if (x) == (2) {
                                break 'for_body;
                            }
                            switch!(match x {
                                __v if __v == 3 => {
                                    break;
                                }
                                _ => {
                                    {
                                        (*libcc2rs::cout_unsafe()).put('d' as libc::c_char);
                                    };
                                }
                            });
                            {
                                {
                                    let mut __instance: i32 = 0;
                                    'loop_: while (__instance) < (3) {
                                        'for_body: {
                                            if (__instance) == (0) {
                                                let mut y: i32 = 10;
                                                {
                                                    if ((y) == (20)) && ((x) == (3)) {
                                                        break 'loop_;
                                                    }
                                                    {
                                                        {
                                                            let mut __tmp_12 = {
                                                                lambda!(
                                                                    {
                                                                        let x: *mut i32 = &mut x;
                                                                        let y: *mut i32 = &mut y;
                                                                    },
                                                                    || -> i32 {
                                                                        return (*x) + (*y);
                                                                    }
                                                                )
                                                                .call()
                                                            };
                                                            (*libcc2rs::cout_unsafe())
                                                                .put(__tmp_12);
                                                        };
                                                        {
                                                            (*libcc2rs::cout_unsafe())
                                                                .put(' ' as libc::c_char);
                                                        }
                                                    };
                                                }
                                            } else if (__instance) == (1) {
                                                let mut y: i32 = 20;
                                                {
                                                    if ((y) == (20)) && ((x) == (3)) {
                                                        break 'loop_;
                                                    }
                                                    {
                                                        {
                                                            let mut __tmp_13 = {
                                                                lambda!(
                                                                    {
                                                                        let x: *mut i32 = &mut x;
                                                                        let y: *mut i32 = &mut y;
                                                                    },
                                                                    || -> i32 {
                                                                        return (*x) + (*y);
                                                                    }
                                                                )
                                                                .call()
                                                            };
                                                            (*libcc2rs::cout_unsafe())
                                                                .put(__tmp_13);
                                                        };
                                                        {
                                                            (*libcc2rs::cout_unsafe())
                                                                .put(' ' as libc::c_char);
                                                        }
                                                    };
                                                }
                                            } else if (__instance) == (2) {
                                                let mut y: i32 = 30;
                                                {
                                                    if ((y) == (20)) && ((x) == (3)) {
                                                        break 'loop_;
                                                    }
                                                    {
                                                        {
                                                            let mut __tmp_14 = {
                                                                lambda!(
                                                                    {
                                                                        let x: *mut i32 = &mut x;
                                                                        let y: *mut i32 = &mut y;
                                                                    },
                                                                    || -> i32 {
                                                                        return (*x) + (*y);
                                                                    }
                                                                )
                                                                .call()
                                                            };
                                                            (*libcc2rs::cout_unsafe())
                                                                .put(__tmp_14);
                                                        };
                                                        {
                                                            (*libcc2rs::cout_unsafe())
                                                                .put(' ' as libc::c_char);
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
                    } else if (__instance) == (3) {
                        let mut x: i32 = 4;
                        {
                            if (x) == (2) {
                                break 'for_body;
                            }
                            switch!(match x {
                                __v if __v == 3 => {
                                    break;
                                }
                                _ => {
                                    {
                                        (*libcc2rs::cout_unsafe()).put('d' as libc::c_char);
                                    };
                                }
                            });
                            {
                                {
                                    let mut __instance: i32 = 0;
                                    'loop_: while (__instance) < (3) {
                                        'for_body: {
                                            if (__instance) == (0) {
                                                let mut y: i32 = 10;
                                                {
                                                    if ((y) == (20)) && ((x) == (3)) {
                                                        break 'loop_;
                                                    }
                                                    {
                                                        {
                                                            let mut __tmp_15 = {
                                                                lambda!(
                                                                    {
                                                                        let x: *mut i32 = &mut x;
                                                                        let y: *mut i32 = &mut y;
                                                                    },
                                                                    || -> i32 {
                                                                        return (*x) + (*y);
                                                                    }
                                                                )
                                                                .call()
                                                            };
                                                            (*libcc2rs::cout_unsafe())
                                                                .put(__tmp_15);
                                                        };
                                                        {
                                                            (*libcc2rs::cout_unsafe())
                                                                .put(' ' as libc::c_char);
                                                        }
                                                    };
                                                }
                                            } else if (__instance) == (1) {
                                                let mut y: i32 = 20;
                                                {
                                                    if ((y) == (20)) && ((x) == (3)) {
                                                        break 'loop_;
                                                    }
                                                    {
                                                        {
                                                            let mut __tmp_16 = {
                                                                lambda!(
                                                                    {
                                                                        let x: *mut i32 = &mut x;
                                                                        let y: *mut i32 = &mut y;
                                                                    },
                                                                    || -> i32 {
                                                                        return (*x) + (*y);
                                                                    }
                                                                )
                                                                .call()
                                                            };
                                                            (*libcc2rs::cout_unsafe())
                                                                .put(__tmp_16);
                                                        };
                                                        {
                                                            (*libcc2rs::cout_unsafe())
                                                                .put(' ' as libc::c_char);
                                                        }
                                                    };
                                                }
                                            } else if (__instance) == (2) {
                                                let mut y: i32 = 30;
                                                {
                                                    if ((y) == (20)) && ((x) == (3)) {
                                                        break 'loop_;
                                                    }
                                                    {
                                                        {
                                                            let mut __tmp_17 = {
                                                                lambda!(
                                                                    {
                                                                        let x: *mut i32 = &mut x;
                                                                        let y: *mut i32 = &mut y;
                                                                    },
                                                                    || -> i32 {
                                                                        return (*x) + (*y);
                                                                    }
                                                                )
                                                                .call()
                                                            };
                                                            (*libcc2rs::cout_unsafe())
                                                                .put(__tmp_17);
                                                        };
                                                        {
                                                            (*libcc2rs::cout_unsafe())
                                                                .put(' ' as libc::c_char);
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
        (*libcc2rs::cout_unsafe()).put('\n' as libc::c_char);
    };
    0
}
#[derive(Clone, Copy, Default, VaArg, CppRecord, Destructible, TriviallyDestructible)]
pub struct std_in_place_index_t_0_;
impl CopyAssignable for std_tuple_int__long__unsigned_int_ {
    unsafe fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        unreachable!("std_tuple_int__long__unsigned_int_::copy_assign is never defined")
    }
}
impl MoveAssignable for std_tuple_int__long__unsigned_int_ {
    unsafe fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!("std_tuple_int__long__unsigned_int_::move_assign is never defined")
    }
}
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const in_place_index_0);
    std::cell::LazyCell::force(&*&raw const __cpp2rust_tuple_dangles_4);
    std::cell::LazyCell::force(&*&raw const __cpp2rust_is_tuple_5);
    std::cell::LazyCell::force(&*&raw const disable_sized_range_9);
    std::cell::LazyCell::force(&*&raw const enable_borrowed_range_10);
}
