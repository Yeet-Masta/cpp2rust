#![allow(unsafe_op_in_unsafe_fn)]
extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::unsafe_model::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
pub unsafe fn atoi_0(mut s: *const libc::c_char) -> i32 {
    return (libc::atoi(s)) + (1);
}
pub unsafe fn strlen_1(mut s: *const libc::c_char) -> i32 {
    return ((libc::strlen(s)).wrapping_mul(2_usize)) as i32;
}
pub unsafe fn size_of_2() -> i32 {
    return ::std::mem::size_of::<libc::c_char>() as i32;
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct Friendly_int_ {
    __empty: EmptyObject,
}
impl Friendly_int_ {
    pub unsafe fn size(this: LvalueRef<Self>) -> i32 {
        let this = this.as_ptr() as *mut Friendly_int_;
        return size_of_2();
    }
}
pub unsafe fn one_3(mut x: i32) -> i32 {
    return (x) + (1);
}
pub unsafe fn two_4(mut x: i32) -> i32 {
    return (x) + (2);
}
pub static mut table_5: std::cell::LazyCell<[Option<unsafe fn(i32) -> i32>; 2]> =
    std::cell::LazyCell::new(|| unsafe {
        [
            Some(one_3 as unsafe fn(i32) -> i32),
            Some(two_4 as unsafe fn(i32) -> i32),
        ]
    });
pub unsafe fn get_6(mut i: i32) -> LvalueRef<Const<Option<unsafe fn(i32) -> i32>>> {
    return LvalueRef::bind(
        (*std::cell::LazyCell::force_mut(&mut *&raw mut table_5))
            .as_mut_ptr()
            .offset((i) as isize) as *const Option<unsafe fn(i32) -> i32>,
    );
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct Callable {
    pub function: Option<unsafe fn(i32) -> i32>,
}
impl Callable {
    pub unsafe fn constructor_1(this: *mut Self, mut function: Option<unsafe fn(i32) -> i32>) {
        (&raw mut (*this).function).write(function);
    }
    pub unsafe fn to_pconstOptionunsafefni32_i32(
        this: LvalueRef<Self>,
    ) -> LvalueRef<Const<Option<unsafe fn(i32) -> i32>>> {
        let this = this.as_ptr() as *mut Callable;
        return LvalueRef::bind(&((*this).function));
    }
}
pub unsafe trait Shape {
    unsafe fn area(&mut self) -> i32;
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(
    Copy,
    Clone,
    VaArg,
    CppRecord,
    Destructible,
    TriviallyDestructible,
    CopyAssignable,
    MoveAssignable,
)]
pub struct Square {
    pub side: i32,
}
impl Square {
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).side).write(3);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, TriviallyDestructible)]
pub struct Counted {
    __empty: EmptyObject,
}
impl Counted {
    pub unsafe fn constructor_1(this: *mut Self) {
        _ = <Self as Default>::default();
    }
    pub unsafe fn constructor_2(this: *mut Self, _a0: LvalueRef<Const<Counted>>) {
        let _a0 = _a0.as_ptr() as *const Counted;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut copies_7)).prefix_inc();
    }
    pub unsafe fn constructor_3(this: *mut Self, _a0: RvalueRef<Counted>) {
        let _a0 = _a0.as_ptr() as *mut Counted;
    }
}
impl Default for Counted {
    fn default() -> Self {
        unsafe {
            Counted {
                __empty: EmptyObject::new(),
            }
        }
    }
}
pub static mut copies_7: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0 });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct Empty {
    __empty: EmptyObject,
}
impl Empty {
    pub unsafe fn constructor_1(this: *mut Self, _a0: ParameterObject<Counted>) {
        let _a0 = _a0.as_ptr() as *mut Counted;
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct Inheriting {
    pub __base: EmptyBase<Empty>,
    __empty: EmptyObject,
}
impl Inheriting {
    pub unsafe fn constructor_4(this: *mut Self, __a0: ParameterObject<Counted>) {
        let __a0 = __a0.as_ptr() as *mut Counted;
        Empty::constructor_1(
            (&raw const (*this).__base).cast_mut().cast::<Empty>(),
            ParameterObject::bind(__a0),
        );
    }
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    libc::printf(
        c"%d %d\n".as_ptr() as *const libc::c_char,
        atoi_0(c"41".as_ptr()),
        strlen_1(c"abc".as_ptr()),
    );
    let mut friendly: Friendly_int_ = <Friendly_int_>::default();
    libc::printf(
        c"%d\n".as_ptr() as *const libc::c_char,
        Friendly_int_::size(LvalueRef::bind(&raw mut friendly)),
    );
    object!(
        callable,
        Callable::constructor_1(Some(two_4 as unsafe fn(i32) -> i32))
    );
    libc::printf(
        c"%d %d %d\n".as_ptr() as *const libc::c_char,
        (*((get_6(0)).as_ptr() as *const Option<unsafe fn(i32) -> i32>)).unwrap()(1),
        (*((get_6(1)).as_ptr() as *const Option<unsafe fn(i32) -> i32>)).unwrap()(1),
        (*((Callable::to_pconstOptionunsafefni32_i32(LvalueRef::bind(&raw mut callable))).as_ptr()
            as *const Option<unsafe fn(i32) -> i32>))
            .unwrap()(5),
    );
    let mut square: *mut Square = {
        let __p: *mut Square = Box::leak(Box::new(<Square>::zero_init()));
        Square::constructor_1(__p);
        __p
    };
    libc::printf(c"%d\n".as_ptr() as *const libc::c_char, (*square).area());
    {
        let __p = square;
        if !__p.is_null() {
            ::std::mem::drop(Box::from_raw(__p))
        }
    };
    object!(inheriting, Inheriting, |inheriting| {
        temporary!(__tmp_0: Counted = ZeroInitialization::zero_init());
        Inheriting::constructor_4(
            inheriting,
            ParameterObject::bind(temporary!(__tmp_0 = <Counted>::default())),
        )
    });
    let mut counted: Counted = <Counted>::default();
    object!(copying, Inheriting, |copying| {
        temporary!(__tmp_1: Counted = ZeroInitialization::zero_init());
        Inheriting::constructor_4(
            copying,
            ParameterObject::bind(temporary!(
                __tmp_1,
                Counted::constructor_2(&raw mut __tmp_1, LvalueRef::bind(&counted))
            )),
        )
    });
    libc::printf(
        c"%d\n".as_ptr() as *const libc::c_char,
        *std::cell::LazyCell::force_mut(&mut *&raw mut copies_7),
    );
    0
}
unsafe impl Shape for Square {
    unsafe fn area(&mut self) -> i32 {
        return (self.side) * (self.side);
    }
}
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const table_5);
    std::cell::LazyCell::force(&*&raw const copies_7);
}
