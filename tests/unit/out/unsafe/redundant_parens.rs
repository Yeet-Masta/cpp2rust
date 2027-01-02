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
pub struct std_allocator_arg_t {
    __empty: EmptyObject,
}
impl std___cpp2rust_tuple_elements_0__int__int_ {
    pub unsafe fn constructor_2_1(
        this: *mut Self,
        mut tag: std___cpp2rust_elements_tag,
        first: LvalueRef<i32>,
        rest: RvalueRef<i32>,
    ) {
        let first = first.as_ptr() as *mut i32;
        let rest = rest.as_ptr() as *mut i32;
        std___cpp2rust_tuple_elements_1__int_::constructor_2_1(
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
pub struct std___cpp2rust_tuple_elements_0__int__int_ {
    pub __base: std___cpp2rust_tuple_elements_1__int_,
    pub element: i32,
}
impl std___cpp2rust_tuple_elements_0__int__int_ {}
impl std___cpp2rust_tuple_elements_1__int_ {
    pub unsafe fn constructor_2_1(
        this: *mut Self,
        mut _a0: std___cpp2rust_elements_tag,
        first: RvalueRef<i32>,
    ) {
        let first = first.as_ptr() as *mut i32;
        _ = <std___cpp2rust_tuple_elements_2_>::default();
        (&raw mut (*this).element).write(*first);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_tuple_elements_1__int_ {
    pub __base: EmptyBase<std___cpp2rust_tuple_elements_2_>,
    pub element: i32,
}
impl std___cpp2rust_tuple_elements_1__int_ {}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_tuple_elements_2_ {
    __empty: EmptyObject,
}
impl std___cpp2rust_tuple_elements_2_ {
    pub unsafe fn constructor_1(this: *mut Self) {
        _ = <Self as Default>::default();
    }
}
impl Default for std___cpp2rust_tuple_elements_2_ {
    fn default() -> Self {
        unsafe {
            std___cpp2rust_tuple_elements_2_ {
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
pub unsafe fn __cpp2rust_element_0(
    elements: LvalueRef<std___cpp2rust_tuple_elements_0__int__int_>,
) -> LvalueRef<i32> {
    let elements = elements.as_ptr() as *mut std___cpp2rust_tuple_elements_0__int__int_;
    return LvalueRef::bind(&mut (*elements).element);
}
pub unsafe fn __cpp2rust_element_1(
    elements: LvalueRef<std___cpp2rust_tuple_elements_1__int_>,
) -> LvalueRef<i32> {
    let elements = elements.as_ptr() as *mut std___cpp2rust_tuple_elements_1__int_;
    return LvalueRef::bind(&mut (*elements).element);
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___cpp2rust_convert_tag {
    __empty: EmptyObject,
}
impl std_tuple_int__int_ {
    pub unsafe fn constructor_3_1(
        this: *mut Self,
        values_0: LvalueRef<i32>,
        values_1: RvalueRef<i32>,
    ) {
        let values_0 = values_0.as_ptr() as *mut i32;
        let values_1 = values_1.as_ptr() as *mut i32;
        std___cpp2rust_tuple_elements_0__int__int_::constructor_2_1(
            &raw mut (*this).__elements,
            <std___cpp2rust_elements_tag>::default(),
            LvalueRef::bind(values_0),
            RvalueRef::bind(values_1),
        );
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_tuple_int__int__unusable {
    __empty: EmptyObject,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Destructible, TriviallyDestructible)]
pub struct std_tuple_int__int_ {
    pub __elements: std___cpp2rust_tuple_elements_0__int__int_,
}
pub unsafe fn get_2(t: LvalueRef<std_tuple_int__int_>) -> LvalueRef<i32> {
    let t = t.as_ptr() as *mut std_tuple_int__int_;
    return LvalueRef::bind(
        (__cpp2rust_element_0(LvalueRef::bind(&mut (*t).__elements))).as_ptr() as *mut i32,
    );
}
pub unsafe fn get_3(t: LvalueRef<std_tuple_int__int_>) -> LvalueRef<i32> {
    let t = t.as_ptr() as *mut std_tuple_int__int_;
    return LvalueRef::bind(
        (__cpp2rust_element_1(LvalueRef::bind(&mut (*t).__elements.__base))).as_ptr() as *mut i32,
    );
}
pub unsafe fn make_tuple_4(
    values_0: LvalueRef<i32>,
    values_1: RvalueRef<i32>,
) -> std_tuple_int__int_ {
    let values_0 = values_0.as_ptr() as *mut i32;
    let values_1 = values_1.as_ptr() as *mut i32;
    return {
        let mut __v: std_tuple_int__int_ = ZeroInitialization::zero_init();
        std_tuple_int__int_::constructor_3_1(
            &raw mut __v,
            LvalueRef::bind(values_0),
            RvalueRef::bind(values_1),
        );
        __v
    };
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct P {
    pub a: i32,
    pub b: i32,
}
pub unsafe fn operator_eq_5(mut x: P, mut y: P) -> bool {
    return ((x.a) == (y.a)) && ((x.b) == (y.b));
}
pub unsafe fn two_6(mut a: i32, mut b: i32) -> i32 {
    return (a) - (b);
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    let mut x: i32 = ((1) + (2)) * (3);
    let mut y: i32 = (x) + (4);
    let mut z: i32 = 0_i32;
    z = {
        x = (y) + (1);
        (x) - (y)
    };
    if {
        let _x: P = P { a: x, b: y };
        operator_eq_5(_x, P { a: 14, b: 13 })
    } {
        libc::printf(c"equal\n".as_ptr() as *const libc::c_char);
    }
    'loop_: while (x) > (10) {
        x.postfix_dec();
    }
    {
        let mut i: i32 = 0;
        'loop_: while (i) < (2) {
            'for_body: {
                libc::printf(
                    c"%d\n".as_ptr() as *const libc::c_char,
                    if (i) != 0 { (x) + (i) } else { (y) - (i) },
                );
            }
            (i).postfix_inc();
        }
    }
    let mut t: std_tuple_int__int_ = {
        temporary!(__tmp_0: i32 = ZeroInitialization::zero_init());
        {
            temporary!(__tmp_0 = (y) + (z));
            make_tuple_4(LvalueRef::bind(&mut (x)), RvalueRef::bind(&mut __tmp_0))
        }
    };
    libc::printf(
        c"%d %d\n".as_ptr() as *const libc::c_char,
        *((get_2(LvalueRef::bind(&mut t))).as_ptr() as *mut i32),
        *((get_3(LvalueRef::bind(&mut t))).as_ptr() as *mut i32),
    );
    let mut v: [i32; 3] = [1, (2) << (1), -3_i32];
    libc::printf(
        c"%d %d\n".as_ptr() as *const libc::c_char,
        v[(1) as usize],
        {
            let _a: i32 = v[(0) as usize];
            let _b: i32 = v[(2) as usize];
            two_6(_a, _b)
        },
    );
    let mut f: FnPtr<fn(i32) -> i32> = lambda!(
        {
            let x: *mut i32 = &mut x;
        },
        |mut k: i32| -> i32 {
            return if (k) < (*x) { k } else { *x };
        }
    );
    libc::printf(
        c"%d %d\n".as_ptr() as *const libc::c_char,
        (f).call(3),
        (f).call(30),
    );
    let mut s: *const libc::c_char = c"((\")".as_ptr();
    let mut q: libc::c_char = '(' as libc::c_char;
    libc::printf(
        c"%s%c %c\n".as_ptr() as *const libc::c_char,
        s,
        (q) as i32,
        (')' as libc::c_char) as i32,
    );
    switch!(match x {
        __v if __v == (10) => {
            libc::printf(c"ten\n".as_ptr() as *const libc::c_char);
        }
        _ => {}
    });
    y += if x != 0 { z } else { 1 };
    libc::printf(c"%d\n".as_ptr() as *const libc::c_char, y);
    return 0;
}
impl CopyAssignable for std_tuple_int__int_ {
    unsafe fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        unreachable!("std_tuple_int__int_::copy_assign is never defined")
    }
}
impl MoveAssignable for std_tuple_int__int_ {
    unsafe fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!("std_tuple_int__int_::move_assign is never defined")
    }
}
pub unsafe fn __cpp2rust_init_globals() {}
