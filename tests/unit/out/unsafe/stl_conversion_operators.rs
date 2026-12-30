#![allow(unsafe_op_in_unsafe_fn)]
extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::unsafe_model::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
impl std_chrono_duration_long__std_ratio_86400__1__ {
    pub unsafe fn constructor_3_1(this: *mut Self, count: LvalueRef<Const<i32>>) {
        let count = (count.as_ptr() as *const i32);
        (&raw mut (*this).count_).write(((*count) as i64));
    }
}
impl std_chrono_duration_long__std_ratio_86400__1__ {
    pub unsafe fn constructor_3_2(this: *mut Self, count: LvalueRef<Const<i64>>) {
        let count = (count.as_ptr() as *const i64);
        (&raw mut (*this).count_).write(((*count) as i64));
    }
}
impl std_chrono_duration_long__std_ratio_86400__1__ {
    pub unsafe fn constructor_3_3(this: *mut Self, count: LvalueRef<Const<u32>>) {
        let count = (count.as_ptr() as *const u32);
        (&raw mut (*this).count_).write(((*count) as i64));
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_chrono_duration_long__std_ratio_86400__1__ {
    count_: i64,
}
impl std_chrono_duration_long__std_ratio_86400__1__ {
    pub unsafe fn count(this: LvalueRef<Const<Self>>) -> i64 {
        let this = (this.as_ptr() as *const std_chrono_duration_long__std_ratio_86400__1__);
        return (*this).count_;
    }
}
impl std_chrono_duration_long__std_ratio_86400__1__ {}
impl std_chrono_duration_long__std_ratio_86400__1__ {}
impl std_chrono_duration_long__std_ratio_86400__1__ {}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_chrono_day {
    value_: u8,
}
impl std_chrono_day {
    pub unsafe fn constructor_2(this: *mut Self, mut value: u32) {
        (&raw mut (*this).value_).write((value as u8));
    }
    pub unsafe fn to_u32(this: LvalueRef<Const<Self>>) -> u32 {
        let this = (this.as_ptr() as *const std_chrono_day);
        return ((*this).value_ as u32);
    }
    pub unsafe fn ok(this: LvalueRef<Const<Self>>) -> bool {
        let this = (this.as_ptr() as *const std_chrono_day);
        return (((*this).value_ as i32) >= (1)) && (((*this).value_ as i32) <= (31));
    }
    pub unsafe fn operator_inc(this: LvalueRef<Self>) -> LvalueRef<std_chrono_day> {
        let this = (this.as_ptr() as *mut std_chrono_day);
        return LvalueRef::bind({
            temporary!(__tmp_1: i32 = ZeroInitialization::zero_init());
            temporary!(__tmp_0: std_chrono_duration_long__std_ratio_86400__1__ = ZeroInitialization::zero_init());
            &mut (*(({
                temporary!(
                    __tmp_0,
                    std_chrono_duration_long__std_ratio_86400__1__::constructor_3_1(
                        &raw mut __tmp_0,
                        LvalueRef::bind(temporary!(__tmp_1 = 1))
                    )
                );
                std_chrono_day::operator_add_assign(
                    LvalueRef::bind(&raw mut (*this)),
                    LvalueRef::bind(&mut __tmp_0),
                )
            })
            .as_ptr() as *mut std_chrono_day))
        });
    }
    pub unsafe fn operator_dec(this: LvalueRef<Self>) -> LvalueRef<std_chrono_day> {
        let this = (this.as_ptr() as *mut std_chrono_day);
        return LvalueRef::bind({
            temporary!(__tmp_3: i32 = ZeroInitialization::zero_init());
            temporary!(__tmp_2: std_chrono_duration_long__std_ratio_86400__1__ = ZeroInitialization::zero_init());
            &mut (*(({
                temporary!(
                    __tmp_2,
                    std_chrono_duration_long__std_ratio_86400__1__::constructor_3_1(
                        &raw mut __tmp_2,
                        LvalueRef::bind(temporary!(__tmp_3 = 1))
                    )
                );
                std_chrono_day::operator_sub_assign(
                    LvalueRef::bind(&raw mut (*this)),
                    LvalueRef::bind(&mut __tmp_2),
                )
            })
            .as_ptr() as *mut std_chrono_day))
        });
    }
    pub unsafe fn operator_add_assign(
        this: LvalueRef<Self>,
        n: LvalueRef<Const<std_chrono_duration_long__std_ratio_86400__1__>>,
    ) -> LvalueRef<std_chrono_day> {
        let this = (this.as_ptr() as *mut std_chrono_day);
        let n = (n.as_ptr() as *const std_chrono_duration_long__std_ratio_86400__1__);
        (*this).value_ = std_chrono_day::__add(
            ((*this).value_ as u32),
            std_chrono_duration_long__std_ratio_86400__1__::count(LvalueRef::bind(&raw const (*n))),
        );
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn operator_sub_assign(
        this: LvalueRef<Self>,
        n: LvalueRef<Const<std_chrono_duration_long__std_ratio_86400__1__>>,
    ) -> LvalueRef<std_chrono_day> {
        let this = (this.as_ptr() as *mut std_chrono_day);
        let n = (n.as_ptr() as *const std_chrono_duration_long__std_ratio_86400__1__);
        (*this).value_ = std_chrono_day::__add(
            ((*this).value_ as u32),
            -std_chrono_duration_long__std_ratio_86400__1__::count(LvalueRef::bind(
                &raw const (*n),
            )),
        );
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn operator_eq(
        this: LvalueRef<Const<Self>>,
        other: LvalueRef<Const<std_chrono_day>>,
    ) -> bool {
        let this = (this.as_ptr() as *const std_chrono_day);
        let other = (other.as_ptr() as *const std_chrono_day);
        return (((*this).value_ as i32) == ((*other).value_ as i32));
    }
    pub unsafe fn operator_cmp(
        this: LvalueRef<Const<Self>>,
        other: LvalueRef<Const<std_chrono_day>>,
    ) -> libcc2rs::StrongOrdering {
        let this = (this.as_ptr() as *const std_chrono_day);
        let other = (other.as_ptr() as *const std_chrono_day);
        return libcc2rs::StrongOrdering::from(std::cmp::Ord::cmp(
            &((*this).value_ as i32),
            &((*other).value_ as i32),
        ));
    }
    unsafe fn __add(mut value: u32, mut n: i64) -> u8 {
        return (((value as i64) + (n)) as u8);
    }
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    let mut n: u32 = 17_u32;
    object!(d, std_chrono_day::constructor_2(n));
    assert!(((std_chrono_day::to_u32(LvalueRef::bind(&raw const d),)) == (17_u32)));
    let mut name: *const libc::c_char = c"dir/file.txt".as_ptr();
    let mut p: Vec<libc::c_char> = {
        let mut __v = ::std::ffi::CStr::from_ptr((name))
            .to_bytes()
            .iter()
            .map(|&__b| __b as libc::c_char)
            .collect::<Vec<libc::c_char>>();
        __v.push(0);
        __v
    };
    let _dtor_p = DestroyGuard::new(&raw mut p);
    let mut s: Vec<libc::c_char> = (p);
    let _dtor_s = DestroyGuard::new(&raw mut s);
    assert!((((s).len() - 1) == (12_usize)));
    assert!(
        ((s) == {
            std::slice::from_raw_parts(
                (c"dir/file.txt".as_ptr()),
                (0..)
                    .take_while(|&i| *(c"dir/file.txt".as_ptr()).add(i) != 0)
                    .count()
                    + 1,
            )
            .to_vec()
        })
    );
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
