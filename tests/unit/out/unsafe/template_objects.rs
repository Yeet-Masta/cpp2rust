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
#[is_three_way_comparable]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_reverse_iterator_const_char_ptr_ {
    base_: *const libc::c_char,
}
impl std_reverse_iterator_const_char_ptr_ {}
impl IteratorTraits for std_reverse_iterator_const_char_ptr_ {
    type DifferenceType = isize;
    type ValueType = libc::c_char;
    type Pointer = *const libc::c_char;
    type Reference = LvalueRef<Const<libc::c_char>>;
    type IteratorCategory = RandomAccessIteratorTag;
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_basic_string_view_char__std_char_traits_char__ {
    data_: *const libc::c_char,
    size_: usize,
}
impl std_basic_string_view_char__std_char_traits_char__ {
    pub unsafe fn constructor_3(this: *mut Self, mut chars: *const libc::c_char, mut n: usize) {
        (&raw mut (*this).data_).write(chars);
        (&raw mut (*this).size_).write(n);
    }
    pub unsafe fn size(this: LvalueRef<Const<Self>>) -> usize {
        let this = this.as_ptr() as *const std_basic_string_view_char__std_char_traits_char__;
        return (*this).size_;
    }
    pub unsafe fn data(this: LvalueRef<Const<Self>>) -> *const libc::c_char {
        let this = this.as_ptr() as *const std_basic_string_view_char__std_char_traits_char__;
        return (*this).data_;
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct Fixed_6_ {
    pub text: [libc::c_char; 6],
}
impl Fixed_6_ {
    pub unsafe fn constructor_1(this: *mut Self, s: *const [libc::c_char; 6]) {
        (&raw mut (*this).text).write([0 as libc::c_char; 6]);
        copy_n_1((*s).as_ptr(), 6_u64, (*this).text.as_mut_ptr());
    }
    pub unsafe fn view(
        this: LvalueRef<Const<Self>>,
    ) -> std_basic_string_view_char__std_char_traits_char__ {
        let this = this.as_ptr() as *const Fixed_6_;
        return {
            let mut __v: std_basic_string_view_char__std_char_traits_char__ =
                ZeroInitialization::zero_init();
            std_basic_string_view_char__std_char_traits_char__::constructor_3(
                &raw mut __v,
                (*this).text.as_ptr(),
                (6_u64 as u64).wrapping_sub(1_u64) as usize,
            );
            __v
        };
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct Fixed_3_ {
    pub text: [libc::c_char; 3],
}
impl Fixed_3_ {
    pub unsafe fn constructor_1(this: *mut Self, s: *const [libc::c_char; 3]) {
        (&raw mut (*this).text).write([0 as libc::c_char; 3]);
        copy_n_1((*s).as_ptr(), 3_u64, (*this).text.as_mut_ptr());
    }
    pub unsafe fn view(
        this: LvalueRef<Const<Self>>,
    ) -> std_basic_string_view_char__std_char_traits_char__ {
        let this = this.as_ptr() as *const Fixed_3_;
        return {
            let mut __v: std_basic_string_view_char__std_char_traits_char__ =
                ZeroInitialization::zero_init();
            std_basic_string_view_char__std_char_traits_char__::constructor_3(
                &raw mut __v,
                (*this).text.as_ptr(),
                (3_u64 as u64).wrapping_sub(1_u64) as usize,
            );
            __v
        };
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct Fixed_8_ {
    pub text: [libc::c_char; 8],
}
impl Fixed_8_ {
    pub unsafe fn constructor_1(this: *mut Self, s: *const [libc::c_char; 8]) {
        (&raw mut (*this).text).write([0 as libc::c_char; 8]);
        copy_n_1((*s).as_ptr(), 8_u64, (*this).text.as_mut_ptr());
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct Tag_Fixed_6___hello___ {
    __empty: EmptyObject,
}
impl Tag_Fixed_6___hello___ {
    pub unsafe fn print() {
        {
            temporary!(__tmp_0: std_basic_string_view_char__std_char_traits_char__ = ZeroInitialization::zero_init());
            libc::printf(
                c"%s %zu\n".as_ptr() as *const libc::c_char,
                (*std::cell::LazyCell::force_mut(&mut *&raw mut __template_object0_2))
                    .text
                    .as_ptr(),
                std_basic_string_view_char__std_char_traits_char__::size(LvalueRef::bind(
                    &(*(temporary!(
                        __tmp_0 = Fixed_6_::view(LvalueRef::bind(
                            &raw const (*std::cell::LazyCell::force_mut(
                                &mut *&raw mut __template_object0_2
                            ))
                        ),)
                    ))),
                )),
            )
        };
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct Tag_Fixed_3___hi___ {
    __empty: EmptyObject,
}
impl Tag_Fixed_3___hi___ {
    pub unsafe fn print() {
        {
            temporary!(__tmp_1: std_basic_string_view_char__std_char_traits_char__ = ZeroInitialization::zero_init());
            libc::printf(
                c"%s %zu\n".as_ptr() as *const libc::c_char,
                (*std::cell::LazyCell::force_mut(&mut *&raw mut __template_object1_3))
                    .text
                    .as_ptr(),
                std_basic_string_view_char__std_char_traits_char__::size(LvalueRef::bind(
                    &(*(temporary!(
                        __tmp_1 = Fixed_3_::view(LvalueRef::bind(
                            &raw const (*std::cell::LazyCell::force_mut(
                                &mut *&raw mut __template_object1_3
                            ))
                        ),)
                    ))),
                )),
            )
        };
    }
}
pub unsafe fn operator_eq_4(_a0: LvalueRef<Const<Point>>, _a1: LvalueRef<Const<Point>>) -> bool {
    let _a0 = _a0.as_ptr() as *const Point;
    let _a1 = _a1.as_ptr() as *const Point;
    return (((*_a0).x) == ((*_a1).x)) && (((*_a0).y) == ((*_a1).y));
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct Point {
    pub x: i32,
    pub y: i32,
}
impl Point {
    pub unsafe fn sum(this: LvalueRef<Const<Self>>) -> i32 {
        let this = this.as_ptr() as *const Point;
        return ((*this).x) + ((*this).y);
    }
}
pub unsafe fn total_5(p: LvalueRef<Const<Point>>) -> i32 {
    let p = p.as_ptr() as *const Point;
    return ((*p).x) * ((*p).y);
}
pub unsafe fn use_6() -> i32 {
    let mut copy: Point = *std::cell::LazyCell::force_mut(&mut *&raw mut __template_object2_7);
    copy.x += 1;
    let mut address: *const Point =
        &(*std::cell::LazyCell::force_mut(&mut *&raw mut __template_object2_7)) as *const Point;
    return (((copy.x)
        + (Point::sum(LvalueRef::bind(
            &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut __template_object2_7)),
        ))))
        + (total_5(LvalueRef::bind(
            &(*std::cell::LazyCell::force_mut(&mut *&raw mut __template_object2_7)),
        ))))
        + (((address)
            == (&(*std::cell::LazyCell::force_mut(&mut *&raw mut __template_object2_7))
                as *const Point)) as i32);
}
pub unsafe fn use_8() -> i32 {
    let mut copy: Point = *std::cell::LazyCell::force_mut(&mut *&raw mut __template_object3_9);
    copy.x += 1;
    let mut address: *const Point =
        &(*std::cell::LazyCell::force_mut(&mut *&raw mut __template_object3_9)) as *const Point;
    return (((copy.x)
        + (Point::sum(LvalueRef::bind(
            &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut __template_object3_9)),
        ))))
        + (total_5(LvalueRef::bind(
            &(*std::cell::LazyCell::force_mut(&mut *&raw mut __template_object3_9)),
        ))))
        + (((address)
            == (&(*std::cell::LazyCell::force_mut(&mut *&raw mut __template_object3_9))
                as *const Point)) as i32);
}
pub unsafe fn operator_literal__f_10() -> Fixed_8_ {
    return *std::cell::LazyCell::force_mut(&mut *&raw mut __template_object4_11);
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    Tag_Fixed_6___hello___::print();
    Tag_Fixed_3___hi___::print();
    libc::printf(c"%d %d\n".as_ptr() as *const libc::c_char, use_6(), use_8());
    let mut f: Fixed_8_ = operator_literal__f_10();
    libc::printf(c"%s\n".as_ptr() as *const libc::c_char, f.text.as_mut_ptr());
    0
}
pub static mut value_12: std::cell::LazyCell<bool> = std::cell::LazyCell::new(|| unsafe { false });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct cpp2rust_library_is_streambuf_iterator_const_char_ptr_ {
    __empty: EmptyObject,
}
pub unsafe fn copy_n_1(
    mut first: *const libc::c_char,
    mut n: u64,
    mut out: *mut libc::c_char,
) -> *mut libc::c_char {
    let mut count: i64 = n as i64;
    if (count) <= (0_i64) {
        return out;
    }
    'loop_: while true {
        (*out) = *first;
        out.prefix_inc();
        if (*count.prefix_dec()) == (0_i64) {
            {}
            return out;
        }
        first.prefix_inc();
    }
    panic!("ub: non-void function does not return a value")
}
pub static mut __template_object0_2: std::cell::LazyCell<Fixed_6_> =
    std::cell::LazyCell::new(|| unsafe {
        Fixed_6_ {
            text: [
                104 as libc::c_char,
                101 as libc::c_char,
                108 as libc::c_char,
                108 as libc::c_char,
                111 as libc::c_char,
                0 as libc::c_char,
            ],
        }
    });
pub static mut __template_object1_3: std::cell::LazyCell<Fixed_3_> =
    std::cell::LazyCell::new(|| unsafe {
        Fixed_3_ {
            text: [104 as libc::c_char, 105 as libc::c_char, 0 as libc::c_char],
        }
    });
pub static mut __template_object2_7: std::cell::LazyCell<Point> =
    std::cell::LazyCell::new(|| unsafe { Point { x: 1, y: 2 } });
pub static mut __template_object3_9: std::cell::LazyCell<Point> =
    std::cell::LazyCell::new(|| unsafe { Point { x: 3, y: 4 } });
pub static mut __template_object4_11: std::cell::LazyCell<Fixed_8_> =
    std::cell::LazyCell::new(|| unsafe {
        Fixed_8_ {
            text: [
                108 as libc::c_char,
                105 as libc::c_char,
                116 as libc::c_char,
                101 as libc::c_char,
                114 as libc::c_char,
                97 as libc::c_char,
                108 as libc::c_char,
                0 as libc::c_char,
            ],
        }
    });
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const value_12);
    std::cell::LazyCell::force(&*&raw const __template_object0_2);
    std::cell::LazyCell::force(&*&raw const __template_object1_3);
    std::cell::LazyCell::force(&*&raw const __template_object2_7);
    std::cell::LazyCell::force(&*&raw const __template_object3_9);
    std::cell::LazyCell::force(&*&raw const __template_object4_11);
}
